//! Native Sprach-Vorverarbeitung (sauber getrennt vom Playback-Modul für Tippgeräusche & Ambience).
//!
//! Verbindliche Reihenfolge für `nnnoiseless` (RNNoise-Port, BSD-3-Clause):
//! `nnnoiseless` erwartet strikt **48 kHz** und Frames von exakt **480 Samples (10 ms)**
//! im `i16`-Wertebereich `[-32768.0, 32767.0]`.

use std::f32::consts::PI;

use nnnoiseless::DenoiseState;

pub const SPEECH_SAMPLE_RATE: u32 = 16_000;
pub const DENOISE_SAMPLE_RATE: u32 = 48_000;
pub const DENOISE_FRAME_SIZE: usize = DenoiseState::FRAME_SIZE; // 480 Samples = 10 ms @ 48 kHz
const I16_SCALE: f32 = i16::MAX as f32;

#[derive(Debug, Clone)]
pub struct SpeechPrepConfig {
    pub highpass_hz: f32,
    pub normalize_rms: bool,
    pub denoise: bool,
}

impl Default for SpeechPrepConfig {
    fn default() -> Self {
        Self {
            highpass_hz: 80.0,
            normalize_rms: true,
            denoise: false,
        }
    }
}

/// Mischt mehrkanaliges, verschachteltes PCM auf ein einzelnes Mono-Signal herunter.
pub fn downmix_to_mono(interleaved: &[f32], channels: u16) -> Vec<f32> {
    let ch = channels.max(1) as usize;
    if ch == 1 {
        return interleaved.to_vec();
    }
    let inv = 1.0 / (ch as f32);
    interleaved
        .chunks(ch)
        .map(|frame| frame.iter().copied().sum::<f32>() * inv)
        .collect()
}

/// Resampling eines Mono-Signals auf die Ziel-Samplerate (mit Anti-Aliasing-Boxfilter beim Downsampling).
pub fn resample_mono(samples: &[f32], from_rate: u32, to_rate: u32) -> Vec<f32> {
    if samples.is_empty() || from_rate == 0 || to_rate == 0 {
        return Vec::new();
    }
    if from_rate == to_rate {
        return samples.to_vec();
    }

    let ratio = from_rate as f64 / to_rate as f64;
    let out_len = ((samples.len() as f64) / ratio).round().max(1.0) as usize;
    let mut out = Vec::with_capacity(out_len);

    if ratio > 1.0 {
        // Downsampling: lokales Mittelwertfenster gegen Aliasing
        for i in 0..out_len {
            let start = (i as f64 * ratio).floor() as usize;
            let end = (((i + 1) as f64) * ratio).ceil() as usize;
            let start = start.min(samples.len() - 1);
            let end = end.max(start + 1).min(samples.len());
            let mut sum = 0.0f32;
            for &s in &samples[start..end] {
                sum += s;
            }
            out.push(sum / ((end - start) as f32));
        }
    } else {
        // Upsampling: lineare Interpolation
        let max_idx = (samples.len() - 1) as f64;
        for i in 0..out_len {
            let pos = (i as f64 * ratio).min(max_idx);
            let idx = pos.floor() as usize;
            let frac = (pos - idx as f64) as f32;
            let a = samples[idx];
            let b = samples[(idx + 1).min(samples.len() - 1)];
            out.push(a + (b - a) * frac);
        }
    }

    out
}

