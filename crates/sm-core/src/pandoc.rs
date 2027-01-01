//! Optionaler Fremdformat-Export über Pandoc (DOCX, EPUB, ODT, HTML) samt
//! Prosa-Typst-Vor-Übersetzer im Staging-Ordner (Spec 017).

use std::collections::HashMap;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::error::CoreError;
use crate::media::parse_csv;
use crate::tools::configure_quiet_command;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PandocFormat {
    Docx,
    Epub,
    Odt,
    Html,
}

impl PandocFormat {
    pub fn from_key(key: &str) -> Option<Self> {
        match key.trim().to_ascii_lowercase().as_str() {
            "docx" | "word" => Some(Self::Docx),
            "epub" | "epub3" => Some(Self::Epub),
            "odt" => Some(Self::Odt),
            "html" | "htm" => Some(Self::Html),
            _ => None,
        }
    }

    pub fn extension(self) -> &'static str {
        match self {
            Self::Docx => "docx",
            Self::Epub => "epub",
            Self::Odt => "odt",
            Self::Html => "html",
        }
    }

    pub fn pandoc_target(self) -> &'static str {
        match self {
            Self::Docx => "docx",
            Self::Epub => "epub3",
            Self::Odt => "odt",
            Self::Html => "html5",
        }
    }
}

#[derive(Debug, Clone)]
pub struct PandocExportRequest {
    pub pandoc_binary: PathBuf,
    pub format: PandocFormat,
    pub typst_source: String,
    pub output_path: PathBuf,
    pub project_root: Option<PathBuf>,
    pub title: String,
    pub author: String,
    pub lang: String,
    pub bib_path: Option<PathBuf>,
    pub csl_path: Option<PathBuf>,
    pub reference_doc: Option<PathBuf>,
    pub cover_image: Option<PathBuf>,
    pub proof_mode: bool,
    pub generated_assets: HashMap<String, Vec<u8>>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PandocExportResult {
    pub output_path: PathBuf,
    pub output_bytes: u64,
    pub warnings: Vec<String>,
}

fn find_matching_delim(bytes: &[u8], open_idx: usize, open_ch: u8, close_ch: u8) -> Option<usize> {
    let mut depth = 0usize;
    let mut in_string = false;
    let mut escaped = false;
    for (i, &b) in bytes.iter().enumerate().skip(open_idx) {
        if in_string {
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == b'"' {
                in_string = false;
            }
            continue;
        }
        if b == b'"' {
            in_string = true;
        } else if b == open_ch {
            depth += 1;
        } else if b == close_ch {
            depth = depth.saturating_sub(1);
            if depth == 0 {
                return Some(i);
            }
        }
    }
    None
}

fn split_top_level_args(inner: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut start = 0usize;
    let mut paren = 0usize;
    let mut bracket = 0usize;
    let mut in_str = false;
    let mut esc = false;
    for (i, ch) in inner.char_indices() {
        if in_str {
            if esc {
                esc = false;
            } else if ch == '\\' {
                esc = true;
            } else if ch == '"' {
                in_str = false;
            }
            continue;
        }
        match ch {
            '"' => in_str = true,
            '(' => paren += 1,
            ')' => paren = paren.saturating_sub(1),
            '[' => bracket += 1,
            ']' => bracket = bracket.saturating_sub(1),
            ',' if paren == 0 && bracket == 0 => {
                let s = inner[start..i].trim();
                if !s.is_empty() {
                    out.push(s.to_string());
                }
                start = i + 1;
            }
            _ => {}
        }
    }
    let tail = inner[start..].trim();
    if !tail.is_empty() {
        out.push(tail.to_string());
    }
    out
}

fn unquote(raw: &str) -> String {
    let t = raw.trim();
    if t.starts_with('"') && t.ends_with('"') && t.len() >= 2 {
        t[1..t.len() - 1]
            .replace("\\\"", "\"")
            .replace("\\\\", "\\")
    } else {
        t.to_string()
    }
}

fn unwrap_content(raw: &str) -> String {
    let t = raw.trim();
    if t == "none" {
        return String::new();
    }
    if t.starts_with('[') && t.ends_with(']') && t.len() >= 2 {
        t[1..t.len() - 1].trim().to_string()
    } else {
        unquote(t)
    }
}

fn parse_args(raw: &str) -> (Vec<String>, Vec<(String, String)>) {
    let mut pos = Vec::new();
    let mut named = Vec::new();
    for item in split_top_level_args(raw) {
        if let Some(colon) = item.find(':') {
            let key = item[..colon].trim();
            if !key.is_empty()
                && !key.contains('"')
                && !key.contains('[')
                && !key.contains('(')
                && key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
            {
                named.push((key.to_string(), item[colon + 1..].trim().to_string()));
                continue;
            }
        }
        pos.push(item);
    }
    (pos, named)
}

fn get_named<'a>(named: &'a [(String, String)], key: &str) -> Option<&'a str> {
    named
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.as_str())
}

