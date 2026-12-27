//! TaxoLang-Notizkasten, dynamische Fachprofile, Kapitel-Radar und ProjektGedächtnis-Hooks (Spec 014).
//!
//! Unterstützt zwei austauschbare Engines:
//! - `taxolang-native` (Standard): bindet das lokale `taxo`-Crate (v0.2.0) direkt nativ ein.
//! - Fallback (ohne Feature): schlanker, reiner Rust-Parser für `.taxo` und `.profile.toml`.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::error::CoreError;
use crate::prosa_lexer::{lex_prosa_typst, SpanKind};

pub const TAXO_DIR_NAME: &str = "taxo";
pub const TAXO_PROFILE_FILE_NAME: &str = ".profile.toml";
const PORTRAIT_EXTS: &[&str] = &["jpg", "jpeg", "png", "webp", "svg"];

pub const BUILTIN_ALLGEMEIN_PROFILE_TOML: &str = r#"# TaxoLang Autoren-Standardprofil für Schreibmaschine RS
[profile]
name = "allgemein"
version = "1.0.0"
description = "Allgemeines Autorenprofil (Figuren, Orte, Autoren, Begriffe, Ereignisse, Zutaten & Arten)."
file_extension = ".taxo"

[taxonomy]
hierarchy_field = "parent"
kind_field = "category"
allowed_kinds = ["figur", "ort", "autor", "begriff", "ereignis", "zutat", "art", "notiz"]

[frontmatter]
required = ["title", "category"]
optional = [
  "parent",
  "date",
  "subtitle",
  "ort",
  "rolle",
  "quelle",
  "saison",
  "lagerung",
  "ersatz",
  "biografie",
]

[frontmatter.fields]
title = { type = "string", required = true }
category = { type = "enum", values = ["figur", "ort", "autor", "begriff", "ereignis", "zutat", "art", "notiz"], required = true }
parent = { type = "string" }
date = { type = "string" }
subtitle = { type = "string" }
ort = { type = "string" }
rolle = { type = "string" }
quelle = { type = "string" }
saison = { type = "string" }
lagerung = { type = "string" }
ersatz = { type = "string" }

[sigils.names]
qualifiers = ["de", "en", "syn", "kurz"]

[sigils.relations]
allowed = ["Kennt", "Verwandt", "Befindet", "Erzeugt", "Verwechslung", "Bestandteil"]

[media]
hero_suffix = "portrait"
allowed_suffixes = ["portrait", "default", "detail", "map", "diagram"]
require_metadata = false
"#;

/// Spezifikation eines einzelnen Frontmatter-Feldes aus `.profile.toml`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaxoFieldSpec {
    pub name: String,
    pub field_type: String,
    #[serde(default)]
    pub values: Vec<String>,
    #[serde(default)]
    pub required: bool,
    #[serde(default)]
    pub core: bool,
}

/// Normalisierte Profil-Beschreibung für den dynamischen Profil-Editor im Frontend.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaxoProfile {
    pub name: String,
    pub description: String,
    pub categories: Vec<String>,
    pub core_fields: Vec<TaxoFieldSpec>,
    pub extra_fields: Vec<TaxoFieldSpec>,
    pub allowed_relations: Vec<String>,
    pub alias_types: Vec<String>,
    pub hero_suffix: String,
    pub source: String,
    pub engine: String,
}

/// Gerichtete Relation (`&Typ{ziel}`) eines Zettels.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaxoRelation {
    pub relation_type: String,
    pub target: String,
}

/// Merkmal/Attribut (`#Key{wert%einheit}`) eines Zettels.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaxoAttribute {
    pub key: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
}

/// Normalisierter TaxoLang-Zettel für Notizkasten, Editor, Radar und Buch-Bauplan.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TaxoCard {
    pub id: String,
    pub file_name: String,
    pub title: String,
    pub category: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub parents: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub synonyms: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub attributes: Vec<TaxoAttribute>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub relations: Vec<TaxoRelation>,
    pub fields: BTreeMap<String, String>,
    pub body: String,
    pub summary: String,
    pub raw: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub portrait_rel: Option<String>,
}

/// Fundstelle im inkrementellen Kapitel- & Abschnitts-Radar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RadarHit {
    pub card_id: String,
    pub file: String,
    pub chapter_title: String,
    pub section: String,
    pub line: usize,
    pub char_start: usize,
    pub char_end: usize,
    pub matched_term: String,
    pub source: String,
    pub snippet: String,
}

/// Gruppierung gemeinsamer Auftritte pro Kapitel & Abschnitt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RadarSectionGroup {
    pub file: String,
    pub chapter_title: String,
    pub section: String,
    pub matched_card_ids: Vec<String>,
    pub hits: Vec<RadarHit>,
}

/// Kompakte Faktenkarte für `build_chapter_context` (KI-freie Weichenstellung für Spec 021).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChapterContextCard {
    pub id: String,
    pub title: String,
    pub category: String,
    #[serde(default)]
    pub synonyms: Vec<String>,
    #[serde(default)]
    pub core_fields: BTreeMap<String, String>,
    #[serde(default)]
    pub relations: Vec<TaxoRelation>,
    pub summary: String,
}

/// Token-sparsames Kapitel-Kontextpaket für das spätere ProjektGedächtnis (`text_core`, Spec 021).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChapterContextPacket {
    pub chapter_path: String,
    pub section_range: Option<(usize, usize)>,
    pub cards: Vec<ChapterContextCard>,
}

/// Ungespeicherter Zettel-Entwurf zur Prüfung im Profil-Zettel-Editor (Spec 014 §6 / Spec 021).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TaxoDraft {
    pub suggested_id: String,
    pub title: String,
    pub category: String,
    pub parent: Option<String>,
    pub date: Option<String>,
    pub synonyms: Vec<String>,
    pub tags: Vec<String>,
    pub fields: BTreeMap<String, String>,
    pub body: String,
    pub source_hint: String,
}

impl TaxoDraft {
    /// Konvertiert den Entwurf in einen speicherbaren `TaxoCard` (schreibt nicht auf die Platte).
    pub fn to_card(&self) -> TaxoCard {
        let id = if self.suggested_id.trim().is_empty() {
            slugify_taxo_id(&self.title)
        } else {
            slugify_taxo_id(&self.suggested_id)
        };
        let mut card = TaxoCard {
            id: id.clone(),
            file_name: format!("{id}.taxo"),
            title: self.title.trim().to_string(),
            category: if self.category.trim().is_empty() {
                "notiz".to_string()
            } else {
                self.category.trim().to_string()
            },
            parent: self
                .parent
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToOwned::to_owned),
            date: self
                .date
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToOwned::to_owned),
            synonyms: dedup_strings(&self.synonyms),
            tags: dedup_strings(&self.tags),
            fields: self.fields.clone(),
            body: self.body.clone(),
            summary: make_summary(&self.body),
            ..Default::default()
        };
        card.raw = serialize_taxo_card(&card);
        card
    }
}

