use std::fs;
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::CoreError;

pub const PROJECT_MANIFEST_NAME: &str = "projekt.toml";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectManifest {
    pub project: ProjectMeta,
    #[serde(default)]
    pub chapters: Vec<ChapterEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectMeta {
    pub title: String,
    #[serde(default)]
    pub subtitle: String,
    #[serde(default)]
    pub author: String,
    #[serde(default = "default_lang")]
    pub lang: String,
    #[serde(default)]
    pub default_preset: Option<String>,
}

fn default_lang() -> String {
    "de".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChapterEntry {
    pub title: String,
    pub file: String,
}

#[derive(Debug, Clone)]
pub struct LoadedProject {
    pub root_dir: PathBuf,
    pub manifest_path: PathBuf,
    pub manifest: ProjectManifest,
}

/// Lädt ein Projekt anhand eines Ordners (enthält `projekt.toml`) oder direkt über die `projekt.toml`.
pub fn load_project(path: &Path) -> Result<LoadedProject, CoreError> {
    let manifest_path = if path.is_dir() {
        path.join(PROJECT_MANIFEST_NAME)
    } else {
        path.to_path_buf()
    };

    let root_dir = manifest_path
        .parent()
        .ok_or_else(|| CoreError::InvalidPath(manifest_path.display().to_string()))?
        .to_path_buf();

    let raw = fs::read_to_string(&manifest_path).map_err(|source| CoreError::Io {
        path: manifest_path.clone(),
        source,
    })?;
    let clean = raw.strip_prefix('\u{feff}').unwrap_or(&raw);

    let manifest: ProjectManifest = toml::from_str(clean).map_err(|source| CoreError::TomlParse {
        path: manifest_path.clone(),
        source,
    })?;

    Ok(LoadedProject {
        root_dir,
        manifest_path,
        manifest,
    })
}

impl LoadedProject {
    /// Löst einen Kapitel-Eintrag sicher relativ zum Projektordner auf (verhindert `..`-Traversal).
    pub fn resolve_chapter(&self, entry: &ChapterEntry) -> Result<PathBuf, CoreError> {
        let rel = Path::new(&entry.file);
        if rel.is_absolute() {
            return Err(CoreError::InvalidPath(format!(
                "Kapitelpfad darf nicht absolut sein: '{}'",
                entry.file
            )));
        }

        for component in rel.components() {
            match component {
                Component::ParentDir | Component::Prefix(_) | Component::RootDir => {
                    return Err(CoreError::InvalidPath(format!(
                        "Kapitelpfad verlässt den Projektordner: '{}'",
                        entry.file
                    )));
                }
                Component::CurDir | Component::Normal(_) => {}
            }
        }

        let candidate = self.root_dir.join(rel);
        if candidate.exists() && self.root_dir.exists() {
            let canon_root = self.root_dir.canonicalize().map_err(|source| CoreError::Io {
                path: self.root_dir.clone(),
                source,
            })?;
            let canon_file = candidate.canonicalize().map_err(|source| CoreError::Io {
                path: candidate.clone(),
                source,
            })?;
            if !canon_file.starts_with(&canon_root) {
                return Err(CoreError::InvalidPath(format!(
                    "Kapitelpfad zeigt außerhalb des Projekts: '{}'",
                    entry.file
                )));
            }
            return Ok(canon_file);
        }

        Ok(candidate)
    }
}
