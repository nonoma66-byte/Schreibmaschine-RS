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
    pub chapter_start: Option<String>,
    pub columns: Option<u8>,
    pub column_gutter: Option<String>,
    // Spec 022: Hinweisblöcke 2.0 Defaults
    pub infobox_stil: Option<String>,
    pub infobox_radius: Option<String>,
    pub infobox_sw: Option<bool>,
    // Spec 022 / 027: Kochbuch-Werkstatt Defaults
    pub rezept_layout: Option<String>,
    pub rezept_text_stil: Option<String>,
    pub rezept_spalte: Option<String>,
    pub rezept_akzent: Option<String>,
    pub rezept_sw: Option<bool>,
    pub rezept_bild_pos: Option<String>,
    pub rezept_zeiten: Option<bool>,
    pub rezept_geschirr: Option<bool>,
    pub rezept_tags: Option<bool>,
    pub rezept_hervorhebung: Option<bool>,
    // Spec 027: Tabellen-Werkstatt 3.0 Defaults
    pub table_border: Option<String>,
    pub table_zebra: Option<String>,
    pub table_header_bg: Option<String>,
    pub table_zebra_bg: Option<String>,
    pub table_density: Option<String>,
    pub table_stroke_width: Option<String>,
    pub table_caption_pos: Option<String>,
    pub table_full_width: Option<bool>,
    pub table_footer_hl: Option<bool>,
    // Spec 023: Getrennte Schriftwahl & Setzkasten-Buchschmuck
    pub heading_font: Option<String>,
    pub body_font: Option<String>,
    pub setzkasten_paket: Option<String>,
    pub setzkasten_color_mode: Option<String>,
    pub setzkasten_primary: Option<String>,
    pub setzkasten_accent: Option<String>,
    pub setzkasten_initial_style: Option<String>,
    pub setzkasten_chapter_head: Option<bool>,
    pub setzkasten_framed_page_numbers: Option<bool>,
    pub setzkasten_mirror_corners: Option<bool>,
    pub setzkasten_footer_progress: Option<bool>,
    pub setzkasten_auto_dropcap: Option<bool>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ProjectLayout {
    pub preset: Option<String>,
    pub overrides: ProjectLayoutOverrides,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub margin_column: Option<crate::preset::MarginColumnConfig>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub historical: Option<crate::preset::HistoricalConfig>,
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
    pub style: String,
    pub hanging_indent: String,
}

