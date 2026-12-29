use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use sm_core::{
    create_project_with_template, delete_letter_profile, delete_word_letter_template,
    duplicate_letter_profile, extract_word_letter_template, format_sm_header,
    list_word_letter_templates, load_all_presets, load_letter_profiles, load_project,
    parse_sm_header, resolve_preset_template_path, typst_str_literal, update_project_settings,
    upsert_letter_profile, DocHeaderConfig, LetterMeta, LetterProfile,
};
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

static TEST_COUNTER: AtomicU64 = AtomicU64::new(0);

fn make_temp_dir(prefix: &str) -> PathBuf {
    let n = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
    let p = std::env::temp_dir().join(format!("{prefix}_{}_{}", std::process::id(), n));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    p
}

// Gültiges 1×1 transparentes PNG
const TINY_PNG: &[u8] = &[
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44,
    0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F,
    0x15, 0xC4, 0x89, 0x00, 0x00, 0x00, 0x0A, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0x00,
    0x01, 0x00, 0x00, 0x05, 0x00, 0x01, 0x0D, 0x0A, 0x2D, 0xB4, 0x00, 0x00, 0x00, 0x00, 0x49,
    0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
];

fn write_synthetic_dotx(path: &PathBuf) {
    let file = File::create(path).unwrap();
    let mut zip = ZipWriter::new(file);
    let opts = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

    zip.start_file("word/document.xml", opts).unwrap();
    zip.write_all(
        br#"<?xml version="1.0" encoding="UTF-8"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"
            xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
  <w:body>
    <w:sectPr>
      <w:headerReference w:type="first" r:id="rIdH1"/>
      <w:footerReference w:type="first" r:id="rIdF1"/>
      <w:pgMar w:top="2551" w:right="1134" w:bottom="1417" w:left="1417" w:header="709" w:footer="709"/>
    </w:sectPr>
  </w:body>
</w:document>"#,
    )
    .unwrap();

    zip.start_file("word/_rels/document.xml.rels", opts).unwrap();
    zip.write_all(
        br#"<?xml version="1.0" encoding="UTF-8"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rIdH1" Target="header1.xml"/>
  <Relationship Id="rIdF1" Target="footer1.xml"/>
</Relationships>"#,
    )
    .unwrap();

    zip.start_file("word/styles.xml", opts).unwrap();
    zip.write_all(
        br#"<?xml version="1.0" encoding="UTF-8"?>
<w:styles xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:docDefaults>
    <w:rPrDefault>
      <w:rPr>
        <w:rFonts w:ascii="Calibri" w:hAnsi="Calibri"/>
        <w:sz w:val="21"/>
      </w:rPr>
    </w:rPrDefault>
  </w:docDefaults>
</w:styles>"#,
    )
    .unwrap();

    zip.start_file("word/header1.xml", opts).unwrap();
    zip.write_all(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<w:hdr xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"
       xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"
       xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
  <w:p><w:r><w:t>Stadtarchiv "Dessau" \ Musterverein</w:t></w:r></w:p>
  <w:p><w:r><w:t>Archivstraße 14 · 06844 Dessau-Roßlau</w:t></w:r></w:p>
  <w:p><w:r><a:blip r:embed="rIdLogo"/></w:r></w:p>
</w:hdr>"#
            .as_bytes(),
    )
    .unwrap();

    zip.start_file("word/_rels/header1.xml.rels", opts).unwrap();
    zip.write_all(
        br#"<?xml version="1.0" encoding="UTF-8"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rIdLogo" Target="media/logo.png"/>
</Relationships>"#,
    )
    .unwrap();

    zip.start_file("word/footer1.xml", opts).unwrap();
    zip.write_all(
        br#"<?xml version="1.0" encoding="UTF-8"?>
<w:ftr xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:tbl>
    <w:tr>
      <w:tc><w:p><w:r><w:t>Musterverein e.V.</w:t></w:r></w:p></w:tc>
      <w:tc><w:p><w:r><w:t>Tel.: +49 340 12345</w:t></w:r></w:p></w:tc>
      <w:tc><w:p><w:r><w:t>IBAN DE00 1234 5678</w:t></w:r></w:p></w:tc>
    </w:tr>
  </w:tbl>
</w:ftr>"#,
    )
    .unwrap();

    zip.start_file("word/media/logo.png", opts).unwrap();
    zip.write_all(TINY_PNG).unwrap();

    zip.start_file("word/media/legacy.emf", opts).unwrap();
    zip.write_all(b"EMF_DUMMY").unwrap();

    zip.finish().unwrap();
}