/// Name der aktuell einkompilierten TaxoLang-Engine.
pub fn taxo_engine_name() -> &'static str {
    #[cfg(feature = "taxolang-native")]
    {
        "taxolang-native"
    }
    #[cfg(not(feature = "taxolang-native"))]
    {
        "fallback-rust"
    }
}

pub fn taxo_dir(project_dir: &Path) -> PathBuf {
    project_dir.join(TAXO_DIR_NAME)
}

/// Erzeugt eine sichere, dateisystemtaugliche Zettel-ID.
pub fn slugify_taxo_id(input: &str) -> String {
    let mut out = String::new();
    let mut last_sep = false;
    for ch in input.trim().chars() {
        match ch {
            'ä' | 'Ä' => {
                out.push_str("ae");
                last_sep = false;
            }
            'ö' | 'Ö' => {
                out.push_str("oe");
                last_sep = false;
            }
            'ü' | 'Ü' => {
                out.push_str("ue");
                last_sep = false;
            }
            'ß' => {
                out.push_str("ss");
                last_sep = false;
            }
            c if c.is_ascii_alphanumeric() => {
                out.push(c);
                last_sep = false;
            }
            '_' | '-' | ' ' => {
                if !out.is_empty() && !last_sep {
                    out.push('_');
                    last_sep = true;
                }
            }
            _ => {}
        }
    }
    let clean = out.trim_matches(['_', '-']).to_string();
    if clean.is_empty() {
        "zettel".to_string()
    } else {
        clean.chars().take(64).collect()
    }
}

fn validate_taxo_id(id: &str) -> Result<String, CoreError> {
    let clean = id.trim().trim_end_matches(".taxo").trim();
    if clean.is_empty()
        || clean.contains('/')
        || clean.contains('\\')
        || clean.contains("..")
        || clean.contains('\0')
    {
        return Err(CoreError::InvalidPath(format!(
            "Ungültige TaxoLang-Zettel-ID: '{id}'"
        )));
    }
    Ok(clean.to_string())
}

fn dedup_strings(items: &[String]) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for it in items {
        let trimmed = it.trim();
        if trimmed.is_empty() {
            continue;
        }
        let key = trimmed.to_lowercase();
        if seen.insert(key) {
            out.push(trimmed.to_string());
        }
    }
    out
}

/// Entfernt TaxoLang-Kommentare (`-- ...`, `[- ... -]`) und löst Sigils zu lesbarem Klartext auf.
pub fn taxo_body_to_plain(body: &str) -> String {
    let clean = strip_taxo_comments(body);
    let mut out = clean;

    let entity_re = Regex::new(r"@([^{}\s]+)\{[^}]*\}").expect("regex");
    out = entity_re.replace_all(&out, "$1").into_owned();

    let alias_re = Regex::new(r"~([^{}\n]+?)\{[^}]*\}").expect("regex");
    out = alias_re.replace_all(&out, "$1").into_owned();

    let attr_unit_re = Regex::new(r"#([A-Za-zÄÖÜäöüß0-9_-]+)\{([^}%]+)%([^}]+)\}").expect("regex");
    out = attr_unit_re.replace_all(&out, "$1: $2 $3").into_owned();

    let attr_val_re = Regex::new(r"#([A-Za-zÄÖÜäöüß0-9_-]+)\{([^}]+)\}").expect("regex");
    out = attr_val_re.replace_all(&out, "$1: $2").into_owned();

    let rel_re = Regex::new(r"&([A-Za-zÄÖÜäöüß0-9_-]+)\{([^}]+)\}").expect("regex");
    out = rel_re.replace_all(&out, "$1: $2").into_owned();

    // Einzelne Sigils bereinigen
    let simple_re = Regex::new(r"(^|[\s(])[@~#&]([A-Za-zÄÖÜäöüß0-9_-]+)").expect("regex");
    out = simple_re.replace_all(&out, "$1$2").into_owned();

    // Abschnitts-Überschriften `== Titel ==` lesbar halten
    let sec_re = Regex::new(r"(?m)^==+\s*(.+?)\s*==+\s*$").expect("regex");
    out = sec_re.replace_all(&out, "$1:").into_owned();

    // Markdown-Stark-/Kursiv-Reste glätten
    out = out.replace("**", "");
    out.trim().to_string()
}

fn strip_taxo_comments(input: &str) -> String {
    let mut s = input.to_string();
    while let Some(start) = s.find("[-") {
        if let Some(rel_end) = s[start + 2..].find("-]") {
            s.replace_range(start..start + 2 + rel_end + 2, "");
        } else {
            s.truncate(start);
            break;
        }
    }
    let mut lines = Vec::new();
    for line in s.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("--") {
            continue;
        }
        lines.push(line);
    }
    lines.join("\n")
}

fn make_summary(body: &str) -> String {
    let plain = taxo_body_to_plain(body);
    let compact = plain.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut iter = compact.chars();
    let head: String = iter.by_ref().take(180).collect();
    if iter.next().is_some() {
        format!("{head}…")
    } else {
        head
    }
}

fn split_frontmatter_and_body(raw: &str) -> (Option<&str>, &str) {
    let input = raw.strip_prefix('\u{feff}').unwrap_or(raw);
    let (first_line, rest) = match input.split_once('\n') {
        Some((l, r)) => (l, r),
        None => (input, ""),
    };
    if first_line.trim_end_matches('\r').trim() != "---" {
        return (None, input);
    }
    let mut offset = 0usize;
    for line in rest.split_inclusive('\n') {
        let trimmed = line.trim_end_matches(['\r', '\n']).trim();
        if trimmed == "---" {
            let fm = &rest[..offset];
            let body = &rest[offset + line.len()..];
            return (Some(fm), body);
        }
        offset += line.len();
    }
    (None, input)
}

fn json_value_to_string(v: &serde_json::Value) -> String {
    match v {
        serde_json::Value::Null => String::new(),
        serde_json::Value::Bool(b) => b.to_string(),
        serde_json::Value::Number(n) => n.to_string(),
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Array(arr) => arr
            .iter()
            .map(json_value_to_string)
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(", "),
        serde_json::Value::Object(map) => map
            .iter()
            .map(|(k, val)| format!("{k}: {}", json_value_to_string(val)))
            .collect::<Vec<_>>()
            .join("; "),
    }
}

fn json_value_to_string_list(v: &serde_json::Value) -> Vec<String> {
    match v {
        serde_json::Value::Array(arr) => arr
            .iter()
            .map(json_value_to_string)
            .filter(|s| !s.trim().is_empty())
            .collect(),
        serde_json::Value::String(s) => s
            .split(',')
            .map(|p| p.trim().to_string())
            .filter(|p| !p.is_empty())
            .collect(),
        _ => Vec::new(),
    }
}

fn humanize_stem(stem: &str) -> String {
    stem.replace('_', " ").replace('-', " ").trim().to_string()
}

