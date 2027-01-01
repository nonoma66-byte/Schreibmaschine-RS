use std::fs;
use std::path::Path;

use sm_core::{
    load_settings, resolve_plugin_asset, resolve_project_relative, resolve_theme_asset,
    scan_plugins, ResourceResolver,
};
use tauri::http::{header, Method, Request, Response, StatusCode};
use tauri::Manager;

use crate::paths::{resolve_assets_dir, resolve_data_dir, ActiveRootState};

fn content_type_for(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase())
        .as_deref()
    {
        Some("js") | Some("mjs") => "text/javascript; charset=utf-8",
        Some("wasm") => "application/wasm",
        Some("css") => "text/css; charset=utf-8",
        Some("json") => "application/json; charset=utf-8",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("webp") => "image/webp",
        Some("gif") => "image/gif",
        Some("woff2") => "font/woff2",
        Some("woff") => "font/woff",
        Some("ttf") => "font/ttf",
        Some("otf") => "font/otf",
        Some("txt") | Some("toml") | Some("csv") | Some("tsv") => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

fn error_response(status: StatusCode, msg: &str) -> Response<Vec<u8>> {
    Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, "text/plain; charset=utf-8")
        .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
        .header(header::CACHE_CONTROL, "no-store")
        .body(msg.as_bytes().to_vec())
        .expect("HTTP-Fehlerantwort")
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(hi), Some(lo)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                out.push((hi << 4) | lo);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(10 + b - b'a'),
        b'A'..=b'F' => Some(10 + b - b'A'),
        _ => None,
    }
}

/// Bedient `sm-plugin://<id>/<pfad>` sicher aus Built-in- oder Benutzer-Plugin-Ordnern.
pub fn handle_plugin_protocol(
    app: &tauri::AppHandle,
    request: Request<Vec<u8>>,
) -> Response<Vec<u8>> {
    if request.method() == Method::OPTIONS {
        return Response::builder()
            .status(StatusCode::NO_CONTENT)
            .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
            .header(header::ACCESS_CONTROL_ALLOW_METHODS, "GET, OPTIONS")
            .header(header::ACCESS_CONTROL_ALLOW_HEADERS, "*")
            .body(Vec::new())
            .expect("CORS-Antwort");
    }

    let raw_path = percent_decode(request.uri().path().trim_start_matches('/'));
    let Some((plugin_id, rel_path)) = raw_path.split_once('/') else {
        return error_response(StatusCode::BAD_REQUEST, "Ungültiger Plugin-Pfad.");
    };

    if plugin_id.is_empty() || rel_path.is_empty() {
        return error_response(StatusCode::BAD_REQUEST, "Plugin-ID oder Dateipfad fehlt.");
    }

    let Ok(assets_dir) = resolve_assets_dir(app) else {
        return error_response(StatusCode::INTERNAL_SERVER_ERROR, "Assets-Ordner fehlt.");
    };
    let Ok(data_dir) = resolve_data_dir(app) else {
        return error_response(StatusCode::INTERNAL_SERVER_ERROR, "Datenordner nicht verfügbar.");
    };
    let settings = load_settings(&data_dir.path).unwrap_or_default();
    let Ok(plugins) = scan_plugins(
        &assets_dir.join("plugins"),
        &data_dir.path.join("plugins"),
        &settings.plugin_states,
    ) else {
        return error_response(StatusCode::INTERNAL_SERVER_ERROR, "Plugin-Scan fehlgeschlagen.");
    };

    let Ok(asset_path) = resolve_plugin_asset(&plugins, plugin_id, rel_path) else {
        return error_response(StatusCode::NOT_FOUND, "Plugin-Asset nicht gefunden.");
    };

    let Ok(bytes) = fs::read(&asset_path) else {
        return error_response(StatusCode::INTERNAL_SERVER_ERROR, "Asset nicht lesbar.");
    };

    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, content_type_for(&asset_path))
        .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
        .header(header::CACHE_CONTROL, "no-store")
        .body(bytes)
        .expect("Plugin-Asset-Antwort")
}

