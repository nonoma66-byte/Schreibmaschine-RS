use std::collections::{BTreeMap, HashMap};
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;
use serde::{Deserialize, Serialize};
use zip::ZipArchive;

use crate::error::CoreError;
use crate::preset::{load_preset, Preset};
use crate::settings::validate_id;

const TWIPS_PER_MM: f64 = 56.692913;
const ALLOWED_TEMPLATE_MEDIA_EXTS: &[&str] = &["png", "jpg", "jpeg", "svg", "webp", "gif", "bmp"];
const MAX_MEDIA_FILE_BYTES: u64 = 25 * 1024 * 1024;
const MAX_XML_ENTRY_BYTES: u64 = 16 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WordMarginsMm {
    pub left: f64,
    pub right: f64,
    pub top: f64,
    pub bottom: f64,
    pub header: f64,
    pub footer: f64,
}

impl Default for WordMarginsMm {
    fn default() -> Self {
        Self {
            left: 25.0,
            right: 20.0,
            top: 45.0,
            bottom: 20.0,
            header: 12.5,
            footer: 12.5,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractedWordTemplateInfo {
    pub slug: String,
    pub preset_id: String,
    pub name: String,
    pub template_dir: String,
    pub template_path: String,
    pub preset_path: String,
    pub media_files: Vec<String>,
    pub header_lines: Vec<String>,
    pub footer_columns: Vec<String>,
    pub font_name: Option<String>,
    pub font_size_pt: f64,
    pub margins_mm: WordMarginsMm,
    pub din5008_form: String,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WordTemplateSummary {
    pub slug: String,
    pub preset_id: String,
    pub name: String,
    pub description: String,
    pub template_path: String,
    pub preset_path: String,
    pub media_count: usize,
}

fn round_1(val: f64) -> f64 {
    (val * 10.0).round() / 10.0
}

fn slugify_template_name(raw: &str) -> String {
    let mut out = String::new();
    let mut prev_sep = false;
    for ch in raw.trim().to_lowercase().chars() {
        let mapped = match ch {
            'ä' => "ae",
            'ö' => "oe",
            'ü' => "ue",
            'ß' => "ss",
            _ => {
                if ch.is_ascii_alphanumeric() {
                    out.push(ch);
                    prev_sep = false;
                } else if !out.is_empty() && !prev_sep {
                    out.push('_');
                    prev_sep = true;
                }
                continue;
            }
        };
        out.push_str(mapped);
        prev_sep = false;
    }
    let trimmed = out.trim_matches('_').to_string();
    if trimmed.is_empty() {
        "word_brief".to_string()
    } else {
        trimmed.chars().take(48).collect()
    }
}

fn sanitize_media_filename(name: &str) -> String {
    let base = name.rsplit(['/', '\\']).next().unwrap_or(name);
    let stem_and_ext = base.rsplit_once('.');
    let (stem, ext) = match stem_and_ext {
        Some((s, e)) => (s, e.to_ascii_lowercase()),
        None => (base, String::new()),
    };
    let clean_stem: String = stem
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let clean_stem = clean_stem.trim_matches('_');
    let final_stem = if clean_stem.is_empty() {
        "grafik"
    } else {
        clean_stem
    };
    if ext.is_empty() {
        final_stem.to_string()
    } else {
        format!("{final_stem}.{ext}")
    }
}

/// Escaped einen beliebigen Text sicher als Typst-String-Literal (inkl. Anführungszeichen).
pub fn typst_str_literal(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\r' => {}
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn attr_val(el: &BytesStart<'_>, name: &str) -> Option<String> {
    let local_target = name.rsplit(':').next().unwrap_or(name);
    for attr in el.attributes().flatten() {
        let key_bytes = attr.key.as_ref();
        let key = std::str::from_utf8(key_bytes).unwrap_or_default();
        let local_key = key.rsplit(':').next().unwrap_or(key);
        if key == name || local_key == local_target {
            if let Ok(v) = attr.unescape_value() {
                return Some(v.into_owned());
            }
        }
    }
    None
}

fn is_local_name(raw_name: &[u8], target: &str) -> bool {
    let s = std::str::from_utf8(raw_name).unwrap_or_default();
    s == target || s.rsplit(':').next() == Some(target)
}

fn read_zip_text(archive: &mut ZipArchive<File>, entry_name: &str) -> Option<String> {
    let entry = archive.by_name(entry_name).ok()?;
    if entry.size() > MAX_XML_ENTRY_BYTES {
        return None;
    }
    let mut buf = Vec::new();
    if entry.take(MAX_XML_ENTRY_BYTES).read_to_end(&mut buf).is_err() {
        return None;
    }
    String::from_utf8(buf).ok()
}

fn normalize_word_part_path(base_dir: &str, target: &str) -> String {
    let t = target.replace('\\', "/");
    let raw = if let Some(stripped) = t.strip_prefix('/') {
        stripped.to_string()
    } else if base_dir.is_empty() {
        t
    } else {
        format!("{base_dir}/{t}")
    };
    let mut parts: Vec<&str> = Vec::new();
    for seg in raw.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    parts.join("/")
}

fn parse_rels_xml(xml: &str, base_dir: &str) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) | Ok(Event::Empty(ref e)) => {
                if is_local_name(e.name().as_ref(), "Relationship") {
                    if let (Some(id), Some(target)) = (attr_val(e, "Id"), attr_val(e, "Target")) {
                        if !target.contains("://") {
                            map.insert(id, normalize_word_part_path(base_dir, &target));
                        }
                    }
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        buf.clear();
    }
    map
}

#[derive(Default)]
struct DocXmlInfo {
    margins: WordMarginsMm,
    header_refs: Vec<(String, String)>, // (type, r_id)
    footer_refs: Vec<(String, String)>, // (type, r_id)
}

fn parse_document_xml(xml: &str) -> DocXmlInfo {
    let mut info = DocXmlInfo::default();
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    let mut buf = Vec::new();

    let parse_mm = |val: Option<String>, fallback: f64| -> f64 {
        let Some(v) = val else {
            return fallback;
        };
        let Ok(twips) = v.trim().parse::<f64>() else {
            return fallback;
        };
        let mm = twips / TWIPS_PER_MM;
        if (0.0..=150.0).contains(&mm) {
            round_1(mm)
        } else {
            fallback
        }
    };

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) | Ok(Event::Empty(ref e)) => {
                if is_local_name(e.name().as_ref(), "pgMar") {
                    info.margins.left = parse_mm(attr_val(e, "left"), info.margins.left);
                    info.margins.right = parse_mm(attr_val(e, "right"), info.margins.right);
                    info.margins.top = parse_mm(attr_val(e, "top"), info.margins.top);
                    info.margins.bottom = parse_mm(attr_val(e, "bottom"), info.margins.bottom);
                    info.margins.header = parse_mm(attr_val(e, "header"), info.margins.header);
                    info.margins.footer = parse_mm(attr_val(e, "footer"), info.margins.footer);
                } else if is_local_name(e.name().as_ref(), "headerReference") {
                    if let Some(rid) = attr_val(e, "r:id") {
                        let kind = attr_val(e, "w:type").unwrap_or_else(|| "default".to_string());
                        info.header_refs.push((kind, rid));
                    }
                } else if is_local_name(e.name().as_ref(), "footerReference") {
                    if let Some(rid) = attr_val(e, "r:id") {
                        let kind = attr_val(e, "w:type").unwrap_or_else(|| "default".to_string());
                        info.footer_refs.push((kind, rid));
                    }
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        buf.clear();
    }
    info
}

fn parse_styles_xml(xml: &str) -> (Option<String>, f64) {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    let mut buf = Vec::new();
    let mut in_doc_defaults = false;
    let mut in_normal_style = false;
    let mut default_font: Option<String> = None;
    let mut default_size: Option<f64> = None;
    let mut normal_font: Option<String> = None;
    let mut normal_size: Option<f64> = None;

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => {
                if is_local_name(e.name().as_ref(), "docDefaults") {
                    in_doc_defaults = true;
                } else if is_local_name(e.name().as_ref(), "style") {
                    let is_normal = attr_val(e, "w:styleId")
                        .map(|s| s.eq_ignore_ascii_case("Normal"))
                        .unwrap_or(false)
                        || attr_val(e, "w:default")
                            .map(|s| s == "1" || s.eq_ignore_ascii_case("true"))
                            .unwrap_or(false);
                    if is_normal {
                        in_normal_style = true;
                    }
                } else if is_local_name(e.name().as_ref(), "rFonts") {
                    let font = attr_val(e, "w:ascii")
                        .or_else(|| attr_val(e, "w:hAnsi"))
                        .or_else(|| attr_val(e, "w:cs"))
                        .map(|f| f.trim().to_string())
                        .filter(|f| !f.is_empty());
                    if in_normal_style && normal_font.is_none() {
                        normal_font = font;
                    } else if in_doc_defaults && default_font.is_none() {
                        default_font = font;
                    }
                } else if is_local_name(e.name().as_ref(), "sz") {
                    let sz = attr_val(e, "w:val")
                        .and_then(|v| v.trim().parse::<f64>().ok())
                        .map(|hp| round_1(hp / 2.0))
                        .filter(|pt| (6.0..=48.0).contains(pt));
                    if in_normal_style && normal_size.is_none() {
                        normal_size = sz;
                    } else if in_doc_defaults && default_size.is_none() {
                        default_size = sz;
                    }
                }
            }
            Ok(Event::Empty(ref e)) => {
                if is_local_name(e.name().as_ref(), "rFonts") {
                    let font = attr_val(e, "w:ascii")
                        .or_else(|| attr_val(e, "w:hAnsi"))
                        .or_else(|| attr_val(e, "w:cs"))
                        .map(|f| f.trim().to_string())
                        .filter(|f| !f.is_empty());
                    if in_normal_style && normal_font.is_none() {
                        normal_font = font;
                    } else if in_doc_defaults && default_font.is_none() {
                        default_font = font;
                    }
                } else if is_local_name(e.name().as_ref(), "sz") {
                    let sz = attr_val(e, "w:val")
                        .and_then(|v| v.trim().parse::<f64>().ok())
                        .map(|hp| round_1(hp / 2.0))
                        .filter(|pt| (6.0..=48.0).contains(pt));
                    if in_normal_style && normal_size.is_none() {
                        normal_size = sz;
                    } else if in_doc_defaults && default_size.is_none() {
                        default_size = sz;
                    }
                }
            }
            Ok(Event::End(ref e)) => {
                if is_local_name(e.name().as_ref(), "docDefaults") {
                    in_doc_defaults = false;
                } else if is_local_name(e.name().as_ref(), "style") {
                    in_normal_style = false;
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        buf.clear();
    }

    (
        normal_font.or(default_font),
        normal_size.or(default_size).unwrap_or(10.5),
    )
}

#[derive(Default)]
struct PartXmlInfo {
    lines: Vec<String>,
    table_cells: Vec<String>,
    image_rids: Vec<String>,
}

fn parse_header_footer_xml(xml: &str) -> PartXmlInfo {
    let mut info = PartXmlInfo::default();
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(false);
    let mut buf = Vec::new();
    let mut in_text = false;
    let mut in_cell = false;
    let mut cur_line = String::new();
    let mut cur_cell_lines: Vec<String> = Vec::new();

    let flush_line = |cur_line: &mut String,
                      in_cell: bool,
                      cur_cell_lines: &mut Vec<String>,
                      all_lines: &mut Vec<String>| {
        let trimmed = cur_line.trim().to_string();
        cur_line.clear();
        if !trimmed.is_empty() {
            all_lines.push(trimmed.clone());
            if in_cell {
                cur_cell_lines.push(trimmed);
            }
        }
    };

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => {
                let name = e.name();
                if is_local_name(name.as_ref(), "tc") {
                    in_cell = true;
                    cur_cell_lines.clear();
                } else if is_local_name(name.as_ref(), "t") {
                    in_text = true;
                } else if is_local_name(name.as_ref(), "br") {
                    flush_line(&mut cur_line, in_cell, &mut cur_cell_lines, &mut info.lines);
                } else if is_local_name(name.as_ref(), "tab") {
                    if !cur_line.ends_with(' ') && !cur_line.is_empty() {
                        cur_line.push(' ');
                    }
                } else if is_local_name(name.as_ref(), "blip") {
                    if let Some(rid) = attr_val(e, "r:embed") {
                        info.image_rids.push(rid);
                    }
                } else if is_local_name(name.as_ref(), "imagedata") {
                    if let Some(rid) = attr_val(e, "r:id") {
                        info.image_rids.push(rid);
                    }
                }
            }
            Ok(Event::Empty(ref e)) => {
                let name = e.name();
                if is_local_name(name.as_ref(), "br") {
                    flush_line(&mut cur_line, in_cell, &mut cur_cell_lines, &mut info.lines);
                } else if is_local_name(name.as_ref(), "tab") {
                    if !cur_line.ends_with(' ') && !cur_line.is_empty() {
                        cur_line.push(' ');
                    }
                } else if is_local_name(name.as_ref(), "blip") {
                    if let Some(rid) = attr_val(e, "r:embed") {
                        info.image_rids.push(rid);
                    }
                } else if is_local_name(name.as_ref(), "imagedata") {
                    if let Some(rid) = attr_val(e, "r:id") {
                        info.image_rids.push(rid);
                    }
                }
            }
            Ok(Event::Text(ref e)) => {
                if in_text {
                    if let Ok(t) = e.unescape() {
                        cur_line.push_str(&t);
                    }
                }
            }
            Ok(Event::End(ref e)) => {
                let name = e.name();
                if is_local_name(name.as_ref(), "t") {
                    in_text = false;
                } else if is_local_name(name.as_ref(), "p") {
                    flush_line(&mut cur_line, in_cell, &mut cur_cell_lines, &mut info.lines);
                } else if is_local_name(name.as_ref(), "tc") {
                    flush_line(&mut cur_line, in_cell, &mut cur_cell_lines, &mut info.lines);
                    let cell_text = cur_cell_lines.join("\n").trim().to_string();
                    if !cell_text.is_empty() {
                        info.table_cells.push(cell_text);
                    }
                    cur_cell_lines.clear();
                    in_cell = false;
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        buf.clear();
    }

    flush_line(&mut cur_line, in_cell, &mut cur_cell_lines, &mut info.lines);
    info
}

fn infer_font_family_key(font_name: Option<&str>) -> &'static str {
    let Some(name) = font_name else {
        return "sans";
    };
    let lower = name.to_ascii_lowercase();
    if lower.contains("mono") || lower.contains("courier") || lower.contains("consolas") {
        "mono"
    } else if lower.contains("times")
        || lower.contains("garamond")
        || lower.contains("georgia")
        || lower.contains("palatino")
        || lower.contains("cambria")
        || lower.contains("libertinus serif")
        || lower.contains("serif") && !lower.contains("sans")
    {
        "serif"
    } else {
        "sans"
    }
}

fn pick_primary_part(
    refs: &[(String, String)],
    rels: &BTreeMap<String, String>,
    fallback_parts: &[String],
) -> Option<String> {
    if let Some((_, rid)) = refs.iter().find(|(kind, _)| kind == "first") {
        if let Some(target) = rels.get(rid) {
            return Some(target.clone());
        }
    }
    if let Some((_, rid)) = refs.iter().find(|(kind, _)| kind == "default") {
        if let Some(target) = rels.get(rid) {
            return Some(target.clone());
        }
    }
    if let Some((_, rid)) = refs.first() {
        if let Some(target) = rels.get(rid) {
            return Some(target.clone());
        }
    }
    fallback_parts.first().cloned()
}

fn typst_str_array(items: &[String]) -> String {
    match items.len() {
        0 => "()".to_string(),
        1 => format!("({},)", typst_str_literal(&items[0])),
        _ => format!(
            "({})",
            items
                .iter()
                .map(|s| typst_str_literal(s))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

fn generate_typst_letter_template(
    font_name: Option<&str>,
    header_lines: &[String],
    footer_columns: &[String],
    header_logo_file: Option<&str>,
    footer_logo_file: Option<&str>,
) -> String {
    let mut fonts: Vec<String> = Vec::new();
    if let Some(fn_name) = font_name {
        let clean = fn_name.trim();
        if !clean.is_empty() {
            fonts.push(typst_str_literal(clean));
        }
    }
    for fb in ["Libertinus Sans", "Noto Sans", "Calibri", "Arial", "Libertinus Serif"] {
        let lit = typst_str_literal(fb);
        if !fonts.contains(&lit) {
            fonts.push(lit);
        }
    }
    let fonts_tuple = format!("({})", fonts.join(", "));

    let header_lines_typ = typst_str_array(header_lines);
    let footer_cols_typ = typst_str_array(footer_columns);

    let default_header_logo = match header_logo_file {
        Some(f) => typst_str_literal(&format!("/template_media/{f}")),
        None => "none".to_string(),
    };
    let default_footer_logo = match footer_logo_file {
        Some(f) => typst_str_literal(&format!("/template_media/{f}")),
        None => "none".to_string(),
    };

    format!(
        r#"// =============================================================================
// Schreibmaschine RS — Extrahierte Word-Briefvorlage (Spec 018)
// Diese Typst-Vorlage ist reiner, editierbarer Klartext.
// =============================================================================

#let _cfg = json(bytes(sys.inputs.at("config", default: "{{}}")))
#let _page = _cfg.at("page", default: (:))
#let _typo = _cfg.at("typography", default: (:))
#let _letter_raw = _cfg.at("letter", default: none)
#let _letter = if _letter_raw == none {{ (:) }} else {{ _letter_raw }}

#let din5008_form = _page.at("din5008_form", default: "B")
#let din5008_fold_marks = _page.at("din5008_fold_marks", default: true)
#let margin_inside = _page.at("margin_inside_mm", default: 25.0) * 1mm
#let margin_outside = _page.at("margin_outside_mm", default: 20.0) * 1mm
#let margin_top = _page.at("margin_top_mm", default: 45.0) * 1mm
#let margin_bottom = _page.at("margin_bottom_mm", default: 20.0) * 1mm

#let font_size = _typo.at("font_size_pt", default: 10.5) * 1pt
#let line_leading = _typo.at("line_leading_em", default: 0.60) * 1em
#let doc_lang = _typo.at("lang", default: "de")
#let use_justify = _typo.at("justify", default: false)

#let _tpl_header_lines = {header_lines_typ}.filter(s => s != none and s != "")
#let _tpl_footer_cols = {footer_cols_typ}.filter(s => s != none and s != "")
#let _tpl_header_logo = {default_header_logo}
#let _tpl_footer_logo = {default_footer_logo}

#let _eff_logo = {{
  let lp = _letter.at("logo_path", default: "")
  if lp != "" {{ lp }} else {{ _tpl_header_logo }}
}}
#let _eff_name = _letter.at("name", default: "")
#let _eff_return = _letter.at("return_address", default: "")
#let _eff_sender = _letter.at("sender_block", default: "")
#let _eff_phone = _letter.at("phone", default: "")
#let _eff_email = _letter.at("email", default: "")
#let _eff_recipient = _letter.at("recipient", default: "")
#let _eff_date = _letter.at("date", default: "")
#let _eff_subject = _letter.at("subject", default: "")
#let _eff_your_ref = _letter.at("your_ref", default: "")
#let _eff_our_ref = _letter.at("our_ref", default: "")
#let _eff_attachments = _letter.at("attachments", default: "")
#let _eff_sig = _letter.at("signature_path", default: "")
#let _show_guide = _letter.at("show_window_guide", default: false)
#let _eff_footer_cols = {{
  let fc = _letter.at("footer_columns", default: ()).filter(s => s.trim() != "")
  if fc.len() > 0 {{ fc }} else {{ _tpl_footer_cols }}
}}

#let _letter_bg = context {{
  if here().page() == 1 {{
    if din5008_fold_marks {{
      let y1 = if din5008_form == "A" {{ 87mm }} else {{ 105mm }}
      let y2 = if din5008_form == "A" {{ 192mm }} else {{ 210mm }}
      place(top + left, dx: 4mm, dy: y1, line(length: 4mm, stroke: 0.4pt + luma(140)))
      place(top + left, dx: 4mm, dy: 148.5mm, line(length: 6mm, stroke: 0.4pt + luma(120)))
      place(top + left, dx: 4mm, dy: y2, line(length: 4mm, stroke: 0.4pt + luma(140)))
    }}

    // Briefkopf oberhalb des Anschriftenfelds
    let head_h = calc.max(12mm, margin_top - 10mm)
    place(
      top + left,
      dx: margin_inside,
      dy: 7mm,
      block(
        width: 210mm - margin_inside - margin_outside,
        height: head_h,
        [
          #grid(
            columns: (auto, 1fr),
            column-gutter: 8mm,
            align: (left + horizon, right + horizon),
            [
              #if _eff_logo != none and _eff_logo != "" [
                #image(_eff_logo, height: calc.min(18mm, head_h))
              ]
            ],
            [
              #if _eff_name != "" [
                #text(size: 11pt, weight: "bold", fill: luma(35), _eff_name)
              ] else if _tpl_header_lines.len() > 0 [
                #set text(size: 8.5pt, fill: luma(65))
                #for hl in _tpl_header_lines [
                  #hl \
                ]
              ]
            ],
          )
        ],
      ),
    )
  }}
}}

