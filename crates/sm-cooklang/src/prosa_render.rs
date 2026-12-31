//! Deterministischer Prosa-Typst-Renderer für Cooklang-Rezepte (Spec 027).
//!
//! Wandelt ein `ParsedRecipeDto` (inkl. skalierter Mengen) in sauber lesbaren,
//! frei bearbeitbaren Prosa-Typst-Quelltext um — wiederverwendbar für eine
//! spätere eigenständige *Kochmaschine*.

use serde::{Deserialize, Serialize};

use crate::{
    ParsedRecipeDto, RecipeContentDto, RecipeCookwareDto, RecipeIngredientDto, RecipeSectionDto,
    StepRunDto,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ProsaRecipeRenderOptions {
    /// `"einspaltig"` | `"zweispaltig"` | `"randspalte-links"` | `"randspalte-rechts"`
    pub layout: String,
    pub spalte: Option<String>,
    pub akzent: Option<String>,
    pub sw: Option<bool>,
    /// Wenn `true`, wird `seite: "links"|"rechts"` explizit ausgegeben (sonst erbt `#rezept-spalten` vom Projekt-Standard).
    pub explicit_seite: bool,
    pub zeiten: bool,
    pub geschirr: bool,
    pub tags: bool,
    pub hervorhebung: bool,
    pub mark_ingredients_for_register: bool,
    pub title_override: Option<String>,
}

impl Default for ProsaRecipeRenderOptions {
    fn default() -> Self {
        Self {
            layout: "randspalte-links".to_string(),
            spalte: None,
            akzent: None,
            sw: None,
            explicit_seite: false,
            zeiten: true,
            geschirr: true,
            tags: true,
            hervorhebung: true,
            mark_ingredients_for_register: true,
            title_override: None,
        }
    }
}

fn escape_typst_inline(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len() + 4);
    for ch in raw.chars() {
        if matches!(
            ch,
            '\\' | '#' | '$' | '@' | '<' | '>' | '[' | ']' | '*' | '_' | '`'
        ) {
            out.push('\\');
        }
        out.push(ch);
    }
    out
}

fn format_bold_preserving_ws(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return escape_typst_inline(raw);
    }
    let lead_len = raw.len() - raw.trim_start().len();
    let trail_len = raw.len() - raw.trim_end().len();
    let lead = &raw[..lead_len];
    let trail = &raw[raw.len() - trail_len..];
    format!("{lead}*{}*{trail}", escape_typst_inline(trimmed))
}

fn is_valid_hex_color(raw: &str) -> bool {
    let b = raw.as_bytes();
    b.first() == Some(&b'#') && matches!(b.len(), 4 | 7) && b[1..].iter().all(|c| c.is_ascii_hexdigit())
}

fn build_meta_line(recipe: &ParsedRecipeDto, opts: &ProsaRecipeRenderOptions) -> String {
    let mut parts = Vec::new();
    if let Some(serv) = recipe.servings {
        parts.push(if serv == 1 {
            "1 Portion".to_string()
        } else {
            format!("{serv} Portionen")
        });
    }
    if opts.zeiten {
        if !recipe.prep_time.trim().is_empty() {
            parts.push(format!("Vorbereitung: {}", recipe.prep_time.trim()));
        }
        if !recipe.cook_time.trim().is_empty() {
            parts.push(format!("Kochzeit: {}", recipe.cook_time.trim()));
        }
        if !recipe.total_time.trim().is_empty()
            && recipe.total_time.trim() != recipe.prep_time.trim()
            && recipe.total_time.trim() != recipe.cook_time.trim()
        {
            parts.push(format!("Gesamt: {}", recipe.total_time.trim()));
        }
    }
    if !recipe.course.trim().is_empty() {
        parts.push(recipe.course.trim().to_string());
    }
    if !recipe.author.trim().is_empty() {
        parts.push(format!("von {}", recipe.author.trim()));
    }
    parts.join(" · ")
}

