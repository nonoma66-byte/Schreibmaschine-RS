# Spec 005: Alltagstauglichkeit, eingebettetes Typst, Splashscreen & Beta-Reife

## Ziel
**Schreibmaschine RS** wird zu einer vollständig eigenständigen, alltagstauglichen Desktop-Schreibwerkstatt ohne externe Abhängigkeiten im `PATH`: **Typst** wird nativ als eigenes Crate (`crates/sm-typst`) einkompiliert, ein ruhiger **Splashscreen** übernimmt die Startbilder aus SchreibmaschinePY (inkl. Theme-Kopplung und Fallback-Poster), und Projektverwaltung, Suchen/Ersetzen, Gliederung, dezente Schreib-Statistik sowie Plaintext-Notizen machen den Stand bereit für eine echte **Beta**.

---

## 1. Eingebetteter Rust-Typst-Compiler (`crates/sm-typst`)
- **Workspace-Isolation:** Eigenes Crate `crates/sm-typst`, damit die umfangreichen Typst-Abhängigkeiten nur einmal kompiliert werden und Alltags-Builds von `sm-core` und `app/src-tauri` schnell bleiben.
- **Eigene `typst::World`-Implementierung (`EmbeddedTypstCompiler`):**
  - Implementiert den bestehenden `sm_core::TypstCompiler`-Trait.
  - Dateizugriff strikt auf `root_dir` begrenzt (Traversal-Schutz analog zu `sm-core`).
  - Übergibt `config`, `chapters` und `manuscript` über `sys.inputs`.
  - Einmalig gecachter Font-Index aus System-Schriften + eingebetteten `typst-assets` (100 % offline, kein `PATH`-Zwang).
- **Kompatibilität & Fallback:** `CliTypstCompiler` bleibt als optionaler Fallback/Test-Referenz in `sm-core` erhalten; die Desktop-App nutzt standardmäßig `EmbeddedTypstCompiler`.
- **Lizenzen & Export-Komfort:**
  - Apache-2.0-Hinweis für Typst in `LICENSES.txt` nachtragen.
  - Checkbox **„PDF nach Export öffnen“** im Export-Drawer.
  - Zwei zusätzliche Praxis-Presets: `assets/presets/manuskript_normseite.toml` und `assets/presets/brief_din5008.toml`.

---

## 2. Start-Poster / Splashscreen (`app/src-tauri` & `app/ui/splash.html`)
- **Eigenes Tauri-v2-Fenster:** Rahmenlos, zentriert, `620×360`, `alwaysOnTop: true`, während das Hauptfenster (`visible: false`) im Hintergrund lädt (Themes, Plugins, Atmosphäre, einmaliges Font-Index-Warmup).
- **Startbilder & 2-Ebenen-Suche:**
  - Übernahme der vorhandenen Startbilder aus SchreibmaschinePY nach `assets/splash/` (`splash_buero.jpg`, `splash_historiker.jpg`, …).
  - Optionale Angabe `splash_image` in `theme.toml` (oder Konvention `splash_<id>.<ext>`), gesucht in `assets/splash/` und `<data_dir>/splash/`.
- **Typografisches Fallback-Poster:** Zeichnet im Stil des aktiven Themes Titel (*Schreibmaschine RS*), Version, Credit (*Developed by Gemini and a Human*), Live-Statuszeile und dezenten Fortschrittsbalken, falls kein Bild vorhanden ist.
- **Saubere Übergabe:** Tauri-Command `close_splashscreen` schließt den Splashscreen nach kurzer Mindestanzeigedauer (~650 ms gegen Flackern) und zeigt das Hauptfenster fokussiert an.

---

