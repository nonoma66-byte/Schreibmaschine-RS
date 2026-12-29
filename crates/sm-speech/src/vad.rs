use std::collections::VecDeque;
use std::path::Path;

use audio_core::SPEECH_SAMPLE_RATE;
use parakeet_rs::ort::session::Session;
use parakeet_rs::ort::value::Tensor;
use serde::{Deserialize, Serialize};

use crate::engine::shared_ort_environment;

pub const PRE_ROLL_SAMPLES: usize = (SPEECH_SAMPLE_RATE as usize * 400) / 1000; // 400 ms = 6400 Samples
pub const VAD_WINDOW_SAMPLES: usize = 512; // 32 ms @ 16 kHz (nativ für Silero VAD v5)
pub const DEFAULT_SILENCE_MS: u32 = 600;
pub const MAX_CHUNK_MS: u32 = 25_000;

/// Kompaktes Pegel- & Wellenform-Paket (~30 FPS) für das `<canvas>` im Diktat-Panel.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LevelPacket {
    pub rms: f32,
    pub peak: f32,
    pub speaking: bool,
    pub bars: [f32; 16],
}

/// Ringpuffer für die letzten ~400 ms Audio, damit Anfangssilben nie abgeschnitten werden.
#[derive(Debug, Clone)]
pub struct PreRollBuffer {
    buf: VecDeque<f32>,
    capacity: usize,
}

impl PreRollBuffer {
    pub fn new(capacity: usize) -> Self {
        let cap = capacity.max(1);
        Self {
            buf: VecDeque::with_capacity(cap),
            capacity: cap,
        }
    }

    pub fn push_slice(&mut self, samples: &[f32]) {
        for &s in samples {
            if self.buf.len() >= self.capacity {
                self.buf.pop_front();
            }
            self.buf.push_back(s);
        }
    }

    pub fn drain_vec(&mut self) -> Vec<f32> {
        self.buf.drain(..).collect()
    }

    pub fn clear(&mut self) {
        self.buf.clear();
    }

    pub fn len(&self) -> usize {
        self.buf.len()
    }

    pub fn is_empty(&self) -> bool {
        self.buf.is_empty()
    }
}

/// Berechnet RMS, Peak und 16 Pegelbalken aus einem Audio-Chunk.
pub fn compute_level_packet(samples: &[f32], speaking: bool) -> LevelPacket {
    if samples.is_empty() {
        return LevelPacket {
            rms: 0.0,
            peak: 0.0,
            speaking,
            bars: [0.0; 16],
        };
    }
    let mut sum_sq = 0.0f32;
    let mut peak = 0.0f32;
    for &s in samples {
        let a = s.abs();
        sum_sq += s * s;
        if a > peak {
            peak = a;
        }
    }
    let rms = (sum_sq / samples.len() as f32).sqrt().clamp(0.0, 1.0);
    let mut bars = [0.0f32; 16];
    let step = (samples.len() / 16).max(1);
    for (i, bar) in bars.iter_mut().enumerate() {
        let start = i * step;
        if start >= samples.len() {
            break;
        }
        let end = (start + step).min(samples.len());
        let local_peak = samples[start..end]
            .iter()
            .fold(0.0f32, |acc, &v| acc.max(v.abs()));
        *bar = (local_peak * 2.4).clamp(0.0, 1.0);
    }
    LevelPacket {
        rms,
        peak: peak.clamp(0.0, 1.0),
        speaking,
        bars,
    }
}

/// Berechnet eine sinnvolle RMS-Empfindlichkeitsschwelle aus einer kurzen Grundrauschen-Probe.
pub fn calibrate_noise_floor(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.45;
    }
    let sum_sq: f32 = samples.iter().map(|&s| s * s).sum();
    let noise_rms = (sum_sq / samples.len() as f32).sqrt();
    // Empfindlichkeit [0.15..0.85] leicht oberhalb des Grundrauschens
    (noise_rms * 4.0 + 0.25).clamp(0.15, 0.85)
}

/// Silero-VAD-v5-Zustand über dieselbe globale `ort`-Umgebung wie `ParakeetEngine`.
struct SileroVadState {
    session: Session,
    state: Vec<f32>, // [2 * 1 * 128]
}

impl SileroVadState {
    fn try_load(data_dir: &Path) -> Option<Self> {
        let model_path = data_dir.join("models").join("speech").join("silero_vad.onnx");
        if !model_path.is_file() {
            return None;
        }
        let env = shared_ort_environment(data_dir).ok()?;
        let session = Session::builder(&env)
            .ok()?
            .commit_from_file(&model_path)
            .ok()?;
        Some(Self {
            session,
            state: vec![0.0f32; 2 * 128],
        })
    }

    fn reset(&mut self) {
        self.state.fill(0.0);
    }

    fn speech_prob(&mut self, window_512: &[f32]) -> Option<f32> {
        if window_512.len() != VAD_WINDOW_SAMPLES {
            return None;
        }
        let input = Tensor::<f32>::from_array(([1usize, VAD_WINDOW_SAMPLES], window_512.to_vec())).ok()?;
        let state = Tensor::<f32>::from_array(([2usize, 1usize, 128usize], self.state.clone())).ok()?;
        let sr = Tensor::<i64>::from_array(([1usize], vec![SPEECH_SAMPLE_RATE as i64])).ok()?;

        let outputs = self
            .session
            .run(parakeet_rs::ort::inputs![
                "input" => input,
                "state" => state,
                "sr" => sr
            ])
            .ok()?;

        let (_, prob_data) = outputs.get("output")?.try_extract_tensor::<f32>().ok()?;
        let prob = *prob_data.first()?;
        if let Some((_, next_state)) = outputs
            .get("stateN")
            .and_then(|v| v.try_extract_tensor::<f32>().ok())
        {
            if next_state.len() == self.state.len() {
                self.state.copy_from_slice(next_state);
            }
        }
        Some(prob.clamp(0.0, 1.0))
    }
}

