use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::CoreError;
use crate::settings::validate_id;

pub const THEME_MANIFEST_NAME: &str = "theme.toml";
pub const THEME_CSS_NAME: &str = "style.css";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ThemeAtmosphere {
    pub sound_profile: Option<String>,
    pub ruler_style: Option<String>,
    pub ambience_preset: Option<String>,
    pub splash_image: Option<String>,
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
    pub atmosphere: ThemeAtmosphere,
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
    pub atmosphere: ThemeAtmosphere,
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
                atmosphere: manifest.atmosphere,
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
