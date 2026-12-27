use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use sm_core::{
    build_chapter_context, find_co_occurrences, import_taxo_from_external, init_taxo_profile,
    list_taxo_cards, migrate_legacy_yaml, save_taxo_card, scan_chapter_radar, taxo_dir,
    taxo_engine_name, ProjectVocabulary, TaxoCard, TaxoDraft,
};

fn temp_dir(name: &str) -> PathBuf {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!("sm_taxo_test_{name}_{stamp}"))
}

#[test]
fn taxo_card_roundtrip_and_profile_loading() {
    let dir = temp_dir("roundtrip");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();

    let profile = init_taxo_profile(&dir, "allgemein").expect("Profil anlegen");
    assert_eq!(profile.engine, taxo_engine_name());
    assert!(profile.categories.contains(&"figur".to_string()));

    let mut card = TaxoCard {
        id: "anna_beispiel".to_string(),
        title: "Anna Beispiel".to_string(),
        category: "figur".to_string(),
        parent: Some("dessau".to_string()),
        date: Some("1819".to_string()),
        synonyms: vec!["Die Archivarin".to_string()],
        tags: vec!["hauptfigur".to_string(), "glossar".to_string()],
        body: "Forscht im @Schloss{dessau} mit ~Anna B.{kurz}. #geduldig &Kennt{wilhelm_mueller}."
            .to_string(),
        ..Default::default()
    };
    card.fields
        .insert("rolle".to_string(), "Protagonistin".to_string());

    let saved = save_taxo_card(&dir, &card).expect("Zettel speichern");
    assert_eq!(saved.id, "anna_beispiel");
    assert_eq!(saved.title, "Anna Beispiel");
    assert_eq!(saved.category, "figur");
    assert_eq!(saved.parent.as_deref(), Some("dessau"));
    assert!(saved.synonyms.iter().any(|s| s == "Die Archivarin"));
    assert!(saved.tags.iter().any(|t| t == "hauptfigur"));
    assert_eq!(
        saved.fields.get("rolle").map(String::as_str),
        Some("Protagonistin")
    );

    let (_prof2, list) = list_taxo_cards(&dir).expect("Zettel listen");
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].title, "Anna Beispiel");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn taxo_external_import_copies_portrait_and_profile() {
    let dir = temp_dir("import");
    let _ = fs::remove_dir_all(&dir);
    let ext = dir.join("ext");
    let proj = dir.join("proj");
    fs::create_dir_all(&ext).unwrap();
    fs::create_dir_all(&proj).unwrap();

    fs::write(ext.join(".profile.toml"), "[profile]\nname = \"extern\"\nfile_extension = \".taxo\"\n").unwrap();
    let taxo_file = ext.join("mueller.taxo");
    fs::write(
        &taxo_file,
        "---\ntitle: Wilhelm Müller\ncategory: autor\n---\n\nDichter in Dessau.\n",
    )
    .unwrap();
    fs::write(ext.join("mueller.portrait.svg"), "<svg xmlns=\"http://www.w3.org/2000/svg\"></svg>").unwrap();

    let imported = import_taxo_from_external(&proj, &[taxo_file]).expect("Import");
    assert_eq!(imported.len(), 1);
    assert_eq!(
        imported[0].portrait_rel.as_deref(),
        Some("taxo/mueller.portrait.svg")
    );
    assert!(taxo_dir(&proj).join(".profile.toml").is_file());
    assert!(taxo_dir(&proj).join("mueller.portrait.svg").is_file());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn taxo_migrates_legacy_yaml_files() {
    let dir = temp_dir("yaml");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();

    let yaml = dir.join("zeitschiene.yaml");
    fs::write(
        &yaml,
        r#"- title: Ankunft in Dessau
  date: "1819-05-12"
  text: Beginn der Archivarbeit.
- title: Fund im Schloss
  date: "1820-02-01"
  text: Alte Briefe entdeckt.
"#,
    )
    .unwrap();

    let migrated = migrate_legacy_yaml(&dir, &yaml).expect("Migration");
    assert_eq!(migrated.len(), 2);
    assert_eq!(migrated[0].category, "ereignis");
    assert_eq!(migrated[0].date.as_deref(), Some("1819-05-12"));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn taxo_radar_co_occurrences_vocab_and_context_hooks() {
    let dir = temp_dir("radar");
    let _ = fs::remove_dir_all(&dir);
    let data = dir.join("data");
    fs::create_dir_all(&data).unwrap();

    let c1 = save_taxo_card(
        &dir,
        &TaxoCard {
            id: "quebradon".to_string(),
            title: "Quebradon".to_string(),
            category: "ort".to_string(),
            synonyms: vec!["Nebelfeste".to_string()],
            ..Default::default()
        },
    )
    .unwrap();
    let c2 = save_taxo_card(
        &dir,
        &TaxoCard {
            id: "elara".to_string(),
            title: "Elara".to_string(),
            category: "figur".to_string(),
            synonyms: vec!["Sternwächterin".to_string()],
            ..Default::default()
        },
    )
    .unwrap();

    let text = r#"= Prolog

In der Nebelfeste herrschte Stille.
Dort stand die Sternwächterin.#anker("elara")

== Marktplatz

Nur Quebradon wird hier erwähnt.
"#;
    let hits = scan_chapter_radar(&[c1.clone(), c2.clone()], "kapitel/01.typ", "Prolog", text);
    assert!(hits.iter().any(|h| h.card_id == "quebradon" && h.source == "synonym"));
    assert!(hits.iter().any(|h| h.card_id == "elara" && h.source == "anker"));

    let co = find_co_occurrences(&hits, &["quebradon".to_string(), "elara".to_string()]);
    assert_eq!(co.len(), 1);
    assert_eq!(co[0].section, "Prolog");

    // ProjectVocabulary übernimmt TaxoLang-Titel & Synonyme automatisch
    let vocab = ProjectVocabulary::load(Some(&dir), &data).unwrap();
    assert!(vocab.contains("Quebradon"));
    assert!(vocab.contains("Nebelfeste"));
    assert!(vocab.contains("Elara"));
    assert!(vocab.to_dto().taxo_words.iter().any(|w| w == "Nebelfeste"));

    // KI-freie ProjektGedächtnis-Hooks
    let ctx = build_chapter_context(&[c1, c2], "kapitel/01.typ", text, Some((1, 5)));
    assert_eq!(ctx.cards.len(), 2);

    let draft = TaxoDraft {
        suggested_id: "neu_ort".to_string(),
        title: "Neuer Ort".to_string(),
        category: "ort".to_string(),
        body: "Kurzer Entwurf.".to_string(),
        ..Default::default()
    };
    let draft_card = draft.to_card();
    assert_eq!(draft_card.id, "neu_ort");
    assert!(!taxo_dir(&dir).join("neu_ort.taxo").exists());

    let _ = fs::remove_dir_all(&dir);
}
