use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use sm_core::{
    add_book_block, create_project_with_template, load_presets_from_dir, prepare_book_export,
    prepare_chapter_preview, update_book_block, BookBlock, ExportOverrides, ResourceResolver,
};
use sm_typst::{EmbeddedTypstCompiler, StagedPreviewRequest};

/// Gültiges, minimales 1×1-PNG (weißes Pixel) — 100 % offline & selbsttragend.
const MIN_PNG_1X1: &[u8] = &[
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44,
    0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00, 0x00, 0x90,
    0x77, 0x53, 0xDE, 0x00, 0x00, 0x00, 0x0C, 0x49, 0x44, 0x41, 0x54, 0x08, 0xD7, 0x63, 0xF8,
    0xCF, 0xC0, 0x00, 0x00, 0x03, 0x01, 0x01, 0x00, 0x18, 0xDD, 0x8D, 0xB0, 0x00, 0x00, 0x00,
    0x00, 0x49, 0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
];

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

fn temp_dir(name: &str) -> PathBuf {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!("sm_spec016_{name}_{stamp}"))
}

fn write_sample_assets(dir: &PathBuf) {
    fs::create_dir_all(dir.join("bilder")).unwrap();
    fs::create_dir_all(dir.join("daten")).unwrap();
    fs::write(dir.join("bilder/foto.png"), MIN_PNG_1X1).unwrap();
    fs::write(dir.join("daten/werte.csv"), "Jahr;Wert\n2025;10\n2026;24\n").unwrap();
}

#[test]
fn vollbild_vakat_consecutive_and_overlay_styles_render_cleanly() {
    let root = workspace_root();
    let dir = temp_dir("vollbild");
    let _ = fs::remove_dir_all(&dir);
    write_sample_assets(&dir);

    let presets = load_presets_from_dir(&root.join("assets/presets")).unwrap();
    let a5 = presets.iter().find(|p| p.id == "taschenbuch").unwrap();
    let cfg = a5.to_effective_config(&ExportOverrides {
        two_sided: Some(true),
        bleed_mm: Some(3.0),
        ..Default::default()
    });

    let src = r#"= Auftakt

Erster kurzer Absatz vor dem Vollbild.

#vollbild(
  "bilder/foto.png",
  seite: "rechts",
  danach: "vakat",
  box_position: "unten-links",
  box_stil: "hell",
)[
  == Erstes Vollbild
  Mit sicherer Textbox.
]

#vollbild(
  "bilder/foto.png",
  seite: "auto",
  danach: "auto",
  box_position: "mitte",
  box_stil: "dunkel",
)[
  == Zweites Vollbild
]

#vollbild(
  "bilder/foto.png",
  seite: "auto",
  danach: "auto",
  box_position: "unten-band",
  box_stil: "rahmen",
)[
  Unteres Band mit Rahmen.
]

#vakat

#vollbild("bilder/foto.png", hoehe: 45%, position: "oben")[
  Halbseitiges Titelbild.
]

