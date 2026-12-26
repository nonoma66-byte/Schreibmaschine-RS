use std::collections::{HashSet, VecDeque};
use std::fs;
use std::sync::OnceLock;

use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::prosa_lexer::prose_spans;
use crate::resolver::ResourceResolver;

const DEFAULT_FILLERS: &[&str] = &[
    "aber", "allerdings", "also", "eigentlich", "einfach", "etwa", "etwas", "ganz", "gerade",
    "halt", "irgendwie", "irgendwo", "ja", "jedenfalls", "kaum", "mal", "natürlich", "nun",
    "nur", "offenbar", "quasi", "recht", "schlicht", "schon", "sehr", "sicherlich", "sogar",
    "sozusagen", "überhaupt", "übrigens", "vielleicht", "wirklich", "wohl", "ziemlich", "zwar",
];

const STOPWORDS: &[&str] = &[
    "aber", "alle", "alles", "also", "auch", "auf", "aus", "bei", "beim", "bis", "dann", "dass",
    "dem", "den", "denn", "der", "des", "die", "dies", "diese", "diesem", "diesen", "dieser",
    "doch", "durch", "ein", "eine", "einem", "einen", "einer", "eines", "für", "gibt", "haben",
    "hat", "hatte", "hier", "ich", "ihm", "ihn", "ihnen", "ihr", "ihre", "ihrem", "ihren", "ihrer",
    "im", "in", "ist", "jedoch", "kann", "kein", "keine", "können", "man", "mehr", "mich", "mir",
    "mit", "muss", "nach", "nicht", "noch", "nur", "oder", "ohne", "sehr", "sein", "seine",
    "seinem", "seinen", "seiner", "sich", "sie", "sind", "soll", "sondern", "über", "und", "uns",
    "unser", "unter", "vom", "von", "vor", "war", "waren", "was", "weil", "wenn", "wer", "werden",
    "wie", "wieder", "wir", "wird", "wurde", "wurden", "zu", "zum", "zur", "zwischen",
];

const NNBSP: &str = "\u{202f}";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct StyleOptions {
    pub repeat_window_words: usize,
    pub max_sentence_words: usize,
    pub check_fillers: bool,
    pub check_repetitions: bool,
    pub check_long_sentences: bool,
    pub check_sentence_starts: bool,
}

