use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use sm_cooklang::{
    format_quantity_de, match_ingredients_to_warenkunde, normalize_unit, parse_cooklang_recipe,
    stage_recipes_for_text, stage_recipes_for_text_with_options, WarenkundeEntry,
};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn make_temp_dir(prefix: &str) -> PathBuf {
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let p = std::env::temp_dir().join(format!("{prefix}_{}_{}", std::process::id(), n));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    p
}

#[test]
fn parses_and_scales_german_cook_recipe() {
    let src = "\
---
title: Klassische Kartoffelsuppe
servings: 4
prep time: 15 min
cook time: 25 min
course: Vorspeise
---

== Vorbereitung ==
@Kartoffeln{600%g} (mehligkochend) und @Möhren{200%Gramm} schälen.

== Kochen ==
@Butter{1%EL} im #großen Topf{} schmelzen und @Gemüsebrühe{1%l} ~{20%min} köcheln lassen.
Mit @Sahne{100%ml} und @Muskatnuss{1/2%TL} abschmecken.
";

    let base = parse_cooklang_recipe(src, None, None).unwrap();
    assert!(base.warnings.is_empty(), "unexpected warnings: {:?}", base.warnings);
    assert_eq!(base.title, "Klassische Kartoffelsuppe");
    assert_eq!(base.base_servings, Some(4));
    assert_eq!(base.servings, Some(4));
    assert_eq!(base.course, "Vorspeise");
    assert_eq!(base.cookware.len(), 1);
    assert_eq!(base.timers.len(), 1);
    assert!(base.ingredients.iter().any(|i| i.name == "Kartoffeln" && i.quantity.contains("600")));
    assert!(base.ingredients.iter().any(|i| i.name == "Muskatnuss" && i.quantity.contains("½")));

    // Skalierung auf 6 Portionen (× 1,5)
    let scaled = parse_cooklang_recipe(src, None, Some(6)).unwrap();
    assert_eq!(scaled.servings, Some(6));
    let kartoffeln = scaled.ingredients.iter().find(|i| i.name == "Kartoffeln").unwrap();
    assert!(kartoffeln.quantity.contains("900"), "got {}", kartoffeln.quantity);
    let moehren = scaled.ingredients.iter().find(|i| i.name == "Möhren").unwrap();
    assert!(moehren.quantity.contains("300"), "got {}", moehren.quantity);
    let muskat = scaled.ingredients.iter().find(|i| i.name == "Muskatnuss").unwrap();
    assert!(muskat.quantity.contains("¾"), "got {}", muskat.quantity);

    // Abwärtskompatibilität: Legacy `>>`-Metadaten werden weiterhin geparst
    let legacy = parse_cooklang_recipe(">> title: Omas Brei\n>> servings: 2\n\n@Milch{250%ml} wärmen.\n", None, None).unwrap();
    assert_eq!(legacy.title, "Omas Brei");
    assert_eq!(legacy.base_servings, Some(2));
}

#[test]
fn formats_units_and_fractions_in_german() {
    assert_eq!(normalize_unit("Gramm"), "g");
    assert_eq!(normalize_unit("Teelöffel"), "TL");
    assert_eq!(normalize_unit("tbsp"), "EL");
    assert_eq!(normalize_unit("Stück"), "Stk.");
    assert_eq!(normalize_unit("minutes"), "Min.");

    let half = cooklang::quantity::Value::Number(cooklang::quantity::Number::Regular(0.5));
    assert_eq!(format_quantity_de(&half, Some("tl")), "½\u{00a0}TL");

    let one_and_half = cooklang::quantity::Value::Number(cooklang::quantity::Number::Regular(1.5));
    assert_eq!(format_quantity_de(&one_and_half, Some("l")), "1 ½\u{00a0}l");

    let range = cooklang::quantity::Value::Range {
        start: cooklang::quantity::Number::Regular(2.0),
        end: cooklang::quantity::Number::Regular(3.0),
    };
    assert_eq!(format_quantity_de(&range, Some("EL")), "2–3\u{00a0}EL");
}

#[test]
fn matches_ingredients_against_warenkunde_titles_and_synonyms() {
    let entries = vec![
        WarenkundeEntry {
            id: "kartoffel".to_string(),
            title: "Kartoffel".to_string(),
            category: "Gemüse".to_string(),
            synonyms: vec!["Erdapfel".to_string(), "Grundbirne".to_string()],
            saison: "Aug–Okt".to_string(),
            lagerung: "kühl & dunkel".to_string(),
            ersatz: "Süßkartoffel".to_string(),
        },
        WarenkundeEntry {
            id: "moehre".to_string(),
            title: "Karotte".to_string(),
            category: "Gemüse".to_string(),
            synonyms: vec!["Möhre".to_string(), "Wurzel".to_string()],
            saison: "Jun–Nov".to_string(),
            lagerung: "Gemüsefach".to_string(),
            ersatz: "Pastinake".to_string(),
        },
    ];

    let ings = vec![
        "Kartoffeln".to_string(),
        "Möhren".to_string(),
        "Wasser".to_string(),
    ];
    let matches = match_ingredients_to_warenkunde(&ings, &entries);
    assert_eq!(matches.len(), 2);
    assert_eq!(matches[0].card_id, "kartoffel");
    assert_eq!(matches[0].saison, "Aug–Okt");
    assert_eq!(matches[1].card_id, "moehre");
}

