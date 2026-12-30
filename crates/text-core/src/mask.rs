//! T0: Längentreue Prosa-Typst-Maskierung, Offset-Umrechnung (UTF-16/Char/Byte) & Schutzschild.
//!
//! Baut direkt auf `sm_core::prosa_lexer` (Spec 006) auf. Alle geschützten Bausteine bleiben
//! für KI-Analysen und optionale LLM-Aufgaben garantiert unbeschädigt.

use std::collections::HashSet;

use regex::Regex;
use sm_core::prosa_lexer::{lex_prosa_typst, SpanKind};

/// Bausteine, deren **gesamter** Inhalt (inkl. `(...)` und `[...]`) bei der Prosa-Analyse
/// längentreu maskiert bzw. im `ProsaShield` vollständig geschützt wird.
const OPAQUE_MACRO_NAMES: &[&str] = &[
    "bild",
    "vollbild",
    "rezept",
    "footnote",
    "notiz",
    "reg",
    "anker",
    "lang",
    "sub",
    "ins",
    "del",
    "mark",
];

/// Effiziente Zuordnung zwischen Unicode-Zeichen-, Byte-, UTF-16-Offsets (CodeMirror 6) und Zeilen.
#[derive(Debug, Clone)]
pub struct OffsetIndex {
    char_to_byte: Vec<usize>,
    char_to_utf16: Vec<usize>,
    line_starts_char: Vec<usize>,
}

impl OffsetIndex {
    pub fn new(text: &str) -> Self {
        let mut char_to_byte = Vec::with_capacity(text.len() + 1);
        let mut char_to_utf16 = Vec::with_capacity(text.len() + 1);
        let mut line_starts_char = vec![0usize];
        let mut u16_pos = 0usize;
        let mut char_pos = 0usize;

        for (byte_idx, ch) in text.char_indices() {
            char_to_byte.push(byte_idx);
            char_to_utf16.push(u16_pos);
            u16_pos += ch.len_utf16();
            char_pos += 1;
            if ch == '\n' {
                line_starts_char.push(char_pos);
            }
        }
        char_to_byte.push(text.len());
        char_to_utf16.push(u16_pos);

        Self {
            char_to_byte,
            char_to_utf16,
            line_starts_char,
        }
    }

    pub fn char_len(&self) -> usize {
        self.char_to_byte.len().saturating_sub(1)
    }

    pub fn char_to_byte(&self, char_idx: usize) -> usize {
        let clamped = char_idx.min(self.char_len());
        self.char_to_byte[clamped]
    }

    pub fn char_to_utf16(&self, char_idx: usize) -> usize {
        let clamped = char_idx.min(self.char_len());
        self.char_to_utf16[clamped]
    }

    pub fn byte_to_utf16(&self, byte_idx: usize) -> usize {
        let char_idx = match self.char_to_byte.binary_search(&byte_idx) {
            Ok(i) => i,
            Err(i) => i.saturating_sub(1),
        };
        self.char_to_utf16(char_idx)
    }

    pub fn byte_to_char(&self, byte_idx: usize) -> usize {
        match self.char_to_byte.binary_search(&byte_idx) {
            Ok(i) => i,
            Err(i) => i.saturating_sub(1),
        }
    }

    pub fn line_of_char(&self, char_idx: usize) -> usize {
        let clamped = char_idx.min(self.char_len());
        match self.line_starts_char.binary_search(&clamped) {
            Ok(i) => i + 1,
            Err(i) => i.max(1),
        }
    }

    pub fn line_of_byte(&self, byte_idx: usize) -> usize {
        self.line_of_char(self.byte_to_char(byte_idx))
    }

    pub fn slice_chars<'a>(&self, text: &'a str, start_char: usize, end_char: usize) -> &'a str {
        let bs = self.char_to_byte(start_char);
        let be = self.char_to_byte(end_char).max(bs);
        &text[bs..be]
    }

    pub fn context_snippet(&self, text: &str, start_char: usize, end_char: usize, radius: usize) -> String {
        let lo = start_char.saturating_sub(radius);
        let hi = (end_char + radius).min(self.char_len());
        self.slice_chars(text, lo, hi)
            .replace(['\r', '\n'], " ")
            .trim()
            .to_string()
    }
}

