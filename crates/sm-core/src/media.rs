use std::fs;
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::CoreError;

pub const IMAGES_DIR_NAME: &str = "bilder";
pub const DATA_DIR_NAME: &str = "daten";
pub const ALLOWED_IMAGE_EXTS: &[&str] = &["png", "jpg", "jpeg", "webp", "svg"];
pub const ALLOWED_CSV_EXTS: &[&str] = &["csv", "tsv"];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CsvPreview {
    pub rel_path: String,
    pub delimiter: String,
    pub total_rows: usize,
    pub rows: Vec<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CsvData {
    pub rel_path: String,
    pub delimiter: String,
    pub rows: Vec<Vec<String>>,
}

/// Erzeugt einen sauberen, kollisionsarmen Dateinamen-Stamm (ohne Sonderzeichen).
pub fn sanitize_filename(stem: &str) -> String {
    let mut out = String::new();
    let mut last_sep = false;

    for ch in stem.chars() {
        let lower = ch.to_lowercase().to_string();
        let mapped = match lower.as_str() {
            "ä" => "ae",
            "ö" => "oe",
            "ü" => "ue",
            "ß" => "ss",
            _ => lower.as_str(),
        };
        for mc in mapped.chars() {
            if mc.is_ascii_alphanumeric() {
                out.push(mc);
                last_sep = false;
            } else if (mc == '-' || mc == '_' || mc.is_whitespace()) && !last_sep && !out.is_empty()
            {
                out.push('_');
                last_sep = true;
            }
        }
    }

    let trimmed = out.trim_matches('_').to_string();
    if trimmed.is_empty() {
        "datei".to_string()
    } else {
        trimmed
    }
}

fn unique_target_path(dir: &Path, stem: &str, ext: &str) -> PathBuf {
    let clean_stem = sanitize_filename(stem);
    let clean_ext = ext.to_ascii_lowercase();
    let first = dir.join(format!("{clean_stem}.{clean_ext}"));
    if !first.exists() {
        return first;
    }
    let mut idx = 2usize;
    loop {
        let candidate = dir.join(format!("{clean_stem}_{idx}.{clean_ext}"));
        if !candidate.exists() {
            return candidate;
        }
        idx += 1;
    }
}

fn to_forward_slash_rel(root: &Path, file: &Path) -> Result<String, CoreError> {
    let canon_root = root.canonicalize().map_err(|source| CoreError::Io {
        path: root.to_path_buf(),
        source,
    })?;
    let canon_file = file.canonicalize().map_err(|source| CoreError::Io {
        path: file.to_path_buf(),
        source,
    })?;
    let rel = canon_file.strip_prefix(&canon_root).map_err(|_| {
        CoreError::InvalidPath(format!(
            "'{}' liegt nicht innerhalb von '{}'",
            file.display(),
            root.display()
        ))
    })?;
    let parts: Vec<String> = rel
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    Ok(parts.join("/"))
}

/// Löst einen relativen Pfad strikt innerhalb des aktiven Projektordners auf (Traversal-Schutz).
pub fn resolve_project_relative(project_dir: &Path, rel_path: &str) -> Result<PathBuf, CoreError> {
    let normalized = rel_path.trim_start_matches('/').replace('\\', "/");
    if normalized.is_empty() {
        return Err(CoreError::InvalidPath("Leerer relativer Pfad.".to_string()));
    }
    let rel = Path::new(&normalized);
    if rel.is_absolute() {
        return Err(CoreError::InvalidPath(format!(
            "Absoluter Pfad nicht erlaubt: '{rel_path}'"
        )));
    }
    for component in rel.components() {
        match component {
            Component::CurDir | Component::Normal(_) => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(CoreError::InvalidPath(format!(
                    "Pfad verlässt den Projektordner: '{rel_path}'"
                )));
            }
        }
    }

    let canon_root = project_dir.canonicalize().map_err(|source| CoreError::Io {
        path: project_dir.to_path_buf(),
        source,
    })?;
    let candidate = canon_root.join(rel);
    let canon_file = candidate.canonicalize().map_err(|source| CoreError::Io {
        path: candidate,
        source,
    })?;

    if !canon_file.starts_with(&canon_root) || !canon_file.is_file() {
        return Err(CoreError::InvalidPath(format!(
            "Pfad zeigt außerhalb des Projektordners: '{rel_path}'"
        )));
    }
    Ok(canon_file)
}