Fließtext unterhalb des halbseitigen Vollbildes.
"#;

    let compiler = EmbeddedTypstCompiler::new();
    let res = compiler
        .render_staged_preview(&StagedPreviewRequest {
            template_path: root.join("assets/templates/universal.typ"),
            source_root: Some(dir.clone()),
            chapters: vec![("manuscript.typ".to_string(), src.to_string())],
            generated_assets: HashMap::new(),
            config_json: serde_json::to_string(&cfg).unwrap(),
            book_plan_json: None,
            cursor_ratio: Some(0.5),
        })
        .expect("Vollbild-Vorschau kompilieren");

    assert!(
        res.warnings.iter().all(|w| !w.contains("converge")),
        "Typst-Konvergenzwarnung aufgetreten: {:?}",
        res.warnings
    );
    assert!(!res.from_cache);
    assert!(res.total_pages >= 7, "Erwartet mindestens 7 Seiten, erhalten {}", res.total_pages);
    assert!(res.pages.iter().all(|p| p.svg.contains("<svg")));

    // Prüfen, dass nach dem ersten Vollbild (rechts, danach: "vakat") direkt eine Vakat-Rückseite folgt
    let first_full_idx = res
        .pages
        .iter()
        .position(|p| p.has_fullscreen)
        .expect("Mindestens ein Vollbild erwartet");
    assert_eq!(res.pages[first_full_idx].page_number % 2, 1, "erstes Vollbild sollte rechts (ungerade) liegen");
    assert!(
        res.pages[first_full_idx + 1].is_vakat,
        "Rückseite nach danach: \"vakat\" muss is_vakat=true sein"
    );

    // Zwei direkt aufeinanderfolgende Vollbilder (danach: "auto") ohne Vakat dazwischen
    let second_full_idx = first_full_idx + 2;
    assert!(res.pages[second_full_idx].has_fullscreen, "zweites Vollbild erwartet");
    assert!(res.pages[second_full_idx + 1].has_fullscreen, "drittes Vollbild direkt danach erwartet");
    assert!(!res.pages[second_full_idx].is_vakat);

    // LRU-Cache-Treffer prüfen (inkl. neu berechnetem initial_page)
    let hit = compiler
        .render_staged_preview(&StagedPreviewRequest {
            template_path: root.join("assets/templates/universal.typ"),
            source_root: Some(dir.clone()),
            chapters: vec![("manuscript.typ".to_string(), src.to_string())],
            generated_assets: HashMap::new(),
            config_json: serde_json::to_string(&cfg).unwrap(),
            book_plan_json: None,
            cursor_ratio: Some(1.0),
        })
        .expect("Cache-Treffer");
    assert!(hit.from_cache);
    assert_eq!(hit.initial_page, hit.total_pages);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn ausbruch_left_chapter_start_and_two_columns_work_without_warnings() {
    let root = workspace_root();
    let dir = temp_dir("layout_cols");
    let _ = fs::remove_dir_all(&dir);
    write_sample_assets(&dir);

    let presets = load_presets_from_dir(&root.join("assets/presets")).unwrap();
    let a4 = presets.iter().find(|p| p.id == "artikel_a4").unwrap();
    let cfg = a4.to_effective_config(&ExportOverrides {
        two_sided: Some(true),
        chapter_start: Some("left".to_string()),
        columns: Some(2),
        column_gutter: Some("6mm".to_string()),
        proof_mode: Some("proof".to_string()),
        ..Default::default()
    });

    let src = r#"= Erstes Kapitel

Langer Text im Zweispaltensatz. #ins(notiz: "ergänzt")[Korrekturmarkierung sichtbar.]

#bild("bilder/foto.png", ausbruch: "aussen", unterschrift: [Außenrand-Ausbruch])

#bild("bilder/foto.png", ausbruch: "rand", hoehe: 4cm, spalten: "alle", unterschrift: [Volle Breite])

#csv-tabelle("daten/werte.csv", titel: [Jahreswerte], spalten: "alle")

#umfluss("bilder/foto.png", seite: "links", breite: 40%, text: [Fallback in 2 Spalten])[
Text im Umfluss-Fallback innerhalb des Zweispaltensatzes.
]

#zweispaltig(abstand: 5mm, linie: true)[
Linke Teilspalte.

#spaltenumbruch

Rechte Teilspalte.
]

= Zweites Kapitel

