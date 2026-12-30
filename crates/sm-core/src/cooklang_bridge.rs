use std::fs;
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};
use sm_cooklang::{
    match_ingredients_to_warenkunde, parse_cooklang_recipe, IngredientWarenkundeMatch,
    ParsedRecipeDto, WarenkundeEntry, RECIPES_DIR_NAME,
};

use crate::error::CoreError;
use crate::taxo::list_taxo_cards;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecipeFileEntry {
    pub rel_path: String,
    pub file_name: String,
    pub title: String,
    pub servings: Option<u32>,
    pub ingredient_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecipePreviewPayload {
    pub recipe: ParsedRecipeDto,
    pub warenkunde: Vec<IngredientWarenkundeMatch>,
}

fn slugify_recipe_name(title: &str) -> String {
    let mut out = String::new();
    let mut prev_sep = false;
    for ch in title.trim().to_lowercase().chars() {
        let mapped = match ch {
            'ä' => "ae",
            'ö' => "oe",
            'ü' => "ue",
            'ß' => "ss",
            _ => {
                if ch.is_ascii_alphanumeric() {
                    out.push(ch);
                    prev_sep = false;
                } else if !out.is_empty() && !prev_sep {
                    out.push('_');
                    prev_sep = true;
                }
                continue;
            }
        };
        out.push_str(mapped);
        prev_sep = false;
    }
    let trimmed = out.trim_matches('_').to_string();
    if trimmed.is_empty() {
        "rezept".to_string()
    } else {
        trimmed.chars().take(48).collect()
    }
}

fn resolve_recipe_path(project_dir: &Path, rel_path: &str, must_exist: bool) -> Result<(String, PathBuf), CoreError> {
    let clean = rel_path.trim().replace('\\', "/");
    if clean.is_empty() || clean.contains('\0') {
        return Err(CoreError::InvalidPath("Rezeptpfad darf nicht leer sein.".to_string()));
    }
    let rel = Path::new(&clean);
    if rel.is_absolute() {
        return Err(CoreError::InvalidPath(format!(
            "Absoluter Rezeptpfad nicht erlaubt: '{rel_path}'"
        )));
    }
    for comp in rel.components() {
        match comp {
            Component::CurDir | Component::Normal(_) => {}
            _ => {
                return Err(CoreError::InvalidPath(format!(
                    "Unsicherer Rezeptpfad nicht erlaubt: '{rel_path}'"
                )));
            }
        }
    }
    let ext = rel
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .unwrap_or_default();
    if ext != "cook" {
        return Err(CoreError::InvalidPath(format!(
            "Nur .cook-Rezeptdateien sind erlaubt: '{rel_path}'"
        )));
    }

    let abs = project_dir.join(rel);
    if must_exist {
        if !abs.is_file() {
            return Err(CoreError::InvalidPath(format!(
                "Rezeptdatei nicht gefunden: '{rel_path}'"
            )));
        }
        let canon_root = project_dir.canonicalize().map_err(|source| CoreError::Io {
            path: project_dir.to_path_buf(),
            source,
        })?;
        let canon_abs = abs.canonicalize().map_err(|source| CoreError::Io {
            path: abs.clone(),
            source,
        })?;
        if !canon_abs.starts_with(&canon_root) {
            return Err(CoreError::InvalidPath(format!(
                "Rezeptpfad '{rel_path}' verlässt den Projektordner."
            )));
        }
        return Ok((clean, canon_abs));
    }

    if let Some(parent) = abs.parent() {
        fs::create_dir_all(parent).map_err(|source| CoreError::Io {
            path: parent.to_path_buf(),
            source,
        })?;
        let canon_root = project_dir.canonicalize().map_err(|source| CoreError::Io {
            path: project_dir.to_path_buf(),
            source,
        })?;
        let canon_parent = parent.canonicalize().map_err(|source| CoreError::Io {
            path: parent.to_path_buf(),
            source,
        })?;
        if !canon_parent.starts_with(&canon_root) {
            return Err(CoreError::InvalidPath(format!(
                "Rezeptpfad '{rel_path}' verlässt den Projektordner."
            )));
        }
    }
    Ok((clean, abs))
}

fn load_warenkunde_entries(project_dir: &Path) -> Vec<WarenkundeEntry> {
    let Ok((_, cards)) = list_taxo_cards(project_dir) else {
        return Vec::new();
    };
    let mut out = Vec::with_capacity(cards.len());
    for card in cards {
        let mut saison = String::new();
        let mut lagerung = String::new();
        let mut ersatz = String::new();
        for attr in &card.attributes {
            let key = attr.key.trim().to_ascii_lowercase();
            let val = attr.value.as_deref().unwrap_or("").trim();
            if val.is_empty() {
                continue;
            }
            if key == "saison" || key == "season" || key == "ernte" {
                saison = val.to_string();
            } else if key == "lagerung" || key == "storage" || key == "haltbarkeit" {
                lagerung = val.to_string();
            } else if key == "ersatz" || key == "alternative" || key == "substitut" {
                ersatz = val.to_string();
            }
        }
        out.push(WarenkundeEntry {
            id: card.id,
            title: card.title,
            category: card.category,
            synonyms: card.synonyms,
            saison,
            lagerung,
            ersatz,
        });
    }
    out
}

/// Parst einen `.cook`-Quelltext und gleicht alle Zutaten optional gegen TaxoLang (`<projekt>/taxo/`) ab.
pub fn parse_recipe_with_warenkunde(
    project_dir: Option<&Path>,
    raw_source: &str,
    fallback_title: Option<&str>,
    target_servings: Option<u32>,
) -> Result<RecipePreviewPayload, CoreError> {
    let recipe = parse_cooklang_recipe(raw_source, fallback_title, target_servings)
        .map_err(|e| CoreError::InvalidPath(e.to_string()))?;

    let warenkunde = if let Some(proj) = project_dir {
        let entries = load_warenkunde_entries(proj);
        let ing_names: Vec<String> = recipe
            .ingredients
            .iter()
            .map(|i| i.display_name.clone())
            .collect();
        match_ingredients_to_warenkunde(&ing_names, &entries)
    } else {
        Vec::new()
    };

    Ok(RecipePreviewPayload { recipe, warenkunde })
}

/// Listet alle `.cook`-Rezepte in `<projekt>/rezepte/` sortiert nach Titel/Dateiname.
pub fn list_project_recipes(project_dir: &Path) -> Result<Vec<RecipeFileEntry>, CoreError> {
    let dir = project_dir.join(RECIPES_DIR_NAME);
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut entries = Vec::new();
    let rd = fs::read_dir(&dir).map_err(|source| CoreError::Io {
        path: dir.clone(),
        source,
    })?;
    for item in rd.flatten() {
        let path = item.path();
        if !path.is_file() {
            continue;
        }
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .unwrap_or_default();
        if ext != "cook" {
            continue;
        }
        let Some(file_name) = path.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        let fallback_title = path
            .file_stem()
            .and_then(|s| s.to_str())
            .map(|s| s.replace(['_', '-'], " "))
            .unwrap_or_else(|| file_name.to_string());
        let raw = fs::read_to_string(&path).unwrap_or_default();
        let (title, servings, ingredient_count) =
            match parse_cooklang_recipe(&raw, Some(&fallback_title), None) {
                Ok(parsed) => (parsed.title, parsed.base_servings, parsed.ingredients.len()),
                Err(_) => (fallback_title, None, 0),
            };
        entries.push(RecipeFileEntry {
            rel_path: format!("{RECIPES_DIR_NAME}/{file_name}"),
            file_name: file_name.to_string(),
            title,
            servings,
            ingredient_count,
        });
    }
    entries.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
    Ok(entries)
}

/// Liest eine `.cook`-Datei sicher aus dem Projektordner.
pub fn read_recipe_file(project_dir: &Path, rel_path: &str) -> Result<String, CoreError> {
    let (_, abs) = resolve_recipe_path(project_dir, rel_path, true)?;
    let raw = fs::read_to_string(&abs).map_err(|source| CoreError::Io { path: abs, source })?;
    Ok(raw.strip_prefix('\u{feff}').unwrap_or(&raw).to_string())
}

/// Speichert eine `.cook`-Datei als reines UTF-8-Klartextdokument und liefert die Live-Vorschau zurück.
pub fn write_recipe_file(
    project_dir: &Path,
    rel_path: &str,
    content: &str,
) -> Result<RecipePreviewPayload, CoreError> {
    let (clean_rel, abs) = resolve_recipe_path(project_dir, rel_path, false)?;
    fs::write(&abs, content).map_err(|source| CoreError::Io {
        path: abs.clone(),
        source,
    })?;
    let fallback_title = Path::new(&clean_rel)
        .file_stem()
        .and_then(|s| s.to_str())
        .map(|s| s.replace(['_', '-'], " "));
    parse_recipe_with_warenkunde(Some(project_dir), content, fallback_title.as_deref(), None)
}

/// Legt eine neue `.cook`-Datei mit deutschem Starter-Template unter `<projekt>/rezepte/` an.
pub fn create_recipe_file(project_dir: &Path, title: &str) -> Result<RecipeFileEntry, CoreError> {
    let clean_title = title.trim();
    let display = if clean_title.is_empty() {
        "Neues Rezept"
    } else {
        clean_title
    };
    let dir = project_dir.join(RECIPES_DIR_NAME);
    fs::create_dir_all(&dir).map_err(|source| CoreError::Io {
        path: dir.clone(),
        source,
    })?;

    let base_slug = slugify_recipe_name(display);
    let mut slug = base_slug.clone();
    let mut n = 2usize;
    while dir.join(format!("{slug}.cook")).exists() {
        slug = format!("{base_slug}_{n}");
        n += 1;
    }

    let file_name = format!("{slug}.cook");
    let rel_path = format!("{RECIPES_DIR_NAME}/{file_name}");
    let seed = format!(
        "---\n\
         title: {display}\n\
         servings: 4\n\
         prep time: 15 min\n\
         cook time: 20 min\n\
         ---\n\
         \n\
         @Kartoffeln{{500%g}} schälen und in Würfel schneiden.\n\
         \n\
         In einem #großen Topf{{}} mit @Gemüsebrühe{{750%ml}} ~{{20%min}} weich köcheln.\n"
    );

    let abs = dir.join(&file_name);
    fs::write(&abs, &seed).map_err(|source| CoreError::Io { path: abs, source })?;

    Ok(RecipeFileEntry {
        rel_path,
        file_name,
        title: display.to_string(),
        servings: Some(4),
        ingredient_count: 2,
    })
}

/// Format-Feintuning-Optionen für die Kochbuch-Werkstatt 1.1 (Spec 022).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct RecipeFormatOptions {
    pub portionen: Option<u32>,
    pub layout: String,     // "randspalte-links" | "randspalte-rechts" | "klassisch" | "kompakt"
    pub spalte: String,     // z. B. "34%"
    pub akzent: String,     // z. B. "#b54708"
    pub sw: bool,
    pub bild_pos: String,   // "oben" | "unten" | "aus"
    pub zeiten: Option<bool>,
    pub geschirr: Option<bool>,
    pub tags: Option<bool>,
    pub hervorhebung: Option<bool>,
}

