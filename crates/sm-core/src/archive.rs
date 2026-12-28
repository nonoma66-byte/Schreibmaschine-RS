use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};

use serde::Serialize;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::error::CoreError;
use crate::project::{load_project, LoadedProject, PROJECT_MANIFEST_NAME};

const MAX_ZIP_ENTRIES: usize = 10_000;
const PROJECT_EXCLUDED_DIRS: &[&str] = &[".snapshots", ".sm-staging", ".git", "target", "node_modules"];
const IGNORED_FILES: &[&str] = &[".DS_Store", "Thumbs.db"];

#[derive(Debug, Clone, Serialize)]
pub struct ZipSummary {
    pub file_count: usize,
    pub total_bytes: u64,
}

fn validate_safe_rel_path(raw: &str) -> Result<PathBuf, CoreError> {
    if raw.is_empty() || raw.contains('\0') {
        return Err(CoreError::InvalidPath(
            "Archivpfad darf nicht leer sein oder Null-Bytes enthalten.".to_string(),
        ));
    }
    let normalized = raw.replace('\\', "/");
    if normalized.starts_with('/') {
        return Err(CoreError::InvalidPath(format!(
            "Absoluter Archivpfad blockiert (Zip-Slip-Schutz): '{raw}'"
        )));
    }
    let mut clean = PathBuf::new();
    for component in Path::new(&normalized).components() {
        match component {
            Component::CurDir => {}
            Component::Normal(part) => clean.push(part),
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(CoreError::InvalidPath(format!(
                    "Unsicherer Archivpfad blockiert (Zip-Slip-Schutz): '{raw}'"
                )));
            }
        }
    }
    Ok(clean)
}

fn collect_files_recursive(
    base_canon: &Path,
    dir: &Path,
    exclude_dirs: &[&str],
    out: &mut Vec<(PathBuf, String)>,
) -> Result<(), CoreError> {
    let entries = fs::read_dir(dir).map_err(|source| CoreError::Io {
        path: dir.to_path_buf(),
        source,
    })?;

    let mut sorted: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    sorted.sort();

    for path in sorted {
        let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
        if name.is_empty() {
            continue;
        }
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if meta.file_type().is_symlink() {
            continue;
        }
        if meta.is_dir() {
            if exclude_dirs.iter().any(|ex| *ex == name) {
                continue;
            }
            collect_files_recursive(base_canon, &path, exclude_dirs, out)?;
        } else if meta.is_file() {
            if IGNORED_FILES.iter().any(|ig| ig.eq_ignore_ascii_case(name)) {
                continue;
            }
            let Ok(canon_file) = path.canonicalize() else {
                continue;
            };
            if !canon_file.starts_with(base_canon) {
                continue;
            }
            let rel = canon_file
                .strip_prefix(base_canon)
                .map_err(|_| CoreError::InvalidPath(path.display().to_string()))?;
            let rel_str = rel
                .components()
                .map(|c| c.as_os_str().to_string_lossy())
                .collect::<Vec<_>>()
                .join("/");
            out.push((canon_file, rel_str));
        }
    }
    Ok(())
}

