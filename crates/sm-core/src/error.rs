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

    #[error("TOML-Serialisierungsfehler: {0}")]
    TomlSerialize(#[from] toml::ser::Error),

    #[error("JSON-Fehler: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Ungültiger Pfad: {0}")]
    InvalidPath(String),

    #[error("{0}")]
    Fetch(String),

    #[error("Preset nicht gefunden: {0}")]
    PresetNotFound(String),

    #[error("Theme nicht gefunden: {0}")]
    ThemeNotFound(String),

    #[error("Plugin nicht gefunden: {0}")]
    PluginNotFound(String),

    #[error("Typst-CLI wurde nicht gefunden. Bitte installiere Typst und stelle sicher, dass 'typst' im PATH liegt.")]
    TypstNotFound,

    #[error("Typst-Kompilierung fehlgeschlagen:\n{0}")]
    TypstCompile(String),
}
