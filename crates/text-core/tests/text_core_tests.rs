use std::fs;
use std::path::PathBuf;

use sm_core::resources::{load_resource_manifest, validate_resource_entry_hashes};
use sm_core::HintSource;
use text_core::{
    check_chapter_consistency, classify_text, detect_foreign_languages, entity_hit_to_taxo_draft,
    extract_entities_heuristic, extract_time_expressions, filter_punctuation_to_comma_hints,
    find_confusable_candidates, find_duplicates, find_note_echoes, llm_models_dir,
    mask_prosa_typst_length_preserving, reconstruct_punctuated_transcript, scan_gguf_models,
    time_hit_to_taxo_draft, OnnxModelCache, ProsaShield, PunctWordPrediction,
};

#[test]
fn t0_mask_is_length_preserving_and_protects_all_prosa_typst_macros() {
    let src = "\
= Überschrift mit das und dass
Über die Brücke ging er @mueller2024 und sah #bild(\"pfad/bild.png\", breite: 80%) sowie #vollbild(\"titel.jpg\").
Danach #rezept(\"kuchen.cook\") und #footnote[Ein Hinweis mit weil und @schmidt2020.] sowie #notiz(prio: \"info\")[Notiztext].
Er setzte #reg(\"Weimar\") und #anker(\"weimar\") und zitierte #lang(\"la\")[Si vis pacem, para bellum.].
`code weil` // kommentar weil
Ende.";

    let masked = mask_prosa_typst_length_preserving(src);
    assert_eq!(masked.chars().count(), src.chars().count());
    assert!(!masked.contains("bild.png"));
    assert!(!masked.contains("titel.jpg"));
    assert!(!masked.contains("kuchen.cook"));
    assert!(!masked.contains("mueller2024"));
    assert!(!masked.contains("schmidt2020"));
    assert!(!masked.contains("Si vis pacem"));
    assert!(!masked.contains("code weil"));
    assert!(!masked.contains("kommentar weil"));
    assert!(masked.contains("Über die Brücke ging er"));
    assert!(masked.contains("Ende."));
}

#[test]
fn t0_prosa_shield_roundtrips_without_data_loss() {
    let src = "Ein Text mit #bild(\"a.png\"), #vollbild(\"b.jpg\"), #rezept(\"r.cook\"), @zitat2024, #footnote[Fußnote] und #reg(\"Ort\").";
    let (protected, shield) = ProsaShield::protect(src);
    assert!(shield.token_count() >= 6, "tokens={}", shield.token_count());
    assert!(!protected.contains("#bild("));
    assert!(!protected.contains("@zitat2024"));
    assert!(!protected.contains("#footnote["));
    assert!(!protected.contains("#rezept("));
    assert_eq!(shield.restore(&protected), src);
}

#[test]
fn t6_detects_foreign_languages_and_skips_tagged_lang_macro() {
    assert_eq!(classify_text("Die historische Quelle beschreibt den Vorgang genau.").lang, "de");
    assert_eq!(classify_text("To be or not to be, that is the question.").lang, "en");
    assert_eq!(classify_text("La liberté consiste à pouvoir faire tout ce qui ne nuit pas.").lang, "fr");
    assert_eq!(classify_text("Si vis pacem, para bellum.").lang, "la");
    assert_eq!(classify_text("Nel mezzo del cammin di nostra vita mi ritrovai.").lang, "it");
    assert_eq!(classify_text("En un lugar de la Mancha, de cuyo nombre no quiero acordarme.").lang, "es");

    let src = "Über Rom hieß es: „Si vis pacem, para bellum.“ Und schon getaggt: #lang(\"en\")[To be or not to be, that is the question.]";
    let hits = detect_foreign_languages(src, "de", 3, 14, 0.54);
    assert_eq!(hits.len(), 1, "hits={hits:?}");
    assert_eq!(hits[0].lang, "la");
    assert!(hits[0].replacement.starts_with("#lang(\"la\")["));
    // Exakter UTF-16-Slice (inkl. Umlaut 'Ü' am Anfang)
    let u16s: Vec<u16> = src.encode_utf16().collect();
    let extracted = String::from_utf16(&u16s[hits[0].from_utf16..hits[0].to_utf16]).unwrap();
    assert_eq!(extracted, hits[0].original);
}

