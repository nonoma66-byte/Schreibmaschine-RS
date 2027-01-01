# GEMINI.md — Verfassung für Schreibmaschine RS

## 1. Projektvision
**Schreibmaschine RS** ist eine ablenkungsarme, moderne Desktop-Schreibwerkstatt für Autoren (Romane, Sachbücher, wissenschaftliche Texte, Briefe). Sie verbindet das ruhige Gefühl einer mechanischen Schreibmaschine mit professionellem Satz über **Typst**.

## 2. Unverhandelbare Kernprinzipien

### A. Langzeitverfügbarkeit & Plaintext-First (Oberstes Gebot)
- **Kein Lock-in, keine Binärformate, keine Datenbanken:** Jede vom Nutzer erstellte Datei (Manuskripte, Projektmanifeste, Layout-Presets, Notizen, Literaturverzeichnisse) MUSS reines, menschenlesbares **UTF-8-Klartextformat** sein (`.typ`, `.toml`, `.bib`, `.csv`, `.txt`).
- **Öffnen im simplen Texteditor:** Jedes Manuskript muss auch in 50 Jahren ohne Schreibmaschine RS – einfach in Notepad, Vim oder jedem beliebigen Texteditor – vollständig lesbar, verständlich und bearbeitbar bleiben.
- **Prosa-Typst statt Code-Wüste:** In Manuskriptdateien (`.typ`) steht ausschließlich sauberer Fließtext mit schlichter Auszeichnung (`= Überschrift`, `*fett*`, `_kursiv_`, `- Liste`, `@zitat`, `#footnote[...]`, sowie wenige sprechende Bausteine wie `#bild(...)`). Jeglicher Layout- und Programmiercode (`#set`, `#show`, `#import`, Seiteneinstellungen) ist in Manuskripten strikt verboten und gehört ausschließlich in die zentrale Vorlage (`universal.typ`).
- **Ein Ordner = Ein Projekt:** Alle Dateien eines Buchprojekts liegen offen und transparent in einem normalen Dateisystem-Ordner.

### B. Ablenkungsarm 2.0 (UI-Philosophie)
- Im Normalzustand sieht der Autor ausschließlich den Schreibtisch, das zentrierte Papierblatt und seinen Text. Keine dauerhaften Menüleisten, keine überladenen Toolbars.
- **Halbtransparente Rand-Reiter (Overlay-Drawers):** Links „Das Buch“ (Projekt/Buch-Bauplan, Notizkasten/Quellen, Import & Export) und rechts „Die Werkbank“ (Werkstätten, Lektorat, Atmosphäre & Themes, später Diktat/KI) sind über dezente, halbtransparente Reiter am linken und rechten Fensterrand erreichbar.
- Beim Öffnen gleitet das Panel als Overlay über den Schreibtischrand, **ohne das Papierblatt in der Mitte zu verschieben**. Ein Klick ins Papier oder `Esc` schließt das Panel wieder (optional anpinnbar).

## 3. Tech-Stack & Architektur

- **Framework:** Tauri v2 (Rust-Backend + System-WebView).
- **Backend:** Rust-Workspace mit strikter Trennung zwischen UI-freiem Kern (`crates/sm-core`) und Tauri-Hülle (`app/src-tauri`).
- **Frontend:** Schlankes HTML5, CSS3 (CSS-Variablen) und **pures Vanilla JavaScript (ES-Module, kein TypeScript)**.
- **Editor:** CodeMirror 6 (mit Live-Preview, die Typst-Syntax bei inaktivem Cursor ausblendet).
- **Satz-Engine:** Typst (parametrisierte Master-Vorlage `universal.typ` + schlanke `.toml`-Presets; Datenübergabe per `sys.inputs`).
- **Konfiguration & Projekte:** TOML (`serde` + `toml` in Rust).
- **WASM-Engines (`blood-lab`):** Sprachagnostische WASM-Module der Post-v1.0-Schiene (`028`–`033`) werden im Geschwister-Workspace **`D:\Users\Sven\Dokumente\Projekte\blood-lab`** in Blood (`blood build <crate> --target wasm32-unknown-unknown --emit cdylib --opt s`) entwickelt, per `pwsh -File D:\Users\Sven\Dokumente\Projekte\blood-lab\scripts\build-wasm.ps1 -Deploy` nach `assets/plugins/<id>/` ausgeliefert und im Frontend über den gemeinsamen Loader `app/ui/src/wasmLoader.js` (lineare Speicher-ABI `alloc`/`dealloc`/`u64`-JSON) geladen.

