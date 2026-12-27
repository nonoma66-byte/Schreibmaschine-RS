use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::CoreError;

pub const VOCABULARY_FILE_NAME: &str = "woerterbuch.txt";

/// DTO für die Anzeige und Verwaltung des Projekt- und persönlichen Wörterbuchs im Frontend.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VocabularyDto {
    pub project_words: Vec<String>,
    pub personal_words: Vec<String>,
    #[serde(default)]
    pub taxo_words: Vec<String>,
    pub project_path: Option<String>,
    pub personal_path: String,
}

/// Zentraler `ProjectVocabulary`-Dienst (Spec 011).
///
/// Bündelt projektspezifische (`<projekt>/woerterbuch.txt`) und persönliche
/// (`<data_dir>/woerterbuch.txt`) Eigennamen/Fachbegriffe als gemeinsame Ausnahmeliste
/// und spätere Vorschlagsquelle (TaxoLang Spec 014, Whisper Spec 020, Ghostwriter Spec 022).
#[derive(Debug, Clone, Default)]
pub struct ProjectVocabulary {
    project_words: BTreeSet<String>,
    personal_words: BTreeSet<String>,
    extra_terms: BTreeSet<String>,
    lowercase_index: BTreeSet<String>,
    project_path: Option<PathBuf>,
    personal_path: Option<PathBuf>,
}

fn read_word_file(path: &Path) -> Result<BTreeSet<String>, CoreError> {
    if !path.is_file() {
        return Ok(BTreeSet::new());
    }
    let raw = fs::read_to_string(path).map_err(|source| CoreError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    let clean = raw.strip_prefix('\u{feff}').unwrap_or(&raw);
    let mut words = BTreeSet::new();
    for line in clean.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        words.insert(trimmed.to_string());
    }
    Ok(words)
}

fn write_word_file(path: &Path, words: &BTreeSet<String>) -> Result<(), CoreError> {
    if let Some(parent) = path.parent() {
        if !parent.exists() {
            fs::create_dir_all(parent).map_err(|source| CoreError::Io {
                path: parent.to_path_buf(),
                source,
            })?;
        }
    }
    let mut out = String::from("# Schreibmaschine RS — Eigene Wörter (UTF-8, 1 Wort pro Zeile)\n");
    for w in words {
        out.push_str(w);
        out.push('\n');
    }
    fs::write(path, out.as_bytes()).map_err(|source| CoreError::Io {
        path: path.to_path_buf(),
        source,
    })
}

impl ProjectVocabulary {
    /// Lädt `<project_dir>/woerterbuch.txt` (optional) und `<data_dir>/woerterbuch.txt`.
    pub fn load(project_dir: Option<&Path>, data_dir: &Path) -> Result<Self, CoreError> {
        let personal_path = data_dir.join(VOCABULARY_FILE_NAME);
        let personal_words = read_word_file(&personal_path)?;

        let (project_path, project_words) = match project_dir {
            Some(dir) if dir.exists() => {
                let p = dir.join(VOCABULARY_FILE_NAME);
                let w = read_word_file(&p)?;
                (Some(p), w)
            }
            _ => (None, BTreeSet::new()),
        };

        let mut vocab = Self {
            project_words,
            personal_words,
            extra_terms: BTreeSet::new(),
            lowercase_index: BTreeSet::new(),
            project_path,
            personal_path: Some(personal_path),
        };
        if let Some(dir) = project_dir {
            let taxo_terms = crate::taxo::collect_taxo_vocabulary_terms(dir);
            if !taxo_terms.is_empty() {
                vocab.extend_extra_terms(taxo_terms);
            }
        }
        vocab.rebuild_index();
        Ok(vocab)
    }

