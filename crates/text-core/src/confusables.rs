//! T4: Verwechslungs-Radar (`distilbert-base-german-cased` INT8 ONNX Fill-Mask).
//!
//! Prüft klassische deutsche Stolperpaare im Satzkontext:
//! das/dass, seid/seit, wieder/wider, viel/fiel, den/denn, wen/wenn,
//! in/ihn, im/ihm, tod/tot, waise/weise/weiße, lehre/leere.

use std::collections::HashMap;

use ort::value::Tensor;
use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::mask::{mask_prosa_typst_length_preserving, OffsetIndex};
use crate::runtime::LoadedOnnxModel;

pub const CONFUSABLE_GROUPS: &[&[&str]] = &[
    &["das", "dass"],
    &["seid", "seit"],
    &["wieder", "wider"],
    &["viel", "fiel"],
    &["den", "denn"],
    &["wen", "wenn"],
    &["in", "ihn"],
    &["im", "ihm"],
    &["tod", "tot"],
    &["waise", "weise", "weiße"],
    &["lehre", "leere"],
];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConfusableCandidate {
    pub idx: usize,
    pub start_char: usize,
    pub end_char: usize,
    pub original: String,
    pub alternatives: Vec<String>,
    pub sentence_masked: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConfusableHit {
    pub from_utf16: usize,
    pub to_utf16: usize,
    pub line: usize,
    pub original: String,
    pub suggestion: String,
    pub confidence: f64,
    pub margin: f64,
    pub reason: String,
    pub context: String,
}

fn match_case(source: &str, target_lower: &str) -> String {
    if source.chars().count() > 1 && source.chars().all(|c| !c.is_alphabetic() || c.is_uppercase())
    {
        return target_lower.to_uppercase();
    }
    if source.chars().next().is_some_and(|c| c.is_uppercase()) {
        let mut chars = target_lower.chars();
        if let Some(first) = chars.next() {
            return format!("{}{}", first.to_uppercase(), chars.as_str());
        }
    }
    target_lower.to_string()
}

fn lookup_alternatives(word_lower: &str) -> Option<Vec<&'static str>> {
    for grp in CONFUSABLE_GROUPS {
        if grp.iter().any(|&w| w == word_lower) {
            return Some(grp.iter().copied().filter(|&w| w != word_lower).collect());
        }
    }
    None
}

fn extract_sentence_window(
    chars: &[char],
    masked_chars: &[char],
    start: usize,
    end: usize,
    radius: usize,
) -> (usize, usize) {
    let n = chars.len().min(masked_chars.len());
    let left_bound = start.saturating_sub(radius);
    let right_bound = (end + radius).min(n);

    let mut left = left_bound;
    let mut i = start;
    while i > left_bound {
        i -= 1;
        let ch = masked_chars[i];
        if ch == '\0' || ch == '\n' {
            left = i + 1;
            break;
        }
        if matches!(ch, '.' | '!' | '?') && i + 1 < start && masked_chars[i + 1].is_whitespace() {
            left = i + 1;
            break;
        }
    }

    let mut right = right_bound;
    for j in end..right_bound {
        let ch = masked_chars[j];
        if ch == '\0' || ch == '\n' {
            right = j;
            break;
        }
        if matches!(ch, '.' | '!' | '?') {
            right = j + 1;
            break;
        }
    }

    (left, right)
}