fn extract_sigils_regex(
    body: &str,
) -> (Vec<String>, Vec<String>, Vec<TaxoAttribute>, Vec<TaxoRelation>) {
    let clean = strip_taxo_comments(body);
    let mut synonyms = Vec::new();
    let mut tags = Vec::new();
    let mut attrs = Vec::new();
    let mut relations = Vec::new();

    let alias_br = Regex::new(r"~([^{}\n~#@&]+?)\{[^}]*\}").expect("regex");
    for cap in alias_br.captures_iter(&clean) {
        let label = cap[1].trim();
        if !label.is_empty() {
            synonyms.push(label.to_string());
        }
    }
    let alias_plain = Regex::new(r"(?:^|[\s(])~([A-Za-zÄÖÜäöüß][A-Za-zÄÖÜäöüß0-9_-]*)").expect("regex");
    for cap in alias_plain.captures_iter(&clean) {
        synonyms.push(cap[1].trim().to_string());
    }

    let attr_br = Regex::new(r"#([A-Za-zÄÖÜäöüß][A-Za-zÄÖÜäöüß0-9_-]*)\{([^}]*)\}").expect("regex");
    for cap in attr_br.captures_iter(&clean) {
        let key = cap[1].trim().to_string();
        let inner = cap[2].trim();
        let (value, unit) = if let Some((v, u)) = inner.split_once('%') {
            (Some(v.trim().to_string()), Some(u.trim().to_string()))
        } else {
            (Some(inner.to_string()), None)
        };
        attrs.push(TaxoAttribute { key, value, unit });
    }
    let tag_plain = Regex::new(r"(?:^|[\s(*])#([A-Za-zÄÖÜäöüß][A-Za-zÄÖÜäöüß0-9_-]*)(?:$|[.,;:!?\s)*])").expect("regex");
    for cap in tag_plain.captures_iter(&clean) {
        let k = cap[1].trim().to_string();
        if !k.is_empty() {
            tags.push(k.clone());
            attrs.push(TaxoAttribute {
                key: k,
                value: None,
                unit: None,
            });
        }
    }

    let rel_br = Regex::new(r"&([A-Za-zÄÖÜäöüß][A-Za-zÄÖÜäöüß0-9_-]*)\{([^}]+)\}").expect("regex");
    for cap in rel_br.captures_iter(&clean) {
        relations.push(TaxoRelation {
            relation_type: cap[1].trim().to_string(),
            target: cap[2].trim().to_string(),
        });
    }

    (synonyms, tags, attrs, relations)
}

#[cfg(not(feature = "taxolang-native"))]
fn parse_fallback_frontmatter(fm: &str) -> BTreeMap<String, serde_json::Value> {
    let mut map = BTreeMap::new();
    let mut current_list_key: Option<String> = None;

    for raw_line in fm.lines() {
        let line = raw_line.trim_end_matches('\r');
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if let Some(item) = trimmed.strip_prefix("- ") {
            if let Some(ref key) = current_list_key {
                let entry = map
                    .entry(key.clone())
                    .or_insert_with(|| serde_json::Value::Array(Vec::new()));
                if let serde_json::Value::Array(arr) = entry {
                    arr.push(serde_json::Value::String(
                        item.trim().trim_matches('"').trim_matches('\'').to_string(),
                    ));
                }
            }
            continue;
        }
        if let Some((k, v)) = trimmed.split_once(':') {
            let key = k.trim().to_string();
            let val = v.trim();
            if val.is_empty() {
                current_list_key = Some(key.clone());
                map.entry(key)
                    .or_insert_with(|| serde_json::Value::Array(Vec::new()));
            } else if val.starts_with('[') && val.ends_with(']') {
                current_list_key = None;
                let inner = &val[1..val.len() - 1];
                let items: Vec<serde_json::Value> = inner
                    .split(',')
                    .map(|p| p.trim().trim_matches('"').trim_matches('\'').to_string())
                    .filter(|p| !p.is_empty())
                    .map(serde_json::Value::String)
                    .collect();
                map.insert(key, serde_json::Value::Array(items));
            } else {
                current_list_key = None;
                let cleaned = val.trim_matches('"').trim_matches('\'').to_string();
                map.insert(key, serde_json::Value::String(cleaned));
            }
        }
    }
    map
}

/// Parst einen `.taxo`-Quelltext (über `taxo`-Crate oder eingebauten Rust-Fallback).
pub fn parse_taxo_card(id: &str, file_name: &str, raw: &str) -> Result<TaxoCard, CoreError> {
    let clean_raw = raw.strip_prefix('\u{feff}').unwrap_or(raw);
    let (_fm, body_slice) = split_frontmatter_and_body(clean_raw);
    let body = body_slice.trim_start_matches(['\r', '\n']).to_string();

    #[cfg(feature = "taxolang-native")]
    let (meta, mut synonyms, mut tags, attributes, relations) = match taxo::parse_document(clean_raw)
    {
        Ok(doc) => {
            let mut synonyms: Vec<String> = Vec::new();
            let mut tags: Vec<String> = Vec::new();
            let mut attributes: Vec<TaxoAttribute> = Vec::new();
            let mut relations: Vec<TaxoRelation> = Vec::new();
            for node in doc.all_nodes() {
                match node {
                    taxo::ast::InlineNode::Alias { label, .. } => {
                        synonyms.push(label.clone());
                    }
                    taxo::ast::InlineNode::Attribute { key, value, unit } => {
                        if value.is_none() {
                            tags.push(key.clone());
                        }
                        attributes.push(TaxoAttribute {
                            key: key.clone(),
                            value: value.clone(),
                            unit: unit.clone(),
                        });
                    }
                    taxo::ast::InlineNode::Relation {
                        relation_type,
                        target,
                    } => {
                        if let Some(t) = target {
                            relations.push(TaxoRelation {
                                relation_type: relation_type.clone(),
                                target: t.clone(),
                            });
                        }
                    }
                    _ => {}
                }
            }
            (doc.meta.clone(), synonyms, tags, attributes, relations)
        }
        Err(err) => {
            return Err(CoreError::InvalidPath(format!(
                "TaxoLang-Parsefehler in '{file_name}': {err}"
            )));
        }
    };

    #[cfg(not(feature = "taxolang-native"))]
    let (meta, mut synonyms, mut tags, attributes, relations) = {
        let meta = _fm.map(parse_fallback_frontmatter).unwrap_or_default();
        let (synonyms, tags, attributes, relations) = extract_sigils_regex(&body);
        (meta, synonyms, tags, attributes, relations)
    };

    // Zusätzliche Sicherheit: falls nativer Parser Inline-Sigils in Edge-Cases anders gruppiert, nur ergänzen
    let mut fields: BTreeMap<String, String> = BTreeMap::new();
    for (k, v) in &meta {
        let s = json_value_to_string(v);
        if !s.is_empty() {
            fields.insert(k.clone(), s);
        }
    }

    if let Some(v) = meta.get("synonyms").or_else(|| meta.get("aliases")) {
        synonyms.extend(json_value_to_string_list(v));
    }
    if let Some(v) = meta.get("tags") {
        tags.extend(json_value_to_string_list(v));
    }

    let title = meta
        .get("title")
        .or_else(|| meta.get("name"))
        .map(json_value_to_string)
        .filter(|s| !s.trim().is_empty())
        .or_else(|| {
            let genus = meta.get("genus").map(json_value_to_string).unwrap_or_default();
            let ep = meta.get("epithet").map(json_value_to_string).unwrap_or_default();
            let comb = format!("{genus} {ep}").trim().to_string();
            if comb.is_empty() { None } else { Some(comb) }
        })
        .unwrap_or_else(|| humanize_stem(id));

    let category = meta
        .get("category")
        .or_else(|| meta.get("kind"))
        .or_else(|| meta.get("rank"))
        .map(json_value_to_string)
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "notiz".to_string());

    let parent = meta
        .get("parent")
        .map(json_value_to_string)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let parents = meta
        .get("parents")
        .map(json_value_to_string_list)
        .unwrap_or_default();

    let date = ["date", "year", "datum", "jahr", "zeitraum"]
        .iter()
        .find_map(|k| meta.get(*k).map(json_value_to_string).filter(|s| !s.trim().is_empty()));

    // Sicherstellen, dass keine Duplikate in Synonymen/Tags landen
    let synonyms = dedup_strings(&synonyms);
    let tags = dedup_strings(&tags);
    let summary = make_summary(&body);

    // Unused helper warning prevention in native mode
    #[cfg(feature = "taxolang-native")]
    let _ = extract_sigils_regex;

    Ok(TaxoCard {
        id: id.to_string(),
        file_name: file_name.to_string(),
        title,
        category,
        parent,
        parents,
        date,
        synonyms,
        tags,
        attributes,
        relations,
        fields,
        body,
        summary,
        raw: clean_raw.to_string(),
        portrait_rel: None,
    })
}

