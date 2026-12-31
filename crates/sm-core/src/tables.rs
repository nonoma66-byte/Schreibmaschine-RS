//! UI-freier Tabellenkern für Schreibmaschine RS (Spec 027).
//!
//! Bietet:
//! - Span-Normalisierung & Typst-Kopfzeilen-Schutz (Parität zu SchreibmaschinePY `core/tables.py`)
//! - Defensives, roundtrip-sicheres Typst-Escaping für Tabellenzellen (ohne Regex-Lookarounds)
//! - Direkt-Import aus `.docx`- und `.odt`-Dateien (`zip` + `quick-xml`, ohne neue Crates)

use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::Read;
use std::path::Path;

use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;
use serde::{Deserialize, Serialize};
use zip::ZipArchive;

use crate::error::CoreError;

pub const ALIGN_DEFAULT: &str = "default";
pub const ALIGN_LEFT: &str = "left";
pub const ALIGN_CENTER: &str = "center";
pub const ALIGN_RIGHT: &str = "right";

const MAX_XML_ENTRY_BYTES: u64 = 16 * 1024 * 1024;
const BS_SENTINEL: &str = "\u{0000}BS\u{0000}";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TableSpanDto {
    pub row: usize,
    pub col: usize,
    pub rowspan: usize,
    pub colspan: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportedTableDto {
    pub rows: Vec<Vec<String>>,
    pub alignments: Vec<String>,
    pub col_widths: Vec<String>,
    pub header_rows: usize,
    pub has_footer: bool,
    pub caption: String,
    pub spans: Vec<TableSpanDto>,
}

// ---------------------------------------------------------------------------
// Span-Normalisierung & Typst-Kopfzeilen-Schutz
// ---------------------------------------------------------------------------

/// Bereinigt Spans auf gültige, nicht-überlappende Bereiche innerhalb des Rasters.
pub fn normalize_spans(
    spans: &[TableSpanDto],
    row_count: usize,
    col_count: usize,
) -> Vec<TableSpanDto> {
    let mut sorted = spans.to_vec();
    sorted.sort_by_key(|s| (s.row, s.col));

    let mut cleaned = Vec::new();
    let mut occupied: HashSet<(usize, usize)> = HashSet::new();

    for sp in sorted {
        if sp.row >= row_count || sp.col >= col_count {
            continue;
        }
        let rs = sp.rowspan.max(1).min(row_count - sp.row);
        let cs = sp.colspan.max(1).min(col_count - sp.col);
        if rs == 1 && cs == 1 {
            continue;
        }
        let mut overlaps = false;
        'check: for r in sp.row..sp.row + rs {
            for c in sp.col..sp.col + cs {
                if occupied.contains(&(r, c)) {
                    overlaps = true;
                    break 'check;
                }
            }
        }
        if overlaps {
            continue;
        }
        for r in sp.row..sp.row + rs {
            for c in sp.col..sp.col + cs {
                occupied.insert((r, c));
            }
        }
        cleaned.push(TableSpanDto {
            row: sp.row,
            col: sp.col,
            rowspan: rs,
            colspan: cs,
        });
    }
    cleaned
}

/// Kürzt Spans, die aus `table.header(...)` in Datenzeilen hineinragen würden.
pub fn sanitize_spans_for_header(spans: &[TableSpanDto], header_rows: usize) -> Vec<TableSpanDto> {
    if header_rows == 0 {
        return spans.to_vec();
    }
    let mut safe = Vec::with_capacity(spans.len());
    for sp in spans {
        let mut rs = sp.rowspan;
        if sp.row < header_rows && sp.row + rs > header_rows {
            rs = header_rows - sp.row;
        }
        if rs > 1 || sp.colspan > 1 {
            safe.push(TableSpanDto {
                row: sp.row,
                col: sp.col,
                rowspan: rs,
                colspan: sp.colspan,
            });
        }
    }
    safe
}

/// Prüft, ob mindestens ein Span die Grenze zwischen Kopf- und Datenzeilen kreuzt.
pub fn span_crosses_header_boundary(spans: &[TableSpanDto], header_rows: usize) -> bool {
    if header_rows == 0 {
        return false;
    }
    spans
        .iter()
        .any(|s| s.row < header_rows && s.row + s.rowspan > header_rows)
}

/// Berechnet eine konsistente Kopfzeilen-Anzahl ohne Grenzüberschreitung durch Spans.
pub fn infer_safe_header_rows(
    header_rows: usize,
    spans: &[TableSpanDto],
    row_count: usize,
    max_header: usize,
) -> usize {
    if row_count == 0 {
        return 0;
    }
    let mut hr = header_rows.min(row_count);
    if hr == 0 {
        return 0;
    }
    let cap = max_header.min(row_count);
    loop {
        let mut changed = false;
        for sp in spans {
            if sp.row < hr && sp.row + sp.rowspan > hr {
                let target = sp.row + sp.rowspan;
                if target <= cap {
                    hr = target;
                    changed = true;
                } else {
                    return hr;
                }
            }
        }
        if !changed {
            break;
        }
    }
    hr
}

