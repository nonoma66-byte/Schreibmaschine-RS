//! Wiederverwendbares Cooklang-Modul (`cooklang-rs` v0.24.3, MIT) für Schreibmaschine RS
//! und eine spätere eigenständige Kochmaschine.

pub mod format;
pub mod matcher;
pub mod prosa_render;
pub mod staging;

pub use format::{format_number_de, format_quantity_de, normalize_unit};
pub use matcher::{
    match_ingredients_to_warenkunde, IngredientWarenkundeMatch, WarenkundeEntry,
};
pub use prosa_render::{
    render_empty_recipe_template, render_recipe_to_prosa_typst, ProsaRecipeRenderOptions,
};
pub use staging::{
    stage_recipes_for_text, stage_recipes_for_text_with_options, RecipeCall, STAGED_RECIPES_DIR,
};

use cooklang::model::{Content, Item};
use cooklang::{Converter, CooklangParser, Extensions};
use serde::{Deserialize, Serialize};
use thiserror::Error;

pub const RECIPES_DIR_NAME: &str = "rezepte";

#[derive(Debug, Error)]
pub enum CooklangError {
    #[error("Rezept-Syntaxfehler: {0}")]
    Parse(String),
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ParsedRecipeDto {
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub course: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub base_servings: Option<u32>,
    #[serde(default)]
    pub servings: Option<u32>,
    #[serde(default)]
    pub prep_time: String,
    #[serde(default)]
    pub cook_time: String,
    #[serde(default)]
    pub total_time: String,
    #[serde(default)]
    pub ingredients: Vec<RecipeIngredientDto>,
    #[serde(default)]
    pub cookware: Vec<RecipeCookwareDto>,
    #[serde(default)]
    pub timers: Vec<RecipeTimerDto>,
    #[serde(default)]
    pub sections: Vec<RecipeSectionDto>,
    #[serde(default)]
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecipeIngredientDto {
    pub name: String,
    pub display_name: String,
    pub quantity: String,
    pub note: String,
    pub optional: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecipeCookwareDto {
    pub name: String,
    pub quantity: String,
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecipeTimerDto {
    pub name: String,
    pub duration: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecipeSectionDto {
    pub name: Option<String>,
    pub content: Vec<RecipeContentDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum RecipeContentDto {
    Step {
        number: u32,
        runs: Vec<StepRunDto>,
    },
    Note {
        text: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum StepRunDto {
    Text { text: String },
    Ingredient { text: String, quantity: String },
    Cookware { text: String },
    Timer { text: String },
    Quantity { text: String },
}

fn meta_str(map: &cooklang::metadata::Metadata, keys: &[&str]) -> String {
    for key in keys {
        if let Some(val) = map.get(*key) {
            if let Some(s) = val.as_str() {
                let t = s.trim();
                if !t.is_empty() {
                    return t.to_string();
                }
            } else if let Some(n) = val.as_u64() {
                return n.to_string();
            } else if let Some(n) = val.as_i64() {
                return n.to_string();
            } else if let Some(n) = val.as_f64() {
                return n.to_string();
            }
        }
    }
    String::new()
}

fn parse_u32_loose(raw: &str) -> Option<u32> {
    let digits: String = raw
        .trim()
        .chars()
        .skip_while(|c| !c.is_ascii_digit())
        .take_while(|c| c.is_ascii_digit())
        .collect();
    digits.parse::<u32>().ok().filter(|&n| n > 0)
}

fn format_minutes_de(mins: u32) -> String {
    if mins == 0 {
        return String::new();
    }
    if mins >= 60 {
        let h = mins / 60;
        let rem = mins % 60;
        if rem == 0 {
            format!("{h}\u{00a0}Std.")
        } else {
            format!("{h}\u{00a0}Std.\u{00a0}{rem}\u{00a0}Min.")
        }
    } else {
        format!("{mins}\u{00a0}Min.")
    }
}

/// Parst einen `.cook`-Quelltext vollständig offline und skaliert optional auf `target_servings`.
pub fn parse_cooklang_recipe(
    source: &str,
    fallback_title: Option<&str>,
    target_servings: Option<u32>,
) -> Result<ParsedRecipeDto, CooklangError> {
    let clean = source.strip_prefix('\u{feff}').unwrap_or(source);
    let parser = CooklangParser::new(Extensions::all(), Converter::bundled());
    let converter = parser.converter();
    let parsed = parser.parse(clean);

    let mut warnings = Vec::new();
    for w in parsed.report().warnings() {
        warnings.push(w.to_string());
    }

    let Some(mut recipe) = parsed.into_output() else {
        let msg = warnings
            .first()
            .cloned()
            .unwrap_or_else(|| "Unbekannter Fehler beim Parsen der .cook-Datei.".to_string());
        return Err(CooklangError::Parse(msg));
    };

    // Basisportionen bestimmen (standardmäßig English `servings` oder Deutsch `portionen`)
    let base_servings = recipe
        .metadata
        .servings()
        .and_then(|s| s.as_number())
        .or_else(|| {
            let raw = meta_str(&recipe.metadata, &["portionen", "Portionen", "ergibt"]);
            parse_u32_loose(&raw)
        });

    let effective_servings = if let Some(target) = target_servings.filter(|&n| n > 0) {
        if recipe.metadata.servings().and_then(|s| s.as_number()).is_some() {
            let _ = recipe.scale_to_servings(target, converter);
        } else if let Some(base) = base_servings.filter(|&n| n > 0) {
            recipe.scale(target as f64 / base as f64, converter);
        } else {
            recipe.scale(target as f64 / 4.0, converter);
        }
        Some(target)
    } else {
        base_servings
    };

    let title = recipe
        .metadata
        .title()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .or_else(|| {
            let de = meta_str(&recipe.metadata, &["titel", "Titel", "name"]);
            (!de.is_empty()).then_some(de)
        })
        .or_else(|| fallback_title.map(str::trim).filter(|s| !s.is_empty()).map(ToOwned::to_owned))
        .unwrap_or_else(|| "Rezept".to_string());

    let description = recipe
        .metadata
        .description()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| meta_str(&recipe.metadata, &["beschreibung", "untertitel"]));

    let author = recipe
        .metadata
        .author()
        .and_then(|a| a.name().map(ToOwned::to_owned))
        .unwrap_or_else(|| meta_str(&recipe.metadata, &["autor", "author"]));

    let source_meta = recipe
        .metadata
        .source()
        .and_then(|s| s.name().map(ToOwned::to_owned))
        .unwrap_or_else(|| meta_str(&recipe.metadata, &["quelle", "source"]));

    let course = meta_str(&recipe.metadata, &["course", "gang", "kategorie", "category"]);

    let tags: Vec<String> = recipe
        .metadata
        .tags()
        .map(|list| list.into_iter().map(|c| c.into_owned()).collect())
        .unwrap_or_default();

    let mut prep_time = String::new();
    let mut cook_time = String::new();
    let mut total_time = String::new();
    if let Some(t) = recipe.metadata.time(converter) {
        match t {
            cooklang::metadata::RecipeTime::Total(tot) => {
                if tot > 0 {
                    total_time = format_minutes_de(tot);
                }
            }
            cooklang::metadata::RecipeTime::Composed {
                prep_time: pt,
                cook_time: ct,
            } => {
                if let Some(p) = pt {
                    prep_time = format_minutes_de(p);
                }
                if let Some(c) = ct {
                    cook_time = format_minutes_de(c);
                }
                let tot = t.total();
                if tot > 0 {
                    total_time = format_minutes_de(tot);
                }
            }
        }
    }
    if prep_time.is_empty() {
        prep_time = meta_str(&recipe.metadata, &["vorbereitung", "prep time", "prep_time"]);
    }
    if cook_time.is_empty() {
        cook_time = meta_str(&recipe.metadata, &["kochzeit", "backzeit", "cook time", "cook_time"]);
    }
    if total_time.is_empty() {
        total_time = meta_str(&recipe.metadata, &["zeit", "gesamtzeit", "time", "total time"]);
    }

    let grouped = recipe.group_ingredients(converter);
    let ingredients: Vec<RecipeIngredientDto> = grouped
        .into_iter()
        .filter(|g| !g.ingredient.modifiers().is_hidden())
        .map(|g| {
            let qty = g
                .quantity
                .into_vec()
                .into_iter()
                .map(|q| format_quantity_de(q.value(), q.unit()))
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(" + ");
            RecipeIngredientDto {
                name: g.ingredient.name.clone(),
                display_name: g.ingredient.display_name().into_owned(),
                quantity: qty,
                note: g.ingredient.note.clone().unwrap_or_default(),
                optional: g.ingredient.modifiers().is_optional(),
            }
        })
        .collect();

    let cookware: Vec<RecipeCookwareDto> = recipe
        .cookware
        .iter()
        .filter(|c| !c.modifiers().is_hidden())
        .map(|c| {
            let qty = c
                .quantity
                .as_ref()
                .map(|q| format_quantity_de(q.value(), q.unit()))
                .unwrap_or_default();
            RecipeCookwareDto {
                name: c.display_name().to_owned(),
                quantity: qty,
                note: c.note.clone().unwrap_or_default(),
            }
        })
        .collect();

    let timers: Vec<RecipeTimerDto> = recipe
        .timers
        .iter()
        .map(|t| RecipeTimerDto {
            name: t.name.clone().unwrap_or_default(),
            duration: t
                .quantity
                .as_ref()
                .map(|q| format_quantity_de(q.value(), q.unit()))
                .unwrap_or_default(),
        })
        .collect();

    let mut sections = Vec::new();
    for sec in &recipe.sections {
        let mut content = Vec::new();
        for entry in &sec.content {
            match entry {
                Content::Step(step) => {
                    let mut runs = Vec::new();
                    for item in &step.items {
                        match item {
                            Item::Text { value } => {
                                runs.push(StepRunDto::Text {
                                    text: value.clone(),
                                });
                            }
                            Item::Ingredient { index } => {
                                if let Some(ing) = recipe.ingredients.get(*index) {
                                    let qty = ing
                                        .quantity
                                        .as_ref()
                                        .map(|q| format_quantity_de(q.value(), q.unit()))
                                        .unwrap_or_default();
                                    runs.push(StepRunDto::Ingredient {
                                        text: ing.display_name().into_owned(),
                                        quantity: qty,
                                    });
                                }
                            }
                            Item::Cookware { index } => {
                                if let Some(cw) = recipe.cookware.get(*index) {
                                    runs.push(StepRunDto::Cookware {
                                        text: cw.display_name().to_owned(),
                                    });
                                }
                            }
                            Item::Timer { index } => {
                                if let Some(tm) = recipe.timers.get(*index) {
                                    let dur = tm
                                        .quantity
                                        .as_ref()
                                        .map(|q| format_quantity_de(q.value(), q.unit()))
                                        .unwrap_or_default();
                                    let label = match (tm.name.as_deref(), dur.is_empty()) {
                                        (Some(n), false) if !n.trim().is_empty() => {
                                            format!("{dur} ({n})")
                                        }
                                        (Some(n), true) if !n.trim().is_empty() => n.to_string(),
                                        _ => dur,
                                    };
                                    runs.push(StepRunDto::Timer { text: label });
                                }
                            }
                            Item::InlineQuantity { index } => {
                                if let Some(q) = recipe.inline_quantities.get(*index) {
                                    runs.push(StepRunDto::Quantity {
                                        text: format_quantity_de(q.value(), q.unit()),
                                    });
                                }
                            }
                        }
                    }
                    content.push(RecipeContentDto::Step {
                        number: step.number,
                        runs,
                    });
                }
                Content::Text(note) => {
                    let t = note.to_string().trim().to_string();
                    if !t.is_empty() {
                        content.push(RecipeContentDto::Note { text: t });
                    }
                }
            }
        }
        if sec.name.is_some() || !content.is_empty() {
            sections.push(RecipeSectionDto {
                name: sec.name.clone(),
                content,
            });
        }
    }

    Ok(ParsedRecipeDto {
        title,
        error: None,
        description,
        author,
        source: source_meta,
        course,
        tags,
        base_servings,
        servings: effective_servings,
        prep_time,
        cook_time,
        total_time,
        ingredients,
        cookware,
        timers,
        sections,
        warnings,
    })
}
