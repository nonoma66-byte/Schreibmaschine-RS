//! T2: Begriffs-, Orts- & Namen-Radar (GLiNER INT8 ONNX + 0-MB-Heuristik-Fallback).
//!
//! Übergibt Funde als `.taxo`-Zettelentwürfe passend zur aktiven `.profile.toml` (Spec 014)
//! oder direkt in `woerterbuch.txt`.

use std::collections::HashSet;

use ort::value::Tensor;
use regex::Regex;
use serde::{Deserialize, Serialize};
use sm_core::taxo::{slugify_taxo_id, TaxoDraft, TaxoProfile};

use crate::mask::{mask_prosa_typst_length_preserving, OffsetIndex};
use crate::runtime::LoadedOnnxModel;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EntityHit {
    pub from_utf16: usize,
    pub to_utf16: usize,
    pub line: usize,
    pub text: String,
    pub label: String,
    pub score: f64,
    pub context: String,
    pub in_taxo: bool,
    pub in_vocab: bool,
    pub source: String, // "onnx" | "heuristic"
}

#[derive(Debug, Clone)]
struct WordSpan {
    word: String,
    start_char: usize,
    end_char: usize,
}

fn split_words_with_offsets(masked_text: &str) -> Vec<Vec<WordSpan>> {
    let chars: Vec<char> = masked_text.chars().collect();
    let n = chars.len();
    let mut paragraphs = Vec::new();
    let mut current = Vec::new();
    let mut i = 0usize;

    while i < n {
        let ch = chars[i];
        if ch == '\0' {
            if !current.is_empty() {
                paragraphs.push(std::mem::take(&mut current));
            }
            while i < n && chars[i] == '\0' {
                i += 1;
            }
            continue;
        }
        if ch == '\n' {
            if i + 1 < n && chars[i + 1] == '\n' && !current.is_empty() {
                paragraphs.push(std::mem::take(&mut current));
            }
            i += 1;
            continue;
        }
        if ch.is_whitespace() {
            i += 1;
            continue;
        }
        if ch.is_alphanumeric() {
            let start = i;
            while i < n
                && (chars[i].is_alphanumeric()
                    || ((chars[i] == '-' || chars[i] == '\'' || chars[i] == '’')
                        && i + 1 < n
                        && chars[i + 1].is_alphanumeric()))
            {
                i += 1;
            }
            current.push(WordSpan {
                word: chars[start..i].iter().collect(),
                start_char: start,
                end_char: i,
            });
        } else {
            let start = i;
            i += 1;
            current.push(WordSpan {
                word: chars[start..i].iter().collect(),
                start_char: start,
                end_char: i,
            });
        }
    }
    if !current.is_empty() {
        paragraphs.push(current);
    }
    paragraphs
}

fn sigmoid(x: f32) -> f64 {
    1.0 / (1.0 + (-(x as f64)).exp())
}

fn deduplicate_hits(mut hits: Vec<EntityHit>) -> Vec<EntityHit> {
    hits.sort_by(|a, b| {
        b.score
            .partial_cmp(&a.score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| (b.to_utf16 - b.from_utf16).cmp(&(a.to_utf16 - a.from_utf16)))
    });
    let mut kept: Vec<EntityHit> = Vec::new();
    for hit in hits {
        let overlaps = kept
            .iter()
            .any(|k| hit.from_utf16 < k.to_utf16 && hit.to_utf16 > k.from_utf16);
        if !overlaps {
            kept.push(hit);
        }
    }
    kept.sort_by_key(|h| (h.from_utf16, h.to_utf16));
    kept
}

