//! T1: Stummer Komma-Lektor (INT8 ONNX) & strikter Wort-Diff-Filter für Diktat-Glättung.
//!
//! Dockt direkt an `sm_core::CommaHint` mit `HintSource::Ai` (Spec 012) an.
//! Strikte Garantie: Es werden **niemals** Wörter verändert, ausschließlich Satzzeichen.

use ort::value::Tensor;
use regex::Regex;
use serde::{Deserialize, Serialize};
use sm_core::{CommaHint, HintSource};

use crate::mask::{mask_prosa_typst_length_preserving, OffsetIndex};
use crate::runtime::LoadedOnnxModel;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PunctWordPrediction {
    pub word: String,
    pub start: usize,
    pub end: usize,
    pub existing: String,
    pub label: String,
    pub prob: f64,
}

#[derive(Debug, Clone)]
struct WordOccurrence {
    word: String,
    start_char: usize,
    end_char: usize,
    existing_punct: String,
    paragraph_id: usize,
}

fn is_word_char(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '-' || ch == '\'' || ch == '’'
}

fn is_punct_char(ch: char) -> bool {
    matches!(ch, ',' | '.' | '?' | '!' | ':' | ';' | '—' | '–')
}

fn is_punct_block_following(ch: char) -> bool {
    matches!(
        ch,
        ',' | '.' | '!' | '?' | ';' | ':' | '—' | '–' | '(' | ')' | '[' | ']' | '{' | '}' | '„' | '“' | '”' | '»' | '«' | '"' | '\n' | '\r' | '\0'
    )
}

fn word_tokens_only(text: &str) -> Vec<String> {
    let re = Regex::new(r"[A-Za-zÀ-ÖØ-öø-ÿ0-9]+").unwrap();
    re.find_iter(text).map(|m| m.as_str().to_string()).collect()
}

fn extract_word_occurrences(masked_text: &str) -> Vec<WordOccurrence> {
    let chars: Vec<char> = masked_text.chars().collect();
    let n = chars.len();
    let mut out = Vec::new();
    let mut i = 0usize;
    let mut para_id = 0usize;

    while i < n {
        let ch = chars[i];
        if ch == '\0' {
            para_id += 1;
            while i < n && chars[i] == '\0' {
                i += 1;
            }
            continue;
        }
        if ch == '\n' {
            if i + 1 < n && chars[i + 1] == '\n' {
                para_id += 1;
            }
            i += 1;
            continue;
        }
        if is_word_char(ch) {
            let start = i;
            while i < n && is_word_char(chars[i]) {
                i += 1;
            }
            let end = i;
            let raw: String = chars[start..end].iter().collect();
            let lead_trim = raw
                .chars()
                .take_while(|&c| c == '-' || c == '\'' || c == '’')
                .count();
            let trail_trim = raw
                .chars()
                .rev()
                .take_while(|&c| c == '-' || c == '\'' || c == '’')
                .count();
            let w_start = start + lead_trim;
            let w_end = end.saturating_sub(trail_trim);
            if w_end <= w_start {
                continue;
            }
            let mut existing = String::new();
            let mut j = w_end;
            while j < n && is_punct_char(chars[j]) {
                existing.push(chars[j]);
                j += 1;
            }
            out.push(WordOccurrence {
                word: chars[w_start..w_end].iter().collect(),
                start_char: w_start,
                end_char: w_end,
                existing_punct: existing,
                paragraph_id: para_id,
            });
            continue;
        }
        i += 1;
    }
    out
}

fn softmax_max(logits: &[f32]) -> (usize, f64) {
    if logits.is_empty() {
        return (0, 0.0);
    }
    let max_val = logits.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let mut sum = 0.0f64;
    let mut best_idx = 0usize;
    let mut best_exp = 0.0f64;
    for (idx, &v) in logits.iter().enumerate() {
        let e = ((v - max_val) as f64).exp();
        sum += e;
        if e > best_exp {
            best_exp = e;
            best_idx = idx;
        }
    }
    if sum <= 0.0 {
        (0, 0.0)
    } else {
        (best_idx, best_exp / sum)
    }
}

