//! Optionale Ghostscript-Nachbearbeitung für `/ebook`, `/screen`, PDF/X-3/X-4 & PDF/A-2b (Spec 017).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::error::CoreError;
use crate::tools::configure_quiet_command;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GhostscriptProfile {
    Standard,
    Ebook,
    Screen,
    PdfX3,
    PdfX4,
    PdfA2b,
}

impl GhostscriptProfile {
    pub fn from_key(key: Option<&str>) -> Self {
        match key.unwrap_or("standard").trim().to_ascii_lowercase().as_str() {
            "ebook" => Self::Ebook,
            "screen" => Self::Screen,
            "pdfx3" | "pdf/x-3" | "pdf_x3" => Self::PdfX3,
            "pdfx4" | "pdf/x-4" | "pdf_x4" => Self::PdfX4,
            "pdfa2b" | "pdf/a-2b" | "pdf_a2b" | "pdfa" => Self::PdfA2b,
            _ => Self::Standard,
        }
    }

    pub fn requires_ghostscript(self) -> bool {
        self != Self::Standard
    }

    pub fn is_pdfx(self) -> bool {
        matches!(self, Self::PdfX3 | Self::PdfX4)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Standard => "Standard (Typst direkt)",
            Self::Ebook => "E-Mail / Korrekturfahne (/ebook, 150 DPI)",
            Self::Screen => "Minimal (/screen, 72 DPI)",
            Self::PdfX3 => "Druckvorstufe (PDF/X-3)",
            Self::PdfX4 => "Druckvorstufe (PDF/X-4)",
            Self::PdfA2b => "Langzeitarchiv (PDF/A-2b)",
        }
    }
}

#[derive(Debug, Clone)]
pub struct GhostscriptOptions {
    pub profile: GhostscriptProfile,
    pub icc_profile_path: Option<PathBuf>,
    pub title: String,
    pub gs_binary: PathBuf,
}

#[derive(Debug, Clone, Serialize)]
pub struct GhostscriptResult {
    pub output_pdf: PathBuf,
    pub input_bytes: u64,
    pub output_bytes: u64,
    pub profile: GhostscriptProfile,
}

fn escape_ps_string(raw: &str) -> String {
    raw.replace('\\', "/")
        .replace('(', "\\(")
        .replace(')', "\\)")
}

fn build_pdfx_def_ps(icc_path: Option<&Path>, title: &str) -> String {
    let safe_title = escape_ps_string(if title.trim().is_empty() {
        "Schreibmaschine RS Dokument"
    } else {
        title.trim()
    });
    let icc_line = if let Some(p) = icc_path {
        let safe_p = escape_ps_string(&p.to_string_lossy());
        format!("/ICCProfile ({safe_p}) def\n")
    } else {
        String::new()
    };
    let cond = if let Some(p) = icc_path {
        p.file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("FOGRA39")
            .to_string()
    } else {
        "FOGRA39".to_string()
    };
    format!(
        "{icc_line}\
        [ /Title ({safe_title}) /DOCINFO pdfmark\n\
        [ {{Catalog}} <<\n\
          /OutputIntents [ <<\n\
            /Type /OutputIntent\n\
            /S /GTS_PDFX\n\
            /OutputCondition ({cond})\n\
            /OutputConditionIdentifier ({cond})\n\
            /RegistryName (http://www.color.org)\n\
            /Info ({cond})\n\
          >> ]\n\
        >> /PUT pdfmark\n"
    )
}

fn build_pdfa_def_ps(title: &str) -> String {
    let safe_title = escape_ps_string(if title.trim().is_empty() {
        "Schreibmaschine RS Dokument"
    } else {
        title.trim()
    });
    format!(
        "[ /Title ({safe_title}) /DOCINFO pdfmark\n\
        [ {{Catalog}} << /PageMode /UseNone >> /PUT pdfmark\n"
    )
}

/// Erzeugt die Ghostscript-Argumentliste (rein funktional & direkt testbar).
pub fn build_ghostscript_args(
    input_pdf: &Path,
    output_pdf: &Path,
    opts: &GhostscriptOptions,
    def_file: Option<&Path>,
) -> Vec<String> {
    let mut args = vec![
        "-dSAFER".to_string(),
        "-dBATCH".to_string(),
        "-dNOPAUSE".to_string(),
        "-dQUIET".to_string(),
        "-sDEVICE=pdfwrite".to_string(),
    ];

    match opts.profile {
        GhostscriptProfile::Standard => {}
        GhostscriptProfile::Ebook => {
            args.extend([
                "-dCompatibilityLevel=1.5".to_string(),
                "-dPDFSETTINGS=/ebook".to_string(),
                "-dDownsampleColorImages=true".to_string(),
                "-dColorImageResolution=150".to_string(),
                "-dDownsampleGrayImages=true".to_string(),
                "-dGrayImageResolution=150".to_string(),
                "-dDownsampleMonoImages=true".to_string(),
                "-dMonoImageResolution=300".to_string(),
                "-dEmbedAllFonts=true".to_string(),
            ]);
        }
        GhostscriptProfile::Screen => {
            args.extend([
                "-dCompatibilityLevel=1.4".to_string(),
                "-dPDFSETTINGS=/screen".to_string(),
                "-dEmbedAllFonts=true".to_string(),
            ]);
        }
        GhostscriptProfile::PdfX3 => {
            args.extend([
                "-dPDFX".to_string(),
                "-dCompatibilityLevel=1.3".to_string(),
                "-sColorConversionStrategy=CMYK".to_string(),
                "-sProcessColorModel=DeviceCMYK".to_string(),
                "-dOverrideICC=true".to_string(),
                "-dEmbedAllFonts=true".to_string(),
                "-dSubsetFonts=true".to_string(),
            ]);
            if let Some(ref icc) = opts.icc_profile_path {
                args.push(format!("-sOutputICCProfile={}", icc.to_string_lossy()));
            }
        }
        GhostscriptProfile::PdfX4 => {
            args.extend([
                "-dPDFX".to_string(),
                "-dCompatibilityLevel=1.4".to_string(),
                "-sColorConversionStrategy=CMYK".to_string(),
                "-sProcessColorModel=DeviceCMYK".to_string(),
                "-dOverrideICC=true".to_string(),
                "-dEmbedAllFonts=true".to_string(),
                "-dSubsetFonts=true".to_string(),
            ]);
            if let Some(ref icc) = opts.icc_profile_path {
                args.push(format!("-sOutputICCProfile={}", icc.to_string_lossy()));
            }
        }
        GhostscriptProfile::PdfA2b => {
            args.extend([
                "-dPDFA=2".to_string(),
                "-dPDFACompatibilityPolicy=1".to_string(),
                "-sColorConversionStrategy=RGB".to_string(),
                "-sProcessColorModel=DeviceRGB".to_string(),
                "-dEmbedAllFonts=true".to_string(),
                "-dSubsetFonts=true".to_string(),
            ]);
        }
    }

    args.push(format!("-sOutputFile={}", output_pdf.to_string_lossy()));
    if let Some(def) = def_file {
        args.push(def.to_string_lossy().into_owned());
    }
    args.push(input_pdf.to_string_lossy().into_owned());
    args
}