/// Bedient `sm-asset://<rel_pfad>` strikt begrenzt auf den aktuell aktiven Projekt-/Dokumentordner.
pub fn handle_asset_protocol(
    app: &tauri::AppHandle,
    request: Request<Vec<u8>>,
) -> Response<Vec<u8>> {
    if request.method() == Method::OPTIONS {
        return Response::builder()
            .status(StatusCode::NO_CONTENT)
            .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
            .header(header::ACCESS_CONTROL_ALLOW_METHODS, "GET, OPTIONS")
            .header(header::ACCESS_CONTROL_ALLOW_HEADERS, "*")
            .body(Vec::new())
            .expect("CORS-Antwort");
    }

    let rel_path = percent_decode(request.uri().path().trim_start_matches('/'));
    if rel_path.is_empty() {
        return error_response(StatusCode::BAD_REQUEST, "Kein Dateipfad angegeben.");
    }

    let root = {
        let state = app.state::<ActiveRootState>();
        let Ok(guard) = state.0.lock() else {
            return error_response(StatusCode::INTERNAL_SERVER_ERROR, "Root-Status gesperrt.");
        };
        guard.clone()
    };

    let Some(active_root) = root else {
        return error_response(StatusCode::NOT_FOUND, "Kein aktiver Projektordner gesetzt.");
    };

    let Ok(asset_path) = resolve_project_relative(&active_root, &rel_path) else {
        return error_response(StatusCode::NOT_FOUND, "Asset nicht gefunden oder unzulässig.");
    };

    let Ok(bytes) = fs::read(&asset_path) else {
        return error_response(StatusCode::INTERNAL_SERVER_ERROR, "Asset nicht lesbar.");
    };

    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, content_type_for(&asset_path))
        .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
        .header(header::CACHE_CONTROL, "no-store")
        .body(bytes)
        .expect("Asset-Antwort")
}

/// Bedient `sm-theme://<id>/<pfad>` sicher über den 3-Ebenen-`ResourceResolver`.
pub fn handle_theme_protocol(
    app: &tauri::AppHandle,
    request: Request<Vec<u8>>,
) -> Response<Vec<u8>> {
    if request.method() == Method::OPTIONS {
        return Response::builder()
            .status(StatusCode::NO_CONTENT)
            .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
            .header(header::ACCESS_CONTROL_ALLOW_METHODS, "GET, OPTIONS")
            .header(header::ACCESS_CONTROL_ALLOW_HEADERS, "*")
            .body(Vec::new())
            .expect("CORS-Antwort");
    }

    let raw_path = percent_decode(request.uri().path().trim_start_matches('/'));
    let Some((theme_id, rel_path)) = raw_path.split_once('/') else {
        return error_response(StatusCode::BAD_REQUEST, "Ungültiger Theme-Pfad.");
    };
    if theme_id.is_empty() || rel_path.is_empty() {
        return error_response(StatusCode::BAD_REQUEST, "Theme-ID oder Dateipfad fehlt.");
    }

    let Ok(assets_dir) = resolve_assets_dir(app) else {
        return error_response(StatusCode::INTERNAL_SERVER_ERROR, "Assets-Ordner fehlt.");
    };
    let Ok(data_dir) = resolve_data_dir(app) else {
        return error_response(StatusCode::INTERNAL_SERVER_ERROR, "Datenordner nicht verfügbar.");
    };
    let active_root = app
        .state::<ActiveRootState>()
        .0
        .lock()
        .ok()
        .and_then(|g| g.clone());

    let resolver = ResourceResolver::new(active_root, data_dir.path, assets_dir);
    let Ok(Some(resolved)) = resolve_theme_asset(&resolver, theme_id, rel_path) else {
        return error_response(StatusCode::NOT_FOUND, "Theme-Asset nicht gefunden.");
    };
    let Ok(bytes) = fs::read(&resolved.path) else {
        return error_response(StatusCode::INTERNAL_SERVER_ERROR, "Theme-Asset nicht lesbar.");
    };

    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, content_type_for(&resolved.path))
        .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
        .header(header::CACHE_CONTROL, "no-store")
        .body(bytes)
        .expect("Theme-Asset-Antwort")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wasm_content_type_is_application_wasm() {
        assert_eq!(content_type_for(Path::new("mikrotypo.wasm")), "application/wasm");
        assert_eq!(content_type_for(Path::new("TEST.WASM")), "application/wasm");
    }
}
