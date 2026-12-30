//! T5: ProjektGedächtnis, Notiz-Echo (inkl. `@key` aus `literatur.bib`), Doppelungs-Radar
//! und Konsistenz-Check auf Basis von `sm_core::taxo::build_chapter_context` (Spec 014).
//!
//! Funktioniert sofort mit **0 MB** über TF-IDF + 4-Zeichen-n-Gramme und kann optional
//! über `paraphrase-multilingual-MiniLM-L12-v2` (INT8 ONNX) semantisch erweitert werden.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use ort::value::Tensor;
use regex::Regex;
use serde::{Deserialize, Serialize};
use sm_core::bib::{load_bib_entries, DEFAULT_BIB_FILE};
use sm_core::taxo::{build_chapter_context, list_taxo_cards, ChapterContextPacket};

use crate::runtime::LoadedOnnxModel;

const DE_STOPWORDS: &[&str] = &[
    "der", "die", "das", "den", "dem", "des", "ein", "eine", "einer", "eines", "einem", "einen",
    "und", "oder", "aber", "denn", "doch", "sondern", "weil", "dass", "obwohl", "wenn", "als",
    "wie", "nicht", "auch", "noch", "nur", "schon", "sehr", "mehr", "immer", "wieder", "hier",
    "dort", "dann", "nun", "jetzt", "heute", "ist", "sind", "war", "waren", "wird", "werden",
    "wurde", "wurden", "hat", "haben", "hatte", "hatten", "kann", "können", "muss", "müssen",
    "soll", "sollen", "will", "wollen", "mit", "auf", "für", "von", "vom", "aus", "bei", "nach",
    "über", "unter", "vor", "durch", "gegen", "ohne", "zwischen", "während", "zum", "zur", "im",
    "am", "in", "an", "zu", "um", "sich", "ich", "du", "er", "sie", "es", "wir", "ihr", "man",
    "dies", "diese", "dieser", "dieses", "diesem", "diesen", "sein", "seine", "seiner", "ihre",
    "ihrer", "unser", "unsere", "etwa", "also", "etwas", "alles", "alle", "jeder", "jede",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryChunk {
    pub rel_path: String,
    pub abs_path: String,
    pub is_note: bool,
    pub line: usize,
    pub text: String,
    pub cite_keys: Vec<String>,
    #[serde(default)]
    pub embedding: Vec<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NoteEchoHit {
    pub rel_path: String,
    pub abs_path: String,
    pub line: usize,
    pub score: f64,
    pub preview: String,
    pub cite_keys: Vec<String>,
    pub bib_titles: BTreeMap<String, String>,
    pub engine: String, // "lexical" | "onnx_hybrid"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DuplicateHit {
    pub rel_path_a: String,
    pub abs_path_a: String,
    pub line_a: usize,
    pub preview_a: String,
    pub rel_path_b: String,
    pub abs_path_b: String,
    pub line_b: usize,
    pub preview_b: String,
    pub score: f64,
    pub engine: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConsistencyFinding {
    pub card_id: String,
    pub card_title: String,
    pub kind: String, // "year_mismatch" | "info"
    pub message: String,
    pub expected: String,
    pub found: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConsistencyReport {
    pub chapter_context: ChapterContextPacket,
    pub findings: Vec<ConsistencyFinding>,
    pub summary: String,
}

fn word_tokens_lower(text: &str) -> Vec<String> {
    let re = Regex::new(r"[\p{L}\p{N}]{2,}").unwrap();
    re.find_iter(text).map(|m| m.as_str().to_lowercase()).collect()
}

fn lexical_features(text: &str) -> HashMap<String, f64> {
    let stop: HashSet<&str> = DE_STOPWORDS.iter().copied().collect();
    let mut counts: HashMap<String, f64> = HashMap::new();
    for w in word_tokens_lower(text) {
        if w.chars().count() < 3 || stop.contains(w.as_str()) {
            continue;
        }
        *counts.entry(format!("w:{w}")).or_insert(0.0) += 2.0;
        let chars: Vec<char> = w.chars().collect();
        if chars.len() >= 5 {
            for win in chars.windows(4) {
                let ng: String = win.iter().collect();
                *counts.entry(format!("c:{ng}")).or_insert(0.0) += 0.45;
            }
        }
    }
    counts
}

fn build_idf(docs: &[HashMap<String, f64>]) -> HashMap<String, f64> {
    let n = docs.len().max(1) as f64;
    let mut df: HashMap<String, usize> = HashMap::new();
    for d in docs {
        for k in d.keys() {
            *df.entry(k.clone()).or_insert(0) += 1;
        }
    }
    df.into_iter()
        .map(|(k, cnt)| (k, ((n + 1.0) / (cnt as f64 + 1.0)).ln() + 1.0))
        .collect()
}

fn tfidf_vector(feats: &HashMap<String, f64>, idf: &HashMap<String, f64>) -> (HashMap<String, f64>, f64) {
    let mut vec = HashMap::with_capacity(feats.len());
    let mut norm_sq = 0.0f64;
    for (k, &tf) in feats {
        let w = tf * idf.get(k).copied().unwrap_or(1.0);
        norm_sq += w * w;
        vec.insert(k.clone(), w);
    }
    (vec, norm_sq.sqrt())
}

fn sparse_cosine(a: &HashMap<String, f64>, na: f64, b: &HashMap<String, f64>, nb: f64) -> f64 {
    if na <= 1e-12 || nb <= 1e-12 {
        return 0.0;
    }
    let (small, large) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    let mut dot = 0.0f64;
    for (k, &va) in small {
        if let Some(&vb) = large.get(k) {
            dot += va * vb;
        }
    }
    (dot / (na * nb)).clamp(0.0, 1.0)
}

fn dense_cosine(a: &[f32], b: &[f32]) -> f64 {
    if a.is_empty() || b.is_empty() || a.len() != b.len() {
        return 0.0;
    }
    let dot: f64 = a.iter().zip(b).map(|(&x, &y)| (x as f64) * (y as f64)).sum();
    dot.clamp(0.0, 1.0)
}

pub fn l2_normalize(vec: &mut [f32]) {
    let norm_sq: f64 = vec.iter().map(|&v| (v as f64) * (v as f64)).sum();
    let norm = norm_sq.sqrt();
    if norm > 1e-12 {
        let inv = (1.0 / norm) as f32;
        for v in vec.iter_mut() {
            *v *= inv;
        }
    }
}

/// Berechnet L2-normalisierte Satz-/Absatz-Embeddings (T5+ MiniLM-L12 INT8 ONNX).
pub fn embed_texts(model: &mut LoadedOnnxModel, texts: &[String]) -> Result<Vec<Vec<f32>>, String> {
    if texts.is_empty() {
        return Ok(Vec::new());
    }
    let wants_token_type_ids = model
        .session
        .inputs()
        .iter()
        .any(|inp| inp.name() == "token_type_ids");

    const MAX_TOKENS: usize = 256;
    let mut out = Vec::with_capacity(texts.len());
    for raw in texts {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            out.push(Vec::new());
            continue;
        }
        let enc = model
            .tokenizer
            .encode(trimmed, true)
            .map_err(|e| format!("Tokenizer-Fehler (T5): {e}"))?;
        let raw_ids = enc.get_ids();
        let raw_mask = enc.get_attention_mask();
        let seq_len = raw_ids.len().min(MAX_TOKENS);
        if seq_len == 0 {
            out.push(Vec::new());
            continue;
        }
        let ids: Vec<i64> = raw_ids[..seq_len].iter().map(|&x| x as i64).collect();
        let mask: Vec<i64> = raw_mask[..seq_len].iter().map(|&x| x as i64).collect();
        let t_ids = Tensor::from_array(([1usize, seq_len], ids))
            .map_err(|e| format!("Tensor-Fehler input_ids (T5): {e}"))?;
        let t_mask = Tensor::from_array(([1usize, seq_len], mask.clone()))
            .map_err(|e| format!("Tensor-Fehler attention_mask (T5): {e}"))?;

        let outputs = if wants_token_type_ids {
            let t_tti = Tensor::from_array(([1usize, seq_len], vec![0i64; seq_len]))
                .map_err(|e| format!("Tensor-Fehler token_type_ids (T5): {e}"))?;
            model
                .session
                .run(ort::inputs![
                    "input_ids" => t_ids,
                    "attention_mask" => t_mask,
                    "token_type_ids" => t_tti
                ])
                .map_err(|e| format!("ONNX Inferenz-Fehler (T5): {e}"))?
        } else {
            model
                .session
                .run(ort::inputs![
                    "input_ids" => t_ids,
                    "attention_mask" => t_mask
                ])
                .map_err(|e| format!("ONNX Inferenz-Fehler (T5): {e}"))?
        };

        let (shape, data) = outputs[0]
            .try_extract_tensor::<f32>()
            .map_err(|e| format!("ONNX Output-Extraktion fehlgeschlagen (T5): {e}"))?;

        let mut pooled: Vec<f32> = if shape.len() == 3 {
            let out_seq = (shape[1] as usize).min(seq_len);
            let hidden = shape[2] as usize;
            let mut acc = vec![0.0f64; hidden];
            let mut w_sum = 0.0f64;
            for t in 0..out_seq {
                if mask[t] <= 0 {
                    continue;
                }
                w_sum += 1.0;
                let base = t * hidden;
                for h in 0..hidden {
                    acc[h] += data[base + h] as f64;
                }
            }
            let denom = w_sum.max(1.0);
            acc.into_iter().map(|v| (v / denom) as f32).collect()
        } else if shape.len() == 2 {
            let hidden = shape[1] as usize;
            data[..hidden].to_vec()
        } else {
            return Err(format!("Unerwartete Embedding-Output-Form (T5): {:?}", shape));
        };

        l2_normalize(&mut pooled);
        out.push(pooled);
    }
    Ok(out)
}

fn load_bib_title_map(project_dir: &Path) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    if let Ok(entries) = load_bib_entries(project_dir, Some(DEFAULT_BIB_FILE)) {
        for e in entries {
            let title = e
                .fields
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case("title"))
                .map(|(_, v)| v.clone())
                .unwrap_or_default();
            map.insert(e.key, title);
        }
    }
    map
}

fn extract_cite_keys(text: &str, valid_keys: &BTreeMap<String, String>) -> Vec<String> {
    let re = Regex::new(r"@([A-Za-z][A-Za-z0-9_:-]{1,64})").unwrap();
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for caps in re.captures_iter(text) {
        let m = caps.get(0).unwrap();
        let prev_is_ident = text[..m.start()]
            .chars()
            .next_back()
            .is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '.');
        if prev_is_ident {
            continue;
        }
        let key = caps[1].to_string();
        if !valid_keys.is_empty() && !valid_keys.contains_key(&key) {
            continue;
        }
        if seen.insert(key.clone()) {
            out.push(key);
        }
    }
    out
}

