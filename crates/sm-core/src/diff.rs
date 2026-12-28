//! Redaktions-Diff (wort- und absatzgenau via `similar`) samt Übernahme in
//! reguläre Prosa-Typst-Korrekturmarkierungen (`#ins`, `#del`, `#sub`, Spec 017).

use serde::{Deserialize, Serialize};
use similar::{ChangeTag, TextDiff};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiffHunkKind {
    Equal,
    Insert,
    Delete,
    Replace,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffHunk {
    pub id: usize,
    pub kind: DiffHunkKind,
    pub old_text: String,
    pub new_text: String,
    pub line: usize,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DiffStats {
    pub inserted_words: usize,
    pub deleted_words: usize,
    pub change_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffResult {
    pub source_label: String,
    pub hunks: Vec<DiffHunk>,
    pub stats: DiffStats,
}

fn count_words(text: &str) -> usize {
    text.split_whitespace().count()
}

fn escape_bracket_text(text: &str) -> String {
    text.replace(']', "\\]")
}

/// Berechnet einen wortgenauen Diff zwischen `base_text` (aktuell) und `revised_text` (Vergleich)
/// und fasst direkt aufeinanderfolgende Delete+Insert-Blöcke als `Replace`-Hunk zusammen.
pub fn compute_editorial_diff(
    base_text: &str,
    revised_text: &str,
    source_label: &str,
) -> DiffResult {
    let diff = TextDiff::from_words(base_text, revised_text);
    let mut raw: Vec<(ChangeTag, String)> = Vec::new();

    for change in diff.iter_all_changes() {
        let tag = change.tag();
        let val = change.value();
        if let Some(last) = raw.last_mut() {
            if last.0 == tag {
                last.1.push_str(val);
                continue;
            }
        }
        raw.push((tag, val.to_string()));
    }

    let mut hunks = Vec::new();
    let mut stats = DiffStats::default();
    let mut line = 1usize;
    let mut id_counter = 0usize;
    let mut i = 0usize;

    while i < raw.len() {
        let (tag, ref text) = raw[i];
        match tag {
            ChangeTag::Equal => {
                hunks.push(DiffHunk {
                    id: id_counter,
                    kind: DiffHunkKind::Equal,
                    old_text: text.clone(),
                    new_text: text.clone(),
                    line,
                });
                line += text.bytes().filter(|&b| b == b'\n').count();
                id_counter += 1;
                i += 1;
            }
            ChangeTag::Delete => {
                if i + 1 < raw.len() && raw[i + 1].0 == ChangeTag::Insert {
                    let new_txt = raw[i + 1].1.clone();
                    stats.deleted_words += count_words(text);
                    stats.inserted_words += count_words(&new_txt);
                    stats.change_count += 1;
                    hunks.push(DiffHunk {
                        id: id_counter,
                        kind: DiffHunkKind::Replace,
                        old_text: text.clone(),
                        new_text: new_txt,
                        line,
                    });
                    line += text.bytes().filter(|&b| b == b'\n').count();
                    id_counter += 1;
                    i += 2;
                } else {
                    stats.deleted_words += count_words(text);
                    stats.change_count += 1;
                    hunks.push(DiffHunk {
                        id: id_counter,
                        kind: DiffHunkKind::Delete,
                        old_text: text.clone(),
                        new_text: String::new(),
                        line,
                    });
                    line += text.bytes().filter(|&b| b == b'\n').count();
                    id_counter += 1;
                    i += 1;
                }
            }
            ChangeTag::Insert => {
                if i + 1 < raw.len() && raw[i + 1].0 == ChangeTag::Delete {
                    let old_txt = raw[i + 1].1.clone();
                    stats.inserted_words += count_words(text);
                    stats.deleted_words += count_words(&old_txt);
                    stats.change_count += 1;
                    hunks.push(DiffHunk {
                        id: id_counter,
                        kind: DiffHunkKind::Replace,
                        old_text: old_txt.clone(),
                        new_text: text.clone(),
                        line,
                    });
                    line += old_txt.bytes().filter(|&b| b == b'\n').count();
                    id_counter += 1;
                    i += 2;
                } else {
                    stats.inserted_words += count_words(text);
                    stats.change_count += 1;
                    hunks.push(DiffHunk {
                        id: id_counter,
                        kind: DiffHunkKind::Insert,
                        old_text: String::new(),
                        new_text: text.clone(),
                        line,
                    });
                    id_counter += 1;
                    i += 1;
                }
            }
        }
    }

    DiffResult {
        source_label: source_label.to_string(),
        hunks,
        stats,
    }
}

/// Verwandelt ausgewählte (oder alle) Diff-Hunks in reguläre Prosa-Typst-Korrekturmarkierungen
/// (`#ins[...]`, `#del[...]`, `#sub[alt][neu]`).
pub fn apply_diff_as_correction_marks(
    base_text: &str,
    revised_text: &str,
    selected_hunk_ids: Option<&[usize]>,
    author: Option<&str>,
) -> String {
    let diff = compute_editorial_diff(base_text, revised_text, "");
    let attr = author
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|a| format!("(autor: \"{}\")", a.replace('"', "\\\"")))
        .unwrap_or_default();

    let mut out = String::with_capacity(base_text.len() + 64);
    for hunk in diff.hunks {
        if hunk.kind == DiffHunkKind::Equal {
            out.push_str(&hunk.old_text);
            continue;
        }
        let selected = match selected_hunk_ids {
            Some(ids) => ids.contains(&hunk.id),
            None => true,
        };
        if !selected {
            out.push_str(&hunk.old_text);
            continue;
        }
        match hunk.kind {
            DiffHunkKind::Insert => {
                let inner = escape_bracket_text(&hunk.new_text);
                out.push_str(&format!("#ins{attr}[{inner}]"));
            }
            DiffHunkKind::Delete => {
                let inner = escape_bracket_text(&hunk.old_text);
                out.push_str(&format!("#del{attr}[{inner}]"));
            }
            DiffHunkKind::Replace => {
                let old_esc = escape_bracket_text(&hunk.old_text);
                let new_esc = escape_bracket_text(&hunk.new_text);
                out.push_str(&format!("#sub{attr}[{old_esc}][{new_esc}]"));
            }
            DiffHunkKind::Equal => {}
        }
    }
    out
}
