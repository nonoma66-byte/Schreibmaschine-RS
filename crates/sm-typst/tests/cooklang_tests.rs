use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use sm_core::{
    create_project_with_template, load_preset, prepare_book_export_with_options,
    write_manuscript, CompileRequest, ExportOverrides, ResourceResolver, TypstCompiler,
};
use sm_typst::{EmbeddedTypstCompiler, StagedPreviewRequest};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn make_temp_dir(prefix: &str) -> PathBuf {
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let p = std::env::temp_dir().join(format!("{prefix}_{}_{}", std::process::id(), n));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    p
}

#[test]
fn cookbook_project_compiles_pdf_and_preview_with_zutaten_register() {
    let root = make_temp_dir("sm019_cookbook_pdf");
    let data_dir = root.join("data");
    let assets_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets");

    let loaded = create_project_with_template(
        &root,
        "Omas Kochbuch",
        "Max Mustermann",
        "kochbuch",
        Some("kochbuch"),
    )
    .unwrap();

    // Zweites Rezept hinzufügen, damit das Zutaten-Register mehrere Rezepte bündelt
    let rec2 = loaded.root_dir.join("rezepte/moehrensuppe.cook");
    write_manuscript(
        &rec2,
        "---\n\
         title: Feine Möhrensuppe\n\
         servings: 4\n\
         prep time: 10 min\n\
         cook time: 20 min\n\
         ---\n\
         \n\
         @Möhren{500%g} und @Zwiebel{1%Stk.} in @Butter{1%EL} im #Topf{} anschwitzen, mit @Gemüsebrühe{800%ml} ~{20%min} garen.\n",
    )
    .unwrap();

    let ch_path = loaded.root_dir.join("kapitel/01_rezepte.typ");
    write_manuscript(
        &ch_path,
        "= Suppen & Eintöpfe\n\n\
         #rezept(\"rezepte/kartoffelsuppe.cook\", portionen: 6)\n\n\
         #rezept(\"rezepte/moehrensuppe.cook\", portionen: 4)\n",
    )
    .unwrap();

    let resolver = ResourceResolver::new(Some(loaded.root_dir.clone()), data_dir, assets_dir.clone());
    let prepared = prepare_book_export_with_options(
        &loaded,
        &resolver,
        &HashMap::new(),
        "de",
        true,
    )
    .unwrap();
    assert!(
        prepared.warnings.is_empty(),
        "Unexpected warnings: {:?}",
        prepared.warnings
    );
    assert!(prepared.extra_assets.keys().any(|k| k.starts_with("__sm_recipes__/")));

    let preset = load_preset(&assets_dir.join("presets/kochbuch.toml")).unwrap();
    let cfg = preset.to_effective_config(&ExportOverrides {
        title: Some("Omas Kochbuch".to_string()),
        author: Some("Max Mustermann".to_string()),
        ..Default::default()
    });
    let config_json = serde_json::to_string(&cfg).unwrap();

    let compiler = EmbeddedTypstCompiler::new();
    let template_path = assets_dir.join("templates/universal.typ");

    // 1. SVG-Vorschau
    let preview = compiler
        .render_staged_preview(&StagedPreviewRequest {
            template_path: template_path.clone(),
            source_root: Some(loaded.root_dir.clone()),
            chapters: prepared.staged_files.clone(),
            generated_assets: prepared.extra_assets.clone(),
            config_json: config_json.clone(),
            book_plan_json: Some(prepared.book_plan_json.clone()),
            cursor_ratio: Some(0.0),
        })
        .unwrap();
    let non_font_warnings: Vec<_> = preview
        .warnings
        .iter()
        .filter(|w| !w.to_lowercase().contains("unknown font"))
        .collect();
    assert!(
        non_font_warnings.is_empty(),
        "Unexpected Typst warnings: {:?}",
        non_font_warnings
    );
    assert!(preview.total_pages >= 3, "expected >=3 pages, got {}", preview.total_pages);
    assert!(preview.pages.iter().any(|p| p.svg.contains("<svg")));

    // 2. Druck-PDF
    let stage_dir = root.join("stage");
    fs::create_dir_all(&stage_dir).unwrap();
    let mut chapters_arg = Vec::new();
    for (rel, body) in &prepared.staged_files {
        let target = stage_dir.join(rel);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(&target, body).unwrap();
        chapters_arg.push(format!("/{rel}"));
    }
    for (rel, bytes) in &prepared.extra_assets {
        let target = stage_dir.join(rel);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(&target, bytes).unwrap();
    }

    let out_pdf = root.join("kochbuch.pdf");
    let res = compiler
        .compile(&CompileRequest {
            template_path,
            root_dir: stage_dir,
            chapters: chapters_arg,
            config_json,
            output_pdf: out_pdf.clone(),
            book_plan_json: Some(prepared.book_plan_json),
        })
        .unwrap();
    let pdf_bytes = fs::read(&res.output_pdf).unwrap();
    assert!(pdf_bytes.starts_with(b"%PDF-"));
    assert!(pdf_bytes.len() > 5000);

    let _ = fs::remove_dir_all(&root);
}