#[test]
fn t1_strict_word_diff_filter_never_modifies_words_and_sets_ai_source() {
    let src = "Er blieb zu Hause weil es regnete.";
    // "weil" startet bei Char 18, "Hause" endet bei Char 17
    let preds = vec![
        PunctWordPrediction { word: "Er".into(), start: 0, end: 2, existing: "".into(), label: "0".into(), prob: 0.99 },
        PunctWordPrediction { word: "blieb".into(), start: 3, end: 8, existing: "".into(), label: "0".into(), prob: 0.99 },
        PunctWordPrediction { word: "zu".into(), start: 9, end: 11, existing: "".into(), label: "0".into(), prob: 0.99 },
        PunctWordPrediction { word: "Hause".into(), start: 12, end: 17, existing: "".into(), label: ",".into(), prob: 0.92 },
        PunctWordPrediction { word: "weil".into(), start: 18, end: 22, existing: "".into(), label: "0".into(), prob: 0.99 },
        // Falsches Wort muss strikt verworfen werden!
        PunctWordPrediction { word: "FALSCH".into(), start: 23, end: 25, existing: "".into(), label: ",".into(), prob: 0.99 },
    ];
    let hints = filter_punctuation_to_comma_hints(src, &preds, 0.78);
    assert_eq!(hints.len(), 1);
    assert_eq!(hints[0].source, HintSource::Ai);
    assert_eq!(hints[0].suggestion, ",");
    assert_eq!(hints[0].start, 17);

    let polished = reconstruct_punctuated_transcript(src, &preds, 0.78);
    assert_eq!(polished, "Er blieb zu Hause, weil es regnete.");
}

#[test]
fn t4_finds_all_german_confusable_pairs_with_case_preservation_and_mask_safety() {
    let src = "Das war gut dass du da bist seid gestern wieder oder wider viel fiel den denn wen wenn in ihn im ihm tod tot waise weise weiße lehre leere #bild(\"das und dass.png\").";
    let masked = mask_prosa_typst_length_preserving(src);
    let cands = find_confusable_candidates(src, &masked);
    let found_lower: Vec<String> = cands.iter().map(|c| c.original.to_lowercase()).collect();

    for word in [
        "das", "dass", "seid", "wieder", "wider", "viel", "fiel", "den", "denn",
        "wen", "wenn", "in", "ihn", "im", "ihm", "tod", "tot", "waise", "weise", "weiße",
        "lehre", "leere",
    ] {
        assert!(found_lower.contains(&word.to_string()), "missing {word} in {found_lower:?}");
    }
    // Erstes Wort ist "Das" -> Alternative muss "Dass" (groß) sein
    assert_eq!(cands[0].original, "Das");
    assert_eq!(cands[0].alternatives, vec!["Dass".to_string()]);
    // Keine \0-Masken im Satzfenster
    assert!(cands.iter().all(|c| !c.sentence_masked.contains('\0')));
    // Nichts aus dem maskierten #bild(...)
    assert!(cands.iter().all(|c| !c.sentence_masked.contains("bild")));
}

#[test]
fn t2_t3_extract_entities_times_and_build_taxo_drafts() {
    let src = "Am 14. Juli 1789 sprach Friedrich Schiller in Weimar über die Aufklärung. Mitte des 18. Jahrhunderts wurde im Frühjahr des folgenden Jahres die Universität Jena erwähnt.";
    let entities = extract_entities_heuristic(src, &[], &[]);
    assert!(entities.iter().any(|e| e.text.contains("Friedrich Schiller")), "entities={entities:?}");
    assert!(entities.iter().any(|e| e.text.contains("Weimar")), "entities={entities:?}");
    let draft_e = entity_hit_to_taxo_draft(&entities[0], None);
    assert!(!draft_e.title.is_empty());
    assert!(!draft_e.suggested_id.is_empty());

    let times = extract_time_expressions(src);
    let labels: Vec<&str> = times.iter().map(|t| t.date_label.as_str()).collect();
    assert!(labels.iter().any(|l| l.contains("14. Juli 1789")), "times={labels:?}");
    assert!(labels.iter().any(|l| l.to_lowercase().contains("mitte des 18. jahrhunderts")), "times={labels:?}");
    assert!(labels.iter().any(|l| l.to_lowercase().contains("aufklärung")), "times={labels:?}");
    assert!(labels.iter().any(|l| l.to_lowercase().contains("frühjahr des folgenden jahres")), "times={labels:?}");
    let draft_t = time_hit_to_taxo_draft(&times[0], "kapitel_1.typ", None);
    assert_eq!(draft_t.date.as_deref(), Some(times[0].date_label.as_str()));
}

