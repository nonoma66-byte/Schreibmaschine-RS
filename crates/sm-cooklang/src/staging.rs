use std::collections::HashMap;
use std::fs;
use std::path::{Component, Path};

use serde::{Deserialize, Serialize};

use crate::{parse_cooklang_recipe, ParsedRecipeDto};

pub const STAGED_RECIPES_DIR: &str = "__sm_recipes__";

/// Parsed arguments of a Prosa-Typst `#rezept(...)` call.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecipeCall {
    pub path: String,
    pub portionen: Option<u32>,
    pub bild: Option<String>,
    pub titel: Option<String>,
    pub spalte: Option<String>,
    #[serde(default)]
    pub extra_named: Vec<(String, String)>,
}

fn stable_hash_hex(input: &str) -> String {
    // Deterministischer FNV-1a-64-Hash ohne zusätzliche Crate-Abhängigkeit
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in input.as_bytes() {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{hash:016x}")
}

fn resolve_safe_recipe_path_with_options(
    root_dir: Option<&Path>,
    rel: &str,
    allow_absolute_cook: bool,
) -> Option<std::path::PathBuf> {
    let trimmed = rel.trim().replace('\\', "/");
    if trimmed.is_empty() || trimmed.contains('\0') {
        return None;
    }
    let p = Path::new(&trimmed);
    // `..` ist auch bei absoluten Pfaden verboten
    if p.components().any(|c| matches!(c, Component::ParentDir)) {
        return None;
    }
    if p.is_absolute() {
        if !allow_absolute_cook {
            return None;
        }
        let is_cook = p
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("cook"));
        if !is_cook || !p.is_file() {
            return None;
        }
        return p.canonicalize().ok();
    }
    let root = root_dir?;
    for comp in p.components() {
        match comp {
            Component::CurDir | Component::Normal(_) => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    let candidate = root.join(p);
    if !candidate.is_file() {
        return None;
    }
    let canon_root = root.canonicalize().ok()?;
    let canon_cand = candidate.canonicalize().ok()?;
    if !canon_cand.starts_with(&canon_root) {
        return None;
    }
    Some(canon_cand)
}

fn find_matching_paren(bytes: &[u8], open_idx: usize) -> Option<usize> {
    let mut depth = 0usize;
    let mut in_str = false;
    let mut escaped = false;
    let mut i = open_idx;
    while i < bytes.len() {
        let b = bytes[i];
        if in_str {
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == b'"' {
                in_str = false;
            }
        } else {
            match b {
                b'"' => in_str = true,
                b'(' => depth += 1,
                b')' => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        return Some(i);
                    }
                }
                _ => {}
            }
        }
        i += 1;
    }
    None
}

fn split_top_level_args(inner: &str) -> Vec<&str> {
    let mut args = Vec::new();
    let bytes = inner.as_bytes();
    let mut start = 0usize;
    let mut paren_depth = 0usize;
    let mut bracket_depth = 0usize;
    let mut in_str = false;
    let mut escaped = false;

    for (i, &b) in bytes.iter().enumerate() {
        if in_str {
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == b'"' {
                in_str = false;
            }
            continue;
        }
        match b {
            b'"' => in_str = true,
            b'(' => paren_depth += 1,
            b')' => paren_depth = paren_depth.saturating_sub(1),
            b'[' => bracket_depth += 1,
            b']' => bracket_depth = bracket_depth.saturating_sub(1),
            b',' if paren_depth == 0 && bracket_depth == 0 => {
                let piece = inner[start..i].trim();
                if !piece.is_empty() {
                    args.push(piece);
                }
                start = i + 1;
            }
            _ => {}
        }
    }
    let tail = inner[start..].trim();
    if !tail.is_empty() {
        args.push(tail);
    }
    args
}

fn unquote_typst_str(raw: &str) -> String {
    let t = raw.trim();
    if t.starts_with('"') && t.ends_with('"') && t.len() >= 2 {
        let mut out = String::new();
        let mut chars = t[1..t.len() - 1].chars();
        while let Some(c) = chars.next() {
            if c == '\\' {
                if let Some(next) = chars.next() {
                    match next {
                        'n' => out.push('\n'),
                        't' => out.push('\t'),
                        'r' => {}
                        other => out.push(other),
                    }
                }
            } else {
                out.push(c);
            }
        }
        out
    } else if t.starts_with('[') && t.ends_with(']') && t.len() >= 2 {
        t[1..t.len() - 1].trim().to_string()
    } else {
        t.to_string()
    }
}

