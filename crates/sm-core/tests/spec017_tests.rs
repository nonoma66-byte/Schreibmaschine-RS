use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use sm_core::{
    analyze_import_structure, apply_diff_as_correction_marks, build_ghostscript_args,
    compute_editorial_diff, convert_djot_to_prosa_typst, convert_html_fallback,
    convert_markdown_fallback, create_print_package, create_project_with_template,
    create_zip_from_entries, detect_ghostscript, detect_pandoc, fix_import_issues,
    list_installed_icc_profiles, list_zip_entries, load_presets_from_dir,
    prepare_book_export_with_options, prepare_single_chapter_export, run_project_preflight,
    sanitize_batch_filename, translate_prosa_for_pandoc, DiffHunkKind, ExportOverrides,
    GhostscriptOptions, GhostscriptProfile, ImportIssueKind, PreflightSeverity, ResourceResolver,
};

/// Gültiges minimales 1×1-PNG (für DPI- & Paket-Tests).
const MIN_PNG_1X1: &[u8] = &[
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44,
    0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00, 0x00, 0x90,
    0x77, 0x53, 0xDE, 0x00, 0x00, 0x00, 0x0C, 0x49, 0x44, 0x41, 0x54, 0x08, 0xD7, 0x63, 0xF8,
    0xCF, 0xC0, 0x00, 0x00, 0x03, 0x01, 0x01, 0x00, 0x18, 0xDD, 0x8D, 0xB0, 0x00, 0x00, 0x00,
    0x00, 0x49, 0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
];

fn tmp_dir(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let d = std::env::temp_dir().join(format!("sm_spec017_{label}_{nanos}"));
    fs::create_dir_all(&d).unwrap();
    d
}

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

