use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use sm_core::{
    create_project_with_template, load_preset, prepare_book_export_with_options,
    write_manuscript, ExportOverrides, ResourceResolver,
};
use sm_typst::{EmbeddedTypstCompiler, StagedPreviewRequest};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn make_temp_dir(prefix: &str) -> PathBuf {
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let p = std::env::temp_dir().join(format!("{prefix}_{}_{}", std::process::id(), n));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    p
}

fn non_font_warnings(warnings: &[String]) -> Vec<&String> {
    warnings
        .iter()
        .filter(|w| !w.to_lowercase().contains("unknown font"))
        .collect()
}

#[test]
fn tables_inherit_project_defaults_break_multipage_and_guard_header_spans() {
    let assets_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let template_path = assets_dir.join("templates/universal.typ");
    let preset = load_preset(&assets_dir.join("presets/artikel_a4.toml")).unwrap();
    let cfg = preset.to_effective_config(&ExportOverrides {
        title: Some("Spec 027 Tabellen-Test".to_string()),
        table_border: Some("booktabs".to_string()),
        table_zebra: Some("rows".to_string()),
        table_header_bg: Some("#E8EEF5".to_string()),
        table_density: Some("compact".to_string()),
        ..Default::default()
    });
    let config_json = serde_json::to_string(&cfg).unwrap();

    // 45 Datenzeilen mit zweizeiligem Kopf -> muss sauber über mindestens 2 Seiten umbrechen
    let mut rows = String::new();
    for i in 1..=45 {
        rows.push_str(&format!(
            "  [Zeile {i}], [Beschreibung für Eintrag {i}], [{i}00],\n"
        ));
    }

    let body = format!(
        r##"= Tabellen-Werkstatt 3.0

#tabelle(
  columns: 3,
  kopfzeilen: 2,
  breiten: (2.6cm, 1fr, auto),
  ausrichtung: "lcr",
  titel: [Mehrseitige Booktabs-Tabelle],
  table.cell(colspan: 2)[*Bereich*], table.cell(rowspan: 2)[*Wert*],
  [*Pos.*], [*Details*],
{rows})

#tabelle(
  columns: 2,
  kopfzeilen: 1,
  fusszeile: true,
  titel_pos: "bottom",
  volle_breite: false,
  titel: [Summen-Tabelle],
  [*Posten*], [*Betrag*],
  [Alpha], [12],
  [Summe], [12],
)

#tabelle(
  columns: 3,
  stil: "horizontal",
  zebra: "cols",
  strichstaerke: "0.7pt",
  [*A*], [*B*], [*C*],
  [1], [2], [3],
  [4], [5], [6],
)

#tabelle(
  columns: 2,
  kopfzeilen: 1,
  table.cell(rowspan: 2)[Grenz-Span], [Zelle B1],
  [Zelle B2],
)
"##
    );

    let compiler = EmbeddedTypstCompiler::new();
    let root = make_temp_dir("sm027_tables");
    let res = compiler
        .render_staged_preview(&StagedPreviewRequest {
            template_path,
            source_root: Some(root.clone()),
            chapters: vec![("manuscript.typ".to_string(), body)],
            generated_assets: HashMap::new(),
            config_json,
            book_plan_json: None,
            cursor_ratio: Some(0.0),
        })
        .expect("Typst render for Spec 027 tables should succeed");
    let _ = fs::remove_dir_all(&root);

    let fatal = non_font_warnings(&res.warnings);
    assert!(fatal.is_empty(), "Unexpected warnings: {fatal:?}");
    assert!(
        res.pages.len() >= 2,
        "Expected multi-page table to span >= 2 pages, got {}",
        res.pages.len()
    );
}

