# Changelog — Schreibmaschine RS

Alle wesentlichen Änderungen an **Schreibmaschine RS** werden in dieser Datei dokumentiert.

## [v1.0.0] — 2026-12-30 (Erstes stabiles Release)

Von der ersten Beta (`v0.5.0-beta.1`) zur vollständigen **v1.0.0** — Umsetzung der Spezifikationen **006 bis 022** bei stabiler **Plugin-API v3.0**.

### Neu
- **Grafisches Theme-Studio (Spec 022):** Live-Regler für Farben, Schreibtisch, Papier, Eckenradius, Schatten, Milchglas, Schriften, Bewegung & Lock-Key-Indikator, Echtzeit-**WCAG-Kontrast-Ampel** (*AAA / AA / Warnung*), Sound-/Ambience-Kopplung inkl. *Probehören* sowie `.zip`/`.json`-Import & -Export.
- **Hybrid-Ghostwriter (`Strg+P`, Spec 022):** 100 % offline laufende Wortvervollständigung aus aktuellem Kapitel, Projekt-`.typ`, `ProjectVocabulary` und TaxoLang-Namen (`Tab` übernimmt). Blasser Inline-Vorschlag am Zeilenende, ruhige Vorschlags-Kapsel mitten im Text.
- **Alltagshelfer, Blindtext-Werkstatt & `F1`-Hilfe (Spec 022):**
  - Normseiten-/Brief-Trenner (`pageGuides.js`) inkl. Seitenanzeige in der Statusleiste.
  - Suchverlauf & speicherbare Regex-Favoriten (`regex_patterns.toml`).
  - **Editierbarer Blindtext-Tab** in den *Werkstätten* (eigene Vorlagen & Wiederholungen, gespeichert als UTF-8-TOML in `plugin_configs/blindtext.toml`).
  - Einheitliches **3-Reiter-`F1`-Hilfe-Overlay** (Tastenkürzel live, Prosa-Typst-Spickzettel, gerendertes Offline-Handbuch).
  - Optionales Built-in-Plugin **`daisy_wheel`** (Typenrad-Renderer).
  - **Single-Instance** (`tauri-plugin-single-instance`) & Windows-Dateiverknüpfungen (`.smproj`, `.typ`, `.cook`).
- **Lokale KI-Werkstatt `crates/text-core` T0–T6 & BYOM (Spec 021):** Prosa-Typst-Schutzschild (`T0`), Komma-/Zeichensetzungs-Politur (`T1`), NER (`T2`), Zeitfinder (`T3`), Verwechselbare Wörter (`T4`), ProjektGedächtnis & Duplikat-Suche (`T5`), Fremdsprachen-Erkennung (`T6`), gemeinsame `ort`-Laufzeit mit Spec 020 sowie Bring-Your-Own-Model (`.gguf`-Eigenablage).
- **Offline-Diktat `crates/sm-speech` (Spec 020):** Hardware-Erkennung (`sysinfo`), CPU-First-Diktat mit `parakeet-rs` (INT8 ONNX), 48-kHz-Entrauschung (`nnnoiseless`), Silero VAD, TurboBias-Hotwords & Offline-Audio-Transkription (`Strg+Umschalt+D`).
- **Cooklang-Kochbuch `crates/sm-cooklang` (Spec 019):** `#rezept(...)`-Karte mit Live-Portionsskalierung, `.cook`-Editor mit Syntax-Highlighting & Live-Vorschau, `kochbuch.toml`, Zutaten-Register, Warenkunde-Abgleich sowie **Einfügen & Bearbeiten loser `.cook`-Rezepte auch außerhalb von Projekten** inkl. Einzelrezept-PDF-Export.
- **Briefmaschine DIN 5008 (Spec 018):** Absender-Profile (`brief_profile.toml`), Briefkopf-Editor und Offline-Extraktor für Word-Briefvorlagen (`.dotx`/`.docx`).
- **Export, Druckvorstufe, Preflight & Redaktions-Diff (Spec 017):** Optionale Ghostscript- (PDF/X, PDF/A, `/ebook`) & Pandoc-Anbindung (DOCX/EPUB/ODT/HTML), Dokument-Import, einheitlicher Preflight & Druckpaket-ZIP sowie Redaktions-Diff.
- **Layout, `F5`-Vorschau & Buch-Leuchttisch (Spec 016):** `#vollbild`, `#vakat`, Ausbruch-Bilder, `#zweispaltig`, Live-`F5`-Lesevorschau und Doppelseiten-Leuchttisch.
- **Quellen-Werkstatt (Spec 015):** BibTeX-Verwaltung (`literatur.bib`), `stadtarchiv.csl`, SSRF-sicherer Metadaten-Abruf, Fußnoten-Assistent & `bib_hygiene`.
- **TaxoLang-Notizkasten (Spec 014):** Zettel-Editor, Profil-Vorlagen, Kapitel-Radar, `#anker`, `#infobox` & `taxo_verzeichnis`.
- **Modularer Buch-Bauplan & Profi-Buchsatz (Spec 013):** `[[book]]`-Reihenfolge in `projekt.toml`, Register (`#reg`), Fußnoten-Apparat (`Strg+Alt+F`), Schmutztitel/Impressum & Satzspiegel-Feinschliff.
- **Lektorat 1.0 (Spec 011 & 012):** Hunspell-Rechtschreibprüfung (Opt-in-Wörterbücher), Korrekturfahnen (`#ins`/`#del`/`#sub`/`#notiz`), Stil-/Füllwortprüfung, Synonyme, Mikrotypografie, 80/20-Kommavorschläge & Anführungszeichen-Zustandsautomat.
- **Ressourcen-Manager & Projektverwaltung 2.0 (Spec 010):** SHA-256-verifizierte Opt-in-Downloads, Snapshots/Versionen, projektweite Suche & Ersetzen (`Strg+Umschalt+H`) und `.zip`-Projekt-Archivierung.
- **Material-Theming, Mechanik 2.0 & Werkstätten (Spec 006–009):** Typografie & seltene Glyphen, Diagramm-/Tabellen-/Formel-Werkstätten (`#tabelle`, verbundene Zellen, verschachtelte Untertabellen, Inline-SVG-Formeln), `sm-theme://`, eigene HTML-Titelleiste mit Schnellaktionen, Steampunk- & Sci-Fi-2300-Themes, Sprite-Typenhebel, Laser-Modus & konfigurierbare Lineal-Knöpfe.
- **Dokumentation & Referenz-Generator:** Neues [`tools/generate_docs.py`](tools/generate_docs.py) erzeugt [`docs/CODE_REFERENZ.md`](docs/CODE_REFERENZ.md); zusätzliche englische [`README.en.md`](README.en.md).

