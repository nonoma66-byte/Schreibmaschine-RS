//! Verlustfreie BibTeX-Verwaltung (`literatur.bib`), Zitierschlüssel-Generator,
//! Live-CSL-Vorschau via `hayagriva`, Verwendungs-Radar & 3-Schritt-Assistent (Spec 015).

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use citationberg::taxonomy::Locator;
use citationberg::{FontStyle, FontWeight, IndependentStyle, LocaleCode, VerticalAlign};
use hayagriva::archive::locales as hayagriva_locales;
use hayagriva::citationberg;
use hayagriva::io::from_biblatex_str;
use hayagriva::types::{EntryType, FormatString};
use hayagriva::{
    BibliographyDriver, BibliographyRequest, CitationItem, CitationRequest, ElemChild,
    ElemChildren, Library, LocatorPayload, SpecificLocator,
};
use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::error::CoreError;
use crate::prosa_lexer::{lex_prosa_typst, SpanKind};

pub const DEFAULT_BIB_FILE: &str = "literatur.bib";

/// Bekannte Standardfelder in sauberer Ausgabereihenfolge (unbekannte bleiben verlustfrei erhalten).
const STANDARD_FIELD_ORDER: &[&str] = &[
    "author",
    "editor",
    "title",
    "shorttitle",
    "booktitle",
    "journal",
    "volume",
    "number",
    "pages",
    "publisher",
    "address",
    "location",
    "archive",
    "archive_location",
    "archive-location",
    "call-number",
    "call_number",
    "year",
    "date",
    "isbn",
    "issn",
    "doi",
    "url",
    "urldate",
    "note",
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BibEntry {
    pub key: String,
    pub entry_type: String,
    pub fields: Vec<(String, String)>,
    #[serde(default)]
    pub raw_block: String,
    #[serde(default)]
    pub line: usize,
}

impl BibEntry {
    pub fn get_field(&self, name: &str) -> Option<&str> {
        let target = normalize_field_name(name);
        self.fields
            .iter()
            .find(|(k, _)| normalize_field_name(k) == target)
            .map(|(_, v)| v.as_str())
    }

    pub fn get_field_any(&self, names: &[&str]) -> Option<&str> {
        for name in names {
            if let Some(v) = self.get_field(name) {
                if !v.trim().is_empty() {
                    return Some(v);
                }
            }
        }
        None
    }

    pub fn set_field(&mut self, name: &str, value: impl Into<String>) {
        let val = value.into();
        let target = name.trim().to_ascii_lowercase();
        if let Some(existing) = self
            .fields
            .iter_mut()
            .find(|(k, _)| k.to_ascii_lowercase() == target)
        {
            existing.1 = val;
        } else {
            self.fields.push((target, val));
        }
    }

    pub fn is_manuscript(&self) -> bool {
        let t = self.entry_type.to_ascii_lowercase();
        if t == "unpublished" || t == "manuscript" {
            return true;
        }
        t == "misc"
            && (self
                .get_field_any(&["archive", "archive_location", "archive-location", "call-number", "call_number"])
                .is_some())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BibPreviewResult {
    pub bib_entry_html: String,
    pub bib_entry_text: String,
    pub first_citation_text: String,
    pub subsequent_citation_text: String,
    pub csl_label: String,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BibRadarHit {
    pub key: String,
    pub file: String,
    pub chapter_title: String,
    pub line: usize,
    pub char_start: usize,
    pub char_end: usize,
    pub snippet: String,
    pub syntax: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedReferenceCandidate {
    pub suggested_key: String,
    pub entry_type: String,
    pub fields: Vec<(String, String)>,
    pub raw_source: String,
    pub duplicate_of: Option<String>,
    pub duplicate_reason: Option<String>,
    pub confidence: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManualBibSection {
    pub from_utf16: usize,
    pub to_utf16: usize,
    pub heading: String,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FootnoteMatchCandidate {
    pub id: String,
    pub footnote_index: usize,
    pub line: usize,
    pub from_utf16: usize,
    pub to_utf16: usize,
    pub original_text: String,
    pub matched_key: String,
    pub matched_title: String,
    pub locator: Option<String>,
    pub replacement_text: String,
    pub reason: String,
}

#[derive(Debug, Clone)]
struct BibBlockSpan {
    entry: BibEntry,
    start: usize,
    end: usize,
}

fn normalize_field_name(name: &str) -> String {
    name.trim().to_ascii_lowercase().replace('_', "-")
}

fn byte_to_utf16(text: &str, byte_idx: usize) -> usize {
    let clamped = byte_idx.min(text.len());
    text[..clamped].encode_utf16().count()
}

fn line_number_at(text: &str, byte_idx: usize) -> usize {
    text[..byte_idx.min(text.len())]
        .bytes()
        .filter(|&b| b == b'\n')
        .count()
        + 1
}

/// Parst einen `.bib`-Block ab dem `@`-Zeichen und liefert alle gefundenen Einträge mit Spans.
fn parse_bib_spans(raw: &str) -> Vec<BibBlockSpan> {
    let clean = raw.strip_prefix('\u{feff}').unwrap_or(raw);
    let offset = raw.len() - clean.len();
    let bytes = clean.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;
    let mut out = Vec::new();

    while i < len {
        if bytes[i] == b'%' {
            while i < len && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if bytes[i] != b'@' {
            i += 1;
            continue;
        }

        let entry_start = i;
        i += 1;
        let type_start = i;
        while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_' || bytes[i] == b'-') {
            i += 1;
        }
        let entry_type = clean[type_start..i].trim().to_ascii_lowercase();
        while i < len && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= len || (bytes[i] != b'{' && bytes[i] != b'(') {
            continue;
        }
        let open = bytes[i];
        let close = if open == b'{' { b'}' } else { b')' };
        let body_start = i + 1;
        let mut depth = 1usize;
        let mut in_quote = false;
        let mut escaped = false;
        i += 1;
        while i < len && depth > 0 {
            let b = bytes[i];
            if escaped {
                escaped = false;
                i += 1;
                continue;
            }
            if b == b'\\' {
                escaped = true;
                i += 1;
                continue;
            }
            if b == b'"' && depth == 1 {
                in_quote = !in_quote;
            } else if !in_quote {
                if b == open {
                    depth += 1;
                } else if b == close {
                    depth -= 1;
                }
            }
            i += 1;
        }
        if depth != 0 {
            break;
        }
        let body_end = i - 1;
        let entry_end = i;

        if matches!(entry_type.as_str(), "comment" | "preamble" | "string") {
            continue;
        }

        let inner = &clean[body_start..body_end];
        let (key, fields) = parse_entry_inner(inner);
        if key.is_empty() {
            continue;
        }
        let line = line_number_at(clean, entry_start);
        let raw_block = clean[entry_start..entry_end].to_string();
        out.push(BibBlockSpan {
            entry: BibEntry {
                key,
                entry_type,
                fields,
                raw_block,
                line,
            },
            start: offset + entry_start,
            end: offset + entry_end,
        });
    }

    out
}

fn parse_entry_inner(inner: &str) -> (String, Vec<(String, String)>) {
    let bytes = inner.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;
    while i < len && bytes[i].is_ascii_whitespace() {
        i += 1;
    }
    let key_start = i;
    while i < len && bytes[i] != b',' && bytes[i] != b'\n' && bytes[i] != b'\r' {
        i += 1;
    }
    let key = inner[key_start..i].trim().to_string();
    if i < len && bytes[i] == b',' {
        i += 1;
    }

    let mut fields = Vec::new();
    while i < len {
        while i < len && (bytes[i].is_ascii_whitespace() || bytes[i] == b',') {
            i += 1;
        }
        if i >= len {
            break;
        }
        // Kommentarzeilen innerhalb eines Eintrags überspringen
        if bytes[i] == b'%' {
            while i < len && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        let name_start = i;
        while i < len
            && (bytes[i].is_ascii_alphanumeric()
                || bytes[i] == b'_'
                || bytes[i] == b'-'
                || bytes[i] == b'.')
        {
            i += 1;
        }
        let name = inner[name_start..i].trim().to_ascii_lowercase();
        while i < len && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if name.is_empty() || i >= len || bytes[i] != b'=' {
            while i < len && bytes[i] != b',' {
                i += 1;
            }
            continue;
        }
        i += 1; // '='
        while i < len && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        let (val, next_i) = parse_bib_value(inner, i);
        i = next_i;
        fields.push((name, val));
    }

    (key, fields)
}

fn parse_bib_value(src: &str, mut i: usize) -> (String, usize) {
    let bytes = src.as_bytes();
    let len = bytes.len();
    let mut parts: Vec<String> = Vec::new();

    loop {
        while i < len && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= len || bytes[i] == b',' {
            break;
        }
        if bytes[i] == b'{' {
            i += 1;
            let start = i;
            let mut depth = 1usize;
            while i < len && depth > 0 {
                if bytes[i] == b'\\' && i + 1 < len {
                    i += 2;
                    continue;
                }
                if bytes[i] == b'{' {
                    depth += 1;
                } else if bytes[i] == b'}' {
                    depth -= 1;
                }
                i += 1;
            }
            let end = if depth == 0 { i - 1 } else { i };
            parts.push(src[start..end].trim().to_string());
        } else if bytes[i] == b'"' {
            i += 1;
            let start = i;
            let mut depth = 0usize;
            while i < len {
                if bytes[i] == b'\\' && i + 1 < len {
                    i += 2;
                    continue;
                }
                if bytes[i] == b'{' {
                    depth += 1;
                } else if bytes[i] == b'}' && depth > 0 {
                    depth -= 1;
                } else if bytes[i] == b'"' && depth == 0 {
                    break;
                }
                i += 1;
            }
            let end = i;
            if i < len && bytes[i] == b'"' {
                i += 1;
            }
            parts.push(src[start..end].to_string());
        } else {
            let start = i;
            while i < len && bytes[i] != b',' && bytes[i] != b'#' && bytes[i] != b'\n' && bytes[i] != b'\r' {
                i += 1;
            }
            parts.push(src[start..i].trim().to_string());
        }

        while i < len && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i < len && bytes[i] == b'#' {
            i += 1;
            continue;
        }
        break;
    }

    (parts.join(""), i)
}

/// Parst alle Einträge aus einem BibTeX-Quelltext verlustfrei (inkl. Sonderfeldern & `raw_block`).
pub fn parse_bib_entries(raw: &str) -> Vec<BibEntry> {
    parse_bib_spans(raw).into_iter().map(|s| s.entry).collect()
}

/// Serialisiert einen einzelnen `BibEntry` als sauberes UTF-8-BibTeX.
pub fn serialize_bib_entry(entry: &BibEntry) -> String {
    let entry_type = {
        let t = entry.entry_type.trim().to_ascii_lowercase();
        if t.is_empty() {
            "misc".to_string()
        } else {
            t
        }
    };
    let key = entry.key.trim();
    let mut ordered: Vec<(String, String)> = Vec::new();
    let mut used = HashSet::new();

    for std_key in STANDARD_FIELD_ORDER {
        if let Some((k, v)) = entry
            .fields
            .iter()
            .find(|(fk, _)| fk.eq_ignore_ascii_case(std_key))
        {
            if !v.trim().is_empty() && used.insert(k.to_ascii_lowercase()) {
                ordered.push((k.trim().to_ascii_lowercase(), v.trim().to_string()));
            }
        }
    }
    for (k, v) in &entry.fields {
        let lk = k.trim().to_ascii_lowercase();
        if !lk.is_empty() && !v.trim().is_empty() && used.insert(lk.clone()) {
            ordered.push((lk, v.trim().to_string()));
        }
    }

    let mut out = String::new();
    out.push('@');
    out.push_str(&entry_type);
    out.push('{');
    out.push_str(key);
    if ordered.is_empty() {
        out.push_str(",\n}\n");
        return out;
    }
    out.push_str(",\n");
    for (idx, (k, v)) in ordered.iter().enumerate() {
        let comma = if idx + 1 < ordered.len() { "," } else { "" };
        out.push_str(&format!("  {k} = {{{v}}}{comma}\n"));
    }
    out.push_str("}\n");
    out
}

/// Löst den Pfad zur aktiven Literaturdatei auf (`projekt.toml`-Dateiname oder `literatur.bib`).
pub fn resolve_bib_path(project_dir: &Path, bib_file: Option<&str>) -> PathBuf {
    let name = bib_file
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(DEFAULT_BIB_FILE);
    project_dir.join(name)
}

pub fn load_bib_entries(project_dir: &Path, bib_file: Option<&str>) -> Result<Vec<BibEntry>, CoreError> {
    let path = resolve_bib_path(project_dir, bib_file);
    if !path.is_file() {
        return Ok(Vec::new());
    }
    let raw = fs::read_to_string(&path).map_err(|source| CoreError::Io { path, source })?;
    Ok(parse_bib_entries(&raw))
}

fn replace_or_append_raw_block(raw: &str, match_key: Option<&str>, new_block: &str) -> String {
    let block_clean = new_block.trim();
    let spans = parse_bib_spans(raw);
    if let Some(target_key) = match_key.map(str::trim).filter(|s| !s.is_empty()) {
        if let Some(found) = spans
            .iter()
            .find(|s| s.entry.key.eq_ignore_ascii_case(target_key))
        {
            let mut out = String::with_capacity(raw.len() + block_clean.len());
            out.push_str(&raw[..found.start]);
            out.push_str(block_clean);
            out.push_str(&raw[found.end..]);
            if !out.ends_with('\n') {
                out.push('\n');
            }
            return out;
        }
    }

    let mut out = raw.to_string();
    if !out.is_empty() && !out.ends_with('\n') {
        out.push('\n');
    }
    if !out.trim().is_empty() && !out.ends_with("\n\n") {
        out.push('\n');
    }
    out.push_str(block_clean);
    out.push('\n');
    out
}

/// Speichert einen strukturierten Eintrag in `literatur.bib` (erhält Kommentare & andere Einträge).
pub fn upsert_bib_entry(
    project_dir: &Path,
    bib_file: Option<&str>,
    original_key: Option<&str>,
    entry: &BibEntry,
) -> Result<BibEntry, CoreError> {
    let key = entry.key.trim();
    if key.is_empty() {
        return Err(CoreError::InvalidPath(
            "Der Zitierschlüssel darf nicht leer sein.".to_string(),
        ));
    }
    let path = resolve_bib_path(project_dir, bib_file);
    let existing = if path.is_file() {
        fs::read_to_string(&path).map_err(|source| CoreError::Io {
            path: path.clone(),
            source,
        })?
    } else {
        String::new()
    };

    let serialized = serialize_bib_entry(entry);
    let match_key = original_key.filter(|s| !s.trim().is_empty()).or(Some(key));
    let updated = replace_or_append_raw_block(&existing, match_key, &serialized);
    fs::write(&path, &updated).map_err(|source| CoreError::Io { path, source })?;

    parse_bib_entries(&serialized)
        .into_iter()
        .next()
        .ok_or_else(|| CoreError::InvalidPath("Gespeicherter BibTeX-Eintrag konnte nicht gelesen werden.".to_string()))
}

/// Speichert einen rohen BibTeX-Block verlustfrei in `literatur.bib`.
pub fn upsert_bib_raw(
    project_dir: &Path,
    bib_file: Option<&str>,
    original_key: Option<&str>,
    raw_block: &str,
) -> Result<BibEntry, CoreError> {
    let parsed = parse_bib_entries(raw_block);
    let Some(first) = parsed.into_iter().next() else {
        return Err(CoreError::InvalidPath(
            "Kein gültiger BibTeX-Eintrag (@typ{schluessel, ...}) erkannt.".to_string(),
        ));
    };
    let path = resolve_bib_path(project_dir, bib_file);
    let existing = if path.is_file() {
        fs::read_to_string(&path).map_err(|source| CoreError::Io {
            path: path.clone(),
            source,
        })?
    } else {
        String::new()
    };
    let match_key = original_key
        .filter(|s| !s.trim().is_empty())
        .or(Some(first.key.as_str()));
    let updated = replace_or_append_raw_block(&existing, match_key, raw_block);
    fs::write(&path, &updated).map_err(|source| CoreError::Io { path, source })?;
    Ok(first)
}

/// Löscht einen Eintrag anhand seines Schlüssels aus `literatur.bib`.
pub fn delete_bib_entry(project_dir: &Path, bib_file: Option<&str>, key: &str) -> Result<bool, CoreError> {
    let path = resolve_bib_path(project_dir, bib_file);
    if !path.is_file() {
        return Ok(false);
    }
    let raw = fs::read_to_string(&path).map_err(|source| CoreError::Io {
        path: path.clone(),
        source,
    })?;
    let spans = parse_bib_spans(&raw);
    let Some(found) = spans
        .iter()
        .find(|s| s.entry.key.eq_ignore_ascii_case(key.trim()))
    else {
        return Ok(false);
    };
    let before = raw[..found.start].trim_end_matches([' ', '\t']);
    let after = raw[found.end..].trim_start_matches(['\r', '\n']);
    let mut updated = String::new();
    if !before.trim().is_empty() {
        updated.push_str(before.trim_end_matches(['\r', '\n']));
        updated.push('\n');
        if !after.is_empty() {
            updated.push('\n');
        }
    }
    updated.push_str(after);
    fs::write(&path, updated).map_err(|source| CoreError::Io { path, source })?;
    Ok(true)
}

/// Wandelt `@misc` mit Archivalien-Feldern vor dem `hayagriva`-Parsing in `@unpublished` um,
/// damit `hayagriva` automatisch `EntryType::Manuscript` zuweist, und reichert danach
/// `archive`, `archive-location` und `call-number` direkt auf den Einträgen an.
pub fn parse_bib_library_enriched(raw: &str) -> Result<Library, CoreError> {
    let clean = raw.strip_prefix('\u{feff}').unwrap_or(raw);
    let spans = parse_bib_spans(clean);

    // Vorverarbeitung: @misc/@manuscript mit Archivalien-Feldern -> @unpublished für hayagriva
    let mut rewritten = String::with_capacity(clean.len() + 32);
    let mut cursor = 0usize;
    let mut archival_meta: HashMap<String, (Option<String>, Option<String>, Option<String>)> =
        HashMap::new();

    for sp in &spans {
        let is_ms = sp.entry.is_manuscript();
        if is_ms {
            let arch = sp.entry.get_field("archive").map(str::to_string);
            let loc = sp
                .entry
                .get_field_any(&["archive_location", "archive-location"])
                .map(str::to_string);
            let call = sp
                .entry
                .get_field_any(&["call-number", "call_number"])
                .map(str::to_string);
            if arch.is_some() || loc.is_some() || call.is_some() {
                archival_meta.insert(sp.entry.key.clone(), (arch, loc, call));
            }
        }
        rewritten.push_str(&clean[cursor..sp.start]);
        let t = sp.entry.entry_type.to_ascii_lowercase();
        if (t == "misc" || t == "manuscript") && is_ms {
            let block = &clean[sp.start..sp.end];
            if let Some(brace_pos) = block.find(['{', '(']) {
                rewritten.push_str("@unpublished");
                rewritten.push_str(&block[brace_pos..]);
            } else {
                rewritten.push_str(block);
            }
        } else {
            rewritten.push_str(&clean[sp.start..sp.end]);
        }
        cursor = sp.end;
    }
    rewritten.push_str(&clean[cursor..]);

    let mut lib = from_biblatex_str(&rewritten).map_err(|errs| {
        let msg = errs
            .iter()
            .map(|e| e.to_string())
            .collect::<Vec<_>>()
            .join("; ");
        CoreError::InvalidPath(format!("BibLaTeX-Fehler: {msg}"))
    })?;

    if !archival_meta.is_empty() {
        let mut enriched = Library::new();
        for mut entry in lib {
            if let Some((arch, loc, call)) = archival_meta.get(entry.key()) {
                if let Some(ref a) = arch {
                    entry.set_archive(FormatString::from(a.clone()));
                }
                if let Some(ref l) = loc {
                    entry.set_archive_location(FormatString::from(l.clone()));
                }
                if let Some(ref c) = call {
                    entry.set_call_number(FormatString::from(c.clone()));
                }
            }
            enriched.push(&entry);
        }
        lib = enriched;
    }

    Ok(lib)
}

/// Prüft, ob eine `Library` `Manuscript`-Einträge mit Archivalien-Metadaten enthält.
pub fn library_has_enriched_manuscripts(lib: &Library) -> bool {
    lib.iter().any(|e| {
        *e.entry_type() == EntryType::Manuscript
            && (e.archive().is_some() || e.archive_location().is_some() || e.call_number().is_some())
    })
}

/// Normalisiert deutsche Umlaute und Sonderzeichen für kollisionsfreie Zitierschlüssel.
fn slug_ascii(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            'ä' | 'Ä' => out.push_str("ae"),
            'ö' | 'Ö' => out.push_str("oe"),
            'ü' | 'Ü' => out.push_str("ue"),
            'ß' => out.push_str("ss"),
            'à' | 'á' | 'â' | 'ã' | 'å' | 'À' | 'Á' | 'Â' | 'Ã' | 'Å' => out.push('a'),
            'è' | 'é' | 'ê' | 'ë' | 'È' | 'É' | 'Ê' | 'Ë' => out.push('e'),
            'ì' | 'í' | 'î' | 'ï' | 'Ì' | 'Í' | 'Î' | 'Ï' => out.push('i'),
            'ò' | 'ó' | 'ô' | 'õ' | 'Ò' | 'Ó' | 'Ô' | 'Õ' => out.push('o'),
            'ù' | 'ú' | 'û' | 'Ù' | 'Ú' | 'Û' => out.push('u'),
            'ç' | 'Ç' => out.push('c'),
            'ñ' | 'Ñ' => out.push('n'),
            c if c.is_ascii_alphanumeric() => out.push(c.to_ascii_lowercase()),
            _ => {}
        }
    }
    out
}

fn first_author_surname(author: &str) -> String {
    let first = author.split(" and ").next().unwrap_or(author).trim();
    let clean = first.trim_matches(['{', '}']).trim();
    if clean.is_empty() {
        return String::new();
    }
    if let Some((last, _)) = clean.split_once(',') {
        return slug_ascii(last);
    }
    let parts: Vec<&str> = clean
        .split_whitespace()
        .filter(|tok| {
            let low = tok.trim_end_matches('.').to_ascii_lowercase();
            !matches!(low.as_str(), "dr" | "prof" | "pd" | "h.c" | "hc" | "von" | "van" | "de" | "zu")
        })
        .collect();
    parts.last().map(|s| slug_ascii(s)).unwrap_or_default()
}

fn first_significant_title_word(title: &str) -> String {
    let stopwords = [
        "der", "die", "das", "ein", "eine", "einer", "eines", "zur", "zum", "und", "oder", "von",
        "im", "in", "am", "an", "auf", "mit", "the", "a", "an", "of", "and", "to", "for",
    ];
    for word in title.split(|c: char| !c.is_alphanumeric()) {
        let slug = slug_ascii(word);
        if slug.len() >= 3 && !stopwords.contains(&slug.as_str()) {
            return slug;
        }
    }
    String::new()
}

fn extract_year_digits(year: &str) -> String {
    let re = Regex::new(r"\b(\d{4})\b").expect("valid regex");
    re.find(year)
        .map(|m| m.as_str().to_string())
        .unwrap_or_default()
}

/// Generiert einen kollisionsfreien Zitierschlüssel (`mueller1825` → `mueller_1825_dessau` → Suffix).
pub fn generate_citation_key(
    author: &str,
    year: &str,
    title: &str,
    existing_keys: &[String],
) -> String {
    let existing: HashSet<String> = existing_keys
        .iter()
        .map(|k| k.trim().to_ascii_lowercase())
        .collect();

    let mut surname = first_author_surname(author);
    let yr = extract_year_digits(year);
    let tword = first_significant_title_word(title);

    if surname.is_empty() {
        surname = if !tword.is_empty() {
            tword.clone()
        } else {
            "quelle".to_string()
        };
    }

    let base = format!("{surname}{yr}");
    if !existing.contains(&base) {
        return base;
    }

    if !tword.is_empty() && tword != surname {
        let with_word = if yr.is_empty() {
            format!("{surname}_{tword}")
        } else {
            format!("{surname}_{yr}_{tword}")
        };
        if !existing.contains(&with_word) {
            return with_word;
        }
        for c in b'a'..=b'z' {
            let cand = format!("{with_word}{}", c as char);
            if !existing.contains(&cand) {
                return cand;
            }
        }
    }

    for c in b'a'..=b'z' {
        let cand = format!("{base}{}", c as char);
        if !existing.contains(&cand) {
            return cand;
        }
    }
    let mut n = 2usize;
    loop {
        let cand = format!("{base}_{n}");
        if !existing.contains(&cand) {
            return cand;
        }
        n += 1;
    }
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn elem_children_to_plain_and_html(children: &ElemChildren) -> (String, String) {
    let mut plain = String::new();
    let mut html = String::new();
    for ch in &children.0 {
        match ch {
            ElemChild::Text(formatted) => {
                plain.push_str(&formatted.text);
                let mut piece = escape_html(&formatted.text);
                let fmt = formatted.formatting;
                if fmt.font_style == FontStyle::Italic {
                    piece = format!("<em>{piece}</em>");
                }
                if fmt.font_weight == FontWeight::Bold {
                    piece = format!("<strong>{piece}</strong>");
                }
                if fmt.vertical_align == VerticalAlign::Sup {
                    piece = format!("<sup>{piece}</sup>");
                } else if fmt.vertical_align == VerticalAlign::Sub {
                    piece = format!("<sub>{piece}</sub>");
                }
                html.push_str(&piece);
            }
            ElemChild::Elem(el) => {
                let (p, h) = elem_children_to_plain_and_html(&el.children);
                plain.push_str(&p);
                html.push_str(&h);
            }
            ElemChild::Markup(m) => {
                plain.push_str(m);
                html.push_str(&escape_html(m));
            }
            ElemChild::Link { text, url } => {
                plain.push_str(&text.text);
                html.push_str(&format!(
                    "<a href=\"{}\" class=\"bib-preview-link\">{}</a>",
                    escape_html(url),
                    escape_html(&text.text)
                ));
            }
            ElemChild::Transparent { .. } => {}
        }
    }
    (plain, html)
}

/// Rendert eine Live-CSL-Vorschau (Literaturverzeichnis, Erstbeleg, Folgebeleg) via `hayagriva`.
pub fn render_entry_csl_preview(
    raw_bib_block: &str,
    style: &IndependentStyle,
    csl_label: &str,
    lang: &str,
) -> BibPreviewResult {
    let lib = match parse_bib_library_enriched(raw_bib_block) {
        Ok(l) => l,
        Err(e) => {
            return BibPreviewResult {
                bib_entry_html: String::new(),
                bib_entry_text: String::new(),
                first_citation_text: String::new(),
                subsequent_citation_text: String::new(),
                csl_label: csl_label.to_string(),
                error: Some(e.to_string()),
            };
        }
    };
    let Some(entry) = lib.iter().next() else {
        return BibPreviewResult {
            bib_entry_html: String::new(),
            bib_entry_text: String::new(),
            first_citation_text: String::new(),
            subsequent_citation_text: String::new(),
            csl_label: csl_label.to_string(),
            error: Some("Kein BibTeX-Eintrag vorhanden.".to_string()),
        };
    };

    // Dummy-Zwischenzitat, damit beim 3. Zitat `position="subsequent"` statt `ibid` greift
    let dummy_lib = from_biblatex_str(
        "@book{__sm_dummy__, author={Platzhalter, A.}, title={Zwischentitel}, year={2000}}",
    )
    .ok();
    let dummy_entry = dummy_lib.as_ref().and_then(|l| l.iter().next());

    let locales = hayagriva_locales();
    let locale_code = if lang.trim().to_ascii_lowercase().starts_with("en") {
        Some(LocaleCode::en_us())
    } else {
        Some(LocaleCode("de-DE".to_string()))
    };

    let mut driver = BibliographyDriver::new();
    // 1. Erstbeleg (Anm. 1)
    driver.citation(CitationRequest::new(
        vec![CitationItem::with_entry(entry)],
        style,
        locale_code.clone(),
        &locales,
        Some(1),
    ));
    // 2. Zwischenbeleg (Anm. 2) – erzwingt `subsequent` statt `ibid`
    if let Some(d) = dummy_entry {
        driver.citation(CitationRequest::new(
            vec![CitationItem::with_entry(d)],
            style,
            locale_code.clone(),
            &locales,
            Some(2),
        ));
    }
    // 3. Folgebeleg (Anm. 3) mit Seite 42
    driver.citation(CitationRequest::new(
        vec![CitationItem::with_locator(
            entry,
            Some(SpecificLocator(Locator::Page, LocatorPayload::Str("42"))),
        )],
        style,
        locale_code.clone(),
        &locales,
        Some(3),
    ));

    let rendered = driver.finish(BibliographyRequest::new(style, locale_code, &locales));
    let first_citation_text = rendered
        .citations
        .first()
        .map(|c| elem_children_to_plain_and_html(&c.citation).0)
        .unwrap_or_default();
    let sub_idx = if dummy_entry.is_some() { 2 } else { 1 };
    let subsequent_citation_text = rendered
        .citations
        .get(sub_idx)
        .map(|c| elem_children_to_plain_and_html(&c.citation).0)
        .unwrap_or_default();

    let (bib_entry_text, bib_entry_html) = rendered
        .bibliography
        .and_then(|bib| {
            bib.items.iter().find(|it| it.key == entry.key()).map(|it| {
                let mut p = String::new();
                let mut h = String::new();
                if let Some(ref first) = it.first_field {
                    let (fp, fh) = elem_children_to_plain_and_html(&ElemChildren(vec![first.clone()]));
                    p.push_str(&fp);
                    p.push(' ');
                    h.push_str(&fh);
                    h.push(' ');
                }
                let (cp, ch) = elem_children_to_plain_and_html(&it.content);
                p.push_str(&cp);
                h.push_str(&ch);
                (p.trim().to_string(), h.trim().to_string())
            })
        })
        .unwrap_or_default();

    BibPreviewResult {
        bib_entry_html,
        bib_entry_text,
        first_citation_text,
        subsequent_citation_text,
        csl_label: csl_label.to_string(),
        error: None,
    }
}

/// Scannt Kapitel nach `@key`- und `#cite(<key>...)`-Verwendungen über `prosa_lexer`.
/// `chapters` besteht aus `(file_path, chapter_title, content)`.
pub fn scan_bib_radar(chapters: &[(String, String, String)]) -> Vec<BibRadarHit> {
    let at_re = Regex::new(r"@([A-Za-z0-9][A-Za-z0-9_:\-./]*)").expect("valid regex");
    let cite_re = Regex::new(r"#cite\(\s*<([A-Za-z0-9][A-Za-z0-9_:\-./]*)>").expect("valid regex");
    let mut hits = Vec::new();

    for (file, title, content) in chapters {
        for sp in lex_prosa_typst(content) {
            let slice = &content[sp.start..sp.end];
            match sp.kind {
                SpanKind::Prose => {
                    for cap in at_re.captures_iter(slice) {
                        let m = cap.get(0).unwrap();
                        let key = cap[1].trim_end_matches(['.', ',', ';', ':']);
                        if key.is_empty() {
                            continue;
                        }
                        let abs_start = sp.start + m.start();
                        let abs_end = abs_start + 1 + key.len();
                        hits.push(make_radar_hit(key, file, title, content, abs_start, abs_end, "@"));
                    }
                }
                SpanKind::TypstCall => {
                    for cap in cite_re.captures_iter(slice) {
                        let m = cap.get(0).unwrap();
                        let key = &cap[1];
                        let abs_start = sp.start + m.start();
                        let abs_end = sp.start + m.end();
                        hits.push(make_radar_hit(key, file, title, content, abs_start, abs_end, "#cite"));
                    }
                }
                _ => {}
            }
        }
    }

    hits
}

fn make_radar_hit(
    key: &str,
    file: &str,
    chapter_title: &str,
    content: &str,
    abs_start: usize,
    abs_end: usize,
    syntax: &str,
) -> BibRadarHit {
    let line = line_number_at(content, abs_start);
    let line_start = content[..abs_start].rfind('\n').map(|p| p + 1).unwrap_or(0);
    let line_end = content[abs_start..]
        .find('\n')
        .map(|p| abs_start + p)
        .unwrap_or(content.len());
    let snippet_raw = content[line_start..line_end].trim();
    let snippet = if snippet_raw.chars().count() > 110 {
        format!("{}…", snippet_raw.chars().take(109).collect::<String>())
    } else {
        snippet_raw.to_string()
    };
    BibRadarHit {
        key: key.to_string(),
        file: file.to_string(),
        chapter_title: chapter_title.to_string(),
        line,
        char_start: byte_to_utf16(content, abs_start),
        char_end: byte_to_utf16(content, abs_end),
        snippet,
        syntax: syntax.to_string(),
    }
}

/// Erkennt einen manuellen Literatur-/Quellen-Abschnitt am Kapitelende (Schritt 1 des Assistenten).
pub fn detect_manual_bib_section(content: &str) -> Option<ManualBibSection> {
    let heading_re = Regex::new(
        r"(?im)^(=+)\s*(literatur(?:verzeichnis)?|quellen(?:verzeichnis)?|bibliographie|bibliography|references)\s*$",
    )
    .expect("valid regex");

    let m = heading_re.find(content)?;
    let cap = heading_re.captures(&content[m.start()..m.end()])?;
    let level = cap[1].len();
    let heading = content[m.start()..m.end()].trim().to_string();

    let after_start = m.end();
    let mut end = content.len();
    let next_h_re = Regex::new(r"(?m)^(=+)\s+\S").expect("valid regex");
    for nm in next_h_re.find_iter(&content[after_start..]) {
        let line = &content[after_start + nm.start()..after_start + nm.end()];
        let eq_count = line.bytes().take_while(|&b| b == b'=').count();
        if eq_count <= level {
            end = after_start + nm.start();
            break;
        }
    }

    let body = content[after_start..end].trim().to_string();
    if body.is_empty() {
        return None;
    }
    Some(ManualBibSection {
        from_utf16: byte_to_utf16(content, m.start()),
        to_utf16: byte_to_utf16(content, end),
        heading,
        text: body,
    })
}

/// Prüft eine mögliche Dublette anhand von DOI, ISBN oder normalisiertem Titel/Autor/Jahr.
pub fn find_duplicate_in_entries(
    fields: &[(String, String)],
    existing: &[BibEntry],
) -> Option<(String, String)> {
    let get = |name: &str| {
        fields
            .iter()
            .find(|(k, _)| normalize_field_name(k) == normalize_field_name(name))
            .map(|(_, v)| v.trim())
            .unwrap_or("")
    };
    let doi = normalize_doi(get("doi"));
    let isbn = normalize_isbn(get("isbn"));
    let title_norm = normalize_compare_text(get("title"));
    let year = extract_year_digits(get("year"));

    for ex in existing {
        if !doi.is_empty() {
            if let Some(ex_doi) = ex.get_field("doi") {
                if normalize_doi(ex_doi) == doi {
                    return Some((ex.key.clone(), "Identische DOI".to_string()));
                }
            }
        }
        if !isbn.is_empty() {
            if let Some(ex_isbn) = ex.get_field("isbn") {
                if normalize_isbn(ex_isbn) == isbn {
                    return Some((ex.key.clone(), "Identische ISBN".to_string()));
                }
            }
        }
        if !title_norm.is_empty() {
            if let Some(ex_title) = ex.get_field("title") {
                let ex_norm = normalize_compare_text(ex_title);
                if !ex_norm.is_empty() && ex_norm == title_norm {
                    let ex_year = extract_year_digits(ex.get_field("year").unwrap_or(""));
                    if year.is_empty() || ex_year.is_empty() || year == ex_year {
                        return Some((ex.key.clone(), "Identischer Titel".to_string()));
                    }
                }
            }
        }
    }
    None
}

pub(crate) fn normalize_doi(s: &str) -> String {
    let t = s.trim().to_ascii_lowercase();
    t.strip_prefix("https://doi.org/")
        .or_else(|| t.strip_prefix("http://doi.org/"))
        .or_else(|| t.strip_prefix("https://dx.doi.org/"))
        .or_else(|| t.strip_prefix("doi:"))
        .unwrap_or(&t)
        .trim()
        .to_string()
}

pub(crate) fn normalize_isbn(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_ascii_digit() || *c == 'x' || *c == 'X')
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

pub(crate) fn normalize_compare_text(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Zerlegt ein manuell getipptes Literaturverzeichnis heuristisch in strukturierte Kandidaten.
pub fn parse_manual_bibliography(text: &str, existing: &[BibEntry]) -> Vec<ParsedReferenceCandidate> {
    let doi_re = Regex::new(r"(?i)\b(10\.\d{4,9}/[^\s,;>]+)").expect("valid regex");
    let isbn_re = Regex::new(r"(?i)isbn[:\s]*([0-9Xx\- ]{10,20})").expect("valid regex");
    let url_re = Regex::new(r#"https?://[^\s,;)>\]"]+"#).expect("valid regex");
    let year_re = Regex::new(r"\b(1[4-9]\d{2}|20\d{2})\b").expect("valid regex");
    let pages_re = Regex::new(r"(?i)\bS\.\s*(\d+(?:\s*[-–]\s*\d+)?)").expect("valid regex");
    let bullet_re = Regex::new(r"^[-*•]\s+").expect("valid regex");

    // In Einträge splitten: Leerzeilen oder einzelne Listenzeilen
    let mut raw_items: Vec<String> = Vec::new();
    let mut current = String::new();
    for line in text.lines() {
        let t = line.trim();
        if t.is_empty() {
            if !current.trim().is_empty() {
                raw_items.push(current.trim().to_string());
                current.clear();
            }
            continue;
        }
        if bullet_re.is_match(t) {
            if !current.trim().is_empty() {
                raw_items.push(current.trim().to_string());
                current.clear();
            }
            raw_items.push(bullet_re.replace(t, "").trim().to_string());
        } else {
            // Wenn bisherige Zeile mit Punkt endet und diese wie ein neuer Eintrag aussieht, trennen
            if !current.is_empty()
                && current.trim_end().ends_with('.')
                && (t.contains(':') || year_re.is_match(t))
            {
                raw_items.push(current.trim().to_string());
                current = t.to_string();
            } else {
                if !current.is_empty() {
                    current.push(' ');
                }
                current.push_str(t);
            }
        }
    }
    if !current.trim().is_empty() {
        raw_items.push(current.trim().to_string());
    }

    let mut used_keys: Vec<String> = existing.iter().map(|e| e.key.clone()).collect();
    let mut out = Vec::new();

    for raw in raw_items {
        let clean = raw.trim().trim_end_matches('.').trim();
        if clean.len() < 8 {
            continue;
        }
        let mut fields: Vec<(String, String)> = Vec::new();
        let mut working = clean.to_string();

        let doi = doi_re.captures(&working).map(|c| c[1].trim_end_matches('.').to_string());
        let isbn = isbn_re.captures(&working).map(|c| c[1].trim().to_string());
        let url = url_re.find(&working).map(|m| m.as_str().trim_end_matches('.').to_string());
        let pages = pages_re
            .captures(&working)
            .map(|c| c[1].replace(' ', "").replace('-', "–"));

        // Entferne URL/DOI/ISBN aus Arbeitskopie für Autor/Titel-Heuristik
        if let Some(ref u) = url {
            working = working.replace(u, "");
        }
        if let Some(ref d) = doi {
            working = working.replace(d, "");
        }
        if let Some(m) = isbn_re.find(&working) {
            working.replace_range(m.start()..m.end(), "");
        }

        let year = year_re
            .captures(&working)
            .map(|c| c[1].to_string())
            .unwrap_or_default();

        // Autor : Titel ...
        let (author, rest) = if let Some((a, r)) = working.split_once(':') {
            if a.len() <= 80 && !a.contains("http") {
                (a.trim().to_string(), r.trim().to_string())
            } else {
                (String::new(), working.trim().to_string())
            }
        } else if let Some(ym) = Regex::new(r"\((\d{4})\)").expect("valid").find(&working) {
            let a = working[..ym.start()].trim().trim_end_matches([',', '.']).to_string();
            let r = working[ym.end()..].trim().trim_start_matches([':', ',', '.']).to_string();
            (a, r)
        } else {
            (String::new(), working.trim().to_string())
        };

        let mut entry_type = if url.is_some() && !rest.to_lowercase().contains(" in: ") {
            "online"
        } else if rest.to_lowercase().contains(" in: ") {
            if rest.to_lowercase().contains("hrsg") {
                "incollection"
            } else {
                "article"
            }
        } else {
            "book"
        }
        .to_string();

        // Titel & Ort/Verlag/Zeitschrift trennen
        let (title, tail) = if let Some((t, tl)) = rest.split_once(" in: ") {
            (t.trim().trim_end_matches([',', '.']).to_string(), tl.trim().to_string())
        } else if let Some((t, tl)) = rest.split_once(" In: ") {
            (t.trim().trim_end_matches([',', '.']).to_string(), tl.trim().to_string())
        } else if let Some((t, tl)) = rest.split_once('.') {
            (t.trim().to_string(), tl.trim().to_string())
        } else if let Some((t, tl)) = rest.split_once(',') {
            (t.trim().to_string(), tl.trim().to_string())
        } else {
            (rest.trim().to_string(), String::new())
        };

        if !author.is_empty() {
            fields.push(("author".to_string(), author.clone()));
        }
        if !title.is_empty() {
            fields.push(("title".to_string(), title.clone()));
        }
        if !year.is_empty() {
            fields.push(("year".to_string(), year.clone()));
        }

        let tail_clean = tail.trim().trim_matches([',', '.']);
        if !tail_clean.is_empty() {
            if entry_type == "article" {
                let journal = tail_clean
                    .split([',', '('])
                    .next()
                    .unwrap_or("")
                    .trim()
                    .to_string();
                if !journal.is_empty() {
                    fields.push(("journal".to_string(), journal));
                }
            } else if entry_type == "incollection" {
                fields.push(("booktitle".to_string(), tail_clean.to_string()));
            } else if let Some((addr, pub_rest)) = tail_clean.split_once(':') {
                let pub_name = year_re.replace(pub_rest, "").trim().trim_end_matches([',', '.']).to_string();
                if !addr.trim().is_empty() {
                    fields.push(("address".to_string(), addr.trim().to_string()));
                }
                if !pub_name.is_empty() {
                    fields.push(("publisher".to_string(), pub_name));
                }
            } else {
                let addr = year_re.replace(tail_clean, "").trim().trim_end_matches([',', '.']).to_string();
                if !addr.is_empty() && addr.len() <= 50 {
                    fields.push(("address".to_string(), addr));
                }
            }
        }

        if let Some(p) = pages {
            fields.push(("pages".to_string(), p));
        }
        if let Some(d) = doi {
            fields.push(("doi".to_string(), d));
        }
        if let Some(ib) = isbn {
            fields.push(("isbn".to_string(), ib));
        }
        if let Some(u) = url {
            let clean_url = crate::bib_fetch::sanitize_url(&u).unwrap_or(u);
            fields.push(("url".to_string(), clean_url));
            fields.push(("urldate".to_string(), chrono::Local::now().format("%Y-%m-%d").to_string()));
            entry_type = "online".to_string();
        }

        let suggested_key = generate_citation_key(&author, &year, &title, &used_keys);
        used_keys.push(suggested_key.clone());

        let dup = find_duplicate_in_entries(&fields, existing);
        let confidence = if !author.is_empty() && !title.is_empty() && !year.is_empty() {
            "hoch"
        } else if !title.is_empty() && (!author.is_empty() || !year.is_empty()) {
            "mittel"
        } else {
            "niedrig"
        }
        .to_string();

        out.push(ParsedReferenceCandidate {
            suggested_key,
            entry_type,
            fields,
            raw_source: clean.to_string(),
            duplicate_of: dup.as_ref().map(|d| d.0.clone()),
            duplicate_reason: dup.as_ref().map(|d| d.1.clone()),
            confidence,
        });
    }

    out
}

/// Konvertiert gängige LaTeX-Akzentsequenzen in sauberes UTF-8 (für Zotero/Scholar-Zwischenablage).
pub fn normalize_latex_umlauts(input: &str) -> String {
    let mut s = input.to_string();
    for (pat, rep) in [
        (r#"{\"a}"#, "ä"), (r#"\"{a}"#, "ä"), (r#"\"a"#, "ä"),
        (r#"{\"o}"#, "ö"), (r#"\"{o}"#, "ö"), (r#"\"o"#, "ö"),
        (r#"{\"u}"#, "ü"), (r#"\"{u}"#, "ü"), (r#"\"u"#, "ü"),
        (r#"{\"A}"#, "Ä"), (r#"\"{A}"#, "Ä"), (r#"\"A"#, "Ä"),
        (r#"{\"O}"#, "Ö"), (r#"\"{O}"#, "Ö"), (r#"\"O"#, "Ö"),
        (r#"{\"U}"#, "Ü"), (r#"\"{U}"#, "Ü"), (r#"\"U"#, "Ü"),
        (r#"{\ss}"#, "ß"), (r#"\ss{}"#, "ß"),
        (r#"{\'e}"#, "é"), (r#"\'{e}"#, "é"),
        (r#"{\'a}"#, "á"), (r#"\'{a}"#, "á"),
        (r#"{\`e}"#, "è"), (r#"\`{e}"#, "è"),
        (r#"\&"#, "&"),
    ] {
        s = s.replace(pat, rep);
    }
    s
}

/// Übernimmt kopierte `@...{...}`-Blöcke aus der Zwischenablage, normalisiert Umlaute & URLs
/// und ergänzt fehlendes `urldate` bei `@online`.
pub fn import_bibtex_clipboard(
    raw_text: &str,
    existing: &[BibEntry],
) -> Result<Vec<ParsedReferenceCandidate>, CoreError> {
    let normalized = normalize_latex_umlauts(raw_text);
    let entries = parse_bib_entries(&normalized);
    if entries.is_empty() {
        return Err(CoreError::InvalidPath(
            "Kein gültiger BibTeX-Block (@book{...}) in der Zwischenablage erkannt.".to_string(),
        ));
    }

    let mut used_keys: Vec<String> = existing.iter().map(|e| e.key.clone()).collect();
    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    let mut out = Vec::new();

    for e in entries {
        let mut fields = Vec::new();
        let mut has_urldate = false;
        let mut has_url = false;
        for (k, v) in e.fields {
            if k == "url" {
                has_url = true;
                let clean = crate::bib_fetch::sanitize_url(&v).unwrap_or(v);
                fields.push((k, clean));
            } else {
                if k == "urldate" && !v.trim().is_empty() {
                    has_urldate = true;
                }
                fields.push((k, v));
            }
        }
        let etype = if e.entry_type == "online" || e.entry_type == "webpage" {
            if has_url && !has_urldate {
                fields.push(("urldate".to_string(), today.clone()));
            }
            "online".to_string()
        } else {
            e.entry_type.clone()
        };

        let author = fields
            .iter()
            .find(|(k, _)| k == "author")
            .map(|(_, v)| v.clone())
            .unwrap_or_default();
        let year = fields
            .iter()
            .find(|(k, _)| k == "year" || k == "date")
            .map(|(_, v)| v.clone())
            .unwrap_or_default();
        let title = fields
            .iter()
            .find(|(k, _)| k == "title")
            .map(|(_, v)| v.clone())
            .unwrap_or_default();

        let key = if !e.key.trim().is_empty()
            && !used_keys.iter().any(|k| k.eq_ignore_ascii_case(&e.key))
        {
            e.key.clone()
        } else {
            generate_citation_key(&author, &year, &title, &used_keys)
        };
        used_keys.push(key.clone());

        let dup = find_duplicate_in_entries(&fields, existing);
        out.push(ParsedReferenceCandidate {
            suggested_key: key,
            entry_type: etype,
            fields,
            raw_source: e.raw_block,
            duplicate_of: dup.as_ref().map(|d| d.0.clone()),
            duplicate_reason: dup.as_ref().map(|d| d.1.clone()),
            confidence: "hoch".to_string(),
        });
    }

    Ok(out)
}

fn find_matching_bracket(text: &str, open_idx: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut depth = 0usize;
    let mut i = open_idx;
    while i < bytes.len() {
        if bytes[i] == b'\\' && i + 1 < bytes.len() {
            i += 2;
            continue;
        }
        if bytes[i] == b'[' {
            depth += 1;
        } else if bytes[i] == b']' {
            depth -= 1;
            if depth == 0 {
                return Some(i);
            }
        }
        i += 1;
    }
    None
}

/// Scannt alle `#footnote[...]` eines Kapitels und schlägt interaktive Ersetzungen gegen `entries` vor.
pub fn scan_footnote_citation_matches(
    content: &str,
    entries: &[BibEntry],
) -> Vec<FootnoteMatchCandidate> {
    if entries.is_empty() || !content.contains("#footnote[") {
        return Vec::new();
    }
    let locator_re = Regex::new(r"(?i)\b(S\.\s*\d+(?:\s*[-–]\s*\d+)?(?:\s*ff?\.)?)").expect("valid regex");
    let fn_re = Regex::new(r"#footnote\[").expect("valid regex");
    let mut out = Vec::new();
    let mut fn_idx = 0usize;
    let mut search_from = 0usize;

    while let Some(m) = fn_re.find(&content[search_from..]) {
        let abs_start = search_from + m.start();
        let open = abs_start + "#footnote".len();
        let Some(close) = find_matching_bracket(content, open) else {
            break;
        };
        fn_idx += 1;
        search_from = close + 1;

        let body_start = open + 1;
        let body = &content[body_start..close];
        // Bereits verknüpfte Fußnoten überspringen
        if body.contains('#') && body.contains("cite(") || body.contains('@') {
            continue;
        }

        let body_lower = body.to_lowercase();
        let locator = locator_re
            .captures(body)
            .map(|c| c[1].trim().replace('-', "–"));

        let mut best: Option<(&BibEntry, i32, String)> = None;
        for entry in entries {
            let author_raw = entry.get_field("author").unwrap_or("");
            let surname = first_author_surname(author_raw);
            let surname_raw = author_raw
                .split(" and ")
                .next()
                .unwrap_or("")
                .split(',')
                .next()
                .unwrap_or("")
                .trim()
                .to_lowercase();
            let year = extract_year_digits(entry.get_field_any(&["year", "date"]).unwrap_or(""));
            let title = entry.get_field("title").unwrap_or("");
            let shorttitle = entry.get_field("shorttitle").unwrap_or("");

            let has_author = (!surname_raw.is_empty() && surname_raw.len() >= 3 && body_lower.contains(&surname_raw))
                || (!surname.is_empty() && surname.len() >= 3 && body_lower.contains(&surname));
            let has_year = !year.is_empty() && body.contains(&year);
            let has_shorttitle = !shorttitle.is_empty()
                && shorttitle.len() >= 4
                && body_lower.contains(&shorttitle.to_lowercase());
            let has_title_prefix = {
                let tnorm = normalize_compare_text(title);
                let words: Vec<&str> = tnorm.split_whitespace().take(3).collect();
                words.len() >= 2 && body_lower.contains(&words.join(" "))
            };

            let (score, reason) = if has_author && has_year {
                (100, format!("Autor + Jahr ({year})"))
            } else if has_author && has_shorttitle {
                (95, "Autor + Kurztitel".to_string())
            } else if has_author && has_title_prefix {
                (85, "Autor + Titelanfang".to_string())
            } else {
                continue;
            };

            if best.as_ref().is_none_or(|b| score > b.1) {
                best = Some((entry, score, reason));
            }
        }

        if let Some((entry, _score, reason)) = best {
            let prefix = if body.trim_start().starts_with("Vgl.") || body.trim_start().starts_with("vgl.") {
                "Vgl. "
            } else {
                ""
            };
            let replacement = if let Some(ref loc) = locator {
                format!("{prefix}#cite(<{}>, supplement: [{loc}]).", entry.key)
            } else {
                format!("{prefix}#cite(<{}>).", entry.key)
            };
            let line = line_number_at(content, body_start);
            out.push(FootnoteMatchCandidate {
                id: format!("fn-{fn_idx}-{}", entry.key),
                footnote_index: fn_idx,
                line,
                from_utf16: byte_to_utf16(content, body_start),
                to_utf16: byte_to_utf16(content, close),
                original_text: body.trim().to_string(),
                matched_key: entry.key.clone(),
                matched_title: entry.get_field("title").unwrap_or(&entry.key).to_string(),
                locator,
                replacement_text: replacement,
                reason,
            });
        }
    }

    out
}

/// Hilfsfunktion: Extrahiert alle eindeutigen Schlüssel-Namen aus `BibEntry`-Feldern (für Tests/UI).
pub fn collect_bib_keys(entries: &[BibEntry]) -> Vec<String> {
    let mut map: BTreeMap<String, String> = BTreeMap::new();
    for e in entries {
        map.entry(e.key.to_ascii_lowercase())
            .or_insert_with(|| e.key.clone());
    }
    map.into_values().collect()
}
