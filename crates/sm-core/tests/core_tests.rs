use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::json;
use sm_core::{
    add_project_chapter, compile_inline, compile_staged, create_project, delete_note,
    detect_csv_delimiter, import_csv, import_image, list_notes, load_presets_from_dir,
    load_project, load_settings, load_theme_css, move_project_chapter, parse_csv,
    push_recent_item, read_csv_full, read_csv_preview, read_manuscript, read_note,
    read_plugin_config, remove_project_chapter, rename_note, rename_project_chapter,
    resolve_plugin_asset, save_settings, scan_plugins, scan_themes, serialize_csv,
    to_typst_root_relative, write_csv_full, write_manuscript, write_note, write_plugin_config,
    lex_prosa_typst, prose_spans, AppSettings, ChapterEntry, CliTypstCompiler, CompileRequest,
    ExportOverrides, RecentEntry, ResourceLayer, ResourceResolver, SpanKind, StagedCompileRequest,
    TypstCompiler,
};

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .canonicalize()
        .expect("Workspace-Root auflösbar")
}

fn temp_path(name: &str) -> PathBuf {
    let pid = std::process::id();
    std::env::temp_dir().join(format!("sm_core_test_{pid}_{name}"))
}

#[test]
fn loads_builtin_presets() {
    let root = workspace_root();
    let presets = load_presets_from_dir(&root.join("assets/presets")).expect("Presets laden");
    let ids: Vec<&str> = presets.iter().map(|p| p.id.as_str()).collect();
    assert!(ids.contains(&"taschenbuch"), "taschenbuch.toml fehlt");
    assert!(ids.contains(&"artikel_a4"), "artikel_a4.toml fehlt");

    let tb = presets.iter().find(|p| p.id == "taschenbuch").unwrap();
    assert!(tb.page.two_sided);
    assert_eq!(tb.page.width_mm, Some(120.0));
    assert_eq!(tb.page.height_mm, Some(190.0));
    assert_eq!(tb.structure.chapter_start, "right");

    let a4 = presets.iter().find(|p| p.id == "artikel_a4").unwrap();
    assert!(!a4.page.two_sided);
    assert_eq!(a4.page.paper, "a4");
}

#[test]
fn loads_project_and_blocks_traversal() {
    let root = workspace_root();
    let project =
        load_project(&root.join("examples/beispielprojekt")).expect("Beispielprojekt laden");
    assert_eq!(project.manifest.project.title, "Notizen aus der Werkstatt");
    assert_eq!(project.manifest.chapters.len(), 2);

    let ch1 = project
        .resolve_chapter(&project.manifest.chapters[0])
        .expect("Kapitel 1 auflösen");
    assert!(ch1.exists());

    let malicious = ChapterEntry {
        title: "Escape".to_string(),
        file: "../../GEMINI.md".to_string(),
    };
    assert!(
        project.resolve_chapter(&malicious).is_err(),
        "Path traversal muss abgewiesen werden"
    );
}

#[test]
fn manuscript_utf8_roundtrip_and_bom_strip() {
    let path = temp_path("roundtrip.typ");
    let text = "= Überschrift\n\nGröße, Äpfel, Übung und *fetter* Text.\n";
    write_manuscript(&path, text).expect("Schreiben");
    assert_eq!(read_manuscript(&path).expect("Lesen"), text);

    let bom_content = format!("\u{feff}{text}");
    fs::write(&path, bom_content.as_bytes()).expect("BOM schreiben");
    assert_eq!(read_manuscript(&path).expect("BOM strippen"), text);

    let _ = fs::remove_file(path);
}

#[test]
fn compiles_beispiel_with_taschenbuch_preset() {
    let root = workspace_root();
    let presets = load_presets_from_dir(&root.join("assets/presets")).unwrap();
    let tb = presets.iter().find(|p| p.id == "taschenbuch").unwrap();
    let cfg = tb.to_effective_config(&ExportOverrides {
        title: Some("Die Kunst des ruhigen Schreibens".to_string()),
        author: Some("Max Mustermann".to_string()),
        ..Default::default()
    });
    let config_json = serde_json::to_string(&cfg).unwrap();

    let examples_dir = root.join("examples");
    let manuscript = to_typst_root_relative(&examples_dir, &examples_dir.join("beispiel.typ"))
        .expect("root-relative");
    let out_pdf = temp_path("taschenbuch.tmp.pdf");
    let _ = fs::remove_file(&out_pdf);

    let compiler = CliTypstCompiler::default();
    let res = compiler
        .compile(&CompileRequest {
            template_path: root.join("assets/templates/universal.typ"),
            root_dir: examples_dir,
            chapters: vec![manuscript],
            config_json,
            output_pdf: out_pdf.clone(),
            book_plan_json: None,
        })
        .expect("Taschenbuch-PDF kompilieren");

    let bytes = fs::read(&res.output_pdf).expect("PDF lesen");
    assert!(bytes.starts_with(b"%PDF-"), "Kein gültiger PDF-Header");
    assert!(bytes.len() > 1000, "PDF unerwartet klein: {}", bytes.len());
    let _ = fs::remove_file(out_pdf);
}