fn preview_text(text: &str, max_chars: usize) -> String {
    let compact = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if compact.chars().count() > max_chars {
        let head: String = compact.chars().take(max_chars.saturating_sub(1)).collect();
        format!("{head}…")
    } else {
        compact
    }
}

fn split_chunks(
    raw: &str,
    rel_path: &str,
    abs_path: &str,
    is_note: bool,
    bib_map: &BTreeMap<String, String>,
) -> Vec<MemoryChunk> {
    let mut chunks = Vec::new();

    // Inline-#notiz[...]-Blöcke in Manuskripten ebenfalls als Notiz-Chunks indizieren
    if !is_note {
        let re_notiz = Regex::new(r"#notiz(?:\([^)]*\))?\[([^\[\]]{12,})\]").unwrap();
        for caps in re_notiz.captures_iter(raw) {
            let m = caps.get(0).unwrap();
            let inner = caps[1].trim();
            if inner.split_whitespace().count() >= 4 {
                let line = raw[..m.start()].bytes().filter(|&b| b == b'\n').count() + 1;
                chunks.push(MemoryChunk {
                    rel_path: rel_path.to_string(),
                    abs_path: abs_path.to_string(),
                    is_note: true,
                    line,
                    cite_keys: extract_cite_keys(inner, bib_map),
                    text: inner.split_whitespace().collect::<Vec<_>>().join(" "),
                    embedding: Vec::new(),
                });
            }
        }
    }

    let mut line_no = 1usize;
    let mut para_lines: Vec<&str> = Vec::new();
    let mut para_start_line = 1usize;

    let flush = |lines: &mut Vec<&str>, start_line: usize, out: &mut Vec<MemoryChunk>| {
        if lines.is_empty() {
            return;
        }
        let joined = lines
            .iter()
            .map(|l| l.trim())
            .filter(|l| !l.is_empty())
            .collect::<Vec<_>>()
            .join(" ");
        lines.clear();
        if joined.starts_with('=') || joined.starts_with("//") || joined.starts_with("```") {
            return;
        }
        if joined.split_whitespace().count() < 6 {
            return;
        }
        out.push(MemoryChunk {
            rel_path: rel_path.to_string(),
            abs_path: abs_path.to_string(),
            is_note,
            line: start_line,
            cite_keys: extract_cite_keys(&joined, bib_map),
            text: joined,
            embedding: Vec::new(),
        });
    };

    for line in raw.lines() {
        if line.trim().is_empty() {
            flush(&mut para_lines, para_start_line, &mut chunks);
        } else {
            if para_lines.is_empty() {
                para_start_line = line_no;
            }
            para_lines.push(line);
        }
        line_no += 1;
    }
    flush(&mut para_lines, para_start_line, &mut chunks);
    chunks
}