#[test]
fn tools_detection_rejects_missing_custom_and_lists_icc() {
    let gs = detect_ghostscript(Some("C:\\does-not-exist\\fake-gs.exe"));
    // Darf trotz ungültigem Custom-Pfad nicht abstürzen (fällt auf PATH/Standard zurück oder missing)
    assert!(gs.source == "path" || gs.source == "standard" || !gs.found);
    let pd = detect_pandoc(Some("C:\\does-not-exist\\fake-pandoc.exe"));
    assert!(pd.source == "path" || pd.source == "standard" || !pd.found);

    let root = tmp_dir("icc");
    fs::create_dir_all(root.join("data/icc")).unwrap();
    fs::create_dir_all(root.join("proj/icc")).unwrap();
    fs::write(root.join("data/icc/PSO_Uncoated_v3.icc"), b"icc").unwrap();
    fs::write(root.join("proj/icc/ISO_Coated_v2.icm"), b"icm").unwrap();
    let list = list_installed_icc_profiles(&root.join("data"), Some(&root.join("proj")));
    assert_eq!(list.len(), 2);
    assert_eq!(list[0].source, "project");
    assert_eq!(list[1].source, "user");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn ghostscript_arg_builder_covers_all_profiles() {
    let inp = PathBuf::from("in.pdf");
    let out = PathBuf::from("out.pdf");
    let def = PathBuf::from("def.ps");

    let ebook = build_ghostscript_args(
        &inp,
        &out,
        &GhostscriptOptions {
            profile: GhostscriptProfile::Ebook,
            icc_profile_path: None,
            title: "Test".to_string(),
            gs_binary: PathBuf::from("gs"),
        },
        None,
    );
    assert!(ebook.iter().any(|a| a == "-dPDFSETTINGS=/ebook"));
    assert!(ebook.iter().any(|a| a == "-dColorImageResolution=150"));

    let screen = build_ghostscript_args(
        &inp,
        &out,
        &GhostscriptOptions {
            profile: GhostscriptProfile::Screen,
            icc_profile_path: None,
            title: "Test".to_string(),
            gs_binary: PathBuf::from("gs"),
        },
        None,
    );
    assert!(screen.iter().any(|a| a == "-dPDFSETTINGS=/screen"));

    let pdfx4 = build_ghostscript_args(
        &inp,
        &out,
        &GhostscriptOptions {
            profile: GhostscriptProfile::PdfX4,
            icc_profile_path: Some(PathBuf::from("PSO.icc")),
            title: "Buch".to_string(),
            gs_binary: PathBuf::from("gs"),
        },
        Some(&def),
    );
    assert!(pdfx4.iter().any(|a| a == "-dPDFX"));
    assert!(pdfx4.iter().any(|a| a == "-sColorConversionStrategy=CMYK"));
    assert!(pdfx4.iter().any(|a| a == "-sOutputICCProfile=PSO.icc"));

    let pdfa = build_ghostscript_args(
        &inp,
        &out,
        &GhostscriptOptions {
            profile: GhostscriptProfile::PdfA2b,
            icc_profile_path: None,
            title: "Archiv".to_string(),
            gs_binary: PathBuf::from("gs"),
        },
        Some(&def),
    );
    assert!(pdfa.iter().any(|a| a == "-dPDFA=2"));
}

#[test]
fn pandoc_translator_flattens_prosa_typst_and_resolves_proof_marks() {
    let root = tmp_dir("pandoc_tr");
    fs::create_dir_all(root.join("daten")).unwrap();
    fs::write(root.join("daten/t.csv"), "A;B\n1;2\n").unwrap();

    let src = r#"= Titel
#anker("a1")
#bild("bilder/x.png", ausbruch: "aussen", spalten: "alle", unterschrift: [Bildtext])
#zweispaltig(abstand: 5mm)[
Links #spaltenumbruch Rechts
]
#vakat
#csv-tabelle("daten/t.csv", titel: [Werte])
#infobox(titel: "Hinweis")[Merksatz]
Text mit #ins[neu] und #del[weg] und #sub[alt][besser]. #notiz[Prüfen]
"#;

    let clean = translate_prosa_for_pandoc(src, false, Some(&root));
    assert!(!clean.contains("#anker"));
    assert!(!clean.contains("#zweispaltig"));
    assert!(!clean.contains("#spaltenumbruch"));
    assert!(!clean.contains("#vakat"));
    assert!(clean.contains("#figure(image(\"bilder/x.png\"), caption: [Bildtext])"));
    assert!(clean.contains("#table(columns: 2"));
    assert!(clean.contains("=== Hinweis"));
    assert!(clean.contains("neu"));
    assert!(!clean.contains("weg"));
    assert!(clean.contains("besser"));
    assert!(!clean.contains("Prüfen"));

    let proof = translate_prosa_for_pandoc(src, true, Some(&root));
    assert!(proof.contains("[+ neu +]"));
    assert!(proof.contains("[- weg -]"));
    assert!(proof.contains("[- alt -] [+ besser +]"));
    assert!(proof.contains("Notiz: Prüfen"));

    let gen_fig = translate_prosa_for_pandoc(
        "#figure(image(\"/_sm_gen/chart_1.svg\", width: 80%))",
        false,
        Some(&root),
    );
    assert!(gen_fig.contains("image(\"_sm_gen/chart_1.svg\""));
    assert!(!gen_fig.contains("image(\"/_sm_gen/"));

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn stage_pandoc_assets_writes_safe_paths_and_rejects_traversal() {
    let stage = tmp_dir("pandoc_stage_assets");
    let mut ok_assets = std::collections::HashMap::new();
    ok_assets.insert(
        "_sm_gen/test.svg".to_string(),
        b"<svg xmlns=\"http://www.w3.org/2000/svg\"></svg>".to_vec(),
    );
    sm_core::stage_pandoc_assets(&stage, &ok_assets).expect("sicheres Asset muss gestagt werden");
    assert!(stage.join("_sm_gen/test.svg").is_file());

    let mut bad_assets = std::collections::HashMap::new();
    bad_assets.insert("../escape.svg".to_string(), b"bad".to_vec());
    assert!(sm_core::stage_pandoc_assets(&stage, &bad_assets).is_err());

    let _ = fs::remove_dir_all(&stage);
}

#[test]
fn import_converters_and_structure_assistant_work() {
    let djot = r#"# Überschrift

::: kein-einzug
Briefkopf
> Eingerückter Satz[^fn1].
:::

![Foto](bilder/a.png)

[^fn1]: Quelle aus dem Archiv.
"#;
    let typ = convert_djot_to_prosa_typst(djot);
    assert!(typ.contains("= Überschrift"));
    assert!(typ.contains("#ohne-einzug["));
    assert!(typ.contains("#einzug["));
    assert!(typ.contains("#footnote[Quelle aus dem Archiv.]"));
    assert!(typ.contains("#bild(\"bilder/a.png\", text: [Foto])"));

    assert!(convert_markdown_fallback("**fett** und # Titel").contains("*fett*"));
    assert!(convert_html_fallback("<h1>H1</h1><p><strong>Fett</strong></p>").contains("= H1"));

    let messy = "= Überschrift\n\n\n\n=\n\nEin Satz ohne Punkt\ngeht hier weiter mit \"Zitat\".\n\n| A | B |\n|---|---|\n| 1 | 2 |\n";
    let analysis = analyze_import_structure(messy, "de-standard");
    assert!(analysis.issues.iter().any(|i| i.kind == ImportIssueKind::MultipleBlankLines));
    assert!(analysis.issues.iter().any(|i| i.kind == ImportIssueKind::HardLineBreaks));
    assert!(analysis.issues.iter().any(|i| i.kind == ImportIssueKind::MixedQuotes));
    assert!(analysis.issues.iter().any(|i| i.kind == ImportIssueKind::EmptyHeadings));
    assert!(analysis.issues.iter().any(|i| i.kind == ImportIssueKind::BrokenTables));

    let fixed = fix_import_issues(
        messy,
        &[
            ImportIssueKind::MultipleBlankLines,
            ImportIssueKind::HardLineBreaks,
            ImportIssueKind::MixedQuotes,
            ImportIssueKind::EmptyHeadings,
            ImportIssueKind::BrokenTables,
        ],
        "de-standard",
    );
    assert!(!fixed.contains("\n\n\n"));
    assert!(fixed.contains("Ein Satz ohne Punkt geht hier weiter"));
    assert!(fixed.contains("„Zitat“"));
    assert!(fixed.contains("#table(columns: 2,"));
}

#[test]
fn preflight_detects_dpi_missing_unused_lektorat_bib_and_packages_only_used_assets() {
    let root = tmp_dir("preflight");
    let proj = create_project_with_template(
        &root,
        "Preflight-Buch",
        "Anna Autor",
        "sachbuch",
        Some("sachbuch"),
    )
    .unwrap();
    fs::create_dir_all(root.join("bilder")).unwrap();
    fs::write(root.join("bilder/used.png"), MIN_PNG_1X1).unwrap();
    fs::write(root.join("bilder/unused.png"), MIN_PNG_1X1).unwrap();
    fs::write(
        root.join("literatur.bib"),
        "@online{web1,\n  title = {Test},\n  url = {https://example.org}\n}\n",
    )
    .unwrap();

    let ch1 = proj.manifest.book.iter().find(|b| b.block_type == "chapter").unwrap();
    let ch1_rel = ch1.file.clone().unwrap();
    fs::write(
        root.join(&ch1_rel),
        r#"= Vorwort

#bild("bilder/used.png", breite: 100%)
#bild("bilder/missing.png")
#notiz(prio: "hoch")[Noch prüfen!]
Ein unbelegter Verweis @tot123.
"#,
    )
    .unwrap();

    let presets = load_presets_from_dir(&workspace_root().join("assets/presets")).unwrap();
    let preset = presets.iter().find(|p| p.id == "sachbuch").unwrap();
    let cfg = preset.to_effective_config(&ExportOverrides::default());

    let report = run_project_preflight(&proj, &cfg, &HashMap::new()).unwrap();
    assert_eq!(report.status, "red");
    assert!(report.blockers >= 4); // low DPI + missing img + high notiz + dead citation
    assert!(report.images.iter().any(|i| i.rel_path == "bilder/used.png" && i.status == PreflightSeverity::Blocker));
    assert!(report.findings.iter().any(|f| f.message.contains("unused.png")));
    assert!(report.findings.iter().any(|f| f.message.contains("tot123")));
    assert!(report.findings.iter().any(|f| f.message.contains("urldate")));

    // Verpacken darf NUR referenzierte Assets enthalten (unused.png ausgeschlossen!)
    let resolver = ResourceResolver::new(Some(root.clone()), root.clone(), workspace_root().join("assets"));
    let zip_path = root.join("paket.zip");
    let fake_pdf = root.join("druck.pdf");
    fs::write(&fake_pdf, b"%PDF-1.4\n").unwrap();
    let summary = create_print_package(&proj, &resolver, &report, Some(&fake_pdf), &zip_path).unwrap();
    assert!(summary.file_count >= 4);
    let entries = list_zip_entries(&zip_path).unwrap();
    assert!(entries.iter().any(|e| e == "druck.pdf"));
    assert!(entries.iter().any(|e| e == "PREFLIGHT_BERICHT.txt"));
    assert!(entries.iter().any(|e| e == "bilder/used.png"));
    assert!(!entries.iter().any(|e| e == "bilder/unused.png"));

    // Zip-Slip-Schutz in create_zip_from_entries
    assert!(create_zip_from_entries(&root.join("bad.zip"), &[("../escape.txt".to_string(), b"x".to_vec())]).is_err());

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn frontmatter_toggle_and_batch_filenames_work() {
    let root = tmp_dir("frontmatter");
    let proj = create_project_with_template(
        &root,
        "Bauplan-Test",
        "Autor",
        "sachbuch",
        Some("sachbuch"),
    )
    .unwrap();
    let resolver = ResourceResolver::new(Some(root.clone()), root.clone(), workspace_root().join("assets"));

    let with_fm = prepare_book_export_with_options(&proj, &resolver, &HashMap::new(), "de", true).unwrap();
    let without_fm = prepare_book_export_with_options(&proj, &resolver, &HashMap::new(), "de", false).unwrap();
    assert!(with_fm.book_plan_json.contains("\"titel\""));
    assert!(!without_fm.book_plan_json.contains("\"titel\""));

    let ch1_rel = proj.manifest.book.iter().find(|b| b.block_type == "chapter").unwrap().file.clone().unwrap();
    let single_no_fm = prepare_single_chapter_export(&proj, &resolver, &ch1_rel, None, "de", false).unwrap();
    assert!(!single_no_fm.book_plan_json.contains("\"titel\""));
    let single_with_fm = prepare_single_chapter_export(&proj, &resolver, &ch1_rel, None, "de", true).unwrap();
    assert!(single_with_fm.book_plan_json.contains("\"titel\""));

    assert_eq!(sanitize_batch_filename(0, "Müller", None, "pdf"), "01_mueller.pdf");
    assert_eq!(sanitize_batch_filename(1, "Zweites", Some("kapitel/02_kapitel.typ"), "docx"), "02_kapitel.docx");

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn editorial_diff_merges_replace_and_emits_correction_marks() {
    let base = "Der alte Satz steht hier.";
    let rev = "Der neue Satz steht hier und mehr.";
    let diff = compute_editorial_diff(base, rev, "test.typ");
    assert!(diff.stats.change_count >= 2);
    assert!(diff.hunks.iter().any(|h| h.kind == DiffHunkKind::Replace));

    let marked_all = apply_diff_as_correction_marks(base, rev, None, Some("Lektor"));
    assert!(marked_all.contains("#sub(autor: \"Lektor\")[alte][neue]"));
    assert!(
        marked_all.contains("#ins(autor: \"Lektor\")")
            || marked_all.contains("#sub(autor: \"Lektor\")[hier.]")
    );

    // Nur den ersten Änderungs-Hunk übernehmen
    let first_id = diff.hunks.iter().find(|h| h.kind != DiffHunkKind::Equal).unwrap().id;
    let marked_one = apply_diff_as_correction_marks(base, rev, Some(&[first_id]), None);
    assert!(marked_one.contains("#sub[alte][neue]"));
    assert!(marked_one.contains("hier."));
}
