//! Buch-Apparat: Glossar (`glossar.toml`), Register-Begriffe (`register_begriffe.toml`)
//! und spoiler-sicherer TaxoLang-Abgleich (Spec 037 + Spec 039 vereint).

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::book_export::german_sort_key;
use crate::error::CoreError;
use crate::taxo::list_taxo_cards;

pub const GLOSSARY_FILE_NAME: &str = "glossar.toml";
pub const REGISTER_TERMS_FILE_NAME: &str = "register_begriffe.toml";
pub const EIGENNAMEN_FILE_NAME: &str = "eigennamen.toml";

fn default_category() -> String {
    "begriff".to_string()
}

fn default_register() -> String {
    "stichwort".to_string()
}

fn default_source() -> String {
    "glossar".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GlossaryEntry {
    pub id: String,
    pub begriff: String,
    #[serde(default = "default_category")]
    pub kategorie: String,
    #[serde(default)]
    pub synonyme: Vec<String>,
    #[serde(default)]
    pub aussprache: String,
    #[serde(default)]
    pub kurz: String,
    #[serde(default)]
    pub lang: String,
    #[serde(default)]
    pub siehe_auch: Vec<String>,
    #[serde(default)]
    pub randglossar: bool,
    #[serde(default = "default_source", skip_serializing_if = "is_glossar_source")]
    pub source: String,
}

fn is_glossar_source(s: &str) -> bool {
    s.is_empty() || s == "glossar"
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct GlossaryFile {
    #[serde(default)]
    pub eintrag: Vec<GlossaryEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RegisterTerm {
    pub canonical: String,
    #[serde(default = "default_register")]
    pub register: String,
    #[serde(default)]
    pub synonyms: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct RegisterTermsFile {
    #[serde(default)]
    pub begriff: Vec<RegisterTerm>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct EigennamenFile {
    #[serde(default)]
    pub namen: Vec<String>,
    #[serde(default)]
    pub eigennamen: Vec<String>,
    #[serde(default)]
    pub eintrag: Vec<EigennamenItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct EigennamenItem {
    #[serde(default)]
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProjectApparatusDto {
    pub glossary: Vec<GlossaryEntry>,
    pub register_terms: Vec<RegisterTerm>,
    pub eigennamen: Vec<String>,
    pub vocab_words: Vec<String>,
}

fn slugify_id(raw: &str) -> String {
    let mut out = String::new();
    for ch in german_sort_key(raw).chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    let trimmed = out.trim_matches('-').to_string();
    if trimmed.is_empty() {
        "eintrag".to_string()
    } else {
        trimmed
    }
}

fn load_glossar_toml(project_dir: &Path) -> Result<Vec<GlossaryEntry>, CoreError> {
    let path = project_dir.join(GLOSSARY_FILE_NAME);
    if !path.is_file() {
        return Ok(Vec::new());
    }
    let raw = fs::read_to_string(&path).map_err(|source| CoreError::Io {
        path: path.clone(),
        source,
    })?;
    let clean = raw.strip_prefix('\u{feff}').unwrap_or(&raw);
    let parsed: GlossaryFile = toml::from_str(clean).map_err(|source| CoreError::TomlParse {
        path,
        source,
    })?;
    Ok(parsed
        .eintrag
        .into_iter()
        .map(|mut e| {
            e.source = "glossar".to_string();
            e
        })
        .collect())
}

fn load_register_terms_toml(project_dir: &Path) -> Result<Vec<RegisterTerm>, CoreError> {
    let path = project_dir.join(REGISTER_TERMS_FILE_NAME);
    if !path.is_file() {
        return Ok(Vec::new());
    }
    let raw = fs::read_to_string(&path).map_err(|source| CoreError::Io {
        path: path.clone(),
        source,
    })?;
    let clean = raw.strip_prefix('\u{feff}').unwrap_or(&raw);
    let parsed: RegisterTermsFile =
        toml::from_str(clean).map_err(|source| CoreError::TomlParse { path, source })?;
    Ok(parsed.begriff)
}

fn load_eigennamen(project_dir: &Path) -> Vec<String> {
    let path = project_dir.join(EIGENNAMEN_FILE_NAME);
    if !path.is_file() {
        return Vec::new();
    }
    let Ok(raw) = fs::read_to_string(&path) else {
        return Vec::new();
    };
    let clean = raw.strip_prefix('\u{feff}').unwrap_or(&raw);
    let Ok(parsed) = toml::from_str::<EigennamenFile>(clean) else {
        return Vec::new();
    };
    let mut set = BTreeSet::new();
    for s in parsed.namen {
        let t = s.trim();
        if !t.is_empty() {
            set.insert(t.to_string());
        }
    }
    for s in parsed.eigennamen {
        let t = s.trim();
        if !t.is_empty() {
            set.insert(t.to_string());
        }
    }
    for item in parsed.eintrag {
        let t = item.name.trim();
        if !t.is_empty() {
            set.insert(t.to_string());
        }
    }
    set.into_iter().collect()
}

fn load_vocab_words(project_dir: &Path) -> Vec<String> {
    let path = project_dir.join("woerterbuch.txt");
    if !path.is_file() {
        return Vec::new();
    }
    let Ok(raw) = fs::read_to_string(&path) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for line in raw.lines() {
        let t = line.trim();
        if !t.is_empty() && !t.starts_with('#') {
            out.push(t.to_string());
        }
    }
    out
}

/// Lädt den gesamten Buch-Apparat: `glossar.toml`, spoiler-sichere TaxoLang-Einträge
/// (niemals `card.body`!), `register_begriffe.toml`, `eigennamen.toml` und `woerterbuch.txt`.
pub fn read_project_apparatus(project_dir: &Path) -> Result<ProjectApparatusDto, CoreError> {
    let mut glossary = load_glossar_toml(project_dir)?;
    let mut seen_ids: BTreeSet<String> = glossary.iter().map(|e| e.id.clone()).collect();

    // Spoiler-sicherer Merge aus <projekt>/taxo/: ausschließlich Tag #glossar oder explizite Felder
    // `glossar_kurz` / `glossar_text` — interne Notizen (`card.body`) werden NIEMALS übernommen!
    if let Ok((_, cards)) = list_taxo_cards(project_dir) {
        for card in cards {
            let has_glossar_tag = card.tags.iter().any(|t| {
                let low = t.trim().trim_start_matches('#').to_lowercase();
                low == "glossar"
            });
            let g_kurz = card
                .fields
                .get("glossar_kurz")
                .map(|s| s.trim().to_string())
                .unwrap_or_default();
            let g_lang = card
                .fields
                .get("glossar_text")
                .map(|s| s.trim().to_string())
                .unwrap_or_default();
            if !has_glossar_tag && g_kurz.is_empty() && g_lang.is_empty() {
                continue;
            }
            let base_id = if !card.id.trim().is_empty() {
                card.id.trim().to_string()
            } else {
                slugify_id(&card.title)
            };
            if seen_ids.contains(&base_id) {
                continue;
            }
            seen_ids.insert(base_id.clone());
            let aussprache = card
                .fields
                .get("aussprache")
                .map(|s| s.trim().to_string())
                .unwrap_or_default();
            let kat = match card.category.to_lowercase().as_str() {
                "figur" | "person" | "autor" => "person",
                "ort" => "ort",
                "item" | "artefakt" | "zutat" => "item",
                "abkuerzung" | "abkürzung" => "abkuerzung",
                _ => "begriff",
            };
            glossary.push(GlossaryEntry {
                id: base_id,
                begriff: card.title,
                kategorie: kat.to_string(),
                synonyme: card.synonyms,
                aussprache,
                kurz: g_kurz,
                lang: g_lang,
                siehe_auch: Vec::new(),
                randglossar: false,
                source: "taxo".to_string(),
            });
        }
    }

    glossary.sort_by(|a, b| {
        german_sort_key(&a.begriff)
            .cmp(&german_sort_key(&b.begriff))
            .then_with(|| a.begriff.cmp(&b.begriff))
    });

    let register_terms = load_register_terms_toml(project_dir)?;
    let eigennamen = load_eigennamen(project_dir);
    let vocab_words = load_vocab_words(project_dir);

    Ok(ProjectApparatusDto {
        glossary,
        register_terms,
        eigennamen,
        vocab_words,
    })
}

/// Speichert ausschließlich manuelle Glossar-Einträge (`source != "taxo"`) als UTF-8-TOML in `glossar.toml`.
pub fn save_glossary_toml(project_dir: &Path, entries: &[GlossaryEntry]) -> Result<(), CoreError> {
    let manual: Vec<GlossaryEntry> = entries
        .iter()
        .filter(|e| e.source != "taxo")
        .cloned()
        .map(|mut e| {
            e.source = "glossar".to_string();
            e
        })
        .collect();
    let payload = GlossaryFile { eintrag: manual };
    let serialized = toml::to_string_pretty(&payload)?;
    let path = project_dir.join(GLOSSARY_FILE_NAME);
    fs::write(&path, serialized.as_bytes()).map_err(|source| CoreError::Io { path, source })?;
    Ok(())
}

/// Speichert manuelle Register-Begriffe als UTF-8-TOML in `register_begriffe.toml`.
pub fn save_register_terms_toml(
    project_dir: &Path,
    terms: &[RegisterTerm],
) -> Result<(), CoreError> {
    let payload = RegisterTermsFile {
        begriff: terms.to_vec(),
    };
    let serialized = toml::to_string_pretty(&payload)?;
    let path = project_dir.join(REGISTER_TERMS_FILE_NAME);
    fs::write(&path, serialized.as_bytes()).map_err(|source| CoreError::Io { path, source })?;
    Ok(())
}

/// Liefert DIN-5007-sortierte öffentliche Einträge für den Buch-Bauplan (`glossar` / `abkuerzungen`).
pub fn collect_public_glossary_for_export(
    project_dir: &Path,
    only_abbreviations: bool,
) -> Vec<GlossaryEntry> {
    let Ok(app) = read_project_apparatus(project_dir) else {
        return Vec::new();
    };
    let mut entries: Vec<GlossaryEntry> = app
        .glossary
        .into_iter()
        .filter(|e| {
            let is_abbr = matches!(
                e.kategorie.to_lowercase().as_str(),
                "abkuerzung" | "abkürzung"
            );
            if only_abbreviations {
                is_abbr
            } else {
                !is_abbr
            }
        })
        .collect();
    entries.sort_by(|a, b| {
        german_sort_key(&a.begriff)
            .cmp(&german_sort_key(&b.begriff))
            .then_with(|| a.begriff.cmp(&b.begriff))
    });
    entries
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn tmp_dir(label: &str) -> std::path::PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("sm_apparatus_{label}_{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn glossary_toml_roundtrip_and_din5007_export() {
        let dir = tmp_dir("roundtrip");
        let entries = vec![
            GlossaryEntry {
                id: "osten".to_string(),
                begriff: "Osten".to_string(),
                kategorie: "ort".to_string(),
                synonyme: Vec::new(),
                aussprache: String::new(),
                kurz: "Himmelsrichtung.".to_string(),
                lang: String::new(),
                siehe_auch: Vec::new(),
                randglossar: false,
                source: "glossar".to_string(),
            },
            GlossaryEntry {
                id: "oel".to_string(),
                begriff: "Öl".to_string(),
                kategorie: "begriff".to_string(),
                synonyme: vec!["Öls".to_string()],
                aussprache: String::new(),
                kurz: "Pflanzliches oder mineralisches Fett.".to_string(),
                lang: String::new(),
                siehe_auch: Vec::new(),
                randglossar: true,
                source: "glossar".to_string(),
            },
            GlossaryEntry {
                id: "hrr".to_string(),
                begriff: "HRR".to_string(),
                kategorie: "abkuerzung".to_string(),
                synonyme: Vec::new(),
                aussprache: String::new(),
                kurz: "Heiliges Römisches Reich".to_string(),
                lang: String::new(),
                siehe_auch: Vec::new(),
                randglossar: false,
                source: "glossar".to_string(),
            },
        ];

        save_glossary_toml(&dir, &entries).unwrap();
        let loaded = read_project_apparatus(&dir).unwrap();
        assert_eq!(loaded.glossary.len(), 3);

        let gloss = collect_public_glossary_for_export(&dir, false);
        assert_eq!(gloss.len(), 2);
        assert_eq!(gloss[0].id, "oel");
        assert_eq!(gloss[1].id, "osten");

        let abbr = collect_public_glossary_for_export(&dir, true);
        assert_eq!(abbr.len(), 1);
        assert_eq!(abbr[0].id, "hrr");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn taxo_spoiler_protection_never_exposes_body() {
        let dir = tmp_dir("spoiler");
        let taxo_dir = dir.join("taxo");
        fs::create_dir_all(&taxo_dir).unwrap();
        let card_txt = r#"---
id: tharion
title: Tharion
category: figur
tags: [glossar]
glossar_kurz: Ein Reisender aus der Nordmark.
---
GEHEIMER PLOT-TWIST: Tharion ist in Wahrheit der verräterische Bruder des Königs!
"#;
        fs::write(taxo_dir.join("tharion.taxo"), card_txt).unwrap();

        let app = read_project_apparatus(&dir).unwrap();
        assert_eq!(app.glossary.len(), 1);
        let e = &app.glossary[0];
        assert_eq!(e.source, "taxo");
        assert_eq!(e.kurz, "Ein Reisender aus der Nordmark.");
        assert!(e.lang.is_empty());
        assert!(!e.kurz.contains("PLOT-TWIST"));
        assert!(!e.lang.contains("PLOT-TWIST"));

        // Beim Speichern von glossar.toml dürfen TaxoLang-Einträge nicht dupliziert werden
        save_glossary_toml(&dir, &app.glossary).unwrap();
        let raw_toml = fs::read_to_string(dir.join(GLOSSARY_FILE_NAME)).unwrap();
        assert!(!raw_toml.contains("tharion"));

        let _ = fs::remove_dir_all(&dir);
    }
}