fn validate_standalone_cook_path(abs_path: &Path) -> Result<(), CoreError> {
    let ext = abs_path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .unwrap_or_default();
    if ext != "cook" {
        return Err(CoreError::InvalidPath(format!(
            "Nur .cook-Rezeptdateien sind erlaubt: '{}'",
            abs_path.display()
        )));
    }
    Ok(())
}

/// Liest eine lose `.cook`-Rezeptdatei ohne geöffnetes Projekt (Spec 022).
pub fn read_standalone_recipe_file(abs_path: &Path) -> Result<String, CoreError> {
    validate_standalone_cook_path(abs_path)?;
    let raw = fs::read_to_string(abs_path).map_err(|source| CoreError::Io {
        path: abs_path.to_path_buf(),
        source,
    })?;
    Ok(raw.strip_prefix('\u{feff}').unwrap_or(&raw).to_string())
}

/// Speichert eine lose `.cook`-Rezeptdatei als reines UTF-8-Klartextdokument (Spec 022).
pub fn save_standalone_recipe_file(
    abs_path: &Path,
    content: &str,
) -> Result<RecipePreviewPayload, CoreError> {
    validate_standalone_cook_path(abs_path)?;
    if let Some(parent) = abs_path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|source| CoreError::Io {
                path: parent.to_path_buf(),
                source,
            })?;
        }
    }
    fs::write(abs_path, content).map_err(|source| CoreError::Io {
        path: abs_path.to_path_buf(),
        source,
    })?;
    let fallback_title = abs_path
        .file_stem()
        .and_then(|s| s.to_str())
        .map(|s| s.replace(['_', '-'], " "));
    parse_recipe_with_warenkunde(None, content, fallback_title.as_deref(), None)
}

