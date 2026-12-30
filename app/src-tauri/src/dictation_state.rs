use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use audio_core::{preprocess_speech, AudioEngine, SpeechPrepConfig};
use serde::{Deserialize, Serialize};
use sm_core::DictationSettings;
use sm_speech::{
    calibrate_noise_floor, compute_level_packet, decode_audio_file_to_16k, find_ort_dylib,
    format_timestamp_mmss, load_project_replacements, postprocess_transcript,
    segment_audio_for_transcription, CaptureHandle, ParakeetEngine, PostProcessOptions,
    SpeechEngine, TranscribeOptions, VadSegmenter,
};
use tauri::{AppHandle, Emitter};

#[derive(Debug, Clone, Serialize)]
pub struct DictationStatusDto {
    pub active: bool,
    pub model_loaded: bool,
    pub runtime_installed: bool,
    pub model_installed: bool,
    pub vad_model_installed: bool,
    pub state_label: String,
    pub engine_id: String,
    pub model_name: String,
    pub file_busy: bool,
}

#[derive(Debug, Clone, Serialize)]
struct DictationChunkPayload {
    text: String,
}

#[derive(Debug, Clone, Serialize)]
struct DictationStatusEvent {
    state: String,
    active: bool,
    model_loaded: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    message: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
struct DictationFileProgressEvent {
    percent: f32,
    current_chunk: usize,
    total_chunks: usize,
    stage: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DictationStartRequest {
    pub project_dir: Option<String>,
    pub quote_style: Option<String>,
    pub settings: Option<DictationSettings>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DictationFileRequest {
    pub file_path: String,
    pub project_dir: Option<String>,
    pub quote_style: Option<String>,
    pub denoise: bool,
    pub with_timestamps: bool,
    pub settings: Option<DictationSettings>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DictationFileResult {
    pub text: String,
    pub chunks: usize,
    pub cancelled: bool,
}

struct AmbienceDuckGuard(AudioEngine);

impl AmbienceDuckGuard {
    fn engage(audio: AudioEngine) -> Self {
        audio.set_ambience_duck(true);
        Self(audio)
    }
}

impl Drop for AmbienceDuckGuard {
    fn drop(&mut self) {
        self.0.set_ambience_duck(false);
    }
}

/// Zentraler Koordinator für Offline-Diktat, Idle-Entladen & RAM-Hygiene (Spec 020 / 021).
#[derive(Clone)]
pub struct SpeechCoordinator {
    inner: Arc<SpeechCoordinatorInner>,
}

struct SpeechCoordinatorInner {
    engine: Mutex<ParakeetEngine>,
    data_dir: Mutex<Option<PathBuf>>,
    last_activity: Mutex<Option<Instant>>,
    auto_unload_secs: Mutex<u64>,
    state_label: Mutex<String>,
    live_active: AtomicBool,
    live_stop: AtomicBool,
    file_busy: AtomicBool,
    file_cancel: AtomicBool,
}

impl SpeechCoordinator {
    pub fn new() -> Self {
        let inner = Arc::new(SpeechCoordinatorInner {
            engine: Mutex::new(ParakeetEngine::new(PathBuf::new())),
            data_dir: Mutex::new(None),
            last_activity: Mutex::new(None),
            auto_unload_secs: Mutex::new(300),
            state_label: Mutex::new("Bereit".to_string()),
            live_active: AtomicBool::new(false),
            live_stop: AtomicBool::new(false),
            file_busy: AtomicBool::new(false),
            file_cancel: AtomicBool::new(false),
        });

        // Hintergrund-Wächter für automatisches Entladen bei Inaktivität (RAM-Schutz für text_core)
        let weak = Arc::downgrade(&inner);
        let _ = thread::Builder::new()
            .name("sm-speech-idle".to_string())
            .spawn(move || loop {
                thread::sleep(Duration::from_secs(15));
                let Some(state) = weak.upgrade() else {
                    break;
                };
                if state.live_active.load(Ordering::Relaxed)
                    || state.file_busy.load(Ordering::Relaxed)
                {
                    continue;
                }
                let limit_secs = *state.auto_unload_secs.lock().unwrap_or_else(|e| e.into_inner());
                if limit_secs == 0 {
                    continue;
                }
                let should_unload = {
                    let guard = state.last_activity.lock().unwrap_or_else(|e| e.into_inner());
                    guard
                        .map(|t| t.elapsed() >= Duration::from_secs(limit_secs))
                        .unwrap_or(false)
                };
                if should_unload {
                    let mut eng = state.engine.lock().unwrap_or_else(|e| e.into_inner());
                    if eng.is_loaded() {
                        eng.unload();
                        *state.last_activity.lock().unwrap_or_else(|e| e.into_inner()) = None;
                        *state.state_label.lock().unwrap_or_else(|e| e.into_inner()) =
                            "Bereit (RAM freigegeben)".to_string();
                    }
                }
            });

        Self { inner }
    }

    pub fn bind_data_dir(&self, data_dir: &Path) {
        let mut dd = self.inner.data_dir.lock().unwrap_or_else(|e| e.into_inner());
        if dd.as_deref() != Some(data_dir) {
            *dd = Some(data_dir.to_path_buf());
            let mut eng = self.inner.engine.lock().unwrap_or_else(|e| e.into_inner());
            eng.set_data_dir(data_dir.to_path_buf());
        }
    }

    pub fn model_dir(data_dir: &Path, model_name: &str) -> PathBuf {
        let clean = if model_name.trim().is_empty() {
            "parakeet-tdt-0.6b-v3-int8"
        } else {
            model_name.trim()
        };
        data_dir.join("models").join("speech").join(clean)
    }

    pub fn status(&self, data_dir: &Path, model_name: &str) -> DictationStatusDto {
        self.bind_data_dir(data_dir);
        let model_loaded = self
            .inner
            .engine
            .lock()
            .map(|e| e.is_loaded())
            .unwrap_or(false);
        let state_label = self
            .inner
            .state_label
            .lock()
            .map(|s| s.clone())
            .unwrap_or_else(|_| "Bereit".to_string());
        let runtime_installed = find_ort_dylib(data_dir).is_some();
        let model_installed = ParakeetEngine::model_is_present(&Self::model_dir(data_dir, model_name));
        let vad_model_installed = data_dir
            .join("models")
            .join("speech")
            .join("silero_vad.onnx")
            .is_file();

        DictationStatusDto {
            active: self.inner.live_active.load(Ordering::Relaxed),
            model_loaded,
            runtime_installed,
            model_installed,
            vad_model_installed,
            state_label,
            engine_id: "parakeet".to_string(),
            model_name: model_name.to_string(),
            file_busy: self.inner.file_busy.load(Ordering::Relaxed),
        }
    }

    pub fn touch(&self, auto_unload_secs: u64) {
        *self.inner.auto_unload_secs.lock().unwrap_or_else(|e| e.into_inner()) = auto_unload_secs;
        *self.inner.last_activity.lock().unwrap_or_else(|e| e.into_inner()) = Some(Instant::now());
    }

    /// Entlädt das aktive Sprachmodell sofort (auch aufrufbar vom `text_core`-Koordinator in Spec 021).
    pub fn unload_engine(&self) {
        self.inner.live_stop.store(true, Ordering::Relaxed);
        let mut eng = self.inner.engine.lock().unwrap_or_else(|e| e.into_inner());
        eng.unload();
        *self.inner.last_activity.lock().unwrap_or_else(|e| e.into_inner()) = None;
        *self.inner.state_label.lock().unwrap_or_else(|e| e.into_inner()) = "Bereit".to_string();
    }

    fn set_status(&self, app: &AppHandle, label: &str, msg: Option<String>) {
        *self.inner.state_label.lock().unwrap_or_else(|e| e.into_inner()) = label.to_string();
        let model_loaded = self
            .inner
            .engine
            .lock()
            .map(|e| e.is_loaded())
            .unwrap_or(false);
        let _ = app.emit(
            "dictation://status",
            DictationStatusEvent {
                state: label.to_string(),
                active: self.inner.live_active.load(Ordering::Relaxed),
                model_loaded,
                message: msg,
            },
        );
    }

    fn ensure_loaded(&self, data_dir: &Path, model_name: &str) -> Result<(), String> {
        self.bind_data_dir(data_dir);
        let model_dir = Self::model_dir(data_dir, model_name);
        let mut eng = self.inner.engine.lock().unwrap_or_else(|e| e.into_inner());
        if !eng.is_loaded() {
            eng.load(&model_dir).map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    pub fn stop_live(&self) {
        self.inner.live_stop.store(true, Ordering::Relaxed);
    }

    pub fn cancel_file(&self) {
        self.inner.file_cancel.store(true, Ordering::Relaxed);
    }

    pub fn start_live(
        &self,
        app: AppHandle,
        audio_engine: AudioEngine,
        data_dir: PathBuf,
        settings: DictationSettings,
        hotwords: Vec<String>,
        project_dir: Option<PathBuf>,
        quote_style: String,
        polish_fn: Option<Arc<dyn Fn(&str) -> String + Send + Sync>>,
    ) -> Result<(), String> {
        if self
            .inner
            .live_active
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            return Ok(());
        }
        self.inner.live_stop.store(false, Ordering::SeqCst);
        self.touch(settings.auto_unload_secs);

        // Prüfe vor dem Thread-Start, ob Runtime & Modell vorhanden sind
        if let Err(err) = self.ensure_loaded(&data_dir, &settings.model) {
            self.inner.live_active.store(false, Ordering::SeqCst);
            self.set_status(&app, "Bereit", Some(err.clone()));
            return Err(err);
        }

        let coordinator = self.clone();
        let replacements = project_dir
            .as_deref()
            .map(load_project_replacements)
            .unwrap_or_default();

        let _ = thread::Builder::new()
            .name("sm-dictation-live".to_string())
            .spawn(move || {
                let _duck_guard = AmbienceDuckGuard::engage(audio_engine);
                let (pcm_tx, pcm_rx) = mpsc::channel::<Vec<f32>>();
                let device_opt = if settings.mic_device.trim().is_empty() {
                    None
                } else {
                    Some(settings.mic_device.as_str())
                };

                let _capture = match CaptureHandle::start(device_opt, pcm_tx) {
                    Ok(h) => h,
                    Err(e) => {
                        coordinator.inner.live_active.store(false, Ordering::SeqCst);
                        coordinator.set_status(&app, "Fehler", Some(e.to_string()));
                        return;
                    }
                };

                let mut vad = VadSegmenter::new(
                    Some(&data_dir),
                    settings.vad_threshold,
                    settings.vad_silence_ms,
                );
                let prep_cfg = SpeechPrepConfig {
                    highpass_hz: 80.0,
                    normalize_rms: true,
                    denoise: false,
                };
                let tr_opts = TranscribeOptions {
                    language: settings.language.clone(),
                    hotwords: if settings.use_project_hotwords {
                        hotwords
                    } else {
                        Vec::new()
                    },
                    hotword_weight: settings.hotword_weight,
                    initial_prompt: None,
                };
                let post_opts = PostProcessOptions {
                    enable_commands: settings.enable_commands,
                    quote_style,
                    replacements,
                };

                coordinator.set_status(&app, "Lauscht", None);
                let mut last_level_emit = Instant::now() - Duration::from_millis(50);

                while !coordinator.inner.live_stop.load(Ordering::Relaxed) {
                    match pcm_rx.recv_timeout(Duration::from_millis(33)) {
                        Ok(mut chunk) => {
                            preprocess_speech(&mut chunk, &prep_cfg);
                            let finished = vad.push(&chunk);

                            if last_level_emit.elapsed() >= Duration::from_millis(32) {
                                let pkt = compute_level_packet(&chunk, vad.is_speaking());
                                let _ = app.emit("dictation://level", pkt);
                                last_level_emit = Instant::now();
                            }

                            for speech_pcm in finished {
                                if coordinator.inner.live_stop.load(Ordering::Relaxed) {
                                    break;
                                }
                                coordinator.set_status(&app, "Transkribiert…", None);
                                let raw_res = {
                                    let mut eng = coordinator
                                        .inner
                                        .engine
                                        .lock()
                                        .unwrap_or_else(|e| e.into_inner());
                                    eng.transcribe_pcm(&speech_pcm, &tr_opts)
                                };
                                coordinator.touch(settings.auto_unload_secs);
                                match raw_res {
                                    Ok(raw_text) => {
                                        let cleaned = postprocess_transcript(&raw_text, &post_opts);
                                        let final_text = if let Some(ref polish) = polish_fn {
                                            polish(&cleaned)
                                        } else {
                                            cleaned
                                        };
                                        if !final_text.is_empty() {
                                            let _ = app.emit(
                                                "dictation://chunk",
                                                DictationChunkPayload { text: final_text },
                                            );
                                        }
                                        coordinator.set_status(&app, "Lauscht", None);
                                    }
                                    Err(e) => {
                                        coordinator.set_status(
                                            &app,
                                            "Lauscht",
                                            Some(e.to_string()),
                                        );
                                    }
                                }
                            }
                        }
                        Err(mpsc::RecvTimeoutError::Timeout) => {}
                        Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    }
                }

                // Offene Rest-Äußerung beim Stoppen sauber nachreichen
                if let Some(tail) = vad.flush() {
                    coordinator.set_status(&app, "Transkribiert…", None);
                    let raw_res = {
                        let mut eng = coordinator
                            .inner
                            .engine
                            .lock()
                            .unwrap_or_else(|e| e.into_inner());
                        eng.transcribe_pcm(&tail, &tr_opts)
                    };
                    if let Ok(raw_text) = raw_res {
                        let cleaned = postprocess_transcript(&raw_text, &post_opts);
                        let final_text = if let Some(ref polish) = polish_fn {
                            polish(&cleaned)
                        } else {
                            cleaned
                        };
                        if !final_text.is_empty() {
                            let _ = app.emit(
                                "dictation://chunk",
                                DictationChunkPayload { text: final_text },
                            );
                        }
                    }
                }

                coordinator.inner.live_active.store(false, Ordering::SeqCst);
                coordinator.touch(settings.auto_unload_secs);
                coordinator.set_status(&app, "Bereit", None);
            });

        Ok(())
    }

    pub fn calibrate_noise(&self, device_name: Option<&str>) -> Result<f32, String> {
        let (tx, rx) = mpsc::channel::<Vec<f32>>();
        let _capture = CaptureHandle::start(device_name, tx).map_err(|e| e.to_string())?;
        let mut collected = Vec::with_capacity(16_000);
        let deadline = Instant::now() + Duration::from_millis(850);
        while Instant::now() < deadline && collected.len() < 16_000 {
            if let Ok(chunk) = rx.recv_timeout(Duration::from_millis(80)) {
                collected.extend_from_slice(&chunk);
            }
        }
        Ok(calibrate_noise_floor(&collected))
    }

    pub fn transcribe_file_blocking(
        &self,
        app: &AppHandle,
        data_dir: &Path,
        req: DictationFileRequest,
        settings: DictationSettings,
        hotwords: Vec<String>,
    ) -> Result<DictationFileResult, String> {
        if self
            .inner
            .file_busy
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            return Err("Es läuft bereits eine Datei-Transkription.".to_string());
        }
        self.inner.file_cancel.store(false, Ordering::SeqCst);
        let result = (|| {
            let _ = app.emit(
                "dictation://file-progress",
                DictationFileProgressEvent {
                    percent: 0.05,
                    current_chunk: 0,
                    total_chunks: 1,
                    stage: "Dekodiere Audio…".to_string(),
                },
            );

            let pcm_16k =
                decode_audio_file_to_16k(Path::new(&req.file_path), req.denoise)
                    .map_err(|e| e.to_string())?;
            if self.inner.file_cancel.load(Ordering::Relaxed) {
                return Ok(DictationFileResult {
                    text: String::new(),
                    chunks: 0,
                    cancelled: true,
                });
            }

            self.ensure_loaded(data_dir, &settings.model)?;
            let chunks = segment_audio_for_transcription(&pcm_16k, 45);
            let total = chunks.len().max(1);

            let replacements = req
                .project_dir
                .as_deref()
                .map(|p| load_project_replacements(Path::new(p)))
                .unwrap_or_default();
            let tr_opts = TranscribeOptions {
                language: settings.language.clone(),
                hotwords: if settings.use_project_hotwords {
                    hotwords
                } else {
                    Vec::new()
                },
                hotword_weight: settings.hotword_weight,
                initial_prompt: None,
            };
            let post_opts = PostProcessOptions {
                enable_commands: false, // Bei Interviews/Fremdaufnahmen keine gesprochenen Steuerbefehle interpretieren
                quote_style: req.quote_style.unwrap_or_else(|| "de-standard".to_string()),
                replacements,
            };

            let mut out_parts = Vec::with_capacity(chunks.len());
            for (idx, (start_secs, chunk_pcm)) in chunks.iter().enumerate() {
                if self.inner.file_cancel.load(Ordering::Relaxed) {
                    return Ok(DictationFileResult {
                        text: out_parts.join("\n\n"),
                        chunks: idx,
                        cancelled: true,
                    });
                }

                let pct = 0.1 + 0.85 * (idx as f32 / total as f32);
                let _ = app.emit(
                    "dictation://file-progress",
                    DictationFileProgressEvent {
                        percent: pct,
                        current_chunk: idx + 1,
                        total_chunks: total,
                        stage: format!("Transkribiere Abschnitt {}/{total}…", idx + 1),
                    },
                );

                let raw_text = {
                    let mut eng = self.inner.engine.lock().unwrap_or_else(|e| e.into_inner());
                    eng.transcribe_pcm(chunk_pcm, &tr_opts)
                        .map_err(|e| e.to_string())?
                };
                self.touch(settings.auto_unload_secs);
                let cleaned = postprocess_transcript(&raw_text, &post_opts);
                if !cleaned.is_empty() {
                    if req.with_timestamps {
                        let ts = format_timestamp_mmss(*start_secs);
                        out_parts.push(format!("#notiz[{ts}] {cleaned}"));
                    } else {
                        out_parts.push(cleaned);
                    }
                }
            }

            let _ = app.emit(
                "dictation://file-progress",
                DictationFileProgressEvent {
                    percent: 1.0,
                    current_chunk: total,
                    total_chunks: total,
                    stage: "Fertig".to_string(),
                },
            );

            Ok(DictationFileResult {
                text: out_parts.join("\n\n"),
                chunks: total,
                cancelled: false,
            })
        })();

        self.inner.file_busy.store(false, Ordering::SeqCst);
        result
    }
}

impl Default for SpeechCoordinator {
    fn default() -> Self {
        Self::new()
    }
}