/// Kopiert eine Bilddatei kollisionsfrei nach `<project_dir>/bilder/` und gibt den relativen Pfad zurück.
/// Liegt die Datei bereits innerhalb von `bilder/`, wird sie ohne Duplikat wiederverwendet.
pub fn import_image(source_path: &Path, project_dir: &Path) -> Result<String, CoreError> {
    let ext = source_path
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    if !ALLOWED_IMAGE_EXTS.contains(&ext.as_str()) {
        return Err(CoreError::InvalidPath(format!(
            "Nicht unterstütztes Bildformat '.{ext}' (erlaubt: {}).",
            ALLOWED_IMAGE_EXTS.join(", ")
        )));
    }
    if !source_path.is_file() {
        return Err(CoreError::InvalidPath(format!(
            "Bilddatei nicht gefunden: '{}'",
            source_path.display()
        )));
    }

    let target_dir = project_dir.join(IMAGES_DIR_NAME);
    if !target_dir.exists() {
        fs::create_dir_all(&target_dir).map_err(|source| CoreError::Io {
            path: target_dir.clone(),
            source,
        })?;
    }

    // Bereits im Projekt-Bilderordner -> nicht duplizieren
    if let (Ok(canon_src), Ok(canon_img_dir)) = (source_path.canonicalize(), target_dir.canonicalize()) {
        if canon_src.starts_with(&canon_img_dir) {
            return to_forward_slash_rel(project_dir, &canon_src);
        }
    }

    let stem = source_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("bild");
    let dest = unique_target_path(&target_dir, stem, &ext);
    fs::copy(source_path, &dest).map_err(|source| CoreError::Io {
        path: dest.clone(),
        source,
    })?;

    to_forward_slash_rel(project_dir, &dest)
}

/// Erkennt das wahrscheinlichste Trennzeichen (`;`, `,` oder `\t`) außerhalb von Anführungszeichen.
pub fn detect_csv_delimiter(sample: &str) -> char {
    let clean = sample.strip_prefix('\u{feff}').unwrap_or(sample);
    let mut scores = [(';', 0usize), (',', 0usize), ('\t', 0usize)];

    for line in clean.lines().take(10) {
        if line.trim().is_empty() {
            continue;
        }
        let mut in_quotes = false;
        for ch in line.chars() {
            if ch == '"' {
                in_quotes = !in_quotes;
            } else if !in_quotes {
                for (delim, count) in &mut scores {
                    if ch == *delim {
                        *count += 1;
                    }
                }
            }
        }
    }

    let mut best = ';';
    let mut best_score = scores[0].1;
    for (delim, count) in scores.into_iter().skip(1) {
        if count > best_score {
            best = delim;
            best_score = count;
        }
    }
    best
}

/// Parst UTF-8-CSV/TSV (RFC-4180-kompatibel inkl. Anführungszeichen & escaped `""`).
pub fn parse_csv(content: &str, delimiter: char) -> Vec<Vec<String>> {
    let clean = content.strip_prefix('\u{feff}').unwrap_or(content);
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    let mut chars = clean.chars().peekable();

    while let Some(ch) = chars.next() {
        if in_quotes {
            if ch == '"' {
                if chars.peek() == Some(&'"') {
                    field.push('"');
                    chars.next();
                } else {
                    in_quotes = false;
                }
            } else {
                field.push(ch);
            }
        } else if ch == '"' && field.is_empty() {
            in_quotes = true;
        } else if ch == delimiter {
            row.push(std::mem::take(&mut field));
        } else if ch == '\n' {
            row.push(std::mem::take(&mut field));
            if !(row.len() == 1 && row[0].is_empty() && chars.peek().is_none()) {
                rows.push(std::mem::take(&mut row));
            } else {
                row.clear();
            }
        } else if ch == '\r' {
            if chars.peek() == Some(&'\n') {
                chars.next();
            }
            row.push(std::mem::take(&mut field));
            rows.push(std::mem::take(&mut row));
        } else {
            field.push(ch);
        }
    }

    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }

    rows
}

/// Serialisiert Zeilen zurück in reines UTF-8-CSV/TSV.
pub fn serialize_csv(rows: &[Vec<String>], delimiter: char) -> String {
    let mut out = String::new();
    for row in rows {
        for (i, cell) in row.iter().enumerate() {
            if i > 0 {
                out.push(delimiter);
            }
            let needs_quotes = cell.contains(delimiter)
                || cell.contains('"')
                || cell.contains('\n')
                || cell.contains('\r');
            if needs_quotes {
                out.push('"');
                for ch in cell.chars() {
                    if ch == '"' {
                        out.push('"');
                    }
                    out.push(ch);
                }
                out.push('"');
            } else {
                out.push_str(cell);
            }
        }
        out.push('\n');
    }
    out
}