/// Packt ein Verzeichnis atomar in eine ZIP-Datei und überspringt `exclude_dirs`.
pub fn create_zip_from_dir(
    source_dir: &Path,
    zip_path: &Path,
    exclude_dirs: &[&str],
) -> Result<ZipSummary, CoreError> {
    if !source_dir.is_dir() {
        return Err(CoreError::InvalidPath(format!(
            "Quellordner existiert nicht: '{}'",
            source_dir.display()
        )));
    }
    let canon_source = source_dir.canonicalize().map_err(|source| CoreError::Io {
        path: source_dir.to_path_buf(),
        source,
    })?;

    if let Some(parent) = zip_path.parent() {
        if !parent.as_os_str().is_empty() && !parent.exists() {
            fs::create_dir_all(parent).map_err(|source| CoreError::Io {
                path: parent.to_path_buf(),
                source,
            })?;
        }
    }

    let mut files = Vec::new();
    collect_files_recursive(&canon_source, &canon_source, exclude_dirs, &mut files)?;

    let tmp_path = zip_path.with_extension("zip.tmp");
    let file = File::create(&tmp_path).map_err(|source| CoreError::Io {
        path: tmp_path.clone(),
        source,
    })?;
    let mut writer = ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

    let mut total_bytes = 0u64;
    let mut buf = Vec::new();
    for (abs_path, rel_name) in &files {
        writer
            .start_file(rel_name, options)
            .map_err(|e| CoreError::InvalidPath(format!("ZIP-Eintrag fehlgeschlagen: {e}")))?;
        buf.clear();
        let mut f = File::open(abs_path).map_err(|source| CoreError::Io {
            path: abs_path.clone(),
            source,
        })?;
        f.read_to_end(&mut buf).map_err(|source| CoreError::Io {
            path: abs_path.clone(),
            source,
        })?;
        writer.write_all(&buf).map_err(|source| CoreError::Io {
            path: tmp_path.clone(),
            source,
        })?;
        total_bytes += buf.len() as u64;
    }

    writer
        .finish()
        .map_err(|e| CoreError::InvalidPath(format!("ZIP-Abschluss fehlgeschlagen: {e}")))?;

    if zip_path.exists() {
        let _ = fs::remove_file(zip_path);
    }
    fs::rename(&tmp_path, zip_path).map_err(|source| CoreError::Io {
        path: zip_path.to_path_buf(),
        source,
    })?;

    Ok(ZipSummary {
        file_count: files.len(),
        total_bytes,
    })
}

/// Entpackt eine ZIP-Datei mit striktem Zip-Slip- und Symlink-Schutz in `target_dir`.
pub fn extract_zip_safe(zip_path: &Path, target_dir: &Path) -> Result<Vec<PathBuf>, CoreError> {
    fs::create_dir_all(target_dir).map_err(|source| CoreError::Io {
        path: target_dir.to_path_buf(),
        source,
    })?;
    let canon_target = target_dir.canonicalize().map_err(|source| CoreError::Io {
        path: target_dir.to_path_buf(),
        source,
    })?;

    let file = File::open(zip_path).map_err(|source| CoreError::Io {
        path: zip_path.to_path_buf(),
        source,
    })?;
    let mut archive = ZipArchive::new(file)
        .map_err(|e| CoreError::InvalidPath(format!("Ungültiges ZIP-Archiv: {e}")))?;

    if archive.len() > MAX_ZIP_ENTRIES {
        return Err(CoreError::InvalidPath(format!(
            "ZIP-Archiv überschreitet das Limit von {MAX_ZIP_ENTRIES} Einträgen."
        )));
    }

    let mut extracted = Vec::new();
    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| CoreError::InvalidPath(format!("ZIP-Eintrag nicht lesbar: {e}")))?;

        let raw_name = entry.name().to_string();
        if let Some(mode) = entry.unix_mode() {
            if (mode & 0o170000) == 0o120000 {
                return Err(CoreError::InvalidPath(format!(
                    "Symlink im ZIP-Archiv blockiert: '{raw_name}'"
                )));
            }
        }
        let rel = validate_safe_rel_path(&raw_name)?;
        if entry.enclosed_name().is_none() {
            return Err(CoreError::InvalidPath(format!(
                "Unsicherer ZIP-Pfad blockiert (Zip-Slip-Schutz): '{raw_name}'"
            )));
        }
        if rel.as_os_str().is_empty() {
            continue;
        }

        let out_path = canon_target.join(&rel);
        if entry.is_dir() {
            fs::create_dir_all(&out_path).map_err(|source| CoreError::Io {
                path: out_path.clone(),
                source,
            })?;
            let canon_out = out_path.canonicalize().map_err(|source| CoreError::Io {
                path: out_path.clone(),
                source,
            })?;
            if !canon_out.starts_with(&canon_target) {
                return Err(CoreError::InvalidPath(format!(
                    "Zielordner verlässt Archiv-Wurzel: '{raw_name}'"
                )));
            }
            continue;
        }

        if let Some(parent) = out_path.parent() {
            fs::create_dir_all(parent).map_err(|source| CoreError::Io {
                path: parent.to_path_buf(),
                source,
            })?;
            let canon_parent = parent.canonicalize().map_err(|source| CoreError::Io {
                path: parent.to_path_buf(),
                source,
            })?;
            if !canon_parent.starts_with(&canon_target) {
                return Err(CoreError::InvalidPath(format!(
                    "Zieldatei verlässt Archiv-Wurzel: '{raw_name}'"
                )));
            }
        }

        let mut out_file = File::create(&out_path).map_err(|source| CoreError::Io {
            path: out_path.clone(),
            source,
        })?;
        io::copy(&mut entry, &mut out_file).map_err(|source| CoreError::Io {
            path: out_path.clone(),
            source,
        })?;
        extracted.push(out_path);
    }

    Ok(extracted)
}