fn walk_project_files(root: &Path, dir: &Path, out: &mut Vec<(PathBuf, String, bool)>) {
    let skip = [".git", ".snapshots", ".snap", "export", "exports", "build", "node_modules"];
    let note_dirs = ["notizen", "notes", "recherche", "exzerpte", "taxo"];

    let Ok(rd) = fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = rd.flatten().collect();
    entries.sort_by_key(|e| e.file_name());

    for entry in entries {
        let p = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if p.is_dir() {
            if name.starts_with('.') || skip.iter().any(|s| s.eq_ignore_ascii_case(&name)) {
                continue;
            }
            walk_project_files(root, &p, out);
            continue;
        }
        let Ok(rel) = p.strip_prefix(root) else {
            continue;
        };
        let rel_str = rel.to_string_lossy().replace('\\', "/");
        let is_note = rel
            .components()
            .any(|c| note_dirs.iter().any(|nd| nd.eq_ignore_ascii_case(&c.as_os_str().to_string_lossy())));
        let ext = p
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();
        if ext == "typ" || (is_note && matches!(ext.as_str(), "md" | "txt" | "taxo")) {
            out.push((p, rel_str, is_note));
        }
    }
}

/// Sammelt alle Absätze eines Projekts (`.typ`-Kapitel, `notizen/`, `taxo/*.taxo`, `#notiz[...]`).
pub fn collect_project_chunks(project_dir: &Path) -> (Vec<MemoryChunk>, BTreeMap<String, String>) {
    let bib_map = load_bib_title_map(project_dir);
    let mut files = Vec::new();
    walk_project_files(project_dir, project_dir, &mut files);

    let mut chunks = Vec::new();
    for (abs_path, rel_path, is_note) in files {
        let Ok(raw) = fs::read_to_string(&abs_path) else {
            continue;
        };
        let abs_str = abs_path.to_string_lossy().into_owned();
        chunks.extend(split_chunks(&raw, &rel_path, &abs_str, is_note, &bib_map));
    }
    (chunks, bib_map)
}