fn read_csv_file_with_delim(path: &Path) -> Result<(char, Vec<Vec<String>>), CoreError> {
    let raw = fs::read_to_string(path).map_err(|source| CoreError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    let delim = if ext == "tsv" {
        '\t'
    } else {
        detect_csv_delimiter(&raw)
    };
    let rows = parse_csv(&raw, delim);
    Ok((delim, rows))
}

/// Kopiert eine `.csv`/`.tsv`-Datei kollisionsfrei nach `<project_dir>/daten/` und liefert eine Vorschau.
pub fn import_csv(source_path: &Path, project_dir: &Path) -> Result<CsvPreview, CoreError> {
    let ext = source_path
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    if !ALLOWED_CSV_EXTS.contains(&ext.as_str()) {
        return Err(CoreError::InvalidPath(format!(
            "Nicht unterstütztes Tabellenformat '.{ext}' (erlaubt: csv, tsv)."
        )));
    }
    if !source_path.is_file() {
        return Err(CoreError::InvalidPath(format!(
            "CSV-Datei nicht gefunden: '{}'",
            source_path.display()
        )));
    }

    let target_dir = project_dir.join(DATA_DIR_NAME);
    if !target_dir.exists() {
        fs::create_dir_all(&target_dir).map_err(|source| CoreError::Io {
            path: target_dir.clone(),
            source,
        })?;
    }

    let dest = if let (Ok(canon_src), Ok(canon_data_dir)) = (source_path.canonicalize(), target_dir.canonicalize()) {
        if canon_src.starts_with(&canon_data_dir) {
            canon_src
        } else {
            let stem = source_path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("daten");
            let d = unique_target_path(&target_dir, stem, &ext);
            fs::copy(source_path, &d).map_err(|source| CoreError::Io {
                path: d.clone(),
                source,
            })?;
            d
        }
    } else {
        let stem = source_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("daten");
        let d = unique_target_path(&target_dir, stem, &ext);
        fs::copy(source_path, &d).map_err(|source| CoreError::Io {
            path: d.clone(),
            source,
        })?;
        d
    };

    let rel_path = to_forward_slash_rel(project_dir, &dest)?;
    let (delim, rows) = read_csv_file_with_delim(&dest)?;
    let total_rows = rows.len();
    Ok(CsvPreview {
        rel_path,
        delimiter: delim.to_string(),
        total_rows,
        rows: rows.into_iter().take(5).collect(),
    })
}

pub fn read_csv_preview(
    project_dir: &Path,
    rel_path: &str,
    max_rows: usize,
) -> Result<CsvPreview, CoreError> {
    let abs = resolve_project_relative(project_dir, rel_path)?;
    let (delim, rows) = read_csv_file_with_delim(&abs)?;
    let total_rows = rows.len();
    Ok(CsvPreview {
        rel_path: rel_path.to_string(),
        delimiter: delim.to_string(),
        total_rows,
        rows: rows.into_iter().take(max_rows.max(1)).collect(),
    })
}

pub fn read_csv_full(project_dir: &Path, rel_path: &str) -> Result<CsvData, CoreError> {
    let abs = resolve_project_relative(project_dir, rel_path)?;
    let (delim, rows) = read_csv_file_with_delim(&abs)?;
    Ok(CsvData {
        rel_path: rel_path.to_string(),
        delimiter: delim.to_string(),
        rows,
    })
}

/// Speichert eine CSV/TSV-Datei strikt innerhalb des aktiven Projektordners (legt Unterordner bei Bedarf an).
pub fn write_csv_full(
    project_dir: &Path,
    rel_path: &str,
    rows: &[Vec<String>],
    delimiter: char,
) -> Result<(), CoreError> {
    let normalized = rel_path.trim_start_matches('/').replace('\\', "/");
    if normalized.is_empty() {
        return Err(CoreError::InvalidPath("Leerer CSV-Pfad.".to_string()));
    }
    let rel = Path::new(&normalized);
    if rel.is_absolute()
        || rel.components().any(|c| {
            matches!(
                c,
                Component::ParentDir | Component::RootDir | Component::Prefix(_)
            )
        })
    {
        return Err(CoreError::InvalidPath(format!(
            "Unsicherer CSV-Pfad: '{rel_path}'"
        )));
    }

    let canon_root = project_dir.canonicalize().map_err(|source| CoreError::Io {
        path: project_dir.to_path_buf(),
        source,
    })?;
    let target = canon_root.join(rel);
    if let Some(parent) = target.parent() {
        if !parent.exists() {
            fs::create_dir_all(parent).map_err(|source| CoreError::Io {
                path: parent.to_path_buf(),
                source,
            })?;
        }
        let canon_parent = parent.canonicalize().map_err(|source| CoreError::Io {
            path: parent.to_path_buf(),
            source,
        })?;
        if !canon_parent.starts_with(&canon_root) {
            return Err(CoreError::InvalidPath(format!(
                "CSV-Zielordner liegt außerhalb des Projekts: '{rel_path}'"
            )));
        }
    }

    let content = serialize_csv(rows, delimiter);
    fs::write(&target, content.as_bytes()).map_err(|source| CoreError::Io {
        path: target,
        source,
    })
}