#[test]
fn t5_note_echo_duplicates_and_consistency_work_with_zero_mb_basis() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join("notizen")).unwrap();
    fs::create_dir_all(root.join("taxo")).unwrap();

    fs::write(
        root.join("literatur.bib"),
        "@book{mueller1848,\n  author = {Mueller, Hans},\n  title = {Die Revolution in Weimar},\n  year = {1848}\n}\n",
    )
    .unwrap();
    fs::write(
        root.join("notizen/recherche.md"),
        "Die Revolution in Weimar im Jahr 1848 führte zu wichtigen Versammlungen im Rathaus und neuen Verfassungen @mueller1848.",
    )
    .unwrap();
    fs::write(
        root.join("kapitel_1.typ"),
        "Die große Revolution in Weimar begann im Frühjahr 1848 mit einer langen Versammlung im Rathaus der Stadt und vielen Bürgern.",
    )
    .unwrap();
    fs::write(
        root.join("kapitel_2.typ"),
        "Die große Revolution in Weimar begann im Frühjahr 1848 mit einer langen Versammlung im Rathaus der Stadt und vielen Bürgern.",
    )
    .unwrap();
    fs::write(
        root.join("taxo/weimar.taxo"),
        "---\ntitle: Weimar\ncategory: ort\ndate: 1848\n---\nStadt der Revolution.\n",
    )
    .unwrap();

    let echoes = find_note_echoes("Revolution in Weimar 1848 im Rathaus", root, None, 5);
    assert!(!echoes.is_empty(), "expected note echo");
    assert_eq!(echoes[0].engine, "lexical");
    assert!(echoes[0].cite_keys.contains(&"mueller1848".to_string()));

    let dups = find_duplicates(root, None, 0.70, 5);
    assert!(!dups.is_empty(), "expected duplicate hit across chapters");

    let consistency = check_chapter_consistency(root, "kapitel_1.typ", "In Weimar geschah 1849 etwas anderes.");
    assert!(!consistency.chapter_context.cards.is_empty());
    assert!(consistency.findings.iter().any(|f| f.kind == "year_mismatch"));
}

#[test]
fn byom_scanner_and_cache_unload_work_cleanly() {
    let dir = tempfile::tempdir().unwrap();
    assert!(scan_gguf_models(dir.path()).is_empty());

    let llm_dir = llm_models_dir(dir.path());
    fs::create_dir_all(&llm_dir).unwrap();
    fs::write(llm_dir.join("mein-modell-Q4_K_M.gguf"), vec![0u8; 4096]).unwrap();
    fs::write(llm_dir.join("ignoriere.txt"), "not a model").unwrap();

    let found = scan_gguf_models(dir.path());
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].filename, "mein-modell-Q4_K_M.gguf");
    assert_eq!(found[0].quant_hint, "Q4_K_M");

    let mut cache = OnnxModelCache::new();
    assert_eq!(cache.unload_all(), 0);
}

#[test]
fn resources_manifest_has_no_large_llm_and_valid_text_core_hashes() {
    let assets_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let entries = load_resource_manifest(&assets_dir).unwrap();
    assert!(!entries.iter().any(|e| e.id.contains("qwen") || e.id.contains("gemma") || e.id.contains("llama")));

    let tc_entries: Vec<_> = entries.iter().filter(|e| e.category == "text_core").collect();
    assert_eq!(tc_entries.len(), 4);
    for e in tc_entries {
        validate_resource_entry_hashes(e).unwrap_or_else(|err| panic!("invalid entry {}: {err}", e.id));
    }
}