#[test]
fn compiles_beispielprojekt_with_artikel_a4_preset() {
    let root = workspace_root();
    let presets = load_presets_from_dir(&root.join("assets/presets")).unwrap();
    let a4 = presets.iter().find(|p| p.id == "artikel_a4").unwrap();
    let project = load_project(&root.join("examples/beispielprojekt")).unwrap();

    let chapters: Vec<String> = project
        .manifest
        .chapters
        .iter()
        .map(|ch| {
            let abs = project.resolve_chapter(ch).unwrap();
            to_typst_root_relative(&project.root_dir, &abs).unwrap()
        })
        .collect();

    let cfg = a4.to_effective_config(&ExportOverrides {
        title: Some(project.manifest.project.title.clone()),
        author: Some(project.manifest.project.author.clone()),
        ..Default::default()
    });
    let config_json = serde_json::to_string(&cfg).unwrap();

    let out_pdf = temp_path("artikel_a4.tmp.pdf");
    let _ = fs::remove_file(&out_pdf);

    let compiler = CliTypstCompiler::default();
    let res = compiler
        .compile(&CompileRequest {
            template_path: root.join("assets/templates/universal.typ"),
            root_dir: project.root_dir,
            chapters,
            config_json,
            output_pdf: out_pdf.clone(),
            book_plan_json: None,
        })
        .expect("Artikel-A4-PDF kompilieren");

    let bytes = fs::read(&res.output_pdf).expect("PDF lesen");
    assert!(bytes.starts_with(b"%PDF-"), "Kein gültiger PDF-Header");
    assert!(bytes.len() > 1000, "PDF unerwartet klein: {}", bytes.len());
    let _ = fs::remove_file(out_pdf);
}

#[test]
fn compiles_inline_buffer() {
    let root = workspace_root();
    let presets = load_presets_from_dir(&root.join("assets/presets")).unwrap();
    let a4 = presets.iter().find(|p| p.id == "artikel_a4").unwrap();
    let cfg = a4.to_effective_config(&ExportOverrides::default());
    let config_json = serde_json::to_string(&cfg).unwrap();

    let out_pdf = temp_path("inline.tmp.pdf");
    let _ = fs::remove_file(&out_pdf);

    let compiler = CliTypstCompiler::default();
    let res = compile_inline(
        &compiler,
        &root.join("assets/templates/universal.typ"),
        "= Hallo Welt\n\nEin *kurzer* Test mit _Prosa-Typst_.\n",
        config_json,
        out_pdf.clone(),
    )
    .expect("Inline-PDF kompilieren");

    let bytes = fs::read(&res.output_pdf).expect("PDF lesen");
    assert!(bytes.starts_with(b"%PDF-"), "Kein gültiger PDF-Header");
    assert!(bytes.len() > 1000, "PDF unerwartet klein: {}", bytes.len());
    let _ = fs::remove_file(out_pdf);
}

