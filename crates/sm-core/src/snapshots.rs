use std::fs;
use std::path::{Path, PathBuf};

use chrono::Local;
use serde::{Deserialize, Serialize};

use crate::archive::{
    create_zip_from_dir, extract_single_file_safe, extract_zip_safe, list_zip_entries,
};
use crate::error::CoreError;
use crate::settings::validate_id;

pub const SNAPSHOTS_DIR_NAME: &str = ".snapshots";
const SNAPSHOT_EXCLUDED_DIRS: &[&str] = &[".snapshots", ".sm-staging", ".git", "target", "node_modules"];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotInfo {
    pub id: String,
    pub created_at: String,
    pub reason: String,
    pub size_bytes: u64,
    pub file_count: usize,
}

fn snapshots_dir(project_dir: &Path) -> PathBuf {
    project_dir.join(SNAPSHOTS_DIR_NAME)
}

fn sanitize_reason(reason: &str) -> String {
    let clean: String = reason
        .trim()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = clean.trim_matches('_');
    if trimmed.is_empty() {
        "manual".to_string()
    } else {
        trimmed.chars().take(24).collect()
    }
}

fn prune_snapshots(dir: &Path, max_keep: usize) -> Result<(), CoreError> {
    if max_keep == 0 || !dir.is_dir() {
        return Ok(());
    }
    let mut zips: Vec<PathBuf> = fs::read_dir(dir)
        .map_err(|source| CoreError::Io {
            path: dir.to_path_buf(),
            source,
        })?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("zip"))
        .collect();
    zips.sort();
    while zips.len() > max_keep {
        if let Some(oldest) = zips.first() {
            let _ = fs::remove_file(oldest);
            let _ = fs::remove_file(oldest.with_extension("toml"));
        }
        zips.remove(0);
    }
    Ok(())
}

/// Erstellt einen kompakten Projekt-Snapshot unter `<projekt>/.snapshots/` und rotiert alte Stände weg.
pub fn create_snapshot(
    project_dir: &Path,
    reason: &str,
    max_keep: usize,
) -> Result<SnapshotInfo, CoreError> {
    let dir = snapshots_dir(project_dir);
    fs::create_dir_all(&dir).map_err(|source| CoreError::Io {
        path: dir.clone(),
        source,
    })?;

    let now = Local::now();
    let safe_reason = sanitize_reason(reason);
    let base_id = format!("{}_{}", now.format("%Y%m%d_%H%M%S_%3f"), safe_reason);
    let mut id = base_id.clone();
    let mut seq = 1u32;
    while dir.join(format!("{id}.zip")).exists() {
        id = format!("{base_id}_{seq}");
        seq += 1;
    }

    let zip_path = dir.join(format!("{id}.zip"));
    let summary = create_zip_from_dir(project_dir, &zip_path, SNAPSHOT_EXCLUDED_DIRS)?;
    let size_bytes = fs::metadata(&zip_path).map(|m| m.len()).unwrap_or(0);

    let info = SnapshotInfo {
        id: id.clone(),
        created_at: now.format("%Y-%m-%d %H:%M:%S").to_string(),
        reason: reason.trim().to_string(),
        size_bytes,
        file_count: summary.file_count,
    };

    let meta_path = dir.join(format!("{id}.toml"));
    if let Ok(raw) = toml::to_string_pretty(&info) {
        let _ = fs::write(meta_path, raw.as_bytes());
    }

    prune_snapshots(&dir, max_keep.max(1))?;
    Ok(info)
}

/// Erstellt nur dann einen Auto-Snapshot, wenn der letzte Snapshot älter als `min_interval_sec` ist.
pub fn maybe_create_auto_snapshot(
    project_dir: &Path,
    min_interval_sec: u64,
    max_keep: usize,
) -> Result<Option<SnapshotInfo>, CoreError> {
    let dir = snapshots_dir(project_dir);
    if dir.is_dir() {
        let mut newest_time = None;
        if let Ok(entries) = fs::read_dir(&dir) {
            for e in entries.flatten() {
                let p = e.path();
                if p.extension().and_then(|s| s.to_str()) != Some("zip") {
                    continue;
                }
                if let Ok(modified) = fs::metadata(&p).and_then(|m| m.modified()) {
                    if newest_time.is_none_or(|t| modified > t) {
                        newest_time = Some(modified);
                    }
                }
            }
        }
        if let Some(last) = newest_time {
            if let Ok(elapsed) = last.elapsed() {
                if elapsed.as_secs() < min_interval_sec {
                    return Ok(None);
                }
            }
        }
    }
    let created = create_snapshot(project_dir, "auto", max_keep)?;
    Ok(Some(created))
}

