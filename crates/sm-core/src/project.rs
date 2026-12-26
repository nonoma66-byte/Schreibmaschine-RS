use std::fs;
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::document::write_manuscript;
use crate::error::CoreError;

pub const PROJECT_MANIFEST_NAME: &str = "projekt.toml";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ProjectLayoutOverrides {
    pub paper: Option<String>,
    pub width: Option<String>,
    pub height: Option<String>,
    pub orientation: Option<String>,
    pub binding: Option<String>,
    pub margin_inside: Option<String>,
    pub margin_outside: Option<String>,
    pub margin_top: Option<String>,
    pub margin_bottom: Option<String>,
    pub binding_correction: Option<String>,
    pub font: Option<String>,
    pub font_size: Option<String>,
    pub paragraph_style: Option<String>,
    pub oldstyle_figures: Option<bool>,
    pub pure_black_text: Option<bool>,
    pub din5008_form: Option<String>,
    pub din5008_fold_marks: Option<bool>,
    pub din5008_unlock_margins: Option<bool>,
    pub din5008_footer: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ProjectLayout {
    pub preset: Option<String>,
    pub overrides: ProjectLayoutOverrides,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ProjectBibliography {
    pub file: String,
    pub csl: String,
    pub mode: String,
}

impl Default for ProjectBibliography {
    fn default() -> Self {
        Self {
            file: "literatur.bib".to_string(),
            csl: "din-1505-2.csl".to_string(),
            mode: "global".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ProjectFootnotes {
    pub numbering: String,
}

impl Default for ProjectFootnotes {
    fn default() -> Self {
        Self {
            numbering: "project".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ProjectUiConfig {
    pub theme: String,
    pub hunspell_lang: String,
    pub word_goal: u32,
}

impl Default for ProjectUiConfig {
    fn default() -> Self {
        Self {
            theme: String::new(),
            hunspell_lang: "de_DE".to_string(),
            word_goal: 0,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ProjectTypography {
    pub quotes: Option<String>,
    pub italicize_quote_marks: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectManifest {
    #[serde(alias = "meta")]
    pub project: ProjectMeta,
    #[serde(default)]
    pub chapters: Vec<ChapterEntry>,
    #[serde(default)]
    pub layout: ProjectLayout,
    #[serde(default)]
    pub typography: ProjectTypography,
    #[serde(default)]
    pub bibliography: ProjectBibliography,
    #[serde(default)]
    pub footnotes: ProjectFootnotes,
    #[serde(default)]
    pub project_ui: ProjectUiConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectMeta {
    pub title: String,
    #[serde(default)]
    pub subtitle: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub editor: String,
    #[serde(default)]
    pub volume: String,
    #[serde(default)]
    pub isbn: String,
    #[serde(default = "default_lang")]
    pub lang: String,
    #[serde(default)]
    pub default_preset: Option<String>,
}

fn default_lang() -> String {
    "de".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChapterEntry {
    pub title: String,
    pub file: String,
}

#[derive(Debug, Clone)]
pub struct LoadedProject {
    pub root_dir: PathBuf,
    pub manifest_path: PathBuf,
    pub manifest: ProjectManifest,
}

/// Erzeugt einen sauberen, kollisionsfreundlichen ASCII-Dateinamen-Slug.
fn slugify_ascii(input: &str) -> String {
    let mut out = String::new();
    let mut last_dash = false;
    for ch in input.chars() {
        let mapped = match ch {
            'ä' | 'Ä' => "ae",
            'ö' | 'Ö' => "oe",
            'ü' | 'Ü' => "ue",
            'ß' => "ss",
            c if c.is_ascii_alphanumeric() => {
                out.push(c.to_ascii_lowercase());
                last_dash = false;
                continue;
            }
            _ => {
                if !out.is_empty() && !last_dash {
                    out.push('-');
                    last_dash = true;
                }
                continue;
            }
        };
        out.push_str(mapped);
        last_dash = false;
    }
    let trimmed = out.trim_matches('-').to_string();
    if trimmed.is_empty() {
        "kapitel".to_string()
    } else {
        trimmed.chars().take(48).collect()
    }
}

/// Speichert das Projektmanifest lesbar als UTF-8-TOML.
pub fn save_project_manifest(
    manifest_path: &Path,
    manifest: &ProjectManifest,
) -> Result<(), CoreError> {
    if let Some(parent) = manifest_path.parent() {
        if !parent.as_os_str().is_empty() && !parent.exists() {
            fs::create_dir_all(parent).map_err(|source| CoreError::Io {
                path: parent.to_path_buf(),
                source,
            })?;
        }
    }
    let content = toml::to_string_pretty(manifest)?;
    fs::write(manifest_path, content.as_bytes()).map_err(|source| CoreError::Io {
        path: manifest_path.to_path_buf(),
        source,
    })
}

/// Legt ein neues Projekt inkl. `projekt.toml`, erstem Kapitel und Standardordnern an.
pub fn create_project(
    root_dir: &Path,
    title: &str,
    author: &str,
    default_preset: Option<&str>,
) -> Result<LoadedProject, CoreError> {
    create_project_with_template(root_dir, title, author, "roman", default_preset)
}

/// Legt ein neues Projekt anhand einer der 4 Vorlagen (`roman`, `sachbuch`, `jahrbuch`, `brief`) an.
pub fn create_project_with_template(
    root_dir: &Path,
    title: &str,
    author: &str,
    template_id: &str,
    default_preset: Option<&str>,
) -> Result<LoadedProject, CoreError> {
    let clean_title = title.trim();
    if clean_title.is_empty() {
        return Err(CoreError::InvalidPath(
            "Der Projekttitel darf nicht leer sein.".to_string(),
        ));
    }

    let manifest_path = root_dir.join(PROJECT_MANIFEST_NAME);
    if manifest_path.exists() {
        return Err(CoreError::InvalidPath(format!(
            "In '{}' existiert bereits eine '{PROJECT_MANIFEST_NAME}'.",
            root_dir.display()
        )));
    }

    for sub in ["", "kapitel", "bilder", "daten", "notizen"] {
        let dir = if sub.is_empty() {
            root_dir.to_path_buf()
        } else {
            root_dir.join(sub)
        };
        fs::create_dir_all(&dir).map_err(|source| CoreError::Io { path: dir, source })?;
    }

    let tpl = template_id.trim().to_ascii_lowercase();
    let (template_preset, seed_chapters, fn_mode, bib_mode) = match tpl.as_str() {
        "sachbuch" => (
            "sachbuch",
            vec![
                ("Vorwort", "kapitel/01_vorwort.typ", "= Vorwort\n\n"),
                ("Erstes Kapitel", "kapitel/02_kapitel.typ", "= Erstes Kapitel\n\n"),
                ("Ausblick", "kapitel/03_ausblick.typ", "= Ausblick\n\n"),
            ],
            "project",
            "global",
        ),
        "jahrbuch" => (
            "jahrbuch",
            vec![
                ("Zum Geleit", "kapitel/01_geleitwort.typ", "= Zum Geleit\n\n"),
                ("Stadtgeschichte", "kapitel/02_stadtgeschichte.typ", "= Stadtgeschichte\n\n"),
                ("Chronik", "kapitel/03_chronik.typ", "= Chronik\n\n"),
            ],
            "chapter",
            "both",
        ),
        "brief" => (
            "brief_din5008",
            vec![("Brief", "kapitel/01_brief.typ", "= Betreff\n\nSehr geehrte Damen und Herren,\n\n")],
            "project",
            "global",
        ),
        _ => (
            "taschenbuch",
            vec![("Erstes Kapitel", "kapitel/01_kapitel.typ", "= Erstes Kapitel\n\n")],
            "project",
            "global",
        ),
    };

    let mut chapters = Vec::new();
    for (ctitle, rel, body) in seed_chapters {
        let abs = root_dir.join(rel);
        if !abs.exists() {
            write_manuscript(&abs, body)?;
        }
        chapters.push(ChapterEntry {
            title: ctitle.to_string(),
            file: rel.to_string(),
        });
    }

    let preset = default_preset
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .or_else(|| Some(template_preset.to_string()));

    let manifest = ProjectManifest {
        project: ProjectMeta {
            title: clean_title.to_string(),
            subtitle: String::new(),
            author: author.trim().to_string(),
            editor: String::new(),
            volume: String::new(),
            isbn: String::new(),
            lang: default_lang(),
            default_preset: preset.clone(),
        },
        chapters,
        layout: ProjectLayout {
            preset,
            overrides: ProjectLayoutOverrides::default(),
        },
        typography: ProjectTypography::default(),
        bibliography: ProjectBibliography {
            mode: bib_mode.to_string(),
            ..ProjectBibliography::default()
        },
        footnotes: ProjectFootnotes {
            numbering: fn_mode.to_string(),
        },
        project_ui: ProjectUiConfig::default(),
    };

    save_project_manifest(&manifest_path, &manifest)?;
    load_project(&manifest_path)
}

/// Speichert projektweite Layout-, Quellen-, Fußnoten- und UI-Einstellungen dauerhaft in `projekt.toml`.
pub fn update_project_settings(
    manifest_path: &Path,
    meta: Option<ProjectMeta>,
    layout: Option<ProjectLayout>,
    bibliography: Option<ProjectBibliography>,
    footnotes: Option<ProjectFootnotes>,
    project_ui: Option<ProjectUiConfig>,
    typography: Option<ProjectTypography>,
) -> Result<LoadedProject, CoreError> {
    let mut loaded = load_project(manifest_path)?;
    if let Some(m) = meta {
        loaded.manifest.project = m;
    }
    if let Some(l) = layout {
        if let Some(ref p) = l.preset {
            loaded.manifest.project.default_preset = Some(p.clone());
        }
        loaded.manifest.layout = l;
    }
    if let Some(b) = bibliography {
        loaded.manifest.bibliography = b;
    }
    if let Some(f) = footnotes {
        loaded.manifest.footnotes = f;
    }
    if let Some(u) = project_ui {
        loaded.manifest.project_ui = u;
    }
    if let Some(t) = typography {
        loaded.manifest.typography = t;
    }
    save_project_manifest(&loaded.manifest_path, &loaded.manifest)?;
    Ok(loaded)
}

/// Fügt dem Projekt ein neues Kapitel hinzu (kollisionsfrei unter `kapitel/`) und speichert `projekt.toml`.
pub fn add_project_chapter(
    manifest_path: &Path,
    title: &str,
) -> Result<(LoadedProject, ChapterEntry), CoreError> {
    let clean_title = title.trim();
    if clean_title.is_empty() {
        return Err(CoreError::InvalidPath(
            "Der Kapiteltitel darf nicht leer sein.".to_string(),
        ));
    }

    let mut loaded = load_project(manifest_path)?;
    let chapters_dir = loaded.root_dir.join("kapitel");
    if !chapters_dir.exists() {
        fs::create_dir_all(&chapters_dir).map_err(|source| CoreError::Io {
            path: chapters_dir.clone(),
            source,
        })?;
    }

    let slug = slugify_ascii(clean_title);
    let mut num = loaded.manifest.chapters.len() + 1;
    let rel_path = loop {
        let candidate = format!("kapitel/{num:02}_{slug}.typ");
        let abs = loaded.root_dir.join(&candidate);
        let exists_in_manifest = loaded.manifest.chapters.iter().any(|c| c.file == candidate);
        if !abs.exists() && !exists_in_manifest {
            break candidate;
        }
        num += 1;
    };

    let abs_path = loaded.root_dir.join(&rel_path);
    let initial = format!("= {clean_title}\n\n");
    write_manuscript(&abs_path, &initial)?;

    let entry = ChapterEntry {
        title: clean_title.to_string(),
        file: rel_path,
    };
    loaded.manifest.chapters.push(entry.clone());
    save_project_manifest(&loaded.manifest_path, &loaded.manifest)?;
    Ok((loaded, entry))
}

/// Benennt einen Kapitel-Eintrag im Projektmanifest um.
pub fn rename_project_chapter(
    manifest_path: &Path,
    index: usize,
    new_title: &str,
) -> Result<LoadedProject, CoreError> {
    let clean_title = new_title.trim();
    if clean_title.is_empty() {
        return Err(CoreError::InvalidPath(
            "Der neue Kapiteltitel darf nicht leer sein.".to_string(),
        ));
    }
    let mut loaded = load_project(manifest_path)?;
    let entry = loaded
        .manifest
        .chapters
        .get_mut(index)
        .ok_or_else(|| CoreError::InvalidPath(format!("Ungültiger Kapitel-Index: {index}")))?;
    entry.title = clean_title.to_string();
    save_project_manifest(&loaded.manifest_path, &loaded.manifest)?;
    Ok(loaded)
}

/// Verschiebt ein Kapitel um eine Position nach oben (`direction < 0`) oder unten (`direction > 0`).
pub fn move_project_chapter(
    manifest_path: &Path,
    index: usize,
    direction: i32,
) -> Result<LoadedProject, CoreError> {
    let mut loaded = load_project(manifest_path)?;
    let len = loaded.manifest.chapters.len();
    if index >= len {
        return Err(CoreError::InvalidPath(format!(
            "Ungültiger Kapitel-Index: {index}"
        )));
    }
    if direction < 0 && index > 0 {
        loaded.manifest.chapters.swap(index, index - 1);
    } else if direction > 0 && index + 1 < len {
        loaded.manifest.chapters.swap(index, index + 1);
    }
    save_project_manifest(&loaded.manifest_path, &loaded.manifest)?;
    Ok(loaded)
}

/// Entfernt ein Kapitel aus `projekt.toml`. Die eigentliche `.typ`-Datei bleibt erhalten (Plaintext-First).
pub fn remove_project_chapter(
    manifest_path: &Path,
    index: usize,
) -> Result<LoadedProject, CoreError> {
    let mut loaded = load_project(manifest_path)?;
    if index >= loaded.manifest.chapters.len() {
        return Err(CoreError::InvalidPath(format!(
            "Ungültiger Kapitel-Index: {index}"
        )));
    }
    loaded.manifest.chapters.remove(index);
    save_project_manifest(&loaded.manifest_path, &loaded.manifest)?;
    Ok(loaded)
}

/// Lädt ein Projekt anhand eines Ordners (enthält `projekt.toml`) oder direkt über die `projekt.toml`.
pub fn load_project(path: &Path) -> Result<LoadedProject, CoreError> {
    let manifest_path = if path.is_dir() {
        path.join(PROJECT_MANIFEST_NAME)
    } else {
        path.to_path_buf()
    };

    let root_dir = manifest_path
        .parent()
        .ok_or_else(|| CoreError::InvalidPath(manifest_path.display().to_string()))?
        .to_path_buf();

    let raw = fs::read_to_string(&manifest_path).map_err(|source| CoreError::Io {
        path: manifest_path.clone(),
        source,
    })?;
    let clean = raw.strip_prefix('\u{feff}').unwrap_or(&raw);

    let manifest: ProjectManifest = toml::from_str(clean).map_err(|source| CoreError::TomlParse {
        path: manifest_path.clone(),
        source,
    })?;

    Ok(LoadedProject {
        root_dir,
        manifest_path,
        manifest,
    })
}

impl LoadedProject {
    /// Löst einen Kapitel-Eintrag sicher relativ zum Projektordner auf (verhindert `..`-Traversal).
    pub fn resolve_chapter(&self, entry: &ChapterEntry) -> Result<PathBuf, CoreError> {
        let rel = Path::new(&entry.file);
        if rel.is_absolute() {
            return Err(CoreError::InvalidPath(format!(
                "Kapitelpfad darf nicht absolut sein: '{}'",
                entry.file
            )));
        }

        for component in rel.components() {
            match component {
                Component::ParentDir | Component::Prefix(_) | Component::RootDir => {
                    return Err(CoreError::InvalidPath(format!(
                        "Kapitelpfad verlässt den Projektordner: '{}'",
                        entry.file
                    )));
                }
                Component::CurDir | Component::Normal(_) => {}
            }
        }

        let candidate = self.root_dir.join(rel);
        if candidate.exists() && self.root_dir.exists() {
            let canon_root = self.root_dir.canonicalize().map_err(|source| CoreError::Io {
                path: self.root_dir.clone(),
                source,
            })?;
            let canon_file = candidate.canonicalize().map_err(|source| CoreError::Io {
                path: candidate.clone(),
                source,
            })?;
            if !canon_file.starts_with(&canon_root) {
                return Err(CoreError::InvalidPath(format!(
                    "Kapitelpfad zeigt außerhalb des Projekts: '{}'",
                    entry.file
                )));
            }
            return Ok(canon_file);
        }

        Ok(candidate)
    }
}