fn yaml_quote(s: &str) -> String {
    let escaped = s.replace('\\', "\\\\").replace('"', "\\\"");
    format!("\"{escaped}\"")
}

/// Serialisiert einen `TaxoCard` als saubere UTF-8-`.taxo`-Datei (kompatibel mit beiden Engines).
pub fn serialize_taxo_card(card: &TaxoCard) -> String {
    let mut lines: Vec<String> = Vec::new();
    lines.push("---".to_string());
    lines.push(format!("title: {}", yaml_quote(card.title.trim())));
    lines.push(format!(
        "category: {}",
        yaml_quote(if card.category.trim().is_empty() {
            "notiz"
        } else {
            card.category.trim()
        })
    ));
    if let Some(ref p) = card.parent {
        if !p.trim().is_empty() {
            lines.push(format!("parent: {}", yaml_quote(p.trim())));
        }
    }
    if !card.parents.is_empty() {
        let joined = card
            .parents
            .iter()
            .map(|p| yaml_quote(p.trim()))
            .collect::<Vec<_>>()
            .join(", ");
        lines.push(format!("parents: [{joined}]"));
    }
    if let Some(ref d) = card.date {
        if !d.trim().is_empty() {
            lines.push(format!("date: {}", yaml_quote(d.trim())));
        }
    }
    let syns = dedup_strings(&card.synonyms);
    if !syns.is_empty() {
        let joined = syns.iter().map(|s| yaml_quote(s)).collect::<Vec<_>>().join(", ");
        lines.push(format!("synonyms: [{joined}]"));
    }
    let tgs = dedup_strings(&card.tags);
    if !tgs.is_empty() {
        let joined = tgs.iter().map(|t| yaml_quote(t)).collect::<Vec<_>>().join(", ");
        lines.push(format!("tags: [{joined}]"));
    }

    const RESERVED: &[&str] = &[
        "title", "category", "parent", "parents", "date", "synonyms", "aliases", "tags",
    ];
    for (k, v) in &card.fields {
        let key = k.trim();
        let val = v.trim();
        if key.is_empty() || val.is_empty() || RESERVED.contains(&key) {
            continue;
        }
        lines.push(format!("{key}: {}", yaml_quote(val)));
    }
    lines.push("---".to_string());

    let mut out = lines.join("\n");
    out.push('\n');
    let body = card.body.trim_end();
    if !body.is_empty() {
        out.push('\n');
        out.push_str(body);
        out.push('\n');
    }
    out
}