fn run_gliner_chunk(
    model: &mut LoadedOnnxModel,
    words: &[WordSpan],
    labels: &[String],
    threshold: f64,
    src: &str,
    offsets: &OffsetIndex,
    known_taxo: &HashSet<String>,
    known_vocab: &HashSet<String>,
) -> Result<Vec<EntityHit>, String> {
    if words.is_empty() || labels.is_empty() {
        return Ok(Vec::new());
    }

    let max_width = model.gliner_max_width.clamp(1, 16);
    let cls_id = model
        .tokenizer
        .token_to_id("[CLS]")
        .or_else(|| model.tokenizer.token_to_id("<s>"))
        .unwrap_or(1) as i64;
    let sep_id = model
        .tokenizer
        .token_to_id("[SEP]")
        .or_else(|| model.tokenizer.token_to_id("</s>"))
        .unwrap_or(2) as i64;
    let ent_id = model.tokenizer.token_to_id("<<ENT>>").unwrap_or(250103) as i64;
    let gliner_sep_id = model.tokenizer.token_to_id("<<SEP>>").unwrap_or(250104) as i64;

    let mut input_ids: Vec<i64> = Vec::with_capacity(words.len() * 2 + labels.len() * 4 + 8);
    let mut words_mask: Vec<i64> = Vec::with_capacity(words.len() * 2 + labels.len() * 4 + 8);

    input_ids.push(cls_id);
    words_mask.push(0);

    for label in labels {
        input_ids.push(ent_id);
        words_mask.push(0);
        let enc = model
            .tokenizer
            .encode(label.as_str(), false)
            .map_err(|e| format!("GLiNER Label-Tokenizer-Fehler: {e}"))?;
        for &id in enc.get_ids() {
            input_ids.push(id as i64);
            words_mask.push(0);
        }
    }
    input_ids.push(gliner_sep_id);
    words_mask.push(0);

    let max_seq_tokens = 382usize;
    let mut actual_word_count = 0usize;
    for (w_idx, w) in words.iter().enumerate() {
        let enc = model
            .tokenizer
            .encode(w.word.as_str(), false)
            .map_err(|e| format!("GLiNER Wort-Tokenizer-Fehler: {e}"))?;
        let ids = enc.get_ids();
        if ids.is_empty() {
            continue;
        }
        if input_ids.len() + ids.len() >= max_seq_tokens {
            break;
        }
        actual_word_count += 1;
        for (sub_i, &id) in ids.iter().enumerate() {
            input_ids.push(id as i64);
            words_mask.push(if sub_i == 0 { (w_idx + 1) as i64 } else { 0 });
        }
    }
    if actual_word_count == 0 {
        return Ok(Vec::new());
    }

    input_ids.push(sep_id);
    words_mask.push(0);

    let seq_len = input_ids.len();
    let attention_mask: Vec<i64> = vec![1i64; seq_len];
    let text_lengths: Vec<i64> = vec![actual_word_count as i64];

    let num_spans = actual_word_count * max_width;
    let mut span_idx: Vec<i64> = Vec::with_capacity(num_spans * 2);
    let mut span_mask: Vec<bool> = Vec::with_capacity(num_spans);
    for s in 0..actual_word_count {
        for w in 0..max_width {
            let e = s + w;
            if e < actual_word_count {
                span_idx.push(s as i64);
                span_idx.push(e as i64);
                span_mask.push(true);
            } else {
                span_idx.push(0);
                span_idx.push(0);
                span_mask.push(false);
            }
        }
    }

    let t_input_ids = Tensor::from_array(([1usize, seq_len], input_ids))
        .map_err(|e| format!("GLiNER Tensor input_ids: {e}"))?;
    let t_attn_mask = Tensor::from_array(([1usize, seq_len], attention_mask))
        .map_err(|e| format!("GLiNER Tensor attention_mask: {e}"))?;
    let t_words_mask = Tensor::from_array(([1usize, seq_len], words_mask))
        .map_err(|e| format!("GLiNER Tensor words_mask: {e}"))?;
    let t_text_lengths = Tensor::from_array(([1usize, 1usize], text_lengths))
        .map_err(|e| format!("GLiNER Tensor text_lengths: {e}"))?;
    let t_span_idx = Tensor::from_array(([1usize, num_spans, 2usize], span_idx))
        .map_err(|e| format!("GLiNER Tensor span_idx: {e}"))?;
    let t_span_mask = Tensor::from_array(([1usize, num_spans], span_mask))
        .map_err(|e| format!("GLiNER Tensor span_mask: {e}"))?;

    let outputs = model
        .session
        .run(ort::inputs![
            "input_ids" => t_input_ids,
            "attention_mask" => t_attn_mask,
            "words_mask" => t_words_mask,
            "text_lengths" => t_text_lengths,
            "span_idx" => t_span_idx,
            "span_mask" => t_span_mask
        ])
        .map_err(|e| format!("GLiNER ONNX Inferenz-Fehler: {e}"))?;

    let (shape, data) = outputs[0]
        .try_extract_tensor::<f32>()
        .map_err(|e| format!("GLiNER Output-Extraktion fehlgeschlagen: {e}"))?;

    let num_classes = labels.len();
    let expected_elems = num_spans * num_classes;
    if data.len() < expected_elems || !(shape.len() == 3 || shape.len() == 4) {
        return Err(format!("Unerwartete GLiNER Output-Form: {:?}", shape));
    }

    let mut raw_hits = Vec::new();
    for s in 0..actual_word_count {
        for w in 0..max_width {
            let e = s + w;
            if e >= actual_word_count {
                continue;
            }
            let base = (s * max_width + w) * num_classes;
            let mut best_c = 0usize;
            let mut best_score = 0.0f64;
            for c in 0..num_classes {
                let prob = sigmoid(data[base + c]);
                if prob > best_score {
                    best_score = prob;
                    best_c = c;
                }
            }
            if best_score >= threshold {
                let sc = words[s].start_char;
                let ec = words[e].end_char;
                let raw_txt = offsets.slice_chars(src, sc, ec);
                let lead = raw_txt.chars().take_while(|c| !c.is_alphanumeric()).count();
                let trail = raw_txt
                    .chars()
                    .rev()
                    .take_while(|c| !c.is_alphanumeric())
                    .count();
                let adj_s = sc + lead;
                let adj_e = ec.saturating_sub(trail);
                if adj_e <= adj_s {
                    continue;
                }
                let final_txt = offsets.slice_chars(src, adj_s, adj_e).trim().to_string();
                if final_txt.chars().count() < 2 {
                    continue;
                }
                let low = final_txt.to_lowercase();
                raw_hits.push(EntityHit {
                    from_utf16: offsets.char_to_utf16(adj_s),
                    to_utf16: offsets.char_to_utf16(adj_e),
                    line: offsets.line_of_char(adj_s),
                    in_taxo: known_taxo.contains(&low),
                    in_vocab: known_vocab.contains(&low),
                    text: final_txt,
                    label: labels[best_c].clone(),
                    score: (best_score * 1000.0).round() / 1000.0,
                    context: offsets.context_snippet(src, adj_s, adj_e, 26),
                    source: "onnx".to_string(),
                });
            }
        }
    }

    Ok(raw_hits)
}

