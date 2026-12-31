use sm_cooklang::{
    parse_cooklang_recipe, render_empty_recipe_template, render_recipe_to_prosa_typst,
    ProsaRecipeRenderOptions,
};

#[test]
fn render_recipe_to_prosa_all_layouts_and_inheritance() {
    let raw = "---\n\
title: Kartoffelsuppe\n\
servings: 4\n\
prep time: 15 min\n\
cook time: 25 min\n\
tags: [Suppe, Herbst]\n\
---\n\
\n\
@Kartoffeln{800%g} und @Lauch{1%Stk.} im #Topf{} mit @Gemüsebrühe{1%l} ~{20%min} garen.\n";

    let parsed = parse_cooklang_recipe(raw, None, Some(6)).unwrap();

    // Standard-Randspalte ohne explizite Overrides -> schlankes #rezept-spalten[...] (erbt Projekt-Standard)
    let inherited = render_recipe_to_prosa_typst(&parsed, &ProsaRecipeRenderOptions::default());
    assert!(inherited.contains("== Kartoffelsuppe"));
    assert!(inherited.contains("6 Portionen"));
    assert!(inherited.contains("#rezept-spalten[\n"));
    assert!(inherited.contains("#zutat[Kartoffeln]"));
    assert!(inherited.contains("1200\u{00a0}g") || inherited.contains("1200 g") || inherited.contains("1,2"));
    assert!(inherited.contains("*Kochgeschirr:* Topf"));
    assert!(inherited.contains("_Stichworte: Suppe, Herbst_"));

    // Explizite Overrides
    let explicit = render_recipe_to_prosa_typst(
        &parsed,
        &ProsaRecipeRenderOptions {
            layout: "randspalte-rechts".to_string(),
            spalte: Some("38%".to_string()),
            akzent: Some("#276749".to_string()),
            sw: Some(true),
            explicit_seite: true,
            zeiten: false,
            geschirr: false,
            tags: false,
            hervorhebung: false,
            mark_ingredients_for_register: false,
            title_override: Some("Feine Kartoffelsuppe".to_string()),
        },
    );
    assert!(explicit.contains("== Feine Kartoffelsuppe"));
    assert!(explicit.contains(
        "#rezept-spalten(seite: \"rechts\", breite: 38%, akzent: \"#276749\", sw: true)["
    ));
    assert!(!explicit.contains("#zutat["));
    assert!(!explicit.contains("Vorbereitung:"));
    assert!(!explicit.contains("*Kochgeschirr:*"));
    assert!(!explicit.contains("Stichworte:"));

    // Zweispaltig (50:50)
    let twocol = render_recipe_to_prosa_typst(
        &parsed,
        &ProsaRecipeRenderOptions {
            layout: "zweispaltig".to_string(),
            ..Default::default()
        },
    );
    assert!(twocol.contains("#zweispaltig["));
    assert!(twocol.contains("#spaltenumbruch"));

    // Einspaltig
    let onecol = render_recipe_to_prosa_typst(
        &parsed,
        &ProsaRecipeRenderOptions {
            layout: "einspaltig".to_string(),
            ..Default::default()
        },
    );
    assert!(!onecol.contains("#rezept-spalten"));
    assert!(!onecol.contains("#zweispaltig"));
    assert!(onecol.contains("*Zutaten*"));
    assert!(onecol.contains("*Zubereitung*"));
}

#[test]
fn empty_recipe_template_produces_valid_prosa_typst() {
    let tpl = render_empty_recipe_template(&ProsaRecipeRenderOptions::default());
    assert!(tpl.contains("== Neues Rezept"));
    assert!(tpl.contains("#rezept-spalten["));
    assert!(tpl.contains("#zutat[Kartoffeln]"));
    assert!(tpl.contains("#zutat[Zwiebel]"));
    assert!(tpl.contains("#zutat[Gemüsebrühe]"));
    assert!(tpl.contains("*Zubereitung*"));
}
