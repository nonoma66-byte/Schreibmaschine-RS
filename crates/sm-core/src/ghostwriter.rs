//! Offline-Hybrid-Ghostwriter (`crates/sm-core/src/ghostwriter.rs`, Spec 022 §2.1).
//!
//! Pflegt einen leichtgewichtigen Präfix-Index aus:
//! 1. dem aktuellen Kapitel (höchstes Gewicht),
//! 2. weiteren `.typ`-Kapiteln im Projektordner,
//! 3. `ProjectVocabulary` (`woerterbuch.txt` + TaxoLang-Titel & `~`-Synonyme).

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use crate::taxo::collect_taxo_vocabulary_terms;
use crate::vocabulary::ProjectVocabulary;

const MAX_PROJECT_FILES: usize = 60;
const MAX_WORDS_PER_FILE: usize = 12_000;

#[derive(Debug, Clone)]
struct WordEntry {
    canonical: String,
    score: u32,
}

/// In-Memory-Präfix-Index für ruhige, 100 % offline laufende Wortvervollständigung.
#[derive(Debug, Clone, Default)]
pub struct GhostwriterIndex {
    /// lowercase word -> (canonical display form, weighted score)
    entries: HashMap<String, WordEntry>,
}

fn tokenize_words(text: &str, max_words: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for ch in text.chars() {
        if ch.is_alphabetic() || ch == '-' || ch == '\'' {
            cur.push(ch);
        } else if !cur.is_empty() {
            let trimmed = cur.trim_matches(|c| c == '-' || c == '\'');
            if trimmed.chars().count() >= 4 {
                out.push(trimmed.to_string());
                if out.len() >= max_words {
                    return out;
                }
            }
            cur.clear();
        }
    }
    if !cur.is_empty() {
        let trimmed = cur.trim_matches(|c| c == '-' || c == '\'');
        if trimmed.chars().count() >= 4 {
            out.push(trimmed.to_string());
        }
    }
    out
}

fn collect_typ_files(root: &Path, dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    if out.len() >= MAX_PROJECT_FILES {
        return;
    }
    let Ok(rd) = fs::read_dir(dir) else {
        return;
    };
    let mut items: Vec<_> = rd.flatten().collect();
    items.sort_by_key(|e| e.file_name());
    for entry in items {
        if out.len() >= MAX_PROJECT_FILES {
            return;
        }
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if path.is_dir() {
            if name.starts_with('.')
                || matches!(
                    name.to_ascii_lowercase().as_str(),
                    "export" | "exports" | "build" | "node_modules" | "target"
                )
            {
                continue;
            }
            collect_typ_files(root, &path, out);
        } else if path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("typ"))
        {
            out.push(path);
        }
    }
}

fn apply_prefix_case(typed_prefix: &str, full_word: &str) -> String {
    let prefix_chars: Vec<char> = typed_prefix.chars().collect();
    let word_chars: Vec<char> = full_word.chars().collect();
    if prefix_chars.len() >= word_chars.len() {
        return String::new();
    }
    let suffix: String = word_chars[prefix_chars.len()..].iter().collect();
    let alpha_chars: Vec<char> = prefix_chars.iter().copied().filter(|c| c.is_alphabetic()).collect();
    let all_upper = alpha_chars.len() >= 2 && alpha_chars.iter().all(|c| c.is_uppercase());
    if all_upper {
        suffix.to_uppercase()
    } else {
        suffix
    }
}

impl GhostwriterIndex {
    pub fn new() -> Self {
        Self::default()
    }

    fn add_word(&mut self, word: &str, weight: u32) {
        let clean = word.trim().trim_matches(|c: char| c == '-' || c == '\'');
        if clean.chars().count() < 4 {
            return;
        }
        let key = clean.to_lowercase();
        let entry = self.entries.entry(key).or_insert_with(|| WordEntry {
            canonical: clean.to_string(),
            score: 0,
        });
        entry.score = entry.score.saturating_add(weight);
        // Bevorzugt Großschreibung bei Eigennamen/Substantiven, wenn höheres Gewicht oder gleich
        if clean.chars().next().is_some_and(|c| c.is_uppercase())
            && !entry.canonical.chars().next().is_some_and(|c| c.is_uppercase())
        {
            entry.canonical = clean.to_string();
        }
    }

    /// Baut einen gewichteten Präfix-Index aus aktuellem Text, Projektkapiteln & Vocabulary/TaxoLang.
    pub fn build(
        current_text: &str,
        project_dir: Option<&Path>,
        data_dir: Option<&Path>,
    ) -> Self {
        let mut idx = Self::new();

        // 1. Aktuelles Kapitel (höchstes Gewicht pro Vorkommen)
        for word in tokenize_words(current_text, MAX_WORDS_PER_FILE) {
            idx.add_word(&word, 4);
        }

        // 2. Projekt-Kapitel (.typ) & TaxoLang-Vokabular
        if let Some(proj) = project_dir {
            let mut files = Vec::new();
            collect_typ_files(proj, proj, &mut files);
            for file in files {
                if let Ok(raw) = fs::read_to_string(&file) {
                    for word in tokenize_words(&raw, MAX_WORDS_PER_FILE) {
                        idx.add_word(&word, 1);
                    }
                }
            }
            for term in collect_taxo_vocabulary_terms(proj) {
                for word in tokenize_words(&term, 64) {
                    idx.add_word(&word, 12);
                }
                if !term.contains(' ') {
                    idx.add_word(&term, 18);
                }
            }
        }

        // 3. ProjectVocabulary (woerterbuch.txt + persönliches Wörterbuch)
        if let Some(dd) = data_dir {
            if let Ok(vocab) = ProjectVocabulary::load(project_dir, dd) {
                for word in vocab.all_words() {
                    idx.add_word(&word, 10);
                }
            }
        }

        idx
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Liefert den passenden Wort-Suffix (ohne das bereits getippte Präfix) in korrekter Schreibung.
    pub fn suggest(&self, prefix: &str, min_chars: usize) -> Option<String> {
        let trimmed = prefix.trim();
        let pref_len = trimmed.chars().count();
        if pref_len < min_chars.max(2) {
            return None;
        }
        let pref_low = trimmed.to_lowercase();

        let mut best: Option<&WordEntry> = None;
        for (key, entry) in &self.entries {
            if key == &pref_low || !key.starts_with(&pref_low) {
                continue;
            }
            let cand_len = entry.canonical.chars().count();
            if cand_len <= pref_len + 1 {
                continue;
            }
            let is_better = match best {
                None => true,
                Some(cur) => {
                    entry.score > cur.score
                        || (entry.score == cur.score
                            && entry.canonical.len() < cur.canonical.len())
                }
            };
            if is_better {
                best = Some(entry);
            }
        }

        best.and_then(|e| {
            let suffix = apply_prefix_case(trimmed, &e.canonical);
            if suffix.is_empty() {
                None
            } else {
                Some(suffix)
            }
        })
    }
}