fn build_profile_from_toml(toml_str: &str, source: String) -> Result<TaxoProfile, CoreError> {
    let root: toml::Value = toml::from_str(toml_str).map_err(|e| {
        CoreError::InvalidPath(format!("Ungültiges TaxoLang-Profil '{source}': {e}"))
    })?;
    let ptab = root.get("profile").and_then(toml::Value::as_table);
    let name = ptab
        .and_then(|t| t.get("name"))
        .and_then(toml::Value::as_str)
        .unwrap_or("allgemein")
        .to_string();
    let description = ptab
        .and_then(|t| t.get("description"))
        .and_then(toml::Value::as_str)
        .unwrap_or("")
        .to_string();

    let mut categories: Vec<String> = Vec::new();
    let mut allowed_relations: Vec<String> = Vec::new();
    let mut alias_types: Vec<String> = Vec::new();
    let mut hero_suffix = "portrait".to_string();
    let mut core_fields = Vec::new();
    let mut extra_fields = Vec::new();

    #[cfg(feature = "taxolang-native")]
    {
        if let Ok(native) = taxo::profile::Profile::from_toml_str(toml_str, &source) {
            allowed_relations = native.allowed_relations;
            alias_types = native.alias_types;
            if let Some(hs) = native.media.hero_suffix {
                hero_suffix = hs;
            }
            for (fname, spec) in native.frontmatter.fields {
                if matches!(fname.as_str(), "category" | "kind" | "rank") && !spec.values.is_empty() {
                    categories = spec.values.clone();
                }
                let is_core = spec.required
                    || matches!(fname.as_str(), "title" | "category" | "kind" | "rank" | "parent" | "date");
                let converted = TaxoFieldSpec {
                    name: fname,
                    field_type: spec.field_type.unwrap_or_else(|| "string".to_string()),
                    values: spec.values,
                    required: spec.required,
                    core: is_core,
                };
                if is_core {
                    core_fields.push(converted);
                } else {
                    extra_fields.push(converted);
                }
            }
        }
    }

    #[cfg(not(feature = "taxolang-native"))]
    {
        if let Some(tax) = root.get("taxonomy").and_then(toml::Value::as_table) {
            if let Some(arr) = tax.get("allowed_kinds").and_then(toml::Value::as_array) {
                categories = arr
                    .iter()
                    .filter_map(toml::Value::as_str)
                    .map(ToOwned::to_owned)
                    .collect();
            }
        }
        if let Some(media) = root.get("media").and_then(toml::Value::as_table) {
            if let Some(hs) = media.get("hero_suffix").and_then(toml::Value::as_str) {
                hero_suffix = hs.to_lowercase();
            }
        }
        if let Some(rel) = root
            .get("relations")
            .and_then(|r| r.get("allowed_types"))
            .or_else(|| {
                root.get("sigils")
                    .and_then(|s| s.get("relations"))
                    .and_then(|r| r.get("allowed"))
            })
            .and_then(toml::Value::as_array)
        {
            allowed_relations = rel
                .iter()
                .filter_map(toml::Value::as_str)
                .map(ToOwned::to_owned)
                .collect();
        }
        if let Some(al) = root
            .get("aliases")
            .and_then(|a| a.get("special_types"))
            .or_else(|| {
                root.get("sigils")
                    .and_then(|s| s.get("names"))
                    .and_then(|n| n.get("qualifiers"))
            })
            .and_then(toml::Value::as_array)
        {
            alias_types = al
                .iter()
                .filter_map(toml::Value::as_str)
                .map(ToOwned::to_owned)
                .collect();
        }

        let mut field_map: BTreeMap<String, TaxoFieldSpec> = BTreeMap::new();
        if let Some(fm) = root.get("frontmatter").and_then(toml::Value::as_table) {
            if let Some(req) = fm.get("required").and_then(toml::Value::as_array) {
                for r in req.iter().filter_map(toml::Value::as_str) {
                    field_map.entry(r.to_string()).or_insert_with(|| TaxoFieldSpec {
                        name: r.to_string(),
                        field_type: "string".to_string(),
                        values: Vec::new(),
                        required: true,
                        core: true,
                    }).required = true;
                }
            }
            if let Some(opt) = fm.get("optional").and_then(toml::Value::as_array) {
                for o in opt.iter().filter_map(toml::Value::as_str) {
                    field_map.entry(o.to_string()).or_insert_with(|| TaxoFieldSpec {
                        name: o.to_string(),
                        field_type: "string".to_string(),
                        values: Vec::new(),
                        required: false,
                        core: matches!(o, "title" | "category" | "parent" | "date"),
                    });
                }
            }
            if let Some(ft) = fm.get("fields").and_then(toml::Value::as_table) {
                for (fname, fval) in ft {
                    let tbl = fval.as_table();
                    let ftype = tbl
                        .and_then(|t| t.get("type"))
                        .and_then(toml::Value::as_str)
                        .unwrap_or("string")
                        .to_string();
                    let vals: Vec<String> = tbl
                        .and_then(|t| t.get("values"))
                        .and_then(toml::Value::as_array)
                        .map(|a| {
                            a.iter()
                                .filter_map(toml::Value::as_str)
                                .map(ToOwned::to_owned)
                                .collect()
                        })
                        .unwrap_or_default();
                    let req = tbl
                        .and_then(|t| t.get("required"))
                        .and_then(toml::Value::as_bool)
                        .unwrap_or(false);
                    if matches!(fname.as_str(), "category" | "kind" | "rank") && !vals.is_empty() {
                        categories = vals.clone();
                    }
                    field_map.insert(
                        fname.clone(),
                        TaxoFieldSpec {
                            name: fname.clone(),
                            field_type: ftype,
                            values: vals,
                            required: req,
                            core: req
                                || matches!(
                                    fname.as_str(),
                                    "title" | "category" | "kind" | "rank" | "parent" | "date"
                                ),
                        },
                    );
                }
            }
        }
        for spec in field_map.into_values() {
            if spec.core {
                core_fields.push(spec);
            } else {
                extra_fields.push(spec);
            }
        }
    }

    if categories.is_empty() {
        categories = vec![
            "figur", "ort", "autor", "begriff", "ereignis", "zutat", "art", "notiz",
        ]
        .into_iter()
        .map(ToOwned::to_owned)
        .collect();
    }

    Ok(TaxoProfile {
        name,
        description,
        categories,
        core_fields,
        extra_fields,
        allowed_relations,
        alias_types,
        hero_suffix,
        source,
        engine: taxo_engine_name().to_string(),
    })
}

/// Lädt `<projekt>/taxo/.profile.toml` (oder das eingebettete `allgemein`-Profil).
pub fn load_taxo_profile(project_dir: &Path) -> Result<TaxoProfile, CoreError> {
    let profile_path = taxo_dir(project_dir).join(TAXO_PROFILE_FILE_NAME);
    if profile_path.is_file() {
        let raw = fs::read_to_string(&profile_path).map_err(|source| CoreError::Io {
            path: profile_path.clone(),
            source,
        })?;
        let clean = raw.strip_prefix('\u{feff}').unwrap_or(&raw);
        return build_profile_from_toml(clean, profile_path.to_string_lossy().into_owned());
    }
    build_profile_from_toml(BUILTIN_ALLGEMEIN_PROFILE_TOML, "builtin:allgemein".to_string())
}

/// Schreibt eine Profil-Vorlage (`allgemein`, `biologie`, `warenkunde`, `kosmos`) nach `<projekt>/taxo/.profile.toml`.
pub fn init_taxo_profile(project_dir: &Path, preset: &str) -> Result<TaxoProfile, CoreError> {
    let dir = taxo_dir(project_dir);
    fs::create_dir_all(&dir).map_err(|source| CoreError::Io {
        path: dir.clone(),
        source,
    })?;

    let toml_src: String = {
        #[cfg(feature = "taxolang-native")]
        {
            if let Some(p) = taxo::profile::find_builtin_profile(preset) {
                p.toml.to_string()
            } else {
                BUILTIN_ALLGEMEIN_PROFILE_TOML.to_string()
            }
        }
        #[cfg(not(feature = "taxolang-native"))]
        {
            let _ = preset;
            BUILTIN_ALLGEMEIN_PROFILE_TOML.to_string()
        }
    };

    let target = dir.join(TAXO_PROFILE_FILE_NAME);
    fs::write(&target, toml_src.as_bytes()).map_err(|source| CoreError::Io {
        path: target.clone(),
        source,
    })?;
    load_taxo_profile(project_dir)
}

fn find_portrait_rel(tdir: &Path, id: &str, hero_suffix: &str) -> Option<String> {
    let entries = fs::read_dir(tdir).ok()?;
    let id_lc = id.to_ascii_lowercase();
    let hero_lc = hero_suffix.to_ascii_lowercase();
    let mut exact_portrait = None;
    let mut exact_hero = None;
    let mut fallback = None;

    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())?;
        if !PORTRAIT_EXTS.contains(&ext.as_str()) {
            continue;
        }
        let name = path.file_name().and_then(|n| n.to_str())?;
        let stem = path.file_stem().and_then(|s| s.to_str())?.to_ascii_lowercase();
        let rel = format!("{TAXO_DIR_NAME}/{name}");
        if stem == format!("{id_lc}.portrait") {
            exact_portrait = Some(rel);
        } else if !hero_lc.is_empty() && stem == format!("{id_lc}.{hero_lc}") {
            exact_hero = Some(rel);
        } else if stem == id_lc {
            fallback = Some(rel);
        }
    }

    exact_portrait.or(exact_hero).or(fallback)
}