// ---------------------------------------------------------------------------
// Defensives, roundtrip-sicheres Typst-Zellen-Escaping
// ---------------------------------------------------------------------------

fn is_word_char(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '_'
}

fn find_closing_delim(chars: &[char], open_idx: usize, delim: char) -> Option<usize> {
    let mut j = open_idx + 1;
    // Mindestens ein Zeichen, erstes darf kein Whitespace sein
    if j >= chars.len() || chars[j].is_whitespace() {
        return None;
    }
    while j < chars.len() {
        let ch = chars[j];
        if ch == '\\' {
            j += 2;
            continue;
        }
        if ch == delim {
            let prev_is_ws = chars[j - 1].is_whitespace();
            let next_is_same = j + 1 < chars.len() && chars[j + 1] == delim;
            let next_is_word = j + 1 < chars.len() && is_word_char(chars[j + 1]);
            let valid_close = if delim == '_' {
                !prev_is_ws && !next_is_same && !next_is_word
            } else {
                !prev_is_ws && !next_is_same
            };
            if valid_close {
                return Some(j);
            }
        }
        j += 1;
    }
    None
}

fn escape_plain_segment(seg: &str, at_line_start: bool) -> String {
    let chars: Vec<char> = seg.chars().collect();
    let mut out = String::with_capacity(seg.len() + 4);
    let mut i = 0;
    while i < chars.len() {
        let ch = chars[i];
        if ch == '\\' && i + 1 < chars.len() && chars[i + 1] == '\\' {
            out.push_str("\\\\");
            i += 2;
            continue;
        }
        if ch == '/' && i + 1 < chars.len() && (chars[i + 1] == '/' || chars[i + 1] == '*') {
            out.push_str("\\/");
            i += 1;
            continue;
        }
        if matches!(ch, '#' | '$' | '@' | '<' | '>' | '[' | ']' | '`' | '*' | '_') {
            out.push('\\');
            out.push(ch);
        } else {
            out.push(ch);
        }
        i += 1;
    }

    if at_line_start {
        let mut rchars = out.chars();
        if let Some(first @ ('-' | '+' | '=')) = rchars.next() {
            let second = rchars.next();
            if second.is_none() || second.is_some_and(char::is_whitespace) {
                return format!("\\{out}");
            }
            let _ = first;
        }
    }
    out
}

fn escape_typst_line(line: &str, allow_nested_strong: bool) -> String {
    if line.is_empty() {
        return String::new();
    }
    let chars: Vec<char> = line.chars().collect();
    let mut out = String::with_capacity(line.len() + 4);
    let mut plain_buf = String::new();
    let mut first_segment = true;
    let mut i = 0;

    while i < chars.len() {
        let ch = chars[i];
        let prev = if i > 0 { Some(chars[i - 1]) } else { None };
        let next = chars.get(i + 1).copied();

        let can_open_strong = allow_nested_strong
            && ch == '*'
            && prev != Some('\\')
            && prev != Some('*')
            && next.is_some_and(|n| n != '*' && !n.is_whitespace());

        if can_open_strong {
            if let Some(close_idx) = find_closing_delim(&chars, i, '*') {
                if !plain_buf.is_empty() {
                    out.push_str(&escape_plain_segment(&plain_buf, first_segment));
                    plain_buf.clear();
                }
                let inner: String = chars[i + 1..close_idx].iter().collect();
                let inner_esc = escape_typst_line(&inner, false);
                out.push('*');
                out.push_str(&inner_esc);
                out.push('*');
                first_segment = false;
                i = close_idx + 1;
                continue;
            }
        }

        let can_open_emph = ch == '_'
            && prev != Some('\\')
            && !prev.is_some_and(is_word_char)
            && next.is_some_and(|n| n != '_' && !n.is_whitespace());

        if can_open_emph {
            if let Some(close_idx) = find_closing_delim(&chars, i, '_') {
                if !plain_buf.is_empty() {
                    out.push_str(&escape_plain_segment(&plain_buf, first_segment));
                    plain_buf.clear();
                }
                let inner: String = chars[i + 1..close_idx].iter().collect();
                let inner_esc = escape_plain_segment(&inner, false);
                out.push('_');
                out.push_str(&inner_esc);
                out.push('_');
                first_segment = false;
                i = close_idx + 1;
                continue;
            }
        }

        // Literal \\ zusammenhalten
        if ch == '\\' && next == Some('\\') {
            plain_buf.push_str("\\\\");
            i += 2;
            continue;
        }
        plain_buf.push(ch);
        i += 1;
    }

    if !plain_buf.is_empty() {
        out.push_str(&escape_plain_segment(&plain_buf, first_segment));
    }
    out
}

fn split_cell_lines(raw: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let bytes = raw.as_bytes();
    let mut start = 0;
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\n' {
            parts.push(&raw[start..i]);
            i += 1;
            start = i;
            continue;
        }
        if bytes[i] == b'\\' {
            parts.push(&raw[start..i]);
            i += 1;
            while i < bytes.len() && (bytes[i] == b' ' || bytes[i] == b'\t') {
                i += 1;
            }
            start = i;
            continue;
        }
        i += 1;
    }
    parts.push(&raw[start..]);
    parts
}