/// Findet alle Stolperpaar-Kandidaten im T0-maskierten Prosa-Typst und baut `[MASK]`-Satzfenster.
/// Überquert garantiert keine `\0`-Masken.
pub fn find_confusable_candidates(src: &str, masked: &str) -> Vec<ConfusableCandidate> {
    if src.is_empty() || masked.is_empty() {
        return Vec::new();
    }
    let offsets = OffsetIndex::new(src);
    let src_chars: Vec<char> = src.chars().collect();
    let masked_chars: Vec<char> = masked.chars().collect();

    let mut terms: Vec<&str> = CONFUSABLE_GROUPS
        .iter()
        .flat_map(|g| g.iter().copied())
        .collect();
    terms.sort_by_key(|t| std::cmp::Reverse(t.len()));
    let pattern = format!(r"(?i)\b({})\b", terms.join("|"));
    let re = Regex::new(&pattern).unwrap();

    let mut out = Vec::new();
    for m in re.find_iter(masked) {
        let prev_ok = masked[..m.start()]
            .chars()
            .next_back()
            .is_none_or(|c| !(c.is_alphanumeric() || c == '_'));
        let next_ok = masked[m.end()..]
            .chars()
            .next()
            .is_none_or(|c| !(c.is_alphanumeric() || c == '_'));
        if !prev_ok || !next_ok {
            continue;
        }
        let s_char = masked[..m.start()].chars().count();
        let e_char = s_char + m.as_str().chars().count();
        if e_char > src_chars.len() || e_char <= s_char {
            continue;
        }
        let original = offsets.slice_chars(src, s_char, e_char).to_string();
        let lower = original.to_lowercase();
        let Some(alts_lower) = lookup_alternatives(&lower) else {
            continue;
        };
        let alternatives: Vec<String> = alts_lower
            .into_iter()
            .map(|a| match_case(&original, a))
            .collect();

        let (win_l, win_r) = extract_sentence_window(&src_chars, &masked_chars, s_char, e_char, 160);
        let prefix: String = src_chars[win_l..s_char].iter().collect();
        let suffix: String = src_chars[e_char..win_r].iter().collect();
        let sentence_masked = format!("{prefix}[MASK]{suffix}").trim().to_string();
        if sentence_masked.chars().count() < 12 {
            continue;
        }

        out.push(ConfusableCandidate {
            idx: out.len(),
            start_char: s_char,
            end_char: e_char,
            original,
            alternatives,
            sentence_masked,
        });
    }

    out
}

fn softmax_candidates(logits: &[f32], candidates: &[(String, usize)]) -> Vec<(String, f64)> {
    if candidates.is_empty() {
        return Vec::new();
    }
    let max_val = candidates
        .iter()
        .map(|(_, id)| logits[*id])
        .fold(f32::NEG_INFINITY, f32::max);
    let exps: Vec<f64> = candidates
        .iter()
        .map(|(_, id)| ((logits[*id] - max_val) as f64).exp())
        .collect();
    let sum: f64 = exps.iter().sum();
    candidates
        .iter()
        .zip(exps)
        .map(|((w, _), e)| {
            let p = if sum > 0.0 { e / sum } else { 0.0 };
            (w.clone(), (p * 10000.0).round() / 10000.0)
        })
        .collect()
}

fn resolve_single_token_id(model: &LoadedOnnxModel, word: &str) -> Option<usize> {
    if let Some(id) = model.tokenizer.token_to_id(word) {
        return Some(id as usize);
    }
    let lower = word.to_lowercase();
    if lower != word {
        if let Some(id) = model.tokenizer.token_to_id(&lower) {
            return Some(id as usize);
        }
    }
    None
}