#[test]
fn letter_profile_crud_roundtrip() {
    let data_dir = make_temp_dir("sm018_profiles");

    // Fehlende Datei -> leere Liste
    assert!(load_letter_profiles(&data_dir).unwrap().is_empty());

    // Neu anlegen (ID wird automatisch erzeugt)
    let created = upsert_letter_profile(
        &data_dir,
        LetterProfile {
            id: String::new(),
            label: "Verein (Dessau-Roßlau)".to_string(),
            name: "Musterverein e.V.".to_string(),
            return_address: "Musterverein · Musterstr. 1 · 06844 Dessau-Roßlau".to_string(),
            sender_block: "Musterverein e.V.\nMusterstr. 1\n06844 Dessau-Roßlau".to_string(),
            phone: "+49 340 1234".to_string(),
            email: "info@verein.de".to_string(),
            bank: "IBAN DE12".to_string(),
            logo: String::new(),
            signature: String::new(),
            footer_columns: vec!["Spalte 1".to_string(), "Spalte 2".to_string()],
        },
    )
    .unwrap();
    assert_eq!(created.len(), 1);
    let first_id = created[0].id.clone();
    assert!(!first_id.is_empty());

    // Neu laden
    let reloaded = load_letter_profiles(&data_dir).unwrap();
    assert_eq!(reloaded[0].name, "Musterverein e.V.");
    assert_eq!(reloaded[0].footer_columns.len(), 2);

    // Duplizieren -> eindeutige ID
    let (dup, after_dup) = duplicate_letter_profile(&data_dir, &first_id).unwrap();
    assert_eq!(after_dup.len(), 2);
    assert_ne!(dup.id, first_id);
    assert!(dup.label.contains("Kopie"));

    // Ungültige ID ablehnen
    assert!(delete_letter_profile(&data_dir, "../evil").is_err());

    // Löschen
    let after_del = delete_letter_profile(&data_dir, &dup.id).unwrap();
    assert_eq!(after_del.len(), 1);

    let _ = fs::remove_dir_all(&data_dir);
}

#[test]
fn doc_header_escapes_multiline_letter_fields() {
    let mut extra = BTreeMap::new();
    extra.insert(
        "letter_to".to_string(),
        "Frau Dr. Erika Musterfrau\nArchivstraße 14\n06844 Dessau-Roßlau".to_string(),
    );
    extra.insert(
        "letter_subject".to_string(),
        "Betreff \"mit\" Backslash \\ Test".to_string(),
    );
    let cfg = DocHeaderConfig {
        preset: Some("brief_din5008".to_string()),
        extra,
        ..Default::default()
    };

    let line = format_sm_header(&cfg);
    assert!(!line.contains('\n'), "Header muss einzeilig bleiben");
    let parsed = parse_sm_header(&line).unwrap();
    assert_eq!(
        parsed.extra.get("letter_to").unwrap(),
        "Frau Dr. Erika Musterfrau\nArchivstraße 14\n06844 Dessau-Roßlau"
    );
    assert_eq!(
        parsed.extra.get("letter_subject").unwrap(),
        "Betreff \"mit\" Backslash \\ Test"
    );
}