fn quote_typst_str(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len() + 2);
    out.push('"');
    for ch in raw.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\r' => {}
            '\n' => out.push_str("\\n"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn parse_rezept_args(inner: &str) -> Option<RecipeCall> {
    let args = split_top_level_args(inner);
    if args.is_empty() {
        return None;
    }
    let mut path: Option<String> = None;
    let mut portionen: Option<u32> = None;
    let mut bild: Option<String> = None;
    let mut titel: Option<String> = None;
    let mut spalte: Option<String> = None;
    let mut extra_named: Vec<(String, String)> = Vec::new();

    for arg in args {
        let named_pair = arg.split_once(':').and_then(|(k, v)| {
            let key = k.trim();
            if !key.is_empty()
                && (key.as_bytes()[0].is_ascii_alphabetic() || key.as_bytes()[0] == b'_')
                && key.bytes().all(is_ident_char)
            {
                Some((key, v.trim()))
            } else {
                None
            }
        });
        if let Some((key, val)) = named_pair {
            match key {
                "portionen" | "servings" => {
                    if let Ok(n) = val.parse::<u32>() {
                        if n > 0 {
                            portionen = Some(n);
                        }
                    }
                }
                "bild" => {
                    let s = unquote_typst_str(val);
                    if !s.is_empty() && s != "none" {
                        bild = Some(s);
                    }
                }
                "titel" | "title" => {
                    let s = unquote_typst_str(val);
                    if !s.is_empty() && s != "none" {
                        titel = Some(s);
                    }
                }
                "spalte" => {
                    let s = val.trim();
                    if !s.is_empty() && s != "none" {
                        spalte = Some(s.to_string());
                    }
                }
                "layout" | "akzent" | "sw" | "bild_pos" | "zeiten" | "geschirr" | "tags"
                | "hervorhebung" => {
                    if !val.is_empty() {
                        extra_named.push((key.to_string(), val.to_string()));
                    }
                }
                _ => {}
            }
        } else if path.is_none() {
            let s = unquote_typst_str(arg);
            if !s.is_empty() {
                path = Some(s);
            }
        }
    }

    Some(RecipeCall {
        path: path?,
        portionen,
        bild,
        titel,
        spalte,
        extra_named,
    })
}

fn is_ident_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'-'
}

/// Parst alle `#rezept(...)`-Aufrufe in Prosa-Typst, schreibt das JSON nach `__sm_recipes__/`
/// in `extra_assets` und gibt den umgeschriebenen Typst-Quelltext für das Staging zurück.
/// In Projekt-Exports bleiben relative Pfade strikt auf `root_dir` beschränkt (`allow_absolute_cook = false`).
pub fn stage_recipes_for_text(
    text: &str,
    root_dir: &Path,
    extra_assets: &mut HashMap<String, Vec<u8>>,
    warnings: &mut Vec<String>,
) -> String {
    stage_recipes_for_text_with_options(text, Some(root_dir), false, extra_assets, warnings)
}

