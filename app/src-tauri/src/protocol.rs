use std::fs;
use std::path::Path;

use sm_core::{load_settings, resolve_plugin_asset, scan_plugins};
use tauri::http::{header, Method, Request, Response, StatusCode};

use crate::paths::{resolve_assets_dir, resolve_data_dir};

fn content_type_for(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase())
        .as_deref()
    {
        Some("js") | Some("mjs") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("json") => "application/json; charset=utf-8",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("webp") => "image/webp",
        Some("woff2") => "font/woff2",
        Some("txt") | Some("toml") => "text/plain; charset=utf-8",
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

    let raw_path = request.uri().path().trim_start_matches('/');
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
