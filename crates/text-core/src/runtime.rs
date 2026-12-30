//! Gemeinsame ONNX-Runtime-Nutzung (`ort` von Spec 020) & RAM-Hygiene (`unload()`).
//!
//! `text-core` ruft niemals ein eigenes `ort::init()` auf, sondern übernimmt die einmalig
//! von `sm_speech::shared_ort_environment` initialisierte `Environment`-Instanz.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use ort::environment::Environment;
use ort::session::{builder::GraphOptimizationLevel, Session};
use serde::{Deserialize, Serialize};
use tokenizers::Tokenizer;

/// Identifiziert die einzeln aktivier- und entladbaren ONNX-Modellslots unter `<data_dir>/models/text_core/`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TextCoreSlot {
    T1Punct,
    T4Confusables,
    T2Ner,
    T5Embed,
}

impl TextCoreSlot {
    pub fn subdir_name(self) -> &'static str {
        match self {
            Self::T1Punct => "t1_punct",
            Self::T4Confusables => "t4_confusables",
            Self::T2Ner => "t2_ner",
            Self::T5Embed => "t5_embed",
        }
    }

    pub fn resource_id(self) -> &'static str {
        match self {
            Self::T1Punct => "text-core-t1-punct",
            Self::T4Confusables => "text-core-t4-confusables",
            Self::T2Ner => "text-core-t2-ner",
            Self::T5Embed => "text-core-t5-embed",
        }
    }

    pub fn all() -> [Self; 4] {
        [Self::T1Punct, Self::T4Confusables, Self::T2Ner, Self::T5Embed]
    }
}

pub fn slot_model_dir(data_dir: &Path, slot: TextCoreSlot) -> PathBuf {
    data_dir
        .join("models")
        .join("text_core")
        .join(slot.subdir_name())
}

pub fn resolve_onnx_file(model_dir: &Path) -> Option<PathBuf> {
    let candidates = [
        "model_int8.onnx",
        "model_quantized.onnx",
        "model.onnx",
        "onnx/model_int8.onnx",
        "onnx/model_quantized.onnx",
        "onnx/model.onnx",
    ];
    for rel in candidates {
        let p = model_dir.join(rel);
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

pub fn is_slot_installed(data_dir: &Path, slot: TextCoreSlot) -> bool {
    let dir = slot_model_dir(data_dir, slot);
    dir.is_dir() && resolve_onnx_file(&dir).is_some() && dir.join("tokenizer.json").is_file()
}

/// Geladene ONNX-Session samt Tokenizer und Metadaten.
pub struct LoadedOnnxModel {
    pub session: Session,
    pub tokenizer: Tokenizer,
    pub id2label: HashMap<usize, String>,
    pub mask_token_id: Option<u32>,
    pub gliner_max_width: usize,
}

/// Verwaltet gecachte ONNX-Modelle pro Slot mit explizitem `unload()` / `unload_all()`.
#[derive(Default)]
pub struct OnnxModelCache {
    models: HashMap<TextCoreSlot, LoadedOnnxModel>,
}

impl OnnxModelCache {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_loaded(&self, slot: TextCoreSlot) -> bool {
        self.models.contains_key(&slot)
    }

    pub fn loaded_slots(&self) -> Vec<TextCoreSlot> {
        self.models.keys().copied().collect()
    }

    pub fn unload(&mut self, slot: TextCoreSlot) -> bool {
        self.models.remove(&slot).is_some()
    }

    pub fn unload_all(&mut self) -> usize {
        let count = self.models.len();
        self.models.clear();
        count
    }

    /// Lädt das Modell für `slot` bei Bedarf über die **gemeinsame** `ort`-Umgebung von Spec 020.
    pub fn get_or_load(
        &mut self,
        env: &Environment,
        data_dir: &Path,
        slot: TextCoreSlot,
    ) -> Result<&mut LoadedOnnxModel, String> {
        if !self.models.contains_key(&slot) {
            let dir = slot_model_dir(data_dir, slot);
            let loaded = load_model_from_dir(env, &dir)?;
            self.models.insert(slot, loaded);
        }
        self.models
            .get_mut(&slot)
            .ok_or_else(|| "Interner Cache-Fehler beim Laden des text_core-Modells.".to_string())
    }
}

fn parse_id2label(model_dir: &Path) -> HashMap<usize, String> {
    let mut map = HashMap::new();
    let cfg_path = model_dir.join("config.json");
    let Ok(raw) = std::fs::read_to_string(&cfg_path) else {
        return map;
    };
    let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) else {
        return map;
    };
    if let Some(obj) = val.get("id2label").and_then(|v| v.as_object()) {
        for (k, v) in obj {
            if let (Ok(idx), Some(label)) = (k.parse::<usize>(), v.as_str()) {
                map.insert(idx, label.to_string());
            }
        }
    }
    map
}

fn parse_gliner_max_width(model_dir: &Path) -> usize {
    let cfg_path = model_dir.join("gliner_config.json");
    let Ok(raw) = std::fs::read_to_string(&cfg_path) else {
        return 12;
    };
    let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) else {
        return 12;
    };
    val.get("max_width")
        .and_then(|v| v.as_u64())
        .map(|n| (n as usize).clamp(1, 24))
        .unwrap_or(12)
}

fn default_intra_threads() -> usize {
    let logical = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4);
    (logical / 2).clamp(2, 6)
}

fn load_model_from_dir(env: &Environment, model_dir: &Path) -> Result<LoadedOnnxModel, String> {
    if !model_dir.is_dir() {
        return Err(format!(
            "Modellordner nicht installiert: '{}'. Bitte im Ressourcen-Manager (Diktat & KI) laden.",
            model_dir.display()
        ));
    }
    let onnx_path = resolve_onnx_file(model_dir).ok_or_else(|| {
        format!(
            "Keine ONNX-Modelldatei (model_int8.onnx) gefunden in '{}'.",
            model_dir.display()
        )
    })?;
    let tok_path = model_dir.join("tokenizer.json");
    if !tok_path.is_file() {
        return Err(format!(
            "tokenizer.json fehlt in '{}'.",
            model_dir.display()
        ));
    }

    let mut tokenizer = Tokenizer::from_file(&tok_path)
        .map_err(|e| format!("Tokenizer konnte nicht geladen werden: {e}"))?;
    tokenizer.with_padding(None);

    let mask_token_id = tokenizer
        .token_to_id("[MASK]")
        .or_else(|| tokenizer.token_to_id("<mask>"));

    let threads = default_intra_threads();
    let session = Session::builder(env)
        .map_err(|e| format!("ONNX Session-Builder Fehler: {e}"))?
        .with_optimization_level(GraphOptimizationLevel::Level3)
        .map_err(|e| format!("ONNX Optimization-Level Fehler: {e}"))?
        .with_intra_threads(threads)
        .map_err(|e| format!("ONNX Thread-Konfiguration Fehler: {e}"))?
        .commit_from_file(&onnx_path)
        .map_err(|e| {
            format!(
                "ONNX-Modell konnte nicht geladen werden ({}): {e}",
                onnx_path.display()
            )
        })?;

    let id2label = parse_id2label(model_dir);
    let gliner_max_width = parse_gliner_max_width(model_dir);

    Ok(LoadedOnnxModel {
        session,
        tokenizer,
        id2label,
        mask_token_id,
        gliner_max_width,
    })
}