fn render_ingredients_block(recipe: &ParsedRecipeDto, opts: &ProsaRecipeRenderOptions) -> String {
    let mut lines = vec!["*Zutaten*".to_string(), String::new()];
    if recipe.ingredients.is_empty() {
        lines.push("_Keine Zutaten angegeben._".to_string());
    } else {
        for ing in &recipe.ingredients {
            let name_src = if ing.display_name.trim().is_empty() {
                ing.name.trim()
            } else {
                ing.display_name.trim()
            };
            let name_esc = escape_typst_inline(name_src);
            let name_part = if opts.mark_ingredients_for_register {
                format!("#zutat[{name_esc}]")
            } else {
                name_esc
            };
            let mut item = if !ing.quantity.trim().is_empty() {
                format!("- *{}* {name_part}", escape_typst_inline(ing.quantity.trim()))
            } else {
                format!("- {name_part}")
            };
            if ing.optional {
                item.push_str(" (opt.)");
            }
            if !ing.note.trim().is_empty() {
                item.push_str(&format!(", _{}_", escape_typst_inline(ing.note.trim())));
            }
            lines.push(item);
        }
    }
    if opts.geschirr && !recipe.cookware.is_empty() {
        lines.push(String::new());
        let cw_items: Vec<String> = recipe
            .cookware
            .iter()
            .map(|cw| {
                let nm = escape_typst_inline(cw.name.trim());
                if cw.quantity.trim().is_empty() {
                    nm
                } else {
                    format!("{} {nm}", escape_typst_inline(cw.quantity.trim()))
                }
            })
            .collect();
        lines.push(format!("*Kochgeschirr:* {}", cw_items.join(", ")));
    }
    lines.join("\n")
}

fn render_step_runs(runs: &[StepRunDto], highlight: bool) -> String {
    let mut out = String::new();
    for run in runs {
        match run {
            StepRunDto::Text { text } => out.push_str(&escape_typst_inline(text)),
            StepRunDto::Ingredient { text, .. }
            | StepRunDto::Cookware { text }
            | StepRunDto::Timer { text }
            | StepRunDto::Quantity { text } => {
                if highlight {
                    out.push_str(&format_bold_preserving_ws(text));
                } else {
                    out.push_str(&escape_typst_inline(text));
                }
            }
        }
    }
    out
}

fn render_steps_block(recipe: &ParsedRecipeDto, opts: &ProsaRecipeRenderOptions) -> String {
    let mut parts = vec!["*Zubereitung*".to_string()];
    for sec in &recipe.sections {
        let mut sec_lines = Vec::new();
        if let Some(ref name) = sec.name {
            let trimmed = name.trim();
            if !trimmed.is_empty() {
                sec_lines.push(format!("*{}*", escape_typst_inline(trimmed)));
                sec_lines.push(String::new());
            }
        }
        for entry in &sec.content {
            match entry {
                RecipeContentDto::Step { number, runs } => {
                    let body = render_step_runs(runs, opts.hervorhebung);
                    let clean_body = body.trim();
                    if !clean_body.is_empty() {
                        sec_lines.push(format!("{number}. {clean_body}"));
                    }
                }
                RecipeContentDto::Note { text } => {
                    let t = text.trim();
                    if !t.is_empty() {
                        if !sec_lines.is_empty() && !sec_lines.last().is_some_and(String::is_empty) {
                            sec_lines.push(String::new());
                        }
                        sec_lines.push(format!("_{}_", escape_typst_inline(t)));
                        sec_lines.push(String::new());
                    }
                }
            }
        }
        while sec_lines.last().is_some_and(String::is_empty) {
            sec_lines.pop();
        }
        if !sec_lines.is_empty() {
            parts.push(sec_lines.join("\n"));
        }
    }
    parts.join("\n\n")
}

