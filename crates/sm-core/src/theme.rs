use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::CoreError;
use crate::resolver::{ResolvedResource, ResourceResolver};
use crate::settings::validate_id;

pub const THEME_MANIFEST_NAME: &str = "theme.toml";
pub const THEME_CSS_NAME: &str = "style.css";

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct ThemePreview {
    pub image: Option<String>,
    pub desk_color: Option<String>,
    pub paper_color: Option<String>,
    pub accent_color: Option<String>,
    pub text_color: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ThemeAtmosphere {
    pub sound_profile: Option<String>,
    pub ruler_style: Option<String>,
    pub ambience_preset: Option<String>,
    pub splash_image: Option<String>,
    pub ui_click_style: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct ThemeDeskCorners {
    pub image: Option<String>,
    pub image_top: Option<String>,
    pub image_bottom: Option<String>,
    pub mode: String,
    pub size: String,
    pub opacity: f32,
}

impl Default for ThemeDeskCorners {
    fn default() -> Self {
        Self {
            image: None,
            image_top: None,
            image_bottom: None,
            mode: "mirror".to_string(),
            size: "140px".to_string(),
            opacity: 0.85,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct ThemeDeskProp {
    pub image: String,
    pub x: String,
    pub y: String,
    pub width: String,
    pub opacity: f32,
}

impl Default for ThemeDeskProp {
    fn default() -> Self {
        Self {
            image: String::new(),
            x: "0".to_string(),
            y: "0".to_string(),
            width: "120px".to_string(),
            opacity: 0.9,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct ThemeDesk {
    pub corners: Option<ThemeDeskCorners>,
    pub props: Vec<ThemeDeskProp>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct ThemeRuler {
    pub style: Option<String>,
    pub button_image: Option<String>,
    pub button_pressed_image: Option<String>,
    pub button_text_color: Option<String>,
    pub button_engraved: bool,
}

impl Default for ThemeRuler {
    fn default() -> Self {
        Self {
            style: None,
            button_image: None,
            button_pressed_image: None,
            button_text_color: None,
            button_engraved: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct ThemeGear {
    pub image: String,
    pub x: f32,
    pub y: f32,
    pub scale: f32,
    pub teeth: u32,
    pub direction: i8,
    pub layer: String,
    pub idle_rpm: f32,
}

impl Default for ThemeGear {
    fn default() -> Self {
        Self {
            image: String::new(),
            x: 0.5,
            y: 0.9,
            scale: 1.0,
            teeth: 24,
            direction: 1,
            layer: "behind".to_string(),
            idle_rpm: 0.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct ThemeMechanics {
    pub mode: String,
    pub chassis_image: Option<String>,
    pub gears: Vec<ThemeGear>,
    pub typebar_sprite: Option<String>,
    pub frames: u32,
    pub pivot_x: f32,
    pub pivot_y: f32,
    pub strike_ms: u32,
    pub return_ms: u32,
    pub color: Option<String>,
    pub core_color: Option<String>,
    pub glow: f32,
    pub afterglow_ms: u32,
}

impl Default for ThemeMechanics {
    fn default() -> Self {
        Self {
            mode: "typebar".to_string(),
            chassis_image: None,
            gears: Vec::new(),
            typebar_sprite: None,
            frames: 8,
            pivot_x: 0.5,
            pivot_y: 0.92,
            strike_ms: 35,
            return_ms: 95,
            color: None,
            core_color: None,
            glow: 14.0,
            afterglow_ms: 220,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeManifest {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default = "default_mode")]
    pub mode: String,
    #[serde(default)]
    pub author: String,
    #[serde(default = "default_version")]
    pub version: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub preview: ThemePreview,
    #[serde(default)]
    pub atmosphere: ThemeAtmosphere,
    #[serde(default)]
    pub desk: ThemeDesk,
    #[serde(default)]
    pub ruler: ThemeRuler,
    #[serde(default)]
    pub mechanics: ThemeMechanics,
}

fn default_mode() -> String {
    "light".to_string()
}

fn default_version() -> String {
    "1.0.0".to_string()
}

#[derive(Debug, Clone, Serialize)]
pub struct DiscoveredTheme {
    pub id: String,
    pub name: String,
    pub description: String,
    pub mode: String,
    pub author: String,
    pub version: String,
    pub source: String,
    pub tags: Vec<String>,
    pub preview: ThemePreview,
    pub atmosphere: ThemeAtmosphere,
    pub desk: ThemeDesk,
    pub ruler: ThemeRuler,
    pub mechanics: ThemeMechanics,
    #[serde(skip_serializing)]
    pub dir: PathBuf,
    #[serde(skip_serializing)]
    pub css_path: PathBuf,
}

fn scan_theme_dir(dir: &Path, source: &str, out: &mut BTreeMap<String, DiscoveredTheme>) {
    if !dir.is_dir() {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let manifest_path = path.join(THEME_MANIFEST_NAME);
        let css_path = path.join(THEME_CSS_NAME);
        if !manifest_path.is_file() || !css_path.is_file() {
            continue;
        }
        let Ok(raw) = fs::read_to_string(&manifest_path) else {
            continue;
        };
        let clean = raw.strip_prefix('\u{feff}').unwrap_or(&raw);
        let Ok(manifest) = toml::from_str::<ThemeManifest>(clean) else {
            continue;
        };
        if validate_id(&manifest.id).is_err() {
            continue;
        }

        out.insert(
            manifest.id.clone(),
            DiscoveredTheme {
                id: manifest.id,
                name: manifest.name,
                description: manifest.description,
                mode: manifest.mode,
                author: manifest.author,
                version: manifest.version,
                source: source.to_string(),
                tags: manifest.tags,
                preview: manifest.preview,
                atmosphere: manifest.atmosphere,
                desk: manifest.desk,
                ruler: manifest.ruler,
                mechanics: manifest.mechanics,
                dir: path,
                css_path,
            },
        );
    }
}

/// Scannt eingebaute und benutzerdefinierte Themes. Benutzer-Themes überschreiben Built-ins bei gleicher ID.
pub fn scan_themes(builtin_dir: &Path, user_dir: &Path) -> Result<Vec<DiscoveredTheme>, CoreError> {
    let mut map = BTreeMap::new();
    scan_theme_dir(builtin_dir, "builtin", &mut map);
    scan_theme_dir(user_dir, "user", &mut map);

    let mut themes: Vec<DiscoveredTheme> = map.into_values().collect();
    themes.sort_by(|a, b| {
        let rank = |id: &str| match id {
            "papier-hell" => 0,
            "nacht" => 1,
            _ => 2,
        };
        rank(&a.id)
            .cmp(&rank(&b.id))
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    Ok(themes)
}

/// Lädt die CSS-Datei eines erkannten Themes als UTF-8.
pub fn load_theme_css(themes: &[DiscoveredTheme], id: &str) -> Result<String, CoreError> {
    let theme = themes
        .iter()
        .find(|t| t.id == id)
        .ok_or_else(|| CoreError::ThemeNotFound(id.to_string()))?;
    fs::read_to_string(&theme.css_path).map_err(|source| CoreError::Io {
        path: theme.css_path.clone(),
        source,
    })
}

/// Löst eine Theme-Asset-Datei sicher über den 3-Ebenen-`ResourceResolver` auf.
pub fn resolve_theme_asset(
    resolver: &ResourceResolver,
    theme_id: &str,
    rel_path: &str,
) -> Result<Option<ResolvedResource>, CoreError> {
    validate_id(theme_id)?;
    let trimmed = rel_path.trim();
    if trimmed.is_empty() || trimmed.starts_with('/') || trimmed.starts_with('\\') {
        return Err(CoreError::InvalidPath(format!(
            "Ungültiger Theme-Asset-Pfad: '{rel_path}'"
        )));
    }
    resolver.resolve("themes", &format!("{theme_id}/{trimmed}"))
}

/// Schreibt `url(...)`-Pfade innerhalb einer Theme-`style.css` auf die sichere `sm-theme`-Origin um.
/// - `sm-theme://<id>/<path>` (inkl. `sm-theme://localhost/<id>/<path>`) -> `{origin}/{id}/{path}`
/// - Relative Pfade (`./bg.webp`, `fonts/a.woff2`) -> `{origin}/{theme_id}/{path}`
/// - `data:`, `http:`, `https:`, `sm-asset:`, `sm-plugin:`, `/...`, `#...` bleiben unverändert.
pub fn rewrite_theme_css_urls(css: &str, theme_id: &str, protocol_origin: &str) -> String {
    let origin = protocol_origin.trim_end_matches('/');
    let mut out = String::with_capacity(css.len() + 64);
    let mut rest = css;

    while let Some(pos) = find_css_url_token(rest) {
        out.push_str(&rest[..pos]);
        let after_prefix = &rest[pos + 4..]; // nach "url("
        let Some(close_rel) = find_url_closing_paren(after_prefix) else {
            out.push_str(&rest[pos..]);
            return out;
        };

        let raw_inner = &after_prefix[..close_rel];
        let trimmed = raw_inner.trim();
        let (quote, unquoted) = if trimmed.len() >= 2
            && ((trimmed.starts_with('"') && trimmed.ends_with('"'))
                || (trimmed.starts_with('\'') && trimmed.ends_with('\'')))
        {
            (Some(&trimmed[..1]), &trimmed[1..trimmed.len() - 1])
        } else {
            (None, trimmed)
        };

        let rewritten = rewrite_single_css_url(unquoted.trim(), theme_id, origin);
        out.push_str("url(");
        if let Some(q) = quote {
            out.push_str(q);
            out.push_str(&rewritten);
            out.push_str(q);
        } else {
            out.push_str(&rewritten);
        }
        out.push(')');

        rest = &after_prefix[close_rel + 1..];
    }

    out.push_str(rest);
    out
}

fn find_css_url_token(s: &str) -> Option<usize> {
    let bytes = s.as_bytes();
    let mut i = 0;
    while i + 4 <= bytes.len() {
        let is_url = (bytes[i] == b'u' || bytes[i] == b'U')
            && (bytes[i + 1] == b'r' || bytes[i + 1] == b'R')
            && (bytes[i + 2] == b'l' || bytes[i + 2] == b'L')
            && bytes[i + 3] == b'(';
        if is_url {
            let prev_ok = i == 0
                || !(bytes[i - 1].is_ascii_alphanumeric()
                    || bytes[i - 1] == b'-'
                    || bytes[i - 1] == b'_');
            if prev_ok {
                return Some(i);
            }
        }
        i += 1;
    }
    None
}

fn find_url_closing_paren(s: &str) -> Option<usize> {
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for (idx, ch) in s.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if ch == '\\' && quote.is_some() {
            escaped = true;
            continue;
        }
        if let Some(q) = quote {
            if ch == q {
                quote = None;
            }
        } else if ch == '"' || ch == '\'' {
            quote = Some(ch);
        } else if ch == ')' {
            return Some(idx);
        }
    }
    None
}

fn rewrite_single_css_url(url: &str, theme_id: &str, origin: &str) -> String {
    if url.is_empty() {
        return String::new();
    }
    let lower = url.to_ascii_lowercase();
    if let Some(rest) = lower.strip_prefix("sm-theme://") {
        let orig_rest = &url[url.len() - rest.len()..];
        let trimmed = orig_rest.trim_start_matches('/');
        let normalized = trimmed
            .strip_prefix("localhost/")
            .or_else(|| trimmed.strip_prefix("LOCALHOST/"))
            .unwrap_or(trimmed);
        return format!("{origin}/{}", normalized.trim_start_matches('/'));
    }

    if lower.starts_with("data:")
        || lower.starts_with("http:")
        || lower.starts_with("https:")
        || lower.starts_with("sm-asset:")
        || lower.starts_with("sm-plugin:")
        || url.starts_with('/')
        || url.starts_with('#')
    {
        return url.to_string();
    }

    let mut rel = url;
    while let Some(stripped) = rel.strip_prefix("./") {
        rel = stripped;
    }
    format!("{origin}/{theme_id}/{rel}")
}

/// Eingabe-Payload für das grafische Theme-Studio (Spec 022 §1).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ThemeStudioPayload {
    pub id: String,
    pub name: String,
    pub description: String,
    pub mode: String, // "light" | "dark"
    pub tags: Vec<String>,
    pub desk_color: String,
    pub paper_color: String,
    pub text_color: String,
    pub accent_color: String,
    pub material_bg: String,
    pub radius: u32,
    pub shadow: String,          // "soft" | "medium" | "strong" | "none"
    pub backdrop_blur: u32,      // px
    pub font_ui: String,
    pub font_editor: String,
    pub motion_duration: u32,    // ms
    pub indicator_style: String, // "led" | "pill" | "minimal" | "vintage"
    pub sound_profile: Option<String>,
    pub ambience_preset: Option<String>,
    pub ruler_style: Option<String>,
    pub splash_image: Option<String>,
}

impl Default for ThemeStudioPayload {
    fn default() -> Self {
        Self {
            id: "mein-theme".to_string(),
            name: "Mein Theme".to_string(),
            description: "Eigenes Theme aus dem Schreibmaschine-Theme-Studio.".to_string(),
            mode: "light".to_string(),
            tags: vec!["Eigenes".to_string()],
            desk_color: "#2f2b27".to_string(),
            paper_color: "#fbf8f1".to_string(),
            text_color: "#23201c".to_string(),
            accent_color: "#8a5a2b".to_string(),
            material_bg: "#f4efe6".to_string(),
            radius: 6,
            shadow: "medium".to_string(),
            backdrop_blur: 10,
            font_ui: "\"Segoe UI\", system-ui, sans-serif".to_string(),
            font_editor: "\"Courier Prime\", \"Courier New\", monospace".to_string(),
            motion_duration: 180,
            indicator_style: "led".to_string(),
            sound_profile: Some("mechanisch_klassisch".to_string()),
            ambience_preset: Some("soft_room".to_string()),
            ruler_style: Some("brass".to_string()),
            splash_image: None,
        }
    }
}

fn parse_hex_rgb(raw: &str) -> Option<(u8, u8, u8)> {
    let s = raw.trim().strip_prefix('#').unwrap_or(raw.trim());
    if s.len() == 3 && s.chars().all(|c| c.is_ascii_hexdigit()) {
        let mut chars = s.chars();
        let r = u8::from_str_radix(&format!("{0}{0}", chars.next()?), 16).ok()?;
        let g = u8::from_str_radix(&format!("{0}{0}", chars.next()?), 16).ok()?;
        let b = u8::from_str_radix(&format!("{0}{0}", chars.next()?), 16).ok()?;
        return Some((r, g, b));
    }
    if s.len() >= 6 && s[..6].chars().all(|c| c.is_ascii_hexdigit()) {
        let r = u8::from_str_radix(&s[0..2], 16).ok()?;
        let g = u8::from_str_radix(&s[2..4], 16).ok()?;
        let b = u8::from_str_radix(&s[4..6], 16).ok()?;
        return Some((r, g, b));
    }
    None
}

fn relative_luminance(rgb: (u8, u8, u8)) -> f64 {
    let chan = |c: u8| {
        let s = c as f64 / 255.0;
        if s <= 0.03928 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * chan(rgb.0) + 0.7152 * chan(rgb.1) + 0.0722 * chan(rgb.2)
}

/// Berechnet das exakte WCAG-2.1-Kontrastverhältnis zweier Hex-Farben (`1.0` bis `21.0`).
pub fn wcag_contrast_ratio(hex_a: &str, hex_b: &str) -> Option<f64> {
    let la = relative_luminance(parse_hex_rgb(hex_a)?);
    let lb = relative_luminance(parse_hex_rgb(hex_b)?);
    let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
    Some((((hi + 0.05) / (lo + 0.05)) * 100.0).round() / 100.0)
}

fn safe_css_color(raw: &str, fallback: &str) -> String {
    let trimmed = raw.trim();
    if parse_hex_rgb(trimmed).is_some() {
        trimmed.to_string()
    } else {
        fallback.to_string()
    }
}

fn safe_css_font(raw: &str, fallback: &str) -> String {
    let clean: String = raw
        .chars()
        .filter(|c| !matches!(c, ';' | '{' | '}' | '\r' | '\n'))
        .collect();
    let trimmed = clean.trim();
    if trimmed.is_empty() {
        fallback.to_string()
    } else {
        trimmed.to_string()
    }
}

fn render_studio_css(payload: &ThemeStudioPayload) -> String {
    let desk = safe_css_color(&payload.desk_color, "#2f2b27");
    let paper = safe_css_color(&payload.paper_color, "#fbf8f1");
    let text = safe_css_color(&payload.text_color, "#23201c");
    let accent = safe_css_color(&payload.accent_color, "#8a5a2b");
    let mat = safe_css_color(&payload.material_bg, "#f4efe6");
    let ui_text = if payload.mode.eq_ignore_ascii_case("dark") {
        "#ece6db"
    } else {
        "#23201c"
    };
    let shadow_css = match payload.shadow.trim().to_ascii_lowercase().as_str() {
        "none" => "none",
        "soft" => "0 8px 24px rgba(0, 0, 0, 0.16)",
        "strong" => "0 22px 56px rgba(0, 0, 0, 0.48)",
        _ => "0 14px 38px rgba(0, 0, 0, 0.30)",
    };
    let blur_px = payload.backdrop_blur.min(32);
    let radius_px = payload.radius.min(24);
    let motion_ms = payload.motion_duration.clamp(0, 800);
    let font_ui = safe_css_font(&payload.font_ui, "\"Segoe UI\", system-ui, sans-serif");
    let font_ed = safe_css_font(&payload.font_editor, "\"Courier Prime\", \"Courier New\", monospace");
    let ind_style = match payload.indicator_style.trim().to_ascii_lowercase().as_str() {
        "pill" | "minimal" | "vintage" => payload.indicator_style.trim().to_ascii_lowercase(),
        _ => "led".to_string(),
    };

    let (r, g, b) = parse_hex_rgb(&mat).unwrap_or((244, 239, 230));
    let drawer_bg = format!("rgba({r}, {g}, {b}, 0.88)");

    format!(
        ":root {{\n\
  --desk-bg: {desk};\n\
  --paper-bg: {paper};\n\
  --paper-text: {text};\n\
  --paper-accent: {accent};\n\
  --accent: {accent};\n\
  --surface: {mat};\n\
  --drawer-bg: {drawer_bg};\n\
  --drawer-text: {ui_text};\n\
  --control-bg: color-mix(in srgb, {mat} 72%, {paper});\n\
  --drawer-border: color-mix(in srgb, {ui_text} 16%, transparent);\n\
  --drawer-hover: color-mix(in srgb, {accent} 14%, transparent);\n\
  --paper-shadow: {shadow_css};\n\
  --radius: {radius_px}px;\n\
  --backdrop-blur: {blur_px}px;\n\
  --font-ui: {font_ui};\n\
  --font-editor: {font_ed};\n\
  --motion-duration: {motion_ms}ms;\n\
  --indicator-style: {ind_style};\n\
}}\n\
\n\
.sm-drawer,\n\
.sm-modal {{\n\
  backdrop-filter: blur(var(--backdrop-blur));\n\
}}\n"
    )
}

/// Speichert ein autarkes Theme-Paket (`theme.toml` + `style.css`) nach `<data_dir>/themes/<id>/`.
pub fn save_user_theme(
    data_dir: &Path,
    payload: &ThemeStudioPayload,
) -> Result<DiscoveredTheme, CoreError> {
    let id = payload.id.trim().to_ascii_lowercase();
    validate_id(&id)?;
    let theme_dir = data_dir.join("themes").join(&id);
    fs::create_dir_all(&theme_dir).map_err(|source| CoreError::Io {
        path: theme_dir.clone(),
        source,
    })?;

    let mode = if payload.mode.eq_ignore_ascii_case("dark") {
        "dark".to_string()
    } else {
        "light".to_string()
    };
    let manifest = ThemeManifest {
        id: id.clone(),
        name: if payload.name.trim().is_empty() {
            id.clone()
        } else {
            payload.name.trim().to_string()
        },
        description: payload.description.trim().to_string(),
        mode: mode.clone(),
        author: "Nutzer (Theme-Studio)".to_string(),
        version: "1.0.0".to_string(),
        tags: if payload.tags.is_empty() {
            vec!["Eigenes".to_string()]
        } else {
            payload.tags.clone()
        },
        preview: ThemePreview {
            image: None,
            desk_color: Some(safe_css_color(&payload.desk_color, "#2f2b27")),
            paper_color: Some(safe_css_color(&payload.paper_color, "#fbf8f1")),
            accent_color: Some(safe_css_color(&payload.accent_color, "#8a5a2b")),
            text_color: Some(safe_css_color(&payload.text_color, "#23201c")),
        },
        atmosphere: ThemeAtmosphere {
            sound_profile: payload.sound_profile.clone().filter(|s| !s.trim().is_empty()),
            ruler_style: payload.ruler_style.clone().filter(|s| !s.trim().is_empty()),
            ambience_preset: payload.ambience_preset.clone().filter(|s| !s.trim().is_empty()),
            splash_image: payload.splash_image.clone().filter(|s| !s.trim().is_empty()),
            ui_click_style: None,
        },
        desk: ThemeDesk::default(),
        ruler: ThemeRuler::default(),
        mechanics: ThemeMechanics::default(),
    };

    let toml_str = toml::to_string_pretty(&manifest)?;
    let css_str = render_studio_css(payload);

    let manifest_path = theme_dir.join(THEME_MANIFEST_NAME);
    let css_path = theme_dir.join(THEME_CSS_NAME);
    fs::write(&manifest_path, toml_str.as_bytes()).map_err(|source| CoreError::Io {
        path: manifest_path,
        source,
    })?;
    fs::write(&css_path, css_str.as_bytes()).map_err(|source| CoreError::Io {
        path: css_path.clone(),
        source,
    })?;

    Ok(DiscoveredTheme {
        id: manifest.id,
        name: manifest.name,
        description: manifest.description,
        mode: manifest.mode,
        author: manifest.author,
        version: manifest.version,
        source: "user".to_string(),
        tags: manifest.tags,
        preview: manifest.preview,
        atmosphere: manifest.atmosphere,
        desk: manifest.desk,
        ruler: manifest.ruler,
        mechanics: manifest.mechanics,
        dir: theme_dir,
        css_path,
    })
}

/// Exportiert ein Theme-Paket als `.zip` (kompletter Theme-Ordner) oder `.json`.
pub fn export_theme_bundle(
    assets_themes_dir: &Path,
    user_themes_dir: &Path,
    theme_id: &str,
    dest_path: &Path,
) -> Result<(), CoreError> {
    validate_id(theme_id)?;
    let user_dir = user_themes_dir.join(theme_id);
    let builtin_dir = assets_themes_dir.join(theme_id);
    let src_dir = if user_dir.is_dir() {
        user_dir
    } else if builtin_dir.is_dir() {
        builtin_dir
    } else {
        return Err(CoreError::InvalidPath(format!(
            "Theme '{theme_id}' nicht gefunden."
        )));
    };

    let ext = dest_path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .unwrap_or_default();

    if ext == "json" {
        let toml_raw = fs::read_to_string(src_dir.join(THEME_MANIFEST_NAME)).unwrap_or_default();
        let css_raw = fs::read_to_string(src_dir.join(THEME_CSS_NAME)).unwrap_or_default();
        let bundle = serde_json::json!({
            "format": "schreibmaschine-rs-theme-v1",
            "id": theme_id,
            "theme_toml": toml_raw,
            "style_css": css_raw,
        });
        let encoded = serde_json::to_string_pretty(&bundle)?;
        fs::write(dest_path, encoded.as_bytes()).map_err(|source| CoreError::Io {
            path: dest_path.to_path_buf(),
            source,
        })?;
        return Ok(());
    }

    crate::archive::create_zip_from_dir(&src_dir, dest_path, &[])?;
    Ok(())
}

/// Importiert ein Theme-Paket aus `.zip` (Zip-Slip-sicher) oder `.json` nach `<data_dir>/themes/<id>/`.
pub fn import_theme_bundle(src_path: &Path, data_dir: &Path) -> Result<DiscoveredTheme, CoreError> {
    let ext = src_path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .unwrap_or_default();

    let themes_root = data_dir.join("themes");
    fs::create_dir_all(&themes_root).map_err(|source| CoreError::Io {
        path: themes_root.clone(),
        source,
    })?;

    if ext == "json" {
        let raw = fs::read_to_string(src_path).map_err(|source| CoreError::Io {
            path: src_path.to_path_buf(),
            source,
        })?;
        let val: serde_json::Value = serde_json::from_str(&raw)?;
        let id = val
            .get("id")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        validate_id(&id)?;
        let toml_raw = val
            .get("theme_toml")
            .and_then(|v| v.as_str())
            .ok_or_else(|| CoreError::InvalidPath("JSON-Theme enthält kein 'theme_toml'.".to_string()))?;
        let css_raw = val
            .get("style_css")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let manifest: ThemeManifest = toml::from_str(toml_raw).map_err(|source| CoreError::TomlParse {
            path: src_path.to_path_buf(),
            source,
        })?;
        let target_dir = themes_root.join(&id);
        fs::create_dir_all(&target_dir).map_err(|source| CoreError::Io {
            path: target_dir.clone(),
            source,
        })?;
        fs::write(target_dir.join(THEME_MANIFEST_NAME), toml_raw.as_bytes()).map_err(|source| {
            CoreError::Io {
                path: target_dir.join(THEME_MANIFEST_NAME),
                source,
            }
        })?;
        fs::write(target_dir.join(THEME_CSS_NAME), css_raw.as_bytes()).map_err(|source| {
            CoreError::Io {
                path: target_dir.join(THEME_CSS_NAME),
                source,
            }
        })?;
        return Ok(DiscoveredTheme {
            id: manifest.id,
            name: manifest.name,
            description: manifest.description,
            mode: manifest.mode,
            author: manifest.author,
            version: manifest.version,
            source: "user".to_string(),
            tags: manifest.tags,
            preview: manifest.preview,
            atmosphere: manifest.atmosphere,
            desk: manifest.desk,
            ruler: manifest.ruler,
            mechanics: manifest.mechanics,
            css_path: target_dir.join(THEME_CSS_NAME),
            dir: target_dir,
        });
    }

    // ZIP-Import in Staging-Ordner, dann Manifest prüfen und verschieben
    let stem = src_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("imported-theme")
        .to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '-' })
        .collect::<String>();
    let safe_staging_name = if stem.is_empty() { "imported-theme".to_string() } else { stem };
    let staging = themes_root.join(format!(".staging-{safe_staging_name}"));
    if staging.exists() {
        let _ = fs::remove_dir_all(&staging);
    }
    fs::create_dir_all(&staging).map_err(|source| CoreError::Io {
        path: staging.clone(),
        source,
    })?;
    if let Err(err) = crate::archive::extract_zip_safe(src_path, &staging) {
        let _ = fs::remove_dir_all(&staging);
        return Err(err);
    }
    let manifest_path = staging.join(THEME_MANIFEST_NAME);
    if !manifest_path.is_file() {
        let _ = fs::remove_dir_all(&staging);
        return Err(CoreError::InvalidPath(
            "Theme-ZIP enthält keine theme.toml im Wurzelverzeichnis.".to_string(),
        ));
    }
    let toml_raw = fs::read_to_string(&manifest_path).map_err(|source| CoreError::Io {
        path: manifest_path.clone(),
        source,
    })?;
    let manifest: ThemeManifest = toml::from_str(&toml_raw).map_err(|source| CoreError::TomlParse {
        path: manifest_path,
        source,
    })?;
    if let Err(err) = validate_id(&manifest.id) {
        let _ = fs::remove_dir_all(&staging);
        return Err(err);
    }
    let target_dir = themes_root.join(&manifest.id);
    if target_dir.exists() {
        let _ = fs::remove_dir_all(&target_dir);
    }
    fs::rename(&staging, &target_dir).map_err(|source| CoreError::Io {
        path: target_dir.clone(),
        source,
    })?;

    Ok(DiscoveredTheme {
        id: manifest.id,
        name: manifest.name,
        description: manifest.description,
        mode: manifest.mode,
        author: manifest.author,
        version: manifest.version,
        source: "user".to_string(),
        tags: manifest.tags,
        preview: manifest.preview,
        atmosphere: manifest.atmosphere,
        desk: manifest.desk,
        ruler: manifest.ruler,
        mechanics: manifest.mechanics,
        css_path: target_dir.join(THEME_CSS_NAME),
        dir: target_dir,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn make_temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("sm_theme_test_{label}_{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn parses_manifest_with_and_without_tags_and_preview() {
        let minimal = r#"
id = "simple"
name = "Simple"
"#;
        let m1: ThemeManifest = toml::from_str(minimal).unwrap();
        assert!(m1.tags.is_empty());
        assert_eq!(m1.preview, ThemePreview::default());

        let full = r##"
id = "brass"
name = "Brass"
tags = ["Dunkel", "Messing"]

[preview]
image = "preview.png"
desk_color = "#1f1812"
paper_color = "#f6efe2"
accent_color = "#c59b38"
text_color = "#2b1d04"
"##;
        let m2: ThemeManifest = toml::from_str(full).unwrap();
        assert_eq!(m2.tags, vec!["Dunkel", "Messing"]);
        assert_eq!(m2.preview.image.as_deref(), Some("preview.png"));
        assert_eq!(m2.preview.desk_color.as_deref(), Some("#1f1812"));
        assert_eq!(m2.preview.paper_color.as_deref(), Some("#f6efe2"));
        assert_eq!(m2.preview.accent_color.as_deref(), Some("#c59b38"));
        assert_eq!(m2.preview.text_color.as_deref(), Some("#2b1d04"));
    }

    #[test]
    fn resolve_theme_asset_prefers_user_layer_and_blocks_traversal() {
        let root = make_temp_dir("resolve");
        let assets = root.join("assets");
        let data = root.join("data");
        let builtin_theme = assets.join("themes").join("demo");
        let user_theme = data.join("themes").join("demo");
        fs::create_dir_all(&builtin_theme).unwrap();
        fs::create_dir_all(&user_theme).unwrap();
        fs::write(builtin_theme.join("bg.webp"), b"builtin").unwrap();
        fs::write(user_theme.join("bg.webp"), b"user").unwrap();
        fs::write(root.join("secret.txt"), b"nope").unwrap();

        let resolver = ResourceResolver::new(None, data.clone(), assets.clone());
        let resolved = resolve_theme_asset(&resolver, "demo", "bg.webp")
            .unwrap()
            .expect("asset should resolve");
        assert_eq!(fs::read(resolved.path).unwrap(), b"user");

        assert!(resolve_theme_asset(&resolver, "demo", "../../secret.txt").is_err());
        assert!(resolve_theme_asset(&resolver, "../demo", "bg.webp").is_err());
        assert!(resolve_theme_asset(&resolver, "demo", "/abs.webp").is_err());

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rewrites_theme_css_urls_safely() {
        let css = r#"
@font-face { src: url("fonts/a.woff2") format("woff2"); }
.a { background: url('./bg.webp'); }
.b { background: url(sm-theme://other/tex.png); }
.c { background: url("sm-theme://localhost/demo/grain.webp"); }
.d { background: url("data:image/svg+xml;utf8,<svg/>"); }
.e { background: url(https://example.com/x.png); }
.f { filter: url(#noise); }
"#;
        let out = rewrite_theme_css_urls(css, "demo", "http://sm-theme.localhost");
        assert!(out.contains(r#"url("http://sm-theme.localhost/demo/fonts/a.woff2")"#));
        assert!(out.contains(r#"url('http://sm-theme.localhost/demo/bg.webp')"#));
        assert!(out.contains(r#"url(http://sm-theme.localhost/other/tex.png)"#));
        assert!(out.contains(r#"url("http://sm-theme.localhost/demo/grain.webp")"#));
        assert!(out.contains(r#"url("data:image/svg+xml;utf8,<svg/>")"#));
        assert!(out.contains(r#"url(https://example.com/x.png)"#));
        assert!(out.contains(r#"url(#noise)"#));
    }

    #[test]
    fn parses_spec009_theme_manifest_with_desk_ruler_and_mechanics() {
        let toml_src = r##"
id = "steampunk-test"
name = "Steampunk Test"
mode = "dark"
tags = ["Messing", "Uhrwerk"]

[atmosphere]
sound_profile = "mechanisch_klassisch"
ambience_preset = "clockwork_steam"
ui_click_style = "mechanical"

[desk.corners]
image = "corner.svg"
mode = "mirror"
size = "140px"
opacity = 0.85

[[desk.props]]
image = "watch.svg"
x = "24px"
y = "80px"
width = "96px"
opacity = 0.7

[ruler]
style = "brass"
button_image = "ruler_button.svg"
button_text_color = "#2b1d0e"
button_engraved = true

[mechanics]
mode = "typebar"
chassis_image = "chassis.svg"
typebar_sprite = "typebar_sprite.svg"
frames = 8
pivot_x = 0.5
pivot_y = 0.92
strike_ms = 35
return_ms = 95
color = "#00f0ff"
core_color = "#ffffff"
glow = 14.0
afterglow_ms = 220

[[mechanics.gears]]
image = "gear_big.svg"
x = 0.08
y = 0.90
scale = 1.1
teeth = 24
direction = 1
layer = "behind"
idle_rpm = 0.0
"##;
        let parsed: ThemeManifest = toml::from_str(toml_src).unwrap();
        assert_eq!(parsed.atmosphere.ui_click_style.as_deref(), Some("mechanical"));
        let corners = parsed.desk.corners.unwrap();
        assert_eq!(corners.image.as_deref(), Some("corner.svg"));
        assert_eq!(corners.mode, "mirror");
        assert_eq!(parsed.desk.props.len(), 1);
        assert_eq!(parsed.ruler.button_image.as_deref(), Some("ruler_button.svg"));
        assert!(parsed.ruler.button_engraved);
        assert_eq!(parsed.mechanics.mode, "typebar");
        assert_eq!(parsed.mechanics.frames, 8);
        assert_eq!(parsed.mechanics.gears.len(), 1);
        assert_eq!(parsed.mechanics.gears[0].teeth, 24);
        assert_eq!(parsed.mechanics.gears[0].layer, "behind");
    }
}