/// Listet alle sicheren Dateinamen eines ZIP-Archivs.
pub fn list_zip_entries(zip_path: &Path) -> Result<Vec<String>, CoreError> {
    let file = File::open(zip_path).map_err(|source| CoreError::Io {
        path: zip_path.to_path_buf(),
        source,
    })?;
    let mut archive = ZipArchive::new(file)
        .map_err(|e| CoreError::InvalidPath(format!("Ungültiges ZIP-Archiv: {e}")))?;

    let mut out = Vec::new();
    for i in 0..archive.len() {
        let entry = archive
            .by_index(i)
            .map_err(|e| CoreError::InvalidPath(format!("ZIP-Eintrag nicht lesbar: {e}")))?;
        if entry.is_dir() {
            continue;
        }
        let name = entry.name().replace('\\', "/");
        if validate_safe_rel_path(&name).is_ok() {
            out.push(name);
        }
    }
    out.sort();
    Ok(out)
}

/// Entpackt eine einzelne Datei aus einem ZIP-Archiv sicher nach `dest_path`.
pub fn extract_single_file_safe(
    zip_path: &Path,
    rel_file: &str,
    dest_path: &Path,
) -> Result<(), CoreError> {
    let clean = validate_safe_rel_path(rel_file)?;
    let target_name = clean
        .components()
        .map(|c| c.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/");

    let file = File::open(zip_path).map_err(|source| CoreError::Io {
        path: zip_path.to_path_buf(),
        source,
    })?;
    let mut archive = ZipArchive::new(file)
        .map_err(|e| CoreError::InvalidPath(format!("Ungültiges ZIP-Archiv: {e}")))?;

    let mut entry = archive.by_name(&target_name).map_err(|_| {
        CoreError::InvalidPath(format!("Datei '{target_name}' nicht im Archiv gefunden."))
    })?;
    if entry.is_dir() {
        return Err(CoreError::InvalidPath(format!(
            "'{target_name}' ist ein Verzeichnis, keine Datei."
        )));
    }
    if let Some(parent) = dest_path.parent() {
        fs::create_dir_all(parent).map_err(|source| CoreError::Io {
            path: parent.to_path_buf(),
            source,
        })?;
    }
    let mut out_file = File::create(dest_path).map_err(|source| CoreError::Io {
        path: dest_path.to_path_buf(),
        source,
    })?;
    io::copy(&mut entry, &mut out_file).map_err(|source| CoreError::Io {
        path: dest_path.to_path_buf(),
        source,
    })?;
    Ok(())
}

/// Packt eine explizite Liste aus `(relativer_pfad, bytes)` atomar in eine ZIP-Datei (mit Zip-Slip-Schutz).
pub fn create_zip_from_entries(
    zip_path: &Path,
    entries: &[(String, Vec<u8>)],
) -> Result<ZipSummary, CoreError> {
    if entries.len() > MAX_ZIP_ENTRIES {
        return Err(CoreError::InvalidPath(format!(
            "ZIP-Archiv überschreitet das Limit von {MAX_ZIP_ENTRIES} Einträgen."
        )));
    }
    if let Some(parent) = zip_path.parent() {
        if !parent.as_os_str().is_empty() && !parent.exists() {
            fs::create_dir_all(parent).map_err(|source| CoreError::Io {
                path: parent.to_path_buf(),
                source,
            })?;
        }
    }

    let tmp_path = zip_path.with_extension("zip.tmp");
    let file = File::create(&tmp_path).map_err(|source| CoreError::Io {
        path: tmp_path.clone(),
        source,
    })?;
    let mut writer = ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

    let mut total_bytes = 0u64;
    let mut file_count = 0usize;
    let mut seen = std::collections::HashSet::new();

    for (raw_rel, bytes) in entries {
        let clean = validate_safe_rel_path(raw_rel)?;
        if clean.as_os_str().is_empty() {
            continue;
        }
        let rel_name = clean
            .components()
            .map(|c| c.as_os_str().to_string_lossy())
            .collect::<Vec<_>>()
            .join("/");
        if !seen.insert(rel_name.to_ascii_lowercase()) {
            continue;
        }
        writer
            .start_file(&rel_name, options)
            .map_err(|e| CoreError::InvalidPath(format!("ZIP-Eintrag fehlgeschlagen: {e}")))?;
        writer.write_all(bytes).map_err(|source| CoreError::Io {
            path: tmp_path.clone(),
            source,
        })?;
        total_bytes += bytes.len() as u64;
        file_count += 1;
    }

    writer
        .finish()
        .map_err(|e| CoreError::InvalidPath(format!("ZIP-Abschluss fehlgeschlagen: {e}")))?;

    if zip_path.exists() {
        let _ = fs::remove_file(zip_path);
    }
    fs::rename(&tmp_path, zip_path).map_err(|source| CoreError::Io {
        path: zip_path.to_path_buf(),
        source,
    })?;

    Ok(ZipSummary {
        file_count,
        total_bytes,
    })
}

/// Exportiert ein gesamtes Projekt als `.zip` (ohne `.snapshots/`, Staging- und Build-Ordner).
pub fn export_project_zip(project_dir: &Path, target_zip: &Path) -> Result<ZipSummary, CoreError> {
    create_zip_from_dir(project_dir, target_zip, PROJECT_EXCLUDED_DIRS)
}

/// Importiert ein Projekt-ZIP sicher in `target_dir`, prüft auf `projekt.toml` und lädt es.
pub fn import_project_zip(zip_path: &Path, target_dir: &Path) -> Result<LoadedProject, CoreError> {
    extract_zip_safe(zip_path, target_dir)?;

    let direct_manifest = target_dir.join(PROJECT_MANIFEST_NAME);
    if direct_manifest.is_file() {
        return load_project(&direct_manifest);
    }

    // Falls das ZIP einen einzelnen Top-Level-Projektordner enthält
    if let Ok(entries) = fs::read_dir(target_dir) {
        let dirs: Vec<PathBuf> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .collect();
        if dirs.len() == 1 {
            let nested = dirs[0].join(PROJECT_MANIFEST_NAME);
            if nested.is_file() {
                return load_project(&nested);
            }
        }
    }

    Err(CoreError::InvalidPath(format!(
        "Das ZIP-Archiv enthält keine '{PROJECT_MANIFEST_NAME}'."
    )))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::create_project;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn tmp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let dir = std::env::temp_dir().join(format!("sm_archive_{label}_{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn project_zip_roundtrip_excludes_snapshots() {
        let root = tmp_dir("roundtrip");
        let src = root.join("src");
        let dst = root.join("dst");
        let zip_path = root.join("export.zip");

        create_project(&src, "Archiv-Test", "Autor", Some("taschenbuch")).unwrap();
        fs::create_dir_all(src.join(".snapshots")).unwrap();
        fs::write(src.join(".snapshots").join("old.zip"), b"ignore me").unwrap();

        let summary = export_project_zip(&src, &zip_path).unwrap();
        assert!(summary.file_count >= 2);
        let entries = list_zip_entries(&zip_path).unwrap();
        assert!(!entries.iter().any(|e| e.contains(".snapshots")));
        assert!(entries.iter().any(|e| e == "projekt.toml"));

        let imported = import_project_zip(&zip_path, &dst).unwrap();
        assert_eq!(imported.manifest.project.title, "Archiv-Test");
        assert!(!dst.join(".snapshots").exists());

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn extract_zip_safe_blocks_zip_slip() {
        let root = tmp_dir("zipslip");
        let zip_path = root.join("evil.zip");
        let target = root.join("target");
        {
            let f = File::create(&zip_path).unwrap();
            let mut w = ZipWriter::new(f);
            w.start_file("../evil.txt", SimpleFileOptions::default()).unwrap();
            w.write_all(b"boom").unwrap();
            w.finish().unwrap();
        }

        assert!(extract_zip_safe(&zip_path, &target).is_err());
        assert!(!root.join("evil.txt").exists());
        let _ = fs::remove_dir_all(&root);
    }
}