/// Rendert ein geparstes Rezept als sauberen, frei bearbeitbaren Prosa-Typst-Text.
pub fn render_recipe_to_prosa_typst(
    recipe: &ParsedRecipeDto,
    opts: &ProsaRecipeRenderOptions,
) -> String {
    let title = opts
        .title_override
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or_else(|| {
            let t = recipe.title.trim();
            (!t.is_empty()).then_some(t)
        })
        .unwrap_or("Rezept");

    let mut head_blocks = vec![format!("== {}", escape_typst_inline(title))];
    if !recipe.description.trim().is_empty() {
        head_blocks.push(format!("_{}_", escape_typst_inline(recipe.description.trim())));
    }
    let meta_line = build_meta_line(recipe, opts);
    if !meta_line.is_empty() {
        head_blocks.push(format!("_{}_", escape_typst_inline(&meta_line)));
    }
    if opts.tags && !recipe.tags.is_empty() {
        let joined = recipe
            .tags
            .iter()
            .map(|t| escape_typst_inline(t.trim()))
            .filter(|t| !t.is_empty())
            .collect::<Vec<_>>()
            .join(", ");
        if !joined.is_empty() {
            head_blocks.push(format!("_Stichworte: {joined}_"));
        }
    }

    let ing_block = render_ingredients_block(recipe, opts);
    let steps_block = render_steps_block(recipe, opts);
    let layout = opts.layout.trim().to_ascii_lowercase();

    let body = match layout.as_str() {
        "einspaltig" | "klassisch" => format!("{ing_block}\n\n{steps_block}"),
        "zweispaltig" => format!("#zweispaltig[\n{ing_block}\n\n#spaltenumbruch\n\n{steps_block}\n]"),
        _ => {
            let mut args = Vec::new();
            if opts.explicit_seite {
                let seite = if layout == "randspalte-rechts" {
                    "rechts"
                } else {
                    "links"
                };
                args.push(format!("seite: \"{seite}\""));
            }
            if let Some(ref sp) = opts.spalte {
                let trimmed = sp.trim();
                if !trimmed.is_empty() {
                    args.push(format!("breite: {trimmed}"));
                }
            }
            if let Some(ref ak) = opts.akzent {
                let trimmed = ak.trim();
                if is_valid_hex_color(trimmed) {
                    args.push(format!("akzent: \"{trimmed}\""));
                }
            }
            if let Some(sw) = opts.sw {
                args.push(format!("sw: {}", if sw { "true" } else { "false" }));
            }
            if args.is_empty() {
                format!("#rezept-spalten[\n{ing_block}\n][\n{steps_block}\n]")
            } else {
                format!(
                    "#rezept-spalten({})[\n{ing_block}\n][\n{steps_block}\n]",
                    args.join(", ")
                )
            }
        }
    };

    format!("{}\n\n{body}\n", head_blocks.join("\n\n"))
}

/// Erzeugt eine leere, sofort bearbeitbare Prosa-Typst-Rezeptvorlage (ohne `.cook`-Datei).
pub fn render_empty_recipe_template(opts: &ProsaRecipeRenderOptions) -> String {
    let starter = ParsedRecipeDto {
        title: "Neues Rezept".to_string(),
        servings: Some(4),
        base_servings: Some(4),
        prep_time: "15 Min.".to_string(),
        cook_time: "20 Min.".to_string(),
        ingredients: vec![
            RecipeIngredientDto {
                name: "Kartoffeln".to_string(),
                display_name: "Kartoffeln".to_string(),
                quantity: "500 g".to_string(),
                note: "festkochend".to_string(),
                optional: false,
            },
            RecipeIngredientDto {
                name: "Zwiebel".to_string(),
                display_name: "Zwiebel".to_string(),
                quantity: "1 Stk.".to_string(),
                note: String::new(),
                optional: false,
            },
            RecipeIngredientDto {
                name: "Gemüsebrühe".to_string(),
                display_name: "Gemüsebrühe".to_string(),
                quantity: "500 ml".to_string(),
                note: String::new(),
                optional: false,
            },
        ],
        cookware: vec![RecipeCookwareDto {
            name: "Topf".to_string(),
            quantity: String::new(),
            note: String::new(),
        }],
        sections: vec![RecipeSectionDto {
            name: None,
            content: vec![
                RecipeContentDto::Step {
                    number: 1,
                    runs: vec![StepRunDto::Text {
                        text: "Zutaten vorbereiten und nach Bedarf zerkleinern.".to_string(),
                    }],
                },
                RecipeContentDto::Step {
                    number: 2,
                    runs: vec![StepRunDto::Text {
                        text: "Im Topf zubereiten und nach Geschmack abschmecken.".to_string(),
                    }],
                },
            ],
        }],
        ..Default::default()
    };
    render_recipe_to_prosa_typst(&starter, opts)
}
