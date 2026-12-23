use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("E/A-Fehler bei '{path}': {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("TOML-Fehler in '{path}': {source}")]
    TomlParse {
        path: PathBuf,
        #[source]
        source: toml::de::Error,
    },

    #[error("JSON-Fehler: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Ungültiger Pfad: {0}")]
    InvalidPath(String),

    #[error("Preset nicht gefunden: {0}")]
    PresetNotFound(String),

    #[error("Typst-CLI wurde nicht gefunden. Bitte installiere Typst und stelle sicher, dass 'typst' im PATH liegt.")]
    TypstNotFound,

    #[error("Typst-Kompilierung fehlgeschlagen:\n{0}")]
    TypstCompile(String),
}
