//! Einheitlicher Druck-Preflight (ein einziger Traversierungs-Pass) sowie
//! Übergabe-Paket „Verpacken“ (`.zip`, InDesign-Prinzip, Spec 017).

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

use chrono::Local;
use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::archive::{create_zip_from_entries, ZipSummary};
use crate::bib_hygiene::{run_project_bib_hygiene, BibHygieneSeverity};
use crate::book_export::resolve_csl_file_and_style;
use crate::document::read_manuscript;
use crate::error::CoreError;
use crate::preset::EffectiveExportConfig;
use crate::project::{LoadedProject, PROJECT_MANIFEST_NAME};
use crate::quotes::analyze_quotes;
use crate::resolver::ResourceResolver;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PreflightSeverity {
    Blocker,
    Warning,
    Info,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PreflightCategory {
    ImageDpi,
    MissingAsset,
    UnusedAsset,
    Lektorat,
    Bibliography,
    Structure,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageDpiReport {
    pub rel_path: String,
    pub pixel_width: u64,
    pub pixel_height: u64,
    pub print_width_mm: f64,
    pub effective_dpi: u32,
    pub status: PreflightSeverity,
    pub file: String,
    pub line: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreflightFinding {
    pub severity: PreflightSeverity,
    pub category: PreflightCategory,
    pub file: Option<String>,
    pub line: Option<usize>,
    pub message: String,
    pub detail: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreflightReport {
    pub status: String, // "green" | "yellow" | "red"
    pub blockers: usize,
    pub warnings: usize,
    pub infos: usize,
    pub findings: Vec<PreflightFinding>,
    pub images: Vec<ImageDpiReport>,
    pub referenced_assets: Vec<String>,
}

fn effective_page_size_mm(cfg: &EffectiveExportConfig) -> (f64, f64) {
    let (w, h) = match cfg.page.paper.as_str() {
        "a5" => (148.0, 210.0),
        "custom" => (
            cfg.page.width_mm.unwrap_or(170.0),
            cfg.page.height_mm.unwrap_or(240.0),
        ),
        _ => (210.0, 297.0),
    };
    if cfg.page.orientation == "landscape" {
        (h, w)
    } else {
        (w, h)
    }
}

fn content_width_mm(cfg: &EffectiveExportConfig) -> f64 {
    let (pw, _) = effective_page_size_mm(cfg);
    let inside = cfg.page.margin_inside_mm + if cfg.page.two_sided { cfg.page.binding_correction_mm } else { 0.0 };
    let outside = cfg.page.margin_outside_mm;
    let body = (pw - inside - outside).max(20.0);
    if cfg.page.columns >= 2 {
        ((body - 5.0) / 2.0).max(20.0)
    } else {
        body
    }
}

fn line_at_offset(src: &str, offset: usize) -> usize {
    src[..offset.min(src.len())].bytes().filter(|&b| b == b'\n').count() + 1
}

fn parse_width_ratio(args: &str) -> f64 {
    let re = Regex::new(r"breite\s*:\s*([0-9]+(?:\.[0-9]+)?)\s*%").expect("valid regex");
    if let Some(caps) = re.captures(args) {
        if let Ok(pct) = caps[1].parse::<f64>() {
            return (pct / 100.0).clamp(0.05, 1.5);
        }
    }
    0.6
}

fn compute_print_width_mm(macro_name: &str, args: &str, cfg: &EffectiveExportConfig) -> f64 {
    let (paper_w, _) = effective_page_size_mm(cfg);
    let bleed = if cfg.page.bleed_mm > 0.0 {
        cfg.page.bleed_mm
    } else {
        3.0
    };
    if macro_name == "vollbild" || args.contains("ausbruch: \"rand\"") || args.contains("ausbruch:\"rand\"") {
        return paper_w + 2.0 * bleed;
    }
    if args.contains("ausbruch: \"aussen\"") || args.contains("ausbruch:\"aussen\"") {
        return content_width_mm(cfg) + (cfg.page.margin_outside_mm - 5.0).max(0.0);
    }
    if args.contains("spalten: \"alle\"") || args.contains("spalten:\"alle\"") {
        let (pw, _) = effective_page_size_mm(cfg);
        let body = (pw - cfg.page.margin_inside_mm - cfg.page.margin_outside_mm).max(20.0);
        return body * parse_width_ratio(args);
    }
    if macro_name == "umfluss" {
        return content_width_mm(cfg) * 0.35;
    }
    content_width_mm(cfg) * parse_width_ratio(args)
}

fn norm_rel_asset(raw: &str) -> String {
    raw.trim().replace('\\', "/").trim_start_matches('/').to_string()
}

fn list_dir_assets(root: &Path, sub: &str, out: &mut Vec<String>) {
    let dir = root.join(sub);
    if !dir.is_dir() {
        return;
    }
    fn walk(base: &Path, cur: &Path, out: &mut Vec<String>) {
        if let Ok(rd) = fs::read_dir(cur) {
            for entry in rd.flatten() {
                let p = entry.path();
                if p.is_dir() {
                    walk(base, &p, out);
                } else if p.is_file() {
                    if let Ok(rel) = p.strip_prefix(base) {
                        out.push(rel.to_string_lossy().replace('\\', "/"));
                    }
                }
            }
        }
    }
    walk(root, &dir, out);
}

/// Führt den einheitlichen Druck-Preflight in einem einzigen Pass über alle aktiven Bausteine aus.
pub fn run_project_preflight(
    loaded: &LoadedProject,
    effective_cfg: &EffectiveExportConfig,
    live_overrides: &HashMap<String, String>,
) -> Result<PreflightReport, CoreError> {
    let mut findings = Vec::new();
    let mut images = Vec::new();
    let mut referenced_set: HashSet<String> = HashSet::new();

    let call_re =
        Regex::new(r#"#(bild|vollbild|umfluss|csv-tabelle|rezept)\(\s*"([^"]+)"([^)]*)\)"#)
            .expect("valid regex");
    let row_item_re = Regex::new(r#"\(\s*"([^"]+)""#).expect("valid regex");
    let row_re = Regex::new(r"#bildreihe\(([^)]*(?:\([^)]*\)[^)]*)*)\)").expect("valid regex");
    let notiz_re = Regex::new(r"#notiz(?:\(([^)]*)\))?\[").expect("valid regex");
    let mark_re = Regex::new(r"#(ins|del|sub)(?:\(([^)]*)\))?\[").expect("valid regex");

    let effective_book = loaded.manifest.effective_book();
    for blk in &effective_book {
        if !blk.include_in_export {
            continue;
        }

        // Struktur-Prüfung: Autoren-Ort im Jahrbuch / Sammelband
        if blk.block_type == "chapter"
            && (blk.header_style.as_deref() == Some("block") || !blk.authors.is_empty())
        {
            for author in &blk.authors {
                if !author.name.trim().is_empty() && author.ort.trim().is_empty() {
                    findings.push(PreflightFinding {
                        severity: PreflightSeverity::Info,
                        category: PreflightCategory::Structure,
                        file: blk.file.clone(),
                        line: None,
                        message: format!(
                            "Autoren-Ort fehlt bei '{}' in '{}'.",
                            author.name.trim(),
                            blk.title
                        ),
                        detail: None,
                    });
                }
            }
        }

        let Some(ref rel_file) = blk.file else {
            continue;
        };
        let rel_clean = norm_rel_asset(rel_file);
        let content = if let Some(live) = live_overrides.get(&rel_clean) {
            live.clone()
        } else {
            match loaded.resolve_project_file(&rel_clean) {
                Ok(abs) if abs.is_file() => read_manuscript(&abs)?,
                _ => {
                    findings.push(PreflightFinding {
                        severity: PreflightSeverity::Blocker,
                        category: PreflightCategory::MissingAsset,
                        file: Some(rel_clean.clone()),
                        line: None,
                        message: format!("Kapiteldatei fehlt: {rel_clean}"),
                        detail: None,
                    });
                    continue;
                }
            }
        };

        // 1. Assets & Bild-DPI prüfen
        let mut image_refs: Vec<(String, String, String, usize)> = Vec::new();
        for caps in call_re.captures_iter(&content) {
            let m = caps.get(0).unwrap();
            let line = line_at_offset(&content, m.start());
            let macro_name = &caps[1];
            let path_raw = &caps[2];
            let args = &caps[3];
            match macro_name {
                "bild" | "vollbild" | "umfluss" => {
                    image_refs.push((
                        path_raw.to_string(),
                        macro_name.to_string(),
                        args.to_string(),
                        line,
                    ));
                }
                "csv-tabelle" | "rezept" => {
                    let clean = norm_rel_asset(path_raw);
                    referenced_set.insert(clean.clone());
                    let exists = loaded
                        .resolve_project_file(&clean)
                        .map(|p| p.is_file())
                        .unwrap_or(false);
                    if !exists {
                        findings.push(PreflightFinding {
                            severity: PreflightSeverity::Blocker,
                            category: PreflightCategory::MissingAsset,
                            file: Some(rel_clean.clone()),
                            line: Some(line),
                            message: format!("Verknüpfte Datei fehlt: {clean}"),
                            detail: None,
                        });
                    }
                }
                _ => {}
            }
        }

        for caps in row_re.captures_iter(&content) {
            let m = caps.get(0).unwrap();
            let line = line_at_offset(&content, m.start());
            for item in row_item_re.captures_iter(&caps[1]) {
                image_refs.push((
                    item[1].to_string(),
                    "bildreihe".to_string(),
                    "breite: 48%".to_string(),
                    line,
                ));
            }
        }

        for (rel_asset, macro_name, args, line) in image_refs {
            let clean = norm_rel_asset(&rel_asset);
            referenced_set.insert(clean.clone());
            let Ok(abs) = loaded.resolve_project_file(&clean) else {
                findings.push(PreflightFinding {
                    severity: PreflightSeverity::Blocker,
                    category: PreflightCategory::MissingAsset,
                    file: Some(rel_clean.clone()),
                    line: Some(line),
                    message: format!("Ungültiger Bildpfad: {clean}"),
                    detail: None,
                });
                continue;
            };
            if !abs.is_file() {
                findings.push(PreflightFinding {
                    severity: PreflightSeverity::Blocker,
                    category: PreflightCategory::MissingAsset,
                    file: Some(rel_clean.clone()),
                    line: Some(line),
                    message: format!("Bilddatei fehlt: {clean}"),
                    detail: None,
                });
                continue;
            }
            let ext = abs
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if ext == "svg" {
                continue; // Vektorgrafik ist auflösungsunabhängig
            }
            if let Ok(dim) = imagesize::size(&abs) {
                let print_w_mm = compute_print_width_mm(&macro_name, &args, effective_cfg);
                let inches = (print_w_mm / 25.4).max(0.05);
                let dpi = ((dim.width as f64) / inches).round() as u32;
                let status = if dpi < 150 {
                    PreflightSeverity::Blocker
                } else if dpi < 250 {
                    PreflightSeverity::Warning
                } else {
                    PreflightSeverity::Info
                };
                if status == PreflightSeverity::Blocker {
                    findings.push(PreflightFinding {
                        severity: PreflightSeverity::Blocker,
                        category: PreflightCategory::ImageDpi,
                        file: Some(rel_clean.clone()),
                        line: Some(line),
                        message: format!("Sehr niedrige Bildauflösung: {clean} ({dpi} DPI)"),
                        detail: Some(format!(
                            "{}×{} px bei ca. {:.0} mm Druckbreite (Ziel: 300 DPI).",
                            dim.width, dim.height, print_w_mm
                        )),
                    });
                } else if status == PreflightSeverity::Warning {
                    findings.push(PreflightFinding {
                        severity: PreflightSeverity::Warning,
                        category: PreflightCategory::ImageDpi,
                        file: Some(rel_clean.clone()),
                        line: Some(line),
                        message: format!("Niedrige Bildauflösung: {clean} ({dpi} DPI)"),
                        detail: Some(format!(
                            "{}×{} px bei ca. {:.0} mm Druckbreite (Zielwert für Offsetdruck: 300 DPI).",
                            dim.width, dim.height, print_w_mm
                        )),
                    });
                }
                images.push(ImageDpiReport {
                    rel_path: clean,
                    pixel_width: dim.width as u64,
                    pixel_height: dim.height as u64,
                    print_width_mm: (print_w_mm * 10.0).round() / 10.0,
                    effective_dpi: dpi,
                    status,
                    file: rel_clean.clone(),
                    line,
                });
            }
        }

        // 2. Offene Lektorats-Notizen & Korrekturmarkierungen
        for caps in notiz_re.captures_iter(&content) {
            let m = caps.get(0).unwrap();
            let attrs = caps.get(1).map(|a| a.as_str()).unwrap_or("");
            if attrs.contains("erledigt: true") {
                continue;
            }
            let line = line_at_offset(&content, m.start());
            if attrs.contains("prio: \"hoch\"") || attrs.contains("prio:\"hoch\"") {
                findings.push(PreflightFinding {
                    severity: PreflightSeverity::Blocker,
                    category: PreflightCategory::Lektorat,
                    file: Some(rel_clean.clone()),
                    line: Some(line),
                    message: "Offene rote Notiz (#notiz mit prio: \"hoch\").".to_string(),
                    detail: None,
                });
            } else {
                findings.push(PreflightFinding {
                    severity: PreflightSeverity::Warning,
                    category: PreflightCategory::Lektorat,
                    file: Some(rel_clean.clone()),
                    line: Some(line),
                    message: "Offene Redaktionsnotiz (#notiz).".to_string(),
                    detail: None,
                });
            }
        }

        let mut open_marks = 0usize;
        let mut first_mark_line = None;
        for caps in mark_re.captures_iter(&content) {
            let m = caps.get(0).unwrap();
            let attrs = caps.get(2).map(|a| a.as_str()).unwrap_or("");
            if attrs.contains("erledigt: true") {
                continue;
            }
            open_marks += 1;
            if first_mark_line.is_none() {
                first_mark_line = Some(line_at_offset(&content, m.start()));
            }
        }
        if open_marks > 0 {
            findings.push(PreflightFinding {
                severity: PreflightSeverity::Warning,
                category: PreflightCategory::Lektorat,
                file: Some(rel_clean.clone()),
                line: first_mark_line,
                message: format!("{open_marks} offene Korrekturmarkierung(en) (#ins/#del/#sub)."),
                detail: None,
            });
        }

        // 3. Unpaarige Anführungszeichen
        let qr = analyze_quotes(
            &content,
            Some(&loaded.manifest.project.lang),
            loaded.manifest.typography.quotes.as_deref(),
        );
        for unclosed in qr.unclosed.iter().take(5) {
            findings.push(PreflightFinding {
                severity: PreflightSeverity::Warning,
                category: PreflightCategory::Lektorat,
                file: Some(rel_clean.clone()),
                line: Some(unclosed.line),
                message: format!("Unpaariges Anführungszeichen in Zeile {}.", unclosed.line),
                detail: Some(unclosed.snippet.clone()),
            });
        }
    }

    // 4. Ungenutzte Dateien in bilder/
    let mut disk_images = Vec::new();
    list_dir_assets(&loaded.root_dir, "bilder", &mut disk_images);
    for rel in disk_images {
        if !referenced_set.iter().any(|r| r.eq_ignore_ascii_case(&rel)) {
            findings.push(PreflightFinding {
                severity: PreflightSeverity::Info,
                category: PreflightCategory::UnusedAsset,
                file: Some(rel.clone()),
                line: None,
                message: format!("Ungenutzte Bilddatei: {rel}"),
                detail: Some("Wird beim „Verpacken“ nicht ins Druckpaket aufgenommen.".to_string()),
            });
        }
    }

    // 5. Quellen-Hygiene aus Spec 015 (bib_hygiene) direkt wiederverwenden
    if let Ok(bib_report) = run_project_bib_hygiene(loaded) {
        for f in bib_report.findings {
            let sev = match f.severity {
                BibHygieneSeverity::Error => PreflightSeverity::Blocker,
                BibHygieneSeverity::Warning => PreflightSeverity::Warning,
                BibHygieneSeverity::Info => PreflightSeverity::Info,
            };
            findings.push(PreflightFinding {
                severity: sev,
                category: PreflightCategory::Bibliography,
                file: f.file,
                line: f.line,
                message: f.message,
                detail: None,
            });
        }
    }

    let blockers = findings
        .iter()
        .filter(|f| f.severity == PreflightSeverity::Blocker)
        .count();
    let warnings = findings
        .iter()
        .filter(|f| f.severity == PreflightSeverity::Warning)
        .count();
    let infos = findings
        .iter()
        .filter(|f| f.severity == PreflightSeverity::Info)
        .count();

    let status = if blockers > 0 {
        "red"
    } else if warnings > 0 {
        "yellow"
    } else {
        "green"
    }
    .to_string();

    let mut referenced_assets: Vec<String> = referenced_set.into_iter().collect();
    referenced_assets.sort();

    Ok(PreflightReport {
        status,
        blockers,
        warnings,
        infos,
        findings,
        images,
        referenced_assets,
    })
}

/// Formatiert `PREFLIGHT_BERICHT.txt` für das Druckpaket („Verpacken“).
pub fn format_preflight_report_txt(project_title: &str, report: &PreflightReport) -> String {
    let now = Local::now().format("%Y-%m-%d %H:%M:%S");
    let mut lines = vec![
        format!("PREFLIGHT-BERICHT — {project_title}"),
        format!("Prüfzeitpunkt: {now}"),
        format!(
            "Status: {} | Blocker: {} | Warnungen: {} | Hinweise: {}",
            report.status.to_uppercase(),
            report.blockers,
            report.warnings,
            report.infos
        ),
        String::new(),
        "=== BEFUNDE ===".to_string(),
    ];

    if report.findings.is_empty() {
        lines.push("Keine Befunde — druckbereit.".to_string());
    } else {
        for f in &report.findings {
            let sev = match f.severity {
                PreflightSeverity::Blocker => "BLOCKER",
                PreflightSeverity::Warning => "WARNUNG",
                PreflightSeverity::Info => "HINWEIS",
            };
            let loc = match (&f.file, f.line) {
                (Some(file), Some(line)) => format!(" [{file}:{line}]"),
                (Some(file), None) => format!(" [{file}]"),
                _ => String::new(),
            };
            lines.push(format!("[{sev}]{loc} {}", f.message));
            if let Some(ref det) = f.detail {
                lines.push(format!("    {det}"));
            }
        }
    }

    lines.push(String::new());
    lines.push("=== BILD-AUFLÖSUNGEN (DPI) ===".to_string());
    if report.images.is_empty() {
        lines.push("Keine Rasterbilder referenziert.".to_string());
    } else {
        for img in &report.images {
            lines.push(format!(
                "- {} — {}×{} px, ca. {:.1} mm breit, {} DPI",
                img.rel_path, img.pixel_width, img.pixel_height, img.print_width_mm, img.effective_dpi
            ));
        }
    }

    lines.push(String::new());
    lines.push("=== SCHRIFTARTEN & LIZENZHINWEIS ===".to_string());
    lines.push(
        "Schriftarten unterliegen dem Urheber- und Lizenzrecht. Sie dürfen nur mit gültiger, passender Lizenz weitergegeben oder an Dritte (z. B. Druckereien) übermittelt werden.".to_string(),
    );
    lines.push(
        "Hinweis: Systemschriften werden von Schreibmaschine RS nicht als Einzeldateien in das Druckpaket kopiert; eingebettete PDF-Schriften sowie ggf. projektlokale Dateien unter fonts/ unterliegen den jeweiligen Lizenzbedingungen.".to_string(),
    );

    lines.join("\n") + "\n"
}

/// Erstellt ein schlankes, Zip-Slip-sicheres Übergabe-Paket („Verpacken“ → `.zip`)
/// mit fertigem PDF, `projekt.toml`, aktiven Kapiteln, `literatur.bib`, `.csl`,
/// ausschließlich referenzierten Assets sowie `PREFLIGHT_BERICHT.txt`.
pub fn create_print_package(
    loaded: &LoadedProject,
    resolver: &ResourceResolver,
    report: &PreflightReport,
    pdf_path: Option<&Path>,
    target_zip: &Path,
) -> Result<ZipSummary, CoreError> {
    let mut entries: Vec<(String, Vec<u8>)> = Vec::new();

    if let Some(pdf) = pdf_path {
        if pdf.is_file() {
            let fname = pdf
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("druckdatei.pdf");
            entries.push((fname.to_string(), fs::read(pdf).map_err(|source| CoreError::Io {
                path: pdf.to_path_buf(),
                source,
            })?));
        }
    }

    // projekt.toml
    if loaded.manifest_path.is_file() {
        entries.push((
            PROJECT_MANIFEST_NAME.to_string(),
            fs::read(&loaded.manifest_path).map_err(|source| CoreError::Io {
                path: loaded.manifest_path.clone(),
                source,
            })?,
        ));
    }

    // Aktive Kapiteldateien
    for blk in loaded.manifest.effective_book() {
        if !blk.include_in_export {
            continue;
        }
        if let Some(ref rel) = blk.file {
            let clean = norm_rel_asset(rel);
            if let Ok(abs) = loaded.resolve_project_file(&clean) {
                if abs.is_file() {
                    if let Ok(bytes) = fs::read(&abs) {
                        entries.push((clean, bytes));
                    }
                }
            }
        }
    }

    // Literaturdatenbank & aktiver CSL-Stil
    let bib_file = loaded.manifest.bibliography.file.trim();
    if !bib_file.is_empty() {
        if let Ok(abs_bib) = loaded.resolve_project_file(bib_file) {
            if abs_bib.is_file() {
                if let Ok(bytes) = fs::read(&abs_bib) {
                    entries.push((norm_rel_asset(bib_file), bytes));
                }
            }
        }
    }
    if let Ok((Some(csl_path), _, _)) =
        resolve_csl_file_and_style(resolver, Some(&loaded.root_dir), &loaded.manifest.bibliography.csl)
    {
        if csl_path.is_file() {
            let csl_name = csl_path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("style.csl");
            if let Ok(bytes) = fs::read(&csl_path) {
                entries.push((format!("csl/{csl_name}"), bytes));
            }
        }
    }

    // Ausschließlich tatsächlich referenzierte Assets
    for rel in &report.referenced_assets {
        let clean = norm_rel_asset(rel);
        if let Ok(abs) = loaded.resolve_project_file(&clean) {
            if abs.is_file() {
                if let Ok(bytes) = fs::read(&abs) {
                    entries.push((clean, bytes));
                }
            }
        }
    }

    // PREFLIGHT_BERICHT.txt
    let report_txt = format_preflight_report_txt(&loaded.manifest.project.title, report);
    entries.push(("PREFLIGHT_BERICHT.txt".to_string(), report_txt.into_bytes()));

    create_zip_from_entries(target_zip, &entries)
}