/// Findet das Ende eines kompletten `#macro(...)[...]`-Aufrufs ab dem `#`-Byte-Index.
fn scan_balanced_macro_end(bytes: &[u8], start: usize) -> usize {
    let len = bytes.len();
    let mut i = start + 1;
    while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_' || bytes[i] == b'-') {
        i += 1;
    }
    // Optionale Parameterliste (...)
    if i < len && bytes[i] == b'(' {
        let mut depth = 1usize;
        i += 1;
        while i < len && depth > 0 {
            match bytes[i] {
                b'\\' => i = (i + 2).min(len),
                b'"' => {
                    i += 1;
                    while i < len {
                        match bytes[i] {
                            b'\\' => i = (i + 2).min(len),
                            b'"' => {
                                i += 1;
                                break;
                            }
                            _ => i += 1,
                        }
                    }
                }
                b'(' => {
                    depth += 1;
                    i += 1;
                }
                b')' => {
                    depth -= 1;
                    i += 1;
                }
                _ => i += 1,
            }
        }
    }
    // Optionale Content-Blöcke [...][...]
    while i < len && bytes[i] == b'[' {
        let mut depth = 1usize;
        i += 1;
        while i < len && depth > 0 {
            match bytes[i] {
                b'\\' => i = (i + 2).min(len),
                b'[' => {
                    depth += 1;
                    i += 1;
                }
                b']' => {
                    depth -= 1;
                    i += 1;
                }
                _ => i += 1,
            }
        }
    }
    i
}

/// Sammelt alle Byte-Bereiche opaker Prosa-Typst-Bausteine (`#bild`, `#vollbild`, `#rezept`,
/// `#footnote`, `#notiz`, `#reg`, `#anker`, `#lang`, `#sub`, `#ins`, `#del`, `#mark`).
pub fn find_opaque_macro_ranges(src: &str) -> Vec<(usize, usize)> {
    let opaque_set: HashSet<&str> = OPAQUE_MACRO_NAMES.iter().copied().collect();
    let bytes = src.as_bytes();
    let mut ranges = Vec::new();
    for span in lex_prosa_typst(src) {
        if span.kind != SpanKind::TypstCall {
            continue;
        }
        if span.start >= bytes.len() || bytes[span.start] != b'#' {
            continue;
        }
        let name_end = (span.start + 1..span.end)
            .find(|&p| !(bytes[p].is_ascii_alphanumeric() || bytes[p] == b'_' || bytes[p] == b'-'))
            .unwrap_or(span.end);
        let Ok(name) = std::str::from_utf8(&bytes[span.start + 1..name_end]) else {
            continue;
        };
        if opaque_set.contains(name) {
            let full_end = scan_balanced_macro_end(bytes, span.start);
            ranges.push((span.start, full_end));
        }
    }
    ranges
}

fn mask_char_range(chars: &mut [char], offsets: &OffsetIndex, b_start: usize, b_end: usize) {
    let cs = offsets.byte_to_char(b_start);
    let ce = offsets.byte_to_char(b_end).min(chars.len());
    for ch in &mut chars[cs..ce] {
        if *ch != '\n' && *ch != '\r' {
            *ch = '\0';
        }
    }
}

