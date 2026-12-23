use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use sm_core::{
    compile_staged, load_presets_from_dir, read_manuscript, to_typst_root_relative,
    CompileRequest, CoreError, ExportOverrides, StagedCompileRequest, TypstCompiler,
};
use sm_typst::EmbeddedTypstCompiler;

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .canonicalize()
        .expect("Workspace-Root auflösbar")
}

fn temp_path(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("sm_typst_test_{}_{name}", std::process::id()))
}

#[test]
fn compiles_all_four_presets_offline() {
    let root = workspace_root();
    let template = root.join("assets/templates/universal.typ");
    let presets = load_presets_from_dir(&root.join("assets/presets")).unwrap();
    let compiler = EmbeddedTypstCompiler::new();
    compiler.warmup();

    for id in [
        "taschenbuch",
        "artikel_a4",
        "manuskript_normseite",
        "brief_din5008",
    ] {
        let preset = presets
            .iter()
            .find(|p| p.id == id)
            .unwrap_or_else(|| panic!("Preset fehlt: {id}"));
        let cfg = preset.to_effective_config(&ExportOverrides {
            title: Some(format!("Test {id}")),
            author: Some("Autorin Beispiel".to_string()),
            ..Default::default()
        });
        let config_json = serde_json::to_string(&cfg).unwrap();
        let out_pdf = temp_path(&format!("{id}.pdf"));
        let _ = fs::remove_file(&out_pdf);

        let res = compile_staged(
            &compiler,
            &StagedCompileRequest {
                template_path: template.clone(),
                source_root: None,
                chapters: vec![(
                    "manuscript.typ".to_string(),
                    "= Erstes Kapitel\n\nEin ruhiger Absatz mit *Fettdruck*, _Kursivschrift_ und einer Fußnote.#footnote[Geprüft mit eingebettetem Typst.]\n".to_string(),
                )],
                generated_assets: HashMap::new(),
                config_json,
                output_pdf: out_pdf.clone(),
            },
        )
        .unwrap_or_else(|e| panic!("Preset '{id}' fehlgeschlagen: {e}"));

        let bytes = fs::read(&res.output_pdf).unwrap();
        assert!(bytes.starts_with(b"%PDF-"), "Kein gültiges PDF für {id}");
        assert!(bytes.len() > 2000, "PDF zu klein für {id}: {}", bytes.len());
        let _ = fs::remove_file(out_pdf);
    }
}

#[test]
fn compiles_beispiel_karten_direct_and_staged() {
    let root = workspace_root();
    let presets = load_presets_from_dir(&root.join("assets/presets")).unwrap();
    let a4 = presets.iter().find(|p| p.id == "artikel_a4").unwrap();
    let cfg = a4.to_effective_config(&ExportOverrides {
        title: Some("Interaktive Karten Embedded".to_string()),
        ..Default::default()
    });
    let config_json = serde_json::to_string(&cfg).unwrap();

    let karten_dir = root.join("examples/beispiel_karten");
    let karten_file = karten_dir.join("beispiel_karten.typ");
    let template = root.join("assets/templates/universal.typ");
    let compiler = EmbeddedTypstCompiler::new();

    // 1. Direkter Export
    let out_direct = temp_path("karten_direct.pdf");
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
        .expect("Direkter Karten-Export mit EmbeddedTypstCompiler");
    let bytes1 = fs::read(&res1.output_pdf).unwrap();
    assert!(bytes1.starts_with(b"%PDF-"));
    assert!(bytes1.len() > 2000);
    let _ = fs::remove_file(out_direct);

    // 2. Staging-Export mit source_root
    let out_staged = temp_path("karten_staged.pdf");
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
    .expect("Staging-Karten-Export mit EmbeddedTypstCompiler");
    let bytes2 = fs::read(&res2.output_pdf).unwrap();
    assert!(bytes2.starts_with(b"%PDF-"));
    assert!(bytes2.len() > 2000);
    let _ = fs::remove_file(out_staged);
}

#[test]
fn compiles_staged_svg_and_reports_syntax_errors() {
    let root = workspace_root();
    let presets = load_presets_from_dir(&root.join("assets/presets")).unwrap();
    let a4 = presets.iter().find(|p| p.id == "artikel_a4").unwrap();
    let config_json = serde_json::to_string(&a4.to_effective_config(&Default::default())).unwrap();
    let template = root.join("assets/templates/universal.typ");
    let compiler = EmbeddedTypstCompiler::new();

    let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" width="120" height="40"><rect width="120" height="40" fill="#eee"/><text x="10" y="25" font-size="14">Hallo</text></svg>"##;
    let mut assets = HashMap::new();
    assets.insert("_generated/demo.svg".to_string(), svg.as_bytes().to_vec());

    let out_svg = temp_path("svg_demo.pdf");
    let _ = fs::remove_file(&out_svg);
    let res = compile_staged(
        &compiler,
        &StagedCompileRequest {
            template_path: template.clone(),
            source_root: None,
            chapters: vec![(
                "manuscript.typ".to_string(),
                "= Diagramm\n\n#image(\"/_generated/demo.svg\", width: 50%)\n".to_string(),
            )],
            generated_assets: assets,
            config_json: config_json.clone(),
            output_pdf: out_svg.clone(),
        },
    )
    .expect("SVG-Export");
    let bytes = fs::read(&res.output_pdf).unwrap();
    assert!(bytes.starts_with(b"%PDF-"));
    let _ = fs::remove_file(out_svg);

    // Fehlerhaftes Typst muss sauberen CoreError::TypstCompile liefern
    let out_err = temp_path("syntax_err.pdf");
    let _ = fs::remove_file(&out_err);
    let err = compile_staged(
        &compiler,
        &StagedCompileRequest {
            template_path: template,
            source_root: None,
            chapters: vec![("manuscript.typ".to_string(), "#nonexistent_fn(1, 2)".to_string())],
            generated_assets: HashMap::new(),
            config_json,
            output_pdf: out_err.clone(),
        },
    )
    .expect_err("Ungültiges Typst muss fehlschlagen");
    assert!(matches!(err, CoreError::TypstCompile(_)), "Unerwarteter Fehler: {err:?}");
    let _ = fs::remove_file(out_err);
}