/// Lädt Profil und alle `.taxo`-Zettel aus `<projekt>/taxo/` direkt in den Speicher (keine DB).
pub fn list_taxo_cards(project_dir: &Path) -> Result<(TaxoProfile, Vec<TaxoCard>), CoreError> {
    let profile = load_taxo_profile(project_dir)?;
    let dir = taxo_dir(project_dir);
    if !dir.is_dir() {
        return Ok((profile, Vec::new()));
    }
    let mut cards = Vec::new();
    let entries = fs::read_dir(&dir).map_err(|source| CoreError::Io {
        path: dir.clone(),
        source,
    })?;
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let is_taxo = path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("taxo"));
        if !is_taxo {
            continue;
        }
        let Some(file_name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        let raw = fs::read_to_string(&path).map_err(|source| CoreError::Io {
            path: path.clone(),
            source,
        })?;
        let mut card = match parse_taxo_card(stem, file_name, &raw) {
            Ok(c) => c,
            Err(_) => continue,
        };
        card.portrait_rel = find_portrait_rel(&dir, &card.id, &profile.hero_suffix);
        cards.push(card);
    }

    cards.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
    Ok((profile, cards))
}

/// Speichert einen strukturierten `TaxoCard` als UTF-8-`.taxo`-Datei.
pub fn save_taxo_card(project_dir: &Path, card: &TaxoCard) -> Result<TaxoCard, CoreError> {
    let id = if card.id.trim().is_empty() {
        slugify_taxo_id(&card.title)
    } else {
        validate_taxo_id(&card.id)?
    };
    let raw = serialize_taxo_card(card);
    save_taxo_card_raw(project_dir, &id, &raw)
}

/// Speichert eine `.taxo`-Datei direkt im Rohtext-Modus und liefert die frisch geparste Karte.
pub fn save_taxo_card_raw(project_dir: &Path, id: &str, raw: &str) -> Result<TaxoCard, CoreError> {
    let clean_id = validate_taxo_id(id)?;
    let dir = taxo_dir(project_dir);
    fs::create_dir_all(&dir).map_err(|source| CoreError::Io {
        path: dir.clone(),
        source,
    })?;
    let file_name = format!("{clean_id}.taxo");
    let path = dir.join(&file_name);
    fs::write(&path, raw.as_bytes()).map_err(|source| CoreError::Io {
        path: path.clone(),
        source,
    })?;
    let profile = load_taxo_profile(project_dir)?;
    let mut parsed = parse_taxo_card(&clean_id, &file_name, raw)?;
    parsed.portrait_rel = find_portrait_rel(&dir, &clean_id, &profile.hero_suffix);
    Ok(parsed)
}

/// Löscht eine `.taxo`-Datei (Porträtmedien bleiben unangetastet).
pub fn delete_taxo_card(project_dir: &Path, id: &str) -> Result<(), CoreError> {
    let clean_id = validate_taxo_id(id)?;
    let path = taxo_dir(project_dir).join(format!("{clean_id}.taxo"));
    if path.is_file() {
        fs::remove_file(&path).map_err(|source| CoreError::Io { path, source })?;
    }
    Ok(())
}

/// Kopiert ausgewählte externe `.taxo`-Dateien (oder ganze Ordner) samt passender Porträtmedien
/// und optionaler `.profile.toml` direkt nach `<project_dir>/taxo/`.
pub fn import_taxo_from_external(
    project_dir: &Path,
    source_paths: &[PathBuf],
) -> Result<Vec<TaxoCard>, CoreError> {
    let target_dir = taxo_dir(project_dir);
    fs::create_dir_all(&target_dir).map_err(|source| CoreError::Io {
        path: target_dir.clone(),
        source,
    })?;

    let mut taxo_files: Vec<PathBuf> = Vec::new();
    for src in source_paths {
        if src.is_dir() {
            let entries = fs::read_dir(src).map_err(|source| CoreError::Io {
                path: src.clone(),
                source,
            })?;
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_file()
                    && p.extension()
                        .and_then(|e| e.to_str())
                        .is_some_and(|e| e.eq_ignore_ascii_case("taxo"))
                {
                    taxo_files.push(p);
                }
            }
        } else if src.is_file() {
            taxo_files.push(src.clone());
        }
    }

    let profile_target = target_dir.join(TAXO_PROFILE_FILE_NAME);
    let mut imported = Vec::new();

    for file in taxo_files {
        let Some(file_name) = file.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        let Some(stem) = file.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        let dest = target_dir.join(file_name);
        fs::copy(&file, &dest).map_err(|source| CoreError::Io {
            path: dest.clone(),
            source,
        })?;

        if let Some(parent_dir) = file.parent() {
            // Optionale `.profile.toml` mitkopieren, wenn Zielprojekt noch keins besitzt
            let src_profile = parent_dir.join(TAXO_PROFILE_FILE_NAME);
            if src_profile.is_file() && !profile_target.exists() {
                let _ = fs::copy(&src_profile, &profile_target);
            }
            // Zugehörige Bilddateien (`<stem>.portrait.*`, `<stem>.*.{jpg,png,webp,...}`) mitnehmen
            let stem_lc = stem.to_ascii_lowercase();
            if let Ok(siblings) = fs::read_dir(parent_dir) {
                for sib in siblings.flatten() {
                    let sp = sib.path();
                    if !sp.is_file() {
                        continue;
                    }
                    let Some(ext) = sp.extension().and_then(|e| e.to_str()) else {
                        continue;
                    };
                    if !PORTRAIT_EXTS.contains(&ext.to_ascii_lowercase().as_str()) {
                        continue;
                    }
                    let Some(s_stem) = sp.file_stem().and_then(|s| s.to_str()) else {
                        continue;
                    };
                    let s_stem_lc = s_stem.to_ascii_lowercase();
                    if s_stem_lc == stem_lc || s_stem_lc.starts_with(&format!("{stem_lc}.")) {
                        if let Some(s_name) = sp.file_name() {
                            let _ = fs::copy(&sp, target_dir.join(s_name));
                        }
                    }
                }
            }
        }

        let raw = fs::read_to_string(&dest).map_err(|source| CoreError::Io {
            path: dest.clone(),
            source,
        })?;
        let profile = load_taxo_profile(project_dir)?;
        if let Ok(mut card) = parse_taxo_card(stem, file_name, &raw) {
            card.portrait_rel = find_portrait_rel(&target_dir, stem, &profile.hero_suffix);
            imported.push(card);
        }
    }

    Ok(imported)
}

/// 1-Klick-Migration älterer `lexikon.yaml`- oder `zeitschiene.yaml`-Dateien in `.taxo`-Zettel.
pub fn migrate_legacy_yaml(project_dir: &Path, yaml_path: &Path) -> Result<Vec<TaxoCard>, CoreError> {
    let raw = fs::read_to_string(yaml_path).map_err(|source| CoreError::Io {
        path: yaml_path.to_path_buf(),
        source,
    })?;
    let clean = raw.strip_prefix('\u{feff}').unwrap_or(&raw);
    let fname_lc = yaml_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let default_category = if fname_lc.contains("zeit") {
        "ereignis"
    } else {
        "begriff"
    };

    let entries = parse_legacy_yaml_entries(clean, default_category);
    let mut created = Vec::new();
    for card in entries {
        created.push(save_taxo_card(project_dir, &card)?);
    }
    Ok(created)
}

