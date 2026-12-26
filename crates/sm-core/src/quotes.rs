use std::collections::HashSet;
use std::fs;

use serde::{Deserialize, Serialize};

use crate::doc_header::parse_sm_header;
use crate::error::CoreError;
use crate::project::LoadedProject;
use crate::prosa_lexer::{lex_prosa_typst, SpanKind};
use crate::snapshots::create_snapshot;

/// Sprach-/Projekt-Anführungszeichen-Stil.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuotePair {
    pub id: String,
    pub label: String,
    pub open_double: String,
    pub close_double: String,
    pub open_single: String,
    pub close_single: String,
}

impl QuotePair {
    pub fn by_id(id: &str) -> Option<Self> {
        match id.trim().to_ascii_lowercase().as_str() {
            "de-standard" | "de_standard" | "de" => Some(Self {
                id: "de-standard".to_string(),
                label: "Deutsch („…“)".to_string(),
                open_double: "„".to_string(),
                close_double: "“".to_string(),
                open_single: "‚".to_string(),
                close_single: "‘".to_string(),
            }),
            "de-guillemets" | "de_guillemets" => Some(Self {
                id: "de-guillemets".to_string(),
                label: "Deutsch Guillemets (»…«)".to_string(),
                open_double: "»".to_string(),
                close_double: "«".to_string(),
                open_single: "›".to_string(),
                close_single: "‹".to_string(),
            }),
            "ch-guillemets" | "ch_guillemets" | "de-ch" | "de_ch" => Some(Self {
                id: "ch-guillemets".to_string(),
                label: "Schweiz («…»)".to_string(),
                open_double: "«".to_string(),
                close_double: "»".to_string(),
                open_single: "‹".to_string(),
                close_single: "›".to_string(),
            }),
            "en" | "en-us" | "en-gb" => Some(Self {
                id: "en".to_string(),
                label: "Englisch (“…”)".to_string(),
                open_double: "“".to_string(),
                close_double: "”".to_string(),
                open_single: "‘".to_string(),
                close_single: "’".to_string(),
            }),
            "fr" | "fr-fr" => Some(Self {
                id: "fr".to_string(),
                label: "Französisch (« … »)".to_string(),
                open_double: "«\u{202f}".to_string(),
                close_double: "\u{202f}»".to_string(),
                open_single: "‹\u{202f}".to_string(),
                close_single: "\u{202f}›".to_string(),
            }),
            _ => None,
        }
    }
}

