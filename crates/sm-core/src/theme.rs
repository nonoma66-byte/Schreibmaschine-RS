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