fn run_punct_chunk(
    model: &mut LoadedOnnxModel,
    chunk_words: &[WordOccurrence],
) -> Result<Vec<(String, f64)>, String> {
    if chunk_words.is_empty() {
        return Ok(Vec::new());
    }

    let mut joined = String::new();
    let mut word_byte_spans: Vec<(usize, usize)> = Vec::with_capacity(chunk_words.len());
    for (idx, w) in chunk_words.iter().enumerate() {
        if idx > 0 {
            joined.push(' ');
        }
        let b_start = joined.len();
        joined.push_str(&w.word);
        let b_end = joined.len();
        word_byte_spans.push((b_start, b_end));
    }

    let encoding = model
        .tokenizer
        .encode(joined.as_str(), true)
        .map_err(|e| format!("Tokenizer-Fehler (T1): {e}"))?;

    let ids: Vec<i64> = encoding.get_ids().iter().map(|&id| id as i64).collect();
    let mask: Vec<i64> = encoding
        .get_attention_mask()
        .iter()
        .map(|&m| m as i64)
        .collect();
    let offsets = encoding.get_offsets();
    let special = encoding.get_special_tokens_mask();

    let seq_len = ids.len();
    if seq_len == 0 {
        return Ok(vec![("0".to_string(), 0.0); chunk_words.len()]);
    }

    let input_ids_tensor = Tensor::from_array(([1usize, seq_len], ids))
        .map_err(|e| format!("Tensor-Fehler input_ids (T1): {e}"))?;
    let mask_tensor = Tensor::from_array(([1usize, seq_len], mask))
        .map_err(|e| format!("Tensor-Fehler attention_mask (T1): {e}"))?;

    let outputs = model
        .session
        .run(ort::inputs![
            "input_ids" => input_ids_tensor,
            "attention_mask" => mask_tensor
        ])
        .map_err(|e| format!("ONNX Inferenz-Fehler (T1): {e}"))?;

    let (shape, data) = outputs[0]
        .try_extract_tensor::<f32>()
        .map_err(|e| format!("ONNX Output-Extraktion fehlgeschlagen (T1): {e}"))?;

    if shape.len() != 3 || (shape[1] as usize) < seq_len {
        return Err(format!("Unerwartete Output-Form (T1): {:?}", shape));
    }
    let num_labels = shape[2] as usize;

    let mut last_tok_for_word: Vec<Option<usize>> = vec![None; chunk_words.len()];
    let mut w_cursor = 0usize;
    for tok_idx in 0..seq_len {
        if special.get(tok_idx).copied().unwrap_or(0) != 0 {
            continue;
        }
        let (ts, te) = offsets[tok_idx];
        if te <= ts {
            continue;
        }
        while w_cursor < word_byte_spans.len() && word_byte_spans[w_cursor].1 <= ts {
            w_cursor += 1;
        }
        if w_cursor < word_byte_spans.len() {
            let (ws, we) = word_byte_spans[w_cursor];
            if ts < we && te > ws {
                last_tok_for_word[w_cursor] = Some(tok_idx);
            }
        }
    }

    let mut preds = Vec::with_capacity(chunk_words.len());
    for tok_opt in last_tok_for_word {
        if let Some(tok_idx) = tok_opt {
            let base = tok_idx * num_labels;
            let slice = &data[base..base + num_labels];
            let (best_id, prob) = softmax_max(slice);
            let label = model
                .id2label
                .get(&best_id)
                .cloned()
                .unwrap_or_else(|| match best_id {
                    1 => ".".to_string(),
                    2 => ",".to_string(),
                    3 => "?".to_string(),
                    4 => "-".to_string(),
                    5 => ":".to_string(),
                    _ => "0".to_string(),
                });
            preds.push((label, (prob * 1000.0).round() / 1000.0));
        } else {
            preds.push(("0".to_string(), 0.0));
        }
    }

    Ok(preds)
}

/// Führt die ONNX-Zeichensetzungs-Vorhersage (T1) auf T0-maskiertem Prosa-Typst aus.
pub fn predict_punctuation(
    model: &mut LoadedOnnxModel,
    src: &str,
) -> Result<Vec<PunctWordPrediction>, String> {
    let masked = mask_prosa_typst_length_preserving(src);
    predict_punctuation_on_masked(model, &masked)
}