fn format_figure(path: &str, caption: &str) -> String {
    let clean = path.trim().trim_start_matches('/');
    let cap = caption.trim();
    if cap.is_empty() {
        format!("#figure(image(\"{clean}\"))")
    } else {
        format!("#figure(image(\"{clean}\"), caption: [{cap}])")
    }
}

fn render_csv_as_typst_table(
    rel_path: &str,
    title: &str,
    delimiter: char,
    project_root: Option<&Path>,
) -> String {
    let Some(root) = project_root else {
        return format!("(Tabelle: {rel_path})");
    };
    let abs = root.join(rel_path.trim_start_matches('/'));
    let Ok(raw) = fs::read_to_string(&abs) else {
        return format!("(Tabelle nicht gefunden: {rel_path})");
    };
    let rows = parse_csv(&raw, delimiter);
    if rows.is_empty() {
        return String::new();
    }
    let cols = rows[0].len().max(1);
    let mut lines = vec![format!("#table(columns: {cols},")];
    for (r_idx, row) in rows.iter().enumerate() {
        let cells: Vec<String> = (0..cols)
            .map(|c| {
                let txt = row.get(c).map(String::as_str).unwrap_or("").replace(']', "\\]");
                if r_idx == 0 {
                    format!("[*{txt}*]")
                } else {
                    format!("[{txt}]")
                }
            })
            .collect();
        lines.push(format!("  {},", cells.join(", ")));
    }
    lines.push(")".to_string());
    let tbl = lines.join("\n");
    let t = title.trim();
    if t.is_empty() {
        tbl
    } else {
        format!("#figure(\n  caption: [{t}],\n  {tbl},\n)")
    }
}