/// Listet alle Snapshots (neueste zuerst).
pub fn list_snapshots(project_dir: &Path) -> Result<Vec<SnapshotInfo>, CoreError> {
    let dir = snapshots_dir(project_dir);
    if !dir.is_dir() {
        return Ok(Vec::new());
    }

    let mut items = Vec::new();
    for entry in fs::read_dir(&dir).map_err(|source| CoreError::Io {
        path: dir.clone(),
        source,
    })?.flatten()
    {
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("zip") {
            continue;
        }
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        let meta_path = path.with_extension("toml");
        if let Ok(raw) = fs::read_to_string(&meta_path) {
            if let Ok(info) = toml::from_str::<SnapshotInfo>(&raw) {
                items.push(info);
                continue;
            }
        }
        let size_bytes = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        let file_count = list_zip_entries(&path).map(|v| v.len()).unwrap_or(0);
        items.push(SnapshotInfo {
            id: stem.to_string(),
            created_at: stem.to_string(),
            reason: "snapshot".to_string(),
            size_bytes,
            file_count,
        });
    }

    items.sort_by(|a, b| b.id.cmp(&a.id));
    Ok(items)
}

/// Listet die Dateien innerhalb eines Snapshots.
pub fn list_snapshot_files(
    project_dir: &Path,
    snapshot_id: &str,
) -> Result<Vec<String>, CoreError> {
    validate_id(snapshot_id)?;
    let zip_path = snapshots_dir(project_dir).join(format!("{snapshot_id}.zip"));
    if !zip_path.is_file() {
        return Err(CoreError::InvalidPath(format!(
            "Snapshot '{snapshot_id}' nicht gefunden."
        )));
    }
    list_zip_entries(&zip_path)
}

/// Stellt eine einzelne Datei oder das gesamte Projekt aus einem Snapshot wieder her.
/// Legt vorher automatisch einen Sicherheits-Snapshot (`before_restore`) an.
pub fn restore_snapshot(
    project_dir: &Path,
    snapshot_id: &str,
    single_file: Option<&str>,
    max_keep: usize,
) -> Result<SnapshotInfo, CoreError> {
    validate_id(snapshot_id)?;
    let zip_path = snapshots_dir(project_dir).join(format!("{snapshot_id}.zip"));
    if !zip_path.is_file() {
        return Err(CoreError::InvalidPath(format!(
            "Snapshot '{snapshot_id}' nicht gefunden."
        )));
    }

    let safety = create_snapshot(project_dir, "before_restore", max_keep)?;
    if let Some(rel) = single_file.map(str::trim).filter(|s| !s.is_empty()) {
        let dest = project_dir.join(rel);
        extract_single_file_safe(&zip_path, rel, &dest)?;
    } else {
        extract_zip_safe(&zip_path, project_dir)?;
    }
    Ok(safety)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::create_project;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn tmp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let dir = std::env::temp_dir().join(format!("sm_snap_{label}_{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn creates_rotates_and_restores_snapshots() {
        let root = tmp_dir("rotate");
        let proj = create_project(&root, "SnapTest", "", Some("taschenbuch")).unwrap();
        let ch = proj.root_dir.join("kapitel/01_kapitel.typ");

        fs::write(&ch, "Version 1").unwrap();
        let s1 = create_snapshot(&proj.root_dir, "v1", 2).unwrap();
        assert!(maybe_create_auto_snapshot(&proj.root_dir, 600, 2).unwrap().is_none());

        fs::write(&ch, "Version 2").unwrap();
        let _s2 = create_snapshot(&proj.root_dir, "v2", 2).unwrap();
        fs::write(&ch, "Version 3").unwrap();
        let _s3 = create_snapshot(&proj.root_dir, "v3", 2).unwrap();

        let list = list_snapshots(&proj.root_dir).unwrap();
        assert_eq!(list.len(), 2);
        assert!(!list.iter().any(|s| s.id == s1.id));

        // Wiederherstellen von s2 (einzelne Datei)
        let s2_id = list.iter().find(|s| s.reason == "v2").unwrap().id.clone();
        let safety = restore_snapshot(&proj.root_dir, &s2_id, Some("kapitel/01_kapitel.typ"), 5).unwrap();
        assert_eq!(safety.reason, "before_restore");
        assert_eq!(fs::read_to_string(&ch).unwrap(), "Version 2");

        let _ = fs::remove_dir_all(&root);
    }
}
