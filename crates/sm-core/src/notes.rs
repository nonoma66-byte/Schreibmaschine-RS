//! Reine UTF-8-Klartext-Notizen unter `<projekt>/notizen/` bzw. `<data_dir>/notizen/`.

use std::fs;
use std::path::{Component, Path, PathBuf};

use serde::Serialize;

use crate::error::CoreError;

pub const NOTES_DIR_NAME: &str = "notizen";
pub const ALLOWED_NOTE_EXTS: &[&str] = &["txt", "md", "typ"];

#[derive(Debug, Clone, Serialize)]
pub struct NoteEntry {
    pub name: String,
    pub path: String,
    pub size_bytes: u64,
}

fn is_allowed_ext(path: &Path) -> bool {
    path.extension()
        .and_then(|s| s.to_str())
        .is_some_and(|ext| ALLOWED_NOTE_EXTS.contains(&ext.to_ascii_lowercase().as_str()))
}

fn resolve_note_path(
    notes_dir: &Path,
    name: &str,
    ensure_default_ext: bool,
) -> Result<(String, PathBuf), CoreError> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(CoreError::InvalidPath(
            "Der Notizname darf nicht leer sein.".to_string(),
        ));
    }
    if trimmed.contains('/') || trimmed.contains('\\') || trimmed.contains("..") {
        return Err(CoreError::InvalidPath(format!(
            "Ungültiger Notizname '{trimmed}': Unterordner und '..' sind nicht erlaubt."
        )));
    }

    let normalized = if ensure_default_ext && Path::new(trimmed).extension().is_none() {
        format!("{trimmed}.txt")
    } else {
        trimmed.to_string()
    };

    let rel = Path::new(&normalized);
    if rel.is_absolute() {
        return Err(CoreError::InvalidPath(format!(
            "Ungültiger Notizname '{normalized}'."
        )));
    }
    let mut comps = rel.components();
    if !matches!((comps.next(), comps.next()), (Some(Component::Normal(_)), None)) {
        return Err(CoreError::InvalidPath(format!(
            "Ungültiger Notizname '{normalized}'."
        )));
    }
    if !is_allowed_ext(rel) {
        return Err(CoreError::InvalidPath(format!(
            "Erlaubte Notiz-Endungen sind: {}.",
            ALLOWED_NOTE_EXTS.join(", ")
        )));
    }

    Ok((normalized.clone(), notes_dir.join(rel)))
}

/// Listet alle Klartext-Notizen (`.txt`, `.md`, `.typ`) in einem Notizen-Ordner auf.
pub fn list_notes(notes_dir: &Path) -> Result<Vec<NoteEntry>, CoreError> {
    if !notes_dir.is_dir() {
        return Ok(Vec::new());
    }
    let entries = fs::read_dir(notes_dir).map_err(|source| CoreError::Io {
        path: notes_dir.to_path_buf(),
        source,
    })?;

    let mut notes = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() || !is_allowed_ext(&path) {
            continue;
        }
        let name = match path.file_name().and_then(|s| s.to_str()) {
            Some(n) => n.to_string(),
            None => continue,
        };
        let size_bytes = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        notes.push(NoteEntry {
            name,
            path: path.to_string_lossy().into_owned(),
            size_bytes,
        });
    }

    notes.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(notes)
}

/// Liest eine Notiz als UTF-8 (entfernt optionales BOM).
pub fn read_note(notes_dir: &Path, name: &str) -> Result<String, CoreError> {
    let (_, path) = resolve_note_path(notes_dir, name, false)?;
    let raw = fs::read_to_string(&path).map_err(|source| CoreError::Io { path, source })?;
    Ok(raw.strip_prefix('\u{feff}').unwrap_or(&raw).to_string())
}

/// Schreibt (oder erstellt) eine Klartext-Notiz als UTF-8.
pub fn write_note(notes_dir: &Path, name: &str, content: &str) -> Result<NoteEntry, CoreError> {
    let (clean_name, path) = resolve_note_path(notes_dir, name, true)?;
    if !notes_dir.exists() {
        fs::create_dir_all(notes_dir).map_err(|source| CoreError::Io {
            path: notes_dir.to_path_buf(),
            source,
        })?;
    }
    let bytes = content.as_bytes();
    fs::write(&path, bytes).map_err(|source| CoreError::Io {
        path: path.clone(),
        source,
    })?;
    Ok(NoteEntry {
        name: clean_name,
        path: path.to_string_lossy().into_owned(),
        size_bytes: bytes.len() as u64,
    })
}

/// Benennt eine Notiz um (verweigert Überschreiben einer bereits existierenden Zieldatei).
pub fn rename_note(
    notes_dir: &Path,
    old_name: &str,
    new_name: &str,
) -> Result<NoteEntry, CoreError> {
    let (_, old_path) = resolve_note_path(notes_dir, old_name, false)?;
    let (clean_new, new_path) = resolve_note_path(notes_dir, new_name, true)?;
    if !old_path.is_file() {
        return Err(CoreError::InvalidPath(format!(
            "Notiz '{old_name}' nicht gefunden."
        )));
    }
    if old_path != new_path && new_path.exists() {
        return Err(CoreError::InvalidPath(format!(
            "Eine Notiz namens '{clean_new}' existiert bereits."
        )));
    }
    if old_path != new_path {
        fs::rename(&old_path, &new_path).map_err(|source| CoreError::Io {
            path: new_path.clone(),
            source,
        })?;
    }
    let size_bytes = fs::metadata(&new_path).map(|m| m.len()).unwrap_or(0);
    Ok(NoteEntry {
        name: clean_new,
        path: new_path.to_string_lossy().into_owned(),
        size_bytes,
    })
}

/// Löscht eine Notiz aus dem Notizen-Ordner.
pub fn delete_note(notes_dir: &Path, name: &str) -> Result<(), CoreError> {
    let (_, path) = resolve_note_path(notes_dir, name, false)?;
    if !path.is_file() {
        return Ok(());
    }
    fs::remove_file(&path).map_err(|source| CoreError::Io { path, source })
}