/// Notiz-Echo (T5): Findet zum aktuellen Abschnitt passende Notizen/Taxo-Zettel inkl. `@key`.
pub fn find_note_echoes(
    query_text: &str,
    project_dir: &Path,
    embed_model: Option<&mut LoadedOnnxModel>,
    limit: usize,
) -> Vec<NoteEchoHit> {
    if query_text.trim().is_empty() || !project_dir.is_dir() {
        return Vec::new();
    }
    let (mut chunks, bib_map) = collect_project_chunks(project_dir);
    chunks.retain(|c| c.is_note);
    if chunks.is_empty() {
        return Vec::new();
    }

    let query_feats = lexical_features(query_text);
    let mut doc_feats: Vec<HashMap<String, f64>> = chunks.iter().map(|c| lexical_features(&c.text)).collect();
    doc_feats.push(query_feats.clone());
    let idf = build_idf(&doc_feats);
    let (q_vec, q_norm) = tfidf_vector(&query_feats, &idf);

    let mut used_onnx = false;
    let query_emb = if let Some(model) = embed_model {
        let mut texts = Vec::with_capacity(chunks.len() + 1);
        texts.push(query_text.to_string());
        for c in &chunks {
            texts.push(c.text.clone());
        }
        if let Ok(embs) = embed_texts(model, &texts) {
            if embs.len() == chunks.len() + 1 {
                used_onnx = true;
                for (c, e) in chunks.iter_mut().zip(embs.iter().skip(1)) {
                    c.embedding = e.clone();
                }
                embs[0].clone()
            } else {
                Vec::new()
            }
        } else {
            Vec::new()
        }
    } else {
        Vec::new()
    };

    let mut hits = Vec::new();
    for (idx, chunk) in chunks.iter().enumerate() {
        let (c_vec, c_norm) = tfidf_vector(&doc_feats[idx], &idf);
        let lex_score = sparse_cosine(&q_vec, q_norm, &c_vec, c_norm);
        let score = if used_onnx && !query_emb.is_empty() && !chunk.embedding.is_empty() {
            let dense = dense_cosine(&query_emb, &chunk.embedding);
            0.65 * dense + 0.35 * lex_score
        } else {
            lex_score
        };
        let min_threshold = if used_onnx { 0.28 } else { 0.12 };
        if score < min_threshold {
            continue;
        }
        let mut titles = BTreeMap::new();
        for key in &chunk.cite_keys {
            if let Some(t) = bib_map.get(key) {
                titles.insert(key.clone(), t.clone());
            }
        }
        hits.push(NoteEchoHit {
            rel_path: chunk.rel_path.clone(),
            abs_path: chunk.abs_path.clone(),
            line: chunk.line,
            score: (score * 1000.0).round() / 1000.0,
            preview: preview_text(&chunk.text, 160),
            cite_keys: chunk.cite_keys.clone(),
            bib_titles: titles,
            engine: if used_onnx {
                "onnx_hybrid".to_string()
            } else {
                "lexical".to_string()
            },
        });
    }

    hits.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal));
    hits.truncate(limit.max(1));
    hits
}

