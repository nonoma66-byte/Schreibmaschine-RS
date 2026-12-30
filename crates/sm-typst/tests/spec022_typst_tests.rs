use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use sm_core::{load_preset, ExportOverrides};
use sm_typst::{EmbeddedTypstCompiler, StagedPreviewRequest};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn make_temp_dir(prefix: &str) -> PathBuf {
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let p = std::env::temp_dir().join(format!("{prefix}_{}_{}", std::process::id(), n));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    p
}

fn render_doc(body: &str, extra_assets: HashMap<String, Vec<u8>>) -> Vec<String> {
    let assets_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let template_path = assets_dir.join("templates/universal.typ");
    let preset = load_preset(&assets_dir.join("presets/artikel_a4.toml")).unwrap();
    let cfg = preset.to_effective_config(&ExportOverrides {
        title: Some("Spec 022 Typst-Test".to_string()),
        ..Default::default()
    });
    let config_json = serde_json::to_string(&cfg).unwrap();
    let compiler = EmbeddedTypstCompiler::new();
    let root = make_temp_dir("sm022_typst");

    let res = compiler
        .render_staged_preview(&StagedPreviewRequest {
            template_path,
            source_root: Some(root.clone()),
            chapters: vec![("manuscript.typ".to_string(), body.to_string())],
            generated_assets: extra_assets,
            config_json,
            book_plan_json: None,
            cursor_ratio: Some(0.0),
        })
        .expect("Typst render should succeed");

    let _ = fs::remove_dir_all(&root);
    assert!(!res.pages.is_empty(), "Expected at least one rendered SVG page");
    res.warnings
}

#[test]
fn tabelle_and_csv_tabelle_styles_compile_cleanly() {
    let mut assets = HashMap::new();
    assets.insert(
        "daten/demo.csv".to_string(),
        "Name;Menge;Einheit\nMehl;500;g\nWasser;320;ml\n".as_bytes().to_vec(),
    );

    let body = r#"= Tabellen-Werkstatt 2.1

#tabelle(columns: 3, stil: "booktabs", zebra: true, breiten: (35%, 1fr, auto), ausrichtung: "lcr", titel: [Booktabs])[
  *Feld*
][*Beschreibung*][*Wert*][
  A
][Beispiel][12][
  B
][Noch eins][34]

#tabelle(columns: 2, stil: "gitter", [Kopf 1], [Kopf 2], [W1], [W2])

#tabelle(columns: 2, stil: "aussen", [Links], [Rechts], [1], [2])

#tabelle(columns: 2, stil: "minimal", [Key], [Val], [Alpha], [Beta])

#csv-tabelle("daten/demo.csv", titel: [Zutatenliste], trenner: ";", stil: "booktabs", zebra: true, breiten: (40%, 1fr, auto), ausrichtung: "lcr")
"#;

    let warnings = render_doc(body, assets);
    let fatal: Vec<_> = warnings
        .iter()
        .filter(|w| !w.to_lowercase().contains("unknown font"))
        .collect();
    assert!(fatal.is_empty(), "Unexpected warnings: {fatal:?}");
}

#[test]
fn infobox_variants_styles_and_sw_compile_cleanly() {
    let body = r##"= Hinweisblöcke 2.0

#infobox(titel: "Hinweis", variante: "hinweis", stil: "linie")[Ein ruhiger Hinweis.]

#infobox(titel: "Tipp", variante: "tipp", stil: "gefuellt", radius: 6pt)[Ein hilfreicher Tipp.]

#infobox(titel: "Achtung", variante: "achtung", stil: "rahmen", icon: true)[Bitte prüfen.]

#infobox(titel: "Exkurs", variante: "exkurs", stil: "seitenlinie", sw: true)[Graustufen-Druckvariante.]

#infobox(variante: "zitat", stil: "linie", farbe: "#555555")[Ein schlichtes Zitat.]
"##;

    let warnings = render_doc(body, HashMap::new());
    let fatal: Vec<_> = warnings
        .iter()
        .filter(|w| !w.to_lowercase().contains("unknown font"))
        .collect();
    assert!(fatal.is_empty(), "Unexpected warnings: {fatal:?}");
}

#[test]
fn rezept_layouts_and_sw_compile_cleanly() {
    let raw_cook = "---\n\
title: Test-Suppe\n\
servings: 4\n\
prep time: 10 min\n\
cook time: 20 min\n\
tags: [Vegetarisch, Schnell]\n\
---\n\
\n\
@Kartoffeln{600%g} mit @Brühe{1%l} im #Topf{} ~{20%min} garen.\n";
    let parsed = sm_core::parse_standalone_recipe_preview(None, Some(raw_cook), Some(4)).unwrap();
    let recipe_json = serde_json::to_string_pretty(&parsed.recipe).unwrap();
    let mut assets = HashMap::new();
    assets.insert("test_rezept.json".to_string(), recipe_json.into_bytes());

    let body = r##"= Kochbuch-Werkstatt 1.1

#rezept("test_rezept.json", layout: "randspalte-rechts", spalte: 35%, akzent: "#b54708", zeiten: true, geschirr: true, tags: true, hervorhebung: true)

#rezept("test_rezept.json", layout: "klassisch", sw: true, bild_pos: "aus")

#rezept("test_rezept.json", layout: "kompakt", zeiten: false, geschirr: false, tags: false)
"##;

    let warnings = render_doc(body, assets);
    let fatal: Vec<_> = warnings
        .iter()
        .filter(|w| !w.to_lowercase().contains("unknown font"))
        .collect();
    assert!(fatal.is_empty(), "Unexpected warnings: {fatal:?}");
}

#[test]
fn tabelle_handles_single_and_mismatched_breiten_without_collapsing() {
    let body = r##"= Breiten-Sicherheit

#tabelle(
  columns: 2,
  stil: "booktabs",
  breiten: (50%,),
  [*Spalte 1*], [*Spalte 2*],
  [Wert A], [Wert B],
)

#tabelle(
  columns: 2,
  stil: "gitter",
  breiten: (20%, 1fr, 1fr),
  ausrichtung: "lcr",
  [*Links*], [*Mitte*],
  [A], [B],
)
"##;

    let warnings = render_doc(body, HashMap::new());
    let fatal: Vec<_> = warnings
        .iter()
        .filter(|w| !w.to_lowercase().contains("unknown font"))
        .collect();
    assert!(fatal.is_empty(), "Unexpected warnings: {fatal:?}");
}