## 3. Projekt- & Kapitel-Workflow (ohne externen Texteditor)
- **Neues Projekt anlegen:** Ordner wählen → generiert transparent `projekt.toml`, `kapitel/01_kapitel.typ`, `bilder/`, `daten/` und `notizen/` (reines UTF-8).
- **Kapitelverwaltung im linken Drawer:** Kapitel anlegen, umbenennen, Reihenfolge (`↑`/`↓`) ändern und aus dem Projekt entfernen (schreibt sauberes UTF-8-TOML zurück in `projekt.toml`).
- **Schutz vor Datenverlust & Komfort:**
  - Nachfrage bei ungespeicherten Änderungen (Fenster schließen, Datei-/Projektwechsel).
  - „Zuletzt geöffnet“-Liste in `<data_dir>/settings.toml`.
  - Optionales, konfigurierbares Auto-Save (Plaintext, standardmäßig sanft verzögert).

---

## 4. Schreib-Alltag im Editor (Ablenkungsarm 2.0)
- **Suchen & Ersetzen (`Strg+F` / `Strg+H`):** Schwebende, dezente Leiste am oberen Rand (verschiebt das Papierblatt nicht) mit Treffer-Hervorhebung, Nächster/Vorheriger, Groß-/Kleinschreibung und *Alle ersetzen*.
- **Dokument-Gliederung (Outline):** Live-Liste aller `= / == / ===`-Überschriften im linken Drawer mit Klick-Sprung zur Zeile.
- **Dezente Schreib-Statistik:** Wörter, Zeichen, geschätzte Normseiten (1.500 Zeichen) und Lesezeit als unaufdringliche Zeile am unteren Rand – im Fokus-Modus (`F8`) automatisch ausgeblendet.

---

## 5. Plaintext-Notizen-Drawer (rechts)
- Neuer halbtransparenter Rand-Reiter **Notizen** am rechten Fensterrand.
- Listet reine Textdateien (`.txt`, `.md`, `.typ`) aus `<projekt>/notizen/` (oder globale Notizen in `<data_dir>/notizen/` bei Einzeldateien).
- Anlegen, umbenennen und direkt bearbeiten – 100 % UTF-8-Klartext ohne Datenbank.

---

## 6. Beta-Packaging
- Release-Build via `tauri build` mit Windows-Installer und **Portable-ZIP** (inkl. `portable.flag` → `./data/`).
- Verifikation in einem sauberen Ordner **ohne** installiertes `typst` im `PATH`.

---

## Akzeptanzkriterien (Definition of Done)
- [x] PDF-Export (`taschenbuch`, `artikel_a4`, `manuskript_normseite`, `brief_din5008`) funktioniert über `crates/sm-typst` komplett offline und ohne `typst` im `PATH`.
- [x] Der Splashscreen erscheint sauber beim Start (Theme-Bild oder Fallback-Poster), zeigt den Ladestatus und blendet flackerfrei auf das Hauptfenster über.
- [x] Neue Projekte lassen sich direkt in der App anlegen; Kapitel können hinzugefügt, umbenannt, sortiert und entfernt werden (`projekt.toml` bleibt lesbares UTF-8).
- [x] Ungespeicherte Änderungen sind beim Schließen/Wechseln geschützt; „Zuletzt geöffnet“ und optionales Auto-Save überleben einen Neustart.
- [x] Suchen & Ersetzen (`Strg+F` / `Strg+H`), Gliederung und Statistik funktionieren flüssig, ohne das Papierblatt zu verschieben; im Fokus-Modus (`F8`) bleibt die Statistik ausgeblendet.
- [x] Der rechte Notizen-Drawer liest/schreibt Klartext-Dateien unter `notizen/`.
- [x] Release-Build (Installer + Portable-ZIP) startet und exportiert PDFs in einer Umgebung ohne Dev-Tools und ohne `typst` im `PATH`.

---

## Explizite Nicht-Ziele (Phase 006+)
- Literaturverwaltung & Zitate (`.bib`, CSL/Hayagriva-Anbindung).
- DOCX- und EPUB-Export.
- Diktat / Sprachverarbeitung (`text-core`, Whisper).
- TaxoLang-Integration.