/// Doppelungs-Radar (T5): Warnt vor doppelt erzählten Passagen über Kapitelgrenzen hinweg.
pub fn find_duplicates(
    project_dir: &Path,
    embed_model: Option<&mut LoadedOnnxModel>,
    min_score: f64,
    limit: usize,
) -> Vec<DuplicateHit> {
    if !project_dir.is_dir() {
        return Vec::new();
    }
    let (mut chunks, _) = collect_project_chunks(project_dir);
    chunks.retain(|c| !c.is_note && c.text.split_whitespace().count() >= 10);
    if chunks.len() < 2 {
        return Vec::new();
    }

    let doc_feats: Vec<HashMap<String, f64>> = chunks.iter().map(|c| lexical_features(&c.text)).collect();
    let idf = build_idf(&doc_feats);
    let vecs: Vec<(HashMap<String, f64>, f64)> = doc_feats
        .iter()
        .map(|f| tfidf_vector(f, &idf))
        .collect();

    let mut used_onnx = false;
    if let Some(model) = embed_model {
        let texts: Vec<String> = chunks.iter().map(|c| c.text.clone()).collect();
        if let Ok(embs) = embed_texts(model, &texts) {
            if embs.len() == chunks.len() {
                used_onnx = true;
                for (c, e) in chunks.iter_mut().zip(embs) {
                    c.embedding = e;
                }
            }
        }
    }

    let mut hits = Vec::new();
    for i in 0..chunks.len() {
        for j in (i + 1)..chunks.len() {
            // Direkt aufeinanderfolgende Absätze in derselben Datei ignorieren, echte Doppelungen prüfen
            if chunks[i].rel_path == chunks[j].rel_path && chunks[j].line.saturating_sub(chunks[i].line) < 6 {
                continue;
            }
            let lex = sparse_cosine(&vecs[i].0, vecs[i].1, &vecs[j].0, vecs[j].1);
            let score = if used_onnx && !chunks[i].embedding.is_empty() && !chunks[j].embedding.is_empty() {
                0.65 * dense_cosine(&chunks[i].embedding, &chunks[j].embedding) + 0.35 * lex
            } else {
                lex
            };
            if score >= min_score {
                hits.push(DuplicateHit {
                    rel_path_a: chunks[i].rel_path.clone(),
                    abs_path_a: chunks[i].abs_path.clone(),
                    line_a: chunks[i].line,
                    preview_a: preview_text(&chunks[i].text, 120),
                    rel_path_b: chunks[j].rel_path.clone(),
                    abs_path_b: chunks[j].abs_path.clone(),
                    line_b: chunks[j].line,
                    preview_b: preview_text(&chunks[j].text, 120),
                    score: (score * 1000.0).round() / 1000.0,
                    engine: if used_onnx {
                        "onnx_hybrid".to_string()
                    } else {
                        "lexical".to_string()
                    },
                });
            }
        }
    }

    hits.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal));
    hits.truncate(limit.max(1));
    hits
}