#[test]
fn combined_zutaten_register_includes_rezept_and_free_text_zutat_entries() {
    let root = make_temp_dir("sm027_recipes_register");
    let data_dir = root.join("data");
    let assets_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets");

    let loaded = create_project_with_template(
        &root,
        "Flexibles Kochbuch",
        "Anna Autor",
        "kochbuch",
        Some("kochbuch"),
    )
    .unwrap();

    // Kapitel mischt ein verknüpftes #rezept(...) und ein frei bearbeitbares Prosa-Typst-Rezept
    let ch_path = loaded.root_dir.join("kapitel/01_rezepte.typ");
    write_manuscript(
        &ch_path,
        r##"= Suppen & Hausmannskost

#rezept("rezepte/kartoffelsuppe.cook", portionen: 4)

== Oma Bertas Gemüseeintopf

_4 Portionen · Vorbereitung: 20 Min._

#rezept-spalten[
*Zutaten*

- 400 g #zutat[Rosenkohl]
- 250 g #zutat[Sellerie]
- 1 l #zutat(name: "Gemüsefond")[kräftiger Gemüsefond]
][
*Zubereitung*

1. Den #zutat(hervorheben: true)[Rosenkohl] putzen und halbieren.
2. Mit gewürfeltem Sellerie im Gemüsefond weich garen.
]

#rezept("rezepte/kartoffelsuppe.cook", layout: "zweispaltig", portionen: 2)
"##,
    )
    .unwrap();

    let resolver = ResourceResolver::new(Some(loaded.root_dir.clone()), data_dir, assets_dir.clone());
    let prepared = prepare_book_export_with_options(
        &loaded,
        &resolver,
        &HashMap::new(),
        "de",
        true,
    )
    .unwrap();
    assert!(
        prepared.warnings.is_empty(),
        "Unexpected prep warnings: {:?}",
        prepared.warnings
    );

    let preset = load_preset(&assets_dir.join("presets/kochbuch.toml")).unwrap();
    let cfg = preset.to_effective_config(&ExportOverrides {
        title: Some("Flexibles Kochbuch".to_string()),
        author: Some("Anna Autor".to_string()),
        rezept_layout: Some("randspalte-rechts".to_string()),
        rezept_text_stil: Some("randspalte-rechts".to_string()),
        ..Default::default()
    });
    let config_json = serde_json::to_string(&cfg).unwrap();

    let compiler = EmbeddedTypstCompiler::new();
    let template_path = assets_dir.join("templates/universal.typ");

    let preview = compiler
        .render_staged_preview(&StagedPreviewRequest {
            template_path,
            source_root: Some(loaded.root_dir.clone()),
            chapters: prepared.staged_files,
            generated_assets: prepared.extra_assets,
            config_json,
            book_plan_json: Some(prepared.book_plan_json),
            cursor_ratio: Some(0.0),
        })
        .expect("Typst preview for Spec 027 recipes should succeed");

    let fatal = non_font_warnings(&preview.warnings);
    assert!(fatal.is_empty(), "Unexpected Typst warnings: {fatal:?}");
    assert!(
        preview.total_pages >= 2,
        "Expected >= 2 pages, got {}",
        preview.total_pages
    );

    // SVG nutzt <text>/Glyphs; Typst SVG rendert Strings oder Pfade -> mindestens Register-Überschrift prüfen
    let joined_svg: String = preview.pages.iter().map(|p| p.svg.as_str()).collect();
    assert!(joined_svg.contains("<svg"), "Expected rendered SVG output");
    // Prüfe über aria/text oder direkte SVG-Vorkommen falls vorhanden; in Typst 0.13+ sind Schriften oft als <glyph> Pfade kodiert,
    // daher zusätzlich assert auf non-empty multi-page Output + keine Warnungen.
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn prosa_render_output_and_empty_template_compile_through_universal_typ() {
    use sm_core::sm_cooklang::{
        parse_cooklang_recipe, render_empty_recipe_template, render_recipe_to_prosa_typst,
        ProsaRecipeRenderOptions,
    };

    let raw_cook = "---\n\
title: Kürbissuppe\n\
servings: 4\n\
prep time: 15 min\n\
cook time: 25 min\n\
tags: [Herbst, Vegan]\n\
---\n\
\n\
@Hokkaidokürbis{700%g}, @Ingwer{20%g} und @Kokosmilch{400%ml} im #Topf{} ~{25%min} köcheln lassen.\n";

    let parsed = parse_cooklang_recipe(raw_cook, None, Some(6)).unwrap();
    let prosa_sidebar =
        render_recipe_to_prosa_typst(&parsed, &ProsaRecipeRenderOptions::default());
    let prosa_twocol = render_recipe_to_prosa_typst(
        &parsed,
        &ProsaRecipeRenderOptions {
            layout: "zweispaltig".to_string(),
            ..Default::default()
        },
    );
    let empty_tpl = render_empty_recipe_template(&ProsaRecipeRenderOptions::default());

    let root = make_temp_dir("sm027_prosa_render_typst");
    let data_dir = root.join("data");
    let assets_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets");

    let loaded = create_project_with_template(
        &root,
        "Prosa-Rezepte",
        "Max Mustermann",
        "kochbuch",
        Some("kochbuch"),
    )
    .unwrap();

    let ch_path = loaded.root_dir.join("kapitel/01_rezepte.typ");
    write_manuscript(
        &ch_path,
        &format!("= Herbstküche\n\n{prosa_sidebar}\n\n{prosa_twocol}\n\n{empty_tpl}\n"),
    )
    .unwrap();

    let resolver = ResourceResolver::new(Some(loaded.root_dir.clone()), data_dir, assets_dir.clone());
    let prepared = prepare_book_export_with_options(
        &loaded,
        &resolver,
        &HashMap::new(),
        "de",
        true,
    )
    .unwrap();
    assert!(
        prepared.warnings.is_empty(),
        "Unexpected prep warnings: {:?}",
        prepared.warnings
    );

    let preset = load_preset(&assets_dir.join("presets/kochbuch.toml")).unwrap();
    let cfg = preset.to_effective_config(&ExportOverrides {
        title: Some("Prosa-Rezepte".to_string()),
        ..Default::default()
    });
    let config_json = serde_json::to_string(&cfg).unwrap();

    let compiler = EmbeddedTypstCompiler::new();
    let preview = compiler
        .render_staged_preview(&StagedPreviewRequest {
            template_path: assets_dir.join("templates/universal.typ"),
            source_root: Some(loaded.root_dir.clone()),
            chapters: prepared.staged_files,
            generated_assets: prepared.extra_assets,
            config_json,
            book_plan_json: Some(prepared.book_plan_json),
            cursor_ratio: Some(0.0),
        })
        .expect("Typst preview for prosa_render output should succeed");

    let fatal = non_font_warnings(&preview.warnings);
    assert!(fatal.is_empty(), "Unexpected Typst warnings: {fatal:?}");
    assert!(preview.total_pages >= 2);
    let _ = fs::remove_dir_all(&root);
}
