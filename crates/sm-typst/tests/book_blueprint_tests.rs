use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use sm_core::{
    compile_staged, create_project_with_template, load_presets_from_dir, prepare_book_export,
    update_book_block, BookAuthor, BookBlock, ExportOverrides, ResourceResolver,
    StagedCompileRequest,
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
    std::env::temp_dir().join(format!("sm_spec013_{name}_{stamp}"))
}

#[test]
fn compiles_full_jahrbuch_blueprint_with_registers_bib_vakat_and_indents() {
    let root = workspace_root();
    let dir = temp_dir("jahrbuch");
    let _ = fs::remove_dir_all(&dir);

    let mut project = create_project_with_template(
        &dir,
        "Dessauer Jahrbuch",
        "Dr. Anna Beispiel",
        "jahrbuch",
        Some("jahrbuch"),
    )
    .expect("Jahrbuch anlegen");

    // Literaturdatenbank & trennung.txt anlegen
    fs::write(
        dir.join("literatur.bib"),
        r#"@book{mueller1819,
  author = {Müller, Wilhelm},
  title = {Gedichte aus den hinterlassenen Papieren},
  year = {1819},
  publisher = {Ackermann},
  address = {Dessau}
}
@article{krause1902,
  author = {Krause, Gottlieb},
  title = {Studien zur Anhaltischen Geschichte},
  journal = {Mitteilungen},
  year = {1902}
}
"#,
    )
    .unwrap();
    fs::write(dir.join("trennung.txt"), "Ur|in|stinkt\n").unwrap();

    // Ersten Beitrag mit Kopfblock, Mehrfach-Autoren, Fußnote, Register, #ohne-einzug & #einzug füllen
    let ch_idx = project
        .manifest
        .book
        .iter()
        .position(|b| b.block_type == "chapter")
        .unwrap();
    let mut ch_blk: BookBlock = project.manifest.book[ch_idx].clone();
    ch_blk.section = "Aufsätze".to_string();
    ch_blk.subtitle = "Neue Funde aus dem Nachlass".to_string();
    ch_blk.header_style = Some("block".to_string());
    ch_blk.bibliography = Some("chapter".to_string());
    ch_blk.authors = vec![
        BookAuthor {
            name: "Dr. Anna Beispiel".to_string(),
            ort: "Dessau-Roßlau".to_string(),
            sort: "Beispiel, Anna".to_string(),
        },
        BookAuthor {
            name: "Prof. Karl Muster".to_string(),
            ort: "Halle (Saale)".to_string(),
            sort: String::new(),
        },
    ];
    project = update_book_block(&project.manifest_path, ch_idx, ch_blk).unwrap();

    let ch1_file = project.manifest.book[ch_idx].file.clone().unwrap();
    fs::write(
        dir.join(&ch1_file),
        r#"= Zum Geleit

In #reg("Dessau", art: "orte") lebte #reg("Müller, Wilhelm", art: "personen")@mueller1819.
Mit Untereintrag: #reg("Dessau", unter: "Schloss", art: "orte") und Kurzform #reg[Wörlitz].
Der Urinstinkt des Archivars zeigte sich.#footnote[Vgl. @mueller1819 sowie @krause1902.]

#ohne-einzug[
Dessau, den 12. Mai 1819

#einzug[die Sendung aus Leipzig ist wohlbehalten eingetroffen.]
#einzug(stufe: 2)[Vermerk am Rande: Beilage geprüft.]
]

#figure(table(columns: 2, [Jahr], [Zahl], [1819], [120], [1902], [45]), caption: [Übersicht]) <tab-1>

Siehe Tabelle @tab-1.
"#,
    )
    .unwrap();

    let resolver = ResourceResolver::new(Some(dir.clone()), dir.clone(), root.join("assets"));
    let prepared = prepare_book_export(&project, &resolver, &HashMap::new(), "de")
        .expect("prepare_book_export");

    let presets = load_presets_from_dir(&root.join("assets/presets")).unwrap();
    let jahrbuch = presets.iter().find(|p| p.id == "jahrbuch").unwrap();
    let cfg = jahrbuch.to_effective_config(&ExportOverrides {
        title: Some(project.manifest.project.title.clone()),
        subtitle: Some("Beiträge zur Stadtgeschichte".to_string()),
        author: Some(project.manifest.project.author.clone()),
        footnote_numbering: Some("chapter".to_string()),
        footnote_style: Some("hanging".to_string()),
        footnote_hanging_indent: Some("1.5em".to_string()),
        ..Default::default()
    });

    let out_pdf = dir.join("jahrbuch.pdf");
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
    .expect("Jahrbuch-PDF kompilieren");

    assert!(
        res.warnings.iter().all(|w| !w.contains("converge")),
        "Typst-Konvergenzwarnung aufgetreten: {:?}",
        res.warnings
    );
    let bytes = fs::read(&out_pdf).unwrap();
    assert!(bytes.starts_with(b"%PDF-"));
    assert!(bytes.len() > 5000, "Jahrbuch-PDF unerwartet klein: {}", bytes.len());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn compiles_all_footnote_numbering_and_style_combinations() {
    let root = workspace_root();
    let dir = temp_dir("footnotes");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();

    let presets = load_presets_from_dir(&root.join("assets/presets")).unwrap();
    let a4 = presets.iter().find(|p| p.id == "artikel_a4").unwrap();
    let compiler = EmbeddedTypstCompiler::new();
    let sample = concat!(
        "= Kapitel Eins\n\n",
        "Erster Satz#footnote[Erste Note.] und zweiter Satz#footnote[Zweite Note.].\n\n",
        "= Kapitel Zwei\n\n",
        "Dritter Satz#footnote[Dritte Note.] und vierter Satz#footnote[Vierte Note.].\n"
    );

    for (num, style) in [
        ("project", "hanging"),
        ("chapter", "block"),
        ("page", "indent"),
    ] {
        let cfg = a4.to_effective_config(&ExportOverrides {
            footnote_numbering: Some(num.to_string()),
            footnote_style: Some(style.to_string()),
            footnote_hanging_indent: Some("1.6em".to_string()),
            chapter_start: Some("any".to_string()),
            ..Default::default()
        });
        let out_pdf = dir.join(format!("fn_{num}_{style}.pdf"));
        let res = compile_staged(
            &compiler,
            &StagedCompileRequest {
                template_path: root.join("assets/templates/universal.typ"),
                source_root: None,
                chapters: vec![("manuscript.typ".to_string(), sample.to_string())],
                generated_assets: HashMap::new(),
                config_json: serde_json::to_string(&cfg).unwrap(),
                output_pdf: out_pdf.clone(),
                book_plan_json: None,
            },
        )
        .unwrap_or_else(|e| panic!("Fußnoten-Kombi ({num}/{style}) fehlgeschlagen: {e}"));

        assert!(
            res.warnings.iter().all(|w| !w.contains("converge")),
            "Konvergenzwarnung bei ({num}/{style}): {:?}",
            res.warnings
        );
        let bytes = fs::read(&out_pdf).unwrap();
        assert!(bytes.starts_with(b"%PDF-"));
    }

    let _ = fs::remove_dir_all(&dir);
}