/// Entrauscht ein **48-kHz-Mono-Signal** (`[-1.0, 1.0]`) mit `nnnoiseless` in 480er Frames.
///
/// Skaliert die Samples intern auf `[-32768.0, 32767.0]` (wie von RNNoise erwartet) und
/// liefert anschließend wieder normalisierte `f32`-Samples im Bereich `[-1.0, 1.0]` zurück.
pub fn denoise_48k_mono(pcm_48k_mono: &[f32]) -> Vec<f32> {
    if pcm_48k_mono.is_empty() {
        return Vec::new();
    }

    let mut state = DenoiseState::new();
    let orig_len = pcm_48k_mono.len();
    let mut out = Vec::with_capacity(orig_len);
    let mut in_frame = [0.0f32; DENOISE_FRAME_SIZE];
    let mut out_frame = [0.0f32; DENOISE_FRAME_SIZE];

    for chunk in pcm_48k_mono.chunks(DENOISE_FRAME_SIZE) {
        in_frame.fill(0.0);
        for (i, &s) in chunk.iter().enumerate() {
            in_frame[i] = (s * I16_SCALE).clamp(i16::MIN as f32, i16::MAX as f32);
        }
        state.process_frame(&mut out_frame, &in_frame);
        for &s in &out_frame[..chunk.len()] {
            out.push((s / I16_SCALE).clamp(-1.0, 1.0));
        }
    }

    out.truncate(orig_len);
    out
}

/// Wendet Hochpass (gegen Trittschall/50-Hz-Brummen), RMS-Normalisierung und sanften Limiter
/// auf einem **16-kHz-Mono-Signal** an.
pub fn preprocess_speech(pcm_16k_mono: &mut [f32], cfg: &SpeechPrepConfig) {
    if pcm_16k_mono.is_empty() {
        return;
    }

    // 1. Hochpass-Filter 1. Ordnung
    if cfg.highpass_hz > 1.0 {
        let rc = 1.0 / (2.0 * PI * cfg.highpass_hz.clamp(10.0, 500.0));
        let dt = 1.0 / (SPEECH_SAMPLE_RATE as f32);
        let alpha = rc / (rc + dt);
        let mut prev_x = pcm_16k_mono[0];
        let mut prev_y = 0.0f32;
        for sample in pcm_16k_mono.iter_mut() {
            let x = *sample;
            let y = alpha * (prev_y + x - prev_x);
            prev_x = x;
            prev_y = y;
            *sample = y;
        }
    }

    // 2. Sanfte RMS-Zielpegel-Normalisierung + Limiter (Stille nicht hochrauschen)
    if cfg.normalize_rms {
        let sum_sq: f32 = pcm_16k_mono.iter().map(|&s| s * s).sum();
        let rms = (sum_sq / (pcm_16k_mono.len() as f32)).sqrt();
        if rms > 0.004 {
            let target_rms = 0.125f32;
            let gain = (target_rms / rms).clamp(0.25, 6.0);
            for sample in pcm_16k_mono.iter_mut() {
                let boosted = *sample * gain;
                *sample = if boosted.abs() > 0.85 {
                    boosted.tanh()
                } else {
                    boosted
                };
            }
        }
    }
}

/// Vollständige Engine-agnostische Aufbereitung für Parakeet / Silero VAD (16 kHz Mono `f32`).
///
/// Bei `cfg.denoise == true` läuft verbindlich:
/// `Downmix -> 48 kHz -> nnnoiseless (480er Frames) -> 16 kHz -> Hochpass & RMS`.
pub fn prepare_audio_for_speech(
    interleaved: &[f32],
    sample_rate: u32,
    channels: u16,
    cfg: &SpeechPrepConfig,
) -> Vec<f32> {
    if interleaved.is_empty() {
        return Vec::new();
    }
    let mono = downmix_to_mono(interleaved, channels);
    let mut pcm_16k = if cfg.denoise {
        let pcm_48k = resample_mono(&mono, sample_rate, DENOISE_SAMPLE_RATE);
        let denoised_48k = denoise_48k_mono(&pcm_48k);
        resample_mono(&denoised_48k, DENOISE_SAMPLE_RATE, SPEECH_SAMPLE_RATE)
    } else {
        resample_mono(&mono, sample_rate, SPEECH_SAMPLE_RATE)
    };
    preprocess_speech(&mut pcm_16k, cfg);
    pcm_16k
}