### Verbessert
- **Obere Titelleiste:** Schlanke Schnellaktionen links (**Neu**, **Öffnen**, **Speichern**, **Rückgängig**, **Wiederholen**, **Suchen**, **Vorschau**, **⌘K**) und rechts (**Ghostwriter**, **Fokus**, **Ton/Ruhe**, **Hilfe `?`**, **Über `i`**).
- **„Über Schreibmaschine RS“-Dialog:** Dual-Medaillon mit Sternbild **Gemini** (Inline-SVG) & **Human**-Avatar, Versions-Badge, aktiven Cargo-Features, Datenordner-Button und sauber gerenderten Lizenzen.
- **Markdown-Rendering:** Sowohl die Lizenzen im *Über*-Dialog als auch das Offline-Handbuch im `F1`-Overlay werden über einen XSS-sicheren Markdown-Renderer formatiert statt als rohes `<pre>`.
- **Theme-Studio-Layout:** Größeres Modal (`min(1140px, 95vw)`) mit aufgeräumten 3er-/2er-Zeilen ohne abgeschnittene Button-Texte.
- **Tabellen-Werkstatt 2.1 & Hinweisblöcke 2.0:** Buchsatz-Stile (`booktabs`, `gitter`, `aussen`, `minimal`, `zebra`), robuste Spaltenbreiten & Ausrichtung in `universal.typ` und passender Live-Karten-Vorschau; 5 Infobox-Varianten mit S/W-Druckmodus.
- **Befehlspaletten-Kürzel:** Befehlspalette jetzt unter `Strg+K` (und `Strg+Umschalt+P`), damit `Strg+P` frei für den Hybrid-Ghostwriter ist.

### Behoben
- **Steampunk-Mechanik:** Chassis skaliert verzerrungsfrei auch im Vollbildmodus; Zahnräder sind exakt an den vermessenen Chassis-Ausschnitten verankert (`gear_big` rechts liegt sauber hinter der Blende).
- **Tabellen-Spalten:** Fehlende, einzelne (`(50%,)`) oder abweichende `breiten`-Tupel lassen Spalten weder in Typst noch in der Editor-Karte mehr untereinander zusammenfallen.
- **Windows-Pfade in `#rezept(...)`:** Laufwerksbuchstaben (`C:/...`) werden in `sm-cooklang::staging` nicht mehr fälschlich als benanntes Argument am Doppelpunkt zerlegt.
- **Kompilierung ohne lokale KI (`--no-default-features`):** `TextCoreCoordinator` wird per `try_state` statt `#[cfg]`-Parameter aufgelöst.
- **Kontextsensitives `Strg+S`:** Speichert in allen offenen Sub-Editoren und Modals zuverlässig das aktive Element statt nur das Hauptmanuskript.
- **Theme-spezifischer Splashscreen:** Berücksichtigt auch den automatischen Tag/Nacht-Zeitplan (`auto_mode = "schedule"`).

