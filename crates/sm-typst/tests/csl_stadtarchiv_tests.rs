use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use hayagriva::archive::locales as hayagriva_locales;
use hayagriva::citationberg::taxonomy::Locator;
use hayagriva::citationberg::LocaleCode;
use hayagriva::{
    BibliographyDriver, BibliographyRequest, CitationItem, CitationRequest, ElemChild,
    ElemChildren, LocatorPayload, SpecificLocator,
};
use sm_core::{
    compile_staged, create_project_with_template, load_presets_from_dir,
    parse_bib_library_enriched, prepare_book_export, resolve_csl_file_and_style,
    ExportOverrides, ResourceResolver, StagedCompileRequest,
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
    std::env::temp_dir().join(format!("sm_csl_{name}_{stamp}"))
}

fn elem_to_plain(children: &ElemChildren) -> String {
    let mut out = String::new();
    for ch in &children.0 {
        match ch {
            ElemChild::Text(t) => out.push_str(&t.text),
            ElemChild::Elem(el) => out.push_str(&elem_to_plain(&el.children)),
            ElemChild::Markup(m) => out.push_str(m),
            ElemChild::Link { text, .. } => out.push_str(&text.text),
            ElemChild::Transparent { .. } => {}
        }
    }
    out
}

const TEST_BIB: &str = r#"
@book{mueller1825,
  author = {Müller, Wilhelm},
  title = {Gedichte aus den hinterlassenen Papieren},
  shorttitle = {Gedichte},
  publisher = {Ackermann},
  address = {Dessau},
  year = {1825}
}

@article{zwei_autoren,
  author = {Bauer, Anna and Schmidt, Karl},
  title = {Beiträge zur Stadtgeschichte},
  shorttitle = {Stadtgeschichte},
  journal = {Dessauer Jahrbuch},
  volume = {12},
  year = {2021},
  pages = {10--25}
}

@book{vier_autoren,
  author = {Alpha, A. and Beta, B. and Gamma, G. and Delta, D.},
  title = {Sammelwerk der Vier},
  shorttitle = {Sammelwerk},
  publisher = {Verlag},
  address = {Halle},
  year = {2020}
}