/// Energie- & Nulldurchgangs-Heuristik als zuverlässiger Offline-Fallback (ohne Silero-ONNX).
fn energy_zcr_speech_prob(window: &[f32]) -> f32 {
    if window.is_empty() {
        return 0.0;
    }
    let mut sum_sq = 0.0f32;
    let mut zcr = 0usize;
    let mut prev = window[0];
    for &s in window {
        sum_sq += s * s;
        if (s >= 0.0 && prev < 0.0) || (s < 0.0 && prev >= 0.0) {
            zcr += 1;
        }
        prev = s;
    }
    let rms = (sum_sq / window.len() as f32).sqrt();
    let zcr_ratio = zcr as f32 / window.len() as f32;
    // Typische Sprache hat moderaten ZCR (~0.02..0.28) und merklich Energie; sehr hoher ZCR = Zischen/Rauschen
    let zcr_weight = if (0.01..=0.35).contains(&zcr_ratio) {
        1.0
    } else {
        0.5
    };
    ((rms * 8.0) * zcr_weight).clamp(0.0, 1.0)
}

/// Segmentiert einen laufenden 16-kHz-Mono-Stream mit ~400-ms-Pre-Roll, Silero VAD v5 (Fallback: RMS+ZCR)
/// sowie Pausen- und Maximallängen-Begrenzung.
pub struct VadSegmenter {
    silero: Option<SileroVadState>,
    pre_roll: PreRollBuffer,
    pending_window: Vec<f32>,
    active_chunk: Vec<f32>,
    speaking: bool,
    silence_samples: usize,
    threshold: f32,
    silence_limit_samples: usize,
    max_chunk_samples: usize,
    min_chunk_samples: usize,
}

impl VadSegmenter {
    pub fn new(data_dir: Option<&Path>, threshold: f32, silence_ms: u32) -> Self {
        let silero = data_dir.and_then(SileroVadState::try_load);
        Self {
            silero,
            pre_roll: PreRollBuffer::new(PRE_ROLL_SAMPLES),
            pending_window: Vec::with_capacity(VAD_WINDOW_SAMPLES * 2),
            active_chunk: Vec::new(),
            speaking: false,
            silence_samples: 0,
            threshold: threshold.clamp(0.05, 0.95),
            silence_limit_samples: (SPEECH_SAMPLE_RATE as usize * silence_ms.max(200) as usize) / 1000,
            max_chunk_samples: (SPEECH_SAMPLE_RATE as usize * MAX_CHUNK_MS as usize) / 1000,
            min_chunk_samples: (SPEECH_SAMPLE_RATE as usize * 180) / 1000,
        }
    }

    pub fn uses_silero(&self) -> bool {
        self.silero.is_some()
    }

    pub fn is_speaking(&self) -> bool {
        self.speaking
    }

    pub fn set_threshold(&mut self, threshold: f32) {
        self.threshold = threshold.clamp(0.05, 0.95);
    }

    pub fn set_silence_ms(&mut self, silence_ms: u32) {
        self.silence_limit_samples =
            (SPEECH_SAMPLE_RATE as usize * silence_ms.max(200) as usize) / 1000;
    }

    /// Übergibt neue 16-kHz-Mono-Samples und gibt abgeschlossene Sprach-Chunks zurück.
    pub fn push(&mut self, samples: &[f32]) -> Vec<Vec<f32>> {
        let mut completed = Vec::new();
        self.pending_window.extend_from_slice(samples);

        while self.pending_window.len() >= VAD_WINDOW_SAMPLES {
            let win: Vec<f32> = self.pending_window.drain(..VAD_WINDOW_SAMPLES).collect();
            let prob = if let Some(ref mut s) = self.silero {
                s.speech_prob(&win).unwrap_or_else(|| energy_zcr_speech_prob(&win))
            } else {
                energy_zcr_speech_prob(&win)
            };

            let is_speech = prob >= self.threshold;

            if !self.speaking {
                if is_speech {
                    self.speaking = true;
                    self.silence_samples = 0;
                    self.active_chunk.clear();
                    self.active_chunk.extend(self.pre_roll.drain_vec());
                    self.active_chunk.extend_from_slice(&win);
                } else {
                    self.pre_roll.push_slice(&win);
                }
            } else {
                self.active_chunk.extend_from_slice(&win);
                if is_speech {
                    self.silence_samples = 0;
                } else {
                    self.silence_samples += win.len();
                }

                let reached_silence = self.silence_samples >= self.silence_limit_samples;
                let reached_max = self.active_chunk.len() >= self.max_chunk_samples;
                if reached_silence || reached_max {
                    let chunk = std::mem::take(&mut self.active_chunk);
                    self.speaking = false;
                    self.silence_samples = 0;
                    self.pre_roll.clear();
                    if let Some(ref mut s) = self.silero {
                        s.reset();
                    }
                    if chunk.len() >= self.min_chunk_samples {
                        completed.push(chunk);
                    }
                }
            }
        }

        completed
    }

    /// Beendet eine ggf. offene Äußerung am Aufnahme-Ende.
    pub fn flush(&mut self) -> Option<Vec<f32>> {
        self.pending_window.clear();
        self.pre_roll.clear();
        self.speaking = false;
        self.silence_samples = 0;
        if let Some(ref mut s) = self.silero {
            s.reset();
        }
        let chunk = std::mem::take(&mut self.active_chunk);
        if chunk.len() >= self.min_chunk_samples {
            Some(chunk)
        } else {
            None
        }
    }
}
