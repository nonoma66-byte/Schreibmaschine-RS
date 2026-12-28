//! Automatische Erkennung optionaler externer Werkzeuge (Ghostscript, Pandoc)
//! sowie installierter ECI-ICC-Farbprofile (Spec 017).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};

use crate::settings::ToolsSettings;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
pub(crate) const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolStatus {
    pub found: bool,
    pub path: Option<String>,
    pub version: Option<String>,
    pub source: String,
}

impl ToolStatus {
    pub fn missing() -> Self {
        Self {
            found: false,
            path: None,
            version: None,
            source: "missing".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolsStatusReport {
    pub ghostscript: ToolStatus,
    pub pandoc: ToolStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IccProfileInfo {
    pub name: String,
    pub path: String,
    pub source: String,
}

/// Konfiguriert einen Kindprozess unter Windows ohne aufblitzendes Konsolenfenster.
pub(crate) fn configure_quiet_command(cmd: &mut Command) {
    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
}

fn probe_binary_version(candidate: &Path, args: &[&str]) -> Option<String> {
    let mut cmd = Command::new(candidate);
    cmd.args(args);
    configure_quiet_command(&mut cmd);
    let out = cmd.output().ok()?;
    if !out.status.success() {
        return None;
    }
    let stdout = String::from_utf8_lossy(&out.stdout);
    let first = stdout
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())?
        .to_string();
    if first.is_empty() {
        return None;
    }
    Some(first)
}

fn resolve_from_path(names: &[&str]) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let Some(path_var) = std::env::var_os("PATH") else {
        return found;
    };
    for dir in std::env::split_paths(&path_var) {
        for name in names {
            let p = dir.join(name);
            if p.is_file() {
                found.push(p);
            }
        }
    }
    found
}

fn ghostscript_standard_paths() -> Vec<PathBuf> {
    let mut out = Vec::new();
    #[cfg(windows)]
    {
        for base in [
            PathBuf::from(r"C:\Program Files\gs"),
            PathBuf::from(r"C:\Program Files (x86)\gs"),
        ] {
            if let Ok(rd) = fs::read_dir(&base) {
                let mut dirs: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
                dirs.sort();
                dirs.reverse(); // neueste Version zuerst
                for d in dirs {
                    for exe in ["gswin64c.exe", "gswin32c.exe"] {
                        let cand = d.join("bin").join(exe);
                        if cand.is_file() {
                            out.push(cand);
                        }
                    }
                }
            }
        }
    }
    #[cfg(not(windows))]
    {
        for p in ["/usr/bin/gs", "/usr/local/bin/gs", "/opt/homebrew/bin/gs"] {
            let pb = PathBuf::from(p);
            if pb.is_file() {
                out.push(pb);
            }
        }
    }
    out
}

fn pandoc_standard_paths() -> Vec<PathBuf> {
    let mut out = Vec::new();
    #[cfg(windows)]
    {
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            let p = PathBuf::from(local).join("Pandoc").join("pandoc.exe");
            if p.is_file() {
                out.push(p);
            }
        }
        for p in [
            r"C:\Program Files\Pandoc\pandoc.exe",
            r"C:\Program Files (x86)\Pandoc\pandoc.exe",
        ] {
            let pb = PathBuf::from(p);
            if pb.is_file() {
                out.push(pb);
            }
        }
    }
    #[cfg(not(windows))]
    {
        for p in [
            "/usr/bin/pandoc",
            "/usr/local/bin/pandoc",
            "/opt/homebrew/bin/pandoc",
        ] {
            let pb = PathBuf::from(p);
            if pb.is_file() {
                out.push(pb);
            }
        }
    }
    out
}

fn parse_pandoc_version(line: &str) -> String {
    line.strip_prefix("pandoc ")
        .or_else(|| line.strip_prefix("pandoc.exe "))
        .unwrap_or(line)
        .trim()
        .to_string()
}

/// Erkennt Ghostscript (Custom-Pfad → PATH → Standardpfade) und verifiziert per `--version`.
pub fn detect_ghostscript(custom_path: Option<&str>) -> ToolStatus {
    if let Some(raw) = custom_path.map(str::trim).filter(|s| !s.is_empty()) {
        let p = PathBuf::from(raw);
        if p.is_file() {
            if let Some(ver) = probe_binary_version(&p, &["--version"]) {
                return ToolStatus {
                    found: true,
                    path: Some(p.to_string_lossy().into_owned()),
                    version: Some(ver),
                    source: "custom".to_string(),
                };
            }
        }
    }

    let names: &[&str] = if cfg!(windows) {
        &["gswin64c.exe", "gswin32c.exe", "gs.exe"]
    } else {
        &["gs"]
    };
    for cand in resolve_from_path(names) {
        if let Some(ver) = probe_binary_version(&cand, &["--version"]) {
            return ToolStatus {
                found: true,
                path: Some(cand.to_string_lossy().into_owned()),
                version: Some(ver),
                source: "path".to_string(),
            };
        }
    }

    for cand in ghostscript_standard_paths() {
        if let Some(ver) = probe_binary_version(&cand, &["--version"]) {
            return ToolStatus {
                found: true,
                path: Some(cand.to_string_lossy().into_owned()),
                version: Some(ver),
                source: "standard".to_string(),
            };
        }
    }

    ToolStatus::missing()
}

/// Erkennt Pandoc (Custom-Pfad → PATH → Standardpfade) und verifiziert per `--version` (lehnt defekte Shims ab).
pub fn detect_pandoc(custom_path: Option<&str>) -> ToolStatus {
    if let Some(raw) = custom_path.map(str::trim).filter(|s| !s.is_empty()) {
        let p = PathBuf::from(raw);
        if p.is_file() {
            if let Some(ver) = probe_binary_version(&p, &["--version"]) {
                return ToolStatus {
                    found: true,
                    path: Some(p.to_string_lossy().into_owned()),
                    version: Some(parse_pandoc_version(&ver)),
                    source: "custom".to_string(),
                };
            }
        }
    }

    let names: &[&str] = if cfg!(windows) {
        &["pandoc.exe", "pandoc"]
    } else {
        &["pandoc"]
    };
    for cand in resolve_from_path(names) {
        if let Some(ver) = probe_binary_version(&cand, &["--version"]) {
            return ToolStatus {
                found: true,
                path: Some(cand.to_string_lossy().into_owned()),
                version: Some(parse_pandoc_version(&ver)),
                source: "path".to_string(),
            };
        }
    }

    for cand in pandoc_standard_paths() {
        if let Some(ver) = probe_binary_version(&cand, &["--version"]) {
            return ToolStatus {
                found: true,
                path: Some(cand.to_string_lossy().into_owned()),
                version: Some(parse_pandoc_version(&ver)),
                source: "standard".to_string(),
            };
        }
    }

    ToolStatus::missing()
}

/// Prüft beide optionalen Werkzeuge auf einmal.
pub fn detect_all_tools(settings: &ToolsSettings) -> ToolsStatusReport {
    ToolsStatusReport {
        ghostscript: detect_ghostscript(Some(&settings.ghostscript_path)),
        pandoc: detect_pandoc(Some(&settings.pandoc_path)),
    }
}

fn scan_icc_dir(dir: &Path, source: &str, out: &mut Vec<IccProfileInfo>) {
    if !dir.is_dir() {
        return;
    }
    let Ok(rd) = fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            if path.file_name().and_then(|n| n.to_str()) == Some(".installed") {
                continue;
            }
            scan_icc_dir(&path, source, out);
        } else if path.is_file() {
            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if ext == "icc" || ext == "icm" {
                let name = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("ICC-Profil")
                    .to_string();
                out.push(IccProfileInfo {
                    name,
                    path: path.to_string_lossy().into_owned(),
                    source: source.to_string(),
                });
            }
        }
    }
}

/// Listet alle installierten `.icc`/`.icm`-Farbprofile aus `<projekt>/icc/` und `<data_dir>/icc/`.
pub fn list_installed_icc_profiles(data_dir: &Path, project_dir: Option<&Path>) -> Vec<IccProfileInfo> {
    let mut out = Vec::new();
    if let Some(proj) = project_dir {
        scan_icc_dir(&proj.join("icc"), "project", &mut out);
    }
    scan_icc_dir(&data_dir.join("icc"), "user", &mut out);
    out
}
