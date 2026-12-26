use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::prosa_lexer::prose_spans;

/// Quelle eines Kommahinweises — vorbereitet für spätere KI-Regeln (`text_core`, Spec 021).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HintSource {
    RuleBased,
    Ai,
}

/// Einheitliches Datenformat für interaktive Kommavorschläge (UTF-16-Offsets für CodeMirror 6).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommaHint {
    pub id: String,
    pub start: usize,
    pub end: usize,
    pub line: usize,
    pub rule_id: String,
    pub message: String,
    pub suggestion: String,
    pub context_before: String,
    pub context_after: String,
    pub source: HintSource,
}

const SUBORDINATE_CONJS: &[&str] = &[
    "weil", "obwohl", "obgleich", "dass", "damit", "während", "nachdem", "bevor", "sobald",
    "falls", "indem", "sofern",
];

const INFINITIVE_MARKERS: &[&str] = &["um", "ohne", "statt", "anstatt", "außer", "als"];

const ADVERSATIVE_MID: &[&str] = &["aber", "jedoch", "allerdings", "doch"];

const SPEECH_VERBS: &[&str] = &[
    "sagte", "fragte", "rief", "flüsterte", "antwortete", "erwiderte", "meinte", "murmelte",
    "erklärte", "bemerkte", "fügte", "lachte", "seufzte", "nickte", "schüttelte", "entgegnete",
    "wandte", "ergänzte", "betonte", "versicherte", "schrie", "hauchte", "grummelte", "brummte",
    "sprach",
];

const SENTENCE_INTROS: &[&str] = &[
    "ja", "nein", "ach", "übrigens", "nun", "tja", "oh", "hallo", "bitte", "danke",
];

const NO_COMMA_BEFORE_SUBORD: &[&str] = &[
    "und", "oder", "sowie", "bzw", "sondern", "aber", "als", "wie", "je", "um", "so", "nur",
    "gerade", "selbst", "erst", "auch", "doch",
];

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

struct WordTok {
    word: String,
    lower: String,
    start: usize,
    end: usize,
}

fn is_sentence_break_char(ch: char) -> bool {
    matches!(ch, '.' | '!' | '?' | ';' | ':' | '–' | '—')
}

fn has_punct_between(text: &str, from: usize, to: usize) -> bool {
    if from >= to || to > text.len() {
        return false;
    }
    let slice = &text[from..to];
    slice
        .chars()
        .any(|c| matches!(c, ',' | ';' | ':' | '.' | '!' | '?' | '(' | ')' | '[' | ']' | '–' | '—' | '\n' | '\r' | '"' | '„' | '“' | '”' | '«' | '»' | '›' | '‹'))
}

fn is_url_context(text: &str, pos: usize) -> bool {
    let lo = floor_char(text, pos.saturating_sub(24));
    let before = &text[lo..pos];
    before.contains("://") && !before.ends_with(' ')
}

fn tokenize_words_in_span(text: &str, span_start: usize, span_end: usize) -> Vec<WordTok> {
    let seg = &text[span_start..span_end];
    let mut out = Vec::new();
    let mut it = seg.char_indices().peekable();
    while let Some((rel, ch)) = it.next() {
        if !ch.is_alphabetic() {
            continue;
        }
        let s = span_start + rel;
        let mut e = s + ch.len_utf8();
        while let Some(&(nrel, nch)) = it.peek() {
            if nch.is_alphabetic() {
                e = span_start + nrel + nch.len_utf8();
                it.next();
            } else {
                break;
            }
        }
        let word = text[s..e].to_string();
        out.push(WordTok {
            lower: word.to_lowercase(),
            word,
            start: s,
            end: e,
        });
    }
    out
}

fn is_sentence_start(text: &str, word_start: usize) -> bool {
    let before = text[..word_start].trim_end_matches([' ', '\t']);
    if before.is_empty() {
        return true;
    }
    let last = before.chars().next_back();
    matches!(last, Some('.' | '!' | '?' | '\n' | '\r' | '=' | '-' | '–' | ':' | '„' | '»' | '«' | '“'))
}

fn prev_word_end_is_quote(text: &str, pos: usize) -> bool {
    let before = text[..pos].trim_end_matches([' ', '\t']);
    matches!(before.chars().next_back(), Some('“' | '”' | '«' | '»' | '"'))
}

