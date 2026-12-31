use std::fs;
use std::path::PathBuf;

use sm_core::{CompileRequest, ExportOverrides, Preset, TypstCompiler};
use sm_typst::EmbeddedTypstCompiler;

#[test]
fn universal_typ_compiles_lektorat_marks_clean_and_proof() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let workspace_root = manifest_dir.parent().unwrap().parent().unwrap();
    let template_path = workspace_root.join("assets").join("templates").join("universal.typ");

    let temp_dir = std::env::temp_dir().join(format!(
        "sm_typst_lektorat_{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&temp_dir).unwrap();

    let chapter_path = temp_dir.join("kapitel.typ");
    let manuscript = r#"= Probe

Ein #ins[neuer] Satz mit #del[altem] und #sub(prio: "hoch", notiz: "Prüfen")[Fehler][Korrekt].
Dazu eine #mark(prio: "info")[Markierung] und ein Hinweis.

#notiz(prio: "hoch")[Jahreszahl 1842 prüfen.]
#notiz(prio: "info", erledigt: true)[Bereits geklärt.]
"#;
    fs::write(&chapter_path, manuscript).unwrap();

    let compiler = EmbeddedTypstCompiler::new();
    let preset = Preset {
        id: "test".to_string(),
        name: "Test".to_string(),
        description: String::new(),
        template: None,
        page: Default::default(),
        typography: Default::default(),
        structure: Default::default(),
        headers: Default::default(),
        footnotes: Default::default(),
        tables: Default::default(),
        recipes: Default::default(),
        setzkasten: Default::default(),
    };

    for (mode, watermark, fname) in [
        ("clean", false, "clean.pdf"),
        ("proof", true, "proof.pdf"),
    ] {
        let cfg = preset.to_effective_config(&ExportOverrides {
            proof_mode: Some(mode.to_string()),
            proof_watermark: Some(watermark),
            ..Default::default()
        });
        let output_pdf = temp_dir.join(fname);
        let res = compiler.compile(&CompileRequest {
            template_path: template_path.clone(),
            root_dir: temp_dir.clone(),
            chapters: vec!["/kapitel.typ".to_string()],
            config_json: serde_json::to_string(&cfg).unwrap(),
            output_pdf: output_pdf.clone(),
            book_plan_json: None,
        });
        assert!(res.is_ok(), "Compile failed in mode={mode}: {:?}", res.err());
        let bytes = fs::read(&output_pdf).unwrap();
        assert!(bytes.starts_with(b"%PDF-"), "Expected valid PDF in mode={mode}");
        assert!(bytes.len() > 1000, "PDF unexpectedly small in mode={mode}");
    }

    let _ = fs::remove_dir_all(&temp_dir);
}

#[test]
fn universal_typ_compiles_smartquote_guillemets_and_lang_block() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let workspace_root = manifest_dir.parent().unwrap().parent().unwrap();
    let template_path = workspace_root.join("assets").join("templates").join("universal.typ");

    let temp_dir = std::env::temp_dir().join(format!(
        "sm_typst_quotes_{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&temp_dir).unwrap();

    let chapter_path = temp_dir.join("kapitel.typ");
    let manuscript = r#"= Zitate

Er sagte: "Guten Tag", und antwortete: #lang("en")["Hello world"].
Und auf Französisch: #lang("fr")["Bonjour"].
"#;
    fs::write(&chapter_path, manuscript).unwrap();

    let compiler = EmbeddedTypstCompiler::new();
    let preset = Preset {
        id: "test".to_string(),
        name: "Test".to_string(),
        description: String::new(),
        template: None,
        page: Default::default(),
        typography: Default::default(),
        structure: Default::default(),
        headers: Default::default(),
        footnotes: Default::default(),
        tables: Default::default(),
        recipes: Default::default(),
        setzkasten: Default::default(),
    };
    let cfg = preset.to_effective_config(&ExportOverrides {
        quotes: Some("de-guillemets".to_string()),
        ..Default::default()
    });
    let output_pdf = temp_dir.join("quotes.pdf");
    let res = compiler.compile(&CompileRequest {
        template_path,
        root_dir: temp_dir.clone(),
        chapters: vec!["/kapitel.typ".to_string()],
        config_json: serde_json::to_string(&cfg).unwrap(),
        output_pdf: output_pdf.clone(),
        book_plan_json: None,
    });
    assert!(res.is_ok(), "Compile failed for smartquote/lang: {:?}", res.err());
    let bytes = fs::read(&output_pdf).unwrap();
    assert!(bytes.starts_with(b"%PDF-"));
    assert!(bytes.len() > 1000);

    let _ = fs::remove_dir_all(&temp_dir);
}
