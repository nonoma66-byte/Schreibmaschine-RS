use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::CoreError;
use crate::resolver::ResourceResolver;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SynonymEntry {
    pub term: String,
    pub display: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SynonymGroup {
    pub entries: Vec<SynonymEntry>,
}

/// Schneller In-Memory-Index für OpenThesaurus (`openthesaurus.txt`, UTF-8, Semikolon-getrennt).
#[derive(Debug, Clone, Default)]
pub struct ThesaurusIndex {
    groups: Vec<Vec<SynonymEntry>>,
    lookup_map: HashMap<String, Vec<usize>>,
}

fn strip_parenthetical(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut depth = 0usize;
    for ch in raw.chars() {
        match ch {
            '(' => depth += 1,
            ')' => {
                depth = depth.saturating_sub(1);
            }
            _ if depth == 0 => out.push(ch),
            _ => {}
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl ThesaurusIndex {
    pub fn from_file(path: &Path) -> Result<Self, CoreError> {
        let raw = fs::read_to_string(path).map_err(|source| CoreError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        Ok(Self::from_str(&raw))
    }

    #[allow(clippy::should_implement_trait)]
    pub fn from_str(content: &str) -> Self {
        let clean = content.strip_prefix('\u{feff}').unwrap_or(content);
        let mut groups = Vec::new();
        let mut lookup_map: HashMap<String, Vec<usize>> = HashMap::new();

        for line in clean.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let mut entries = Vec::new();
            for part in trimmed.split(';') {
                let display = part.trim();
                if display.is_empty() {
                    continue;
                }
                let term = strip_parenthetical(display);
                if term.is_empty() {
                    continue;
                }
                entries.push(SynonymEntry {
                    term,
                    display: display.to_string(),
                });
            }
            if entries.len() < 2 {
                continue;
            }
            let group_idx = groups.len();
            for entry in &entries {
                let key = entry.term.to_lowercase();
                let list = lookup_map.entry(key).or_default();
                if !list.contains(&group_idx) {
                    list.push(group_idx);
                }
            }
            groups.push(entries);
        }

        Self { groups, lookup_map }
    }

    pub fn is_empty(&self) -> bool {
        self.groups.is_empty()
    }

    /// Liefert alle Bedeutungsgruppen zum gesuchten Wort (ohne das Wort selbst).
    pub fn lookup(&self, word: &str) -> Vec<SynonymGroup> {
        let key = word.trim().to_lowercase();
        if key.is_empty() {
            return Vec::new();
        }
        let Some(indices) = self.lookup_map.get(&key) else {
            return Vec::new();
        };
        let mut out = Vec::with_capacity(indices.len());
        for &idx in indices {
            let entries: Vec<SynonymEntry> = self.groups[idx]
                .iter()
                .filter(|e| e.term.to_lowercase() != key)
                .cloned()
                .collect();
            if !entries.is_empty() {
                out.push(SynonymGroup { entries });
            }
        }
        out
    }
}

fn find_matching_in_dir(dir: &Path) -> Option<PathBuf> {
    let entries = fs::read_dir(dir).ok()?;
    let mut subdirs = Vec::new();
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_file() {
            if let Some(name) = p.file_name().and_then(|s| s.to_str()) {
                let lower = name.to_lowercase();
                if lower.contains("openthesaurus") && lower.ends_with(".txt") {
                    return Some(p);
                }
            }
        } else if p.is_dir() {
            subdirs.push(p);
        }
    }
    for sub in subdirs {
        if let Some(found) = find_matching_in_dir(&sub) {
            return Some(found);
        }
    }
    None
}

/// Sucht `openthesaurus.txt` über den `ResourceResolver` (`dicts/`).
pub fn find_thesaurus_file(resolver: &ResourceResolver) -> Result<Option<PathBuf>, CoreError> {
    if let Some(found) = resolver.resolve("dicts", "openthesaurus.txt")? {
        return Ok(Some(found.path));
    }
    for (_layer, dir) in resolver.list_dirs("dicts")? {
        if let Some(found) = find_matching_in_dir(&dir) {
            return Ok(Some(found));
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thesaurus_parses_groups_and_strips_annotations() {
        let sample = "# OpenThesaurus\n\
schnell;flink;rasch (geh.);geschwind\n\
Haus;Gebäude;Wohnhaus\n";
        let idx = ThesaurusIndex::from_str(sample);
        let groups = idx.lookup("schnell");
        assert_eq!(groups.len(), 1);
        let terms: Vec<&str> = groups[0].entries.iter().map(|e| e.term.as_str()).collect();
        assert_eq!(terms, vec!["flink", "rasch", "geschwind"]);
        assert_eq!(groups[0].entries[1].display, "rasch (geh.)");

        let by_annotated = idx.lookup("Rasch");
        assert_eq!(by_annotated.len(), 1);
        assert!(by_annotated[0].entries.iter().any(|e| e.term == "schnell"));
    }
}