#let _letter_fg = context {{
  if here().page() == 1 and _show_guide {{
    let wy = if din5008_form == "A" {{ 27mm }} else {{ 45mm }}
    place(
      top + left,
      dx: 20mm,
      dy: wy,
      rect(
        width: 90mm,
        height: 45mm,
        fill: rgb(40, 120, 200, 10),
        stroke: (paint: rgb(40, 120, 200, 150), thickness: 0.6pt, dash: "dashed"),
      )[
        #place(bottom + right, dx: -2mm, dy: -1.5mm, text(size: 6.5pt, fill: rgb(40, 100, 180), "DIN-5008-Sichtfenster (90 × 45 mm)"))
      ],
    )
  }}
}}

#set page(
  paper: "a4",
  margin: (
    left: margin_inside,
    right: margin_outside,
    top: margin_top,
    bottom: calc.max(margin_bottom, 22mm),
  ),
  background: _letter_bg,
  foreground: _letter_fg,
  footer: context {{
    let p = here().page()
    let has_cols = _eff_footer_cols.len() > 0
    if has_cols or p > 1 or _tpl_footer_logo != none {{
      set text(size: 7.5pt, fill: luma(90))
      if has_cols [
        #line(length: 100%, stroke: 0.4pt + luma(185))
        #v(2pt)
        #grid(
          columns: (1fr,) * _eff_footer_cols.len(),
          column-gutter: 5mm,
          .._eff_footer_cols.map(c => c),
        )
      ] else if _tpl_footer_logo != none [
        #align(center, image(_tpl_footer_logo, height: 10mm))
      ]
      if p > 1 [
        #place(bottom + right, text(size: 8.5pt, fill: luma(75), str(p)))
      ]
    }}
  }},
)