#[test]
fn stages_recipes_skips_comments_and_blocks_traversal() {
    let root = make_temp_dir("sm019_stage");
    let rec_dir = root.join("rezepte");
    fs::create_dir_all(&rec_dir).unwrap();
    fs::write(
        rec_dir.join("suppe.cook"),
        "---\ntitle: Testsuppe\nservings: 2\n---\n\n@Wasser{500%ml} aufkochen.\n",
    )
    .unwrap();

    let text = "\
= Rezepte

// #rezept(\"rezepte/kommentar.cook\")
#rezept(\"rezepte/suppe.cook\", portionen: 4)
#rezept(\"../secret.cook\")
#rezept(\"rezepte/fehlt.cook\")
";

    let mut assets = HashMap::new();
    let mut warnings = Vec::new();
    let staged = stage_recipes_for_text(text, &root, &mut assets, &mut warnings);

    // Kommentar bleibt unberührt
    assert!(staged.contains("// #rezept(\"rezepte/kommentar.cook\")"));
    // Gültiger Aufruf + Fehler-/Traversal-Aufrufe werden auf __sm_recipes__ JSON umgeschrieben
    assert!(staged.contains("#rezept(\"/__sm_recipes__/r_"));
    assert_eq!(assets.len(), 3);
    assert_eq!(warnings.len(), 2, "unexpected warnings: {warnings:?}");

    // Skaliertes Rezept prüfen (2 -> 4 Portionen = 1 l Wasser)
    let valid_json = assets
        .values()
        .find(|b| String::from_utf8_lossy(b).contains("Testsuppe"))
        .unwrap();
    let valid_str = String::from_utf8_lossy(valid_json);
    assert!(valid_str.contains("\"servings\":4"), "got {valid_str}");
    assert!(valid_str.contains("1\u{00a0}l") || valid_str.contains("1000"), "got {valid_str}");

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn stages_absolute_cook_only_when_enabled_and_preserves_extra_args() {
    let root = make_temp_dir("sm022_stage_abs");
    let cook_file = root.join("eierkuchen.cook");
    fs::write(
        &cook_file,
        "---\ntitle: Eierkuchen\nservings: 2\n---\n\n@Mehl{120%g} mit @Milch{200%ml} verquirlen.\n",
    )
    .unwrap();
    let abs_fwd = cook_file.to_string_lossy().replace('\\', "/");
    let text = format!(
        "#rezept(\"{abs_fwd}\", portionen: 4, layout: \"klassisch\", sw: true, zeiten: false)\n\
         #rezept(\"../escape.cook\")\n"
    );

    // 1. In Projekt-Exports (allow_absolute_cook = false): absoluter Pfad wird geblockt
    let mut assets_strict = HashMap::new();
    let mut warn_strict = Vec::new();
    let _ = stage_recipes_for_text_with_options(
        &text,
        Some(&root),
        false,
        &mut assets_strict,
        &mut warn_strict,
    );
    assert_eq!(warn_strict.len(), 2, "expected both blocked: {warn_strict:?}");

    // 2. In losen Dokumenten (allow_absolute_cook = true): absoluter .cook-Pfad klappt, `..` bleibt geblockt, Extras erhalten
    let mut assets_free = HashMap::new();
    let mut warn_free = Vec::new();
    let staged = stage_recipes_for_text_with_options(
        &text,
        None,
        true,
        &mut assets_free,
        &mut warn_free,
    );
    assert!(staged.contains("portionen: 4"), "got {staged}");
    assert!(staged.contains("layout: \"klassisch\""), "got {staged}");
    assert!(staged.contains("sw: true"), "got {staged}");
    assert!(staged.contains("zeiten: false"), "got {staged}");
    assert_eq!(warn_free.len(), 1, "only ../escape.cook should warn: {warn_free:?}");
    let valid_found = assets_free
        .values()
        .any(|b| String::from_utf8_lossy(b).contains("Eierkuchen"));
    assert!(valid_found, "expected staged Eierkuchen JSON");

    let _ = fs::remove_dir_all(&root);
}