#[test]
fn project_manifest_persists_letter_meta() {
    let dir = make_temp_dir("sm018_proj");
    let loaded =
        create_project_with_template(&dir, "Testbrief", "Max", "brief", Some("brief_din5008"))
            .unwrap();
    let meta = LetterMeta {
        profile_id: "privat".to_string(),
        recipient: "Empfänger\nStraße 1".to_string(),
        date: "29. Dezember 2026".to_string(),
        subject: "Antrag".to_string(),
        your_ref: "AZ 1".to_string(),
        our_ref: "SM 2".to_string(),
        attachments: "Beleg 1".to_string(),
        show_window_guide: true,
    };
    let updated = update_project_settings(
        &loaded.manifest_path,
        None,
        None,
        None,
        None,
        None,
        None,
        Some(meta.clone()),
    )
    .unwrap();
    assert_eq!(updated.manifest.letter.as_ref(), Some(&meta));

    let reloaded = load_project(&loaded.manifest_path).unwrap();
    assert_eq!(reloaded.manifest.letter.as_ref(), Some(&meta));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn word_letter_extractor_reads_dotx_and_generates_preset() {
    let root = make_temp_dir("sm018_word");
    let data_dir = root.join("data");
    let dotx_path = root.join("verein_vorlage.dotx");
    write_synthetic_dotx(&dotx_path);

    let info = extract_word_letter_template(&dotx_path, &data_dir, Some("Verein Dessau")).unwrap();
    assert_eq!(info.din5008_form, "B");
    assert!((info.margins_mm.left - 25.0).abs() < 0.5);
    assert!((info.margins_mm.top - 45.0).abs() < 0.5);
    assert_eq!(info.font_name.as_deref(), Some("Calibri"));
    assert!((info.font_size_pt - 10.5).abs() < 0.1);
    assert_eq!(info.media_files, vec!["logo.png".to_string()]);
    assert_eq!(info.footer_columns.len(), 3);
    assert!(info.warnings.iter().any(|w| w.contains(".emf")));

    assert!(PathBuf::from(&info.template_path).is_file());
    assert!(PathBuf::from(&info.preset_path).is_file());
    let tpl_src = fs::read_to_string(&info.template_path).unwrap();
    assert!(tpl_src.contains(&typst_str_literal("Stadtarchiv \"Dessau\" \\ Musterverein")));
    assert!(tpl_src.contains("/template_media/logo.png"));

    // Wird von load_all_presets gefunden & Template sicher aufgelöst
    let assets_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let presets = load_all_presets(&assets_dir, &data_dir).unwrap();
    let found = presets.iter().find(|p| p.id == info.preset_id).unwrap();
    let resolved = resolve_preset_template_path(found, &assets_dir, &data_dir).unwrap();
    assert!(resolved.ends_with("template.typ"));

    // List & Delete
    let list = list_word_letter_templates(&data_dir).unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].media_count, 1);

    delete_word_letter_template(&data_dir, &info.slug).unwrap();
    assert!(list_word_letter_templates(&data_dir).unwrap().is_empty());

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn word_letter_extractor_handles_minimal_docx_with_empty_header_footer() {
    let root = make_temp_dir("sm018_word_min");
    let data_dir = root.join("data");
    let docx_path = root.join("minimal.docx");

    let file = File::create(&docx_path).unwrap();
    let mut zip = ZipWriter::new(file);
    let opts = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    zip.start_file("word/document.xml", opts).unwrap();
    zip.write_all(
        br#"<?xml version="1.0" encoding="UTF-8"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:body>
    <w:sectPr>
      <w:pgMar w:top="1531" w:right="1134" w:bottom="1134" w:left="1417"/>
    </w:sectPr>
  </w:body>
</w:document>"#,
    )
    .unwrap();
    zip.finish().unwrap();

    let info = extract_word_letter_template(&docx_path, &data_dir, Some("Minimal")).unwrap();
    assert_eq!(info.din5008_form, "A");
    assert!(info.header_lines.is_empty());
    assert!(info.footer_columns.is_empty());

    let tpl_src = fs::read_to_string(&info.template_path).unwrap();
    assert!(tpl_src.contains("#let _tpl_header_lines = ().filter("));
    assert!(tpl_src.contains("#let _tpl_footer_cols = ().filter("));
    assert!(tpl_src.contains("if _letter_raw == none"));

    let _ = fs::remove_dir_all(&root);
}