#set text(
  font: {fonts_tuple},
  size: font_size,
  fill: luma(20),
  lang: doc_lang,
  region: if doc_lang == "de" {{ "DE" }} else {{ none }},
)
#set par(justify: use_justify, leading: line_leading, spacing: 1.0em)

// Prosa-Scope (Kompatibilität zu Schreibmaschine-RS-Bausteinen)
#let notiz(prio: "info", body) = []
#let ins(author: none, body) = body
#let del(author: none, body) = []
#let sub(author: none, alt, neu) = neu
#let komment(body) = []
#let bild(path, caption: none, width: 100%, ..args) = figure(image(path, width: width), caption: caption)
#let tiny(body) = text(size: 0.7em, body)
#let scriptsize(body) = text(size: 0.78em, body)
#let footnotesize(body) = text(size: 0.82em, body)
#let small(body) = text(size: 0.88em, body)
#let large(body) = text(size: 1.15em, body)
#let Large(body) = text(size: 1.35em, body)
#let LARGE(body) = text(size: 1.6em, body)
#let huge(body) = text(size: 1.9em, body)
#let Huge(body) = text(size: 2.25em, body)
#let gesperrt(body) = text(tracking: 0.14em, body)
#let _prosa_scope = (
  notiz: notiz, ins: ins, del: del, sub: sub, komment: komment, bild: bild,
  tiny: tiny, scriptsize: scriptsize, footnotesize: footnotesize, small: small,
  large: large, Large: Large, LARGE: LARGE, huge: huge, Huge: Huge,
  gesperrt: gesperrt,
)

