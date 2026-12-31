use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use sm_core::{
    discover_setzkasten_packages, inject_svg_colors, load_preset, load_setzkasten_package,
    resolve_setzkasten_runtime, ExportOverrides, ProjectLayoutOverrides, ResourceLayer,
    ResourceResolver, SetzkastenConfig,
};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn temp_dir(prefix: &str) -> PathBuf {
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let p = std::env::temp_dir().join(format!("{prefix}_{}_{}", std::process::id(), n));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    p
}

#[test]
fn builtin_setzkasten_packages_load_cleanly() {
    let assets_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let data_dir = temp_dir("sm023_data");
    let resolver = ResourceResolver::new(None, data_dir.clone(), assets_dir);

    let list = discover_setzkasten_packages(&resolver).unwrap();
    let ids: Vec<&str> = list.iter().map(|p| p.id.as_str()).collect();
    assert!(ids.contains(&"klassischer-buchdruck"), "missing klassischer-buchdruck: {ids:?}");
    assert!(ids.contains(&"botanik"), "missing botanik: {ids:?}");
    assert!(ids.contains(&"lombarden"), "missing lombarden: {ids:?}");

    for id in ["klassischer-buchdruck", "botanik", "lombarden"] {
        let pkg = load_setzkasten_package(&resolver, id).unwrap().unwrap();
        assert_eq!(pkg.layer, ResourceLayer::Builtin);
        assert!(pkg.available_vignettes.contains(&"szene".to_string()));
        assert!(pkg.available_vignettes.contains(&"ecke".to_string()));
    }
    let _ = fs::remove_dir_all(&data_dir);
}

#[test]
fn project_layer_overrides_builtin_setzkasten_and_loads_custom_vectors() {
    let assets_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let root = temp_dir("sm023_layers");
    let proj_dir = root.join("proj");
    let data_dir = root.join("data");
    let override_pkg = proj_dir.join("setzkasten/klassischer-buchdruck");
    let vec_dir = proj_dir.join("bilder/vektoren");
    fs::create_dir_all(&override_pkg).unwrap();
    fs::create_dir_all(&vec_dir).unwrap();

    fs::write(
        override_pkg.join("paket.toml"),
        "id = \"klassischer-buchdruck\"\n\
         name = \"Eigener Buchdruck\"\n\
         [colors]\n\
         primary = \"#111111\"\n\
         accent = \"#004488\"\n\
         [elements]\n\
         scene_break = \"typst:raute\"\n",
    )
    .unwrap();
    fs::write(
        vec_dir.join("rabe.svg"),
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 20 20\" width=\"20\" height=\"20\"><circle cx=\"10\" cy=\"10\" r=\"8\" fill=\"currentColor\"/></svg>",
    )
    .unwrap();

    let resolver = ResourceResolver::new(Some(proj_dir.clone()), data_dir, assets_dir);
    let pkg = load_setzkasten_package(&resolver, "klassischer-buchdruck")
        .unwrap()
        .unwrap();
    assert_eq!(pkg.layer, ResourceLayer::Project);
    assert_eq!(pkg.name, "Eigener Buchdruck");

    let cfg = SetzkastenConfig {
        paket: "klassischer-buchdruck".to_string(),
        ..Default::default()
    };
    let runtime = resolve_setzkasten_runtime(&resolver, Some(&proj_dir), &cfg, false)
        .unwrap()
        .unwrap();
    assert_eq!(runtime.scene_break.as_deref(), Some("typst:raute"));
    assert_eq!(runtime.primary, "#111111");
    assert_eq!(runtime.accent, "#004488");
    assert!(runtime.vignettes.contains_key("rabe"));

    // Im pure_black_text-Modus muss primary #000000 werden
    let black_rt = resolve_setzkasten_runtime(&resolver, Some(&proj_dir), &cfg, true)
        .unwrap()
        .unwrap();
    assert_eq!(black_rt.primary, "#000000");

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn svg_color_injection_respects_html_dark_mode() {
    let raw = "<svg><path stroke=\"currentColor\" fill=\"{{primary}}\"/><circle fill=\"{{accent}}\"/></svg>";
    let print = inject_svg_colors(raw, "#121212", "#991111", false);
    assert!(print.contains("stroke=\"#121212\""));
    assert!(print.contains("fill=\"#121212\""));
    assert!(print.contains("fill=\"#991111\""));

    let epub = inject_svg_colors(raw, "#121212", "#991111", true);
    assert!(epub.contains("stroke=\"currentColor\""));
    assert!(epub.contains("fill=\"#121212\""));
    assert!(epub.contains("fill=\"#991111\""));
}

#[test]
fn preset_and_project_overrides_roundtrip_fonts_and_setzkasten() {
    let assets_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let preset = load_preset(&assets_dir.join("presets/artikel_a4.toml")).unwrap();
    let cfg = preset.to_effective_config(&ExportOverrides {
        heading_font: Some("Libertinus Sans".to_string()),
        body_font: Some("Libertinus Serif".to_string()),
        setzkasten_paket: Some("botanik".to_string()),
        setzkasten_primary: Some("#1d2b1f".to_string()),
        setzkasten_accent: Some("#4d7453".to_string()),
        setzkasten_chapter_head: Some(true),
        setzkasten_framed_page_numbers: Some(true),
        setzkasten_mirror_corners: Some(true),
        setzkasten_footer_progress: Some(true),
        setzkasten_auto_dropcap: Some(true),
        ..Default::default()
    });
    assert_eq!(cfg.typography.heading_font.as_deref(), Some("Libertinus Sans"));
    assert_eq!(cfg.typography.body_font.as_deref(), Some("Libertinus Serif"));
    assert_eq!(cfg.setzkasten.paket, "botanik");
    assert_eq!(cfg.setzkasten.primary_color, "#1d2b1f");
    assert_eq!(cfg.setzkasten.accent_color, "#4d7453");
    assert!(cfg.setzkasten.chapter_head);
    assert!(cfg.setzkasten.framed_page_numbers);
    assert!(cfg.setzkasten.mirror_corners);
    assert!(cfg.setzkasten.footer_progress);
    assert!(cfg.setzkasten.auto_dropcap);

    let orig = ProjectLayoutOverrides {
        heading_font: Some("New Computer Modern".to_string()),
        body_font: Some("Libertinus Serif".to_string()),
        setzkasten_paket: Some("lombarden".to_string()),
        setzkasten_chapter_head: Some(true),
        setzkasten_framed_page_numbers: Some(true),
        setzkasten_mirror_corners: Some(false),
        setzkasten_footer_progress: Some(true),
        ..Default::default()
    };
    let toml_s = toml::to_string_pretty(&orig).unwrap();
    let parsed: ProjectLayoutOverrides = toml::from_str(&toml_s).unwrap();
    assert_eq!(parsed.heading_font, orig.heading_font);
    assert_eq!(parsed.body_font, orig.body_font);
    assert_eq!(parsed.setzkasten_paket, orig.setzkasten_paket);
    assert_eq!(parsed.setzkasten_chapter_head, orig.setzkasten_chapter_head);
    assert_eq!(parsed.setzkasten_framed_page_numbers, orig.setzkasten_framed_page_numbers);
    assert_eq!(parsed.setzkasten_mirror_corners, orig.setzkasten_mirror_corners);
    assert_eq!(parsed.setzkasten_footer_progress, orig.setzkasten_footer_progress);
}