### Strikte Verbote
- **Kein** React, Vue, Angular, Svelte oder schwere Frontend-Frameworks.
- **Kein** Djot, kein Python, kein PySide/Qt, kein Electron.
- **Kein** Pandoc für den regulären PDF-Workflow (Pandoc bleibt später maximal optionales Export-Modul für DOCX via Typst-HTML).
- **Keine** proprietären Dateiformate oder versteckte Metadaten-Datenbanken (wie SQLite) für Nutzerinhalte.

## 4. Ordnerstruktur (Zielbild)

```text
schreibmaschine-rs/
├── Cargo.toml                  # Rust-Workspace
├── GEMINI.md                   # Diese Verfassung
├── docs/specs/                 # Phasenweise Spezifikationen (001_mvp.md, ...)
├── crates/
│   └── sm-core/                # UI-freier Kern (Projekt, TOML-Presets, Typst-Compiler)
├── app/
│   ├── src-tauri/              # Tauri v2 Backend (Commands, Events, Dateisystem)
│   └── ui/                     # HTML, CSS-Variablen, Vanilla JS (ES-Module), CodeMirror 6
└── assets/
    ├── templates/
    │   └── universal.typ       # Parametrisierte Master-Vorlage
    └── presets/                # Schlanke Layout-Presets (.toml)
```

## 5. Arbeitsweise für Coding-Agenten

- Immer Stück für Stück: Arbeite strikt nach der jeweils aktiven Spec unter docs/specs/. Implementiere keine Features aus späteren Phasen auf Vorrat.

- Kleine, überprüfbare Schritte: Jeder Meilenstein muss sauber kompilieren (cargo check / cargo tauri dev) und testbar sein.

- Sauberer Code: Keine riesigen Monolith-Dateien. Halte Rust-Module und JS-Dateien klein, lesbar und gut gekapselt.

- Aktive Spezifikation: Laufende Post-v1.0-WASM-Schiene `docs/specs/028_mikrotypografie_engine_v2.md` – `033_zeitstrahl_synchronopse.md` (neben `docs/specs/024_marginalien_historischer_satz.md`; Gesamtplan: `docs/ROADMAP.md`; abgeschlossen bis **v1.0.0**: `docs/specs/001_mvp.md`, `docs/specs/002_plugins_themes.md`, `docs/specs/003_interaktive_karten.md`, `docs/specs/004_atmosphaere_audio.md`, `docs/specs/005_alltag_beta.md`, `docs/specs/006_fundament_typografie_glyphen.md`, `docs/specs/007_werkstaetten.md`, `docs/specs/008_material_theming_titelleiste.md`, `docs/specs/009_schreibtisch_mechanik_audio.md`, `docs/specs/010_ressourcen_projektverwaltung.md`, `docs/specs/011_lektorat_basis.md`, `docs/specs/012_lektorat_komma_zitate.md`, `docs/specs/013_buch_bauplan_buchsatz.md`, `docs/specs/014_taxolang_notizkasten.md`, `docs/specs/015_quellen_werkstatt.md`, `docs/specs/016_layout_vorschau_leuchttisch.md`, `docs/specs/017_export_druckvorstufe_preflight_diff.md`, `docs/specs/018_briefmaschine.md`, `docs/specs/019_cooklang_kochbuch.md`, `docs/specs/020_hardware_diktat_whisper.md`, `docs/specs/021_lokale_ki_text_core.md`, `docs/specs/022_theme_studio_alltagshelfer_v1.md`; Post-v1.0 abgeschlossen: `docs/specs/023_setzkasten_vektor_werkstatt.md`, `docs/specs/027_tabellen_rezepte_werkstatt.md`).