/// Zero-Shot-NER (T2) über GLiNER INT8 ONNX auf T0-maskiertem Prosa-Typst.
pub fn extract_ner_entities(
    model: &mut LoadedOnnxModel,
    src: &str,
    labels: &[String],
    threshold: f64,
    known_taxo_terms: &[String],
    known_vocab_terms: &[String],
) -> Result<Vec<EntityHit>, String> {
    let clean_labels: Vec<String> = labels
        .iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    if clean_labels.is_empty() || src.trim().is_empty() {
        return Ok(Vec::new());
    }

    let masked = mask_prosa_typst_length_preserving(src);
    let offsets = OffsetIndex::new(src);
    let known_taxo: HashSet<String> = known_taxo_terms.iter().map(|s| s.to_lowercase()).collect();
    let known_vocab: HashSet<String> = known_vocab_terms.iter().map(|s| s.to_lowercase()).collect();
    let paragraphs = split_words_with_offsets(&masked);

    const MAX_CHUNK_WORDS: usize = 140;
    const OVERLAP_WORDS: usize = 20;

    let mut all_hits = Vec::new();
    for para in &paragraphs {
        if para.len() <= MAX_CHUNK_WORDS {
            all_hits.extend(run_gliner_chunk(
                model,
                para,
                &clean_labels,
                threshold,
                src,
                &offsets,
                &known_taxo,
                &known_vocab,
            )?);
        } else {
            let step = MAX_CHUNK_WORDS - OVERLAP_WORDS;
            let mut offset = 0usize;
            while offset < para.len() {
                let end = (offset + MAX_CHUNK_WORDS).min(para.len());
                all_hits.extend(run_gliner_chunk(
                    model,
                    &para[offset..end],
                    &clean_labels,
                    threshold,
                    src,
                    &offsets,
                    &known_taxo,
                    &known_vocab,
                )?);
                if end == para.len() {
                    break;
                }
                offset += step;
            }
        }
    }

    Ok(deduplicate_hits(all_hits))
}