/// Parst eine lose `.cook`-Rezeptdatei (oder Rohquelle) für die Live-Vorschau ohne Projekt.
pub fn parse_standalone_recipe_preview(
    abs_path: Option<&Path>,
    raw_source: Option<&str>,
    target_servings: Option<u32>,
) -> Result<RecipePreviewPayload, CoreError> {
    let source = if let Some(raw) = raw_source {
        raw.to_string()
    } else if let Some(path) = abs_path {
        read_standalone_recipe_file(path)?
    } else {
        return Err(CoreError::InvalidPath(
            "Weder Rezeptpfad noch Quelltext angegeben.".to_string(),
        ));
    };
    let fallback_title = abs_path
        .and_then(|p| p.file_stem())
        .and_then(|s| s.to_str())
        .map(|s| s.replace(['_', '-'], " "));
    parse_recipe_with_warenkunde(None, &source, fallback_title.as_deref(), target_servings)
}

/// Erzeugt einen sauberen Prosa-Typst-Aufruf `#rezept(...)` für Einzelrezept-PDF-Exporte.
pub fn build_standalone_recipe_typst(json_rel_path: &str, opts: &RecipeFormatOptions) -> String {
    let clean_path = json_rel_path.replace('\\', "/").replace('"', "\\\"");
    let mut args = vec![format!("\"{clean_path}\"")];
    if let Some(p) = opts.portionen {
        if p > 0 {
            args.push(format!("portionen: {p}"));
        }
    }
    let layout = opts.layout.trim();
    if matches!(
        layout,
        "randspalte-links" | "randspalte-rechts" | "klassisch" | "kompakt"
    ) {
        args.push(format!("layout: \"{layout}\""));
    }
    let spalte = opts.spalte.trim();
    if !spalte.is_empty() && spalte.ends_with('%') {
        args.push(format!("spalte: {spalte}"));
    }
    let akzent = opts.akzent.trim();
    if akzent.starts_with('#') && akzent.len() == 7 {
        args.push(format!("akzent: \"{akzent}\""));
    }
    if opts.sw {
        args.push("sw: true".to_string());
    }
    let bild_pos = opts.bild_pos.trim();
    if matches!(bild_pos, "oben" | "unten" | "aus") {
        args.push(format!("bild_pos: \"{bild_pos}\""));
    }
    if let Some(v) = opts.zeiten {
        args.push(format!("zeiten: {v}"));
    }
    if let Some(v) = opts.geschirr {
        args.push(format!("geschirr: {v}"));
    }
    if let Some(v) = opts.tags {
        args.push(format!("tags: {v}"));
    }
    if let Some(v) = opts.hervorhebung {
        args.push(format!("hervorhebung: {v}"));
    }
    format!("#rezept({})\n", args.join(", "))
}