/// Konsistenz-Check auf Basis des ProjektGedächtnisses (`sm_core::taxo::build_chapter_context`).
pub fn check_chapter_consistency(
    project_dir: &Path,
    chapter_path: &str,
    content: &str,
) -> ConsistencyReport {
    let cards = list_taxo_cards(project_dir)
        .map(|(_, c)| c)
        .unwrap_or_default();
    let packet = build_chapter_context(&cards, chapter_path, content, None);
    let re_year = Regex::new(r"\b([12]\d{3})\b").unwrap();

    let mut findings = Vec::new();
    for card in &packet.cards {
        // Jahreszahlen aus Zettel-Feldern/Datum gegen Textumgebung des Namens abgleichen
        let mut card_years: Vec<String> = Vec::new();
        for v in card.core_fields.values() {
            for m in re_year.find_iter(v) {
                if !card_years.contains(&m.as_str().to_string()) {
                    card_years.push(m.as_str().to_string());
                }
            }
        }
        if card_years.is_empty() {
            continue;
        }
        let mut search_terms = vec![card.title.clone()];
        search_terms.extend(card.synonyms.iter().cloned());

        for line in content.lines() {
            let line_low = line.to_lowercase();
            if !search_terms.iter().any(|t| !t.trim().is_empty() && line_low.contains(&t.to_lowercase())) {
                continue;
            }
            for m in re_year.find_iter(line) {
                let found_yr = m.as_str();
                if !card_years.iter().any(|y| y == found_yr) {
                    findings.push(ConsistencyFinding {
                        card_id: card.id.clone(),
                        card_title: card.title.clone(),
                        kind: "year_mismatch".to_string(),
                        message: format!(
                            "Abweichende Jahreszahl bei „{}“ prüfen: Im Zettel steht {}, im Text {}.",
                            card.title,
                            card_years.join("/"),
                            found_yr
                        ),
                        expected: card_years.join(", "),
                        found: found_yr.to_string(),
                    });
                }
            }
        }
    }

    let summary = if packet.cards.is_empty() {
        "Keine TaxoLang-Zettel in diesem Kapitel erkannt.".to_string()
    } else if findings.is_empty() {
        format!(
            "{} Zettel geprüft — keine offensichtlichen Jahreszahlen-Widersprüche gefunden.",
            packet.cards.len()
        )
    } else {
        format!(
            "{} Zettel geprüft — {} mögliche Abweichung(en) gefunden.",
            packet.cards.len(),
            findings.len()
        )
    };

    ConsistencyReport {
        chapter_context: packet,
        findings,
        summary,
    }
}