fn push_hint(
    out: &mut Vec<CommaHint>,
    seen_pos: &mut HashSet<usize>,
    offsets: &OffsetMap,
    text: &str,
    insert_byte: usize,
    rule_id: &str,
    message: String,
    suggestion: String,
) {
    if !seen_pos.insert(insert_byte) {
        return;
    }
    let utf16_pos = offsets.utf16(insert_byte);
    let line = offsets.line_of(insert_byte);
    let ctx_lo = floor_char(text, insert_byte.saturating_sub(22));
    let ctx_hi = ceil_char(text, insert_byte.saturating_add(24));
    out.push(CommaHint {
        id: format!("{rule_id}:{utf16_pos}"),
        start: utf16_pos,
        end: utf16_pos,
        line,
        rule_id: rule_id.to_string(),
        message,
        suggestion,
        context_before: text[ctx_lo..insert_byte].replace(['\r', '\n'], " "),
        context_after: text[insert_byte..ctx_hi].replace(['\r', '\n'], " "),
        source: HintSource::RuleBased,
    });
}

/// Konservative 80/20-Kommavorschläge auf reinem Fließtext (`prosa_lexer::prose_spans`).
/// KI-Regeln docken später in Spec 021 über `HintSource::Ai` an dasselbe `CommaHint`-Format an.
pub fn analyze_commas(text: &str) -> Vec<CommaHint> {
    let offsets = OffsetMap::new(text);
    let mut hints = Vec::new();
    let mut seen_pos = HashSet::new();

    let subord_set: HashSet<&str> = SUBORDINATE_CONJS.iter().copied().collect();
    let inf_set: HashSet<&str> = INFINITIVE_MARKERS.iter().copied().collect();
    let adv_mid_set: HashSet<&str> = ADVERSATIVE_MID.iter().copied().collect();
    let speech_set: HashSet<&str> = SPEECH_VERBS.iter().copied().collect();
    let intro_set: HashSet<&str> = SENTENCE_INTROS.iter().copied().collect();
    let block_prev_set: HashSet<&str> = NO_COMMA_BEFORE_SUBORD.iter().copied().collect();

    for span in prose_spans(text) {
        let words = tokenize_words_in_span(text, span.start, span.end);

        for (i, tok) in words.iter().enumerate() {
            if is_url_context(text, tok.start) {
                continue;
            }

            // 1. Wörtliche Rede & Begleitsatz: „…“ sagte er -> „…“, sagte er
            if speech_set.contains(tok.lower.as_str()) && prev_word_end_is_quote(text, tok.start) {
                let before_trimmed = text[..tok.start].trim_end_matches([' ', '\t']);
                let quote_end = before_trimmed.len();
                let before_quote = text[..quote_end].chars().nth_back(1);
                // Nach „…?“ oder „…!“ kein Komma vor kleingeschriebenem Begleitsatz (oder doch nach neuer RS; wir schlagen konservativ nur ohne Satzzeichen oder nach Punkt vor)
                if !matches!(before_quote, Some('?' | '!')) {
                    push_hint(
                        &mut hints,
                        &mut seen_pos,
                        &offsets,
                        text,
                        quote_end,
                        "direct_speech_tag",
                        format!("Begleitsatz nach wörtlicher Rede („{}“)", tok.word),
                        ",".to_string(),
                    );
                    continue;
                }
            }

            // 2. Einschübe & Anreden am Satzanfang: Ja ich komme -> Ja, ich komme
            if intro_set.contains(tok.lower.as_str())
                && is_sentence_start(text, tok.start)
                && i + 1 < words.len()
            {
                let next = &words[i + 1];
                let between = &text[tok.end..next.start];
                if between.chars().all(|c| c == ' ' || c == '\t')
                    && !matches!(next.lower.as_str(), "und" | "oder" | "aber")
                {
                    push_hint(
                        &mut hints,
                        &mut seen_pos,
                        &offsets,
                        text,
                        tok.end,
                        "sentence_intro",
                        format!("Komma nach Satzanfangs-Einschub „{}“", tok.word),
                        ",".to_string(),
                    );
                    continue;
                }
            }

            // 3. Einleitende Nebensatz-Konjunktionen
            if subord_set.contains(tok.lower.as_str())
                && i > 0
                && !is_sentence_start(text, tok.start)
            {
                let prev = &words[i - 1];
                if !has_punct_between(text, prev.end, tok.start)
                    && !block_prev_set.contains(prev.lower.as_str())
                    && !(tok.lower == "dass" && prev.lower == "so")
                {
                    push_hint(
                        &mut hints,
                        &mut seen_pos,
                        &offsets,
                        text,
                        prev.end,
                        "subordinate_conj",
                        format!("Nebensatz mit „{}“", tok.word),
                        ",".to_string(),
                    );
                    continue;
                }
            }

            // 4. Infinitivgruppen mit Signalwort (um/ohne/statt/anstatt/außer/als ... zu)
            if inf_set.contains(tok.lower.as_str())
                && i > 0
                && !is_sentence_start(text, tok.start)
            {
                let prev = &words[i - 1];
                if !has_punct_between(text, prev.end, tok.start)
                    && !matches!(prev.lower.as_str(), "und" | "oder" | "als" | "wie")
                {
                    let mut found_zu = false;
                    let limit = (i + 10).min(words.len());
                    for w in &words[i + 1..limit] {
                        let gap = &text[tok.end..w.start];
                        if gap.chars().any(is_sentence_break_char) || gap.contains('\n') {
                            break;
                        }
                        if w.lower == "zu" {
                            found_zu = true;
                            break;
                        }
                    }
                    if found_zu {
                        push_hint(
                            &mut hints,
                            &mut seen_pos,
                            &offsets,
                            text,
                            prev.end,
                            "infinitive_zu",
                            format!("Infinitivgruppe mit „{} … zu“", tok.word),
                            ",".to_string(),
                        );
                        continue;
                    }
                }
            }

            // 5. Entgegensetzende Konjunktionen: sondern / aber / jedoch / allerdings / doch
            if (tok.lower == "sondern" || adv_mid_set.contains(tok.lower.as_str()))
                && i > 0
                && !is_sentence_start(text, tok.start)
            {
                let prev = &words[i - 1];
                if has_punct_between(text, prev.end, tok.start) {
                    continue;
                }
                if tok.lower == "sondern" {
                    push_hint(
                        &mut hints,
                        &mut seen_pos,
                        &offsets,
                        text,
                        prev.end,
                        "adversative_conj",
                        "Komma vor „sondern“".to_string(),
                        ",".to_string(),
                    );
                } else {
                    // Konservativ: nur bei klarem Hauptsatz davor (≥3 Wörter ohne Satzgrenze) und danach (≥2 Wörter)
                    let mut clause_before = 0usize;
                    let mut idx = i;
                    while idx > 0 {
                        let p = &words[idx - 1];
                        let cur = &words[idx];
                        if has_punct_between(text, p.end, cur.start) {
                            break;
                        }
                        clause_before += 1;
                        idx -= 1;
                    }
                    let enough_after = i + 2 < words.len()
                        && !has_punct_between(text, tok.end, words[i + 1].start);
                    if clause_before >= 3
                        && enough_after
                        && !matches!(prev.lower.as_str(), "und" | "oder" | "aber" | "ja" | "nein" | "nun")
                    {
                        push_hint(
                            &mut hints,
                            &mut seen_pos,
                            &offsets,
                            text,
                            prev.end,
                            "adversative_conj",
                            format!("Entgegensetzung mit „{}“ prüfen", tok.word),
                            ",".to_string(),
                        );
                    }
                }
            }
        }
    }

    hints.sort_by_key(|h| h.start);
    hints
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_all_five_conservative_rules() {
        let src = "\
Er blieb zu Hause weil es regnete.
Sie ging früh um pünktlich zu erscheinen.
Das ist kein Zufall sondern Absicht.
„Hallo“ sagte er leise.
Ja wir kommen gleich.";
        let hints = analyze_commas(src);
        let rules: Vec<&str> = hints.iter().map(|h| h.rule_id.as_str()).collect();
        assert!(rules.contains(&"subordinate_conj"), "rules={rules:?}");
        assert!(rules.contains(&"infinitive_zu"), "rules={rules:?}");
        assert!(rules.contains(&"adversative_conj"), "rules={rules:?}");
        assert!(rules.contains(&"direct_speech_tag"), "rules={rules:?}");
        assert!(rules.contains(&"sentence_intro"), "rules={rules:?}");
        assert!(hints.iter().all(|h| h.source == HintSource::RuleBased));
    }

    #[test]
    fn skips_typst_calls_and_existing_commas() {
        let src = r#"Er blieb, weil es regnete.
#bild("pfad/weil es regnet.png", breite: 50%)
`er ging weil code` // Kommentar weil Test
"#;
        let hints = analyze_commas(src);
        assert!(hints.is_empty(), "Expected no hints, got {hints:?}");
    }

    #[test]
    fn utf16_offsets_handle_umlauts() {
        let src = "Übung macht Spaß weil man lernt.";
        let hints = analyze_commas(src);
        assert_eq!(hints.len(), 1);
        let h = &hints[0];
        let u16s: Vec<u16> = src.encode_utf16().collect();
        let before = String::from_utf16(&u16s[..h.start]).unwrap();
        assert!(before.ends_with("Spaß"), "before={before:?}");
    }
}
