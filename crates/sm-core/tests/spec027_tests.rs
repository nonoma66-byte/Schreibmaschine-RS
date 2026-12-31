use std::path::PathBuf;

use sm_core::{load_preset, ExportOverrides, ProjectLayoutOverrides};

#[test]
fn kochbuch_preset_loads_tables_and_recipes_defaults() {
    let assets_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let preset = load_preset(&assets_dir.join("presets/kochbuch.toml")).unwrap();

    assert_eq!(preset.tables.border, "booktabs");
    assert_eq!(preset.tables.zebra, "rows");
    assert_eq!(preset.tables.header_bg, "#EAE6DC");
    assert_eq!(preset.tables.zebra_bg, "#F7F4EE");
    assert_eq!(preset.tables.density, "normal");
    assert_eq!(preset.tables.caption_pos, "top");
    assert!(preset.tables.full_width);
    assert!(!preset.tables.footer_hl);

    assert_eq!(preset.recipes.layout, "randspalte-links");
    assert_eq!(preset.recipes.text_stil, "randspalte-links");
    assert_eq!(preset.recipes.spalte, "34%");
    assert_eq!(preset.recipes.akzent, "#b54708");
    assert!(!preset.recipes.sw);
    assert_eq!(preset.recipes.bild_pos, "oben");
    assert!(preset.recipes.zeiten);
    assert!(preset.recipes.geschirr);
    assert!(preset.recipes.tags);
    assert!(preset.recipes.hervorhebung);
}

#[test]
fn effective_config_applies_table_and_recipe_overrides_and_validates() {
    let assets_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let preset = load_preset(&assets_dir.join("presets/artikel_a4.toml")).unwrap();

    let cfg = preset.to_effective_config(&ExportOverrides {
        table_border: Some("grid".to_string()),
        table_zebra: Some("cols".to_string()),
        table_header_bg: Some("#E8EEF5".to_string()),
        table_zebra_bg: Some("none".to_string()),
        table_density: Some("compact".to_string()),
        table_stroke_width: Some("0.6pt".to_string()),
        table_caption_pos: Some("bottom".to_string()),
        table_full_width: Some(false),
        table_footer_hl: Some(true),
        rezept_layout: Some("zweispaltig".to_string()),
        rezept_text_stil: Some("einspaltig".to_string()),
        rezept_spalte: Some("38%".to_string()),
        rezept_akzent: Some("#276749".to_string()),
        rezept_sw: Some(true),
        rezept_bild_pos: Some("aus".to_string()),
        rezept_zeiten: Some(false),
        rezept_geschirr: Some(false),
        rezept_tags: Some(false),
        rezept_hervorhebung: Some(false),
        ..Default::default()
    });

    // "grid" wird auf "gitter" normalisiert
    assert_eq!(cfg.tables.border, "gitter");
    assert_eq!(cfg.tables.zebra, "cols");
    assert_eq!(cfg.tables.header_bg, "#E8EEF5");
    assert_eq!(cfg.tables.zebra_bg, "none");
    assert_eq!(cfg.tables.density, "compact");
    assert_eq!(cfg.tables.stroke_width, "0.6pt");
    assert_eq!(cfg.tables.caption_pos, "bottom");
    assert!(!cfg.tables.full_width);
    assert!(cfg.tables.footer_hl);

    assert_eq!(cfg.recipes.layout, "zweispaltig");
    assert_eq!(cfg.recipes.text_stil, "einspaltig");
    assert_eq!(cfg.recipes.spalte, "38%");
    assert_eq!(cfg.recipes.akzent, "#276749");
    assert!(cfg.recipes.sw);
    assert_eq!(cfg.recipes.bild_pos, "aus");
    assert!(!cfg.recipes.zeiten);
    assert!(!cfg.recipes.geschirr);
    assert!(!cfg.recipes.tags);
    assert!(!cfg.recipes.hervorhebung);

    // Ungültige Werte werden still ignoriert (Preset-Default bleibt erhalten)
    let bad = preset.to_effective_config(&ExportOverrides {
        table_border: Some("fancy".to_string()),
        table_zebra: Some("diagonal".to_string()),
        table_header_bg: Some("not-a-color".to_string()),
        table_density: Some("huge".to_string()),
        table_stroke_width: Some("999pt".to_string()),
        table_caption_pos: Some("middle".to_string()),
        rezept_layout: Some("chaos".to_string()),
        rezept_text_stil: Some("dreispaltig".to_string()),
        rezept_akzent: Some("blau".to_string()),
        rezept_bild_pos: Some("links".to_string()),
        ..Default::default()
    });
    assert_eq!(bad.tables.border, preset.tables.border);
    assert_eq!(bad.tables.zebra, preset.tables.zebra);
    assert_eq!(bad.tables.header_bg, preset.tables.header_bg);
    assert_eq!(bad.tables.density, preset.tables.density);
    assert_eq!(bad.tables.stroke_width, preset.tables.stroke_width);
    assert_eq!(bad.tables.caption_pos, preset.tables.caption_pos);
    assert_eq!(bad.recipes.layout, preset.recipes.layout);
    assert_eq!(bad.recipes.text_stil, preset.recipes.text_stil);
    assert_eq!(bad.recipes.akzent, preset.recipes.akzent);
    assert_eq!(bad.recipes.bild_pos, preset.recipes.bild_pos);
}