impl Default for ProjectFootnotes {
    fn default() -> Self {
        Self {
            numbering: "project".to_string(),
            style: "hanging".to_string(),
            hanging_indent: "1.5em".to_string(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct BookAuthor {
    pub name: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub ort: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub sort: String,
}

fn default_true() -> bool {
    true
}

fn default_break_none() -> String {
    "none".to_string()
}

fn default_numbering_inherit() -> String {
    "inherit".to_string()
}

/// Modularer Baustein für den Buch-Bauplan (`[[book]]` in `projekt.toml`, Spec 013).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookBlock {
    #[serde(rename = "type")]
    pub block_type: String,
    #[serde(default = "default_true")]
    pub include_in_export: bool,
    #[serde(rename = "break", default = "default_break_none")]
    pub page_break: String,
    #[serde(default = "default_numbering_inherit")]
    pub numbering: String,
    #[serde(default)]
    pub reset_page: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub orientation: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub title: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub subtitle: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub section: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub header_style: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bibliography: Option<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub status: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub authors: Vec<BookAuthor>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    // Spec 014: taxo_verzeichnis-Filter & Darstellungsoptionen
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub filter_category: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub filter_tag: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub filter_parent: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layout: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<String>,
    #[serde(default)]
    pub show_portrait: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort: Option<String>,
    // Spec 016: Spaltenanzahl pro Baustein
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub columns: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub column_gutter: Option<String>,
}

impl BookBlock {
    pub fn simple(block_type: &str) -> Self {
        Self {
            block_type: block_type.to_string(),
            include_in_export: true,
            page_break: "none".to_string(),
            numbering: "inherit".to_string(),
            reset_page: false,
            orientation: None,
            file: None,
            title: String::new(),
            subtitle: String::new(),
            section: String::new(),
            header_style: None,
            bibliography: None,
            status: String::new(),
            authors: Vec::new(),
            id: None,
            filter_category: String::new(),
            filter_tag: String::new(),
            filter_parent: String::new(),
            layout: None,
            fields: Vec::new(),
            show_portrait: false,
            sort: None,
            columns: None,
            column_gutter: None,
        }
    }

    pub fn chapter(title: impl Into<String>, file: impl Into<String>) -> Self {
        Self {
            block_type: "chapter".to_string(),
            file: Some(file.into()),
            title: title.into(),
            ..Self::simple("chapter")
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
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub book: Vec<BookBlock>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub chapters: Vec<ChapterEntry>,
    #[serde(default)]
    pub layout: ProjectLayout,
    #[serde(default)]
    pub typography: ProjectTypography,
    #[serde(default)]
    pub bibliography: ProjectBibliography,
    #[serde(default)]
    pub footnotes: ProjectFootnotes,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub letter: Option<crate::letter::LetterMeta>,
    #[serde(default)]
    pub project_ui: ProjectUiConfig,
}

impl ProjectManifest {
    /// Liefert den effektiven Buch-Bauplan; Altprojekte mit `[[chapters]]` werden automatisch konvertiert.
    pub fn effective_book(&self) -> Vec<BookBlock> {
        if !self.book.is_empty() {
            return self.book.clone();
        }
        self.chapters
            .iter()
            .map(|ch| BookBlock::chapter(ch.title.clone(), ch.file.clone()))
            .collect()
    }

    /// Synchronisiert die abgeleitete `chapters`-Liste aus `book` (Abwärtskompatibilität).
    pub fn sync_chapters_from_book(&mut self) {
        self.chapters = self
            .book
            .iter()
            .filter(|b| b.block_type == "chapter")
            .filter_map(|b| {
                let file = b.file.as_ref()?.trim();
                if file.is_empty() {
                    return None;
                }
                let title = if b.title.trim().is_empty() {
                    file.to_string()
                } else {
                    b.title.clone()
                };
                Some(ChapterEntry {
                    title,
                    file: file.to_string(),
                })
            })
            .collect();
    }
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
    let content = if !manifest.book.is_empty() {
        let mut clean = manifest.clone();
        clean.chapters.clear();
        toml::to_string_pretty(&clean)?
    } else {
        toml::to_string_pretty(manifest)?
    };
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
        "kochbuch" => (
            "kochbuch",
            vec![(
                "Suppen & Eintöpfe",
                "kapitel/01_rezepte.typ",
                "= Suppen & Eintöpfe\n\n#rezept(\"rezepte/kartoffelsuppe.cook\", portionen: 4)\n",
            )],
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

    let clean_author = author.trim().to_string();
    let mut book = Vec::new();
    match tpl.as_str() {
        "jahrbuch" => {
            let mut schmutz = BookBlock::simple("schmutztitel");
            schmutz.page_break = "right".to_string();
            schmutz.numbering = "none".to_string();
            book.push(schmutz);

            let mut titel = BookBlock::simple("titel");
            titel.page_break = "page".to_string();
            book.push(titel);

            let mut imp = BookBlock::simple("impressum");
            imp.page_break = "right".to_string();
            book.push(imp);

            let mut inh = BookBlock::simple("inhalt");
            inh.title = "Inhalt".to_string();
            inh.numbering = "roman".to_string();
            inh.reset_page = true;
            book.push(inh);

            let mut aut = BookBlock::simple("autoren");
            aut.title = "Verzeichnis der Autorinnen und Autoren".to_string();
            aut.page_break = "right".to_string();
            book.push(aut);

            for (idx, ch) in chapters.iter().enumerate() {
                let mut blk = BookBlock::chapter(&ch.title, &ch.file);
                if idx == 0 {
                    blk.numbering = "arabic".to_string();
                    blk.reset_page = true;
                }
                blk.header_style = Some("block".to_string());
                blk.bibliography = Some("chapter".to_string());
                blk.status = "entwurf".to_string();
                if !clean_author.is_empty() {
                    blk.authors.push(BookAuthor {
                        name: clean_author.clone(),
                        ort: String::new(),
                        sort: String::new(),
                    });
                }
                book.push(blk);
            }

            let mut abb = BookBlock::simple("abbildungen");
            abb.title = "Abbildungsverzeichnis".to_string();
            abb.page_break = "page".to_string();
            book.push(abb);

            let mut lit = BookBlock::simple("literatur");
            lit.title = "Gesamtliteraturverzeichnis".to_string();
            book.push(lit);

            let mut reg_p = BookBlock::simple("register");
            reg_p.id = Some("personen".to_string());
            reg_p.title = "Personenregister".to_string();
            book.push(reg_p);

            let mut reg_o = BookBlock::simple("register");
            reg_o.id = Some("orte".to_string());
            reg_o.title = "Ortsregister".to_string();
            book.push(reg_o);
        }
        "sachbuch" => {
            let mut titel = BookBlock::simple("titel");
            titel.page_break = "right".to_string();
            titel.numbering = "none".to_string();
            book.push(titel);

            let mut inh = BookBlock::simple("inhalt");
            inh.title = "Inhalt".to_string();
            inh.numbering = "roman".to_string();
            inh.reset_page = true;
            book.push(inh);

            for (idx, ch) in chapters.iter().enumerate() {
                let mut blk = BookBlock::chapter(&ch.title, &ch.file);
                if idx == 0 {
                    blk.numbering = "arabic".to_string();
                    blk.reset_page = true;
                }
                blk.status = "entwurf".to_string();
                book.push(blk);
            }

            let mut abb = BookBlock::simple("abbildungen");
            abb.title = "Abbildungsverzeichnis".to_string();
            book.push(abb);

            let mut lit = BookBlock::simple("literatur");
            lit.title = "Literaturverzeichnis".to_string();
            book.push(lit);
        }
        "brief" => {
            for ch in &chapters {
                book.push(BookBlock::chapter(&ch.title, &ch.file));
            }
        }
        "kochbuch" => {
            let recipes_dir = root_dir.join("rezepte");
            if !recipes_dir.exists() {
                fs::create_dir_all(&recipes_dir).map_err(|source| CoreError::Io {
                    path: recipes_dir.clone(),
                    source,
                })?;
            }
            let sample_cook = recipes_dir.join("kartoffelsuppe.cook");
            if !sample_cook.exists() {
                write_manuscript(
                    &sample_cook,
                    "---\n\
                     title: Klassische Kartoffelsuppe\n\
                     servings: 4\n\
                     prep time: 15 min\n\
                     cook time: 25 min\n\
                     course: Vorspeise\n\
                     ---\n\
                     \n\
                     @Kartoffeln{600%g} (mehligkochend), @Möhren{200%g} und @Zwiebel{1%Stk.} schälen und würfeln.\n\
                     \n\
                     @Butter{1%EL} in einem #großen Topf{} schmelzen und das Gemüse ~{3%min} farblos anschwitzen.\n\
                     \n\
                     Mit @Gemüsebrühe{1%l} ablöschen und ~{20%min} weich köcheln. Mit dem #Pürierstab{} fein pürieren, @Sahne{100%ml} einrühren und mit @Muskatnuss{1%Prise} sowie @Salz{} abschmecken.\n",
                )?;
            }

            let mut titel = BookBlock::simple("titel");
            titel.page_break = "right".to_string();
            book.push(titel);

            let mut inh = BookBlock::simple("inhalt");
            inh.title = "Inhalt".to_string();
            inh.numbering = "roman".to_string();
            inh.reset_page = true;
            book.push(inh);

            for (idx, ch) in chapters.iter().enumerate() {
                let mut blk = BookBlock::chapter(&ch.title, &ch.file);
                if idx == 0 {
                    blk.numbering = "arabic".to_string();
                    blk.reset_page = true;
                }
                blk.status = "entwurf".to_string();
                book.push(blk);
            }

            let mut zreg = BookBlock::simple("zutaten_register");
            zreg.title = "Zutaten-Register".to_string();
            zreg.page_break = "page".to_string();
            book.push(zreg);
        }
        _ => {
            let mut schmutz = BookBlock::simple("schmutztitel");
            schmutz.page_break = "right".to_string();
            schmutz.numbering = "none".to_string();
            book.push(schmutz);

            let mut titel = BookBlock::simple("titel");
            titel.page_break = "right".to_string();
            book.push(titel);

            for (idx, ch) in chapters.iter().enumerate() {
                let mut blk = BookBlock::chapter(&ch.title, &ch.file);
                if idx == 0 {
                    blk.numbering = "arabic".to_string();
                    blk.reset_page = true;
                }
                blk.status = "entwurf".to_string();
                book.push(blk);
            }
        }
    }

    let preset = default_preset
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .or_else(|| Some(template_preset.to_string()));

    let mut manifest = ProjectManifest {
        project: ProjectMeta {
            title: clean_title.to_string(),
            subtitle: String::new(),
            author: clean_author,
            editor: String::new(),
            volume: String::new(),
            isbn: String::new(),
            lang: default_lang(),
            default_preset: preset.clone(),
        },
        book,
        chapters: Vec::new(),
        layout: ProjectLayout {
            preset,
            overrides: ProjectLayoutOverrides::default(),
            margin_column: None,
            historical: None,
        },
        typography: ProjectTypography::default(),
        bibliography: ProjectBibliography {
            csl: if tpl == "jahrbuch" {
                "stadtarchiv.csl".to_string()
            } else {
                ProjectBibliography::default().csl
            },
            mode: bib_mode.to_string(),
            ..ProjectBibliography::default()
        },
        footnotes: ProjectFootnotes {
            numbering: fn_mode.to_string(),
            ..ProjectFootnotes::default()
        },
        letter: None,
        project_ui: ProjectUiConfig::default(),
    };
    manifest.sync_chapters_from_book();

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
    letter: Option<crate::letter::LetterMeta>,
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
    if let Some(lt) = letter {
        loaded.manifest.letter = if lt.is_empty() { None } else { Some(lt) };
    }
    save_project_manifest(&loaded.manifest_path, &loaded.manifest)?;
    Ok(loaded)
}

fn next_unique_chapter_file(loaded: &LoadedProject, title: &str) -> Result<String, CoreError> {
    let chapters_dir = loaded.root_dir.join("kapitel");
    if !chapters_dir.exists() {
        fs::create_dir_all(&chapters_dir).map_err(|source| CoreError::Io {
            path: chapters_dir.clone(),
            source,
        })?;
    }
    let slug = slugify_ascii(title);
    let mut num = loaded.manifest.book.iter().filter(|b| b.block_type == "chapter").count() + 1;
    let rel_path = loop {
        let candidate = format!("kapitel/{num:02}_{slug}.typ");
        let abs = loaded.root_dir.join(&candidate);
        let exists_in_manifest = loaded
            .manifest
            .book
            .iter()
            .any(|b| b.file.as_deref() == Some(candidate.as_str()));
        if !abs.exists() && !exists_in_manifest {
            break candidate;
        }
        num += 1;
    };
    Ok(rel_path)
}

fn ensure_block_seed_file(loaded: &LoadedProject, block: &mut BookBlock) -> Result<(), CoreError> {
    match block.block_type.as_str() {
        "chapter" => {
            let needs_file = block
                .file
                .as_deref()
                .map(str::trim)
                .is_none_or(str::is_empty);
            if needs_file {
                let clean_title = if block.title.trim().is_empty() {
                    "Neues Kapitel".to_string()
                } else {
                    block.title.trim().to_string()
                };
                block.title = clean_title.clone();
                let rel = next_unique_chapter_file(loaded, &clean_title)?;
                let abs = loaded.root_dir.join(&rel);
                write_manuscript(&abs, &format!("= {clean_title}\n\n"))?;
                block.file = Some(rel);
            } else if let Some(rel) = block.file.clone() {
                let abs = loaded.resolve_project_file(&rel)?;
                if !abs.exists() {
                    let heading = if block.title.trim().is_empty() {
                        "Kapitel"
                    } else {
                        block.title.trim()
                    };
                    write_manuscript(&abs, &format!("= {heading}\n\n"))?;
                }
            }
        }
        "impressum" | "infobox" => {
            if let Some(rel) = block.file.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                let abs = loaded.resolve_project_file(rel)?;
                if !abs.exists() {
                    let seed = if block.block_type == "impressum" {
                        "Herausgegeben von …\n"
                    } else {
                        "Redaktioneller Hinweis …\n"
                    };
                    write_manuscript(&abs, seed)?;
                }
            }
        }
        _ => {}
    }
    Ok(())
}

/// Fügt einen neuen Baustein in `[[book]]` ein und legt ggf. die zugehörige `.typ`-Datei an.
pub fn add_book_block(
    manifest_path: &Path,
    mut block: BookBlock,
    insert_at: Option<usize>,
) -> Result<LoadedProject, CoreError> {
    let mut loaded = load_project(manifest_path)?;
    if block.block_type.trim().is_empty() {
        return Err(CoreError::InvalidPath(
            "Baustein-Typ darf nicht leer sein.".to_string(),
        ));
    }
    ensure_block_seed_file(&loaded, &mut block)?;
    let pos = insert_at
        .unwrap_or(loaded.manifest.book.len())
        .min(loaded.manifest.book.len());
    loaded.manifest.book.insert(pos, block);
    loaded.manifest.sync_chapters_from_book();
    save_project_manifest(&loaded.manifest_path, &loaded.manifest)?;
    Ok(loaded)
}

/// Aktualisiert einen bestehenden Baustein in `[[book]]` an Position `index`.
pub fn update_book_block(
    manifest_path: &Path,
    index: usize,
    mut block: BookBlock,
) -> Result<LoadedProject, CoreError> {
    let mut loaded = load_project(manifest_path)?;
    if index >= loaded.manifest.book.len() {
        return Err(CoreError::InvalidPath(format!(
            "Ungültiger Baustein-Index: {index}"
        )));
    }
    ensure_block_seed_file(&loaded, &mut block)?;
    loaded.manifest.book[index] = block;
    loaded.manifest.sync_chapters_from_book();
    save_project_manifest(&loaded.manifest_path, &loaded.manifest)?;
    Ok(loaded)
}

/// Verschiebt einen Baustein in `[[book]]` von `from_index` nach `to_index`.
pub fn move_book_block(
    manifest_path: &Path,
    from_index: usize,
    to_index: usize,
) -> Result<LoadedProject, CoreError> {
    let mut loaded = load_project(manifest_path)?;
    let len = loaded.manifest.book.len();
    if from_index >= len || to_index >= len {
        return Err(CoreError::InvalidPath(format!(
            "Ungültiger Baustein-Index: {from_index} -> {to_index}"
        )));
    }
    if from_index != to_index {
        let item = loaded.manifest.book.remove(from_index);
        loaded.manifest.book.insert(to_index, item);
        loaded.manifest.sync_chapters_from_book();
        save_project_manifest(&loaded.manifest_path, &loaded.manifest)?;
    }
    Ok(loaded)
}

/// Entfernt einen Baustein aus `projekt.toml`. Eventuelle `.typ`-Dateien bleiben erhalten.
pub fn remove_book_block(manifest_path: &Path, index: usize) -> Result<LoadedProject, CoreError> {
    let mut loaded = load_project(manifest_path)?;
    if index >= loaded.manifest.book.len() {
        return Err(CoreError::InvalidPath(format!(
            "Ungültiger Baustein-Index: {index}"
        )));
    }
    loaded.manifest.book.remove(index);
    loaded.manifest.sync_chapters_from_book();
    save_project_manifest(&loaded.manifest_path, &loaded.manifest)?;
    Ok(loaded)
}

fn nth_chapter_book_index(manifest: &ProjectManifest, chapter_index: usize) -> Option<usize> {
    manifest
        .book
        .iter()
        .enumerate()
        .filter(|(_, b)| b.block_type == "chapter")
        .nth(chapter_index)
        .map(|(idx, _)| idx)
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

    let loaded = load_project(manifest_path)?;
    let rel_path = next_unique_chapter_file(&loaded, clean_title)?;
    let abs_path = loaded.root_dir.join(&rel_path);
    let initial = format!("= {clean_title}\n\n");
    write_manuscript(&abs_path, &initial)?;

    let mut block = BookBlock::chapter(clean_title, rel_path.clone());
    block.status = "entwurf".to_string();
    let updated = add_book_block(manifest_path, block, None)?;
    let entry = ChapterEntry {
        title: clean_title.to_string(),
        file: rel_path,
    };
    Ok((updated, entry))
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
    let book_idx = nth_chapter_book_index(&loaded.manifest, index)
        .ok_or_else(|| CoreError::InvalidPath(format!("Ungültiger Kapitel-Index: {index}")))?;
    loaded.manifest.book[book_idx].title = clean_title.to_string();
    loaded.manifest.sync_chapters_from_book();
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
    let book_idx = nth_chapter_book_index(&loaded.manifest, index)
        .ok_or_else(|| CoreError::InvalidPath(format!("Ungültiger Kapitel-Index: {index}")))?;
    let target_chapter_idx = if direction < 0 {
        index.checked_sub(1)
    } else if direction > 0 {
        Some(index + 1)
    } else {
        None
    };
    if let Some(target_ci) = target_chapter_idx {
        if let Some(target_book_idx) = nth_chapter_book_index(&loaded.manifest, target_ci) {
            loaded.manifest.book.swap(book_idx, target_book_idx);
            loaded.manifest.sync_chapters_from_book();
            save_project_manifest(&loaded.manifest_path, &loaded.manifest)?;
        }
    }
    Ok(loaded)
}

/// Entfernt ein Kapitel aus `projekt.toml`. Die eigentliche `.typ`-Datei bleibt erhalten (Plaintext-First).
pub fn remove_project_chapter(
    manifest_path: &Path,
    index: usize,
) -> Result<LoadedProject, CoreError> {
    let mut loaded = load_project(manifest_path)?;
    let book_idx = nth_chapter_book_index(&loaded.manifest, index)
        .ok_or_else(|| CoreError::InvalidPath(format!("Ungültiger Kapitel-Index: {index}")))?;
    loaded.manifest.book.remove(book_idx);
    loaded.manifest.sync_chapters_from_book();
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

    let mut manifest: ProjectManifest = toml::from_str(clean).map_err(|source| CoreError::TomlParse {
        path: manifest_path.clone(),
        source,
    })?;

    if !manifest.book.is_empty() {
        manifest.sync_chapters_from_book();
    } else if !manifest.chapters.is_empty() {
        manifest.book = manifest.effective_book();
    }

    Ok(LoadedProject {
        root_dir,
        manifest_path,
        manifest,
    })
}

impl LoadedProject {
    /// Löst einen relativen Projektpfad sicher auf (verhindert `..`-Traversal & Symlink-Escape).
    pub fn resolve_project_file(&self, rel_str: &str) -> Result<PathBuf, CoreError> {
        let rel = Path::new(rel_str);
        if rel.is_absolute() {
            return Err(CoreError::InvalidPath(format!(
                "Kapitelpfad darf nicht absolut sein: '{rel_str}'"
            )));
        }

        for component in rel.components() {
            match component {
                Component::ParentDir | Component::Prefix(_) | Component::RootDir => {
                    return Err(CoreError::InvalidPath(format!(
                        "Kapitelpfad verlässt den Projektordner: '{rel_str}'"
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
                    "Kapitelpfad zeigt außerhalb des Projekts: '{rel_str}'"
                )));
            }
            return Ok(canon_file);
        }

        Ok(candidate)
    }

    /// Löst einen Kapitel-Eintrag sicher relativ zum Projektordner auf (verhindert `..`-Traversal).
    pub fn resolve_chapter(&self, entry: &ChapterEntry) -> Result<PathBuf, CoreError> {
        self.resolve_project_file(&entry.file)
    }

    /// Zählt Wörter einer Projektdatei (best-effort für die UI-Anzeige im Bauplan).
    pub fn count_file_words(&self, rel_str: &str) -> Option<usize> {
        let abs = self.resolve_project_file(rel_str).ok()?;
        let content = crate::document::read_manuscript(&abs).ok()?;
        Some(content.split_whitespace().count())
    }
}