// DIN-5008 Anschriftenfeld + Informationsblock
#block(height: 45mm, width: 100%)[
  #grid(
    columns: (85mm, 1fr),
    column-gutter: 15mm,
    [
      #if _eff_return != "" [
        #text(size: 7.2pt, fill: luma(65), underline(_eff_return))
        #v(3mm)
      ] else [
        #v(10mm)
      ]
      #if _eff_recipient != "" [
        #set text(size: 10.5pt)
        #_eff_recipient
      ]
    ],
    [
      #set text(size: 8.5pt, fill: luma(55))
      #if _eff_sender != "" [
        #_eff_sender
        #v(2.5mm)
      ]
      #if _eff_phone != "" [ Tel.: #_eff_phone \ ]
      #if _eff_email != "" [ E-Mail: #_eff_email \ ]
      #if _eff_your_ref != "" [ Ihr Zeichen: #_eff_your_ref \ ]
      #if _eff_our_ref != "" [ Mein Zeichen: #_eff_our_ref \ ]
      #if _eff_date != "" [
        #v(2.5mm)
        #text(fill: luma(20), _eff_date)
      ]
    ],
  )
]

#if _eff_subject != "" [
  #v(6mm)
  #text(weight: "bold", size: 1.05em, _eff_subject)
  #v(1.2em)
]

