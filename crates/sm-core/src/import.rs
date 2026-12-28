//! Dokument-Import (.docx, .odt, .html, .md, .dj) nach sauberem Prosa-Typst
//! sowie Struktur-Prüfung & Ein-Klick-Bereinigung (Spec 017).

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::error::CoreError;
use crate::media::{sanitize_filename, IMAGES_DIR_NAME};
use crate::quotes::convert_text_quotes;
use crate::tools::configure_quiet_command;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportResult {
    pub typst_content: String,
    pub extracted_images: Vec<String>,
    pub warnings: Vec<String>,
    pub used_pandoc: bool,
    pub source_format: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImportIssueKind {
    MultipleBlankLines,
    HardLineBreaks,
    MixedQuotes,
    EmptyHeadings,
    BrokenTables,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportIssue {
    pub kind: ImportIssueKind,
    pub count: usize,
    pub description: String,
    pub sample_line: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportAnalysis {
    pub issues: Vec<ImportIssue>,
    pub has_manual_bib: bool,
}

/// Konvertiert Djot-Quelltext (Altprojekte aus SchreibmaschinePY) nach sauberem Prosa-Typst.
pub fn convert_djot_to_prosa_typst(src: &str) -> String {
    let mut footnotes: HashMap<String, String> = HashMap::new();
    let fn_def_re = Regex::new(r"^\[\^([^\]]+)\]:\s*(.*)$").expect("valid regex");
    let mut body_lines: Vec<String> = Vec::new();
    let lines: Vec<&str> = src.lines().collect();
    let mut i = 0;

    while i < lines.len() {
        let line = lines[i];
        if let Some(caps) = fn_def_re.captures(line.trim_end()) {
            let key = caps[1].to_string();
            let mut text = caps[2].trim().to_string();
            i += 1;
            while i < lines.len() && (lines[i].starts_with("  ") || lines[i].starts_with('\t')) {
                if !text.is_empty() {
                    text.push(' ');
                }
                text.push_str(lines[i].trim());
                i += 1;
            }
            footnotes.insert(key, text);
            continue;
        }
        body_lines.push(line.to_string());
        i += 1;
    }

    let img_re = Regex::new(r"!\[([^\]]*)\]\(([^)]+)\)").expect("valid regex");
    let fn_ref_re = Regex::new(r"\[\^([^\]]+)\]").expect("valid regex");
    let heading_re = Regex::new(r"^(#{1,6})\s+(.*)$").expect("valid regex");

    let mut out_lines: Vec<String> = Vec::new();
    let mut in_no_indent = false;
    let mut in_indent = false;

    for raw_line in body_lines {
        let trimmed = raw_line.trim();
        if trimmed == "::: kein-einzug" || trimmed == ":::kein-einzug" {
            out_lines.push("#ohne-einzug[".to_string());
            in_no_indent = true;
            continue;
        }
        if trimmed == ":::" && in_no_indent {
            if in_indent {
                out_lines.push("]".to_string());
                in_indent = false;
            }
            out_lines.push("]".to_string());
            in_no_indent = false;
            continue;
        }

        if let Some(quote_rest) = trimmed.strip_prefix("> ") {
            if !in_indent {
                out_lines.push("#einzug[".to_string());
                in_indent = true;
            }
            let converted = convert_djot_inline(quote_rest, &img_re, &fn_ref_re, &footnotes);
            out_lines.push(converted);
            continue;
        } else if in_indent {
            out_lines.push("]".to_string());
            in_indent = false;
        }

        if let Some(caps) = heading_re.captures(trimmed) {
            let level = caps[1].len();
            let title = convert_djot_inline(caps[2].trim(), &img_re, &fn_ref_re, &footnotes);
            out_lines.push(format!("{} {title}", "=".repeat(level)));
            continue;
        }

        out_lines.push(convert_djot_inline(&raw_line, &img_re, &fn_ref_re, &footnotes));
    }

    if in_indent {
        out_lines.push("]".to_string());
    }
    if in_no_indent {
        out_lines.push("]".to_string());
    }

    clean_imported_typst(&out_lines.join("\n"))
}

fn convert_djot_inline(
    line: &str,
    img_re: &Regex,
    fn_ref_re: &Regex,
    footnotes: &HashMap<String, String>,
) -> String {
    let mut s = img_re
        .replace_all(line, |caps: &regex::Captures| {
            let cap = caps[1].trim();
            let path = caps[2].trim();
            if cap.is_empty() {
                format!("#bild(\"{path}\")")
            } else {
                format!("#bild(\"{path}\", text: [{cap}])")
            }
        })
        .into_owned();

    s = fn_ref_re
        .replace_all(&s, |caps: &regex::Captures| {
            let key = &caps[1];
            if let Some(note) = footnotes.get(key) {
                format!("#footnote[{note}]")
            } else {
                format!("#footnote[{key}]")
            }
        })
        .into_owned();
    s
}

/// Schlanker Rust-Fallback für Markdown ohne installiertes Pandoc.
pub fn convert_markdown_fallback(src: &str) -> String {
    let mut out = convert_djot_to_prosa_typst(src);
    let bold_re = Regex::new(r"\*\*([^*]+)\*\*").expect("valid regex");
    out = bold_re.replace_all(&out, "*$1*").into_owned();
    out
}

/// Schlanker Rust-Fallback für einfaches HTML ohne installiertes Pandoc.
pub fn convert_html_fallback(src: &str) -> String {
    let mut s = src.to_string();
    let script_re = Regex::new(r"(?is)<(script|style)[^>]*>.*?</(script|style)>").expect("valid regex");
    s = script_re.replace_all(&s, "").into_owned();
    for lvl in 1..=6 {
        let eq = "=".repeat(lvl);
        let re = Regex::new(&format!(r"(?is)<h{lvl}[^>]*>(.*?)</h{lvl}>")).expect("valid regex");
        s = re.replace_all(&s, format!("\n\n{eq} $1\n\n")).into_owned();
    }
    let strong_re = Regex::new(r"(?is)<(strong|b)[^>]*>(.*?)</(strong|b)>").expect("valid regex");
    s = strong_re.replace_all(&s, "*$2*").into_owned();
    let em_re = Regex::new(r"(?is)<(em|i)[^>]*>(.*?)</(em|i)>").expect("valid regex");
    s = em_re.replace_all(&s, "_$2_").into_owned();
    let li_re = Regex::new(r"(?is)<li[^>]*>(.*?)</li>").expect("valid regex");
    s = li_re.replace_all(&s, "\n- $1").into_owned();
    let p_re = Regex::new(r"(?is)</p\s*>|<br\s*/?>").expect("valid regex");
    s = p_re.replace_all(&s, "\n\n").into_owned();
    let tag_re = Regex::new(r"(?s)<[^>]+>").expect("valid regex");
    s = tag_re.replace_all(&s, "").into_owned();
    s = s
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&nbsp;", "\u{00A0}");
    clean_imported_typst(&s)
}

/// Bereinigt importiertes Typst (Pandoc-Layout-Müll, `#box`/`#block`-Hüllen, `[^fn]`, Leerzeilen).
pub fn clean_imported_typst(raw: &str) -> String {
    let mut s = raw.replace("\r\n", "\n").replace('\r', "\n");
    s = s.strip_prefix('\u{feff}').unwrap_or(&s).to_string();

    // Typst-`#figure(image("..."), caption: [...])` → `#bild("...", text: [...])`
    let fig_cap_re =
        Regex::new(r#"#figure\(\s*image\("([^"]+)"[^)]*\)\s*,\s*caption:\s*\[([^\]]*)\]\s*\)"#)
            .expect("valid regex");
    s = fig_cap_re
        .replace_all(&s, |caps: &regex::Captures| {
            format!("#bild(\"{}\", text: [{}])", &caps[1], caps[2].trim())
        })
        .into_owned();

    let fig_re = Regex::new(r#"#figure\(\s*image\("([^"]+)"[^)]*\)\s*\)"#).expect("valid regex");
    s = fig_re
        .replace_all(&s, |caps: &regex::Captures| format!("#bild(\"{}\")", &caps[1]))
        .into_owned();

    // Pandoc `#box[...]` / `#block[...]` entfernen (einmalige einfache Bereinigung)
    let box_re = Regex::new(r"#(?:box|block)(?:\([^)]*\))?\[([^\[\]]*)\]").expect("valid regex");
    for _ in 0..3 {
        let next = box_re.replace_all(&s, "$1").into_owned();
        if next == s {
            break;
        }
        s = next;
    }

    // Nummerierte Fußnoten-Referenzen (`[^fn7]: text` + `[^fn7]`) inline umwandeln
    let fn_def_re = Regex::new(r"(?m)^\[\^([^\]]+)\]:\s*(.+)$").expect("valid regex");
    let mut defs: HashMap<String, String> = HashMap::new();
    for caps in fn_def_re.captures_iter(&s) {
        defs.insert(caps[1].to_string(), caps[2].trim().to_string());
    }
    if !defs.is_empty() {
        s = fn_def_re.replace_all(&s, "").into_owned();
        let fn_ref_re = Regex::new(r"\[\^([^\]]+)\]").expect("valid regex");
        s = fn_ref_re
            .replace_all(&s, |caps: &regex::Captures| {
                let k = &caps[1];
                if let Some(body) = defs.get(k) {
                    format!("#footnote[{body}]")
                } else {
                    caps[0].to_string()
                }
            })
            .into_owned();
    }

    // Mehrfache Leerzeilen auf maximal eine reduzieren
    let blank_re = Regex::new(r"\n{3,}").expect("valid regex");
    s = blank_re.replace_all(&s, "\n\n").into_owned();
    s.trim().to_string() + "\n"
}

fn collect_extracted_media(
    media_dir: &Path,
    project_root: Option<&Path>,
    typst_src: &mut String,
) -> Vec<String> {
    let mut copied = Vec::new();
    let Some(root) = project_root else {
        return copied;
    };
    let target_dir = root.join(IMAGES_DIR_NAME);
    if !media_dir.is_dir() {
        return copied;
    }

    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        if let Ok(rd) = fs::read_dir(dir) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() {
                    walk(&p, out);
                } else if p.is_file() {
                    out.push(p);
                }
            }
        }
    }

    let mut files = Vec::new();
    walk(media_dir, &mut files);
    if files.is_empty() {
        return copied;
    }
    let _ = fs::create_dir_all(&target_dir);

    for src in files {
        let orig_name = src.file_name().and_then(|n| n.to_str()).unwrap_or("bild.png");
        let safe_name = sanitize_filename(orig_name);
        let mut dst = target_dir.join(&safe_name);
        let mut counter = 1usize;
        while dst.exists() {
            let stem = Path::new(&safe_name)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("bild");
            let ext = Path::new(&safe_name)
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or("png");
            dst = target_dir.join(format!("{stem}_{counter}.{ext}"));
            counter += 1;
        }
        if fs::copy(&src, &dst).is_ok() {
            let rel = format!(
                "{IMAGES_DIR_NAME}/{}",
                dst.file_name().and_then(|n| n.to_str()).unwrap_or(&safe_name)
            );
            let old_rel = src
                .to_string_lossy()
                .replace('\\', "/");
            if typst_src.contains(&old_rel) {
                *typst_src = typst_src.replace(&old_rel, &rel);
            }
            // Auch relative Medienpfade wie `media/image1.png` umschreiben
            if let Some(fname) = src.file_name().and_then(|n| n.to_str()) {
                let media_re = Regex::new(&format!(
                    r#"(?:[^\s"']*[\\/])?{}"#,
                    regex::escape(fname)
                ))
                .ok();
                if let Some(re) = media_re {
                    *typst_src = re.replace_all(typst_src, rel.as_str()).into_owned();
                }
            }
            copied.push(rel);
        }
    }
    copied
}

/// Importiert `.docx`, `.odt`, `.html`, `.md` oder `.dj` und bereinigt das Ergebnis zu Prosa-Typst.
pub fn import_document(
    source_path: &Path,
    project_root: Option<&Path>,
    pandoc_binary: Option<&Path>,
) -> Result<ImportResult, CoreError> {
    if !source_path.is_file() {
        return Err(CoreError::InvalidPath(format!(
            "Import-Datei nicht gefunden: '{}'",
            source_path.display()
        )));
    }
    let ext = source_path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    let mut warnings = Vec::new();
    let mut extracted_images = Vec::new();

    if ext == "dj" || ext == "djot" {
        let raw = fs::read_to_string(source_path).map_err(|source| CoreError::Io {
            path: source_path.to_path_buf(),
            source,
        })?;
        return Ok(ImportResult {
            typst_content: convert_djot_to_prosa_typst(&raw),
            extracted_images,
            warnings,
            used_pandoc: false,
            source_format: "djot".to_string(),
        });
    }

    let pandoc_from = match ext.as_str() {
        "docx" => Some("docx"),
        "odt" => Some("odt"),
        "html" | "htm" => Some("html"),
        "md" | "markdown" => Some("markdown"),
        _ => None,
    };

    let Some(from_fmt) = pandoc_from else {
        return Err(CoreError::InvalidPath(format!(
            "Nicht unterstütztes Importformat '.{ext}'. Erlaubt: .docx, .odt, .html, .md, .dj."
        )));
    };

    if let Some(pandoc) = pandoc_binary {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let media_dir =
            std::env::temp_dir().join(format!("sm_imp_media_{}_{}", std::process::id(), stamp));
        let mut cmd = Command::new(pandoc);
        cmd.arg(source_path)
            .arg("-f")
            .arg(from_fmt)
            .arg("-t")
            .arg("typst")
            .arg("--wrap=none")
            .arg(format!("--extract-media={}", media_dir.to_string_lossy()));
        configure_quiet_command(&mut cmd);

        if let Ok(out) = cmd.output() {
            if out.status.success() {
                let mut content = String::from_utf8_lossy(&out.stdout).into_owned();
                extracted_images = collect_extracted_media(&media_dir, project_root, &mut content);
                let _ = fs::remove_dir_all(&media_dir);
                let stderr = String::from_utf8_lossy(&out.stderr);
                for line in stderr.lines().map(str::trim).filter(|l| !l.is_empty()) {
                    warnings.push(line.to_string());
                }
                return Ok(ImportResult {
                    typst_content: clean_imported_typst(&content),
                    extracted_images,
                    warnings,
                    used_pandoc: true,
                    source_format: ext,
                });
            }
            let _ = fs::remove_dir_all(&media_dir);
            let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
            if matches!(ext.as_str(), "docx" | "odt") {
                return Err(CoreError::TypstCompile(format!(
                    "Pandoc-Import fehlgeschlagen: {stderr}"
                )));
            }
            warnings.push(format!("Pandoc fehlgeschlagen, Rust-Fallback genutzt: {stderr}"));
        }
    } else if matches!(ext.as_str(), "docx" | "odt") {
        return Err(CoreError::InvalidPath(
            "Für den Import von .docx- und .odt-Dateien wird Pandoc benötigt (optionales Werkzeug)."
                .to_string(),
        ));
    }

    // Schlanker Rust-Fallback für Markdown / HTML
    let raw = fs::read_to_string(source_path).map_err(|source| CoreError::Io {
        path: source_path.to_path_buf(),
        source,
    })?;
    let converted = if matches!(ext.as_str(), "html" | "htm") {
        convert_html_fallback(&raw)
    } else {
        convert_markdown_fallback(&raw)
    };

    Ok(ImportResult {
        typst_content: converted,
        extracted_images,
        warnings,
        used_pandoc: false,
        source_format: ext,
    })
}

/// Analysiert importiertes Prosa-Typst auf typische Struktur-Altlasten.
pub fn analyze_import_structure(content: &str, quote_style: &str) -> ImportAnalysis {
    let mut issues = Vec::new();
    let lines: Vec<&str> = content.lines().collect();

    // 1. Mehrfache Leerzeilen
    let mut blank_runs = 0usize;
    let mut first_blank_line = None;
    let mut cur_blanks = 0usize;
    for (idx, line) in lines.iter().enumerate() {
        if line.trim().is_empty() {
            cur_blanks += 1;
            if cur_blanks == 2 {
                blank_runs += 1;
                if first_blank_line.is_none() {
                    first_blank_line = Some(idx + 1);
                }
            }
        } else {
            cur_blanks = 0;
        }
    }
    if blank_runs > 0 {
        issues.push(ImportIssue {
            kind: ImportIssueKind::MultipleBlankLines,
            count: blank_runs,
            description: format!("{blank_runs} mehrfache Leerzeilen-Blöcke gefunden."),
            sample_line: first_blank_line,
        });
    }

    // 2. Harte Zeilenumbrüche mitten im Fließtext-Absatz
    let mut hard_breaks = 0usize;
    let mut first_hard = None;
    for i in 0..lines.len().saturating_sub(1) {
        let a = lines[i].trim();
        let b = lines[i + 1].trim();
        if a.is_empty() || b.is_empty() {
            continue;
        }
        let is_struct = |l: &str| {
            l.starts_with('=')
                || l.starts_with('-')
                || l.starts_with('+')
                || l.starts_with('#')
                || l.starts_with(']')
                || l.starts_with("```")
                || l.starts_with('/')
        };
        if !is_struct(a) && !is_struct(b) && !a.ends_with(['.', '!', '?', ':', ']', ')']) {
            hard_breaks += 1;
            if first_hard.is_none() {
                first_hard = Some(i + 1);
            }
        }
    }
    if hard_breaks > 0 {
        issues.push(ImportIssue {
            kind: ImportIssueKind::HardLineBreaks,
            count: hard_breaks,
            description: format!("{hard_breaks} harte Zeilenumbrüche mitten im Absatz."),
            sample_line: first_hard,
        });
    }

    // 3. Uneinheitliche / gerade Anführungszeichen
    let straight_quotes = content.matches('"').count();
    let quote_report = crate::quotes::analyze_quotes(content, Some("de"), Some(quote_style));
    let mixed = straight_quotes + quote_report.unclosed.len();
    if mixed > 0 {
        issues.push(ImportIssue {
            kind: ImportIssueKind::MixedQuotes,
            count: mixed,
            description: format!("{straight_quotes} gerade Anführungszeichen (\"…\") gefunden."),
            sample_line: None,
        });
    }

    // 4. Leere Überschriften (`= `, `== `)
    let empty_re = Regex::new(r"^=+\s*$").expect("valid regex");
    let mut empty_h = 0usize;
    let mut first_eh = None;
    for (idx, line) in lines.iter().enumerate() {
        if empty_re.is_match(line.trim()) {
            empty_h += 1;
            if first_eh.is_none() {
                first_eh = Some(idx + 1);
            }
        }
    }
    if empty_h > 0 {
        issues.push(ImportIssue {
            kind: ImportIssueKind::EmptyHeadings,
            count: empty_h,
            description: format!("{empty_h} leere Überschriftenzeilen gefunden."),
            sample_line: first_eh,
        });
    }

    // 5. Kaputte Markdown-/ASCII-Tabellen (`| a | b |`)
    let mut pipe_rows = 0usize;
    let mut first_pipe = None;
    for (idx, line) in lines.iter().enumerate() {
        let t = line.trim();
        if t.starts_with('|') && t.ends_with('|') && t.matches('|').count() >= 3 {
            pipe_rows += 1;
            if first_pipe.is_none() {
                first_pipe = Some(idx + 1);
            }
        }
    }
    if pipe_rows >= 2 {
        issues.push(ImportIssue {
            kind: ImportIssueKind::BrokenTables,
            count: pipe_rows,
            description: format!("{pipe_rows} Pipe-Tabellenzeilen (Markdown) gefunden."),
            sample_line: first_pipe,
        });
    }

    let has_manual_bib = crate::bib::detect_manual_bib_section(content).is_some();
    ImportAnalysis {
        issues,
        has_manual_bib,
    }
}

/// Behebt ausgewählte Import-Strukturprobleme und gibt den bereinigten Text zurück.
pub fn fix_import_issues(
    content: &str,
    issue_kinds: &[ImportIssueKind],
    quote_style: &str,
) -> String {
    let mut text = content.replace("\r\n", "\n").replace('\r', "\n");

    if issue_kinds.contains(&ImportIssueKind::EmptyHeadings) {
        let empty_re = Regex::new(r"(?m)^=+\s*\n?").expect("valid regex");
        text = empty_re.replace_all(&text, "").into_owned();
    }

    if issue_kinds.contains(&ImportIssueKind::BrokenTables) {
        let sep_re = Regex::new(r"^\|[\s:\-|]+\|$").expect("valid regex");
        let lines: Vec<&str> = text.lines().collect();
        let mut out = Vec::with_capacity(lines.len());
        let mut i = 0;
        while i < lines.len() {
            let t = lines[i].trim();
            if t.starts_with('|') && t.ends_with('|') && t.matches('|').count() >= 3 {
                let mut rows: Vec<Vec<String>> = Vec::new();
                while i < lines.len() {
                    let row_t = lines[i].trim();
                    if !(row_t.starts_with('|') && row_t.ends_with('|')) {
                        break;
                    }
                    if sep_re.is_match(row_t) {
                        i += 1;
                        continue;
                    }
                    let cells: Vec<String> = row_t[1..row_t.len() - 1]
                        .split('|')
                        .map(|c| c.trim().replace(']', "\\]"))
                        .collect();
                    rows.push(cells);
                    i += 1;
                }
                if !rows.is_empty() {
                    let cols = rows.iter().map(|r| r.len()).max().unwrap_or(1);
                    out.push(format!("#table(columns: {cols},"));
                    for row in rows {
                        let padded: Vec<String> = (0..cols)
                            .map(|c| format!("[{}]", row.get(c).map(String::as_str).unwrap_or("")))
                            .collect();
                        out.push(format!("  {},", padded.join(", ")));
                    }
                    out.push(")".to_string());
                }
                continue;
            }
            out.push(lines[i].to_string());
            i += 1;
        }
        text = out.join("\n");
    }

    if issue_kinds.contains(&ImportIssueKind::HardLineBreaks) {
        let lines: Vec<&str> = text.lines().collect();
        let mut out: Vec<String> = Vec::with_capacity(lines.len());
        let is_struct = |l: &str| {
            let t = l.trim();
            t.is_empty()
                || t.starts_with('=')
                || t.starts_with('-')
                || t.starts_with('+')
                || t.starts_with('#')
                || t.starts_with(']')
                || t.starts_with(')')
                || t.starts_with("```")
                || t.starts_with('/')
        };
        for line in lines {
            if let Some(prev) = out.last_mut() {
                let prev_trim = prev.trim();
                if !is_struct(prev_trim)
                    && !is_struct(line)
                    && !prev_trim.ends_with(['.', '!', '?', ':', ']', ')'])
                {
                    prev.push(' ');
                    prev.push_str(line.trim());
                    continue;
                }
            }
            out.push(line.to_string());
        }
        text = out.join("\n");
    }

    if issue_kinds.contains(&ImportIssueKind::MixedQuotes) {
        let (converted, _) = convert_text_quotes(&text, quote_style);
        text = converted;
    }

    if issue_kinds.contains(&ImportIssueKind::MultipleBlankLines) {
        let blank_re = Regex::new(r"\n{3,}").expect("valid regex");
        text = blank_re.replace_all(&text, "\n\n").into_owned();
    }

    text
}
