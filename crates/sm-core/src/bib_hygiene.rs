//! Wiederverwendbare Qualitätsprüfung für Literaturdatenbanken (`literatur.bib`, Spec 015).
//! Wird sowohl in der Quellen-Werkstatt als auch im späteren Preflight (Spec 017) genutzt.

use std::collections::{HashMap, HashSet};

use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::bib::{
    normalize_compare_text, normalize_doi, normalize_isbn, scan_bib_radar, BibEntry,
};
use crate::document::read_manuscript;
use crate::error::CoreError;
use crate::project::LoadedProject;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BibHygieneSeverity {
    Error,
    Warning,
    Info,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BibHygieneKind {
    DuplicateKey,
    DuplicateDoi,
    DuplicateIsbn,
    SimilarTitle,
    MissingField,
    DeadCitation,
    UnusedEntry,
    InvalidUrl,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BibHygieneFinding {
    pub severity: BibHygieneSeverity,
    pub kind: BibHygieneKind,
    pub key: String,
    pub related_key: Option<String>,
    pub file: Option<String>,
    pub line: Option<usize>,
    pub char_start: Option<usize>,
    pub char_end: Option<usize>,
    pub message: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BibHygieneReport {
    pub findings: Vec<BibHygieneFinding>,
    pub cited_keys: Vec<String>,
    pub unused_keys: Vec<String>,
    pub incomplete_keys: Vec<String>,
    pub dead_keys: Vec<String>,
}

fn required_fields_for_type(entry: &BibEntry) -> Vec<&'static str> {
    if entry.is_manuscript() {
        return vec!["title", "archive"];
    }
    match entry.entry_type.to_ascii_lowercase().as_str() {
        "book" => vec!["author", "title", "year"],
        "article" => vec!["author", "title", "journal", "year"],
        "incollection" | "inproceedings" => vec!["author", "title", "booktitle", "year"],
        "online" | "webpage" => vec!["title", "url", "urldate"],
        _ => vec!["title"],
    }
}

fn title_tokens(title: &str) -> HashSet<String> {
    normalize_compare_text(title)
        .split_whitespace()
        .filter(|w| w.len() >= 3)
        .map(str::to_string)
        .collect()
}

fn jaccard_similarity(a: &HashSet<String>, b: &HashSet<String>) -> f32 {
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    let inter = a.intersection(b).count() as f32;
    let union = a.union(b).count() as f32;
    if union == 0.0 {
        0.0
    } else {
        inter / union
    }
}

fn collect_typst_labels(chapters: &[(String, String, String)]) -> HashSet<String> {
    let re = Regex::new(r"<([A-Za-z][A-Za-z0-9_:\-./]*)>").expect("valid regex");
    let mut labels = HashSet::new();
    for (_, _, content) in chapters {
        for cap in re.captures_iter(content) {
            labels.insert(cap[1].to_ascii_lowercase());
        }
    }
    labels
}

/// Führt alle `bib_hygiene`-Prüfungen über Einträge und Kapiteltexte durch.
/// `chapters` besteht aus `(file_path, chapter_title, content)`.
pub fn run_bib_hygiene(
    entries: &[BibEntry],
    chapters: &[(String, String, String)],
) -> BibHygieneReport {
    let mut findings = Vec::new();
    let mut seen_keys: HashMap<String, String> = HashMap::new();
    let mut seen_dois: HashMap<String, String> = HashMap::new();
    let mut seen_isbns: HashMap<String, String> = HashMap::new();
    let mut incomplete_set: HashSet<String> = HashSet::new();
    let mut all_keys_lower: HashSet<String> = HashSet::new();
    let mut title_sets: Vec<(&BibEntry, String, HashSet<String>)> = Vec::with_capacity(entries.len());

    for entry in entries {
        let k_low = entry.key.trim().to_ascii_lowercase();
        all_keys_lower.insert(k_low.clone());

        // 1. Doppelte Schlüssel
        if let Some(prev) = seen_keys.get(&k_low) {
            findings.push(BibHygieneFinding {
                severity: BibHygieneSeverity::Error,
                kind: BibHygieneKind::DuplicateKey,
                key: entry.key.clone(),
                related_key: Some(prev.clone()),
                file: None,
                line: Some(entry.line),
                char_start: None,
                char_end: None,
                message: format!("Doppelter Zitierschlüssel '{}' (auch in Zeile des ersten Eintrags).", entry.key),
            });
        } else {
            seen_keys.insert(k_low.clone(), entry.key.clone());
        }

        // 2. Identische DOIs
        if let Some(raw_doi) = entry.get_field("doi") {
            let doi = normalize_doi(raw_doi);
            if !doi.is_empty() {
                if let Some(prev) = seen_dois.get(&doi) {
                    findings.push(BibHygieneFinding {
                        severity: BibHygieneSeverity::Warning,
                        kind: BibHygieneKind::DuplicateDoi,
                        key: entry.key.clone(),
                        related_key: Some(prev.clone()),
                        file: None,
                        line: Some(entry.line),
                        char_start: None,
                        char_end: None,
                        message: format!("Identische DOI ({doi}) wie in '{prev}'."),
                    });
                } else {
                    seen_dois.insert(doi, entry.key.clone());
                }
            }
        }

        // 3. Identische ISBNs
        if let Some(raw_isbn) = entry.get_field("isbn") {
            let isbn = normalize_isbn(raw_isbn);
            if isbn.len() >= 10 {
                if let Some(prev) = seen_isbns.get(&isbn) {
                    findings.push(BibHygieneFinding {
                        severity: BibHygieneSeverity::Warning,
                        kind: BibHygieneKind::DuplicateIsbn,
                        key: entry.key.clone(),
                        related_key: Some(prev.clone()),
                        file: None,
                        line: Some(entry.line),
                        char_start: None,
                        char_end: None,
                        message: format!("Identische ISBN ({isbn}) wie in '{prev}'."),
                    });
                } else {
                    seen_isbns.insert(isbn, entry.key.clone());
                }
            }
        }

        // 4. Fehlende Pflichtfelder (inkl. urldate bei @online)
        let mut missing = Vec::new();
        for req in required_fields_for_type(entry) {
            let val = if req == "year" {
                entry.get_field_any(&["year", "date"])
            } else {
                entry.get_field(req)
            };
            if val.is_none_or(|v| v.trim().is_empty()) {
                missing.push(req);
            }
        }
        if !missing.is_empty() {
            incomplete_set.insert(entry.key.clone());
            findings.push(BibHygieneFinding {
                severity: BibHygieneSeverity::Warning,
                kind: BibHygieneKind::MissingField,
                key: entry.key.clone(),
                related_key: None,
                file: None,
                line: Some(entry.line),
                char_start: None,
                char_end: None,
                message: format!(
                    "Fehlende Pflichtfelder bei '{}': {}",
                    entry.key,
                    missing.join(", ")
                ),
            });
        }

        // 5. Ungültige URL-Schemata prüfen
        if let Some(raw_url) = entry.get_field("url") {
            let trimmed = raw_url.trim();
            if !trimmed.is_empty() {
                if let Err(err) = crate::bib_fetch::validate_url_scheme_only(trimmed) {
                    incomplete_set.insert(entry.key.clone());
                    findings.push(BibHygieneFinding {
                        severity: BibHygieneSeverity::Warning,
                        kind: BibHygieneKind::InvalidUrl,
                        key: entry.key.clone(),
                        related_key: None,
                        file: None,
                        line: Some(entry.line),
                        char_start: None,
                        char_end: None,
                        message: format!("Ungültige URL bei '{}': {err}", entry.key),
                    });
                }
            }
        }

        if let Some(title) = entry.get_field("title") {
            let norm = normalize_compare_text(title);
            let toks = title_tokens(title);
            if !norm.is_empty() {
                title_sets.push((entry, norm, toks));
            }
        }
    }

    // 6. Sehr ähnliche Titel (Token-Jaccard >= 0.80 bei >= 3 Tokens oder exakt gleich)
    for i in 0..title_sets.len() {
        for j in (i + 1)..title_sets.len() {
            let (a, a_norm, a_toks) = &title_sets[i];
            let (b, b_norm, b_toks) = &title_sets[j];
            if a.key.eq_ignore_ascii_case(&b.key) {
                continue;
            }
            let exact = a_norm == b_norm;
            let similar = a_toks.len() >= 3
                && b_toks.len() >= 3
                && jaccard_similarity(a_toks, b_toks) >= 0.80;
            if exact || similar {
                findings.push(BibHygieneFinding {
                    severity: BibHygieneSeverity::Info,
                    kind: BibHygieneKind::SimilarTitle,
                    key: b.key.clone(),
                    related_key: Some(a.key.clone()),
                    file: None,
                    line: Some(b.line),
                    char_start: None,
                    char_end: None,
                    message: format!(
                        "Sehr ähnlicher Titel wie '{}' – bitte auf Dublette prüfen.",
                        a.key
                    ),
                });
            }
        }
    }

    // 7. Tote @-Verweise & ungenutzte Einträge (Typst-<labels> ausschließen!)
    let labels = collect_typst_labels(chapters);
    let radar = scan_bib_radar(chapters);
    let mut cited_lower: HashSet<String> = HashSet::new();
    let mut dead_set: HashSet<String> = HashSet::new();

    for hit in &radar {
        let k_low = hit.key.to_ascii_lowercase();
        if all_keys_lower.contains(&k_low) {
            cited_lower.insert(k_low);
            continue;
        }
        // Typst-eigene Querverweise (@tab-1, @fig-1 etc.) ignorieren
        if labels.contains(&k_low) {
            continue;
        }
        dead_set.insert(hit.key.clone());
        findings.push(BibHygieneFinding {
            severity: BibHygieneSeverity::Error,
            kind: BibHygieneKind::DeadCitation,
            key: hit.key.clone(),
            related_key: None,
            file: Some(hit.file.clone()),
            line: Some(hit.line),
            char_start: Some(hit.char_start),
            char_end: Some(hit.char_end),
            message: format!("Toter Verweis '@{}' in '{}' (Zeile {}).", hit.key, hit.chapter_title, hit.line),
        });
    }

    let mut cited_keys = Vec::new();
    let mut unused_keys = Vec::new();
    for entry in entries {
        if cited_lower.contains(&entry.key.to_ascii_lowercase()) {
            cited_keys.push(entry.key.clone());
        } else {
            unused_keys.push(entry.key.clone());
            findings.push(BibHygieneFinding {
                severity: BibHygieneSeverity::Info,
                kind: BibHygieneKind::UnusedEntry,
                key: entry.key.clone(),
                related_key: None,
                file: None,
                line: Some(entry.line),
                char_start: None,
                char_end: None,
                message: format!("Eintrag '{}' wird im Text noch nicht zitiert.", entry.key),
            });
        }
    }

    let mut incomplete_keys: Vec<String> = incomplete_set.into_iter().collect();
    incomplete_keys.sort();
    let mut dead_keys: Vec<String> = dead_set.into_iter().collect();
    dead_keys.sort();

    BibHygieneReport {
        findings,
        cited_keys,
        unused_keys,
        incomplete_keys,
        dead_keys,
    }
}

/// Führt `bib_hygiene` direkt über alle aktiven Kapitel eines `LoadedProject` aus.
pub fn run_project_bib_hygiene(loaded: &LoadedProject) -> Result<BibHygieneReport, CoreError> {
    let entries = crate::bib::load_bib_entries(
        &loaded.root_dir,
        Some(&loaded.manifest.bibliography.file),
    )?;
    let mut chapters = Vec::new();
    for blk in loaded.manifest.effective_book() {
        if !blk.include_in_export || blk.block_type != "chapter" {
            continue;
        }
        if let Some(ref rel) = blk.file {
            if let Ok(abs) = loaded.resolve_project_file(rel) {
                if abs.is_file() {
                    if let Ok(content) = read_manuscript(&abs) {
                        chapters.push((
                            abs.to_string_lossy().into_owned(),
                            blk.title.clone(),
                            content,
                        ));
                    }
                }
            }
        }
    }
    Ok(run_bib_hygiene(&entries, &chapters))
}