@online{archiv_web,
  author = {Stadtarchiv Dessau-Roßlau},
  title = {Digitaler Lesesaal},
  shorttitle = {Lesesaal},
  year = {2024},
  url = {https://archiv.example.org/lesesaal},
  urldate = {2025-03-07}
}

@misc{akte42,
  title = {Bauakte Elbbrücke},
  shorttitle = {Bauakte},
  archive = {Stadtarchiv Dessau-Roßlau},
  archive_location = {Rep. 12},
  call-number = {Nr. 42},
  date = {1848-05-12}
}
"#;

#[test]
fn stadtarchiv_csl_reference_tests() {
    let root = workspace_root();
    let resolver = ResourceResolver::new(None, root.join("assets"), root.join("assets"));
    let (_path, style, _label) =
        resolve_csl_file_and_style(&resolver, None, "stadtarchiv.csl").expect("stadtarchiv.csl");
    let lib = parse_bib_library_enriched(TEST_BIB).expect("TEST_BIB parsen");
    let locales = hayagriva_locales();
    let de = Some(LocaleCode("de-DE".to_string()));

    let mut driver = BibliographyDriver::new();
    let e_book = lib.get("mueller1825").unwrap();
    let e_two = lib.get("zwei_autoren").unwrap();
    let e_four = lib.get("vier_autoren").unwrap();
    let e_web = lib.get("archiv_web").unwrap();
    let e_ms = lib.get("akte42").unwrap();

    // 1. Erstbeleg Buch
    driver.citation(CitationRequest::new(
        vec![CitationItem::with_entry(e_book)],
        &style,
        de.clone(),
        &locales,
        Some(1),
    ));
    // 2. Direkter Folgebeleg (Ebd., S. 200. — ohne „wie Anm.“)
    driver.citation(CitationRequest::new(
        vec![CitationItem::with_locator(
            e_book,
            Some(SpecificLocator(Locator::Page, LocatorPayload::Str("200"))),
        )],
        &style,
        de.clone(),
        &locales,
        Some(2),
    ));
    // 3. Zwei Autoren (" / ")
    driver.citation(CitationRequest::new(
        vec![CitationItem::with_entry(e_two)],
        &style,
        de.clone(),
        &locales,
        Some(3),
    ));
    // 4. Späterer Folgebeleg Buch (shorttitle + wie Anm. 1)
    driver.citation(CitationRequest::new(
        vec![CitationItem::with_locator(
            e_book,
            Some(SpecificLocator(Locator::Page, LocatorPayload::Str("42"))),
        )],
        &style,
        de.clone(),
        &locales,
        Some(4),
    ));
    // 5. Vier Autoren (et-al-min="4" -> u. a.)
    driver.citation(CitationRequest::new(
        vec![CitationItem::with_entry(e_four)],
        &style,
        de.clone(),
        &locales,
        Some(5),
    ));
    // 6. Online mit (Abruf: 07.03.2025)
    driver.citation(CitationRequest::new(
        vec![CitationItem::with_entry(e_web)],
        &style,
        de.clone(),
        &locales,
        Some(6),
    ));
    // 7. Archivalie (manuscript)
    driver.citation(CitationRequest::new(
        vec![CitationItem::with_entry(e_ms)],
        &style,
        de.clone(),
        &locales,
        Some(7),
    ));

    let rendered = driver.finish(BibliographyRequest::new(&style, de, &locales));
    let cites: Vec<String> = rendered
        .citations
        .iter()
        .map(|c| elem_to_plain(&c.citation))
        .collect();

    assert!(cites[0].contains("Gedichte aus den hinterlassenen Papieren"), "Erstbeleg: {}", cites[0]);
    assert!(
        cites[1].contains("Ebd.") && cites[1].contains("200") && !cites[1].contains("wie Anm."),
        "Ibid ohne 'wie Anm.': {}",
        cites[1]
    );
    assert!(cites[2].contains(" / "), "Zwei Autoren Delimiter: {}", cites[2]);
    assert!(cites[3].contains("Gedichte") && !cites[3].contains("hinterlassenen") && cites[3].contains("wie Anm. 1"), "Kurzbeleg: {}", cites[3]);
    assert!(cites[4].contains("u.") && cites[4].contains("a."), "et-al: {}", cites[4]);
    assert!(cites[5].contains("(Abruf: 07.03.2025)"), "Online Abrufdatum: {}", cites[5]);
    assert!(
        cites[6].contains("Stadtarchiv Dessau-Roßlau")
            && cites[6].contains("Rep. 12")
            && cites[6].contains("Nr. 42"),
        "Archivalie: {}",
        cites[6]
    );

    let bib_keys: Vec<String> = rendered
        .bibliography
        .expect("Literaturverzeichnis vorhanden")
        .items
        .into_iter()
        .map(|i| i.key)
        .collect();
    assert_eq!(bib_keys.len(), 5);
    assert_eq!(bib_keys[0], "vier_autoren", "Sortierung Alpha vor Bauer/Müller: {bib_keys:?}");
}

#[test]
fn stadtarchiv_lang_csl_uses_full_title_and_publisher() {
    let root = workspace_root();
    let resolver = ResourceResolver::new(None, root.join("assets"), root.join("assets"));
    let (_path, style, _label) =
        resolve_csl_file_and_style(&resolver, None, "stadtarchiv_lang.csl").expect("stadtarchiv_lang.csl");
    let lib = parse_bib_library_enriched(TEST_BIB).unwrap();
    let locales = hayagriva_locales();
    let de = Some(LocaleCode("de-DE".to_string()));

    let mut driver = BibliographyDriver::new();
    let e_book = lib.get("mueller1825").unwrap();
    let e_two = lib.get("zwei_autoren").unwrap();
    driver.citation(CitationRequest::new(vec![CitationItem::with_entry(e_book)], &style, de.clone(), &locales, Some(1)));
    driver.citation(CitationRequest::new(vec![CitationItem::with_entry(e_two)], &style, de.clone(), &locales, Some(2)));
    driver.citation(CitationRequest::new(vec![CitationItem::with_entry(e_book)], &style, de.clone(), &locales, Some(3)));

    let rendered = driver.finish(BibliographyRequest::new(&style, de, &locales));
    let c0 = elem_to_plain(&rendered.citations[0].citation);
    let c2 = elem_to_plain(&rendered.citations[2].citation);
    assert!(c0.contains("Ackermann"), "Langversion enthält Verlag: {c0}");
    assert!(c2.contains("Gedichte aus den hinterlassenen Papieren"), "Langversion nutzt Volltitel im Folgebeleg: {c2}");
}

#[test]
fn compiles_jahrbuch_pdf_with_stadtarchiv_csl_and_manuscript() {
    let root = workspace_root();
    let dir = temp_dir("pdf");
    let _ = fs::remove_dir_all(&dir);

    let project = create_project_with_template(&dir, "Archivband", "Anna Test", "jahrbuch", Some("jahrbuch")).unwrap();
    assert_eq!(project.manifest.bibliography.csl, "stadtarchiv.csl");

    fs::write(dir.join("literatur.bib"), TEST_BIB).unwrap();
    let ch1 = project.manifest.chapters[0].file.clone();
    fs::write(
        dir.join(&ch1),
        "= Quellenbeitrag\n\nEin Verweis.#footnote[@mueller1825]\nUnd noch einer.#footnote[@akte42]\nOnline:#footnote[@archiv_web]\n",
    )
    .unwrap();

    let resolver = ResourceResolver::new(Some(dir.clone()), dir.clone(), root.join("assets"));
    let prepared = prepare_book_export(&project, &resolver, &HashMap::new(), "de").unwrap();
    let presets = load_presets_from_dir(&root.join("assets/presets")).unwrap();
    let preset = presets.iter().find(|p| p.id == "jahrbuch").unwrap();
    let cfg = preset.to_effective_config(&ExportOverrides {
        title: Some("Archivband".to_string()),
        ..Default::default()
    });

    let out_pdf = dir.join("archivband.pdf");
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
    .expect("PDF mit stadtarchiv.csl kompilieren");

    assert!(res.warnings.iter().all(|w| !w.contains("converge")), "Konvergenzwarnung: {:?}", res.warnings);
    assert!(fs::read(&out_pdf).unwrap().starts_with(b"%PDF-"));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn stadtarchiv_csl_renders_ebd_without_note_numbers_and_in_infobox() {
    let root = workspace_root();
    let resolver = ResourceResolver::new(None, root.join("assets"), root.join("assets"));
    let lib = parse_bib_library_enriched(TEST_BIB).expect("TEST_BIB parsen");
    let e_book = lib.get("mueller1825").unwrap();
    let locales = hayagriva_locales();
    let de = Some(LocaleCode("de-DE".to_string()));

    // 1. Typst übergibt note_number: None -> first-reference-note-number ist leer.
    //    CSL-1.0 darf <text term="ibid"/> dabei nicht unterdrücken.
    for style_name in ["stadtarchiv.csl", "stadtarchiv_lang.csl"] {
        let (_path, style, _label) =
            resolve_csl_file_and_style(&resolver, None, style_name).expect(style_name);
        let mut driver = BibliographyDriver::new();
        driver.citation(CitationRequest::new(
            vec![CitationItem::with_entry(e_book)],
            &style,
            de.clone(),
            &locales,
            None,
        ));
        driver.citation(CitationRequest::new(
            vec![CitationItem::with_entry(e_book)],
            &style,
            de.clone(),
            &locales,
            None,
        ));
        driver.citation(CitationRequest::new(
            vec![CitationItem::with_locator(
                e_book,
                Some(SpecificLocator(Locator::Page, LocatorPayload::Str("200"))),
            )],
            &style,
            de.clone(),
            &locales,
            None,
        ));
        let rendered = driver.finish(BibliographyRequest::new(&style, de.clone(), &locales));
        let c1 = elem_to_plain(&rendered.citations[1].citation);
        let c2 = elem_to_plain(&rendered.citations[2].citation);
        assert!(
            c1.contains("Ebd.") && !c1.contains("wie Anm."),
            "{style_name}: direkter Folgebeleg ohne note_number muss 'Ebd.' (ohne 'wie Anm.') liefern, erhielt: {c1:?}"
        );
        assert!(
            c2.contains("Ebd.") && c2.contains("200") && !c2.contains("wie Anm."),
            "{style_name}: Folgebeleg mit Seitenzahl ohne note_number muss 'Ebd., S. 200.' (ohne 'wie Anm.') liefern, erhielt: {c2:?}"
        );
    }

    // 2. Staging-Fallback-Shim prüft <text variable="first-reference-note-number" .../>
    let sample = br#"<text variable="first-reference-note-number" prefix="(wie Anm. " suffix=")"/>"#;
    let patched = String::from_utf8(sm_core::book_export::inject_first_note_number_fallback(sample)).unwrap();
    assert!(patched.contains(r#"<if variable="first-reference-note-number">"#));
    assert!(patched.contains(r#"<text value="&#xE000;" prefix="(wie Anm. " suffix=")"/>"#));
    let untouched = br#"<text variable="title" form="short"/>"#;
    assert_eq!(sm_core::book_export::inject_first_note_number_fallback(untouched), untouched);

    // 3. Staged Jahrbuch-Kompilierung mit manueller Fußnote, direktem Folgebeleg und späterem Folgebeleg in #infobox[...]
    let dir = temp_dir("infobox_ebd");
    let _ = fs::remove_dir_all(&dir);
    let project = create_project_with_template(&dir, "Archivband", "Anna Test", "jahrbuch", Some("jahrbuch")).unwrap();
    fs::write(dir.join("literatur.bib"), TEST_BIB).unwrap();
    let ch1 = project.manifest.chapters[0].file.clone();
    fs::write(
        dir.join(&ch1),
        "= Beitrag\n\nVorab.#footnote[Manuelle Anmerkung.]\nErster Beleg.@mueller1825\nDirekt.@mueller1825\nDazwischen.@zwei_autoren\nSpäter.@mueller1825\n\n#infobox(titel: \"Hinweis\")[Mit Seite.#cite(<mueller1825>, supplement: [S. 99])]\n",
    )
    .unwrap();

    let proj_resolver = ResourceResolver::new(Some(dir.clone()), dir.clone(), root.join("assets"));
    let prepared = prepare_book_export(&project, &proj_resolver, &HashMap::new(), "de").unwrap();
    let presets = load_presets_from_dir(&root.join("assets/presets")).unwrap();
    let preset = presets.iter().find(|p| p.id == "jahrbuch").unwrap();
    let cfg = preset.to_effective_config(&ExportOverrides {
        title: Some("Archivband".to_string()),
        ..Default::default()
    });

    let out_pdf = dir.join("infobox_ebd.pdf");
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
    .expect("PDF mit #infobox und aufeinanderfolgendem @mueller1825 kompilieren");

    assert!(res.warnings.iter().all(|w| !w.contains("converge")), "Konvergenzwarnung: {:?}", res.warnings);
    assert!(fs::read(&out_pdf).unwrap().starts_with(b"%PDF-"));
    let _ = fs::remove_dir_all(&dir);
}
