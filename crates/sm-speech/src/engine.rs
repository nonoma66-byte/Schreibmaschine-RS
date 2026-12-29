use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use parakeet_rs::ort::environment::Environment;
use parakeet_rs::{ExecutionConfig, ParakeetTDT, Transcriber};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SpeechError {
    #[error("ONNX Runtime nicht gefunden: {0}")]
    RuntimeMissing(String),
    #[error("Sprachmodell nicht gefunden: {0}")]
    ModelMissing(String),
    #[error("Sprachmodell nicht geladen.")]
    NotLoaded,
    #[error("Audio-Fehler: {0}")]
    Audio(String),
    #[error("Engine-Fehler: {0}")]
    Engine(String),
}

#[derive(Debug, Clone)]
pub struct TranscribeOptions {
    pub language: String,
    pub hotwords: Vec<String>,
    pub hotword_weight: f32,
    pub initial_prompt: Option<String>,
}

impl Default for TranscribeOptions {
    fn default() -> Self {
        Self {
            language: "de".to_string(),
            hotwords: Vec::new(),
            hotword_weight: 1.0,
            initial_prompt: None,
        }
    }
}

/// Engine-agnostische Schnittstelle für Offline-Spracherkennung (`parakeet-rs` v1.0, `whisper.cpp` Post-v1.0).
pub trait SpeechEngine: Send + Sync {
    fn id(&self) -> &'static str;
    fn supports_hotwords(&self) -> bool;
    fn supports_initial_prompt(&self) -> bool;
    fn is_loaded(&self) -> bool;
    fn load(&mut self, model_dir: &Path) -> Result<(), SpeechError>;
    fn unload(&mut self);
    fn transcribe_pcm(
        &mut self,
        pcm_16k_mono: &[f32],
        opts: &TranscribeOptions,
    ) -> Result<String, SpeechError>;
}

#[cfg(target_os = "windows")]
const ORT_DYLIB_NAME: &str = "onnxruntime.dll";
#[cfg(target_os = "macos")]
const ORT_DYLIB_NAME: &str = "libonnxruntime.dylib";
#[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
const ORT_DYLIB_NAME: &str = "libonnxruntime.so";

/// Sucht die explizite ONNX-Runtime-Bibliothek im Datenordner (`<data_dir>/bin/`), um Kollisionen
/// mit der veralteten Windows-System-DLL (`System32\onnxruntime.dll`) zu vermeiden.
pub fn find_ort_dylib(data_dir: &Path) -> Option<PathBuf> {
    if let Ok(explicit) = std::env::var("ORT_DYLIB_PATH") {
        let p = PathBuf::from(explicit.trim());
        if p.is_file() {
            return Some(p);
        }
    }
    let bin_dir = data_dir.join("bin");
    let direct = bin_dir.join(ORT_DYLIB_NAME);
    if direct.is_file() {
        return Some(direct);
    }
    // Einmalig Unterordner prüfen (falls das Archiv eine Versions-Ordnerstruktur entpackt hat)
    if let Ok(rd) = std::fs::read_dir(&bin_dir) {
        for entry in rd.flatten() {
            let sub = entry.path();
            if sub.is_dir() {
                let nested = sub.join(ORT_DYLIB_NAME);
                if nested.is_file() {
                    return Some(nested);
                }
                let nested_lib = sub.join("lib").join(ORT_DYLIB_NAME);
                if nested_lib.is_file() {
                    return Some(nested_lib);
                }
            }
        }
    }
    None
}

