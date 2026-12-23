use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::error::CoreError;

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone)]
pub struct CompileRequest {
    pub template_path: PathBuf,
    pub root_dir: PathBuf,
    pub chapters: Vec<String>,
    pub config_json: String,
    pub output_pdf: PathBuf,
}

#[derive(Debug, Clone)]
pub struct CompileResult {
    pub output_pdf: PathBuf,
    pub warnings: Vec<String>,
}

/// Abstraktion über die Typst-Satz-Engine (MVP: CLI; später z. B. eingebettetes `typst-as-lib`).
pub trait TypstCompiler: Send + Sync {
    fn compile(&self, req: &CompileRequest) -> Result<CompileResult, CoreError>;
}

#[derive(Debug, Clone)]
pub struct CliTypstCompiler {
    binary: PathBuf,
}

impl Default for CliTypstCompiler {
    fn default() -> Self {
        Self::new("typst")
    }
}

impl CliTypstCompiler {
    pub fn new(binary: impl Into<PathBuf>) -> Self {
        Self {
            binary: binary.into(),
        }
    }
}

impl TypstCompiler for CliTypstCompiler {
    fn compile(&self, req: &CompileRequest) -> Result<CompileResult, CoreError> {
        let template_src = fs::read_to_string(&req.template_path).map_err(|source| CoreError::Io {
            path: req.template_path.clone(),
            source,
        })?;

        if let Some(parent) = req.output_pdf.parent() {
            if !parent.as_os_str().is_empty() && !parent.exists() {
                fs::create_dir_all(parent).map_err(|source| CoreError::Io {
                    path: parent.to_path_buf(),
                    source,
                })?;
            }
        }

        let chapters_json = serde_json::to_string(&req.chapters)?;

        let mut cmd = Command::new(&self.binary);
        cmd.arg("compile")
            .arg("--root")
            .arg(&req.root_dir)
            .arg("--input")
            .arg(format!("config={}", req.config_json))
            .arg("--input")
            .arg(format!("chapters={}", chapters_json));

        if req.chapters.len() == 1 {
            cmd.arg("--input")
                .arg(format!("manuscript={}", req.chapters[0]));
        }

        cmd.arg("-")
            .arg(&req.output_pdf)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        let mut child = cmd.spawn().map_err(|err| {
            if err.kind() == std::io::ErrorKind::NotFound {
                CoreError::TypstNotFound
            } else {
                CoreError::TypstCompile(err.to_string())
            }
        })?;

        if let Some(mut stdin) = child.stdin.take() {
            stdin
                .write_all(template_src.as_bytes())
                .map_err(|err| CoreError::TypstCompile(err.to_string()))?;
        }

        let output = child
            .wait_with_output()
            .map_err(|err| CoreError::TypstCompile(err.to_string()))?;

        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();

        if !output.status.success() {
            return Err(CoreError::TypstCompile(if stderr.is_empty() {
                format!("Typst endete mit Status {}", output.status)
            } else {
                stderr
            }));
        }

        let warnings = stderr
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(ToOwned::to_owned)
            .collect();

        Ok(CompileResult {
            output_pdf: req.output_pdf.clone(),
            warnings,
        })
    }
}

struct TempDirGuard(PathBuf);

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Kompiliert ungespeicherten oder direkten Prosa-Typst-Text über ein temporäres Arbeitsverzeichnis.
pub fn compile_inline(
    compiler: &dyn TypstCompiler,
    template_path: &Path,
    content: &str,
    config_json: String,
    output_pdf: PathBuf,
) -> Result<CompileResult, CoreError> {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let seq = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    let temp_dir = std::env::temp_dir().join(format!("schreibmaschine_rs_{pid}_{stamp}_{seq}"));

    fs::create_dir_all(&temp_dir).map_err(|source| CoreError::Io {
        path: temp_dir.clone(),
        source,
    })?;
    let _guard = TempDirGuard(temp_dir.clone());

    let manuscript_path = temp_dir.join("manuscript.typ");
    fs::write(&manuscript_path, content.as_bytes()).map_err(|source| CoreError::Io {
        path: manuscript_path,
        source,
    })?;

    compiler.compile(&CompileRequest {
        template_path: template_path.to_path_buf(),
        root_dir: temp_dir,
        chapters: vec!["/manuscript.typ".to_string()],
        config_json,
        output_pdf,
    })
}

/// Wandelt einen Dateipfad in einen root-relativen Typst-Pfad mit `/` um (z. B. `"/kapitel_01.typ"`).
pub fn to_typst_root_relative(root_dir: &Path, file_path: &Path) -> Result<String, CoreError> {
    let canon_root = root_dir.canonicalize().map_err(|source| CoreError::Io {
        path: root_dir.to_path_buf(),
        source,
    })?;
    let canon_file = file_path.canonicalize().map_err(|source| CoreError::Io {
        path: file_path.to_path_buf(),
        source,
    })?;

    let rel = canon_file.strip_prefix(&canon_root).map_err(|_| {
        CoreError::InvalidPath(format!(
            "'{}' liegt nicht innerhalb von '{}'",
            file_path.display(),
            root_dir.display()
        ))
    })?;

    let parts: Vec<String> = rel
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();

    Ok(format!("/{}", parts.join("/")))
}