---

## [v0.5.0-beta.1] — 2026-12-23 (Erstes Beta-Pre-Release)

### Neu
- **Eingebetteter Offline-Typst-Compiler (`crates/sm-typst`, Typst `0.15.1`):** PDF-Export funktioniert komplett eigenständig ohne externes `typst` im `PATH`, inkl. einmalig gecachtem Font-Index (System-Schriften + `typst-assets`) und Hintergrund-Warmup.
- **Neue Export-Presets & Komfort:** `manuskript_normseite.toml` (mit neuer `mono`-Schriftfamilie in `universal.typ`), `brief_din5008.toml` sowie Checkbox **„PDF nach Export öffnen“**.
- **Theme-gekoppelter Splashscreen (`620×360`):** Mit den Startbildern unter `assets/splash/`, Live-Ladestatus/Fortschrittsbalken, typografischem Fallback-Poster und neuem App-Icon.
- **Projekt- & Kapitel-Workflow:** Neues Projekt direkt in der App anlegen (`projekt.toml`, `kapitel/`, `bilder/`, `daten/`, `notizen/`); Kapitel hinzufügen, umbenennen, sortieren (`↑`/`↓`) und aus `projekt.toml` entfernen (`.typ`-Dateien bleiben auf Disk erhalten).
- **Schutz & Alltagskomfort:** In-App-Modals inkl. Ungespeichert-Schutz beim Datei-/Projektwechsel und Fensterschließen, **Zuletzt geöffnet** und optionales **Auto-Save (15 s)**.
- **Editor-Alltag:** Schwebendes **Suchen & Ersetzen (`Strg+F` / `Strg+H`)**, Live-**Gliederung (`= / == / ===`)** im linken Drawer und dezente **Statistik-Leiste** (Wörter, Zeichen, Normseiten, Lesezeit — in `F8` ausgeblendet).
- **Plaintext-Notizen-Drawer (rechts):** Klartext-Notizen (`.txt`, `.md`, `.typ`) aus `<projekt>/notizen/` bzw. `<data_dir>/notizen/` anlegen, bearbeiten, umbenennen und löschen.
- **Release-Skript (`build.ps1`):** Baut automatisch den Windows-NSIS-Installer (`*_Setup.exe`) und die portable Ausgabe (`*_Portable.zip` inkl. `portable.flag`).
- **Dokumentation:** Neue Kurzanleitung unter [`docs/ANLEITUNG.md`](docs/ANLEITUNG.md).

### Verbessert
- **Portable-Pfadauflösung:** `assets/` wird jetzt zusätzlich direkt neben der Executable gesucht.
- **Splashscreen-Anzeige:** Fenster erscheint erst nach vollständig dekodiertem Bild und doppeltem `requestAnimationFrame` (kein weißes/leeres Aufblitzen mehr).

### Behoben
- **Leere Dialogbox beim Start:** Globale `[hidden] { display: none !important; }`-Regel verhindert, dass Flexbox-Overlays (`#app-modal-backdrop`, `#find-bar`) das `hidden`-Attribut überschreiben.

---

## Frühere Entwicklungsphasen (vor dem ersten Pre-Release)

- **Phase 4 — Schreibmaschinen-Atmosphäre, Audio-Core & Fokus-Modi (`Spec 004`):** Natives `crates/audio-core` (`rodio 0.20`), 4 Built-in-Sound-Profile, 6 prozedurale Stereo-Ambience-Presets (24-s-Equal-Power-Loop & Theme-Kopplung), Theme-Lineal mit Wagenrücklauf-Klingel, 60-FPS-Canvas-Mechanik-Overlay, Fokus- (`F8`), Schreibmaschinen- (`F9`) und Ruhe-Modus (`Strg+Alt+A`).
- **Phase 3 — Interaktive Bild- & Tabellen-Karten (`Spec 003`):** `#bild`, `#bildreihe`, `#umfluss` (100 % offline) und `#csv-tabelle`, sicheres `sm-asset`-Protokoll, natives Drag-&-Drop, CSV-Editor-Modal und optische Seitentrenner.
- **Phase 2 — Plugin-System API v3.0 & Themes (`Spec 002`):** Extern ladbare Themes (`theme.toml` + `style.css`), Plugin-Manager (`sm-plugin`-Protokoll), Befehlspalette (`Strg+K`), Referenz-Plugins `mikrotypografie` & `mermaid`, Portable-Modus (`portable.flag`).
- **Phase 1 — MVP (`Spec 001`):** `crates/sm-core`, Tauri-v2-Fenster, CodeMirror-6-Live-Preview, Whitelist-Paste und erste Typst-Presets (`taschenbuch`, `artikel_a4`).