fn parse_legacy_yaml_entries(raw: &str, default_category: &str) -> Vec<TaxoCard> {
    let mut cards: Vec<TaxoCard> = Vec::new();
    let mut current: Option<TaxoCard> = None;

    let flush = |cur: &mut Option<TaxoCard>, out: &mut Vec<TaxoCard>| {
        if let Some(mut c) = cur.take() {
            if c.title.trim().is_empty() {
                return;
            }
            if c.id.trim().is_empty() {
                c.id = slugify_taxo_id(&c.title);
            }
            if c.category.trim().is_empty() {
                c.category = default_category.to_string();
            }
            c.file_name = format!("{}.taxo", c.id);
            c.summary = make_summary(&c.body);
            out.push(c);
        }
    };

    for raw_line in raw.lines() {
        let line = raw_line.trim_end_matches('\r');
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("- ") {
            flush(&mut current, &mut cards);
            let mut card = TaxoCard {
                category: default_category.to_string(),
                ..Default::default()
            };
            if let Some((k, v)) = rest.split_once(':') {
                apply_legacy_kv(&mut card, k.trim(), v.trim());
            } else {
                card.title = rest.trim_matches('"').trim_matches('\'').to_string();
            }
            current = Some(card);
        } else if !line.starts_with(' ') && !line.starts_with('\t') && trimmed.ends_with(':') {
            flush(&mut current, &mut cards);
            let key = trimmed.trim_end_matches(':').trim().trim_matches('"');
            current = Some(TaxoCard {
                id: slugify_taxo_id(key),
                title: key.to_string(),
                category: default_category.to_string(),
                ..Default::default()
            });
        } else if let Some((k, v)) = trimmed.split_once(':') {
            if let Some(ref mut card) = current {
                apply_legacy_kv(card, k.trim(), v.trim());
            }
        }
    }
    flush(&mut current, &mut cards);
    cards
}

fn apply_legacy_kv(card: &mut TaxoCard, key: &str, raw_val: &str) {
    let val = raw_val.trim_matches('"').trim_matches('\'').trim();
    match key.to_ascii_lowercase().as_str() {
        "title" | "titel" | "name" | "begriff" => card.title = val.to_string(),
        "id" => card.id = slugify_taxo_id(val),
        "category" | "kategorie" | "typ" | "kind" => card.category = val.to_string(),
        "parent" | "oberbegriff" => {
            if !val.is_empty() {
                card.parent = Some(val.to_string());
            }
        }
        "date" | "datum" | "year" | "jahr" | "zeitraum" => {
            if !val.is_empty() {
                card.date = Some(val.to_string());
            }
        }
        "synonyms" | "synonyme" | "aliases" | "alias" => {
            let inner = val.trim_start_matches('[').trim_end_matches(']');
            for part in inner.split(',') {
                let s = part.trim().trim_matches('"').trim_matches('\'');
                if !s.is_empty() {
                    card.synonyms.push(s.to_string());
                }
            }
        }
        "tags" => {
            let inner = val.trim_start_matches('[').trim_end_matches(']');
            for part in inner.split(',') {
                let s = part.trim().trim_matches('"').trim_matches('\'');
                if !s.is_empty() {
                    card.tags.push(s.to_string());
                }
            }
        }
        "text" | "beschreibung" | "description" | "notiz" | "body" => {
            if !card.body.is_empty() {
                card.body.push_str("\n\n");
            }
            card.body.push_str(val);
        }
        other => {
            if !val.is_empty() {
                card.fields.insert(other.to_string(), val.to_string());
            }
        }
    }
}

fn byte_to_utf16_offset(s: &str, byte_idx: usize) -> usize {
    let safe = byte_idx.min(s.len());
    s[..safe].encode_utf16().count()
}

fn line_info_for_byte(src: &str, byte_idx: usize) -> (usize, String) {
    let safe = byte_idx.min(src.len());
    let line_no = src[..safe].bytes().filter(|&b| b == b'\n').count() + 1;
    let line_start = src[..safe].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let line_end = src[safe..]
        .find('\n')
        .map(|i| safe + i)
        .unwrap_or(src.len());
    let snippet = src[line_start..line_end].trim().chars().take(120).collect();
    (line_no, snippet)
}

fn build_section_map(src: &str) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    let mut offset = 0usize;
    for line in src.split_inclusive('\n') {
        let trimmed = line.trim_start();
        if trimmed.starts_with("= ") || trimmed.starts_with("== ") || trimmed.starts_with("=== ") {
            let title = trimmed.trim_start_matches('=').trim().to_string();
            if !title.is_empty() {
                out.push((offset, title));
            }
        }
        offset += line.len();
    }
    out
}

fn section_at_byte(sections: &[(usize, String)], byte_idx: usize, fallback: &str) -> String {
    sections
        .iter()
        .rev()
        .find(|(pos, _)| *pos <= byte_idx)
        .map(|(_, title)| title.clone())
        .unwrap_or_else(|| fallback.to_string())
}

fn is_word_boundary_char(ch: char) -> bool {
    !(ch.is_alphanumeric() || ch == '_')
}

fn find_term_hits_in_slice(haystack: &str, needle: &str) -> Vec<(usize, usize)> {
    let mut hits = Vec::new();
    let n_lc = needle.to_lowercase();
    let h_lc = haystack.to_lowercase();
    if n_lc.len() < 2 {
        return hits;
    }
    let mut start = 0usize;
    while let Some(rel) = h_lc[start..].find(&n_lc) {
        let s = start + rel;
        let e = s + n_lc.len();
        let left_ok = h_lc[..s]
            .chars()
            .next_back()
            .is_none_or(is_word_boundary_char);
        let right_ok = h_lc[e..].chars().next().is_none_or(is_word_boundary_char);
        if left_ok && right_ok {
            // Nur übernehmen, wenn Byte-Grenzen im Originalstring übereinstimmen
            if haystack.is_char_boundary(s) && haystack.is_char_boundary(e) {
                hits.push((s, e));
            }
        }
        start = s + n_lc.chars().next().map(char::len_utf8).unwrap_or(1);
    }
    hits
}