#let _chapters_raw = sys.inputs.at("chapters", default: "")
#let _manuscript_raw = sys.inputs.at("manuscript", default: "")
#if _chapters_raw != "" {{
  for _path in json(bytes(_chapters_raw)) {{
    eval(read(_path), mode: "markup", scope: _prosa_scope)
  }}
}} else if _manuscript_raw != "" {{
  eval(read(_manuscript_raw), mode: "markup", scope: _prosa_scope)
}}

#if _eff_sig != "" [
  #v(4mm)
  #image(_eff_sig, height: 18mm)
]

#if _eff_attachments != "" [
  #v(8mm)
  #text(weight: "bold", size: 0.92em, "Anlagen") \
  #text(size: 0.92em, _eff_attachments)
]
"#
    )
}

/// Extrahiert eine `.dotx`- oder `.docx`-Briefvorlage vollständig offline in Rust nach `<data_dir>/templates/<slug>/`.
pub fn extract_word_letter_template(
    source_path: &Path,
    data_dir: &Path,
    custom_name: Option<&str>,
) -> Result<ExtractedWordTemplateInfo, CoreError> {
    if !source_path.is_file() {
        return Err(CoreError::InvalidPath(format!(
            "Word-Vorlage nicht gefunden: '{}'",
            source_path.display()
        )));
    }
    let ext = source_path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .unwrap_or_default();
    if !matches!(ext.as_str(), "dotx" | "docx") {
        return Err(CoreError::InvalidPath(format!(
            "Nicht unterstütztes Dateiformat '.{ext}'. Erlaubt sind .dotx und .docx."
        )));
    }

    let file = File::open(source_path).map_err(|source| CoreError::Io {
        path: source_path.to_path_buf(),
        source,
    })?;
    let mut archive = ZipArchive::new(file)
        .map_err(|e| CoreError::InvalidPath(format!("Ungültiges Word-ZIP-Archiv: {e}")))?;

    let mut warnings = Vec::new();

    // 1. document.xml (Seitenränder + Kopf-/Fußzeilen-Referenzen)
    let doc_info = read_zip_text(&mut archive, "word/document.xml")
        .map(|xml| parse_document_xml(&xml))
        .unwrap_or_default();
    let doc_rels = read_zip_text(&mut archive, "word/_rels/document.xml.rels")
        .map(|xml| parse_rels_xml(&xml, "word"))
        .unwrap_or_default();

    // 2. styles.xml (Standardschrift & Schriftgröße)
    let (font_name, font_size_pt) = read_zip_text(&mut archive, "word/styles.xml")
        .map(|xml| parse_styles_xml(&xml))
        .unwrap_or((None, 10.5));

    // 3. Verfügbare header*.xml / footer*.xml sammeln
    let mut header_parts = Vec::new();
    let mut footer_parts = Vec::new();
    let mut media_entries = Vec::new();
    for i in 0..archive.len() {
        let Ok(entry) = archive.by_index(i) else {
            continue;
        };
        let name = entry.name().replace('\\', "/");
        if name.starts_with("word/header") && name.ends_with(".xml") && !name.contains("_rels/") {
            header_parts.push(name);
        } else if name.starts_with("word/footer") && name.ends_with(".xml") && !name.contains("_rels/") {
            footer_parts.push(name);
        } else if name.starts_with("word/media/") && !name.ends_with('/') {
            media_entries.push(name);
        }
    }
    header_parts.sort();
    footer_parts.sort();
    media_entries.sort();

    // 4. Primäre Kopf- und Fußzeile auswerten
    let primary_header = pick_primary_part(&doc_info.header_refs, &doc_rels, &header_parts);
    let primary_footer = pick_primary_part(&doc_info.footer_refs, &doc_rels, &footer_parts);

    let mut header_info = PartXmlInfo::default();
    let mut header_logo_zip_path: Option<String> = None;
    if let Some(ref hp) = primary_header {
        if let Some(xml) = read_zip_text(&mut archive, hp) {
            header_info = parse_header_footer_xml(&xml);
            let rels_name = format!(
                "word/_rels/{}.rels",
                hp.rsplit('/').next().unwrap_or(hp.as_str())
            );
            let h_rels = read_zip_text(&mut archive, &rels_name)
                .map(|r| parse_rels_xml(&r, "word"))
                .unwrap_or_default();
            for rid in &header_info.image_rids {
                if let Some(target) = h_rels.get(rid) {
                    if target.starts_with("word/media/") {
                        header_logo_zip_path = Some(target.clone());
                        break;
                    }
                }
            }
        }
    }

    let mut footer_info = PartXmlInfo::default();
    let mut footer_logo_zip_path: Option<String> = None;
    if let Some(ref fp) = primary_footer {
        if let Some(xml) = read_zip_text(&mut archive, fp) {
            footer_info = parse_header_footer_xml(&xml);
            let rels_name = format!(
                "word/_rels/{}.rels",
                fp.rsplit('/').next().unwrap_or(fp.as_str())
            );
            let f_rels = read_zip_text(&mut archive, &rels_name)
                .map(|r| parse_rels_xml(&r, "word"))
                .unwrap_or_default();
            for rid in &footer_info.image_rids {
                if let Some(target) = f_rels.get(rid) {
                    if target.starts_with("word/media/") {
                        footer_logo_zip_path = Some(target.clone());
                        break;
                    }
                }
            }
        }
    }

    let footer_columns: Vec<String> = if !footer_info.table_cells.is_empty() {
        footer_info.table_cells.into_iter().take(4).collect()
    } else if footer_info.lines.len() >= 2 {
        footer_info.lines.into_iter().take(3).collect()
    } else {
        footer_info.lines
    };

    // 5. Eindeutigen Zielordner unter <data_dir>/templates/<slug>/ bestimmen
    let source_stem = source_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("word_brief");
    let display_name = custom_name
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(source_stem)
        .to_string();

    let templates_root = data_dir.join("templates");
    fs::create_dir_all(&templates_root).map_err(|source| CoreError::Io {
        path: templates_root.clone(),
        source,
    })?;

    let base_slug = slugify_template_name(&display_name);
    let mut slug = base_slug.clone();
    let mut n = 2usize;
    while templates_root.join(&slug).exists() {
        slug = format!("{base_slug}_{n}");
        n += 1;
    }
    validate_id(&slug)?;

    let template_dir = templates_root.join(&slug);
    fs::create_dir_all(&template_dir).map_err(|source| CoreError::Io {
        path: template_dir.clone(),
        source,
    })?;

    // 6. Sichere Medien aus word/media/* extrahieren
    let media_dir = template_dir.join("media");
    let mut media_files = Vec::new();
    let mut zip_to_local_media: HashMap<String, String> = HashMap::new();

    for entry_name in &media_entries {
        if entry_name.contains("..") {
            continue;
        }
        let raw_name = entry_name.rsplit('/').next().unwrap_or(entry_name.as_str());
        let media_ext = raw_name
            .rsplit_once('.')
            .map(|(_, e)| e.to_ascii_lowercase())
            .unwrap_or_default();

        if matches!(media_ext.as_str(), "emf" | "wmf") {
            warnings.push(format!(
                "Vektorgrafik '{raw_name}' (.{media_ext}) wird von Typst nicht direkt unterstützt und wurde übersprungen — bitte ggf. als PNG/SVG im Absender-Profil hinterlegen."
            ));
            continue;
        }
        if !ALLOWED_TEMPLATE_MEDIA_EXTS.contains(&media_ext.as_str()) {
            warnings.push(format!(
                "Mediendatei '{raw_name}' (Format '.{media_ext}') wurde übersprungen."
            ));
            continue;
        }

        let Ok(entry) = archive.by_name(entry_name) else {
            continue;
        };
        if entry.size() > MAX_MEDIA_FILE_BYTES {
            warnings.push(format!(
                "Mediendatei '{raw_name}' überschreitet das Größenlimit (25 MB) und wurde übersprungen."
            ));
            continue;
        }
        let mut bytes = Vec::new();
        if entry.take(MAX_MEDIA_FILE_BYTES).read_to_end(&mut bytes).is_err() {
            continue;
        }

        if !media_dir.exists() {
            fs::create_dir_all(&media_dir).map_err(|source| CoreError::Io {
                path: media_dir.clone(),
                source,
            })?;
        }

        let sanitized = sanitize_media_filename(raw_name);
        let dst = media_dir.join(&sanitized);
        fs::write(&dst, &bytes).map_err(|source| CoreError::Io { path: dst, source })?;
        zip_to_local_media.insert(entry_name.clone(), sanitized.clone());
        media_files.push(sanitized);
    }

    let header_logo_file = header_logo_zip_path
        .as_ref()
        .and_then(|p| zip_to_local_media.get(p).cloned())
        .or_else(|| media_files.first().cloned());
    let footer_logo_file = footer_logo_zip_path
        .as_ref()
        .and_then(|p| zip_to_local_media.get(p).cloned())
        .filter(|f| header_logo_file.as_deref() != Some(f.as_str()));

    let din5008_form = if doc_info.margins.top < 36.0 {
        "A".to_string()
    } else {
        "B".to_string()
    };

    // 7. template.typ erzeugen
    let template_typ = generate_typst_letter_template(
        font_name.as_deref(),
        &header_info.lines,
        &footer_columns,
        header_logo_file.as_deref(),
        footer_logo_file.as_deref(),
    );
    let template_path = template_dir.join("template.typ");
    fs::write(&template_path, template_typ).map_err(|source| CoreError::Io {
        path: template_path.clone(),
        source,
    })?;

    // 8. preset.toml erzeugen
    let preset_id = format!("brief_{slug}");
    let source_filename = source_path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("Word-Vorlage");
    let preset = Preset {
        id: preset_id.clone(),
        name: format!("{display_name} (Word-Vorlage)"),
        description: format!("Extrahiert aus {source_filename}"),
        template: Some(format!("templates/{slug}/template.typ")),
        page: crate::preset::PageConfig {
            paper: "a4".to_string(),
            two_sided: false,
            margin_mode: "din5008".to_string(),
            orientation: "portrait".to_string(),
            margin_inside_mm: doc_info.margins.left.max(10.0),
            margin_outside_mm: doc_info.margins.right.max(10.0),
            margin_top_mm: doc_info.margins.top.max(15.0),
            margin_bottom_mm: doc_info.margins.bottom.max(15.0),
            din5008_form: din5008_form.clone(),
            din5008_fold_marks: true,
            din5008_footer_mm: doc_info.margins.bottom.max(15.0),
            ..Default::default()
        },
        typography: crate::preset::TypographyConfig {
            font_family: infer_font_family_key(font_name.as_deref()).to_string(),
            font_size_pt,
            line_leading_em: 0.60,
            justify: false,
            par_style: "halfskip".to_string(),
            lang: "de".to_string(),
            ..Default::default()
        },
        structure: crate::preset::StructureConfig {
            chapter_start: "flow".to_string(),
            heading_numbering: "none".to_string(),
            show_frontmatter: false,
        },
        headers: crate::preset::HeaderConfig {
            header_mode: "none".to_string(),
            header_rule: false,
            page_num_pos: "bottom-right".to_string(),
            page_num_first: false,
        },
        footnotes: Default::default(),
        tables: Default::default(),
        recipes: Default::default(),
        setzkasten: Default::default(),
        margin_column: Default::default(),
        historical: Default::default(),
    };

    let preset_toml = toml::to_string_pretty(&preset)
        .map_err(|e| CoreError::InvalidPath(format!("Preset-TOML konnte nicht erzeugt werden: {e}")))?;
    let preset_path = template_dir.join("preset.toml");
    fs::write(&preset_path, preset_toml).map_err(|source| CoreError::Io {
        path: preset_path.clone(),
        source,
    })?;

    Ok(ExtractedWordTemplateInfo {
        slug,
        preset_id,
        name: display_name,
        template_dir: template_dir.to_string_lossy().into_owned(),
        template_path: template_path.to_string_lossy().into_owned(),
        preset_path: preset_path.to_string_lossy().into_owned(),
        media_files,
        header_lines: header_info.lines,
        footer_columns,
        font_name,
        font_size_pt,
        margins_mm: doc_info.margins,
        din5008_form,
        warnings,
    })
}

