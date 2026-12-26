use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::CoreError;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Preset {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub page: PageConfig,
    #[serde(default)]
    pub typography: TypographyConfig,
    #[serde(default)]
    pub structure: StructureConfig,
    #[serde(default)]
    pub headers: HeaderConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct PageConfig {
    pub paper: String,
    pub width_mm: Option<f64>,
    pub height_mm: Option<f64>,
    pub two_sided: bool,
    pub margin_inside_mm: f64,
    pub margin_outside_mm: f64,
    pub margin_top_mm: f64,
    pub margin_bottom_mm: f64,
}

impl Default for PageConfig {
    fn default() -> Self {
        Self {
            paper: "a4".to_string(),
            width_mm: None,
            height_mm: None,
            two_sided: false,
            margin_inside_mm: 25.0,
            margin_outside_mm: 25.0,
            margin_top_mm: 25.0,
            margin_bottom_mm: 25.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct TypographyConfig {
    pub font_family: String,
    pub font_size_pt: f64,
    pub line_leading_em: f64,
    pub justify: bool,
    pub par_style: String,
    pub lang: String,
    pub caption_size: String,
    pub caption_italic: bool,
}

impl Default for TypographyConfig {
    fn default() -> Self {
        Self {
            font_family: "serif".to_string(),
            font_size_pt: 11.0,
            line_leading_em: 0.65,
            justify: true,
            par_style: "halfskip".to_string(),
            lang: "de".to_string(),
            caption_size: "small".to_string(),
            caption_italic: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct StructureConfig {
    pub chapter_start: String,
    pub heading_numbering: String,
    pub show_frontmatter: bool,
}

impl Default for StructureConfig {
    fn default() -> Self {
        Self {
            chapter_start: "flow".to_string(),
            heading_numbering: "none".to_string(),
            show_frontmatter: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct HeaderConfig {
    pub header_mode: String,
    pub header_rule: bool,
    pub page_num_pos: String,
    pub page_num_first: bool,
}

impl Default for HeaderConfig {
    fn default() -> Self {
        Self {
            header_mode: "none".to_string(),
            header_rule: true,
            page_num_pos: "bottom-center".to_string(),
            page_num_first: true,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ExportOverrides {
    pub font_size_pt: Option<f64>,
    pub chapter_start: Option<String>,
    pub justify: Option<bool>,
    pub header_mode: Option<String>,
    pub two_sided: Option<bool>,
    pub title: Option<String>,
    pub subtitle: Option<String>,
    pub author: Option<String>,
    pub lang: Option<String>,
    pub caption_size: Option<String>,
    pub caption_italic: Option<bool>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ExportMeta {
    pub title: String,
    pub subtitle: String,
    pub author: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EffectiveExportConfig {
    pub preset_id: String,
    pub page: PageConfig,
    pub typography: TypographyConfig,
    pub structure: StructureConfig,
    pub headers: HeaderConfig,
    pub meta: ExportMeta,
}

impl Preset {
    /// Kombiniert Preset-Defaults mit optionalen UI-/Projekt-Überschreibungen für `sys.inputs.config`.
    pub fn to_effective_config(&self, overrides: &ExportOverrides) -> EffectiveExportConfig {
        let mut page = self.page.clone();
        if let Some(two_sided) = overrides.two_sided {
            page.two_sided = two_sided;
        }

        let mut typography = self.typography.clone();
        if let Some(font_size_pt) = overrides.font_size_pt {
            if font_size_pt > 4.0 && font_size_pt < 72.0 {
                typography.font_size_pt = font_size_pt;
            }
        }
        if let Some(justify) = overrides.justify {
            typography.justify = justify;
        }
        if let Some(ref lang) = overrides.lang {
            let trimmed = lang.trim();
            if !trimmed.is_empty() {
                typography.lang = trimmed.to_string();
            }
        }
        if let Some(ref caption_size) = overrides.caption_size {
            let trimmed = caption_size.trim();
            if matches!(
                trimmed,
                "tiny" | "scriptsize" | "footnotesize" | "small" | "normal"
            ) {
                typography.caption_size = trimmed.to_string();
            }
        }
        if let Some(caption_italic) = overrides.caption_italic {
            typography.caption_italic = caption_italic;
        }

        let mut structure = self.structure.clone();
        if let Some(ref chapter_start) = overrides.chapter_start {
            let trimmed = chapter_start.trim();
            if !trimmed.is_empty() {
                structure.chapter_start = trimmed.to_string();
            }
        }

        let mut headers = self.headers.clone();
        if let Some(ref header_mode) = overrides.header_mode {
            let trimmed = header_mode.trim();
            if !trimmed.is_empty() {
                headers.header_mode = trimmed.to_string();
            }
        }

        let meta = ExportMeta {
            title: overrides.title.clone().unwrap_or_default(),
            subtitle: overrides.subtitle.clone().unwrap_or_default(),
            author: overrides.author.clone().unwrap_or_default(),
        };

        EffectiveExportConfig {
            preset_id: self.id.clone(),
            page,
            typography,
            structure,
            headers,
            meta,
        }
    }
}

/// Lädt ein einzelnes TOML-Preset.
pub fn load_preset(path: &Path) -> Result<Preset, CoreError> {
    let raw = fs::read_to_string(path).map_err(|source| CoreError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    let clean = raw.strip_prefix('\u{feff}').unwrap_or(&raw);
    toml::from_str(clean).map_err(|source| CoreError::TomlParse {
        path: path.to_path_buf(),
        source,
    })
}

/// Lädt alle `*.toml`-Presets aus einem Verzeichnis (sortiert nach Anzeigename).
pub fn load_presets_from_dir(dir: &Path) -> Result<Vec<Preset>, CoreError> {
    let entries = fs::read_dir(dir).map_err(|source| CoreError::Io {
        path: dir.to_path_buf(),
        source,
    })?;

    let mut presets = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|source| CoreError::Io {
            path: dir.to_path_buf(),
            source,
        })?;
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) == Some("toml") {
            presets.push(load_preset(&path)?);
        }
    }

    presets.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(presets)
}
