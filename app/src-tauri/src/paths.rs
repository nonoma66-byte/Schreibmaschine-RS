use std::path::PathBuf;
use tauri::Manager;

/// Sucht den `assets`-Ordner im Entwicklungs-Workspace oder im gebündelten Ressourcenverzeichnis.
pub fn resolve_assets_dir(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let mut candidates = Vec::new();

    if let Ok(resource_dir) = app.path().resource_dir() {
        candidates.push(resource_dir.join("assets"));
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

    Err("Der Ordner 'assets' (templates/universal.typ und presets/) wurde nicht gefunden.".to_string())
}