/// Übersetzt projektspezifische Prosa-Typst-Bausteine verlustfrei in schlichtes Standard-Typst
/// für Pandoc (DOCX, EPUB, ODT, HTML), ohne das Original-Manuskript anzutasten.
pub fn translate_prosa_for_pandoc(
    src: &str,
    proof_mode: bool,
    project_root: Option<&Path>,
) -> String {
    let bytes = src.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len + 64);
    let mut i = 0usize;

    while i < len {
        // Zeilenkommentar übernehmen
        if bytes[i] == b'/' && i + 1 < len && bytes[i + 1] == b'/' {
            let start = i;
            while i < len && bytes[i] != b'\n' {
                i += 1;
            }
            out.push_str(&src[start..i]);
            continue;
        }
        // Raw-Block unverändert übernehmen
        if bytes[i] == b'`' {
            let start = i;
            let mut ticks = 0;
            while i < len && bytes[i] == b'`' {
                ticks += 1;
                i += 1;
            }
            let needle = "`".repeat(ticks);
            if let Some(rel) = src[i..].find(&needle) {
                i += rel + ticks;
            } else {
                i = len;
            }
            out.push_str(&src[start..i]);
            continue;
        }

        if bytes[i] == b'#' {
            let ident_start = i + 1;
            let mut ident_end = ident_start;
            while ident_end < len
                && (bytes[ident_end].is_ascii_alphanumeric()
                    || bytes[ident_end] == b'_'
                    || bytes[ident_end] == b'-')
            {
                ident_end += 1;
            }
            if ident_end == ident_start {
                out.push('#');
                i += 1;
                continue;
            }
            let name = &src[ident_start..ident_end];

            // Argumentlose Bausteine
            if name == "vakat" || name == "spaltenumbruch" {
                i = ident_end;
                continue;
            }

            // Optional (...) und/oder [...] nach dem Aufrufnamen
            let mut cursor = ident_end;
            let mut paren_args: Option<&str> = None;
            if cursor < len && bytes[cursor] == b'(' {
                if let Some(close_p) = find_matching_delim(bytes, cursor, b'(', b')') {
                    paren_args = Some(&src[cursor + 1..close_p]);
                    cursor = close_p + 1;
                }
            }
            let mut ws_cursor = cursor;
            while ws_cursor < len && matches!(bytes[ws_cursor], b' ' | b'\t') {
                ws_cursor += 1;
            }
            let mut bracket_body: Option<&str> = None;
            if ws_cursor < len && bytes[ws_cursor] == b'[' {
                if let Some(close_b) = find_matching_delim(bytes, ws_cursor, b'[', b']') {
                    bracket_body = Some(&src[ws_cursor + 1..close_b]);
                    cursor = close_b + 1;
                }
            }

            match name {
                "anker" => {
                    i = cursor;
                    continue;
                }
                "bild" => {
                    if let Some(args_raw) = paren_args {
                        let (pos, named) = parse_args(args_raw);
                        if let Some(p) = pos.first() {
                            let path = unquote(p);
                            let cap = get_named(&named, "unterschrift")
                                .or_else(|| get_named(&named, "text"))
                                .map(unwrap_content)
                                .unwrap_or_default();
                            out.push_str(&format_figure(&path, &cap));
                            i = cursor;
                            continue;
                        }
                    }
                }
                "vollbild" => {
                    if let Some(args_raw) = paren_args {
                        let (pos, _) = parse_args(args_raw);
                        if let Some(p) = pos.first() {
                            let path = unquote(p);
                            out.push_str(&format_figure(&path, ""));
                            if let Some(body) = bracket_body {
                                let inner = translate_prosa_for_pandoc(body, proof_mode, project_root);
                                let trimmed = inner.trim();
                                if !trimmed.is_empty() {
                                    out.push_str("\n\n");
                                    out.push_str(trimmed);
                                }
                            }
                            i = cursor;
                            continue;
                        }
                    }
                }
                "bildreihe" => {
                    if let Some(args_raw) = paren_args {
                        let mut parts = Vec::new();
                        for item in split_top_level_args(args_raw) {
                            let t = item.trim();
                            if t.starts_with('(') && t.ends_with(')') {
                                let sub = split_top_level_args(&t[1..t.len() - 1]);
                                if let Some(p) = sub.first() {
                                    let cap = sub.get(1).map(|c| unwrap_content(c)).unwrap_or_default();
                                    parts.push(format_figure(&unquote(p), &cap));
                                }
                            } else if t.starts_with('"') {
                                parts.push(format_figure(&unquote(t), ""));
                            }
                        }
                        out.push_str(&parts.join("\n\n"));
                        i = cursor;
                        continue;
                    }
                }
                "umfluss" => {
                    if let Some(args_raw) = paren_args {
                        let (pos, named) = parse_args(args_raw);
                        if let Some(p) = pos.first() {
                            let path = unquote(p);
                            let cap = get_named(&named, "text")
                                .map(unwrap_content)
                                .unwrap_or_default();
                            out.push_str(&format_figure(&path, &cap));
                            if let Some(body) = bracket_body {
                                out.push_str("\n\n");
                                out.push_str(
                                    translate_prosa_for_pandoc(body, proof_mode, project_root).trim(),
                                );
                            }
                            i = cursor;
                            continue;
                        }
                    }
                }
                "zweispaltig" | "ohne-einzug" | "einzug" | "tiny" | "scriptsize"
                | "footnotesize" | "small" | "large" | "Large" | "LARGE" | "huge" | "Huge"
                | "gesperrt" | "lang" => {
                    if let Some(body) = bracket_body {
                        out.push_str(&translate_prosa_for_pandoc(body, proof_mode, project_root));
                        i = cursor;
                        continue;
                    }
                }
                "infobox" => {
                    let title = paren_args
                        .and_then(|a| {
                            let (_, named) = parse_args(a);
                            get_named(&named, "titel").map(unwrap_content)
                        })
                        .unwrap_or_default();
                    if !title.is_empty() {
                        out.push_str(&format!("=== {title}\n\n"));
                    }
                    if let Some(body) = bracket_body {
                        out.push_str(
                            translate_prosa_for_pandoc(body, proof_mode, project_root).trim(),
                        );
                    }
                    i = cursor;
                    continue;
                }
                "csv-tabelle" => {
                    if let Some(args_raw) = paren_args {
                        let (pos, named) = parse_args(args_raw);
                        if let Some(p) = pos.first() {
                            let path = unquote(p);
                            let title = get_named(&named, "titel")
                                .map(unwrap_content)
                                .unwrap_or_default();
                            let delim = get_named(&named, "trenner")
                                .map(unquote)
                                .and_then(|s| s.chars().next())
                                .unwrap_or(';');
                            out.push_str(&render_csv_as_typst_table(
                                &path,
                                &title,
                                delim,
                                project_root,
                            ));
                            i = cursor;
                            continue;
                        }
                    }
                }
                "reg" => {
                    // Zweiter Block `[...]` gewinnt; sonst Content-Argument; sonst nichts
                    let rest_trim = src[cursor..].trim_start_matches([' ', '\t']);
                    let mut end_pos = cursor;
                    let mut visible = String::new();
                    if rest_trim.starts_with('[') {
                        let start_b = src.len() - src[cursor..].len()
                            + (src[cursor..].len() - rest_trim.len());
                        if let Some(cb) = find_matching_delim(bytes, start_b, b'[', b']') {
                            visible = translate_prosa_for_pandoc(
                                &src[start_b + 1..cb],
                                proof_mode,
                                project_root,
                            );
                            end_pos = cb + 1;
                        }
                    } else if let Some(b) = bracket_body {
                        visible = translate_prosa_for_pandoc(b, proof_mode, project_root);
                    }
                    out.push_str(&visible);
                    i = end_pos;
                    continue;
                }
                "ins" => {
                    if let Some(body) = bracket_body {
                        let inner = translate_prosa_for_pandoc(body, proof_mode, project_root);
                        if proof_mode {
                            out.push_str(&format!("[+ {inner} +]"));
                        } else {
                            out.push_str(&inner);
                        }
                        i = cursor;
                        continue;
                    }
                }
                "del" => {
                    if let Some(body) = bracket_body {
                        let inner = translate_prosa_for_pandoc(body, proof_mode, project_root);
                        if proof_mode {
                            out.push_str(&format!("[- {inner} -]"));
                        }
                        i = cursor;
                        continue;
                    }
                }
                "sub" => {
                    if let Some(old_body) = bracket_body {
                        // Zweites `[neu]` suchen
                        let mut c2 = cursor;
                        while c2 < len && matches!(bytes[c2], b' ' | b'\t') {
                            c2 += 1;
                        }
                        if c2 < len && bytes[c2] == b'[' {
                            if let Some(close2) = find_matching_delim(bytes, c2, b'[', b']') {
                                let old_txt = translate_prosa_for_pandoc(
                                    old_body,
                                    proof_mode,
                                    project_root,
                                );
                                let new_txt = translate_prosa_for_pandoc(
                                    &src[c2 + 1..close2],
                                    proof_mode,
                                    project_root,
                                );
                                if proof_mode {
                                    out.push_str(&format!("[- {old_txt} -] [+ {new_txt} +]"));
                                } else {
                                    out.push_str(&new_txt);
                                }
                                i = close2 + 1;
                                continue;
                            }
                        }
                    }
                }
                "mark" => {
                    if let Some(body) = bracket_body {
                        let inner = translate_prosa_for_pandoc(body, proof_mode, project_root);
                        if proof_mode {
                            out.push_str(&format!("*{inner}*"));
                        } else {
                            out.push_str(&inner);
                        }
                        i = cursor;
                        continue;
                    }
                }
                "notiz" => {
                    if let Some(body) = bracket_body {
                        if proof_mode {
                            let inner = translate_prosa_for_pandoc(body, proof_mode, project_root);
                            out.push_str(&format!("\n\n*[Notiz: {}]*\n\n", inner.trim()));
                        }
                        i = cursor;
                        continue;
                    }
                }
                _ => {}
            }
        }

        let ch = src[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }

    out.replace("image(\"/_sm_gen/", "image(\"_sm_gen/")
}