/// Lädt alle sicheren Mediendateien aus `<template_dir>/media/` in `generated_assets` unter `template_media/<name>`.
pub fn stage_template_media(
    template_path: &Path,
    generated_assets: &mut HashMap<String, Vec<u8>>,
) -> Result<(), CoreError> {
    let Some(parent) = template_path.parent() else {
        return Ok(());
    };
    let media_dir = parent.join("media");
    if !media_dir.is_dir() {
        return Ok(());
    }
    let entries = fs::read_dir(&media_dir).map_err(|source| CoreError::Io {
        path: media_dir.clone(),
        source,
    })?;
    for entry in entries.flatten() {
        let p = entry.path();
        if !p.is_file() {
            continue;
        }
        let ext = p
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .unwrap_or_default();
        if !ALLOWED_TEMPLATE_MEDIA_EXTS.contains(&ext.as_str()) {
            continue;
        }
        let Ok(meta) = fs::metadata(&p) else {
            continue;
        };
        if meta.len() > MAX_MEDIA_FILE_BYTES {
            continue;
        }
        let Some(fname) = p.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        let bytes = fs::read(&p).map_err(|source| CoreError::Io {
            path: p.clone(),
            source,
        })?;
        generated_assets.insert(format!("template_media/{fname}"), bytes);
    }
    Ok(())
}

