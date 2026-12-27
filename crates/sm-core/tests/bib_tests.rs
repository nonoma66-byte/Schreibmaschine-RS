use std::fs;
use std::net::IpAddr;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use sm_core::{
    delete_bib_entry, detect_manual_bib_section, extract_html_metadata_to_bib,
    follow_redirects_with_policy, generate_citation_key, import_bibtex_clipboard, is_blocked_ip,
    is_valid_isbn_checksum, load_bib_entries, parse_bib_entries, parse_dc_xml_to_bib,
    parse_manual_bibliography, run_bib_hygiene, sanitize_url, scan_bib_radar,
    scan_footnote_citation_matches, serialize_bib_entry, upsert_bib_entry,
    validate_and_resolve_public_url, BibEntry, BibHygieneKind, CoreError,
};

fn temp_dir(name: &str) -> PathBuf {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("sm_spec015_{name}_{stamp}"));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn bibtex_roundtrip_preserves_comments_and_unknown_fields() {
    let dir = temp_dir("roundtrip");
    let raw = r#"% Kommentarzeile im Kopf
@book{mueller1825,
  author = {Müller, Wilhelm},
  title = {Gedichte aus Dessau},
  shorttitle = {Gedichte},
  year = {1825},
  custom_archiv_note = {Erstausgabe im Bestand A}
}

@misc{akte42,
  title = {Bauakte Elbbrücke},
  archive = {Stadtarchiv Dessau-Roßlau},
  archive_location = {Rep. 12},
  call-number = {Nr. 42}
}
"#;
    fs::write(dir.join("literatur.bib"), raw).unwrap();

    let entries = load_bib_entries(&dir, None).unwrap();
    assert_eq!(entries.len(), 2);
    assert_eq!(
        entries[0].get_field("custom_archiv_note"),
        Some("Erstausgabe im Bestand A")
    );
    assert!(entries[1].is_manuscript());

    // Einen Eintrag aktualisieren, dabei Kommentar und Sonderfeld erhalten
    let mut updated = entries[0].clone();
    updated.set_field("address", "Dessau");
    upsert_bib_entry(&dir, None, Some("mueller1825"), &updated).unwrap();

    let after = fs::read_to_string(dir.join("literatur.bib")).unwrap();
    assert!(after.contains("% Kommentarzeile im Kopf"));
    assert!(after.contains("custom_archiv_note = {Erstausgabe im Bestand A}"));
    assert!(after.contains("address = {Dessau}"));
    assert!(after.contains("call-number = {Nr. 42}"));

    // Serialisierung prüfen & Löschen prüfen
    let ser = serialize_bib_entry(&entries[1]);
    assert!(parse_bib_entries(&ser).len() == 1);
    assert!(delete_bib_entry(&dir, None, "akte42").unwrap());
    assert_eq!(load_bib_entries(&dir, None).unwrap().len(), 1);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn citation_key_generator_handles_umlauts_and_collisions() {
    let mut existing = Vec::new();
    let k1 = generate_citation_key("Müller, Wilhelm", "1825", "Dessauer Lieder", &existing);
    assert_eq!(k1, "mueller1825");
    existing.push(k1);

    let k2 = generate_citation_key("Dr. Wilhelm Müller", "1825", "Die Dessauer Chronik", &existing);
    assert_eq!(k2, "mueller_1825_dessauer");
    existing.push(k2);

    let k3 = generate_citation_key("Müller, Wilhelm", "1825", "Dessauer Notizen", &existing);
    assert_eq!(k3, "mueller_1825_dessauera");
}

#[test]
fn ssrf_blocks_schemes_private_ips_and_strips_tracking() {
    // Verbotene Schemata
    for bad in [
        "file:///etc/passwd",
        "ftp://example.com/file",
        "javascript:alert(1)",
        "data:text/html,<h1>x</h1>",
        "/lokaler/pfad.html",
    ] {
        assert!(sanitize_url(bad).is_err(), "Schema hätte blockiert werden müssen: {bad}");
    }

    // Tracking-Parameter entfernen
    let cleaned = sanitize_url(
        "https://example.org/artikel?id=42&utm_source=x&utm_medium=y&fbclid=abc&gclid=def&mc_cid=1&si=99\n",
    )
    .unwrap();
    assert_eq!(cleaned, "https://example.org/artikel?id=42");

    // Blockierte IP-Bereiche
    for ip_str in [
        "127.0.0.1",
        "127.5.6.7",
        "10.0.0.1",
        "172.16.0.5",
        "192.168.1.10",
        "169.254.169.254",
        "::1",
        "::ffff:127.0.0.1",
        "::ffff:192.168.1.1",
        "fc00::1",
        "fe80::1",
    ] {
        let ip: IpAddr = ip_str.parse().unwrap();
        assert!(is_blocked_ip(ip), "IP hätte blockiert werden müssen: {ip_str}");
    }

    // Öffentliche IP erlaubt
    assert!(!is_blocked_ip("93.184.216.34".parse().unwrap()));

    // Lokale Hostnamen & Literale direkt abgewiesen
    for bad_url in [
        "http://localhost/admin",
        "http://127.0.0.1:8080/",
        "http://169.254.169.254/latest/meta-data/",
        "http://[::1]/",
        "http://192.168.0.1/",
        "http://foo.local/",
    ] {
        assert!(
            validate_and_resolve_public_url(bad_url).is_err(),
            "SSRF-Ziel hätte blockiert werden müssen: {bad_url}"
        );
    }
}

#[test]
fn ssrf_redirect_policy_blocks_private_target_and_hop_limit() {
    // Redirect auf Loopback wird beim 2. Hop blockiert
    let err = follow_redirects_with_policy(
        "https://public.example/start",
        |raw| {
            if raw.contains("127.0.0.1") || raw.contains("192.168.") {
                Err(sm_core::CoreError::InvalidPath("blocked".to_string()))
            } else {
                Ok(url::Url::parse(raw).unwrap())
            }
        },
        |u| {
            if u.as_str().contains("/start") {
                Ok((302, Some("http://127.0.0.1/secret".to_string()), String::new()))
            } else {
                Ok((200, None, "ok".to_string()))
            }
        },
    );
    assert!(err.is_err());

    // Mehr als 3 Redirect-Hops werden abgebrochen
    let mut hop_counter = 0usize;
    let err2 = follow_redirects_with_policy(
        "https://public.example/0",
        |raw| Ok(url::Url::parse(raw).unwrap()),
        |_u| {
            hop_counter += 1;
            Ok((
                302,
                Some(format!("https://public.example/{hop_counter}")),
                String::new(),
            ))
        },
    );
    assert!(err2.is_err());
    assert!(hop_counter <= 4);
}

#[test]
fn html_metadata_always_creates_online_entry_with_urldate() {
    let html = r#"
    <html><head>
      <meta property="og:title" content="Stadtgeschichte online" />
      <meta name="author" content="Stadtarchiv Dessau" />
      <meta property="article:published_time" content="2024-09-12T10:00:00Z" />
      <title>Fallback</title>
    </head><body></body></html>
    "#;
    let entry = extract_html_metadata_to_bib(
        "https://example.org/seite?utm_source=test&id=7",
        html,
        "2026-12-27",
        &[],
    );
    assert_eq!(entry.entry_type, "online");
    assert_eq!(entry.get_field("title"), Some("Stadtgeschichte online"));
    assert_eq!(entry.get_field("author"), Some("Stadtarchiv Dessau"));
    assert_eq!(entry.get_field("year"), Some("2024"));
    assert_eq!(entry.get_field("url"), Some("https://example.org/seite?id=7"));
    assert_eq!(entry.get_field("urldate"), Some("2026-12-27"));
}

#[test]
fn bib_hygiene_detects_duplicates_missing_fields_and_dead_refs_without_label_false_positives() {
    let raw = r#"
@book{a1,
  author = {Müller, Anna},
  title = {Geschichte der Stadt Dessau im Wandel},
  year = {2020},
  doi = {10.1234/abc},
  isbn = {978-3-16-148410-0}
}
@book{a1,
  author = {Müller, Anna},
  title = {Geschichte der Stadt Dessau im Wandel},
  year = {2020},
  doi = {https://doi.org/10.1234/abc},
  isbn = {9783161484100}
}
@book{a2,
  author = {Müller, Anna},
  title = {Geschichte der Stadt Dessau im Wandel},
  year = {2021}
}
@online{web_incomplete,
  title = {Ohne Abrufdatum},
  url = {https://example.org/x}
}
@book{unused_book,
  author = {Schulz, Otto},
  title = {Ganz anderes Thema},
  year = {1999}
}
"#;
    let entries = parse_bib_entries(raw);
    let chapters = vec![(
        "kap1.typ".to_string(),
        "Kapitel 1".to_string(),
        "Text mit @a1 und @unbekannt sowie @tab-1.\n#figure(table(columns: 1, [A])) <tab-1>\n"
            .to_string(),
    )];
    let radar = scan_bib_radar(&chapters);
    assert!(radar.iter().any(|h| h.key == "a1"));

    let report = run_bib_hygiene(&entries, &chapters);
    assert!(report.findings.iter().any(|f| f.kind == BibHygieneKind::DuplicateKey));
    assert!(report.findings.iter().any(|f| f.kind == BibHygieneKind::DuplicateDoi));
    assert!(report.findings.iter().any(|f| f.kind == BibHygieneKind::DuplicateIsbn));
    assert!(report.findings.iter().any(|f| f.kind == BibHygieneKind::SimilarTitle));
    assert!(report.incomplete_keys.contains(&"web_incomplete".to_string()));
    assert!(report.unused_keys.contains(&"unused_book".to_string()));
    assert!(report.dead_keys.contains(&"unbekannt".to_string()));
    assert!(!report.dead_keys.contains(&"tab-1".to_string()));
}

#[test]
fn assistant_detects_manual_list_parses_candidates_matches_footnotes_and_clipboard() {
    let existing = vec![BibEntry {
        key: "mueller1825".to_string(),
        entry_type: "book".to_string(),
        fields: vec![
            ("author".to_string(), "Müller, Wilhelm".to_string()),
            ("title".to_string(), "Gedichte aus Dessau".to_string()),
            ("shorttitle".to_string(), "Gedichte".to_string()),
            ("year".to_string(), "1825".to_string()),
        ],
        raw_block: String::new(),
        line: 1,
    }];

    let doc = r#"= Kapitel Eins

Ein Satz mit altem Verweis.#footnote[Vgl. Müller 1825, S. 42.]
Und ein zweiter.#footnote[Bereits verknüpft: @mueller1825.]

== Literatur

- Müller, Wilhelm: Gedichte aus Dessau. Dessau: Ackermann 1825.
- Krause, Gottlieb: Studien zur Anhaltischen Geschichte. Dessau 1902.
"#;
    let sec = detect_manual_bib_section(doc).expect("Literatur-Abschnitt erkannt");
    assert_eq!(sec.heading, "== Literatur");

    let cands = parse_manual_bibliography(&sec.text, &existing);
    assert_eq!(cands.len(), 2);
    assert_eq!(cands[0].duplicate_of.as_deref(), Some("mueller1825"));
    assert!(cands[1].duplicate_of.is_none());

    let fn_matches = scan_footnote_citation_matches(doc, &existing);
    assert_eq!(fn_matches.len(), 1);
    assert_eq!(fn_matches[0].matched_key, "mueller1825");
    assert_eq!(fn_matches[0].locator.as_deref(), Some("S. 42"));
    assert!(fn_matches[0]
        .replacement_text
        .contains("#cite(<mueller1825>, supplement: [S. 42])"));

    // BibTeX-Zwischenablage mit LaTeX-Umlauten & Tracking-URL
    let clip = r#"@online{web1,
  author = {M{\"u}ller, Gro{\ss}},
  title = {Archivseite},
  url = {https://example.org/doc?utm_campaign=x&p=1}
}"#;
    let imported = import_bibtex_clipboard(clip, &existing).unwrap();
    assert_eq!(imported.len(), 1);
    let author = imported[0]
        .fields
        .iter()
        .find(|(k, _)| k == "author")
        .map(|(_, v)| v.as_str());
    let url = imported[0]
        .fields
        .iter()
        .find(|(k, _)| k == "url")
        .map(|(_, v)| v.as_str());
    assert_eq!(author, Some("Müller, Groß"));
    assert_eq!(url, Some("https://example.org/doc?p=1"));
    assert!(imported[0].fields.iter().any(|(k, _)| k == "urldate"));
}

#[test]
fn fetch_error_has_no_invalid_path_prefix_and_isbn_checksum_and_k10plus_dc_parse() {
    let err = sanitize_url("file:///etc/passwd").unwrap_err();
    assert!(matches!(err, CoreError::Fetch(_)));
    let msg = err.to_string();
    assert!(!msg.contains("Ungültiger Pfad"), "Irreführendes Präfix in: {msg}");

    // ISBN-13 / ISBN-10 Prüfziffern
    assert!(is_valid_isbn_checksum("9783150000014"));
    assert!(is_valid_isbn_checksum("9798250508742"));
    assert!(!is_valid_isbn_checksum("9783150000015"));
    assert!(is_valid_isbn_checksum("3150000017"));
    assert!(!is_valid_isbn_checksum("3150000018"));

    // K10plus DC-XML mit <dc:contributor> + Lebensdaten und Ort : Verlag
    let k10_xml = r#"
    <oai_dc:dc>
      <dc:title>Faust. T. 1. Der Tragödie erster Teil</dc:title>
      <dc:contributor>Goethe, Johann Wolfgang von , 1749-1832</dc:contributor>
      <dc:publisher>Stuttgart : Reclam</dc:publisher>
      <dc:date>2016</dc:date>
    </oai_dc:dc>
    "#;
    let entry = parse_dc_xml_to_bib("9783150000014", k10_xml, &[]).expect("DC-XML parsen");
    assert_eq!(entry.get_field("author"), Some("Goethe, Johann Wolfgang von"));
    assert_eq!(entry.get_field("address"), Some("Stuttgart"));
    assert_eq!(entry.get_field("publisher"), Some("Reclam"));
    assert_eq!(entry.get_field("year"), Some("2016"));
}