/// Schreibt generierte Staging-Assets (z. B. `_sm_gen/*.svg`) Traversal-sicher in `stage_dir`.
pub fn stage_pandoc_assets(
    stage_dir: &Path,
    assets: &HashMap<String, Vec<u8>>,
) -> Result<(), CoreError> {
    for (raw_rel, bytes) in assets {
        let norm = raw_rel.replace('\\', "/");
        let norm = norm.trim_start_matches('/');
        if norm.is_empty() {
            return Err(CoreError::InvalidPath(format!(
                "Leerer Asset-Pfad im Pandoc-Staging: '{raw_rel}'"
            )));
        }
        let rel_path = Path::new(norm);
        if !rel_path
            .components()
            .all(|c| matches!(c, Component::Normal(_)))
        {
            return Err(CoreError::InvalidPath(format!(
                "Unzulässiger Asset-Pfad im Pandoc-Staging: '{raw_rel}'"
            )));
        }
        let dest = stage_dir.join(rel_path);
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent).map_err(|source| CoreError::Io {
                path: parent.to_path_buf(),
                source,
            })?;
        }
        fs::write(&dest, bytes).map_err(|source| CoreError::Io { path: dest, source })?;
    }
    Ok(())
}

/// Exportiert vorverarbeitetes Prosa-Typst über Pandoc nach DOCX, EPUB, ODT oder HTML.
pub fn run_pandoc_export(req: &PandocExportRequest) -> Result<PandocExportResult, CoreError> {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let stage_dir = std::env::temp_dir().join(format!("sm_pandoc_{}_{}", std::process::id(), stamp));
    fs::create_dir_all(&stage_dir).map_err(|source| CoreError::Io {
        path: stage_dir.clone(),
        source,
    })?;

    stage_pandoc_assets(&stage_dir, &req.generated_assets)?;

    let translated =
        translate_prosa_for_pandoc(&req.typst_source, req.proof_mode, req.project_root.as_deref());
    let input_typ = stage_dir.join("input.typ");
    fs::write(&input_typ, translated.as_bytes()).map_err(|source| CoreError::Io {
        path: input_typ.clone(),
        source,
    })?;

    if let Some(parent) = req.output_path.parent() {
        if !parent.as_os_str().is_empty() && !parent.exists() {
            fs::create_dir_all(parent).map_err(|source| CoreError::Io {
                path: parent.to_path_buf(),
                source,
            })?;
        }
    }

    let mut args = vec![
        input_typ.to_string_lossy().into_owned(),
        "-f".to_string(),
        "typst".to_string(),
        "-t".to_string(),
        req.format.pandoc_target().to_string(),
        "-o".to_string(),
        req.output_path.to_string_lossy().into_owned(),
    ];

    let mut resource_paths: Vec<&Path> = vec![&stage_dir];
    if let Some(ref root) = req.project_root {
        resource_paths.push(root.as_path());
    }
    if let Ok(joined) = std::env::join_paths(resource_paths) {
        args.push(format!("--resource-path={}", joined.to_string_lossy()));
    }
    if !req.title.trim().is_empty() {
        args.push("--metadata".to_string());
        args.push(format!("title={}", req.title.trim()));
    }
    if !req.author.trim().is_empty() {
        args.push("--metadata".to_string());
        args.push(format!("author={}", req.author.trim()));
    }
    if !req.lang.trim().is_empty() {
        args.push("--metadata".to_string());
        args.push(format!("lang={}", req.lang.trim()));
    }
    if req.format == PandocFormat::Html {
        args.push("--standalone".to_string());
    }
    if let Some(ref bib) = req.bib_path {
        if bib.is_file() {
            args.push("--citeproc".to_string());
            args.push(format!("--bibliography={}", bib.to_string_lossy()));
            if let Some(ref csl) = req.csl_path {
                if csl.is_file() {
                    args.push(format!("--csl={}", csl.to_string_lossy()));
                }
            }
        }
    }
    if req.format == PandocFormat::Docx {
        if let Some(ref ref_doc) = req.reference_doc {
            if ref_doc.is_file() {
                args.push(format!("--reference-doc={}", ref_doc.to_string_lossy()));
            }
        }
    }
    if req.format == PandocFormat::Epub {
        if let Some(ref cover) = req.cover_image {
            if cover.is_file() {
                args.push(format!("--epub-cover-image={}", cover.to_string_lossy()));
            }
        }
    }

    let mut cmd = Command::new(&req.pandoc_binary);
    cmd.args(&args).current_dir(&stage_dir);
    configure_quiet_command(&mut cmd);

    let out = cmd.output();
    let _ = fs::remove_dir_all(&stage_dir);

    let out = out.map_err(|err| {
        CoreError::TypstCompile(format!("Pandoc konnte nicht gestartet werden: {err}"))
    })?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(CoreError::TypstCompile(format!(
            "Pandoc-Export fehlgeschlagen: {stderr}"
        )));
    }

    let stderr = String::from_utf8_lossy(&out.stderr);
    let warnings: Vec<String> = stderr
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect();
    let output_bytes = fs::metadata(&req.output_path)
        .map(|m| m.len())
        .unwrap_or(0);

    Ok(PandocExportResult {
        output_path: req.output_path.clone(),
        output_bytes,
        warnings,
    })
}