/// 0-MB-Heuristik-Fallback für T2 (Personen, Orte, Institutionen), solange GLiNER nicht geladen ist.
pub fn extract_entities_heuristic(
    src: &str,
    known_taxo_terms: &[String],
    known_vocab_terms: &[String],
) -> Vec<EntityHit> {
    if src.trim().is_empty() {
        return Vec::new();
    }
    let masked = mask_prosa_typst_length_preserving(src);
    let offsets = OffsetIndex::new(src);
    let known_taxo: HashSet<String> = known_taxo_terms.iter().map(|s| s.to_lowercase()).collect();
    let known_vocab: HashSet<String> = known_vocab_terms.iter().map(|s| s.to_lowercase()).collect();

    let patterns: &[(&str, &str, f64)] = &[
        // Institutionen mit typischem Kernwort
        (
            r"\b(?:Universität|Stadtarchiv|Institut|Akademie|Museum|Bibliothek|Ministerium|Rat|Kloster|Schloss|Kirche)\s+(?:(?:von|zu|der|des|für)\s+)?[A-ZÄÖÜ][a-zäöüßA-ZÄÖÜ-]+(?:\s+[A-ZÄÖÜ][a-zäöüß-]+)?\b",
            "Institution",
            0.76,
        ),
        // Orte mit Präpositionen
        (
            r"\b(?:in|nach|aus|von|bei|zu)\s+([A-ZÄÖÜ][a-zäöüß]{2,}(?:-[A-ZÄÖÜ][a-zäöüß]+)?)\b",
            "Ort",
            0.62,
        ),
        // Mehrwortige Eigennamen (z. B. Friedrich Schiller, Johann Wolfgang von Goethe)
        (
            r"\b([A-ZÄÖÜ][a-zäöüß]{2,}(?:\s+(?:von|van|de|der|zu))?\s+[A-ZÄÖÜ][a-zäöüß]{2,})\b",
            "Person",
            0.68,
        ),
    ];

    let stop_single: HashSet<&str> = [
        "der", "die", "das", "ein", "eine", "dem", "den", "des", "diesem", "dieser", "dieses",
        "seinem", "seiner", "ihrem", "ihrer", "unserem", "unserer", "jahr", "jahre", "jahren",
        "zeit", "zeiten", "tag", "tage", "nacht", "morgen", "abend", "sommer", "winter", "herbst",
        "frühjahr", "haus", "hause", "stadt", "land", "kirche", "weg", "ende", "anfang", "mitte",
        "kapitel", "abschnitt", "seite", "bild", "tabelle", "quelle", "text", "werk", "frage",
        "folge", "fall", "blick", "art", "weise", "teil", "satz", "wort", "ordnung", "geschichte",
    ]
    .into_iter()
    .collect();

    let mut raw = Vec::new();
    for (pat, label, score) in patterns {
        let re = Regex::new(pat).unwrap();
        for caps in re.captures_iter(&masked) {
            let m = caps.get(1).or_else(|| caps.get(0)).unwrap();
            let text_slice = m.as_str();
            if text_slice.contains('\0') || text_slice.contains('\n') {
                continue;
            }
            let lower = text_slice.to_lowercase();
            if !text_slice.contains(' ') && stop_single.contains(lower.as_str()) {
                continue;
            }
            let s_char = masked[..m.start()].chars().count();
            let e_char = s_char + text_slice.chars().count();
            let orig = offsets.slice_chars(src, s_char, e_char).trim().to_string();
            if orig.chars().count() < 3 {
                continue;
            }
            // Keine offensichtlichen Satzanfänge wie "Der König" als Person melden
            if *label == "Person" {
                let first = orig.split_whitespace().next().unwrap_or("").to_lowercase();
                if matches!(
                    first.as_str(),
                    "der" | "die" | "das" | "ein" | "eine" | "im" | "in" | "am" | "an" | "auf" | "aus" | "bei" | "nach" | "vor" | "zu" | "über" | "unter" | "mit" | "für" | "und" | "oder" | "aber" | "als" | "wie"
                ) {
                    continue;
                }
            }
            let low = orig.to_lowercase();
            raw.push(EntityHit {
                from_utf16: offsets.char_to_utf16(s_char),
                to_utf16: offsets.char_to_utf16(e_char),
                line: offsets.line_of_char(s_char),
                in_taxo: known_taxo.contains(&low),
                in_vocab: known_vocab.contains(&low),
                text: orig,
                label: (*label).to_string(),
                score: *score,
                context: offsets.context_snippet(src, s_char, e_char, 26),
                source: "heuristic".to_string(),
            });
        }
    }

    deduplicate_hits(raw)
}