#[test]
fn project_layout_overrides_roundtrip_table_and_recipe_fields() {
    let original = ProjectLayoutOverrides {
        table_border: Some("horizontal".to_string()),
        table_zebra: Some("rows".to_string()),
        table_header_bg: Some("#EAE6DC".to_string()),
        table_zebra_bg: Some("#F5F3EE".to_string()),
        table_density: Some("airy".to_string()),
        table_stroke_width: Some("0.5pt".to_string()),
        table_caption_pos: Some("bottom".to_string()),
        table_full_width: Some(false),
        table_footer_hl: Some(true),
        rezept_layout: Some("randspalte-rechts".to_string()),
        rezept_text_stil: Some("zweispaltig".to_string()),
        rezept_spalte: Some("36%".to_string()),
        rezept_akzent: Some("#8b2626".to_string()),
        rezept_sw: Some(true),
        rezept_bild_pos: Some("unten".to_string()),
        rezept_zeiten: Some(true),
        rezept_geschirr: Some(false),
        rezept_tags: Some(true),
        rezept_hervorhebung: Some(true),
        ..Default::default()
    };

    let serialized = toml::to_string_pretty(&original).unwrap();
    let parsed: ProjectLayoutOverrides = toml::from_str(&serialized).unwrap();

    assert_eq!(parsed.table_border, original.table_border);
    assert_eq!(parsed.table_zebra, original.table_zebra);
    assert_eq!(parsed.table_header_bg, original.table_header_bg);
    assert_eq!(parsed.table_zebra_bg, original.table_zebra_bg);
    assert_eq!(parsed.table_density, original.table_density);
    assert_eq!(parsed.table_stroke_width, original.table_stroke_width);
    assert_eq!(parsed.table_caption_pos, original.table_caption_pos);
    assert_eq!(parsed.table_full_width, original.table_full_width);
    assert_eq!(parsed.table_footer_hl, original.table_footer_hl);
    assert_eq!(parsed.rezept_layout, original.rezept_layout);
    assert_eq!(parsed.rezept_text_stil, original.rezept_text_stil);
    assert_eq!(parsed.rezept_spalte, original.rezept_spalte);
    assert_eq!(parsed.rezept_akzent, original.rezept_akzent);
    assert_eq!(parsed.rezept_sw, original.rezept_sw);
    assert_eq!(parsed.rezept_bild_pos, original.rezept_bild_pos);
    assert_eq!(parsed.rezept_zeiten, original.rezept_zeiten);
    assert_eq!(parsed.rezept_geschirr, original.rezept_geschirr);
    assert_eq!(parsed.rezept_tags, original.rezept_tags);
    assert_eq!(parsed.rezept_hervorhebung, original.rezept_hervorhebung);
}