pub fn predict_punctuation_on_masked(
    model: &mut LoadedOnnxModel,
    masked_text: &str,
) -> Result<Vec<PunctWordPrediction>, String> {
    let words = extract_word_occurrences(masked_text);
    if words.is_empty() {
        return Ok(Vec::new());
    }

    const MAX_CHUNK_WORDS: usize = 160;
    const OVERLAP_WORDS: usize = 24;

    let mut all_preds = Vec::with_capacity(words.len());
    let mut p_start = 0usize;
    while p_start < words.len() {
        let pid = words[p_start].paragraph_id;
        let mut p_end = p_start + 1;
        while p_end < words.len() && words[p_end].paragraph_id == pid {
            p_end += 1;
        }
        let para_slice = &words[p_start..p_end];

        if para_slice.len() <= MAX_CHUNK_WORDS {
            let chunk_preds = run_punct_chunk(model, para_slice)?;
            for (w, (label, prob)) in para_slice.iter().zip(chunk_preds) {
                all_preds.push(PunctWordPrediction {
                    word: w.word.clone(),
                    start: w.start_char,
                    end: w.end_char,
                    existing: w.existing_punct.clone(),
                    label,
                    prob,
                });
            }
        } else {
            let step = MAX_CHUNK_WORDS - OVERLAP_WORDS;
            let mut offset = 0usize;
            let mut emitted_up_to = 0usize;
            while offset < para_slice.len() {
                let end = (offset + MAX_CHUNK_WORDS).min(para_slice.len());
                let chunk = &para_slice[offset..end];
                let chunk_preds = run_punct_chunk(model, chunk)?;

                let keep_from = if offset == 0 {
                    0
                } else {
                    emitted_up_to.saturating_sub(offset)
                };
                let keep_until = if end == para_slice.len() {
                    chunk.len()
                } else {
                    chunk.len().saturating_sub(OVERLAP_WORDS / 2)
                };

                for idx in keep_from..keep_until {
                    let w = &chunk[idx];
                    let (ref label, prob) = chunk_preds[idx];
                    all_preds.push(PunctWordPrediction {
                        word: w.word.clone(),
                        start: w.start_char,
                        end: w.end_char,
                        existing: w.existing_punct.clone(),
                        label: label.clone(),
                        prob,
                    });
                }
                emitted_up_to = offset + keep_until;
                if end == para_slice.len() {
                    break;
                }
                offset += step;
            }
        }

        p_start = p_end;
    }

    Ok(all_preds)
}

/// Strikter Wort-Diff-Filter (Spec 021 T1):
/// Verwandelt T1-Vorhersagen in `sm_core::CommaHint` (`HintSource::Ai`, `quelle: "ki"`).
/// Garantiert 0 Wortänderungen — nur fehlende Kommas und eindeutige Fragezeichen-Ausreißer.
pub fn filter_punctuation_to_comma_hints(
    src: &str,
    predictions: &[PunctWordPrediction],
    min_confidence: f64,
) -> Vec<CommaHint> {
    if src.is_empty() || predictions.is_empty() {
        return Vec::new();
    }
    let offsets = OffsetIndex::new(src);
    let chars: Vec<char> = src.chars().collect();
    let total_chars = chars.len();
    let mut hints = Vec::new();

    for (idx, pred) in predictions.iter().enumerate() {
        if pred.end <= pred.start || pred.end > total_chars {
            continue;
        }
        let actual_word = offsets.slice_chars(src, pred.start, pred.end);
        // Strikter Wort-Abgleich: niemals fremde Positionen oder veränderte Wörter anfassen
        if actual_word != pred.word {
            continue;
        }

        let after_ch = chars.get(pred.end).copied().unwrap_or('\n');
        let next_pred = predictions.get(idx + 1);

        // 1. Fehlendes Komma einfügen
        if pred.label.trim() == "," && pred.existing.trim().is_empty() && pred.prob >= min_confidence {
            if is_punct_block_following(after_ch) {
                continue;
            }
            let Some(next) = next_pred else {
                continue;
            };
            if next.start > total_chars || next.start < pred.end {
                continue;
            }
            let gap = offsets.slice_chars(src, pred.end, next.start);
            if gap.contains('\n') || gap.chars().any(|c| "—–([{\"„»;:!?".contains(c)) {
                continue;
            }
            if matches!(next.word.to_lowercase().as_str(), "und" | "oder" | "sowie")
                && pred.prob < 0.90
            {
                continue;
            }
            let repl_check = format!("{actual_word},");
            if word_tokens_only(actual_word) != word_tokens_only(&repl_check) {
                continue;
            }

            let insert_u16 = offsets.char_to_utf16(pred.end);
            let ctx_lo = pred.end.saturating_sub(22);
            let ctx_hi = (pred.end + 24).min(total_chars);
            hints.push(CommaHint {
                id: format!("ai_comma:{insert_u16}"),
                start: insert_u16,
                end: insert_u16,
                line: offsets.line_of_char(pred.end),
                rule_id: "ai_comma".to_string(),
                message: format!(
                    "KI-Komma nach „{actual_word}“ ({}%)",
                    (pred.prob * 100.0).round()
                ),
                suggestion: ",".to_string(),
                context_before: offsets
                    .slice_chars(src, ctx_lo, pred.end)
                    .replace(['\r', '\n'], " "),
                context_after: offsets
                    .slice_chars(src, pred.end, ctx_hi)
                    .replace(['\r', '\n'], " "),
                source: HintSource::Ai,
            });
            continue;
        }

        // 2. Eindeutiger Fragezeichen-Ausreißer (Punkt -> Fragezeichen bei >= 92 %)
        if pred.label.trim() == "?"
            && pred.existing.trim() == "."
            && pred.prob >= min_confidence.max(0.92)
            && pred.end < total_chars
            && chars[pred.end] == '.'
        {
            let orig_span = offsets.slice_chars(src, pred.start, pred.end + 1);
            let repl_span = format!("{actual_word}?");
            if word_tokens_only(orig_span) != word_tokens_only(&repl_span) {
                continue;
            }
            let from_u16 = offsets.char_to_utf16(pred.end);
            let to_u16 = offsets.char_to_utf16(pred.end + 1);
            let ctx_lo = pred.end.saturating_sub(22);
            let ctx_hi = (pred.end + 24).min(total_chars);
            hints.push(CommaHint {
                id: format!("ai_question:{from_u16}"),
                start: from_u16,
                end: to_u16,
                line: offsets.line_of_char(pred.end),
                rule_id: "ai_question".to_string(),
                message: format!(
                    "KI-Satzzeichen: Fragezeichen statt Punkt ({}%)",
                    (pred.prob * 100.0).round()
                ),
                suggestion: "?".to_string(),
                context_before: offsets
                    .slice_chars(src, ctx_lo, pred.end)
                    .replace(['\r', '\n'], " "),
                context_after: offsets
                    .slice_chars(src, pred.end + 1, ctx_hi)
                    .replace(['\r', '\n'], " "),
                source: HintSource::Ai,
            });
        }
    }

    hints
}

