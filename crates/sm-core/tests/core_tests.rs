use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::json;
use sm_core::{
    compile_inline, compile_staged, load_presets_from_dir, load_project, load_settings,
    load_theme_css, read_manuscript, read_plugin_config, resolve_plugin_asset, save_settings,
    scan_plugins, scan_themes, to_typst_root_relative, write_manuscript, write_plugin_config,
    AppSettings, ChapterEntry, CliTypstCompiler, CompileRequest, ExportOverrides,
    StagedCompileRequest, TypstCompiler,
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
