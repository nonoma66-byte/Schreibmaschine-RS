use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::Manager;

pub const PORTABLE_FLAG_NAME: &str = "portable.flag";

/// Aktiver Projekt- bzw. Dokumentordner für das strikt begrenzte `sm-asset`-Protokoll.
#[derive(Default)]
pub struct ActiveRootState(pub Mutex<Option<PathBuf>>);

#[derive(Debug, Clone)]
pub struct DataDirInfo {
    pub path: PathBuf,
    pub portable: bool,
}

/// Sucht den `assets`-Ordner im Entwicklungs-Workspace oder im gebündelten Ressourcenverzeichnis.
pub fn resolve_assets_dir(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let mut candidates = Vec::new();

    if let Ok(resource_dir) = app.path().resource_dir() {
        candidates.push(resource_dir.join("assets"));
    }

    if let Ok(exe) = std::env::current_exe() {
        if let Some(exe_dir) = exe.parent() {
            candidates.push(exe_dir.join("assets"));
        }
    }

    let dev_assets = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("assets");
    candidates.push(dev_assets);

    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("assets"));
    }

    for candidate in candidates {
        if candidate.join("templates").join("universal.typ").is_file()
            && candidate.join("presets").is_dir()
        {
            return Ok(candidate);
        }
    }

    Err(
        "Der Ordner 'assets' (templates/universal.typ und presets/) wurde nicht gefunden."
            .to_string(),
    )
}

/// Ermittelt den zentralen, beschreibbaren Datenordner.
/// Existiert `portable.flag` neben der Executable (oder im Dev-Workspace), wird `./data/` genutzt.
pub fn resolve_data_dir(app: &tauri::AppHandle) -> Result<DataDirInfo, String> {
    let mut flag_dirs = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(exe_dir) = exe.parent() {
            flag_dirs.push(exe_dir.to_path_buf());
        }
    }
    flag_dirs.push(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join(".."),
    );

    let info = if let Some(base) = flag_dirs
        .into_iter()
        .find(|dir| dir.join(PORTABLE_FLAG_NAME).is_file())
    {
        DataDirInfo {
            path: base.join("data"),
            portable: true,
        }
    } else {
        let path = app
            .path()
            .app_data_dir()
            .map_err(|e| format!("AppData-Verzeichnis nicht ermittelbar: {e}"))?;
        DataDirInfo {
            path,
            portable: false,
        }
    };

    for sub in ["", "themes", "plugins", "plugin_configs", "sounds", "splash", "notizen", "dicts", "csl", "icc"] {
        let target = if sub.is_empty() {
            info.path.clone()
        } else {
            info.path.join(sub)
        };
        if !target.exists() {
            fs::create_dir_all(&target).map_err(|e| {
                format!(
                    "Datenordner '{}' konnte nicht angelegt werden: {e}",
                    target.display()
                )
            })?;
        }
    }

    Ok(info)
}

/// Erzeugt die URL zum Laden einer Plugin-ES-Modul-Datei über das Custom-Protokoll `sm-plugin`.
pub fn plugin_entry_url(plugin_id: &str, entry: &str) -> String {
    let rel = entry.trim_start_matches('/');
    #[cfg(target_os = "windows")]
    {
        format!("http://sm-plugin.localhost/{plugin_id}/{rel}")
    }
    #[cfg(not(target_os = "windows"))]
    {
        format!("sm-plugin://localhost/{plugin_id}/{rel}")
    }
}

/// Basis-URL für lokale Projektmedien (`bilder/...`) über das Custom-Protokoll `sm-asset`.
pub fn asset_base_url() -> String {
    #[cfg(target_os = "windows")]
    {
        "http://sm-asset.localhost".to_string()
    }
    #[cfg(not(target_os = "windows"))]
    {
        "sm-asset://localhost".to_string()
    }
}

/// Basis-URL für Theme-Ressourcen (`<theme_id>/<pfad>`) über das Custom-Protokoll `sm-theme`.
pub fn theme_base_url() -> String {
    #[cfg(target_os = "windows")]
    {
        "http://sm-theme.localhost".to_string()
    }
    #[cfg(not(target_os = "windows"))]
    {
        "sm-theme://localhost".to_string()
    }
}