/// Listet alle extrahierten Word-Briefvorlagen unter `<data_dir>/templates/`.
pub fn list_word_letter_templates(data_dir: &Path) -> Result<Vec<WordTemplateSummary>, CoreError> {
    let root = data_dir.join("templates");
    if !root.is_dir() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    let entries = fs::read_dir(&root).map_err(|source| CoreError::Io {
        path: root.clone(),
        source,
    })?;
    for entry in entries.flatten() {
        let dir = entry.path();
        if !dir.is_dir() {
            continue;
        }
        let preset_path = dir.join("preset.toml");
        let template_path = dir.join("template.typ");
        if !preset_path.is_file() || !template_path.is_file() {
            continue;
        }
        let Some(slug) = dir.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        let Ok(preset) = load_preset(&preset_path) else {
            continue;
        };
        let media_count = fs::read_dir(dir.join("media"))
            .map(|rd| rd.flatten().filter(|e| e.path().is_file()).count())
            .unwrap_or(0);
        out.push(WordTemplateSummary {
            slug: slug.to_string(),
            preset_id: preset.id,
            name: preset.name,
            description: preset.description,
            template_path: template_path.to_string_lossy().into_owned(),
            preset_path: preset_path.to_string_lossy().into_owned(),
            media_count,
        });
    }
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(out)
}