/// Bildet ein T2-Etikett auf eine erlaubte Kategorie des aktiven TaxoLang-Profils ab.
fn map_label_to_taxo_category(label: &str, profile: Option<&TaxoProfile>) -> String {
    let low = label.trim().to_lowercase();
    let preferred: &[&str] = if low.contains("person") || low.contains("figur") || low.contains("ansprech") {
        &["figur", "person", "autor"]
    } else if low.contains("ort") || low.contains("stadt") || low.contains("region") {
        &["ort"]
    } else if low.contains("ereignis") || low.contains("frist") || low.contains("zeit") {
        &["ereignis"]
    } else if low.contains("autor") {
        &["autor", "figur"]
    } else if low.contains("zutat") {
        &["zutat"]
    } else {
        &["begriff", "notiz"]
    };

    if let Some(prof) = profile {
        for cand in preferred {
            if let Some(found) = prof.categories.iter().find(|c| c.eq_ignore_ascii_case(cand)) {
                return found.clone();
            }
        }
        if let Some(first) = prof.categories.first() {
            return first.clone();
        }
    }
    preferred[0].to_string()
}

/// Wandelt einen T2-Fund in einen speicherbaren (aber noch ungespeicherten) `TaxoDraft` um.
pub fn entity_hit_to_taxo_draft(hit: &EntityHit, profile: Option<&TaxoProfile>) -> TaxoDraft {
    let category = map_label_to_taxo_category(&hit.label, profile);
    TaxoDraft {
        suggested_id: slugify_taxo_id(&hit.text),
        title: hit.text.trim().to_string(),
        category,
        tags: vec!["text-core".to_string(), hit.label.to_lowercase()],
        body: format!(
            "Erkannt durch text_core (T2 · {}, Z. {}).\n\nKontext: {}",
            hit.label, hit.line, hit.context
        ),
        source_hint: format!("T2 {} (Z. {})", hit.label, hit.line),
        ..Default::default()
    }
}
