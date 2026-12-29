use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use sm_core::{
    build_blindtext_letter_sample, create_zip_from_entries, extract_word_letter_template,
    load_preset, resolve_letter_config, resolve_preset_template_path, stage_template_media,
    ExportOverrides, LetterProfile,
};
use sm_typst::{EmbeddedTypstCompiler, StagedPreviewRequest};

static TEST_COUNTER: AtomicU64 = AtomicU64::new(0);

const TINY_PNG: &[u8] = &[
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44,
    0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F,
    0x15, 0xC4, 0x89, 0x00, 0x00, 0x00, 0x0A, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0x00,
    0x01, 0x00, 0x00, 0x05, 0x00, 0x01, 0x0D, 0x0A, 0x2D, 0xB4, 0x00, 0x00, 0x00, 0x00, 0x49,
    0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
];

fn make_temp_dir(prefix: &str) -> PathBuf {
    let n = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
    let p = std::env::temp_dir().join(format!("{prefix}_{}_{}", std::process::id(), n));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    p
}

#[test]
fn universal_typ_renders_din5008_letter_with_logo_footer_and_guide() {
    let root = make_temp_dir("sm018_typst_univ");
    let logo_path = root.join("logo.png");
    fs::write(&logo_path, TINY_PNG).unwrap();

    let profile = LetterProfile {
        id: "privat".to_string(),
        label: "Privat".to_string(),
        name: "Max Mustermann".to_string(),
        return_address: "Max Mustermann · Musterstr. 1 · 06844 Dessau-Roßlau".to_string(),
        sender_block: "Max Mustermann\nMusterstr. 1\n06844 Dessau-Roßlau".to_string(),
        phone: "+49 340 1234".to_string(),
        email: "max@beispiel.de".to_string(),
        bank: "IBAN DE12".to_string(),
        logo: logo_path.to_string_lossy().into_owned(),
        signature: logo_path.to_string_lossy().into_owned(),
        footer_columns: vec![
            "Max Mustermann".to_string(),
            "Tel. +49 340 1234".to_string(),
            "IBAN DE12".to_string(),
        ],
    };

    let (meta, body) = build_blindtext_letter_sample(Some(&profile), true);
    let (eff_letter, assets) = resolve_letter_config(&meta, &[profile], None, &root);
    assert!(!eff_letter.logo_path.is_empty());
    assert!(!assets.is_empty());

    let assets_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let preset = load_preset(&assets_dir.join("presets/brief_din5008.toml")).unwrap();
    let mut cfg = preset.to_effective_config(&ExportOverrides::default());
    cfg.letter = Some(eff_letter);
    let config_json = serde_json::to_string(&cfg).unwrap();

    let compiler = EmbeddedTypstCompiler::new();
    let res = compiler
        .render_staged_preview(&StagedPreviewRequest {
            template_path: assets_dir.join("templates/universal.typ"),
            source_root: None,
            chapters: vec![("manuscript.typ".to_string(), body)],
            generated_assets: assets,
            config_json,
            book_plan_json: None,
            cursor_ratio: Some(0.0),
        })
        .unwrap();

    assert!(res.total_pages >= 1);
    assert!(res.pages[0].svg.contains("<svg"));

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn extracted_word_template_renders_blindtext_preview() {
    let root = make_temp_dir("sm018_typst_word");
    let data_dir = root.join("data");
    let dotx_path = root.join("muster.dotx");

    let entries = vec![
        (
            "word/document.xml".to_string(),
            br#"<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><w:body><w:sectPr><w:headerReference w:type="default" r:id="rId1"/><w:footerReference w:type="default" r:id="rId2"/><w:pgMar w:top="2551" w:right="1134" w:bottom="1417" w:left="1417" w:header="709" w:footer="709"/></w:sectPr></w:body></w:document>"#.to_vec(),
        ),
        (
            "word/_rels/document.xml.rels".to_string(),
            br#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Target="header1.xml"/><Relationship Id="rId2" Target="footer1.xml"/></Relationships>"#.to_vec(),
        ),
        (
            "word/header1.xml".to_string(),
            br#"<w:hdr xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><w:p><w:r><w:t>Verein "Beispiel"</w:t></w:r></w:p><w:p><w:r><a:blip r:embed="rIdL"/></w:r></w:p></w:hdr>"#.to_vec(),
        ),
        (
            "word/_rels/header1.xml.rels".to_string(),
            br#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rIdL" Target="media/logo.png"/></Relationships>"#.to_vec(),
        ),
        (
            "word/footer1.xml".to_string(),
            br#"<w:ftr xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:tbl><w:tr><w:tc><w:p><w:r><w:t>Links</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>Mitte</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>Rechts</w:t></w:r></w:p></w:tc></w:tr></w:tbl></w:ftr>"#.to_vec(),
        ),
        ("word/media/logo.png".to_string(), TINY_PNG.to_vec()),
    ];
    create_zip_from_entries(&dotx_path, &entries).unwrap();

    let info = extract_word_letter_template(&dotx_path, &data_dir, Some("Muster Verein")).unwrap();
    let assets_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let preset = load_preset(&PathBuf::from(&info.preset_path)).unwrap();
    let template_path = resolve_preset_template_path(&preset, &assets_dir, &data_dir).unwrap();

    let mut assets = HashMap::new();
    stage_template_media(&template_path, &mut assets).unwrap();
    let (meta, body) = build_blindtext_letter_sample(None, true);
    let (eff_letter, letter_assets) = resolve_letter_config(&meta, &[], None, &data_dir);
    assets.extend(letter_assets);

    let mut cfg = preset.to_effective_config(&ExportOverrides::default());
    cfg.letter = Some(eff_letter);
    let config_json = serde_json::to_string(&cfg).unwrap();

    let compiler = EmbeddedTypstCompiler::new();
    let res = compiler
        .render_staged_preview(&StagedPreviewRequest {
            template_path,
            source_root: None,
            chapters: vec![("manuscript.typ".to_string(), body)],
            generated_assets: assets,
            config_json,
            book_plan_json: None,
            cursor_ratio: Some(0.0),
        })
        .unwrap();

    assert!(res.total_pages >= 1);
    assert!(res.pages[0].svg.contains("<svg"));

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn extracted_minimal_docx_with_empty_header_footer_compiles() {
    let root = make_temp_dir("sm018_typst_minimal");
    let data_dir = root.join("data");
    let docx_path = root.join("minimal.docx");

    let entries = vec![(
        "word/document.xml".to_string(),
        br#"<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body><w:sectPr><w:pgMar w:top="1531" w:right="1134" w:bottom="1134" w:left="1417"/></w:sectPr></w:body></w:document>"#.to_vec(),
    )];
    create_zip_from_entries(&docx_path, &entries).unwrap();

    let info = extract_word_letter_template(&docx_path, &data_dir, Some("Minimal")).unwrap();
    assert_eq!(info.din5008_form, "A");
    assert!(info.header_lines.is_empty());
    assert!(info.footer_columns.is_empty());

    let tpl_src = fs::read_to_string(&info.template_path).unwrap();
    assert!(tpl_src.contains("#let _tpl_header_lines = ().filter("));
    assert!(tpl_src.contains("#let _tpl_footer_cols = ().filter("));
    assert!(tpl_src.contains("if _letter_raw == none"));

    let assets_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let preset = load_preset(&PathBuf::from(&info.preset_path)).unwrap();
    let template_path = resolve_preset_template_path(&preset, &assets_dir, &data_dir).unwrap();
    let cfg = preset.to_effective_config(&ExportOverrides::default());
    let config_json = serde_json::to_string(&cfg).unwrap();

    let compiler = EmbeddedTypstCompiler::new();
    let res = compiler
        .render_staged_preview(&StagedPreviewRequest {
            template_path,
            source_root: None,
            chapters: vec![("manuscript.typ".to_string(), "Hallo Welt.".to_string())],
            generated_assets: HashMap::new(),
            config_json,
            book_plan_json: None,
            cursor_ratio: Some(0.0),
        })
        .unwrap();

    assert!(res.total_pages >= 1);
    assert!(res.pages[0].svg.contains("<svg"));

    let _ = fs::remove_dir_all(&root);
}