/// 3-Stufen-Kaskade: lokaler `// @sm quotes="..."`-Override > `projekt.toml` > Sprache (`lang`).
pub fn resolve_quote_style(
    lang: Option<&str>,
    project_quotes: Option<&str>,
    header_quotes: Option<&str>,
) -> QuotePair {
    if let Some(hq) = header_quotes.and_then(QuotePair::by_id) {
        return hq;
    }
    if let Some(pq) = project_quotes.and_then(QuotePair::by_id) {
        return pq;
    }
    if let Some(l) = lang {
        let lower = l.trim().to_ascii_lowercase().replace('_', "-");
        if lower.starts_with("de-ch") {
            return QuotePair::by_id("ch-guillemets").unwrap();
        }
        if lower.starts_with("en") {
            return QuotePair::by_id("en").unwrap();
        }
        if lower.starts_with("fr") {
            return QuotePair::by_id("fr").unwrap();
        }
    }
    QuotePair::by_id("de-standard").unwrap()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectedQuote {
    pub id: String,
    pub from_utf16: usize,
    pub to_utf16: usize,
    pub inner_from_utf16: usize,
    pub inner_to_utf16: usize,
    pub open_char: String,
    pub close_char: String,
    pub line: usize,
    pub end_line: usize,
    pub word_count: usize,
    pub preview: String,
    pub is_italic: bool,
    pub has_citation: bool,
    pub matches_target_style: bool,
    pub is_multiline: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnclosedQuote {
    pub from_utf16: usize,
    pub to_utf16: usize,
    pub line: usize,
    pub open_char: String,
    pub snippet: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuoteConversionEdit {
    pub from_utf16: usize,
    pub to_utf16: usize,
    pub before: String,
    pub after: String,
    pub line: usize,
    pub preview: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuoteReport {
    pub target_style: QuotePair,
    pub total_words: usize,
    pub quoted_words: usize,
    pub quote_ratio_percent: f32,
    pub quotes: Vec<DetectedQuote>,
    pub unclosed: Vec<UnclosedQuote>,
    pub conversions: Vec<QuoteConversionEdit>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectQuoteFilePreview {
    pub file: String,
    pub abs_path: String,
    pub changes: usize,
    pub samples: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectQuoteConvertResult {
    pub snapshot_id: String,
    pub files_changed: usize,
    pub replacements: usize,
}

struct OffsetMap {
    line_starts: Vec<usize>,
    utf16_at_byte: Vec<usize>,
}

impl OffsetMap {
    fn new(text: &str) -> Self {
        let mut line_starts = vec![0usize];
        let mut utf16_at_byte = vec![0usize; text.len() + 1];
        let mut pos = 0usize;
        for (idx, ch) in text.char_indices() {
            utf16_at_byte[idx] = pos;
            pos += ch.len_utf16();
            if ch == '\n' {
                line_starts.push(idx + 1);
            }
        }
        utf16_at_byte[text.len()] = pos;
        Self {
            line_starts,
            utf16_at_byte,
        }
    }

    fn utf16(&self, byte_idx: usize) -> usize {
        self.utf16_at_byte
            .get(byte_idx)
            .copied()
            .unwrap_or_else(|| *self.utf16_at_byte.last().unwrap_or(&0))
    }

    fn line_of(&self, byte_idx: usize) -> usize {
        match self.line_starts.binary_search(&byte_idx) {
            Ok(i) => i + 1,
            Err(i) => i,
        }
    }
}

fn count_words(s: &str) -> usize {
    s.split(|c: char| !c.is_alphanumeric())
        .filter(|tok| !tok.is_empty())
        .count()
}

fn floor_char(s: &str, mut idx: usize) -> usize {
    idx = idx.min(s.len());
    while idx > 0 && !s.is_char_boundary(idx) {
        idx -= 1;
    }
    idx
}

fn ceil_char(s: &str, mut idx: usize) -> usize {
    idx = idx.min(s.len());
    while idx < s.len() && !s.is_char_boundary(idx) {
        idx += 1;
    }
    idx
}

fn make_preview(inner: &str) -> String {
    let flat: String = inner.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() > 64 {
        let short: String = flat.chars().take(63).collect();
        format!("{short}…")
    } else {
        flat
    }
}

#[derive(Debug, Clone, Copy)]
enum QuoteFamily {
    DeStandard,   // „ ... “
    DeGuillemets, // » ... «
    ChGuillemets, // « ... »
    En,           // “ ... ”
    Straight,     // " ... "
}

fn expected_close_for(family: QuoteFamily, ch: char) -> bool {
    match family {
        QuoteFamily::DeStandard => ch == '“' || ch == '”',
        QuoteFamily::DeGuillemets => ch == '«',
        QuoteFamily::ChGuillemets => ch == '»',
        QuoteFamily::En => ch == '”',
        QuoteFamily::Straight => ch == '"',
    }
}

fn opening_family(ch: char, target_id: &str) -> Option<QuoteFamily> {
    match ch {
        '„' => Some(QuoteFamily::DeStandard),
        '»' => Some(QuoteFamily::DeGuillemets),
        '«' => Some(QuoteFamily::ChGuillemets),
        '“' => {
            if target_id == "en" {
                Some(QuoteFamily::En)
            } else {
                Some(QuoteFamily::En)
            }
        }
        '"' => Some(QuoteFamily::Straight),
        _ => None,
    }
}

fn is_wrapped_italic(text: &str, q_start: usize, q_end: usize, inner_start: usize, inner_end: usize) -> bool {
    let inner = text[inner_start..inner_end].trim();
    if inner.len() >= 2 && inner.starts_with('_') && inner.ends_with('_') {
        return true;
    }
    if inner.starts_with("#emph[") && inner.ends_with(']') {
        return true;
    }
    let before = text[..q_start].trim_end_matches([' ', '\t']);
    let after = text[q_end..].trim_start_matches([' ', '\t']);
    if before.ends_with('_') && after.starts_with('_') {
        return true;
    }
    if before.ends_with("#emph[") && after.starts_with(']') {
        return true;
    }
    false
}

fn has_following_citation(text: &str, q_end: usize) -> bool {
    let hi = ceil_char(text, q_end.saturating_add(160));
    let tail = &text[q_end..hi];
    let mut i = 0usize;
    let bytes = tail.as_bytes();
    while i < bytes.len() {
        let rest = &tail[i..];
        if rest.starts_with("#footnote[") {
            return true;
        }
        if rest.starts_with('@') {
            if let Some(next_ch) = rest[1..].chars().next() {
                if next_ch.is_ascii_alphanumeric() || next_ch == '_' {
                    return true;
                }
            }
        }
        // Stoppe nach Absatzende oder dem nächsten Satzende (sofern nicht direkt dahinter noch Beleg folgt)
        let ch = rest.chars().next().unwrap();
        if ch == '\n' && rest[1..].trim_start_matches([' ', '\t', '\r']).starts_with('\n') {
            return false;
        }
        if matches!(ch, '.' | '!' | '?') {
            let after_dot = rest[ch.len_utf8()..].trim_start_matches([' ', '\t']);
            if after_dot.starts_with("#footnote[") || after_dot.starts_with('@') {
                return true;
            }
            // Bei Punkt hinter dem Zitat ohne direkten Beleg abbrechen
            if i > 2 {
                return false;
            }
        }
        i += ch.len_utf8();
    }
    false
}

fn trim_fr_space_inside(open_len: usize, close_start: usize, text: &str, inner_start: usize) -> (usize, usize) {
    let mut s = inner_start;
    let mut e = close_start;
    if open_len > 0 && s < e {
        if let Some(ch) = text[s..e].chars().next() {
            if ch == '\u{202f}' || ch == '\u{00a0}' {
                s += ch.len_utf8();
            }
        }
    }
    if s < e {
        if let Some(ch) = text[s..e].chars().next_back() {
            if ch == '\u{202f}' || ch == '\u{00a0}' {
                e -= ch.len_utf8();
            }
        }
    }
    (s, e)
}

/// Dokumentweiter, mehrzeilenfester Anführungszeichen-Zustandsautomat auf Basis von `prosa_lexer`.
/// Gerade `"` in Typst-Parametern (`#bild("...")`), Kommentaren und Codeblöcken werden strikt ignoriert.
pub fn analyze_quotes(
    text: &str,
    lang: Option<&str>,
    project_quotes: Option<&str>,
) -> QuoteReport {
    let header_quotes = parse_sm_header(text).and_then(|h| h.quotes);
    let target = resolve_quote_style(lang, project_quotes, header_quotes.as_deref());
    let spans = lex_prosa_typst(text);
    let offsets = OffsetMap::new(text);

    // Gesamt-Wortanzahl über alle Prosa-Spans
    let total_words: usize = spans
        .iter()
        .filter(|s| s.kind == SpanKind::Prose)
        .map(|s| count_words(&text[s.start..s.end]))
        .sum();

    let mut quotes = Vec::new();
    let mut unclosed = Vec::new();
    let mut conversions = Vec::new();

    struct OpenState {
        family: QuoteFamily,
        start: usize,
        inner_start: usize,
        open_ch: char,
    }
    let mut open: Option<OpenState> = None;

    for span in &spans {
        if span.kind != SpanKind::Prose {
            continue;
        }
        let seg = &text[span.start..span.end];
        for (rel, ch) in seg.char_indices() {
            let abs = span.start + rel;
            // Backslash-escaped Zeichen überspringen
            if abs > 0 && text.as_bytes()[abs - 1] == b'\\' {
                continue;
            }
            if let Some(ref st) = open {
                if expected_close_for(st.family, ch) {
                    let close_end = abs + ch.len_utf8();
                    let (inner_s, inner_e) = trim_fr_space_inside(
                        st.open_ch.len_utf8(),
                        abs,
                        text,
                        st.inner_start,
                    );
                    let inner = &text[inner_s..inner_e];
                    let wc = count_words(inner);
                    let line = offsets.line_of(st.start);
                    let end_line = offsets.line_of(abs);
                    let is_italic = is_wrapped_italic(text, st.start, close_end, inner_s, inner_e);
                    let has_citation = has_following_citation(text, close_end);

                    let actual_open = &text[st.start..inner_s];
                    let actual_close = &text[inner_e..close_end];
                    let matches_target = actual_open == target.open_double
                        && actual_close == target.close_double;

                    let preview = make_preview(inner);
                    let from_u16 = offsets.utf16(st.start);
                    let to_u16 = offsets.utf16(close_end);
                    quotes.push(DetectedQuote {
                        id: format!("q:{from_u16}:{to_u16}"),
                        from_utf16: from_u16,
                        to_utf16: to_u16,
                        inner_from_utf16: offsets.utf16(inner_s),
                        inner_to_utf16: offsets.utf16(inner_e),
                        open_char: actual_open.to_string(),
                        close_char: actual_close.to_string(),
                        line,
                        end_line,
                        word_count: wc,
                        preview: preview.clone(),
                        is_italic,
                        has_citation,
                        matches_target_style: matches_target,
                        is_multiline: end_line > line,
                    });

                    if !matches_target {
                        let before_open = actual_open.to_string();
                        let before_close = actual_close.to_string();
                        let after_open = target.open_double.clone();
                        let after_close = target.close_double.clone();
                        conversions.push(QuoteConversionEdit {
                            from_utf16: from_u16,
                            to_utf16: offsets.utf16(inner_s),
                            before: before_open,
                            after: after_open,
                            line,
                            preview: preview.clone(),
                        });
                        conversions.push(QuoteConversionEdit {
                            from_utf16: offsets.utf16(inner_e),
                            to_utf16: to_u16,
                            before: before_close,
                            after: after_close,
                            line: end_line,
                            preview,
                        });
                    }

                    open = None;
                    continue;
                }
            } else if let Some(fam) = opening_family(ch, &target.id) {
                open = Some(OpenState {
                    family: fam,
                    start: abs,
                    inner_start: abs + ch.len_utf8(),
                    open_ch: ch,
                });
            }
        }
    }

    if let Some(st) = open {
        let hi = ceil_char(text, st.start.saturating_add(48));
        let lo = floor_char(text, st.start.saturating_sub(8));
        unclosed.push(UnclosedQuote {
            from_utf16: offsets.utf16(st.start),
            to_utf16: offsets.utf16(st.start + st.open_ch.len_utf8()),
            line: offsets.line_of(st.start),
            open_char: st.open_ch.to_string(),
            snippet: text[lo..hi].replace(['\r', '\n'], " "),
        });
    }

    let quoted_words: usize = quotes.iter().map(|q| q.word_count).sum();
    let ratio = if total_words > 0 {
        ((quoted_words as f32) / (total_words as f32) * 100.0).clamp(0.0, 100.0)
    } else {
        0.0
    };

    QuoteReport {
        target_style: target,
        total_words,
        quoted_words,
        quote_ratio_percent: (ratio * 10.0).round() / 10.0,
        quotes,
        unclosed,
        conversions,
    }
}

/// Wendet alle Anführungszeichen-Umstellungen verlustfrei auf einen Text an.
pub fn convert_text_quotes(text: &str, target_style: &str) -> (String, usize) {
    let report = analyze_quotes(text, None, Some(target_style));
    if report.conversions.is_empty() {
        return (text.to_string(), 0);
    }
    let mut u16_buf: Vec<u16> = text.encode_utf16().collect();
    let mut edits = report.conversions;
    edits.sort_by(|a, b| b.from_utf16.cmp(&a.from_utf16));
    let mut applied = 0usize;
    let mut seen: HashSet<(usize, usize)> = HashSet::new();
    for e in edits {
        if !seen.insert((e.from_utf16, e.to_utf16)) {
            continue;
        }
        if e.to_utf16 <= u16_buf.len() && e.from_utf16 <= e.to_utf16 {
            let repl: Vec<u16> = e.after.encode_utf16().collect();
            u16_buf.splice(e.from_utf16..e.to_utf16, repl);
            applied += 1;
        }
    }
    (String::from_utf16_lossy(&u16_buf), applied)
}

/// Erstellt eine Vorschau aller Dateien im Projekt, die beim Umstellen auf `target_style` geändert würden.
pub fn preview_project_quote_conversion(
    project: &LoadedProject,
    target_style: &str,
) -> Result<Vec<ProjectQuoteFilePreview>, CoreError> {
    let mut out = Vec::new();
    for ch in &project.manifest.chapters {
        let path = project.resolve_chapter(ch)?;
        if !path.is_file() {
            continue;
        }
        let raw = fs::read_to_string(&path).map_err(|source| CoreError::Io {
            path: path.clone(),
            source,
        })?;
        let report = analyze_quotes(&raw, Some(&project.manifest.project.lang), Some(target_style));
        if !report.conversions.is_empty() {
            let samples = report
                .quotes
                .iter()
                .filter(|q| !q.matches_target_style)
                .take(3)
                .map(|q| format!("Z. {}: {}…{}", q.line, q.open_char, q.close_char))
                .collect();
            out.push(ProjectQuoteFilePreview {
                file: ch.file.clone(),
                abs_path: path.to_string_lossy().into_owned(),
                changes: report.conversions.len() / 2,
                samples,
            });
        }
    }
    Ok(out)
}

/// Stellt Anführungszeichen im gesamten Projekt um und legt vorher einen Sicherheits-Snapshot an.
pub fn apply_project_quote_conversion(
    project: &LoadedProject,
    target_style: &str,
    max_snapshots: usize,
) -> Result<ProjectQuoteConvertResult, CoreError> {
    let snap = create_snapshot(&project.root_dir, "before_quote_convert", max_snapshots)?;
    let mut files_changed = 0usize;
    let mut replacements = 0usize;

    for ch in &project.manifest.chapters {
        let path = project.resolve_chapter(ch)?;
        if !path.is_file() {
            continue;
        }
        let raw = fs::read_to_string(&path).map_err(|source| CoreError::Io {
            path: path.clone(),
            source,
        })?;
        let (next, count) = convert_text_quotes(&raw, target_style);
        if count > 0 && next != raw {
            fs::write(&path, next.as_bytes()).map_err(|source| CoreError::Io {
                path: path.clone(),
                source,
            })?;
            files_changed += 1;
            replacements += count / 2;
        }
    }

    Ok(ProjectQuoteConvertResult {
        snapshot_id: snap.id,
        files_changed,
        replacements,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_level_cascade_prefers_header_then_project_then_lang() {
        assert_eq!(resolve_quote_style(Some("de"), None, None).id, "de-standard");
        assert_eq!(resolve_quote_style(Some("de-CH"), None, None).id, "ch-guillemets");
        assert_eq!(resolve_quote_style(Some("en"), None, None).id, "en");
        assert_eq!(resolve_quote_style(Some("fr"), None, None).id, "fr");
        assert_eq!(
            resolve_quote_style(Some("de"), Some("de-guillemets"), None).id,
            "de-guillemets"
        );
        assert_eq!(
            resolve_quote_style(Some("de"), Some("de-guillemets"), Some("en")).id,
            "en"
        );
    }

    #[test]
    fn detects_multiline_quotes_ignores_typst_params_and_checks_citations() {
        let src = r#"#bild("pfad/bild.png", breite: 50%)
Er sagte: „Dies ist ein langes Zitat,

das sich über mehrere Absätze erstreckt.“#footnote[Quelle 1]
Und hier _„ein kursives Zitat“_ @mueller2024 sowie „ohne Beleg hier“.
"#;
        let report = analyze_quotes(src, Some("de"), None);
        assert!(report.unclosed.is_empty());
        assert_eq!(report.quotes.len(), 3);
        assert!(report.quotes[0].is_multiline);
        assert!(report.quotes[0].has_citation);
        assert!(!report.quotes[0].is_italic);

        assert!(report.quotes[1].is_italic);
        assert!(report.quotes[1].has_citation);

        assert!(!report.quotes[2].is_italic);
        assert!(!report.quotes[2].has_citation);
        assert!(report.quote_ratio_percent > 20.0);
    }

    #[test]
    fn reports_unclosed_quote_at_opening_line_twenty_lines_up() {
        let mut src = String::from("Einleitung\n„Hier beginnt das offene Zitat\n");
        for i in 0..22 {
            src.push_str(&format!("Weiterer Satz Nummer {i}.\n"));
        }
        let report = analyze_quotes(&src, Some("de"), None);
        assert_eq!(report.quotes.len(), 0);
        assert_eq!(report.unclosed.len(), 1);
        assert_eq!(report.unclosed[0].line, 2);
        assert_eq!(report.unclosed[0].open_char, "„");
    }

    #[test]
    fn converts_de_standard_to_guillemets_without_touching_typst_strings() {
        let src = "#bild(\"a.png\")\nEr rief: „Guten Tag“ und „Auf Wiedersehen“.";
        let (converted, edits) = convert_text_quotes(src, "de-guillemets");
        assert_eq!(edits, 4);
        assert!(converted.starts_with("#bild(\"a.png\")\n"));
        assert!(converted.contains("»Guten Tag«"));
        assert!(converted.contains("»Auf Wiedersehen«"));
    }
}
