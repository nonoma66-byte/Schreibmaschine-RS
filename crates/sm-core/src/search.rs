use std::fs;
use std::path::PathBuf;

use regex::RegexBuilder;
use serde::{Deserialize, Serialize};

use crate::error::CoreError;
use crate::notes::NOTES_DIR_NAME;
use crate::project::LoadedProject;
use crate::snapshots::create_snapshot;

#[derive(Debug, Clone, Deserialize)]
pub struct ProjectSearchOptions {
    pub query: String,
    #[serde(default)]
    pub case_sensitive: bool,
    #[serde(default)]
    pub use_regex: bool,
    #[serde(default)]
    pub include_notes: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProjectSearchMatch {
    pub file: String,
    pub abs_path: String,
    pub line_number: usize,
    pub char_start: usize,
    pub char_end: usize,
    pub line_text: String,
    pub match_text: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProjectFileMatches {
    pub file: String,
    pub abs_path: String,
    pub title: String,
    pub matches: Vec<ProjectSearchMatch>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProjectReplaceResult {
    pub files_changed: usize,
    pub replacements: usize,
    pub snapshot_id: String,
}

fn compile_pattern(opts: &ProjectSearchOptions) -> Result<regex::Regex, CoreError> {
    if opts.query.is_empty() {
        return Err(CoreError::InvalidPath("Suchbegriff darf nicht leer sein.".to_string()));
    }
    let pattern = if opts.use_regex {
        opts.query.clone()
    } else {
        regex::escape(&opts.query)
    };
    RegexBuilder::new(&pattern)
        .case_insensitive(!opts.case_sensitive)
        .build()
        .map_err(|e| CoreError::InvalidPath(format!("Ungültiger Suchausdruck: {e}")))
}

fn collect_searchable_files(
    loaded: &LoadedProject,
    include_notes: bool,
) -> Vec<(String, PathBuf, String)> {
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();

    for ch in &loaded.manifest.chapters {
        if let Ok(abs) = loaded.resolve_chapter(ch) {
            if abs.is_file() && seen.insert(abs.clone()) {
                out.push((ch.file.clone(), abs, ch.title.clone()));
            }
        }
    }

    if include_notes {
        let notes_dir = loaded.root_dir.join(NOTES_DIR_NAME);
        if let Ok(entries) = fs::read_dir(&notes_dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if !p.is_file() {
                    continue;
                }
                let ext = p.extension().and_then(|s| s.to_str()).unwrap_or("").to_ascii_lowercase();
                if !matches!(ext.as_str(), "txt" | "typ" | "md") {
                    continue;
                }
                if let Ok(canon) = p.canonicalize() {
                    if seen.insert(canon.clone()) {
                        let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("notiz").to_string();
                        out.push((format!("{NOTES_DIR_NAME}/{name}"), canon, format!("Notiz: {name}")));
                    }
                }
            }
        }
    }

    out
}

fn utf16_offset(s: &str, byte_idx: usize) -> usize {
    s[..byte_idx].encode_utf16().count()
}

/// Durchsucht alle Kapiteldateien (und optional `notizen/`) mit exakten UTF-16-Offsets für CodeMirror 6.
pub fn search_project(
    loaded: &LoadedProject,
    opts: &ProjectSearchOptions,
) -> Result<Vec<ProjectFileMatches>, CoreError> {
    let re = compile_pattern(opts)?;
    let files = collect_searchable_files(loaded, opts.include_notes);
    let mut results = Vec::new();

    for (rel, abs, title) in files {
        let Ok(content) = fs::read_to_string(&abs) else {
            continue;
        };
        let mut matches = Vec::new();
        let mut line_start_byte = 0usize;
        for (line_idx, segment) in content.split('\n').enumerate() {
            let line_text = segment.strip_suffix('\r').unwrap_or(segment);
            for m in re.find_iter(line_text) {
                let abs_start = line_start_byte + m.start();
                let abs_end = line_start_byte + m.end();
                matches.push(ProjectSearchMatch {
                    file: rel.clone(),
                    abs_path: abs.to_string_lossy().into_owned(),
                    line_number: line_idx + 1,
                    char_start: utf16_offset(&content, abs_start),
                    char_end: utf16_offset(&content, abs_end),
                    line_text: line_text.chars().take(180).collect(),
                    match_text: m.as_str().to_string(),
                });
            }
            line_start_byte += segment.len() + 1;
        }
        if !matches.is_empty() {
            results.push(ProjectFileMatches {
                file: rel,
                abs_path: abs.to_string_lossy().into_owned(),
                title,
                matches,
            });
        }
    }

    Ok(results)
}

/// Ersetzt alle Treffer im Projekt und legt vorher automatisch einen Sicherheits-Snapshot an.
pub fn replace_in_project(
    loaded: &LoadedProject,
    opts: &ProjectSearchOptions,
    replacement: &str,
    max_snapshots: usize,
) -> Result<ProjectReplaceResult, CoreError> {
    let re = compile_pattern(opts)?;
    let files = collect_searchable_files(loaded, opts.include_notes);

    let mut pending: Vec<(PathBuf, String, usize)> = Vec::new();
    for (_rel, abs, _title) in files {
        let Ok(content) = fs::read_to_string(&abs) else {
            continue;
        };
        let count = re.find_iter(&content).count();
        if count == 0 {
            continue;
        }
        let updated = if opts.use_regex {
            re.replace_all(&content, replacement).into_owned()
        } else {
            re.replace_all(&content, regex::NoExpand(replacement)).into_owned()
        };
        pending.push((abs, updated, count));
    }

    if pending.is_empty() {
        return Ok(ProjectReplaceResult {
            files_changed: 0,
            replacements: 0,
            snapshot_id: String::new(),
        });
    }

    let snap = create_snapshot(&loaded.root_dir, "before_replace", max_snapshots.max(1))?;
    let mut total_replacements = 0usize;
    for (abs, updated, count) in &pending {
        fs::write(abs, updated.as_bytes()).map_err(|source| CoreError::Io {
            path: abs.clone(),
            source,
        })?;
        total_replacements += count;
    }

    Ok(ProjectReplaceResult {
        files_changed: pending.len(),
        replacements: total_replacements,
        snapshot_id: snap.id,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::create_project;
    use crate::snapshots::list_snapshots;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn tmp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let dir = std::env::temp_dir().join(format!("sm_search_{label}_{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn searches_with_utf16_offsets_and_replaces_with_safety_snapshot() {
        let root = tmp_dir("umlaut");
        let proj = create_project(&root, "Suche", "", Some("taschenbuch")).unwrap();
        let ch = proj.root_dir.join("kapitel/01_kapitel.typ");
        let text = "Über Brücken gehen.\nNoch eine Brücke.";
        fs::write(&ch, text).unwrap();

        let hits = search_project(
            &proj,
            &ProjectSearchOptions {
                query: "Brücke".to_string(),
                case_sensitive: false,
                use_regex: false,
                include_notes: false,
            },
        )
        .unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].matches.len(), 2);
        let first = &hits[0].matches[0];
        let utf16_slice: Vec<u16> = text.encode_utf16().collect();
        assert_eq!(
            String::from_utf16(&utf16_slice[first.char_start..first.char_end]).unwrap(),
            "Brücke"
        );

        let rep = replace_in_project(
            &proj,
            &ProjectSearchOptions {
                query: "Brücke".to_string(),
                case_sensitive: true,
                use_regex: false,
                include_notes: false,
            },
            "Steg",
            10,
        )
        .unwrap();
        assert_eq!(rep.files_changed, 1);
        assert_eq!(rep.replacements, 2);
        assert!(!rep.snapshot_id.is_empty());
        assert_eq!(list_snapshots(&proj.root_dir).unwrap().len(), 1);
        assert!(fs::read_to_string(&ch).unwrap().contains("Stegn"));

        let _ = fs::remove_dir_all(&root);
    }
}
