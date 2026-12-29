# Spec 021: Lokale KI (`text_core`) & ProjektGedächtnis

**Status:** Bereit zur Umsetzung  
**Baut auf:** Spec 006 (`prosa_lexer.rs`), Spec 010 (Ressourcen-Downloader), Spec 011 (Korrekturmarkierungen), Spec 012 (Komma-Weiche), Spec 014 (TaxoLang-Hooks), Spec 020 (`hardware.rs` & `SpeechEngine`)  
**Ziel:** Native, 100 % offline laufende Integration des lokalen Rust-Crates `text_core` (ohne PyO3), ressourcenschonendes Async-Streaming sowie das Scharfschalten der vorbereiteten KI-Schnittstellen (T2/T3-Zettelentwürfe, T5-ProjektGedächtnis, KI-Kommaregeln, Prosa-Typst-Lektorat).

---

## 1. Architektur & Ressourcen-Schutz (`crates/sm-ai`)
* **Entkoppelter Adapter-Crate (`crates/sm-ai`):**
  * Bindet das lokale `text_core`-Crate über eine optionale Pfad-Abhängigkeit (z. B. `../text_core`) hinter dem Cargo-Feature **`local-ai`** ein (analog zu `taxolang` in Spec 014).
  * Ohne aktiviertes Feature (z. B. bei einem frischen GitHub-Clone ohne lokales `text_core`-Repo) greift ein kompakter No-Op-/Fallback-Adapter, sodass das gesamte Projekt jederzeit fehlerfrei baut und 100 % nutzbar bleibt.
* **Echtes Async-Streaming:**
  * Alle Anfragen laufen im Tokio-Hintergrund-Thread und streamen Token für Token per Tauri-Channel (`ai://stream`) ins rechte Werkbank-Panel.
  * Laufende Anfragen lassen sich jederzeit verzögerungsfrei abbrechen (`Esc` / Stop-Button).
* **RAM-/VRAM-Hygiene & Koordination mit Spec 020:**
  * Nutzt `sm-core::hardware` (Spec 020) für Backend-/Modell-Empfehlungen im Ressourcen-Downloader (Spec 010).
  * **Lazy-Load:** Modelle werden erst bei tatsächlicher Nutzung geladen.
  * **Idle-Unload:** Nach konfigurierbarer Leerlaufzeit (Standard: 10 Minuten) gibt `sm-ai` das Modell automatisch frei.
  * **Gegenseitige Rücksichtnahme:** Startet der Nutzer das Diktat (Spec 020) bei aktivem RAM-/VRAM-Schutz (Standard bei ≤ 8 GB VRAM), wird das `text_core`-Modell sauber entladen (und umgekehrt).
* **Modell-Ablage:** Standardmäßig `<data_dir>/models/text_core/` oder ein vom Nutzer gewählter lokaler Modell-Ordner; optionales Nachladen über den SHA-256-Ressourcen-Downloader (Spec 010).

---

## 2. Scharfschalten der vorbereiteten Schnittstellen

### 2.1 TaxoLang-Notizkasten (Spec 014)
* **T2/T3-Zettelentwürfe:** Im `TaxoCardEditor` oder per Rechtsklick auf eine markierte Textstelle erzeugt `text_core` einen `.taxo`-Zettelentwurf passend zur aktiven `.profile.toml` (inkl. Felder und `~`-Synonyme). Der Entwurf öffnet sich stets im Editor zur Prüfung vor dem Speichern.
* **T5-ProjektGedächtnis (Konsistenz-Check):** Nutzt `build_chapter_context` aus Spec 014, um relevante Zettel aus `<projekt>/taxo/` als Fakten-Kontext heranzuziehen und das aktuelle Kapitel auf Widersprüche bei Namen, Jahreszahlen, Ortsangaben oder Figuren-Merkmalen zu prüfen.

### 2.2 KI-Kommaregeln (Spec 012)
* Dockt direkt an `CommaHint` mit `HintSource::Ai` im Lektorats-Tab an und ergänzt die schnellen 80/20-Regeln optional um die kniffligen ~20 % (verschachtelte Nebensätze, Appositionen, erweiterte Infinitive).

### 2.3 Prosa-Typst-Lektorat (Spec 011)
* Vorschläge überschreiben **niemals** stillschweigend den Manuskripttext.
* Per Klick lassen sich Ergebnisse wahlweise übernehmen als:
  * **Korrekturmarkierung:** `#sub[alt][neu]` (bleibt im normalen Review-Fluss mit `[Annehmen]` / `[Ablehnen]`),
  * **Lektorats-Blase:** `#notiz(prio: "info")[...]`,
  * oder schlicht in die Zwischenablage kopieren.

---

## 3. Rechtes Werkbank-Panel & Prosa-Typst-Schutzschild
* **Aufgaben statt Prompt-Raten (Sub-Tab „KI-Werkstatt“):**
  * *Absatz glätten / straffen*
  * *Stil- & Lesbarkeits-Feedback*
  * *Abstract / Zusammenfassung* (ideal für Jahrbuch-Beiträge)
  * *Konsistenz-Check (ProjektGedächtnis)*
  * Freies Rückfragefeld zum aktuell markierten Abschnitt
* **Prosa-Typst-Schutzschild (auf Basis von `prosa_lexer.rs`, Spec 006):**
  * Vor der Übergabe an `text_core` maskiert `sm-ai` automatisch Prosa-Typst-Bausteine (`#bild(...)`, `#vollbild(...)`, `#rezept(...)`, `@zitat`, `#footnote[...]`, `#reg(...)`, `#anker(...)`) durch eindeutige Platzhalter und setzt sie in der Antwort exakt wieder ein — Zitierschlüssel und Bildpfade bleiben garantiert unbeschädigt.

---

## Akzeptanzkriterien (Definition of Done)
- [ ] **Feature-Entkopplung:** Workspace baut und testet fehlerfrei sowohl **ohne** als auch **mit** `--features local-ai`.
- [ ] **Streaming & RAM-Schutz:** Antworten streamen flüssig ins Werkbank-Panel, lassen sich jederzeit abbrechen und entladen das Modell nach Idle-Zeit sowie bei Koordination mit der Diktat-Engine (`SpeechEngine`, Spec 020).
- [ ] **Schnittstellen:** T2/T3-Zettelentwürfe, T5-Konsistenz-Check, `HintSource::Ai`-Kommahinweise und die Übernahme als `#sub[alt][neu]` / `#notiz(prio: "info")[...]` funktionieren zuverlässig.
- [ ] **Syntax-Schutzschild:** Unit-Tests belegen, dass Prosa-Typst-Bausteine (`#bild`, `@zitat`, `#footnote`, `#rezept`) durch das Maskieren/Demaskieren unverändert erhalten bleiben.

---

## Explizite Nicht-Ziele für Spec 021
- Die gemeinsame Hardware-/GPU-Erkennung liegt bereits in **Spec 020** (`crates/sm-core/src/hardware.rs`).