    /// Erstellt eine In-Memory-Instanz (z. B. für Unit-Tests).
    pub fn from_lists<I1, I2, S>(project: I1, personal: I2) -> Self
    where
        I1: IntoIterator<Item = S>,
        I2: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let mut vocab = Self {
            project_words: project.into_iter().map(Into::into).collect(),
            personal_words: personal.into_iter().map(Into::into).collect(),
            extra_terms: BTreeSet::new(),
            lowercase_index: BTreeSet::new(),
            project_path: None,
            personal_path: None,
        };
        vocab.rebuild_index();
        vocab
    }

    /// Erweiterungspunkt für Spec 014 (TaxoLang-Titel & `~`-Synonyme).
    pub fn extend_extra_terms<I, S>(&mut self, terms: I)
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        for term in terms {
            let trimmed = term.into();
            let trimmed = trimmed.trim();
            if !trimmed.is_empty() {
                self.extra_terms.insert(trimmed.to_string());
            }
        }
        self.rebuild_index();
    }

    fn rebuild_index(&mut self) {
        self.lowercase_index.clear();
        for w in self
            .project_words
            .iter()
            .chain(self.personal_words.iter())
            .chain(self.extra_terms.iter())
        {
            if w.chars().all(|c| !c.is_uppercase()) {
                self.lowercase_index.insert(w.to_lowercase());
            }
            // Auch exakte Kleinschreibung als Match erlauben, wenn die gespeicherte Form rein klein ist.
        }
    }

    /// Prüft, ob ein Wort exakt oder (bei kleingeschriebenem Wörterbucheintrag) case-insensitiv bekannt ist.
    pub fn contains(&self, word: &str) -> bool {
        let trimmed = word.trim();
        if trimmed.is_empty() {
            return false;
        }
        if self.project_words.contains(trimmed)
            || self.personal_words.contains(trimmed)
            || self.extra_terms.contains(trimmed)
        {
            return true;
        }
        let lower = trimmed.to_lowercase();
        if self.lowercase_index.contains(&lower) {
            return true;
        }
        // Satzanfangs-Großschreibung tolerieren: falls exakt „Name“ drin steht, „name“ nicht zwingend.
        // Prüfe aber, ob das Wort selbst als rein kleingeschriebene Variante gespeichert ist.
        false
    }

    /// Liefert alle eindeutigen Wörter sortiert (u. a. für Whisper-Prompt und Ghostwriter).
    pub fn all_words(&self) -> Vec<String> {
        let mut union = BTreeSet::new();
        for w in self
            .project_words
            .iter()
            .chain(self.personal_words.iter())
            .chain(self.extra_terms.iter())
        {
            union.insert(w.clone());
        }
        union.into_iter().collect()
    }

    pub fn to_dto(&self) -> VocabularyDto {
        VocabularyDto {
            project_words: self.project_words.iter().cloned().collect(),
            personal_words: self.personal_words.iter().cloned().collect(),
            taxo_words: self.extra_terms.iter().cloned().collect(),
            project_path: self
                .project_path
                .as_ref()
                .map(|p| p.to_string_lossy().into_owned()),
            personal_path: self
                .personal_path
                .as_ref()
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_default(),
        }
    }
}

/// Fügt ein Wort sauber, dedupliziert und UTF-8-kodiert in eine `woerterbuch.txt`-Datei ein.
pub fn add_word_to_file(path: &Path, word: &str) -> Result<Vec<String>, CoreError> {
    let cleaned = word.trim();
    if cleaned.is_empty() || cleaned.contains('\n') || cleaned.contains('\r') {
        return Err(CoreError::InvalidPath(
            "Ungültiger Wörterbucheintrag.".to_string(),
        ));
    }
    let mut words = read_word_file(path)?;
    words.insert(cleaned.to_string());
    write_word_file(path, &words)?;
    Ok(words.into_iter().collect())
}

/// Entfernt ein Wort aus einer `woerterbuch.txt`-Datei.
pub fn remove_word_from_file(path: &Path, word: &str) -> Result<Vec<String>, CoreError> {
    let cleaned = word.trim();
    let mut words = read_word_file(path)?;
    words.remove(cleaned);
    if path.exists() {
        write_word_file(path, &words)?;
    }
    Ok(words.into_iter().collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vocabulary_roundtrip_and_lookup() {
        let dir = std::env::temp_dir().join(format!(
            "sm_vocab_test_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let proj = dir.join("proj");
        let data = dir.join("data");
        fs::create_dir_all(&proj).unwrap();
        fs::create_dir_all(&data).unwrap();

        add_word_to_file(&proj.join(VOCABULARY_FILE_NAME), "Dessau-Roßlau").unwrap();
        add_word_to_file(&data.join(VOCABULARY_FILE_NAME), "prosatypst").unwrap();

        let mut vocab = ProjectVocabulary::load(Some(&proj), &data).unwrap();
        assert!(vocab.contains("Dessau-Roßlau"));
        assert!(vocab.contains("prosatypst"));
        assert!(vocab.contains("Prosatypst"));
        assert!(!vocab.contains("Unbekannt"));

        vocab.extend_extra_terms(["Muldestausee"]);
        assert!(vocab.contains("Muldestausee"));
        assert!(vocab.all_words().contains(&"Muldestausee".to_string()));

        remove_word_from_file(&proj.join(VOCABULARY_FILE_NAME), "Dessau-Roßlau").unwrap();
        let reloaded = ProjectVocabulary::load(Some(&proj), &data).unwrap();
        assert!(!reloaded.contains("Dessau-Roßlau"));

        let _ = fs::remove_dir_all(&dir);
    }
}