static SHARED_ORT_ENV: OnceLock<Environment> = OnceLock::new();
static SHARED_ORT_INIT_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Initialisiert die **einmalige** globale ONNX-Runtime-Umgebung für den gesamten Prozess.
/// Sowohl `ParakeetEngine` als auch Silero VAD teilen sich diese eine Umgebung.
/// Fehlversuche (z. B. noch nicht geladene DLL) werden nicht dauerhaft zwischengespeichert.
pub fn shared_ort_environment(data_dir: &Path) -> Result<Environment, SpeechError> {
    if let Some(env) = SHARED_ORT_ENV.get() {
        return Ok(env.clone());
    }
    let _guard = SHARED_ORT_INIT_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(env) = SHARED_ORT_ENV.get() {
        return Ok(env.clone());
    }
    let dylib = find_ort_dylib(data_dir).ok_or_else(|| {
        SpeechError::RuntimeMissing(format!(
            "Bitte '{ORT_DYLIB_NAME}' über den Ressourcen-Manager (Reiter „Diktat & KI“) nach '{}' installieren.",
            data_dir.join("bin").display()
        ))
    })?;
    // Expliziter Pfad über `init_from` verhindert das Laden von System32\onnxruntime.dll
    let builder = parakeet_rs::ort::init_from(&dylib).map_err(|e| {
        SpeechError::RuntimeMissing(format!(
            "ONNX Runtime konnte nicht geladen werden ({}): {e}",
            dylib.display()
        ))
    })?;
    let env = builder.build().map_err(|e| {
        SpeechError::RuntimeMissing(format!("ONNX-Umgebung konnte nicht erzeugt werden: {e}"))
    })?;
    let _ = SHARED_ORT_ENV.set(env.clone());
    Ok(env)
}

/// CPU-First-Engine für NVIDIA Parakeet TDT 0.6B v3 (INT8 ONNX) via `altunenes/parakeet-rs` v0.5.
pub struct ParakeetEngine {
    data_dir: PathBuf,
    model: Option<ParakeetTDT>,
    last_hotwords: Vec<String>,
    last_hotword_weight: f32,
}

impl ParakeetEngine {
    pub fn new(data_dir: PathBuf) -> Self {
        Self {
            data_dir,
            model: None,
            last_hotwords: Vec::new(),
            last_hotword_weight: 0.0,
        }
    }

    pub fn set_data_dir(&mut self, data_dir: PathBuf) {
        self.data_dir = data_dir;
    }

    pub fn model_is_present(model_dir: &Path) -> bool {
        model_dir.is_dir() && model_dir.join("vocab.txt").is_file()
    }
}

impl SpeechEngine for ParakeetEngine {
    fn id(&self) -> &'static str {
        "parakeet"
    }

    fn supports_hotwords(&self) -> bool {
        true
    }

    fn supports_initial_prompt(&self) -> bool {
        false
    }

    fn is_loaded(&self) -> bool {
        self.model.is_some()
    }

    fn load(&mut self, model_dir: &Path) -> Result<(), SpeechError> {
        if !Self::model_is_present(model_dir) {
            return Err(SpeechError::ModelMissing(format!(
                "Parakeet-Modellordner unvollständig oder nicht gefunden: '{}'. Bitte im Ressourcen-Manager laden.",
                model_dir.display()
            )));
        }
        let env = shared_ort_environment(&self.data_dir)?;
        let exec = ExecutionConfig::new().with_environment(env);
        let model = ParakeetTDT::from_pretrained(model_dir, Some(exec))
            .map_err(|e| SpeechError::Engine(format!("Parakeet konnte nicht geladen werden: {e}")))?;
        self.model = Some(model);
        self.last_hotwords.clear();
        self.last_hotword_weight = 0.0;
        Ok(())
    }

    fn unload(&mut self) {
        self.model = None;
        self.last_hotwords.clear();
        self.last_hotword_weight = 0.0;
    }

    fn transcribe_pcm(
        &mut self,
        pcm_16k_mono: &[f32],
        opts: &TranscribeOptions,
    ) -> Result<String, SpeechError> {
        let Some(model) = self.model.as_mut() else {
            return Err(SpeechError::NotLoaded);
        };
        if pcm_16k_mono.is_empty() {
            return Ok(String::new());
        }

        // TurboBias-Hotwords nur bei Änderung neu aufbauen
        let weight = opts.hotword_weight.clamp(0.0, 2.5);
        if self.last_hotwords != opts.hotwords || (self.last_hotword_weight - weight).abs() > 0.01 {
            let refs: Vec<&str> = opts
                .hotwords
                .iter()
                .map(|s| s.trim())
                .filter(|s| s.chars().count() >= 2)
                .take(1000)
                .collect();
            model.set_hotwords(&refs, weight);
            self.last_hotwords = opts.hotwords.clone();
            self.last_hotword_weight = weight;
        }

        let res = model
            .transcribe_samples(pcm_16k_mono.to_vec(), 16_000, 1, None)
            .map_err(|e| SpeechError::Engine(format!("Transkription fehlgeschlagen: {e}")))?;
        Ok(res.text.trim().to_string())
    }
}
