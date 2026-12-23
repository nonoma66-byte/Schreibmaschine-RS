use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::json;
use sm_core::{
    compile_inline, compile_staged, detect_csv_delimiter, import_csv, import_image,
    load_presets_from_dir, load_project, load_settings, load_theme_css, parse_csv, read_csv_full,
    read_csv_preview, read_manuscript, read_plugin_config, resolve_plugin_asset, save_settings,
    scan_plugins, scan_themes, serialize_csv, to_typst_root_relative, write_csv_full,
    write_manuscript, write_plugin_config, AppSettings, ChapterEntry, CliTypstCompiler,
    CompileRequest, ExportOverrides, StagedCompileRequest, TypstCompiler,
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
    let dark = themes.iter().find(|t| t.id == "nacht").unwrap();
    assert_eq!(dark.atmosphere.ruler_style.as_deref(), Some("steel"));
    assert_eq!(dark.atmosphere.ambience_preset.as_deref(), Some("clock_room"));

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
        },
    )
    .expect("Staging-PDF mit SVG kompilieren");

    let bytes = fs::read(&res.output_pdf).expect("PDF lesen");
    assert!(bytes.starts_with(b"%PDF-"), "Kein gültiger PDF-Header");
    assert!(bytes.len() > 1000, "PDF unerwartet klein: {}", bytes.len());
    let _ = fs::remove_file(out_pdf);
}
