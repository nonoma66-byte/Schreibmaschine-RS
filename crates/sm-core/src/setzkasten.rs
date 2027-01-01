//! Deklarative Buchschmuck-Stilpakete („Der Setzkasten“, Spec 023).
//!
//! Drei-Ebenen-Auflösung über `ResourceResolver` (`Project > User > Builtin`)
//! unter `<ebene>/setzkasten/<paket>/paket.toml` + SVGs mit dynamischer
//! Farb-Injektion (`currentColor`, `{{primary}}`, `{{accent}}`).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::CoreError;
use crate::resolver::{ResourceLayer, ResourceResolver};
use crate::settings::validate_id;

pub const SETZKASTEN_CATEGORY: &str = "setzkasten";
pub const SETZKASTEN_MANIFEST_NAME: &str = "paket.toml";
pub const VECTORS_SUBDIR: &str = "bilder/vektoren";
pub const MAX_SVG_BYTES: u64 = 128 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SetzkastenColors {
    pub primary: String,
    pub accent: String,
}

impl Default for SetzkastenColors {
    fn default() -> Self {
        Self {
            primary: "#2b2b2b".to_string(),
            accent: "#8b2626".to_string(),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SetzkastenElements {
    pub scene_break: String,
    pub chapter_head: String,
    pub dropcap_frame: String,
    pub seal: String,
    pub footer_progress: String,
    pub corner: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SetzkastenManifest {
    pub id: String,
    pub name: String,
    pub description: String,
    pub colors: SetzkastenColors,
    pub elements: SetzkastenElements,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveredSetzkasten {
    pub id: String,
    pub name: String,
    pub description: String,
    pub layer: ResourceLayer,
    pub dir: PathBuf,
    pub manifest: SetzkastenManifest,
    pub available_vignettes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetzkastenSummaryDto {
    pub id: String,
    pub name: String,
    pub description: String,
    pub layer: ResourceLayer,
    pub primary: String,
    pub accent: String,
    pub available_vignettes: Vec<String>,
}

impl From<&DiscoveredSetzkasten> for SetzkastenSummaryDto {
    fn from(d: &DiscoveredSetzkasten) -> Self {
        Self {
            id: d.id.clone(),
            name: d.name.clone(),
            description: d.description.clone(),
            layer: d.layer,
            primary: d.manifest.colors.primary.clone(),
            accent: d.manifest.colors.accent.clone(),
            available_vignettes: d.available_vignettes.clone(),
        }
    }
}

/// Laufzeit-SVGs für `universal.typ` (eingebettet in `sys.inputs.config`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ResolvedSetzkastenPayload {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub color_mode: String,
    #[serde(default)]
    pub initial_style: String,
    pub primary: String,
    pub accent: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scene_break: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chapter_head: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dropcap_frame: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seal: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub footer_progress: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub corner: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub vignettes: BTreeMap<String, String>,
}

/// Projekt-/Preset-Einstellungen für den Setzkasten (`[setzkasten]` in Presets / `projekt.toml`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SetzkastenConfig {
    pub paket: String,
    #[serde(default)]
    pub color_mode: String,
    pub primary_color: String,
    pub accent_color: String,
    #[serde(default)]
    pub initial_style: String,
    pub chapter_head: bool,
    pub framed_page_numbers: bool,
    pub mirror_corners: bool,
    pub footer_progress: bool,
    pub auto_dropcap: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resolved: Option<ResolvedSetzkastenPayload>,
}

/// Ersetzt `{{primary}}`, `{{accent}}` sowie (außer im Dark-Mode-fähigen HTML/EPUB) `currentColor`.
pub fn inject_svg_colors(
    svg: &str,
    primary: &str,
    accent: &str,
    keep_current_color: bool,
) -> String {
    let mut out = svg
        .replace("{{primary}}", primary)
        .replace("{{accent}}", accent);
    if !keep_current_color {
        out = out.replace("currentColor", primary);
    }
    out
}

fn read_svg_capped(path: &Path) -> Option<String> {
    let meta = fs::metadata(path).ok()?;
    if !meta.is_file() || meta.len() > MAX_SVG_BYTES {
        return None;
    }
    let raw = fs::read_to_string(path).ok()?;
    let clean = raw.strip_prefix('\u{feff}').unwrap_or(&raw).trim();
    if !clean.contains("<svg") {
        return None;
    }
    Some(clean.to_string())
}

fn collect_svg_stems(dir: &Path) -> Vec<String> {
    let Ok(rd) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut stems = Vec::new();
    for entry in rd.flatten() {
        let p = entry.path();
        if !p.is_file() {
            continue;
        }
        let is_svg = p
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("svg"));
        if is_svg {
            if let Some(stem) = p.file_stem().and_then(|s| s.to_str()) {
                stems.push(stem.to_string());
            }
        }
    }
    stems.sort_by_key(|a| a.to_lowercase());
    stems
}

fn load_manifest_from_dir(dir: &Path, layer: ResourceLayer) -> Option<DiscoveredSetzkasten> {
    let manifest_path = dir.join(SETZKASTEN_MANIFEST_NAME);
    if !manifest_path.is_file() {
        return None;
    }
    let raw = fs::read_to_string(&manifest_path).ok()?;
    let clean = raw.strip_prefix('\u{feff}').unwrap_or(&raw);
    let mut manifest: SetzkastenManifest = toml::from_str(clean).ok()?;
    if manifest.id.trim().is_empty() {
        manifest.id = dir.file_name()?.to_str()?.to_string();
    }
    if validate_id(&manifest.id).is_err() {
        return None;
    }
    if manifest.name.trim().is_empty() {
        manifest.name = manifest.id.clone();
    }
    let available_vignettes = collect_svg_stems(dir);
    Some(DiscoveredSetzkasten {
        id: manifest.id.clone(),
        name: manifest.name.clone(),
        description: manifest.description.clone(),
        layer,
        dir: dir.to_path_buf(),
        manifest,
        available_vignettes,
    })
}

/// Durchsucht alle 3 Ebenen (`Project > User > Builtin`) nach Setzkasten-Stilpaketen.
/// Pakete höherer Priorität überschreiben gleichnamige Pakete niedrigerer Priorität.
pub fn discover_setzkasten_packages(
    resolver: &ResourceResolver,
) -> Result<Vec<DiscoveredSetzkasten>, CoreError> {
    let mut by_id: BTreeMap<String, DiscoveredSetzkasten> = BTreeMap::new();
    for (layer, cat_dir) in resolver.list_dirs(SETZKASTEN_CATEGORY)? {
        let Ok(rd) = fs::read_dir(&cat_dir) else {
            continue;
        };
        for entry in rd.flatten() {
            let pkg_dir = entry.path();
            if !pkg_dir.is_dir() {
                continue;
            }
            if let Some(pkg) = load_manifest_from_dir(&pkg_dir, layer) {
                by_id.entry(pkg.id.clone()).or_insert(pkg);
            }
        }
    }
    let mut list: Vec<DiscoveredSetzkasten> = by_id.into_values().collect();
    list.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(list)
}

/// Lädt ein einzelnes Setzkasten-Paket nach `id` über alle 3 Ebenen.
pub fn load_setzkasten_package(
    resolver: &ResourceResolver,
    id: &str,
) -> Result<Option<DiscoveredSetzkasten>, CoreError> {
    let clean_id = id.trim();
    if clean_id.is_empty() {
        return Ok(None);
    }
    validate_id(clean_id)?;
    let rel = format!("{clean_id}/{SETZKASTEN_MANIFEST_NAME}");
    let Some(resolved) = resolver.resolve(SETZKASTEN_CATEGORY, &rel)? else {
        return Ok(None);
    };
    let Some(pkg_dir) = resolved.path.parent() else {
        return Ok(None);
    };
    Ok(load_manifest_from_dir(pkg_dir, resolved.layer))
}

fn load_element_value(pkg_dir: &Path, spec: &str) -> Option<String> {
    let trimmed = spec.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.starts_with("typst:") {
        return Some(trimmed.to_string());
    }
    // Path-Traversal-Schutz: nur Dateinamen/relative Pfade ohne `..`
    let rel = Path::new(trimmed);
    if rel.is_absolute()
        || rel
            .components()
            .any(|c| matches!(c, std::path::Component::ParentDir | std::path::Component::RootDir))
    {
        return None;
    }
    read_svg_capped(&pkg_dir.join(rel))
}

fn load_vignettes_from_dir(dir: &Path, out: &mut BTreeMap<String, String>) {
    let Ok(rd) = fs::read_dir(dir) else {
        return;
    };
    for entry in rd.flatten() {
        let p = entry.path();
        if !p.is_file() {
            continue;
        }
        let is_svg = p
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("svg"));
        if !is_svg {
            continue;
        }
        if let Some(stem) = p.file_stem().and_then(|s| s.to_str()) {
            if let Some(svg) = read_svg_capped(&p) {
                out.insert(stem.to_ascii_lowercase(), svg);
            }
        }
    }
}

/// Löst aktives Setzkasten-Paket + projektlokale Vignetten (`<projekt>/bilder/vektoren/*.svg`)
/// für die Übergabe an `universal.typ` auf.
pub fn resolve_setzkasten_runtime(
    resolver: &ResourceResolver,
    project_dir: Option<&Path>,
    cfg: &SetzkastenConfig,
    pure_black: bool,
) -> Result<Option<ResolvedSetzkastenPayload>, CoreError> {
    let pkg = if !cfg.paket.trim().is_empty() {
        load_setzkasten_package(resolver, &cfg.paket)?
    } else {
        None
    };

    let mut vignettes: BTreeMap<String, String> = BTreeMap::new();
    if let Some(ref p) = pkg {
        load_vignettes_from_dir(&p.dir, &mut vignettes);
    }
    if let Some(proj) = project_dir {
        let vec_dir = proj.join(VECTORS_SUBDIR);
        if vec_dir.is_dir() {
            load_vignettes_from_dir(&vec_dir, &mut vignettes);
        }
    }

    if pkg.is_none() && vignettes.is_empty() {
        return Ok(None);
    }

    let (id, name, default_primary, default_accent) = match pkg {
        Some(ref p) => (
            p.id.clone(),
            p.name.clone(),
            p.manifest.colors.primary.clone(),
            p.manifest.colors.accent.clone(),
        ),
        None => (
            String::new(),
            String::new(),
            "#2b2b2b".to_string(),
            "#8b2626".to_string(),
        ),
    };

    let mode = match cfg.color_mode.trim().to_ascii_lowercase().as_str() {
        "buchdruck-sw" => "buchdruck-sw".to_string(),
        "zweifarb" => "zweifarb".to_string(),
        "frei" => "frei".to_string(),
        _ if pure_black => "buchdruck-sw".to_string(),
        _ => "frei".to_string(),
    };
    let initial_style = if !cfg.initial_style.trim().is_empty() {
        cfg.initial_style.trim().to_ascii_lowercase()
    } else {
        "klassisch".to_string()
    };

    let raw_primary = if !cfg.primary_color.trim().is_empty() {
        cfg.primary_color.trim().to_string()
    } else {
        default_primary
    };
    let raw_accent = if !cfg.accent_color.trim().is_empty() {
        cfg.accent_color.trim().to_string()
    } else {
        default_accent
    };

    let (primary, accent) = if mode == "buchdruck-sw" || pure_black {
        ("#000000".to_string(), "#000000".to_string())
    } else if mode == "zweifarb" {
        ("#000000".to_string(), raw_accent)
    } else {
        (raw_primary, raw_accent)
    };

    let payload = if let Some(ref p) = pkg {
        ResolvedSetzkastenPayload {
            id,
            name,
            color_mode: mode,
            initial_style,
            primary,
            accent,
            scene_break: load_element_value(&p.dir, &p.manifest.elements.scene_break),
            chapter_head: load_element_value(&p.dir, &p.manifest.elements.chapter_head),
            dropcap_frame: load_element_value(&p.dir, &p.manifest.elements.dropcap_frame),
            seal: load_element_value(&p.dir, &p.manifest.elements.seal),
            footer_progress: load_element_value(&p.dir, &p.manifest.elements.footer_progress),
            corner: load_element_value(&p.dir, &p.manifest.elements.corner),
            vignettes,
        }
    } else {
        ResolvedSetzkastenPayload {
            id,
            name,
            color_mode: mode,
            initial_style,
            primary,
            accent,
            vignettes,
            ..Default::default()
        }
    };

    Ok(Some(payload))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn color_mode_buchdruck_sw_forces_pure_black() {
        let dir = std::env::temp_dir().join(format!(
            "sm_sk_test_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let proj = dir.join("proj");
        let vec_dir = proj.join(VECTORS_SUBDIR);
        fs::create_dir_all(&vec_dir).unwrap();
        fs::write(
            vec_dir.join("testvig.svg"),
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><circle cx="5" cy="5" r="4" fill="{{accent}}"/></svg>"##,
        )
        .unwrap();

        let resolver = ResourceResolver::new(Some(proj.clone()), dir.clone(), dir.clone());
        let mut cfg = SetzkastenConfig {
            color_mode: "buchdruck-sw".to_string(),
            primary_color: "#224466".to_string(),
            accent_color: "#9e1b1b".to_string(),
            initial_style: "negativ".to_string(),
            ..Default::default()
        };
        let sw = resolve_setzkasten_runtime(&resolver, Some(&proj), &cfg, false)
            .unwrap()
            .unwrap();
        assert_eq!(sw.color_mode, "buchdruck-sw");
        assert_eq!(sw.primary, "#000000");
        assert_eq!(sw.accent, "#000000");
        assert_eq!(sw.initial_style, "negativ");

        cfg.color_mode = "zweifarb".to_string();
        let two = resolve_setzkasten_runtime(&resolver, Some(&proj), &cfg, false)
            .unwrap()
            .unwrap();
        assert_eq!(two.primary, "#000000");
        assert_eq!(two.accent, "#9e1b1b");

        let _ = fs::remove_dir_all(&dir);
    }
}
