use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use sm_core::{
    build_standalone_recipe_typst, export_theme_bundle, import_theme_bundle, load_search_store,
    parse_standalone_recipe_preview, push_search_history, read_standalone_recipe_file,
    save_search_store, save_standalone_recipe_file, save_user_theme, wcag_contrast_ratio,
    GhostwriterIndex, RecipeFormatOptions, RegexFavorite, SearchHistoryStore, ThemeStudioPayload,
};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn make_temp_dir(prefix: &str) -> PathBuf {
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("{prefix}_{}_{}", std::process::id(), n));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn ghostwriter_index_weights_sources_and_preserves_case() {
    let root = make_temp_dir("sm022_gw");
    let proj = root.join("proj");
    let data = root.join("data");
    fs::create_dir_all(proj.join("kapitel")).unwrap();
    fs::create_dir_all(proj.join("taxo")).unwrap();
    fs::create_dir_all(&data).unwrap();

    fs::write(
        proj.join("kapitel/01.typ"),
        "Die Bibliothekarin bewahrte die Handschrift sicher auf.\n",
    )
    .unwrap();
    fs::write(
        proj.join("taxo/personen.taxo"),
        "---\nid: drachenreiter\ntitel: Drachenreiterin\n---\n",
    )
    .unwrap();
    fs::write(proj.join("woerterbuch.txt"), "Schreibmaschinenmechanik\n").unwrap();

    let current = "Der Schattenriss der Bibliotheksleiter lag auf dem Parkett. Schattenriss. Schattenriss.";
    let idx = GhostwriterIndex::build(current, Some(&proj), Some(&data));

    // Min length guard
    assert_eq!(idx.suggest("Sch", 4), None);

    // Current chapter word wins with high weight
    let suf = idx.suggest("Schatt", 4).expect("should suggest Schattenriss");
    assert_eq!(suf, "enriss");

    // ALL-CAPS prefix preserves uppercase suffix
    let upper = idx.suggest("SCHATT", 4).expect("should suggest uppercase");
    assert_eq!(upper, "ENRISS");

    // Dictionary / vocabulary word available
    assert_eq!(
        idx.suggest("Schreibmasch", 4).as_deref(),
        Some("inenmechanik")
    );

    // Project chapter word available
    assert_eq!(idx.suggest("Handsch", 4).as_deref(), Some("rift"));

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn wcag_contrast_ratio_matches_reference_values() {
    let bw = wcag_contrast_ratio("#000000", "#ffffff").unwrap();
    assert!((bw - 21.0).abs() < 0.01);

    let same = wcag_contrast_ratio("#888888", "#888888").unwrap();
    assert!((same - 1.0).abs() < 0.01);

    let low = wcag_contrast_ratio("#777777", "#888888").unwrap();
    assert!(low < 4.5);

    assert!(wcag_contrast_ratio("not-a-color", "#ffffff").is_none());
}

#[test]
fn theme_studio_save_export_import_zip_and_json_plus_traversal_guard() {
    let root = make_temp_dir("sm022_theme");
    let data = root.join("data");
    let builtin_themes = root.join("builtin_themes");
    let user_themes = data.join("themes");
    fs::create_dir_all(&builtin_themes).unwrap();

    let payload = ThemeStudioPayload {
        id: "mein-nacht-test".to_string(),
        name: "Mein Nacht Test".to_string(),
        description: "Test-Theme aus Spec 022.".to_string(),
        mode: "dark".to_string(),
        tags: vec!["Dunkel".to_string(), "Test".to_string()],
        desk_color: "#111317".to_string(),
        paper_color: "#1c1f26".to_string(),
        text_color: "#ece6db".to_string(),
        accent_color: "#c99b5c".to_string(),
        material_bg: "#232730".to_string(),
        radius: 8,
        shadow: "soft".to_string(),
        backdrop_blur: 12,
        font_ui: "Segoe UI".to_string(),
        font_editor: "Courier Prime".to_string(),
        motion_duration: 160,
        indicator_style: "led".to_string(),
        sound_profile: Some("mechanisch_klassisch".to_string()),
        ambience_preset: Some("rain".to_string()),
        ruler_style: Some("steel".to_string()),
        splash_image: None,
    };

    let saved = save_user_theme(&data, &payload).unwrap();
    assert_eq!(saved.id, "mein-nacht-test");
    assert_eq!(saved.source, "user");
    assert!(user_themes.join("mein-nacht-test/theme.toml").is_file());
    assert!(user_themes.join("mein-nacht-test/style.css").is_file());

    // ZIP roundtrip into fresh data dir
    let zip_path = root.join("export.zip");
    export_theme_bundle(&builtin_themes, &user_themes, "mein-nacht-test", &zip_path).unwrap();
    let import_data_zip = root.join("import_zip");
    let imported_zip = import_theme_bundle(&zip_path, &import_data_zip).unwrap();
    assert_eq!(imported_zip.id, "mein-nacht-test");
    assert_eq!(imported_zip.name, "Mein Nacht Test");

    // JSON roundtrip into fresh data dir
    let json_path = root.join("export.json");
    export_theme_bundle(&builtin_themes, &user_themes, "mein-nacht-test", &json_path).unwrap();
    let import_data_json = root.join("import_json");
    let imported_json = import_theme_bundle(&json_path, &import_data_json).unwrap();
    assert_eq!(imported_json.id, "mein-nacht-test");
    assert!(import_data_json.join("themes/mein-nacht-test/style.css").is_file());

    // Zip-Slip traversal guard
    let evil_zip = root.join("evil.zip");
    {
        let file = fs::File::create(&evil_zip).unwrap();
        let mut zw = zip::ZipWriter::new(file);
        let opts = zip::write::SimpleFileOptions::default();
        zw.start_file("../escape.txt", opts).unwrap();
        zw.write_all(b"boom").unwrap();
        zw.finish().unwrap();
    }
    let import_evil = root.join("import_evil");
    assert!(import_theme_bundle(&evil_zip, &import_evil).is_err());
    assert!(!root.join("escape.txt").exists());

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn search_history_store_roundtrip_dedup_and_max_20() {
    let root = make_temp_dir("sm022_search");
    let mut store = SearchHistoryStore::default();
    for i in 1..=25 {
        push_search_history(&mut store, &format!("muster-{i}"), 20);
    }
    assert_eq!(store.history.len(), 20);
    assert_eq!(store.history[0], "muster-25");

    // Re-pushing moves to front without duplicate
    push_search_history(&mut store, "muster-10", 20);
    assert_eq!(store.history.len(), 20);
    assert_eq!(store.history[0], "muster-10");

    store.favorites.push(RegexFavorite {
        name: "Doppelte Leerzeichen".to_string(),
        pattern: "  +".to_string(),
        replacement: " ".to_string(),
        case_sensitive: false,
        use_regex: true,
    });

    save_search_store(&root, &store).unwrap();
    let loaded = load_search_store(&root).unwrap();
    assert_eq!(loaded, store);

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn standalone_cook_read_save_preview_and_typst_builder() {
    let root = make_temp_dir("sm022_cook");
    let cook_path = root.join("pfannkuchen.cook");
    let source = "---\ntitle: Schnelle Pfannkuchen\nservings: 2\nprep time: 5 min\ncook time: 10 min\n---\n\n@Mehl{150%g} mit @Milch{250%ml} in einer #Schüssel{} verrühren und ~{10%min} backen.\n";

    let saved = save_standalone_recipe_file(&cook_path, source).unwrap();
    assert_eq!(saved.recipe.title, "Schnelle Pfannkuchen");
    assert_eq!(saved.recipe.base_servings, Some(2));

    let raw = read_standalone_recipe_file(&cook_path).unwrap();
    assert!(raw.contains("@Mehl{150%g}"));

    let scaled = parse_standalone_recipe_preview(Some(&cook_path), None, Some(4)).unwrap();
    assert_eq!(scaled.recipe.servings, Some(4));

    let typst = build_standalone_recipe_typst(
        "rezept.json",
        &RecipeFormatOptions {
            portionen: Some(4),
            layout: "randspalte-rechts".to_string(),
            spalte: "38%".to_string(),
            akzent: "#b54708".to_string(),
            sw: true,
            bild_pos: "aus".to_string(),
            zeiten: Some(true),
            geschirr: Some(false),
            tags: Some(true),
            hervorhebung: Some(true),
        },
    );
    assert!(typst.contains("#rezept(\"rezept.json\""));
    assert!(typst.contains("portionen: 4"));
    assert!(typst.contains("layout: \"randspalte-rechts\""));
    assert!(typst.contains("spalte: 38%"));
    assert!(typst.contains("akzent: \"#b54708\""));
    assert!(typst.contains("sw: true"));
    assert!(typst.contains("bild_pos: \"aus\""));
    assert!(typst.contains("geschirr: false"));

    // Rejects non-.cook extension
    assert!(read_standalone_recipe_file(&root.join("notes.txt")).is_err());

    let _ = fs::remove_dir_all(&root);
}