/// T0: Maskiert Prosa-Typst-Syntax, opake Makros, `@key`-Zitate, URLs, Kommentare, Code- &
/// Matheblöcke sowie Überschriftenzeilen **längentreu** mit `\0` (Zeilenumbrüche bleiben erhalten).
///
/// Garantie: `masked.chars().count() == src.chars().count()`.
pub fn mask_prosa_typst_length_preserving(src: &str) -> String {
    if src.is_empty() {
        return String::new();
    }
    let offsets = OffsetIndex::new(src);
    let mut chars: Vec<char> = src.chars().collect();

    // 1. Alle Nicht-Prosa-Spans des `prosa_lexer` maskieren
    for span in lex_prosa_typst(src) {
        if span.kind != SpanKind::Prose {
            mask_char_range(&mut chars, &offsets, span.start, span.end);
        }
    }

    // 2. Opake Prosa-Typst-Bausteine inkl. ihrer `[...]`-Inhalte vollständig maskieren
    for (s, e) in find_opaque_macro_ranges(src) {
        mask_char_range(&mut chars, &offsets, s, e);
    }

    // 3. @key-Zitatschlüssel, URLs und reine Typst-Überschriftenzeilen (= ...)
    let re_cite = Regex::new(r"@[A-Za-z][A-Za-z0-9_:-]{1,80}(?:\[[^\]]*\])?").unwrap();
    for m in re_cite.find_iter(src) {
        let prev_is_ident = src[..m.start()]
            .chars()
            .next_back()
            .is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '.');
        if !prev_is_ident {
            mask_char_range(&mut chars, &offsets, m.start(), m.end());
        }
    }
    let re_url = Regex::new(r"https?://\S+").unwrap();
    for m in re_url.find_iter(src) {
        mask_char_range(&mut chars, &offsets, m.start(), m.end());
    }
    let re_heading = Regex::new(r"(?m)^[ \t]*=+[ \t]+.*$").unwrap();
    for m in re_heading.find_iter(src) {
        mask_char_range(&mut chars, &offsets, m.start(), m.end());
    }

    chars.into_iter().collect()
}

/// Verlustfreies Prosa-Typst-Schutzschild für optionale LLM-Aufgaben (`⟦SM0⟧`, `⟦SM1⟧`, ...).
#[derive(Debug, Clone, Default)]
pub struct ProsaShield {
    tokens: Vec<(String, String)>,
}

impl ProsaShield {
    /// Ersetzt alle geschützten Prosa-Typst-Bausteine durch eindeutige Platzhalter.
    pub fn protect(src: &str) -> (String, Self) {
        let mut ranges: Vec<(usize, usize)> = Vec::new();

        // Raw-/Math-Spans & Kommentare
        for span in lex_prosa_typst(src) {
            if matches!(
                span.kind,
                SpanKind::RawBlock
                    | SpanKind::RawInline
                    | SpanKind::MathBlock
                    | SpanKind::MathInline
                    | SpanKind::BlockComment
                    | SpanKind::LineComment
            ) {
                ranges.push((span.start, span.end));
            }
        }

        // Vollständige opake Makros (#bild, #vollbild, #rezept, #footnote, #notiz, #reg, #anker, ...)
        ranges.extend(find_opaque_macro_ranges(src));

        // @key-Zitate (auch außerhalb von Makros)
        let re_cite = Regex::new(r"@[A-Za-z][A-Za-z0-9_:-]{1,80}").unwrap();
        for m in re_cite.find_iter(src) {
            let prev_is_ident = src[..m.start()]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '.');
            if !prev_is_ident {
                ranges.push((m.start(), m.end()));
            }
        }

        // Sortieren & überlappende Bereiche zusammenlegen (äußerer gewinnt)
        ranges.sort_by_key(|&(s, e)| (s, std::cmp::Reverse(e)));
        let mut merged: Vec<(usize, usize)> = Vec::new();
        for (s, e) in ranges {
            if e <= s {
                continue;
            }
            if let Some(last) = merged.last_mut() {
                if s < last.1 {
                    if e > last.1 {
                        last.1 = e;
                    }
                    continue;
                }
            }
            merged.push((s, e));
        }

        let mut out = String::with_capacity(src.len());
        let mut tokens = Vec::with_capacity(merged.len());
        let mut cursor = 0usize;
        for (idx, (s, e)) in merged.into_iter().enumerate() {
            if s < cursor || e > src.len() {
                continue;
            }
            out.push_str(&src[cursor..s]);
            let placeholder = format!("⟦SM{idx}⟧");
            tokens.push((placeholder.clone(), src[s..e].to_string()));
            out.push_str(&placeholder);
            cursor = e;
        }
        out.push_str(&src[cursor..]);

        (out, Self { tokens })
    }

    /// Setzt alle Platzhalter exakt durch die ursprünglichen Prosa-Typst-Bausteine zurück.
    pub fn restore(&self, text: &str) -> String {
        let mut out = text.to_string();
        for (placeholder, original) in &self.tokens {
            out = out.replace(placeholder, original);
        }
        out
    }

    pub fn token_count(&self) -> usize {
        self.tokens.len()
    }

    pub fn entries(&self) -> &[(String, String)] {
        &self.tokens
    }
}
