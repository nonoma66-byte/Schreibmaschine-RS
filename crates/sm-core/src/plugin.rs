use std::collections::BTreeMap;
use std::fs;
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::CoreError;
use crate::settings::validate_id;

pub const PLUGIN_MANIFEST_NAME: &str = "plugin.toml";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginManifest {
    pub id: String,
    pub name: String,
    #[serde(default = "default_version")]
    pub version: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub author: String,
    #[serde(default = "default_entry")]
    pub entry: String,
    #[serde(default = "default_enabled")]
    pub enabled_by_default: bool,
}

fn default_version() -> String {
    "0.1.0".to_string()
}

fn default_entry() -> String {
    "index.js".to_string()
}

fn default_enabled() -> bool {
    true
}

#[derive(Debug, Clone, Serialize)]
pub struct DiscoveredPlugin {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub author: String,
    pub entry: String,
    pub enabled: bool,
    pub source: String,
    #[serde(skip_serializing)]
    pub dir: PathBuf,
}

fn is_safe_relative(rel_path: &str) -> bool {
    if rel_path.is_empty() {
        return false;
    }
    let path = Path::new(rel_path);
    if path.is_absolute() {
        return false;
    }
    path.components().all(|c| match c {
        Component::CurDir | Component::Normal(_) => true,
        Component::ParentDir | Component::RootDir | Component::Prefix(_) => false,
    })
}

fn scan_plugin_dir(
    dir: &Path,
    source: &str,
    plugin_states: &BTreeMap<String, bool>,
    out: &mut BTreeMap<String, DiscoveredPlugin>,
) {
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
        let manifest_path = path.join(PLUGIN_MANIFEST_NAME);
        if !manifest_path.is_file() {
            continue;
        }
        // Defekte Manifeste dürfen den Scan anderer Plugins nicht abbrechen.
        let Ok(raw) = fs::read_to_string(&manifest_path) else {
            continue;
        };
        let clean = raw.strip_prefix('\u{feff}').unwrap_or(&raw);
        let Ok(manifest) = toml::from_str::<PluginManifest>(clean) else {
            continue;
        };
        if validate_id(&manifest.id).is_err() || !is_safe_relative(&manifest.entry) {
            continue;
        }
        let enabled = plugin_states
            .get(&manifest.id)
            .copied()
            .unwrap_or(manifest.enabled_by_default);

        out.insert(
            manifest.id.clone(),
            DiscoveredPlugin {
                id: manifest.id,
                name: manifest.name,
                version: manifest.version,
                description: manifest.description,
                author: manifest.author,
                entry: manifest.entry,
                enabled,
                source: source.to_string(),
                dir: path,
            },
        );
    }
}

/// Scannt eingebaute und benutzerdefinierte Plugins. Benutzer-Plugins überschreiben Built-ins bei gleicher ID.
pub fn scan_plugins(
    builtin_dir: &Path,
    user_dir: &Path,
    plugin_states: &BTreeMap<String, bool>,
) -> Result<Vec<DiscoveredPlugin>, CoreError> {
    let mut map = BTreeMap::new();
    scan_plugin_dir(builtin_dir, "builtin", plugin_states, &mut map);
    scan_plugin_dir(user_dir, "user", plugin_states, &mut map);

    let mut plugins: Vec<DiscoveredPlugin> = map.into_values().collect();
    plugins.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(plugins)
}

/// Löst eine Plugin-Datei sicher innerhalb des jeweiligen Plugin-Ordners auf (Traversal-Schutz).
pub fn resolve_plugin_asset(
    plugins: &[DiscoveredPlugin],
    plugin_id: &str,
    rel_path: &str,
) -> Result<PathBuf, CoreError> {
    validate_id(plugin_id)?;
    let normalized = rel_path.trim_start_matches('/');
    if !is_safe_relative(normalized) {
        return Err(CoreError::InvalidPath(format!(
            "Unsicherer Plugin-Asset-Pfad: '{rel_path}'"
        )));
    }

    let plugin = plugins
        .iter()
        .find(|p| p.id == plugin_id)
        .ok_or_else(|| CoreError::PluginNotFound(plugin_id.to_string()))?;

    let canon_dir = plugin.dir.canonicalize().map_err(|source| CoreError::Io {
        path: plugin.dir.clone(),
        source,
    })?;
    let candidate = canon_dir.join(normalized);
    let canon_file = candidate.canonicalize().map_err(|source| CoreError::Io {
        path: candidate,
        source,
    })?;

    if !canon_file.starts_with(&canon_dir) || !canon_file.is_file() {
        return Err(CoreError::InvalidPath(format!(
            "Asset '{rel_path}' liegt außerhalb von Plugin '{plugin_id}'."
        )));
    }

    Ok(canon_file)
}
