use std::fs;
use std::path::{Path, PathBuf};

use sm_core::{
    compile_inline, load_presets_from_dir, load_project, read_manuscript, to_typst_root_relative,
    write_manuscript, ChapterEntry, CliTypstCompiler, CompileRequest, ExportOverrides,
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