#[test]
fn imports_images_with_collision_names_and_reuses_existing() {
    let dir = temp_path("media_import");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();

    let src_dir = dir.join("inbox");
    fs::create_dir_all(&src_dir).unwrap();
    let img_src = src_dir.join("Mein Foto.svg");
    fs::write(&img_src, "<svg xmlns=\"http://www.w3.org/2000/svg\"></svg>").unwrap();
    let bad_src = src_dir.join("notiz.exe");
    fs::write(&bad_src, "nope").unwrap();

    let proj_dir = dir.join("proj");
    fs::create_dir_all(&proj_dir).unwrap();

    let rel1 = import_image(&img_src, &proj_dir).expect("Erster Import");
    assert_eq!(rel1, "bilder/mein_foto.svg");

    let rel2 = import_image(&img_src, &proj_dir).expect("Zweiter Import (Kollision)");
    assert_eq!(rel2, "bilder/mein_foto_2.svg");

    // Bereits im bilder/-Ordner -> kein Duplikat
    let existing = proj_dir.join(&rel1);
    let rel3 = import_image(&existing, &proj_dir).expect("Wiederverwendung");
    assert_eq!(rel3, rel1);

    assert!(import_image(&bad_src, &proj_dir).is_err());
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn csv_delimiter_parse_import_and_write_roundtrip() {
    assert_eq!(detect_csv_delimiter("A;B;C\n1;2;3\n"), ';');
    assert_eq!(detect_csv_delimiter("A,B,C\n1,2,3\n"), ',');
    assert_eq!(detect_csv_delimiter("A\tB\tC\n1\t2\t3\n"), '\t');

    let raw = "Name;Notiz\n\"Müller, Eva\";\"Mit ; und \"\"Zitat\"\"\"\n";
    let parsed = parse_csv(raw, ';');
    assert_eq!(parsed.len(), 2);
    assert_eq!(parsed[1][0], "Müller, Eva");
    assert_eq!(parsed[1][1], "Mit ; und \"Zitat\"");
    assert_eq!(parse_csv(&serialize_csv(&parsed, ';'), ';'), parsed);

    let dir = temp_path("csv_import");
    let _ = fs::remove_dir_all(&dir);
    let proj_dir = dir.join("proj");
    let src_dir = dir.join("src");
    fs::create_dir_all(&proj_dir).unwrap();
    fs::create_dir_all(&src_dir).unwrap();

    let csv_src = src_dir.join("Daten.csv");
    fs::write(&csv_src, "Spalte A;Spalte B\n1;2\n3;4\n5;6\n7;8\n9;10\n").unwrap();

    let preview = import_csv(&csv_src, &proj_dir).expect("CSV importieren");
    assert_eq!(preview.rel_path, "daten/daten.csv");
    assert_eq!(preview.delimiter, ";");
    assert_eq!(preview.total_rows, 6);
    assert_eq!(preview.rows.len(), 5);

    let full = read_csv_full(&proj_dir, &preview.rel_path).expect("CSV voll lesen");
    assert_eq!(full.rows.len(), 6);

    let mut edited = full.rows;
    edited.push(vec!["11".to_string(), "12".to_string()]);
    write_csv_full(&proj_dir, &preview.rel_path, &edited, ';').expect("CSV schreiben");
    let p2 = read_csv_preview(&proj_dir, &preview.rel_path, 10).expect("Preview nach Edit");
    assert_eq!(p2.total_rows, 7);

    assert!(read_csv_full(&proj_dir, "../../GEMINI.md").is_err());
    assert!(write_csv_full(&proj_dir, "../escape.csv", &edited, ';').is_err());
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn compiles_beispiel_karten_direct_and_staged_with_source_root() {
    let root = workspace_root();
    let presets = load_presets_from_dir(&root.join("assets/presets")).unwrap();
    let a4 = presets.iter().find(|p| p.id == "artikel_a4").unwrap();
    let cfg = a4.to_effective_config(&ExportOverrides {
        title: Some("Interaktive Karten Test".to_string()),
        ..Default::default()
    });
    let config_json = serde_json::to_string(&cfg).unwrap();

    let karten_dir = root.join("examples/beispiel_karten");
    let karten_file = karten_dir.join("beispiel_karten.typ");
    let template = root.join("assets/templates/universal.typ");
    let compiler = CliTypstCompiler::default();

    // 1. Direkter Export
    let out_direct = temp_path("karten_direct.tmp.pdf");
    let _ = fs::remove_file(&out_direct);
    let rel = to_typst_root_relative(&karten_dir, &karten_file).unwrap();
    let res1 = compiler
        .compile(&CompileRequest {
            template_path: template.clone(),
            root_dir: karten_dir.clone(),
            chapters: vec![rel],
            config_json: config_json.clone(),
            output_pdf: out_direct.clone(),
            book_plan_json: None,
        })
        .expect("Direkter Karten-Export");
    let bytes1 = fs::read(&res1.output_pdf).unwrap();
    assert!(bytes1.starts_with(b"%PDF-"));
    assert!(bytes1.len() > 2000);
    let _ = fs::remove_file(out_direct);

    // 2. Staging-Export mit source_root (`bilder/` & `daten/` werden temporär gespiegelt)
    let out_staged = temp_path("karten_staged.tmp.pdf");
    let _ = fs::remove_file(&out_staged);
    let content = read_manuscript(&karten_file).unwrap();
    let res2 = compile_staged(
        &compiler,
        &StagedCompileRequest {
            template_path: template,
            source_root: Some(karten_dir),
            chapters: vec![("manuscript.typ".to_string(), content)],
            generated_assets: HashMap::new(),
            config_json,
            output_pdf: out_staged.clone(),
            book_plan_json: None,
        },
    )
    .expect("Staging-Karten-Export mit source_root");
    let bytes2 = fs::read(&res2.output_pdf).unwrap();
    assert!(bytes2.starts_with(b"%PDF-"));
    assert!(bytes2.len() > 2000);
    let _ = fs::remove_file(out_staged);
}

#[test]
fn settings_and_plugin_config_roundtrip_and_id_guard() {
    let dir = temp_path("settings_dir");
    let _ = fs::remove_dir_all(&dir);

    let defaults = load_settings(&dir).expect("Default-Settings");
    assert_eq!(defaults.active_theme, "papier-hell");

    let mut states = BTreeMap::new();
    states.insert("mermaid".to_string(), false);
    let updated = AppSettings {
        active_theme: "nacht".to_string(),
        plugin_states: states,
        ..Default::default()
    };
    save_settings(&dir, &updated).expect("Settings speichern");
    let loaded = load_settings(&dir).expect("Settings laden");
    assert_eq!(loaded.active_theme, "nacht");
    assert_eq!(loaded.plugin_states.get("mermaid"), Some(&false));

    let cfg = json!({
        "ellipsis": true,
        "ignored_null": null,
        "note": "Hallo",
        "nested": { "flag": false, "empty": null }
    });
    write_plugin_config(&dir, "mikrotypografie", &cfg).expect("Plugin-Config schreiben");
    let read_back = read_plugin_config(&dir, "mikrotypografie").expect("Plugin-Config lesen");
    assert_eq!(read_back["ellipsis"], json!(true));
    assert_eq!(read_back["note"], json!("Hallo"));
    assert!(read_back.get("ignored_null").is_none());
    assert!(read_back["nested"].get("empty").is_none());

    assert!(read_plugin_config(&dir, "../evil").is_err());
    assert!(write_plugin_config(&dir, "bad/id", &json!({})).is_err());

    let _ = fs::remove_dir_all(dir);
}

#[test]
fn atmosphere_settings_and_theme_defaults_roundtrip() {
    let dir = temp_path("atmo_settings");
    let _ = fs::remove_dir_all(&dir);

    let mut settings = load_settings(&dir).expect("Default-Settings");
    assert!(settings.atmosphere.master_enabled);
    assert_eq!(settings.atmosphere.bell_column, 72);
    assert_eq!(settings.atmosphere.sound_profile, "mechanisch_klassisch");
    assert_eq!(settings.atmosphere.ambience_preset, "auto");

    settings.atmosphere.master_enabled = false;
    settings.atmosphere.volume = 0.42;
    settings.atmosphere.sound_profile = "steampunk".to_string();
    settings.atmosphere.ambience_preset = "fireplace".to_string();
    settings.atmosphere.bell_column = 76;
    settings.atmosphere.focus_mode = true;
    settings.atmosphere.typewriter_mode = true;
    save_settings(&dir, &settings).expect("Speichern");

    let reloaded = load_settings(&dir).expect("Neu laden");
    assert!(!reloaded.atmosphere.master_enabled);
    assert!((reloaded.atmosphere.volume - 0.42).abs() < 1e-4);
    assert_eq!(reloaded.atmosphere.sound_profile, "steampunk");
    assert_eq!(reloaded.atmosphere.ambience_preset, "fireplace");
    assert_eq!(reloaded.atmosphere.bell_column, 76);
    assert!(reloaded.atmosphere.focus_mode);
    assert!(reloaded.atmosphere.typewriter_mode);

    let root = workspace_root();
    let themes = scan_themes(&root.join("assets/themes"), &dir.join("themes")).unwrap();
    let light = themes.iter().find(|t| t.id == "papier-hell").unwrap();
    assert_eq!(light.atmosphere.ruler_style.as_deref(), Some("brass"));
    assert_eq!(light.atmosphere.ambience_preset.as_deref(), Some("soft_room"));
    assert_eq!(light.atmosphere.splash_image.as_deref(), Some("splash_buero.jpg"));
    let dark = themes.iter().find(|t| t.id == "nacht").unwrap();
    assert_eq!(dark.atmosphere.ruler_style.as_deref(), Some("steel"));
    assert_eq!(dark.atmosphere.ambience_preset.as_deref(), Some("clock_room"));
    assert_eq!(dark.atmosphere.splash_image.as_deref(), Some("splash_historiker.jpg"));

    let _ = fs::remove_dir_all(dir);
}

#[test]
fn scans_builtin_and_user_themes_with_override() {
    let root = workspace_root();
    let user_dir = temp_path("user_themes");
    let _ = fs::remove_dir_all(&user_dir);

    let custom_dir = user_dir.join("sepia");
    fs::create_dir_all(&custom_dir).unwrap();
    fs::write(
        custom_dir.join("theme.toml"),
        "id = \"sepia\"\nname = \"Sepia\"\nmode = \"light\"\n",
    )
    .unwrap();
    fs::write(custom_dir.join("style.css"), ":root { --paper-bg: #f4ecd8; }\n").unwrap();

    // User-Theme mit gleicher ID überschreibt Built-in
    let override_dir = user_dir.join("nacht");
    fs::create_dir_all(&override_dir).unwrap();
    fs::write(
        override_dir.join("theme.toml"),
        "id = \"nacht\"\nname = \"Nacht Custom\"\nmode = \"dark\"\n",
    )
    .unwrap();
    fs::write(override_dir.join("style.css"), ":root { --paper-bg: #101010; }\n").unwrap();

    let themes = scan_themes(&root.join("assets/themes"), &user_dir).expect("Themes scannen");
    let ids: Vec<&str> = themes.iter().map(|t| t.id.as_str()).collect();
    assert!(ids.contains(&"papier-hell"));
    assert!(ids.contains(&"nacht"));
    assert!(ids.contains(&"sepia"));

    let nacht = themes.iter().find(|t| t.id == "nacht").unwrap();
    assert_eq!(nacht.source, "user");
    assert_eq!(nacht.name, "Nacht Custom");
    let css = load_theme_css(&themes, "nacht").expect("CSS laden");
    assert!(css.contains("#101010"));

    let _ = fs::remove_dir_all(user_dir);
}

#[test]
fn scans_plugins_tolerates_broken_manifest_and_blocks_traversal() {
    let root = workspace_root();
    let user_dir = temp_path("user_plugins");
    let _ = fs::remove_dir_all(&user_dir);

    let broken = user_dir.join("kaputt");
    fs::create_dir_all(&broken).unwrap();
    fs::write(broken.join("plugin.toml"), "das ist = [kein gültiges toml").unwrap();

    let mut states = BTreeMap::new();
    states.insert("mermaid".to_string(), false);

    let plugins = scan_plugins(&root.join("assets/plugins"), &user_dir, &states)
        .expect("Plugins scannen");
    let mikro = plugins.iter().find(|p| p.id == "mikrotypografie").expect("Mikrotypografie");
    assert!(mikro.enabled);
    let mermaid = plugins.iter().find(|p| p.id == "mermaid").expect("Mermaid");
    assert!(!mermaid.enabled);

    let asset = resolve_plugin_asset(&plugins, "mermaid", "mermaid.min.js").expect("Mermaid-JS");
    assert!(asset.is_file());
    assert!(resolve_plugin_asset(&plugins, "mermaid", "../../GEMINI.md").is_err());

    let _ = fs::remove_dir_all(user_dir);
}

#[test]
fn compiles_staged_document_with_svg_asset() {
    let root = workspace_root();
    let presets = load_presets_from_dir(&root.join("assets/presets")).unwrap();
    let a4 = presets.iter().find(|p| p.id == "artikel_a4").unwrap();
    let cfg = a4.to_effective_config(&ExportOverrides::default());
    let config_json = serde_json::to_string(&cfg).unwrap();

    let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 240 80" width="240" height="80">
  <rect x="4" y="10" width="80" height="60" rx="6" fill="#f0ece3" stroke="#555" />
  <text x="44" y="45" text-anchor="middle" font-family="sans-serif" font-size="14" fill="#222">Idee</text>
  <line x1="84" y1="40" x2="152" y2="40" stroke="#555" stroke-width="2" />
  <rect x="156" y="10" width="80" height="60" rx="6" fill="#f0ece3" stroke="#555" />
  <text x="196" y="45" text-anchor="middle" font-family="sans-serif" font-size="14" fill="#222">PDF</text>
</svg>"##;

    let mut assets = HashMap::new();
    assets.insert("_sm_gen/mermaid_1.svg".to_string(), svg.as_bytes().to_vec());

    let out_pdf = temp_path("staged_svg.tmp.pdf");
    let _ = fs::remove_file(&out_pdf);

    let compiler = CliTypstCompiler::default();
    let res = compile_staged(
        &compiler,
        &StagedCompileRequest {
            template_path: root.join("assets/templates/universal.typ"),
            source_root: None,
            chapters: vec![(
                "manuscript.typ".to_string(),
                "= Diagramm-Test\n\nEin kurzes Vektorbild:\n\n#figure(image(\"/_sm_gen/mermaid_1.svg\", width: 80%))\n".to_string(),
            )],
            generated_assets: assets,
            config_json,
            output_pdf: out_pdf.clone(),
            book_plan_json: None,
        },
    )
    .expect("Staging-PDF mit SVG kompilieren");

    let bytes = fs::read(&res.output_pdf).expect("PDF lesen");
    assert!(bytes.starts_with(b"%PDF-"), "Kein gültiger PDF-Header");
    assert!(bytes.len() > 1000, "PDF unerwartet klein: {}", bytes.len());
    let _ = fs::remove_file(out_pdf);
}

#[test]
fn project_create_and_chapter_management_roundtrip() {
    let dir = temp_path("project_mgmt");
    let _ = fs::remove_dir_all(&dir);

    let created =
        create_project(&dir, "Mein Testroman", "Erika Autorin", Some("taschenbuch")).unwrap();
    assert_eq!(created.manifest.project.title, "Mein Testroman");
    assert_eq!(created.manifest.chapters.len(), 1);
    assert!(dir.join("bilder").is_dir());
    assert!(dir.join("daten").is_dir());
    assert!(dir.join("notizen").is_dir());
    assert!(dir.join("kapitel/01_kapitel.typ").is_file());

    // Doppelte Anlage muss verweigert werden
    assert!(create_project(&dir, "Nochmal", "", None).is_err());

    let (added, entry) = add_project_chapter(&created.manifest_path, "Die Überfahrt!").unwrap();
    assert_eq!(added.manifest.chapters.len(), 2);
    let second_abs = dir.join(&entry.file);
    assert!(second_abs.is_file());

    let renamed = rename_project_chapter(&created.manifest_path, 1, "Überfahrt bei Sturm").unwrap();
    assert_eq!(renamed.manifest.chapters[1].title, "Überfahrt bei Sturm");

    let moved = move_project_chapter(&created.manifest_path, 1, -1).unwrap();
    assert_eq!(moved.manifest.chapters[0].title, "Überfahrt bei Sturm");

    let removed = remove_project_chapter(&created.manifest_path, 0).unwrap();
    assert_eq!(removed.manifest.chapters.len(), 1);
    // Plaintext-First: Datei bleibt auf Disk erhalten!
    assert!(second_abs.is_file());

    let _ = fs::remove_dir_all(dir);
}

#[test]
fn notes_crud_and_traversal_guard() {
    let dir = temp_path("notes_dir");
    let _ = fs::remove_dir_all(&dir);

    assert!(list_notes(&dir).unwrap().is_empty());

    let n1 = write_note(&dir, "Ideen", "Erste Skizze").unwrap();
    assert_eq!(n1.name, "Ideen.txt");
    assert_eq!(read_note(&dir, "Ideen.txt").unwrap(), "Erste Skizze");

    let n2 = rename_note(&dir, "Ideen.txt", "Kapitelplan.md").unwrap();
    assert_eq!(n2.name, "Kapitelplan.md");
    assert_eq!(list_notes(&dir).unwrap().len(), 1);

    assert!(read_note(&dir, "../evil.txt").is_err());
    assert!(write_note(&dir, "sub/nope.txt", "x").is_err());
    assert!(write_note(&dir, "bad.exe", "x").is_err());

    delete_note(&dir, "Kapitelplan.md").unwrap();
    assert!(list_notes(&dir).unwrap().is_empty());

    let _ = fs::remove_dir_all(dir);
}

#[test]
fn editor_settings_and_recent_items_roundtrip() {
    let dir = temp_path("editor_settings");
    let _ = fs::remove_dir_all(&dir);

    let mut settings = load_settings(&dir).unwrap();
    assert!(!settings.editor.autosave_enabled);
    assert!(settings.editor.open_pdf_after_export);

    settings.editor.autosave_enabled = true;
    settings.editor.open_pdf_after_export = false;
    for i in 0..10 {
        push_recent_item(
            &mut settings.editor.recent_items,
            RecentEntry {
                kind: "file".to_string(),
                path: format!("C:/tmp/doc_{i}.typ"),
                label: format!("doc_{i}.typ"),
            },
            8,
        );
    }
    push_recent_item(
        &mut settings.editor.recent_items,
        RecentEntry {
            kind: "file".to_string(),
            path: "C:/tmp/doc_5.typ".to_string(),
            label: "doc_5.typ".to_string(),
        },
        8,
    );
    assert_eq!(settings.editor.recent_items.len(), 8);
    assert_eq!(settings.editor.recent_items[0].path, "C:/tmp/doc_5.typ");

    save_settings(&dir, &settings).unwrap();
    let reloaded = load_settings(&dir).unwrap();
    assert!(reloaded.editor.autosave_enabled);
    assert!(!reloaded.editor.open_pdf_after_export);
    assert_eq!(reloaded.editor.recent_items.len(), 8);
    assert_eq!(reloaded.editor.recent_items[0].label, "doc_5.typ");

    let _ = fs::remove_dir_all(dir);
}

#[test]
fn resource_resolver_three_layers_and_traversal_protection() {
    let base = temp_path("resolver");
    let _ = fs::remove_dir_all(&base);
    let project = base.join("project");
    let user = base.join("user");
    let assets = base.join("assets");

    for dir in [&project, &user, &assets] {
        fs::create_dir_all(dir.join("dicts")).unwrap();
    }
    fs::write(assets.join("dicts/a.txt"), "builtin-a").unwrap();
    fs::write(assets.join("dicts/b.txt"), "builtin-b").unwrap();
    fs::write(user.join("dicts/b.txt"), "user-b").unwrap();
    fs::write(assets.join("dicts/c.txt"), "builtin-c").unwrap();
    fs::write(user.join("dicts/c.txt"), "user-c").unwrap();
    fs::write(project.join("dicts/c.txt"), "project-c").unwrap();

    let resolver = ResourceResolver::new(Some(project), user, assets);

    let ra = resolver.resolve("dicts", "a.txt").unwrap().unwrap();
    assert_eq!(ra.layer, ResourceLayer::Builtin);
    assert_eq!(fs::read_to_string(ra.path).unwrap(), "builtin-a");

    let rb = resolver.resolve("dicts", "b.txt").unwrap().unwrap();
    assert_eq!(rb.layer, ResourceLayer::User);
    assert_eq!(fs::read_to_string(rb.path).unwrap(), "user-b");

    let rc = resolver.resolve("dicts", "c.txt").unwrap().unwrap();
    assert_eq!(rc.layer, ResourceLayer::Project);
    assert_eq!(fs::read_to_string(rc.path).unwrap(), "project-c");

    assert!(resolver.resolve("dicts", "missing.txt").unwrap().is_none());
    assert!(resolver.resolve("dicts", "../evil.txt").is_err());
    assert!(resolver.resolve("../bad", "a.txt").is_err());

    let dirs = resolver.list_dirs("dicts").unwrap();
    assert_eq!(dirs.len(), 3);
    assert_eq!(dirs[0].0, ResourceLayer::Project);
    assert_eq!(dirs[1].0, ResourceLayer::User);
    assert_eq!(dirs[2].0, ResourceLayer::Builtin);

    let _ = fs::remove_dir_all(base);
}

#[test]
fn prosa_lexer_covers_document_and_isolates_prose() {
    let src = concat!(
        "= Kapitel\n",
        "Hallo Welt // Kommentar\n",
        "/* außen /* innen */ noch kommentar */ Text\n",
        "#bild(\"bilder/test.jpg\", breite: 60%)\n",
        "#gesperrt[Gesperrter Text] und `raw` sowie $x + y$\n",
        "```typst\n#let a = 1\n```\n",
        "Ende mit \\#escape.\n"
    );

    let spans = lex_prosa_typst(src);
    assert!(!spans.is_empty());
    assert_eq!(spans.first().unwrap().start, 0);
    assert_eq!(spans.last().unwrap().end, src.len());
    for pair in spans.windows(2) {
        assert_eq!(pair[0].end, pair[1].start, "Lücke oder Überlappung im Lexer");
    }

    let prose: String = prose_spans(src)
        .into_iter()
        .map(|s| &src[s.start..s.end])
        .collect();

    assert!(prose.contains("Hallo Welt"));
    assert!(prose.contains("Gesperrter Text"));
    assert!(prose.contains("Ende mit \\#escape."));
    assert!(!prose.contains("Kommentar"));
    assert!(!prose.contains("innen"));
    assert!(!prose.contains("bilder/test.jpg"));
    assert!(!prose.contains("raw"));
    assert!(!prose.contains("x + y"));
    assert!(!prose.contains("#let a = 1"));
    assert!(!prose.contains("#gesperrt"));

    assert!(spans.iter().any(|s| s.kind == SpanKind::TypstString));
    assert!(spans.iter().any(|s| s.kind == SpanKind::BlockComment));
    assert!(spans.iter().any(|s| s.kind == SpanKind::RawBlock));
    assert!(spans.iter().any(|s| s.kind == SpanKind::MathInline));
}

#[test]
fn spec006_preset_caption_overrides_and_editor_settings_roundtrip() {
    let root = workspace_root();
    let presets = load_presets_from_dir(&root.join("assets/presets")).unwrap();
    let a4 = presets.iter().find(|p| p.id == "artikel_a4").unwrap();
    assert_eq!(a4.typography.caption_size, "small");
    assert!(a4.typography.caption_italic);

    let eff = a4.to_effective_config(&ExportOverrides {
        caption_size: Some("footnotesize".to_string()),
        caption_italic: Some(false),
        ..Default::default()
    });
    assert_eq!(eff.typography.caption_size, "footnotesize");
    assert!(!eff.typography.caption_italic);

    // Ungültiger Wert wird ignoriert
    let eff_bad = a4.to_effective_config(&ExportOverrides {
        caption_size: Some("invalid".to_string()),
        ..Default::default()
    });
    assert_eq!(eff_bad.typography.caption_size, "small");

    // Neue EditorSettings-Felder überleben TOML-Roundtrip & alte Dateien bleiben lesbar
    let dir = temp_path("spec006_settings");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("settings.toml"),
        "active_theme = \"papier-hell\"\n[editor]\nautosave_enabled = true\n",
    )
    .unwrap();
    let mut loaded = load_settings(&dir).unwrap();
    assert!(!loaded.editor.show_invisible_chars);
    assert_eq!(loaded.editor.nbsp_mode, "tilde");
    assert_eq!(loaded.editor.soft_hyphen_mode, "typst");

    loaded.editor.show_invisible_chars = true;
    loaded.editor.nbsp_mode = "unicode".to_string();
    loaded.editor.soft_hyphen_mode = "unicode".to_string();
    save_settings(&dir, &loaded).unwrap();

    let reloaded = load_settings(&dir).unwrap();
    assert!(reloaded.editor.show_invisible_chars);
    assert_eq!(reloaded.editor.nbsp_mode, "unicode");
    assert_eq!(reloaded.editor.soft_hyphen_mode, "unicode");

    let _ = fs::remove_dir_all(dir);
}

#[test]
fn discovers_builtin_glyphen_plugin() {
    let root = workspace_root();
    let temp_user = temp_path("glyphen_user_plugins");
    let _ = fs::remove_dir_all(&temp_user);
    fs::create_dir_all(&temp_user).unwrap();

    let plugins = scan_plugins(
        &root.join("assets/plugins"),
        &temp_user,
        &BTreeMap::new(),
    )
    .unwrap();
    let glyphen = plugins.iter().find(|p| p.id == "glyphen");
    assert!(glyphen.is_some(), "Built-in-Plugin 'glyphen' fehlt");
    assert!(glyphen.unwrap().enabled);

    let _ = fs::remove_dir_all(temp_user);
}

// =============================================================================
// Spec 013: Buch-Bauplan, Autorenverzeichnis, trennung.txt & hayagriva-CSL
// =============================================================================

#[test]
fn legacy_chapters_manifest_loads_as_book_blocks_and_saves_cleanly() {
    let dir = temp_path("spec013_legacy");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let manifest_path = dir.join("projekt.toml");
    fs::write(
        &manifest_path,
        r#"
[project]
title = "Altprojekt"
author = "Test"

[[chapters]]
title = "Eins"
file = "kapitel/01.typ"

[[chapters]]
title = "Zwei"
file = "kapitel/02.typ"
"#,
    )
    .unwrap();
    let loaded = load_project(&manifest_path).unwrap();
    assert_eq!(loaded.manifest.book.len(), 2);
    assert_eq!(loaded.manifest.book[0].block_type, "chapter");
    assert_eq!(loaded.manifest.book[0].title, "Eins");
    assert_eq!(loaded.manifest.chapters.len(), 2);

    let updated = sm_core::add_book_block(
        &manifest_path,
        sm_core::BookBlock::simple("autoren"),
        Some(0),
    )
    .unwrap();
    assert_eq!(updated.manifest.book.len(), 3);
    assert_eq!(updated.manifest.book[0].block_type, "autoren");
    assert_eq!(updated.manifest.chapters.len(), 2);

    let raw_saved = fs::read_to_string(&manifest_path).unwrap();
    assert!(raw_saved.contains("[[book]]"));
    assert!(!raw_saved.contains("[[chapters]]"));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn authors_index_sorts_german_umlauts_and_deduplicates() {
    let mut c1 = sm_core::BookBlock::chapter("Beitrag 1", "k1.typ");
    c1.authors = vec![
        sm_core::BookAuthor {
            name: "Dr. Anna Über".to_string(),
            ort: "Dessau".to_string(),
            sort: String::new(),
        },
        sm_core::BookAuthor {
            name: "Prof. Karl Äcker".to_string(),
            ort: "Halle".to_string(),
            sort: String::new(),
        },
    ];
    let mut c2 = sm_core::BookBlock::chapter("Beitrag 2", "k2.typ");
    c2.authors = vec![
        sm_core::BookAuthor {
            name: "Dr. Anna Über".to_string(),
            ort: "Leipzig".to_string(),
            sort: String::new(),
        },
        sm_core::BookAuthor {
            name: "Berta Braun".to_string(),
            ort: "Wittenberg".to_string(),
            sort: String::new(),
        },
    ];
    let mut excluded = sm_core::BookBlock::chapter("Deaktiviert", "k3.typ");
    excluded.include_in_export = false;
    excluded.authors = vec![sm_core::BookAuthor {
        name: "Unsichtbar".to_string(),
        ort: String::new(),
        sort: String::new(),
    }];

    let idx = sm_core::build_authors_index(&[c1, c2, excluded]);
    assert_eq!(idx.len(), 3);
    assert_eq!(idx[0].name, "Prof. Karl Äcker"); // acker
    assert_eq!(idx[1].name, "Berta Braun"); // braun
    assert_eq!(idx[2].name, "Dr. Anna Über"); // uber
    assert_eq!(idx[2].orte, vec!["Dessau", "Leipzig"]);
    assert_eq!(idx[2].anchors.len(), 2);
}

#[test]
fn hyphenation_exceptions_apply_only_to_prose_spans() {
    let dir = temp_path("spec013_trennung");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join(sm_core::HYPHENATION_FILE_NAME),
        "# Kommentar\nUr|in|stinkt\nDonau·dampf\n",
    )
    .unwrap();
    let ex = sm_core::load_hyphenation_exceptions(&dir).unwrap();
    let src = "Der Urinstinkt bleibt `Urinstinkt` // Urinstinkt\nund donaudampf.";
    let out = sm_core::apply_hyphenation_exceptions(src, &ex);
    assert!(out.contains("Der Ur-?in-?stinkt bleibt"));
    assert!(out.contains("`Urinstinkt`"));
    assert!(out.contains("// Urinstinkt"));
    assert!(out.contains("donau-?dampf."));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn hayagriva_chapter_bibliography_renders_cited_entries() {
    let dir = temp_path("spec013_hayagriva");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let bib_path = dir.join("literatur.bib");
    fs::write(
        &bib_path,
        r#"@book{mueller1819,
  author = {Müller, Wilhelm},
  title = {Gedichte aus den hinterlassenen Papieren},
  year = {1819},
  publisher = {Ackermann},
  address = {Dessau}
}
@article{unused2020,
  author = {Niemand, Otto},
  title = {Nicht zitiert},
  journal = {Archiv},
  year = {2020}
}
"#,
    )
    .unwrap();
    let lib = sm_core::load_bib_library(&bib_path).unwrap();
    let cited = sm_core::extract_cited_keys(
        "Siehe @mueller1819 und Abbildung @abb-1. Auch #footnote[Vgl. @mueller1819.].",
        &lib,
    );
    assert_eq!(cited, vec!["mueller1819"]);

    let resolver = ResourceResolver::new(Some(dir.clone()), dir.clone(), workspace_root().join("assets"));
    let (_csl_path, style, _label) =
        sm_core::resolve_csl_file_and_style(&resolver, Some(&dir), "chicago-author-date.csl")
            .unwrap();
    let typst_bib =
        sm_core::render_chapter_bibliography_typst(&lib, &cited, &style, "de", "Literatur")
            .expect("Typst-Literaturblock");
    assert!(typst_bib.contains("#_sm_chapter_bib("));
    assert!(typst_bib.contains("Müller"));
    assert!(typst_bib.contains("1819"));
    assert!(!typst_bib.contains("Niemand"));
    let _ = fs::remove_dir_all(&dir);
}