Startet auf einer geraden (linken) Seite.
"#;

    let compiler = EmbeddedTypstCompiler::new();
    let res = compiler
        .render_staged_preview(&StagedPreviewRequest {
            template_path: root.join("assets/templates/universal.typ"),
            source_root: Some(dir.clone()),
            chapters: vec![("manuscript.typ".to_string(), src.to_string())],
            generated_assets: HashMap::new(),
            config_json: serde_json::to_string(&cfg).unwrap(),
            book_plan_json: None,
            cursor_ratio: Some(0.0),
        })
        .expect("Zweispaltigkeit & Ausbruch kompilieren");

    assert!(
        res.warnings.iter().all(|w| !w.contains("converge")),
        "Konvergenzwarnung aufgetreten: {:?}",
        res.warnings
    );
    let chapter_starts: Vec<_> = res
        .pages
        .iter()
        .filter(|p| p.chapter_start.is_some())
        .map(|p| (p.page_number, p.chapter_start.clone().unwrap()))
        .collect();
    assert!(!chapter_starts.is_empty(), "Mindestens ein Kapitelstart-Marker erwartet");
    assert!(
        chapter_starts.iter().all(|(_, side)| side == "left"),
        "Alle Kapitel sollten links (gerade) starten, erhalten: {chapter_starts:?}"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn book_blueprint_preview_tracks_chapter_files_vakat_and_per_block_columns() {
    let root = workspace_root();
    let dir = temp_dir("book_preview");
    let _ = fs::remove_dir_all(&dir);

    let mut project = create_project_with_template(
        &dir,
        "Leuchttisch-Testbuch",
        "Anna Autor",
        "sachbuch",
        Some("sachbuch"),
    )
    .expect("Projekt anlegen");
    write_sample_assets(&dir);

    // Vakat-Baustein nach erstem Kapitel hinzufügen & zweites Kapitel zweispaltig + break = "left"
    let first_ch_idx = project
        .manifest
        .book
        .iter()
        .position(|b| b.block_type == "chapter")
        .unwrap();
    let mut ch1 = project.manifest.book[first_ch_idx].clone();
    ch1.columns = Some(2);
    ch1.column_gutter = Some("5mm".to_string());
    ch1.page_break = "left".to_string();
    project = update_book_block(&project.manifest_path, first_ch_idx, ch1).unwrap();

    let mut vk = BookBlock::simple("vakat");
    project = add_book_block(&project.manifest_path, vk.clone(), Some(first_ch_idx + 1)).unwrap();
    vk.block_type = "vakat".to_string();

    let ch1_rel = project.manifest.book[first_ch_idx].file.clone().unwrap();
    fs::write(
        dir.join(&ch1_rel),
        "= Vorwort\n\nInhalt im zweispaltigen Buchbaustein.\n",
    )
    .unwrap();

    let resolver = ResourceResolver::new(Some(dir.clone()), dir.clone(), root.join("assets"));
    let prepared = prepare_book_export(&project, &resolver, &HashMap::new(), "de")
        .expect("prepare_book_export");

    let presets = load_presets_from_dir(&root.join("assets/presets")).unwrap();
    let sachbuch = presets.iter().find(|p| p.id == "sachbuch").unwrap();
    let cfg = sachbuch.to_effective_config(&ExportOverrides {
        two_sided: Some(true),
        title: Some(project.manifest.project.title.clone()),
        ..Default::default()
    });

    let compiler = EmbeddedTypstCompiler::new();
    let res = compiler
        .render_staged_preview(&StagedPreviewRequest {
            template_path: root.join("assets/templates/universal.typ"),
            source_root: Some(dir.clone()),
            chapters: prepared.staged_files,
            generated_assets: prepared.extra_assets,
            config_json: serde_json::to_string(&cfg).unwrap(),
            book_plan_json: Some(prepared.book_plan_json),
            cursor_ratio: None,
        })
        .expect("Gesamtbuch-Vorschau kompilieren");

    assert!(
        res.warnings.iter().all(|w| !w.contains("converge")),
        "Konvergenzwarnung im Gesamtbuch: {:?}",
        res.warnings
    );
    assert!(
        res.pages.iter().any(|p| p.is_vakat),
        "Mindestens eine Vakatseite erwartet"
    );
    let ch1_page = res
        .pages
        .iter()
        .find(|p| p.chapter_file.as_deref() == Some(ch1_rel.as_str()))
        .expect("Kapitel-Dateizuordnung für Doppelklick-Sprung erwartet");
    assert_eq!(ch1_page.chapter_start.as_deref(), Some("left"));

    // Schnelle Einzelkapitel-Vorschau über prepare_chapter_preview
    let single_prep = prepare_chapter_preview(
        &project,
        &resolver,
        &ch1_rel,
        "= Vorwort\n\nLive bearbeiteter Text.",
        "de",
    )
    .expect("prepare_chapter_preview");
    let single_res = compiler
        .render_staged_preview(&StagedPreviewRequest {
            template_path: root.join("assets/templates/universal.typ"),
            source_root: Some(dir.clone()),
            chapters: single_prep.staged_files,
            generated_assets: single_prep.extra_assets,
            config_json: serde_json::to_string(&cfg).unwrap(),
            book_plan_json: Some(single_prep.book_plan_json),
            cursor_ratio: Some(0.0),
        })
        .expect("Einzelkapitel-Vorschau");
    assert!(single_res.total_pages >= 1);
    assert!(single_res.pages[0].svg.contains("<svg"));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn bleed_and_crop_marks_compile_without_convergence_warnings() {
    let root = workspace_root();
    let presets = load_presets_from_dir(&root.join("assets/presets")).unwrap();
    let a5 = presets.iter().find(|p| p.id == "taschenbuch").unwrap();
    let cfg = a5.to_effective_config(&ExportOverrides {
        bleed_mm: Some(3.0),
        crop_marks: Some(true),
        pure_black_text: Some(true),
        ..Default::default()
    });
    let compiler = EmbeddedTypstCompiler::new();
    let res = compiler
        .render_staged_preview(&StagedPreviewRequest {
            template_path: root.join("assets/templates/universal.typ"),
            source_root: None,
            chapters: vec![("manuscript.typ".to_string(), "= Drucktest\n\nText mit 3 mm Beschnitt und Schnittmarken.\n".to_string())],
            generated_assets: HashMap::new(),
            config_json: serde_json::to_string(&cfg).unwrap(),
            book_plan_json: None,
            cursor_ratio: Some(0.0),
        })
        .expect("Beschnitt & Schnittmarken kompilieren");
    assert!(
        res.warnings.iter().all(|w| !w.contains("converge")),
        "Konvergenzwarnung bei Beschnitt/Schnittmarken: {:?}",
        res.warnings
    );
    // A5 (148×210 mm)? Taschenbuch ist 120×190 mm -> mit 3 mm Beschnitt je Seite = 126×196 mm
    let expected_w_pt = 126.0 * (72.0 / 25.4);
    let expected_h_pt = 196.0 * (72.0 / 25.4);
    assert!((res.pages[0].width_pt - expected_w_pt).abs() < 1.5, "width_pt={}", res.pages[0].width_pt);
    assert!((res.pages[0].height_pt - expected_h_pt).abs() < 1.5, "height_pt={}", res.pages[0].height_pt);
}