/// Glättet fehlende Kommas/Satzpunkte in einem Parakeet-Rohtranskript (Spec 020).
/// Strikter Wort-Integritäts-Check: verändert garantiert kein einziges Wort.
pub fn reconstruct_punctuated_transcript(
    raw_text: &str,
    predictions: &[PunctWordPrediction],
    min_confidence: f64,
) -> String {
    if raw_text.is_empty() || predictions.is_empty() {
        return raw_text.to_string();
    }
    let offsets = OffsetIndex::new(raw_text);
    let chars: Vec<char> = raw_text.chars().collect();
    let total = chars.len();
    let mut edits: Vec<(usize, &'static str)> = Vec::new();

    for (idx, pred) in predictions.iter().enumerate() {
        if pred.end <= pred.start || pred.end > total || !pred.existing.trim().is_empty() {
            continue;
        }
        if offsets.slice_chars(raw_text, pred.start, pred.end) != pred.word {
            continue;
        }
        let after_ch = chars.get(pred.end).copied().unwrap_or('\n');
        if is_punct_block_following(after_ch) {
            continue;
        }
        let Some(next) = predictions.get(idx + 1) else {
            continue;
        };
        if next.start > total || next.start < pred.end {
            continue;
        }
        let gap = offsets.slice_chars(raw_text, pred.end, next.start);
        if gap.contains('\n') || gap.chars().any(|c| "—–([{\"„»;:!?".contains(c)) {
            continue;
        }
        let label = pred.label.trim();
        if label == "," && pred.prob >= min_confidence {
            if matches!(next.word.to_lowercase().as_str(), "und" | "oder") && pred.prob < 0.88 {
                continue;
            }
            edits.push((offsets.char_to_byte(pred.end), ","));
        } else if matches!(label, "." | "?")
            && pred.prob >= 0.85
            && next.word.chars().next().is_some_and(|c| c.is_uppercase())
        {
            edits.push((
                offsets.char_to_byte(pred.end),
                if label == "?" { "?" } else { "." },
            ));
        }
    }

    if edits.is_empty() {
        return raw_text.to_string();
    }

    let mut out = raw_text.to_string();
    edits.sort_by(|a, b| b.0.cmp(&a.0));
    for (byte_pos, ins) in edits {
        if out.is_char_boundary(byte_pos) {
            out.insert_str(byte_pos, ins);
        }
    }

    // Absoluter Sicherheits-Check: Wortfolge muss 100 % unverändert sein
    if word_tokens_only(raw_text) != word_tokens_only(&out) {
        return raw_text.to_string();
    }
    out
}

/// Kombiniert T1-ONNX-Inferenz und strikten Wort-Diff-Filter für Diktat-Text.
pub fn punctuate_transcript_strict(
    model: &mut LoadedOnnxModel,
    raw_text: &str,
    min_confidence: f64,
) -> Result<String, String> {
    let preds = predict_punctuation_on_masked(model, raw_text)?;
    Ok(reconstruct_punctuated_transcript(
        raw_text,
        &preds,
        min_confidence,
    ))
}