/// Scannt ein Kapitel nach Zettel-Titeln, `~`-Synonymen und `#anker("ID")`.
pub fn scan_chapter_radar(
    cards: &[TaxoCard],
    file: &str,
    chapter_title: &str,
    content: &str,
) -> Vec<RadarHit> {
    if cards.is_empty() || content.is_empty() {
        return Vec::new();
    }
    let sections = build_section_map(content);
    let anker_re = Regex::new(r#"#anker\(\s*"([^"]+)"\s*\)"#).expect("valid regex");
    let mut id_lookup: HashMap<String, &TaxoCard> = HashMap::new();
    for c in cards {
        id_lookup.insert(c.id.to_ascii_lowercase(), c);
    }

    let mut hits = Vec::new();
    let spans = lex_prosa_typst(content);
    let mut ignored_ranges: Vec<(usize, usize)> = Vec::new();
    for span in &spans {
        if matches!(
            span.kind,
            SpanKind::LineComment | SpanKind::BlockComment | SpanKind::RawBlock | SpanKind::RawInline
        ) {
            ignored_ranges.push((span.start, span.end));
        }
    }

    // 1. `#anker("ID")` über den gesamten Text (da `prosa_lexer` Call und String-Literal trennt)
    for cap in anker_re.captures_iter(content) {
        let m = cap.get(0).unwrap();
        let abs_s = m.start();
        let abs_e = m.end();
        if ignored_ranges.iter().any(|(s, e)| abs_s >= *s && abs_s < *e) {
            continue;
        }
        let target_id = cap[1].trim().to_ascii_lowercase();
        if let Some(card) = id_lookup.get(&target_id) {
            let (line, snippet) = line_info_for_byte(content, abs_s);
            let section = section_at_byte(&sections, abs_s, chapter_title);
            hits.push(RadarHit {
                card_id: card.id.clone(),
                file: file.to_string(),
                chapter_title: chapter_title.to_string(),
                section,
                line,
                char_start: byte_to_utf16_offset(content, abs_s),
                char_end: byte_to_utf16_offset(content, abs_e),
                matched_term: format!("#anker(\"{}\")", card.id),
                source: "anker".to_string(),
                snippet,
            });
        }
    }

    // 2. Zettel-Titel & `~`-Synonyme in Prosa-Spans
    for span in spans {
        if span.kind != SpanKind::Prose {
            continue;
        }
        let slice = &content[span.start..span.end];
        for card in cards {
            let mut seen_ranges: HashSet<(usize, usize)> = HashSet::new();
            for (s, e) in find_term_hits_in_slice(slice, &card.title) {
                let abs_s = span.start + s;
                let abs_e = span.start + e;
                if seen_ranges.insert((abs_s, abs_e)) {
                    let (line, snippet) = line_info_for_byte(content, abs_s);
                    let section = section_at_byte(&sections, abs_s, chapter_title);
                    hits.push(RadarHit {
                        card_id: card.id.clone(),
                        file: file.to_string(),
                        chapter_title: chapter_title.to_string(),
                        section,
                        line,
                        char_start: byte_to_utf16_offset(content, abs_s),
                        char_end: byte_to_utf16_offset(content, abs_e),
                        matched_term: slice[s..e].to_string(),
                        source: "title".to_string(),
                        snippet,
                    });
                }
            }
            for syn in &card.synonyms {
                for (s, e) in find_term_hits_in_slice(slice, syn) {
                    let abs_s = span.start + s;
                    let abs_e = span.start + e;
                    if seen_ranges.insert((abs_s, abs_e)) {
                        let (line, snippet) = line_info_for_byte(content, abs_s);
                        let section = section_at_byte(&sections, abs_s, chapter_title);
                        hits.push(RadarHit {
                            card_id: card.id.clone(),
                            file: file.to_string(),
                            chapter_title: chapter_title.to_string(),
                            section,
                            line,
                            char_start: byte_to_utf16_offset(content, abs_s),
                            char_end: byte_to_utf16_offset(content, abs_e),
                            matched_term: slice[s..e].to_string(),
                            source: "synonym".to_string(),
                            snippet,
                        });
                    }
                }
            }
        }
    }

    hits.sort_by_key(|h| (h.line, h.char_start));
    hits
}

/// Filtert alle Kapitel/Abschnitte heraus, in denen sämtliche `selected_card_ids` gemeinsam vorkommen.
pub fn find_co_occurrences(hits: &[RadarHit], selected_card_ids: &[String]) -> Vec<RadarSectionGroup> {
    let required: HashSet<String> = selected_card_ids
        .iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    if required.is_empty() {
        return Vec::new();
    }

    let mut groups: BTreeMap<(String, String, String), Vec<RadarHit>> = BTreeMap::new();
    for hit in hits {
        if required.contains(&hit.card_id) {
            groups
                .entry((hit.file.clone(), hit.chapter_title.clone(), hit.section.clone()))
                .or_default()
                .push(hit.clone());
        }
    }

    let mut out = Vec::new();
    for ((file, chapter_title, section), group_hits) in groups {
        let present: BTreeSet<String> = group_hits.iter().map(|h| h.card_id.clone()).collect();
        if required.iter().all(|req| present.contains(req)) {
            out.push(RadarSectionGroup {
                file,
                chapter_title,
                section,
                matched_card_ids: present.into_iter().collect(),
                hits: group_hits,
            });
        }
    }
    out
}

/// Sammelt alle Zettel-Titel, Einzelwörter mehrteiliger Namen und `~`-Synonyme für `ProjectVocabulary`.
pub fn collect_taxo_vocabulary_terms(project_dir: &Path) -> Vec<String> {
    let Ok((_profile, cards)) = list_taxo_cards(project_dir) else {
        return Vec::new();
    };
    let mut terms = BTreeSet::new();
    let mut push_term = |raw: &str| {
        let clean = raw.trim();
        if clean.is_empty() {
            return;
        }
        terms.insert(clean.to_string());
        for part in clean.split(|c: char| c.is_whitespace() || c == ',' || c == ';') {
            let w = part.trim_matches(|c: char| !c.is_alphanumeric() && c != '-' && c != '\'');
            if w.chars().count() >= 2 {
                terms.insert(w.to_string());
            }
        }
    };

    for card in &cards {
        push_term(&card.title);
        for syn in &card.synonyms {
            push_term(syn);
        }
    }
    terms.into_iter().collect()
}

/// KI-freier ProjektGedächtnis-Hook (Spec 014 §6 / Spec 021):
/// Bündelt alle im Kapitel bzw. Zeilenbereich `section_range` referenzierten Zettel als kompaktes Faktenpaket.
pub fn build_chapter_context(
    cards: &[TaxoCard],
    chapter_path: &str,
    content: &str,
    section_range: Option<(usize, usize)>,
) -> ChapterContextPacket {
    let hits = scan_chapter_radar(cards, chapter_path, "", content);
    let mut active_ids: BTreeSet<String> = BTreeSet::new();
    for hit in hits {
        let in_range = match section_range {
            Some((start_line, end_line)) => hit.line >= start_line && hit.line <= end_line,
            None => true,
        };
        if in_range {
            active_ids.insert(hit.card_id);
        }
    }

    let mut ctx_cards = Vec::new();
    for card in cards {
        if !active_ids.contains(&card.id) {
            continue;
        }
        let mut core_fields = BTreeMap::new();
        for (k, v) in &card.fields {
            if !matches!(k.as_str(), "title" | "synonyms" | "tags") && !v.trim().is_empty() {
                core_fields.insert(k.clone(), v.clone());
            }
        }
        ctx_cards.push(ChapterContextCard {
            id: card.id.clone(),
            title: card.title.clone(),
            category: card.category.clone(),
            synonyms: card.synonyms.clone(),
            core_fields,
            relations: card.relations.clone(),
            summary: card.summary.clone(),
        });
    }

    ChapterContextPacket {
        chapter_path: chapter_path.to_string(),
        section_range,
        cards: ctx_cards,
    }
}