/// Escaped problematische Typst-Sonderzeichen defensiv, erhält aber gepaartes `*fett*` und `_kursiv_`.
pub fn escape_typst_cell_text(text: &str) -> String {
    let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
    let trimmed = normalized.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let stashed = trimmed.replace("\\\\", BS_SENTINEL);
    let lines = split_cell_lines(&stashed);
    let escaped: Vec<String> = lines
        .into_iter()
        .map(|part| {
            let clean = part.trim().replace(BS_SENTINEL, "\\\\");
            escape_typst_line(&clean, true)
        })
        .collect();
    escaped.join("\\ ")
}

/// Wandelt escaped Typst-Zellinhalt wieder lesbar für das Editor-Raster um.
pub fn unescape_typst_cell_text(inner: &str) -> String {
    let trimmed = inner.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let s = trimmed.replace("\\\\", BS_SENTINEL);
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < chars.len() {
        let ch = chars[i];
        if ch == '\\' {
            // Zeilenumbruch: \ gefolgt von optionalem Horizontal-Whitespace und \n, oder \ gefolgt von Leerzeichen/Tab
            let mut j = i + 1;
            while j < chars.len() && (chars[j] == ' ' || chars[j] == '\t') {
                j += 1;
            }
            if j < chars.len() && chars[j] == '\n' {
                j += 1;
                while j < chars.len() && (chars[j] == ' ' || chars[j] == '\t') {
                    j += 1;
                }
                out.push_str("\\ ");
                i = j;
                continue;
            }
            if j > i + 1 {
                out.push_str("\\ ");
                i = j;
                continue;
            }
            if i + 1 < chars.len() {
                let next = chars[i + 1];
                if matches!(
                    next,
                    '#' | '$' | '@' | '<' | '>' | '[' | ']' | '/' | '`' | '*' | '_' | '-' | '+' | '='
                ) {
                    out.push(next);
                    i += 2;
                    continue;
                }
            }
        }
        if ch == '\n' || ch == '\r' || ch == '\t' {
            // Rohen Whitespace außerhalb von \ -Umbrüchen zu einem Leerzeichen glätten
            if !out.ends_with(' ') {
                out.push(' ');
            }
            i += 1;
            continue;
        }
        out.push(ch);
        i += 1;
    }

    out.replace(BS_SENTINEL, "\\\\").trim().to_string()
}

// ---------------------------------------------------------------------------
// XML-Hilfsfunktionen
// ---------------------------------------------------------------------------

fn local_name(bytes: &[u8]) -> &[u8] {
    match bytes.iter().position(|&b| b == b':') {
        Some(idx) => &bytes[idx + 1..],
        None => bytes,
    }
}

fn attr_val(start: &BytesStart<'_>, target_local: &[u8]) -> Option<String> {
    for attr in start.attributes().flatten() {
        if local_name(attr.key.as_ref()) == target_local {
            if let Ok(val) = attr.unescape_value() {
                return Some(val.into_owned());
            }
        }
    }
    None
}