/// Führt Ghostscript atomar auf `input_pdf` aus und liefert Vorher-/Nachher-Dateigrößen.
pub fn run_ghostscript(
    input_pdf: &Path,
    output_pdf: &Path,
    opts: &GhostscriptOptions,
) -> Result<GhostscriptResult, CoreError> {
    let input_bytes = fs::metadata(input_pdf)
        .map_err(|source| CoreError::Io {
            path: input_pdf.to_path_buf(),
            source,
        })?
        .len();

    if opts.profile == GhostscriptProfile::Standard {
        if input_pdf != output_pdf {
            fs::copy(input_pdf, output_pdf).map_err(|source| CoreError::Io {
                path: output_pdf.to_path_buf(),
                source,
            })?;
        }
        return Ok(GhostscriptResult {
            output_pdf: output_pdf.to_path_buf(),
            input_bytes,
            output_bytes: input_bytes,
            profile: opts.profile,
        });
    }

    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp_out = std::env::temp_dir().join(format!("sm_gs_out_{}_{}.pdf", std::process::id(), stamp));
    let def_file_opt: Option<PathBuf> = match opts.profile {
        GhostscriptProfile::PdfX3 | GhostscriptProfile::PdfX4 => {
            let p = std::env::temp_dir().join(format!("sm_pdfx_{}_{}.ps", std::process::id(), stamp));
            let content = build_pdfx_def_ps(opts.icc_profile_path.as_deref(), &opts.title);
            fs::write(&p, content.as_bytes()).map_err(|source| CoreError::Io {
                path: p.clone(),
                source,
            })?;
            Some(p)
        }
        GhostscriptProfile::PdfA2b => {
            let p = std::env::temp_dir().join(format!("sm_pdfa_{}_{}.ps", std::process::id(), stamp));
            let content = build_pdfa_def_ps(&opts.title);
            fs::write(&p, content.as_bytes()).map_err(|source| CoreError::Io {
                path: p.clone(),
                source,
            })?;
            Some(p)
        }
        _ => None,
    };

    let args = build_ghostscript_args(input_pdf, &tmp_out, opts, def_file_opt.as_deref());
    let mut cmd = Command::new(&opts.gs_binary);
    cmd.args(&args);
    configure_quiet_command(&mut cmd);

    let output = cmd.output();
    if let Some(ref def) = def_file_opt {
        let _ = fs::remove_file(def);
    }

    let output = output.map_err(|err| {
        let _ = fs::remove_file(&tmp_out);
        CoreError::TypstCompile(format!("Ghostscript konnte nicht gestartet werden: {err}"))
    })?;

    if !output.status.success() {
        let _ = fs::remove_file(&tmp_out);
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
        let detail = if !stderr.is_empty() { stderr } else { stdout };
        return Err(CoreError::TypstCompile(format!(
            "Ghostscript-Nachbearbeitung fehlgeschlagen ({}): {detail}",
            opts.profile.label()
        )));
    }

    if let Some(parent) = output_pdf.parent() {
        if !parent.as_os_str().is_empty() && !parent.exists() {
            fs::create_dir_all(parent).map_err(|source| CoreError::Io {
                path: parent.to_path_buf(),
                source,
            })?;
        }
    }

    let output_bytes = fs::metadata(&tmp_out)
        .map_err(|source| CoreError::Io {
            path: tmp_out.clone(),
            source,
        })?
        .len();

    if output_pdf.exists() {
        let _ = fs::remove_file(output_pdf);
    }
    if fs::rename(&tmp_out, output_pdf).is_err() {
        fs::copy(&tmp_out, output_pdf).map_err(|source| CoreError::Io {
            path: output_pdf.to_path_buf(),
            source,
        })?;
        let _ = fs::remove_file(&tmp_out);
    }

    Ok(GhostscriptResult {
        output_pdf: output_pdf.to_path_buf(),
        input_bytes,
        output_bytes,
        profile: opts.profile,
    })
}