/// Löscht eine extrahierte Word-Briefvorlage sicher aus `<data_dir>/templates/<slug>/`.
pub fn delete_word_letter_template(data_dir: &Path, slug: &str) -> Result<(), CoreError> {
    validate_id(slug)?;
    let templates_root = data_dir.join("templates");
    if !templates_root.is_dir() {
        return Err(CoreError::InvalidPath(format!(
            "Briefvorlage '{slug}' nicht gefunden."
        )));
    }
    let target = templates_root.join(slug);
    if !target.is_dir() {
        return Err(CoreError::InvalidPath(format!(
            "Briefvorlage '{slug}' nicht gefunden."
        )));
    }
    let canon_root = templates_root.canonicalize().map_err(|source| CoreError::Io {
        path: templates_root.clone(),
        source,
    })?;
    let canon_target = target.canonicalize().map_err(|source| CoreError::Io {
        path: target.clone(),
        source,
    })?;
    if !canon_target.starts_with(&canon_root) || canon_target == canon_root {
        return Err(CoreError::InvalidPath(format!(
            "Unsicherer Vorlagenpfad '{slug}'."
        )));
    }
    fs::remove_dir_all(&canon_target).map_err(|source| CoreError::Io {
        path: canon_target,
        source,
    })?;
    Ok(())
}

/// Hilfsfunktion zum Ermitteln des Preset-Pfads innerhalb von `<data_dir>/templates/<slug>/`.
pub fn word_template_preset_path(data_dir: &Path, slug: &str) -> PathBuf {
    data_dir.join("templates").join(slug).join("preset.toml")
}