fn read_zip_xml(path: &Path, entry_name: &str) -> Result<Option<String>, CoreError> {
    let file = File::open(path).map_err(|source| CoreError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    let mut archive = ZipArchive::new(file)
        .map_err(|e| CoreError::InvalidPath(format!("Ungültige Office-Datei '{}': {e}", path.display())))?;
    let mut entry = match archive.by_name(entry_name) {
        Ok(e) => e,
        Err(_) => return Ok(None),
    };
    let mut buf = Vec::new();
    entry
        .by_ref()
        .take(MAX_XML_ENTRY_BYTES)
        .read_to_end(&mut buf)
        .map_err(|source| CoreError::Io {
            path: path.to_path_buf(),
            source,
        })?;
    let xml = String::from_utf8_lossy(&buf).into_owned();
    Ok(Some(xml))
}

fn collapse_ws(s: &str) -> String {
    s.split([' ', '\t', '\n', '\r'])
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

fn majority_align(votes: &[String]) -> String {
    if votes.is_empty() {
        return ALIGN_DEFAULT.to_string();
    }
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for v in votes {
        *counts.entry(v.as_str()).or_insert(0) += 1;
    }
    counts
        .into_iter()
        .max_by(|a, b| a.1.cmp(&b.1).then_with(|| b.0.cmp(a.0)))
        .map(|(k, _)| k.to_string())
        .unwrap_or_else(|| ALIGN_DEFAULT.to_string())
}

// ---------------------------------------------------------------------------
// .docx-Tabellen-Extraktor
// ---------------------------------------------------------------------------

fn format_docx_para(segments: &[(bool, bool, String)]) -> Vec<String> {
    let mut rendered = String::new();
    for (bold, italic, seg) in segments {
        let mut first = true;
        for ln in seg.split('\n') {
            if !first {
                rendered.push('\n');
            }
            first = false;
            let core = ln.trim();
            if core.is_empty() {
                continue;
            }
            let lead = if ln.starts_with(' ') { " " } else { "" };
            let trail = if ln.ends_with(' ') { " " } else { "" };
            rendered.push_str(lead);
            match (*bold, *italic) {
                (true, true) => {
                    rendered.push_str("*_");
                    rendered.push_str(core);
                    rendered.push_str("_*");
                }
                (true, false) => {
                    rendered.push('*');
                    rendered.push_str(core);
                    rendered.push('*');
                }
                (false, true) => {
                    rendered.push('_');
                    rendered.push_str(core);
                    rendered.push('_');
                }
                (false, false) => rendered.push_str(core),
            }
            rendered.push_str(trail);
        }
    }
    rendered
        .lines()
        .map(collapse_ws)
        .filter(|l| !l.is_empty())
        .collect()
}

fn push_docx_segment(segments: &mut Vec<(bool, bool, String)>, bold: bool, italic: bool, txt: &str) {
    if txt.is_empty() {
        return;
    }
    if let Some(last) = segments.last_mut() {
        if last.0 == bold && last.1 == italic {
            last.2.push_str(txt);
            return;
        }
    }
    segments.push((bold, italic, txt.to_string()));
}

/// Extrahiert alle Tabellen aus einer `.docx`-Datei inkl. `gridSpan`, `vMerge`, `tblHeader`,
/// Ausrichtung, `*fett*`/`_kursiv_` und `<w:br/>`-Umbrüchen.
pub fn extract_docx_tables(path: &Path) -> Result<Vec<ImportedTableDto>, CoreError> {
    let Some(xml) = read_zip_xml(path, "word/document.xml")? else {
        return Ok(Vec::new());
    };

    let mut reader = Reader::from_str(&xml);
    reader.config_mut().trim_text(false);

    let mut tables = Vec::new();
    let mut tbl_depth: usize = 0;

    // Aktueller Tabellen-Zustand (für tbl_depth == 1)
    let mut grid: Vec<Vec<String>> = Vec::new();
    let mut spans_map: HashMap<(usize, usize), (usize, usize)> = HashMap::new();
    let mut active_vmerge: HashMap<usize, (usize, usize)> = HashMap::new();
    let mut col_aligns: HashMap<usize, Vec<String>> = HashMap::new();
    let mut header_rows: usize = 0;
    let mut in_leading_header = true;
    let mut max_cols: usize = 0;

    // Zeilen-Zustand
    let mut in_row = false;
    let mut in_tr_pr = false;
    let mut row_is_header = false;
    let mut row_vals: Vec<String> = Vec::new();
    let mut c_idx: usize = 0;
    let mut bumped_this_row: HashSet<(usize, usize)> = HashSet::new();
    let mut seen_cols: HashSet<usize> = HashSet::new();

    // Zellen-Zustand
    let mut in_cell = false;
    let mut in_tc_pr = false;
    let mut cell_colspan: usize = 1;
    let mut cell_vmerge: Option<String> = None;
    let mut cell_paras: Vec<String> = Vec::new();
    let mut cell_first_jc: Option<String> = None;

    // Absatz- / Run-Zustand
    let mut in_para = false;
    let mut para_index_in_cell: usize = 0;
    let mut in_p_pr = false;
    let mut para_segments: Vec<(bool, bool, String)> = Vec::new();
    let mut in_run = false;
    let mut in_r_pr = false;
    let mut run_bold = false;
    let mut run_italic = false;
    let mut run_buf = String::new();
    let mut in_text = false;
    let mut in_hyperlink = false;

    let handle_bool_prop = |start: &BytesStart<'_>| -> bool {
        match attr_val(start, b"val") {
            Some(v) => !matches!(v.to_ascii_lowercase().as_str(), "0" | "false"),
            None => true,
        }
    };

    loop {
        match reader.read_event() {
            Ok(Event::Start(ref e)) => {
                let name = local_name(e.name().as_ref()).to_vec();
                match name.as_slice() {
                    b"tbl" => {
                        tbl_depth += 1;
                        if tbl_depth == 1 {
                            grid.clear();
                            spans_map.clear();
                            active_vmerge.clear();
                            col_aligns.clear();
                            header_rows = 0;
                            in_leading_header = true;
                            max_cols = 0;
                        }
                    }
                    b"tr" if tbl_depth == 1 => {
                        in_row = true;
                        in_tr_pr = false;
                        row_is_header = false;
                        row_vals.clear();
                        c_idx = 0;
                        bumped_this_row.clear();
                        seen_cols.clear();
                    }
                    b"trPr" if tbl_depth == 1 && in_row => in_tr_pr = true,
                    b"tblHeader" if tbl_depth == 1 && in_tr_pr => {
                        row_is_header = handle_bool_prop(e);
                    }
                    b"tc" if tbl_depth == 1 && in_row => {
                        in_cell = true;
                        in_tc_pr = false;
                        cell_colspan = 1;
                        cell_vmerge = None;
                        cell_paras.clear();
                        cell_first_jc = None;
                        para_index_in_cell = 0;
                    }
                    b"tcPr" if tbl_depth == 1 && in_cell => in_tc_pr = true,
                    b"gridSpan" if tbl_depth == 1 && in_tc_pr => {
                        if let Some(v) = attr_val(e, b"val") {
                            if let Ok(n) = v.parse::<usize>() {
                                cell_colspan = n.max(1);
                            }
                        }
                    }
                    b"vMerge" if tbl_depth == 1 && in_tc_pr => {
                        let st = attr_val(e, b"val")
                            .map(|v| v.to_ascii_lowercase())
                            .unwrap_or_else(|| "continue".to_string());
                        cell_vmerge = Some(st);
                    }
                    b"p" if tbl_depth >= 1 && in_cell => {
                        in_para = true;
                        in_p_pr = false;
                        para_segments.clear();
                    }
                    b"pPr" if in_para => in_p_pr = true,
                    b"jc" if in_p_pr && para_index_in_cell == 0 && cell_first_jc.is_none() => {
                        if let Some(v) = attr_val(e, b"val") {
                            let al = match v.to_ascii_lowercase().as_str() {
                                "center" => Some(ALIGN_CENTER),
                                "right" | "end" => Some(ALIGN_RIGHT),
                                "left" | "start" => Some(ALIGN_LEFT),
                                _ => None,
                            };
                            if let Some(a) = al {
                                cell_first_jc = Some(a.to_string());
                            }
                        }
                    }
                    b"hyperlink" if in_para => in_hyperlink = true,
                    b"r" if in_para => {
                        in_run = true;
                        in_r_pr = false;
                        run_bold = false;
                        run_italic = false;
                        run_buf.clear();
                    }
                    b"rPr" if in_run => in_r_pr = true,
                    b"b" if in_r_pr => run_bold = handle_bool_prop(e),
                    b"i" if in_r_pr => run_italic = handle_bool_prop(e),
                    b"t" if in_run => in_text = true,
                    b"tab" if in_run => run_buf.push(' '),
                    b"br" | b"cr" if in_run => run_buf.push('\n'),
                    _ => {}
                }
            }
            Ok(Event::Empty(ref e)) => {
                let name = local_name(e.name().as_ref()).to_vec();
                match name.as_slice() {
                    b"tblHeader" if tbl_depth == 1 && in_tr_pr => {
                        row_is_header = handle_bool_prop(e);
                    }
                    b"gridSpan" if tbl_depth == 1 && in_tc_pr => {
                        if let Some(v) = attr_val(e, b"val") {
                            if let Ok(n) = v.parse::<usize>() {
                                cell_colspan = n.max(1);
                            }
                        }
                    }
                    b"vMerge" if tbl_depth == 1 && in_tc_pr => {
                        let st = attr_val(e, b"val")
                            .map(|v| v.to_ascii_lowercase())
                            .unwrap_or_else(|| "continue".to_string());
                        cell_vmerge = Some(st);
                    }
                    b"jc" if in_p_pr && para_index_in_cell == 0 && cell_first_jc.is_none() => {
                        if let Some(v) = attr_val(e, b"val") {
                            let al = match v.to_ascii_lowercase().as_str() {
                                "center" => Some(ALIGN_CENTER),
                                "right" | "end" => Some(ALIGN_RIGHT),
                                "left" | "start" => Some(ALIGN_LEFT),
                                _ => None,
                            };
                            if let Some(a) = al {
                                cell_first_jc = Some(a.to_string());
                            }
                        }
                    }
                    b"b" if in_r_pr => run_bold = handle_bool_prop(e),
                    b"i" if in_r_pr => run_italic = handle_bool_prop(e),
                    b"tab" if in_run => run_buf.push(' '),
                    b"br" | b"cr" if in_run => run_buf.push('\n'),
                    _ => {}
                }
            }
            Ok(Event::Text(e)) => {
                if in_text {
                    if let Ok(txt) = e.unescape() {
                        run_buf.push_str(&txt);
                    }
                }
            }
            Ok(Event::End(ref e)) => {
                let name = local_name(e.name().as_ref()).to_vec();
                match name.as_slice() {
                    b"t" => in_text = false,
                    b"rPr" => in_r_pr = false,
                    b"r" if in_run => {
                        if !run_buf.is_empty() {
                            let (b, it) = if in_hyperlink {
                                (false, false)
                            } else {
                                (run_bold, run_italic)
                            };
                            push_docx_segment(&mut para_segments, b, it, &run_buf);
                            run_buf.clear();
                        }
                        in_run = false;
                        in_text = false;
                    }
                    b"hyperlink" => in_hyperlink = false,
                    b"pPr" => in_p_pr = false,
                    b"p" if in_para => {
                        for ln in format_docx_para(&para_segments) {
                            cell_paras.push(ln);
                        }
                        para_segments.clear();
                        para_index_in_cell += 1;
                        in_para = false;
                        in_p_pr = false;
                    }
                    b"tcPr" if tbl_depth == 1 => in_tc_pr = false,
                    b"tc" if tbl_depth == 1 && in_cell => {
                        let r_idx = grid.len();
                        let cs = cell_colspan.max(1);
                        if row_vals.len() < c_idx + cs {
                            row_vals.resize(c_idx + cs, String::new());
                        }
                        for cc in c_idx..c_idx + cs {
                            seen_cols.insert(cc);
                        }

                        if cell_vmerge.as_deref() == Some("continue") {
                            if let Some(&origin) = active_vmerge.get(&c_idx) {
                                if bumped_this_row.insert(origin) {
                                    if let Some(entry) = spans_map.get_mut(&origin) {
                                        entry.0 += 1;
                                    }
                                }
                            }
                        } else {
                            let cell_text = cell_paras.join("\\ ");
                            row_vals[c_idx] = cell_text;
                            if cell_vmerge.as_deref() == Some("restart") {
                                spans_map.insert((r_idx, c_idx), (1, cs));
                                for cc in c_idx..c_idx + cs {
                                    active_vmerge.insert(cc, (r_idx, c_idx));
                                }
                            } else {
                                for cc in c_idx..c_idx + cs {
                                    active_vmerge.remove(&cc);
                                }
                                if cs > 1 {
                                    spans_map.insert((r_idx, c_idx), (1, cs));
                                }
                            }
                            if cs == 1 {
                                if let Some(al) = cell_first_jc.take() {
                                    col_aligns.entry(c_idx).or_default().push(al);
                                }
                            }
                        }

                        c_idx += cs;
                        in_cell = false;
                    }
                    b"trPr" if tbl_depth == 1 => in_tr_pr = false,
                    b"tr" if tbl_depth == 1 && in_row => {
                        let r_idx = grid.len();
                        if in_leading_header && row_is_header {
                            header_rows = r_idx + 1;
                        } else {
                            in_leading_header = false;
                        }
                        active_vmerge.retain(|col, _| seen_cols.contains(col));
                        max_cols = max_cols.max(row_vals.len());
                        grid.push(std::mem::take(&mut row_vals));
                        in_row = false;
                    }
                    b"tbl" => {
                        if tbl_depth == 1 && !grid.is_empty() && max_cols > 0 {
                            let mut norm_grid = std::mem::take(&mut grid);
                            for r in &mut norm_grid {
                                r.resize(max_cols, String::new());
                            }
                            let raw_spans: Vec<TableSpanDto> = spans_map
                                .drain()
                                .filter_map(|((r, c), (rs, cs))| {
                                    (rs > 1 || cs > 1).then_some(TableSpanDto {
                                        row: r,
                                        col: c,
                                        rowspan: rs,
                                        colspan: cs,
                                    })
                                })
                                .collect();
                            let spans = normalize_spans(&raw_spans, norm_grid.len(), max_cols);
                            let base_hdr = if header_rows == 0 { 1 } else { header_rows };
                            let safe_hdr = infer_safe_header_rows(base_hdr, &spans, norm_grid.len(), 4)
                                .min(norm_grid.len());
                            let alignments = (0..max_cols)
                                .map(|c| {
                                    col_aligns
                                        .get(&c)
                                        .map(|v| majority_align(v))
                                        .unwrap_or_else(|| ALIGN_DEFAULT.to_string())
                                })
                                .collect();
                            tables.push(ImportedTableDto {
                                rows: norm_grid,
                                alignments,
                                col_widths: vec![String::new(); max_cols],
                                header_rows: safe_hdr,
                                has_footer: false,
                                caption: String::new(),
                                spans,
                            });
                        }
                        tbl_depth = tbl_depth.saturating_sub(1);
                    }
                    _ => {}
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => {
                return Err(CoreError::InvalidPath(format!(
                    "XML-Fehler in '{}': {e}",
                    path.display()
                )));
            }
            _ => {}
        }
    }

    Ok(tables)
}

// ---------------------------------------------------------------------------
// .odt-Tabellen-Extraktor
// ---------------------------------------------------------------------------

#[derive(Clone)]
struct OdtCellEntry {
    covered: bool,
    raw_rep: usize,
    colspan: usize,
    rowspan: usize,
    text: String,
}

#[derive(Clone)]
struct OdtRowEntry {
    is_header: bool,
    repeat: usize,
    cells: Vec<OdtCellEntry>,
}

/// Extrahiert alle Tabellen aus einer `.odt`-Datei inkl. Kopfzeilen, verbundenen Zellen
/// und Schutz vor aufgeblähten leeren `number-columns-repeated`-Füllzellen.
pub fn extract_odt_tables(path: &Path) -> Result<Vec<ImportedTableDto>, CoreError> {
    let Some(xml) = read_zip_xml(path, "content.xml")? else {
        return Ok(Vec::new());
    };

    let mut reader = Reader::from_str(&xml);
    reader.config_mut().trim_text(false);

    let mut tables = Vec::new();
    let mut tbl_depth: usize = 0;
    let mut hdr_depth: usize = 0;

    let mut raw_rows: Vec<OdtRowEntry> = Vec::new();
    let mut cur_row: Option<OdtRowEntry> = None;

    let mut in_cell = false;
    let mut cell_is_covered = false;
    let mut cell_rep: usize = 1;
    let mut cell_cs: usize = 1;
    let mut cell_rs: usize = 1;
    let mut cell_lines: Vec<String> = Vec::new();

    let mut para_depth: usize = 0;
    let mut para_buf = String::new();

    let finalize_odt_table = |rows_in: &[OdtRowEntry]| -> Option<ImportedTableDto> {
        let mut grid: Vec<Vec<String>> = Vec::new();
        let mut spans: Vec<TableSpanDto> = Vec::new();
        let mut header_rows: usize = 0;
        let mut in_leading_header = true;
        let mut max_cols: usize = 0;

        for row_entry in rows_in {
            for _ in 0..row_entry.repeat {
                let r_idx = grid.len();
                if in_leading_header && row_entry.is_header {
                    header_rows = r_idx + 1;
                } else {
                    in_leading_header = false;
                }

                let mut row_vals = Vec::new();
                let mut c_idx: usize = 0;
                let total_cells = row_entry.cells.len();

                for (pos, cell) in row_entry.cells.iter().enumerate() {
                    let is_last = pos + 1 == total_cells;
                    if cell.covered {
                        let rep = cell.raw_rep.min(30);
                        row_vals.resize(row_vals.len() + rep, String::new());
                        c_idx += rep;
                    } else {
                        // Leere Wiederholungs-Füllzellen am Zeilenende (typisch für Calc/Writer) verwerfen
                        if is_last
                            && cell.text.is_empty()
                            && cell.rowspan == 1
                            && cell.colspan == 1
                            && cell.raw_rep > 1
                        {
                            continue;
                        }
                        let rep = cell.raw_rep.min(30);
                        for _ in 0..rep {
                            if cell.rowspan > 1 || cell.colspan > 1 {
                                spans.push(TableSpanDto {
                                    row: r_idx,
                                    col: c_idx,
                                    rowspan: cell.rowspan,
                                    colspan: cell.colspan,
                                });
                            }
                            row_vals.push(cell.text.clone());
                            c_idx += 1;
                        }
                    }
                }

                max_cols = max_cols.max(row_vals.len());
                grid.push(row_vals);
            }
        }

        if grid.is_empty() || max_cols == 0 {
            return None;
        }
        for r in &mut grid {
            r.resize(max_cols, String::new());
        }

        let max_span_row = spans.iter().map(|s| s.row + s.rowspan - 1).max().unwrap_or(0);
        let max_span_col = spans.iter().map(|s| s.col + s.colspan - 1).max().unwrap_or(0);

        while grid.len() > (max_span_row + 1).max(1)
            && grid.last().is_some_and(|r| r.iter().all(|c| c.trim().is_empty()))
        {
            grid.pop();
        }
        while max_cols > (max_span_col + 1).max(1)
            && grid
                .iter()
                .all(|r| r.last().is_some_and(|c| c.trim().is_empty()))
        {
            for r in &mut grid {
                r.pop();
            }
            max_cols -= 1;
        }

        let norm_spans = normalize_spans(&spans, grid.len(), max_cols);
        let base_hdr = if header_rows == 0 { 1 } else { header_rows };
        let safe_hdr =
            infer_safe_header_rows(base_hdr, &norm_spans, grid.len(), 4).min(grid.len());

        Some(ImportedTableDto {
            rows: grid,
            alignments: vec![ALIGN_DEFAULT.to_string(); max_cols],
            col_widths: vec![String::new(); max_cols],
            header_rows: safe_hdr,
            has_footer: false,
            caption: String::new(),
            spans: norm_spans,
        })
    };

    loop {
        match reader.read_event() {
            Ok(Event::Start(ref e)) => {
                let name = local_name(e.name().as_ref()).to_vec();
                match name.as_slice() {
                    b"table" => {
                        tbl_depth += 1;
                        if tbl_depth == 1 {
                            raw_rows.clear();
                            hdr_depth = 0;
                        }
                    }
                    b"table-header-rows" if tbl_depth == 1 => hdr_depth += 1,
                    b"table-row" if tbl_depth == 1 => {
                        let rep = attr_val(e, b"number-rows-repeated")
                            .and_then(|v| v.parse::<usize>().ok())
                            .unwrap_or(1)
                            .clamp(1, 10);
                        cur_row = Some(OdtRowEntry {
                            is_header: hdr_depth > 0,
                            repeat: rep,
                            cells: Vec::new(),
                        });
                    }
                    b"table-cell" if tbl_depth == 1 && cur_row.is_some() => {
                        in_cell = true;
                        cell_is_covered = false;
                        cell_rep = attr_val(e, b"number-columns-repeated")
                            .and_then(|v| v.parse::<usize>().ok())
                            .unwrap_or(1)
                            .max(1);
                        cell_cs = attr_val(e, b"number-columns-spanned")
                            .and_then(|v| v.parse::<usize>().ok())
                            .unwrap_or(1)
                            .max(1);
                        cell_rs = attr_val(e, b"number-rows-spanned")
                            .and_then(|v| v.parse::<usize>().ok())
                            .unwrap_or(1)
                            .max(1);
                        cell_lines.clear();
                    }
                    b"covered-table-cell" if tbl_depth == 1 && cur_row.is_some() => {
                        in_cell = true;
                        cell_is_covered = true;
                        cell_rep = attr_val(e, b"number-columns-repeated")
                            .and_then(|v| v.parse::<usize>().ok())
                            .unwrap_or(1)
                            .max(1);
                        cell_cs = 1;
                        cell_rs = 1;
                        cell_lines.clear();
                    }
                    b"p" | b"h" if in_cell && !cell_is_covered => {
                        if para_depth == 0 {
                            para_buf.clear();
                        }
                        para_depth += 1;
                    }
                    b"s" if para_depth > 0 => {
                        let cnt = attr_val(e, b"c")
                            .and_then(|v| v.parse::<usize>().ok())
                            .unwrap_or(1)
                            .min(32);
                        for _ in 0..cnt {
                            para_buf.push(' ');
                        }
                    }
                    b"tab" if para_depth > 0 => para_buf.push(' '),
                    b"line-break" if para_depth > 0 => para_buf.push('\n'),
                    _ => {}
                }
            }
            Ok(Event::Empty(ref e)) => {
                let name = local_name(e.name().as_ref()).to_vec();
                match name.as_slice() {
                    b"covered-table-cell" if tbl_depth == 1 => {
                        let rep = attr_val(e, b"number-columns-repeated")
                            .and_then(|v| v.parse::<usize>().ok())
                            .unwrap_or(1)
                            .max(1);
                        if let Some(ref mut row) = cur_row {
                            row.cells.push(OdtCellEntry {
                                covered: true,
                                raw_rep: rep,
                                colspan: 1,
                                rowspan: 1,
                                text: String::new(),
                            });
                        }
                    }
                    b"table-cell" if tbl_depth == 1 => {
                        let rep = attr_val(e, b"number-columns-repeated")
                            .and_then(|v| v.parse::<usize>().ok())
                            .unwrap_or(1)
                            .max(1);
                        let cs = attr_val(e, b"number-columns-spanned")
                            .and_then(|v| v.parse::<usize>().ok())
                            .unwrap_or(1)
                            .max(1);
                        let rs = attr_val(e, b"number-rows-spanned")
                            .and_then(|v| v.parse::<usize>().ok())
                            .unwrap_or(1)
                            .max(1);
                        if let Some(ref mut row) = cur_row {
                            row.cells.push(OdtCellEntry {
                                covered: false,
                                raw_rep: rep,
                                colspan: cs,
                                rowspan: rs,
                                text: String::new(),
                            });
                        }
                    }
                    b"s" if para_depth > 0 => {
                        let cnt = attr_val(e, b"c")
                            .and_then(|v| v.parse::<usize>().ok())
                            .unwrap_or(1)
                            .min(32);
                        for _ in 0..cnt {
                            para_buf.push(' ');
                        }
                    }
                    b"tab" if para_depth > 0 => para_buf.push(' '),
                    b"line-break" if para_depth > 0 => para_buf.push('\n'),
                    _ => {}
                }
            }
            Ok(Event::Text(e)) => {
                if para_depth > 0 {
                    if let Ok(txt) = e.unescape() {
                        para_buf.push_str(&txt);
                    }
                }
            }
            Ok(Event::End(ref e)) => {
                let name = local_name(e.name().as_ref()).to_vec();
                match name.as_slice() {
                    b"p" | b"h" if in_cell && !cell_is_covered && para_depth > 0 => {
                        para_depth -= 1;
                        if para_depth == 0 {
                            for ln in para_buf.lines() {
                                let clean = collapse_ws(ln);
                                if !clean.is_empty() {
                                    cell_lines.push(clean);
                                }
                            }
                            para_buf.clear();
                        }
                    }
                    b"table-cell" | b"covered-table-cell" if tbl_depth == 1 && in_cell => {
                        if let Some(ref mut row) = cur_row {
                            row.cells.push(OdtCellEntry {
                                covered: cell_is_covered,
                                raw_rep: cell_rep,
                                colspan: cell_cs,
                                rowspan: cell_rs,
                                text: if cell_is_covered {
                                    String::new()
                                } else {
                                    cell_lines.join("\\ ")
                                },
                            });
                        }
                        in_cell = false;
                        cell_lines.clear();
                        para_depth = 0;
                    }
                    b"table-row" if tbl_depth == 1 => {
                        if let Some(row) = cur_row.take() {
                            raw_rows.push(row);
                        }
                    }
                    b"table-header-rows" if tbl_depth == 1 => {
                        hdr_depth = hdr_depth.saturating_sub(1);
                    }
                    b"table" => {
                        if tbl_depth == 1 {
                            if let Some(tbl) = finalize_odt_table(&raw_rows) {
                                tables.push(tbl);
                            }
                            raw_rows.clear();
                        }
                        tbl_depth = tbl_depth.saturating_sub(1);
                    }
                    _ => {}
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => {
                return Err(CoreError::InvalidPath(format!(
                    "XML-Fehler in '{}': {e}",
                    path.display()
                )));
            }
            _ => {}
        }
    }

    Ok(tables)
}

/// Dispatcher für `.docx`- und `.odt`-Tabellenimport.
pub fn extract_office_tables(path: &Path) -> Result<Vec<ImportedTableDto>, CoreError> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "docx" => extract_docx_tables(path),
        "odt" => extract_odt_tables(path),
        _ => Err(CoreError::InvalidPath(format!(
            "Nicht unterstütztes Tabellen-Importformat: '{}' (erlaubt: .docx, .odt)",
            path.display()
        ))),
    }
}
