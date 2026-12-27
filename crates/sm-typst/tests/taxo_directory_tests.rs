use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use sm_core::{
    add_book_block, compile_staged, create_project_with_template, load_presets_from_dir,
    prepare_book_export, save_taxo_card, taxo_dir, BookBlock, ExportOverrides, ResourceResolver,
    StagedCompileRequest, TaxoCard,
};
use sm_typst::EmbeddedTypstCompiler;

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
    std::env::temp_dir().join(format!("sm_spec014_{name}_{stamp}"))
}

#[test]
fn compiles_all_taxo_verzeichnis_layouts_with_portrait_and_infobox() {
    let root = workspace_root();
    let dir = temp_dir("taxo_dir");
    let _ = fs::remove_dir_all(&dir);

    let project = create_project_with_template(
        &dir,
        "TaxoLang Buchtest",
        "Autorin",
        "sachbuch",
        Some("sachbuch"),
    )
    .expect("Projekt anlegen");

    // Test-Zettel inkl. SVG-Porträt und Hierarchie
    save_taxo_card(
        &dir,
        &TaxoCard {
            id: "eichen".to_string(),
            title: "Eichen (Quercus)".to_string(),
            category: "art".to_string(),
            tags: vec!["glossar".to_string()],
            body: "Gattung laubwerfender Bäume.".to_string(),
            ..Default::default()
        },
    )
    .unwrap();
    let mut quercus = TaxoCard {
        id: "quercus_robur".to_string(),
        title: "Stieleiche".to_string(),
        category: "art".to_string(),
        parent: Some("eichen".to_string()),
        synonyms: vec!["Deutsche Eiche".to_string()],
        tags: vec!["glossar".to_string()],
        body: "Die Blütezeit ist im Frühjahr. #Wuchshoehe{20-40%m}".to_string(),
        ..Default::default()
    };
    quercus
        .fields
        .insert("saison".to_string(), "Frühjahr".to_string());
    save_taxo_card(&dir, &quercus).unwrap();
    fs::write(
        taxo_dir(&dir).join("quercus_robur.portrait.svg"),
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="80" height="80"><rect width="80" height="80" fill="#cbd5e1"/><circle cx="40" cy="40" r="24" fill="#475569"/></svg>"##,
    )
    .unwrap();

    // Kapitel mit #anker und #infobox
    let ch_rel = project.manifest.chapters[0].file.clone();
    fs::write(
        dir.join(&ch_rel),
        "= Kapitel Eins\n\nEin Satz mit unsichtbarem Anker.#anker(\"quercus_robur\")\n\n#infobox(titel: \"Hintergrund\")[\n  Die Stieleiche ist in den Elbauen heimisch.\n]\n",
    )
    .unwrap();

    // Alle 4 Hauptlayouts als taxo_verzeichnis in [[book]] aufnehmen
    for (title, layout, sort, portrait) in [
        ("Glossar", "glossar", "alpha", false),
        ("Autoren", "autoren", "alpha", true),
        ("Warenkunde", "karten", "alpha", true),
        ("Bestimmungsbuch", "bestimmung", "tree", true),
    ] {
        let mut blk = BookBlock::simple("taxo_verzeichnis");
        blk.title = title.to_string();
        blk.layout = Some(layout.to_string());
        blk.sort = Some(sort.to_string());
        blk.show_portrait = portrait;
        blk.page_break = "page".to_string();
        add_book_block(&project.manifest_path, blk, None).unwrap();
    }

    let reloaded = sm_core::load_project(&project.manifest_path).unwrap();
    let resolver = ResourceResolver::new(Some(dir.clone()), dir.clone(), root.join("assets"));
    let prepared = prepare_book_export(&reloaded, &resolver, &HashMap::new(), "de")
        .expect("prepare_book_export");

    let presets = load_presets_from_dir(&root.join("assets/presets")).unwrap();
    let sachbuch = presets.iter().find(|p| p.id == "sachbuch").unwrap();
    let cfg = sachbuch.to_effective_config(&ExportOverrides {
        title: Some("TaxoLang Buchtest".to_string()),
        ..Default::default()
    });

    let out_pdf = dir.join("taxo_book.pdf");
    let compiler = EmbeddedTypstCompiler::new();
    let res = compile_staged(
        &compiler,
        &StagedCompileRequest {
            template_path: root.join("assets/templates/universal.typ"),
            source_root: Some(dir.clone()),
            chapters: prepared.staged_files,
            generated_assets: prepared.extra_assets,
            config_json: serde_json::to_string(&cfg).unwrap(),
            output_pdf: out_pdf.clone(),
            book_plan_json: Some(prepared.book_plan_json),
        },
    )
    .expect("taxo_verzeichnis PDF kompilieren");

    assert!(
        res.warnings.iter().all(|w| !w.contains("converge")),
        "Konvergenzwarnungen: {:?}",
        res.warnings
    );
    let bytes = fs::read(&out_pdf).unwrap();
    assert!(bytes.starts_with(b"%PDF-"));
    assert!(bytes.len() > 4000, "PDF unerwartet klein: {}", bytes.len());
    let _ = fs::remove_dir_all(&dir);
}