/// Wie [`stage_recipes_for_text`], erlaubt optional absolute `.cook`-Dateipfade für lose Dokumente außerhalb eines Projekts.
pub fn stage_recipes_for_text_with_options(
    text: &str,
    root_dir: Option<&Path>,
    allow_absolute_cook: bool,
    extra_assets: &mut HashMap<String, Vec<u8>>,
    warnings: &mut Vec<String>,
) -> String {
    let marker = "#rezept(";
    let bytes = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut i = 0usize;
    let mut in_line_comment = false;
    let mut in_block_comment = false;
    let mut in_fence = false;
    let mut at_line_start = true;

    while i < bytes.len() {
        // Zeilen- und Blockkommentare sowie Code-Fences überspringen
        if in_line_comment {
            let start = i;
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            out.push_str(&text[start..i]);
            if i < bytes.len() {
                out.push('\n');
                i += 1;
                in_line_comment = false;
                at_line_start = true;
            }
            continue;
        }
        if in_block_comment {
            if bytes[i..].starts_with(b"*/") {
                out.push_str("*/");
                i += 2;
                in_block_comment = false;
            } else {
                let ch = text[i..].chars().next().unwrap();
                out.push(ch);
                at_line_start = ch == '\n';
                i += ch.len_utf8();
            }
            continue;
        }
        if at_line_start && bytes[i..].starts_with(b"```") {
            in_fence = !in_fence;
            out.push_str("```");
            i += 3;
            at_line_start = false;
            continue;
        }
        if !in_fence && bytes[i..].starts_with(b"//") {
            in_line_comment = true;
            out.push_str("//");
            i += 2;
            at_line_start = false;
            continue;
        }
        if !in_fence && bytes[i..].starts_with(b"/*") {
            in_block_comment = true;
            out.push_str("/*");
            i += 2;
            at_line_start = false;
            continue;
        }

        if !in_fence && bytes[i..].starts_with(marker.as_bytes()) {
            let prev_ok = i == 0 || !is_ident_char(bytes[i - 1]);
            if prev_ok {
                let open_idx = i + marker.len() - 1;
                if let Some(close_idx) = find_matching_paren(bytes, open_idx) {
                    let inner = &text[open_idx + 1..close_idx];
                    if let Some(call) = parse_rezept_args(inner) {
                        let key_src = format!(
                            "{}|{}|{}",
                            call.path,
                            call.portionen.unwrap_or(0),
                            call.titel.as_deref().unwrap_or("")
                        );
                        let hash = stable_hash_hex(&key_src);
                        let asset_rel = format!("{STAGED_RECIPES_DIR}/r_{hash}.json");

                        let fallback_title = Path::new(&call.path)
                            .file_stem()
                            .and_then(|s| s.to_str())
                            .map(|s| s.replace(['_', '-'], " "));

                        let json_bytes = match resolve_safe_recipe_path_with_options(
                            root_dir,
                            &call.path,
                            allow_absolute_cook,
                        ) {
                            Some(abs_path) => match fs::read_to_string(&abs_path) {
                                Ok(raw_cook) => {
                                    let clean = raw_cook.strip_prefix('\u{feff}').unwrap_or(&raw_cook);
                                    match parse_cooklang_recipe(
                                        clean,
                                        call.titel.as_deref().or(fallback_title.as_deref()),
                                        call.portionen,
                                    ) {
                                        Ok(dto) => {
                                            for w in &dto.warnings {
                                                warnings.push(format!("Rezept '{}': {w}", call.path));
                                            }
                                            serde_json::to_vec(&dto).unwrap_or_default()
                                        }
                                        Err(err) => {
                                            warnings.push(format!(
                                                "Rezept '{}' konnte nicht geparst werden: {err}",
                                                call.path
                                            ));
                                            serde_json::to_vec(&serde_json::json!({
                                                "error": err.to_string(),
                                                "title": call.titel.as_deref().or(fallback_title.as_deref()).unwrap_or(&call.path),
                                            }))
                                            .unwrap_or_default()
                                        }
                                    }
                                }
                                Err(err) => {
                                    warnings.push(format!(
                                        "Rezept '{}' konnte nicht gelesen werden: {err}",
                                        call.path
                                    ));
                                    serde_json::to_vec(&serde_json::json!({
                                        "error": err.to_string(),
                                        "title": call.path,
                                    }))
                                    .unwrap_or_default()
                                }
                            },
                            None => {
                                warnings.push(format!(
                                    "Rezeptdatei '{}' wurde nicht gefunden oder liegt außerhalb des Projekts.",
                                    call.path
                                ));
                                serde_json::to_vec(&serde_json::json!({
                                    "error": format!("Rezeptdatei nicht gefunden: {}", call.path),
                                    "title": call.titel.as_deref().or(fallback_title.as_deref()).unwrap_or(&call.path),
                                }))
                                .unwrap_or_default()
                            }
                        };

                        extra_assets.insert(asset_rel.clone(), json_bytes);

                        let mut rebuilt = format!("#rezept(\"/{asset_rel}\"");
                        if let Some(p) = call.portionen {
                            rebuilt.push_str(&format!(", portionen: {p}"));
                        }
                        if let Some(ref b) = call.bild {
                            rebuilt.push_str(&format!(", bild: {}", quote_typst_str(b)));
                        }
                        if let Some(ref t) = call.titel {
                            rebuilt.push_str(&format!(", titel: {}", quote_typst_str(t)));
                        }
                        if let Some(ref sp) = call.spalte {
                            rebuilt.push_str(&format!(", spalte: {sp}"));
                        }
                        for (k, v) in &call.extra_named {
                            rebuilt.push_str(&format!(", {k}: {v}"));
                        }
                        rebuilt.push(')');

                        out.push_str(&rebuilt);
                        i = close_idx + 1;
                        at_line_start = false;
                        continue;
                    }
                }
            }
        }

        let ch = text[i..].chars().next().unwrap();
        out.push(ch);
        at_line_start = ch == '\n';
        i += ch.len_utf8();
    }

    out
}

/// Hilfsfunktion zum Auslesen eines kompakten `ParsedRecipeDto` als Typst-Fehler-JSON.
pub fn empty_error_recipe(title: &str, error: &str) -> ParsedRecipeDto {
    ParsedRecipeDto {
        title: title.to_string(),
        error: Some(error.to_string()),
        ..Default::default()
    }
}
