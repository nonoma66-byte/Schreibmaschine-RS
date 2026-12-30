//! Natives `text_core`-Baukastensystem (T0–T6), ProjektGedächtnis & BYOM für Schreibmaschine RS (Spec 021).
//!
//! Leitprinzip: **Der Autor schreibt, die Technik prüft und ordnet.**
//! Teilt sich die einmalig in Spec 020 (`sm-speech`) initialisierte ONNX-Runtime (`ort`).

pub mod byom;
pub mod confusables;
pub mod lang;
pub mod mask;
pub mod memory;
pub mod ner;
pub mod punct;
pub mod runtime;
pub mod time_finder;

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use byom::{
    llm_models_dir, run_deterministic_workshop_task, scan_gguf_models, ByomModelInfo,
    CliLlamaLlmEngine, LlmRequest, LlmTaskKind, LocalLlmEngine, LLM_MODELS_SUBDIR,
};
pub use confusables::{
    check_confusables, find_confusable_candidates, ConfusableCandidate, ConfusableHit,
    CONFUSABLE_GROUPS,
};
pub use lang::{classify_text, detect_foreign_languages, LanguageClassification, LanguageHit};
pub use mask::{
    find_opaque_macro_ranges, mask_prosa_typst_length_preserving, OffsetIndex, ProsaShield,
};
pub use memory::{
    check_chapter_consistency, collect_project_chunks, embed_texts, find_duplicates,
    find_note_echoes, l2_normalize, ConsistencyFinding, ConsistencyReport, DuplicateHit,
    MemoryChunk, NoteEchoHit,
};
pub use ner::{
    entity_hit_to_taxo_draft, extract_entities_heuristic, extract_ner_entities, EntityHit,
};
pub use punct::{
    filter_punctuation_to_comma_hints, predict_punctuation, predict_punctuation_on_masked,
    punctuate_transcript_strict, reconstruct_punctuated_transcript, PunctWordPrediction,
};
pub use runtime::{
    is_slot_installed, resolve_onnx_file, slot_model_dir, LoadedOnnxModel, OnnxModelCache,
    TextCoreSlot,
};
pub use time_finder::{extract_time_expressions, time_hit_to_taxo_draft, TimeHit};

#[derive(Debug, Error)]
pub enum TextCoreError {
    #[error("ONNX Runtime nicht verfügbar: {0}")]
    RuntimeMissing(String),
    #[error("text_core-Modell nicht installiert: {0}")]
    ModelMissing(String),
    #[error("Inferenz-Fehler: {0}")]
    Inference(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextCoreModuleStatus {
    pub id: String,
    pub label: String,
    pub installed: bool,
    pub loaded: bool,
    pub requires_onnx: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextCoreStatusReport {
    pub runtime_installed: bool,
    pub state_label: String,
    pub busy: bool,
    pub loaded_count: usize,
    pub modules: Vec<TextCoreModuleStatus>,
    pub byom_models_dir: String,
    pub byom_models_count: usize,
    pub byom_cli_available: bool,
}