/// Führt die Fill-Mask-Prüfung (T4) für alle gefundenen Stolperpaare im Prosa-Typst-Text aus.
pub fn check_confusables(
    model: &mut LoadedOnnxModel,
    src: &str,
    min_confidence: f64,
    min_margin: f64,
) -> Result<Vec<ConfusableHit>, String> {
    let masked = mask_prosa_typst_length_preserving(src);
    let candidates = find_confusable_candidates(src, &masked);
    if candidates.is_empty() {
        return Ok(Vec::new());
    }
    let mask_id = model
        .mask_token_id
        .ok_or_else(|| "Modell-Tokenizer enthält kein [MASK]-Token (T4).".to_string())?;
    let offsets = OffsetIndex::new(src);

    let mut hits = Vec::new();
    for item in &candidates {
        let mut candidate_ids: Vec<(String, usize)> = Vec::new();
        let Some(orig_tid) = resolve_single_token_id(model, &item.original) else {
            continue;
        };
        candidate_ids.push((item.original.clone(), orig_tid));
        for alt in &item.alternatives {
            if let Some(alt_id) = resolve_single_token_id(model, alt) {
                if !candidate_ids.iter().any(|(w, _)| w == alt) {
                    candidate_ids.push((alt.clone(), alt_id));
                }
            }
        }
        if candidate_ids.len() < 2 {
            continue;
        }

        let encoding = model
            .tokenizer
            .encode(item.sentence_masked.as_str(), true)
            .map_err(|e| format!("Tokenizer-Fehler (T4): {e}"))?;

        let raw_ids = encoding.get_ids();
        let Some(mask_pos) = raw_ids.iter().position(|&id| id == mask_id) else {
            continue;
        };

        let seq_len = raw_ids.len();
        let (slice_start, slice_end, local_mask_pos) = if seq_len <= 510 {
            (0, seq_len, mask_pos)
        } else {
            let s = mask_pos.saturating_sub(250);
            let e = (s + 500).min(seq_len);
            (s, e, mask_pos - s)
        };

        let ids: Vec<i64> = raw_ids[slice_start..slice_end]
            .iter()
            .map(|&id| id as i64)
            .collect();
        let attn: Vec<i64> = encoding.get_attention_mask()[slice_start..slice_end]
            .iter()
            .map(|&m| m as i64)
            .collect();
        let eff_len = ids.len();

        let input_ids_tensor = Tensor::from_array(([1usize, eff_len], ids))
            .map_err(|e| format!("Tensor-Fehler input_ids (T4): {e}"))?;
        let mask_tensor = Tensor::from_array(([1usize, eff_len], attn))
            .map_err(|e| format!("Tensor-Fehler attention_mask (T4): {e}"))?;

        let outputs = model
            .session
            .run(ort::inputs![
                "input_ids" => input_ids_tensor,
                "attention_mask" => mask_tensor
            ])
            .map_err(|e| format!("ONNX Inferenz-Fehler (T4): {e}"))?;

        let (shape, data) = outputs[0]
            .try_extract_tensor::<f32>()
            .map_err(|e| format!("ONNX Output-Extraktion fehlgeschlagen (T4): {e}"))?;

        if shape.len() != 3 || (shape[1] as usize) <= local_mask_pos {
            return Err(format!("Unerwartete Output-Form (T4): {:?}", shape));
        }
        let vocab_size = shape[2] as usize;
        if candidate_ids.iter().any(|(_, tid)| *tid >= vocab_size) {
            continue;
        }

        let base = local_mask_pos * vocab_size;
        let mask_logits = &data[base..base + vocab_size];
        let mut probs = softmax_candidates(mask_logits, &candidate_ids);
        probs.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

        let (best_word, best_prob) = probs[0].clone();
        let orig_prob = probs
            .iter()
            .find(|(w, _)| w == &item.original)
            .map(|(_, p)| *p)
            .unwrap_or(0.0);
        let margin = (best_prob - orig_prob).max(0.0);

        let _score_map: HashMap<String, f64> = probs.into_iter().collect();

        if best_word != item.original && best_prob >= min_confidence && margin >= min_margin {
            hits.push(ConfusableHit {
                from_utf16: offsets.char_to_utf16(item.start_char),
                to_utf16: offsets.char_to_utf16(item.end_char),
                line: offsets.line_of_char(item.start_char),
                original: item.original.clone(),
                suggestion: best_word.clone(),
                confidence: (best_prob * 1000.0).round() / 1000.0,
                margin: (margin * 1000.0).round() / 1000.0,
                reason: format!(
                    "Mögliche Verwechslung: „{}“ → „{best_word}“ ({}%)",
                    item.original,
                    (best_prob * 100.0).round()
                ),
                context: offsets.context_snippet(src, item.start_char, item.end_char, 28),
            });
        }
    }

    Ok(hits)
}