impl Default for StyleOptions {
    fn default() -> Self {
        Self {
            repeat_window_words: 25,
            max_sentence_words: 35,
            check_fillers: true,
            check_repetitions: true,
            check_long_sentences: true,
            check_sentence_starts: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StyleIssue {
    pub kind: String,
    pub word: String,
    pub message: String,
    pub snippet: String,
    pub from_utf16: usize,
    pub to_utf16: usize,
    pub line: usize,
    pub column: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct MicrotypoOptions {
    pub narrow_nbsp: bool,
    pub dashes: bool,
    pub ellipsis: bool,
    pub double_spaces: bool,
}

impl Default for MicrotypoOptions {
    fn default() -> Self {
        Self {
            narrow_nbsp: true,
            dashes: true,
            ellipsis: true,
            double_spaces: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MicrotypoMatch {
    pub id: String,
    pub rule: String,
    pub rule_label: String,
    pub before: String,
    pub after: String,
    pub context_before: String,
    pub context_after: String,
    pub line: usize,
    pub from_utf16: usize,
    pub to_utf16: usize,
    pub safe: bool,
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

    fn line_col(&self, byte_idx: usize) -> (usize, usize) {
        let line_idx = match self.line_starts.binary_search(&byte_idx) {
            Ok(i) => i,
            Err(i) => i.saturating_sub(1),
        };
        let start = self.line_starts[line_idx];
        (line_idx + 1, self.utf16(byte_idx).saturating_sub(self.utf16(start)) + 1)
    }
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

fn make_snippet(text: &str, start: usize, end: usize) -> String {
    let lo = floor_char(text, start.saturating_sub(24));
    let hi = ceil_char(text, end.saturating_add(24));
    let mut s = text[lo..hi].replace(['\r', '\n'], " ");
    if lo > 0 {
        s = format!("…{s}");
    }
    if hi < text.len() {
        s.push('…');
    }
    s
}

/// Lädt `fuellwoerter.txt` über den `ResourceResolver` (Fallback auf integrierte Standardliste).
pub fn load_filler_words(resolver: &ResourceResolver) -> Vec<String> {
    if let Ok(Some(resolved)) = resolver.resolve("dicts", "fuellwoerter.txt") {
        if let Ok(raw) = fs::read_to_string(&resolved.path) {
            let clean = raw.strip_prefix('\u{feff}').unwrap_or(&raw);
            let words: Vec<String> = clean
                .lines()
                .map(str::trim)
                .filter(|l| !l.is_empty() && !l.starts_with('#'))
                .map(|l| l.to_lowercase())
                .collect();
            if !words.is_empty() {
                return words;
            }
        }
    }
    DEFAULT_FILLERS.iter().map(|s| s.to_string()).collect()
}

struct WordTok {
    word: String,
    lower: String,
    start: usize,
    end: usize,
}

fn collect_prose_words(text: &str) -> Vec<WordTok> {
    let mut tokens = Vec::new();
    for span in prose_spans(text) {
        let seg = &text[span.start..span.end];
        let mut iter = seg.char_indices().peekable();
        while let Some((rel, ch)) = iter.next() {
            if !ch.is_alphabetic() {
                continue;
            }
            let w_start = span.start + rel;
            let mut w_end = w_start + ch.len_utf8();
            while let Some(&(next_rel, next_ch)) = iter.peek() {
                if next_ch.is_alphabetic() {
                    w_end = span.start + next_rel + next_ch.len_utf8();
                    iter.next();
                } else {
                    break;
                }
            }
            let word = text[w_start..w_end].to_string();
            tokens.push(WordTok {
                lower: word.to_lowercase(),
                word,
                start: w_start,
                end: w_end,
            });
        }
    }
    tokens
}

/// Regelbasierte Stilprüfung ohne KI (Füllwörter, Wortwiederholungen, lange Sätze, Satzanfänge).
pub fn analyze_style(text: &str, filler_words: &[String], opts: &StyleOptions) -> Vec<StyleIssue> {
    let offsets = OffsetMap::new(text);
    let words = collect_prose_words(text);
    let mut issues = Vec::new();

    let filler_set: HashSet<&str> = filler_words.iter().map(|s| s.as_str()).collect();
    let stop_set: HashSet<&str> = STOPWORDS.iter().copied().collect();

    if opts.check_fillers || opts.check_repetitions {
        let window = opts.repeat_window_words.max(3);
        let mut recent: VecDeque<(usize, String)> = VecDeque::new();

        for (idx, tok) in words.iter().enumerate() {
            if opts.check_fillers && filler_set.contains(tok.lower.as_str()) {
                let (line, col) = offsets.line_col(tok.start);
                issues.push(StyleIssue {
                    kind: "filler".to_string(),
                    word: tok.word.clone(),
                    message: format!("Füllwort „{}“ prüfen", tok.word),
                    snippet: make_snippet(text, tok.start, tok.end),
                    from_utf16: offsets.utf16(tok.start),
                    to_utf16: offsets.utf16(tok.end),
                    line,
                    column: col,
                });
            }

            if opts.check_repetitions
                && tok.lower.chars().count() >= 4
                && !stop_set.contains(tok.lower.as_str())
                && !filler_set.contains(tok.lower.as_str())
            {
                if let Some((prev_idx, _)) = recent.iter().rev().find(|(_, w)| w == &tok.lower) {
                    let dist = idx - prev_idx;
                    if dist <= window {
                        let (line, col) = offsets.line_col(tok.start);
                        issues.push(StyleIssue {
                            kind: "repetition".to_string(),
                            word: tok.word.clone(),
                            message: format!(
                                "Wortwiederholung „{}“ (Abstand: {dist} Wörter)",
                                tok.word
                            ),
                            snippet: make_snippet(text, tok.start, tok.end),
                            from_utf16: offsets.utf16(tok.start),
                            to_utf16: offsets.utf16(tok.end),
                            line,
                            column: col,
                        });
                    }
                }
                recent.push_back((idx, tok.lower.clone()));
                while recent.front().is_some_and(|(i, _)| idx - i > window) {
                    recent.pop_front();
                }
            }
        }
    }

    if opts.check_long_sentences || opts.check_sentence_starts {
        let mut prev_start_word: Option<String> = None;
        for span in prose_spans(text) {
            let seg = &text[span.start..span.end];
            let mut sent_start_rel = 0usize;
            for (rel, ch) in seg.char_indices() {
                let is_end = matches!(ch, '.' | '!' | '?' | '\n');
                if !is_end {
                    continue;
                }
                // Bei "\n" nur als Trenner werten, wenn eine Leerzeile folgt oder Satz schon Punkte hat
                if ch == '\n' {
                    let rest = seg[rel + 1..].trim_start_matches([' ', '\t', '\r']);
                    if !rest.starts_with('\n') && rel + 1 < seg.len() {
                        continue;
                    }
                }
                let slice = &seg[sent_start_rel..rel];
                let trimmed_offset = slice.len() - slice.trim_start().len();
                let sent_words: Vec<(&str, usize, usize)> = {
                    let mut list = Vec::new();
                    let mut it = slice.char_indices().peekable();
                    while let Some((i, c)) = it.next() {
                        if !c.is_alphabetic() {
                            continue;
                        }
                        let s = i;
                        let mut e = i + c.len_utf8();
                        while let Some(&(ni, nc)) = it.peek() {
                            if nc.is_alphabetic() {
                                e = ni + nc.len_utf8();
                                it.next();
                            } else {
                                break;
                            }
                        }
                        list.push((&slice[s..e], s, e));
                    }
                    list
                };
                if let Some(&(first_w, fw_s, fw_e)) = sent_words.first() {
                    let abs_sent_start = span.start + sent_start_rel + trimmed_offset;
                    if opts.check_long_sentences && sent_words.len() > opts.max_sentence_words {
                        let (line, col) = offsets.line_col(abs_sent_start);
                        issues.push(StyleIssue {
                            kind: "long_sentence".to_string(),
                            word: first_w.to_string(),
                            message: format!(
                                "Langer Satz ({} Wörter, Schwelle: {})",
                                sent_words.len(),
                                opts.max_sentence_words
                            ),
                            snippet: make_snippet(
                                text,
                                abs_sent_start,
                                (span.start + rel).min(text.len()),
                            ),
                            from_utf16: offsets.utf16(span.start + sent_start_rel + fw_s),
                            to_utf16: offsets.utf16(span.start + sent_start_rel + fw_e),
                            line,
                            column: col,
                        });
                    }
                    if opts.check_sentence_starts && sent_words.len() >= 3 {
                        let first_lower = first_w.to_lowercase();
                        if prev_start_word.as_deref() == Some(first_lower.as_str()) {
                            let abs_fw_s = span.start + sent_start_rel + fw_s;
                            let abs_fw_e = span.start + sent_start_rel + fw_e;
                            let (line, col) = offsets.line_col(abs_fw_s);
                            issues.push(StyleIssue {
                                kind: "sentence_start".to_string(),
                                word: first_w.to_string(),
                                message: format!("Wiederholter Satzanfang „{first_w}“"),
                                snippet: make_snippet(text, abs_fw_s, abs_fw_e),
                                from_utf16: offsets.utf16(abs_fw_s),
                                to_utf16: offsets.utf16(abs_fw_e),
                                line,
                                column: col,
                            });
                        }
                        prev_start_word = Some(first_lower);
                    }
                }
                sent_start_rel = rel + ch.len_utf8();
            }
        }
    }

    issues.sort_by_key(|i| i.from_utf16);
    issues
}

struct MicroRule {
    rule: &'static str,
    label: &'static str,
    re: Regex,
    safe: bool,
    transform: fn(&regex::Captures<'_>) -> String,
}

fn micro_rules() -> &'static Vec<MicroRule> {
    static RULES: OnceLock<Vec<MicroRule>> = OnceLock::new();
    RULES.get_or_init(|| {
        vec![
            MicroRule {
                rule: "ellipsis",
                label: "Auslassungspunkte (…)",
                re: Regex::new(r"\.{3}").unwrap(),
                safe: true,
                transform: |_| "…".to_string(),
            },
            MicroRule {
                rule: "narrow_nbsp",
                label: "Schmales Leerzeichen (Abkürzung)",
                re: Regex::new(r"\b(i)\.[ \t]+(d)\.[ \t]+(R)\.").unwrap(),
                safe: true,
                transform: |c| format!("{}.{NNBSP}{}.{NNBSP}{}.", &c[1], &c[2], &c[3]),
            },
            MicroRule {
                rule: "narrow_nbsp",
                label: "Schmales Leerzeichen (Abkürzung)",
                re: Regex::new(r"\b(z)\.[ \t]+(B)\.").unwrap(),
                safe: true,
                transform: |c| format!("{}.{NNBSP}{}.", &c[1], &c[2]),
            },
            MicroRule {
                rule: "narrow_nbsp",
                label: "Schmales Leerzeichen (Abkürzung)",
                re: Regex::new(r"\b(u)\.[ \t]+(a)\.").unwrap(),
                safe: true,
                transform: |c| format!("{}.{NNBSP}{}.", &c[1], &c[2]),
            },
            MicroRule {
                rule: "narrow_nbsp",
                label: "Schmales Leerzeichen (Abkürzung)",
                re: Regex::new(r"\b(d)\.[ \t]+(h)\.").unwrap(),
                safe: true,
                transform: |c| format!("{}.{NNBSP}{}.", &c[1], &c[2]),
            },
            MicroRule {
                rule: "narrow_nbsp",
                label: "Schmales Leerzeichen (Abkürzung)",
                re: Regex::new(r"\b(v)\.[ \t]+(a)\.").unwrap(),
                safe: true,
                transform: |c| format!("{}.{NNBSP}{}.", &c[1], &c[2]),
            },
            MicroRule {
                rule: "narrow_nbsp",
                label: "Schmales Leerzeichen (Abkürzung)",
                re: Regex::new(r"\b(s)\.[ \t]+(o|u)\.").unwrap(),
                safe: true,
                transform: |c| format!("{}.{NNBSP}{}.", &c[1], &c[2]),
            },
            MicroRule {
                rule: "narrow_nbsp",
                label: "Schmales Leerzeichen (Abkürzung)",
                re: Regex::new(r"\b(u|o)\.[ \t]+(Ä)\.").unwrap(),
                safe: true,
                transform: |c| format!("{}.{NNBSP}{}.", &c[1], &c[2]),
            },
            MicroRule {
                rule: "narrow_nbsp",
                label: "Schmales Leerzeichen (Verweis)",
                re: Regex::new(r"\b(S|Nr|Abs|Bd|Jg|vgl)\.[ \t]+(\d)").unwrap(),
                safe: true,
                transform: |c| format!("{}.{NNBSP}{}", &c[1], &c[2]),
            },
            MicroRule {
                rule: "narrow_nbsp",
                label: "Schmales Leerzeichen (§)",
                re: Regex::new(r"(§)[ \t]+(\d)").unwrap(),
                safe: true,
                transform: |c| format!("{}{NNBSP}{}", &c[1], &c[2]),
            },
            MicroRule {
                rule: "narrow_nbsp",
                label: "Schmales Leerzeichen (Einheit)",
                re: Regex::new(r"(\d)[ \t]+(mm|cm|km|mg|kg|ml|pt|px|em|min|°C|%|€|m|g|l|h|s)\b")
                    .unwrap(),
                safe: true,
                transform: |c| format!("{}{NNBSP}{}", &c[1], &c[2]),
            },
            MicroRule {
                rule: "dashes",
                label: "Gedankenstrich (–)",
                re: Regex::new(r" - ").unwrap(),
                safe: true,
                transform: |_| " – ".to_string(),
            },
        ]
    })
}

/// Findet Mikrotypografie-Treffer ausschließlich in Fließtext-Spans (`prosa_lexer`).
/// Anführungszeichen werden bewusst NICHT angerührt (folgt als Zustandsautomat in Spec 012).
pub fn analyze_microtypography(text: &str, opts: &MicrotypoOptions) -> Vec<MicrotypoMatch> {
    let offsets = OffsetMap::new(text);
    let mut matches: Vec<(usize, usize, MicrotypoMatch)> = Vec::new();
    let double_space_re = Regex::new(r" {2,}").unwrap();

    for span in prose_spans(text) {
        let seg = &text[span.start..span.end];
        for rule in micro_rules() {
            let enabled = match rule.rule {
                "narrow_nbsp" => opts.narrow_nbsp,
                "dashes" => opts.dashes,
                "ellipsis" => opts.ellipsis,
                _ => false,
            };
            if !enabled {
                continue;
            }
            for caps in rule.re.captures_iter(seg) {
                let Some(m) = caps.get(0) else { continue };
                let abs_start = span.start + m.start();
                let abs_end = span.start + m.end();
                let before = m.as_str().to_string();
                let after = (rule.transform)(&caps);
                if before == after {
                    continue;
                }
                let (line, _) = offsets.line_col(abs_start);
                let ctx_lo = floor_char(text, abs_start.saturating_sub(14));
                let ctx_hi = ceil_char(text, abs_end.saturating_add(14));
                let from_utf16 = offsets.utf16(abs_start);
                let to_utf16 = offsets.utf16(abs_end);
                matches.push((
                    abs_start,
                    abs_end,
                    MicrotypoMatch {
                        id: format!("{}:{from_utf16}:{to_utf16}", rule.rule),
                        rule: rule.rule.to_string(),
                        rule_label: rule.label.to_string(),
                        before,
                        after,
                        context_before: text[ctx_lo..abs_start].replace(['\r', '\n'], " "),
                        context_after: text[abs_end..ctx_hi].replace(['\r', '\n'], " "),
                        line,
                        from_utf16,
                        to_utf16,
                        safe: rule.safe,
                    },
                ));
            }
        }

        if opts.double_spaces {
            // Führende Einrückungen am Zeilenanfang unangetastet lassen.
            let mut line_off = 0usize;
            for line_str in seg.split_inclusive('\n') {
                let trimmed_indent = line_str.len() - line_str.trim_start_matches([' ', '\t']).len();
                let rest = &line_str[trimmed_indent..];
                for m in double_space_re.find_iter(rest) {
                    let abs_start = span.start + line_off + trimmed_indent + m.start();
                    let abs_end = span.start + line_off + trimmed_indent + m.end();
                    let (line, _) = offsets.line_col(abs_start);
                    let ctx_lo = floor_char(text, abs_start.saturating_sub(12));
                    let ctx_hi = ceil_char(text, abs_end.saturating_add(12));
                    let from_utf16 = offsets.utf16(abs_start);
                    let to_utf16 = offsets.utf16(abs_end);
                    matches.push((
                        abs_start,
                        abs_end,
                        MicrotypoMatch {
                            id: format!("double_spaces:{from_utf16}:{to_utf16}"),
                            rule: "double_spaces".to_string(),
                            rule_label: "Mehrfachleerzeichen".to_string(),
                            before: m.as_str().to_string(),
                            after: " ".to_string(),
                            context_before: text[ctx_lo..abs_start].replace(['\r', '\n'], " "),
                            context_after: text[abs_end..ctx_hi].replace(['\r', '\n'], " "),
                            line,
                            from_utf16,
                            to_utf16,
                            safe: true,
                        },
                    ));
                }
                line_off += line_str.len();
            }
        }
    }

    matches.sort_by_key(|(s, e, _)| (*s, *e));

    // Überlappende Fundstellen bereinigen (früherer / längerer Treffer gewinnt)
    let mut out = Vec::new();
    let mut last_end = 0usize;
    for (s, e, item) in matches {
        if s >= last_end {
            last_end = e;
            out.push(item);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn microtypo_scans_only_prose_and_never_touches_quotes() {
        let src = r#"Das ist z. B. 10 cm - und...  "Hallo" mit 'Test'.
#bild("a - b...c.png")
```typst
z. B. 10 cm - ...
```"#;
        let found = analyze_microtypography(src, &MicrotypoOptions::default());
        let rules: Vec<&str> = found.iter().map(|m| m.rule.as_str()).collect();
        assert!(rules.contains(&"narrow_nbsp"));
        assert!(rules.contains(&"dashes"));
        assert!(rules.contains(&"ellipsis"));
        assert!(rules.contains(&"double_spaces"));
        // Keine Anführungszeichen-Treffer und nichts aus Zeilen 2-5
        assert!(found.iter().all(|m| m.line == 1));
        assert!(found.iter().all(|m| !m.before.contains('"') && !m.before.contains('\'')));
    }

    #[test]
    fn style_check_detects_fillers_repetitions_long_sentence_and_starts() {
        let fillers: Vec<String> = vec!["eigentlich".to_string(), "halt".to_string()];
        let src = "Morgen gehen wir eigentlich in den Garten. Morgen bleiben wir halt im Garten.";
        let opts = StyleOptions {
            repeat_window_words: 20,
            max_sentence_words: 6,
            ..StyleOptions::default()
        };
        let issues = analyze_style(src, &fillers, &opts);
        assert!(issues.iter().any(|i| i.kind == "filler" && i.word == "eigentlich"));
        assert!(issues.iter().any(|i| i.kind == "repetition" && i.word == "Garten"));
        assert!(issues.iter().any(|i| i.kind == "long_sentence"));
        assert!(issues.iter().any(|i| i.kind == "sentence_start" && i.word == "Morgen"));
    }
}
