# Schreibmaschine RS

**Schreibmaschine RS** ist eine ablenkungsarme, moderne Desktop-Schreibwerkstatt für Autoren (Romane, Sachbücher, wissenschaftliche Texte, Briefe). Sie verbindet das ruhige Gefühl einer mechanischen Schreibmaschine mit professionellem Buch- und Artikelsatz über **Typst** – vollständig auf Basis offener, menschenlesbarer **UTF-8-Klartextdateien**.

---

## Kernprinzipien

- **Plaintext-First & Langzeitverfügbarkeit:** Kein Lock-in, keine Binärformate, keine versteckten Datenbanken. Manuskripte (`.typ`), Projektmanifeste (`projekt.toml`), Presets (`.toml`), Konfigurationen und Tabellen (`.csv`) bleiben auch in jedem einfachen Texteditor vollständig lesbar und bearbeitbar.
- **Prosa-Typst statt Code-Wüste:** Layout- und Programmiercode gehört ausschließlich in die zentrale Vorlage (`assets/templates/universal.typ`).
- **Ablenkungsarm 2.0:** Im Normalzustand siehst du nur den Schreibtisch und das zentrierte Papierblatt. Struktur (**Projekt** links), Satz/Themes (**Export** rechts) und Erweiterungen (**Plugins** rechts) gleiten als halbtransparente Overlay-Drawer ein, ohne das Papier zu verschieben.
- **Schlanker Tech-Stack:** Rust (`crates/sm-core` + Tauri v2), **pures Vanilla JavaScript (ES-Module, ohne TypeScript/Frameworks)**, CodeMirror 6 und Typst.

---

## Aktueller Funktionsstand

### Phase 1 — MVP ([Spec 001](docs/specs/001_mvp.md))
- UI-freier Rust-Kern (`crates/sm-core`) für UTF-8-Manuskripte, `projekt.toml` (inkl. Traversal-Schutz), TOML-Presets und gekapselten `TypstCompiler`-Trait (`CliTypstCompiler`).
- Ablenkungsfreie CodeMirror-6-Schreibfläche mit Live-Preview (`= / == / ===`, `*fett*`, `_kursiv_`, `#underline[...]`) und Whitelist-Paste (`Strg+V` bereinigt Word-/Browser-HTML nach Prosa-Typst; `Strg+Umschalt+V` fügt reinen Klartext ein).
- PDF-Export über `universal.typ` mit den Beispiel-Presets `taschenbuch.toml` (120×190 mm, doppelseitig, Kapitelstart rechts) und `artikel_a4.toml` (DIN A4, einseitig).

### Phase 2 — Plugin-System, Externe Themes & Referenz-Plugins ([Spec 002](docs/specs/002_plugins_themes.md))
- Zentraler, beschreibbarer Datenordner (Plattform-AppData; optionaler **Portable-Modus** über `portable.flag` neben der Executable → `./data/`).
- Deklarative Theme-Ordner (`theme.toml` + `style.css`) mit 2-Ebenen-Scan (`assets/themes/` + `<data_dir>/themes/`), Live-Wechsel ohne Neustart (*Papier Hell*, *Nacht*).
- **Plugin-API v3.0** (`app/ui/src/plugin-api.js`) über sicheres Custom-Protokoll `sm-plugin` (echte ES-Module inkl. relativer Imports, Fehler-Isolation, Live-Neuladen, TOML-Plugin-Configs).
- **Befehlspalette (`Strg+P`)** und rechter **Plugins**-Drawer zum Aktivieren, Deaktivieren und Neuladen.
- **Referenz-Plugins:**
  - `mikrotypografie` (`Strg+Umschalt+M`): schmale geschützte Leerzeichen (`\u202F`) bei deutschen Abkürzungen und Einheiten, typografische Auslassungspunkte (`…`) und Mehrfachleerzeichen-Bereinigung (Codeblöcke bleiben unberührt).
  - `mermaid`: offline gebündeltes `mermaid.min.js` (v11.17.2) mit Live-SVG-Widget im Editor und Vektorgrafik-Export (`htmlLabels: false`) über temporäres Staging-Verzeichnis.

### Phase 3 — Interaktive Bild- & Tabellen-Karten ([Spec 003](docs/specs/003_interaktive_karten.md))
- **Prosa-Typst-Bausteine in `universal.typ`:** `#bild`, `#bildreihe`, `#umfluss` (100 % offline via reinem Typst-`wrap-content`, ohne `@preview/wrap-it`) und `#csv-tabelle` inkl. `context { target() == "html" }`-Weiche – direkt über `eval(..., scope: _prosa_scope)` nutzbar, ohne `#import` im Manuskript.
- **Sichere lokale Assets & Import:** Custom-Protokoll `sm-asset` (strikt auf den aktiven Projekt-/Dokumentordner begrenzt), kollisionsfreier Import nach `bilder/` und `daten/` (`crates/sm-core/src/media.rs`), automatische CSV-Trennzeichen-Erkennung (`,` / `;` / `\t`), sowie Staging-`source_root` für fehlerfreien PDF-Export inkl. lokaler Bilder & CSVs.
- **Interaktive Editor-Karten (`app/ui/src/editor/`):** CodeMirror-6-Karten (`interactiveCards.js`, `prosaBlocks.js`) mit In-Place-Bearbeitung und `</>`-Code-Schalter für `#bild` (`Links`/`Mitte`/`Rechts`/`Umfluss`, Breite, Bildunterschrift), `#bildreihe` (`+ Bild`, `←`/`→`, `×`), `#umfluss` (schwebende Kopf-Badge + direkt editierbarer Fließtext), `#table` (Inline-Grid-Editor) und `#csv-tabelle` (Vorschau + UTF-8-Editor-Modal in `csvModal.js`).
- **Komfort:** Natives Explorer-Drag-&-Drop (`onDragDropEvent`), nicht-blockierende Rückfrage beim Einfügen großer HTML-Tabellen (> 8 Zeilen) per `Strg+V` (*Inline-Tabelle* vs. *CSV in `daten/` speichern*) sowie rein optische Seitentrenner (`Seite 2`, `Seite 3`, … via `pageGuides.js`).

### Phase 4 — Schreibmaschinen-Atmosphäre, Audio-Core & Fokus-Modi ([Spec 004](docs/specs/004_atmosphaere_audio.md))
- **Natives Rust-Audio (`crates/audio-core`):** Latenzarmer Hintergrund-Thread über `rodio 0.20` mit Stereo-Tippvariationen (brillanter Tiefpass, 2-ms-End-Fade, Zufallsauswahl ohne direkte Wiederholung) und 4 Built-in-Sound-Profilen (`mechanisch_klassisch`, `buero`, `historiker`, `steampunk`) inkl. 2-Ebenen-Scan (`assets/sounds/` + `<data_dir>/sounds/`).
- **6 prozedurale Stereo-Ambience-Presets:** `soft_room`, `rain`, `fireplace`, `clock_room` (2-s-Pendelzyklus), `clockwork_steam` und `scifi_hum` als nahtlose 24-s-Equal-Power-Loops mit RAM-Cache und Theme-Kopplung (`auto` oder manuell).
- **Theme-Lineal & Mechanik-Overlay:** Dezentes Lineal (`ruler.js`: *Antik-Messing*, *Stahl*, *Minimal*) mit einmaliger Wagenrücklauf-Klingel pro Zeile sowie 60-FPS-Canvas-Mechanik-Overlay (`mechanics.js`, 0 % Idle-Last, abschaltbarer 1-px-Rückstoß, Plugin-Hook `ctx.mechanics.registerRenderer`).
- **Fokus & Persistenz:** Fokus-Modus (`F8`), Schreibmaschinen-Modus (`F9`), globaler Ruhe-Schalter (`Strg+Alt+A`), rechter **Atmosphäre**-Drawer und vollständige Klartext-Persistenz in `<data_dir>/settings.toml`.

---

## Wichtige Tastenkürzel

| Kürzel | Aktion |
| :--- | :--- |
| `Strg+P` | Befehlspalette öffnen |
| `Strg+S` | Speichern |
| `Strg+O` | Datei öffnen |
| `Strg+B` / `Strg+I` | **Fett** (`*…*`) / *Kursiv* (`_…_`) |
| `Strg+V` | Bereinigtes Whitelist-Paste (Word/HTML → Prosa-Typst) |
| `Strg+Umschalt+V` | Reinen Klartext einfügen |
| `Strg+Alt+B` | Bild einfügen… (`#bild`) |
| `Strg+Umschalt+M` | Mikrotypografie auf Dokument anwenden |
| `F8` | Fokus-Modus umschalten |
| `F9` | Schreibmaschinen-Modus (aktive Zeile zentrieren) |
| `Strg+Alt+A` | Atmosphäre-Effekte (Ton, Ambience, Mechanik) stummschalten |
| `Esc` | Offene (nicht angepinnte) Drawer / Palette schließen |

---

## Schnellstart (Entwicklung)

### Voraussetzungen
- Rust (stable, Windows: MSVC-Toolchain + WebView2)
- Node.js & npm
- [Typst CLI](https://github.com/typst/typst) im `PATH`

### Installieren, testen & starten

```powershell
# Frontend-Abhängigkeiten installieren
npm --prefix app/ui install

# Rust-Kern- & Typst-PDF-Tests ausführen
cargo test --workspace

# Desktop-App im Entwicklungsmodus starten (aus dem Ordner app/)
cd app
.\ui\node_modules\.bin\tauri.cmd dev
```

Für einen lokalen Debug-Build ohne Installer:

```powershell
cd app
.\ui\node_modules\.bin\tauri.cmd build --debug --no-bundle
```

---

## Projektstruktur

```text
Schreibmaschine RS/
├── Cargo.toml              # Rust-Workspace
├── GEMINI.md               # Projektverfassung & aktive Spec
├── LICENSE                 # MIT-Lizenz
├── LICENSES.txt            # Lizenzen der Drittanbieter-Komponenten
├── docs/specs/             # Spezifikationen (001_mvp.md, 002_plugins_themes.md, 003_interaktive_karten.md, 004_atmosphaere_audio.md)
├── crates/
│   ├── sm-core/            # UI-freier Kern (Projekte, Presets, Medien/CSV, Themes, Plugins, Typst)
│   └── audio-core/         # Natives Audio-Backend (Tipp-Variationen, Sound-Profile, Stereo-Ambience)
├── app/
│   ├── src-tauri/          # Tauri-v2-Backend (Commands, sm-plugin-/sm-asset-Protokolle, Datenordner)
│   └── ui/                 # HTML5, CSS-Variablen, Vanilla JS (ES-Module), CodeMirror 6
├── assets/
│   ├── templates/          # Parametrisierte Master-Vorlage (universal.typ)
│   ├── presets/            # Layout-Presets (.toml)
│   ├── themes/             # Deklarative Basis-Themes (theme.toml + style.css)
│   ├── sounds/             # Eingebaute Sound-Profile (profile.toml, key.wav, bell.wav)
│   └── plugins/            # Eingebaute Plugins (mikrotypografie, mermaid)
└── examples/               # Beispielmanuskripte & Beispielprojekt (reines Prosa-Typst)
```

---

## Lizenz

Eigener Quellcode von **Schreibmaschine RS** steht unter der **MIT-Lizenz** (siehe [LICENSE](LICENSE)). Hinweise zu verwendeten Drittanbieter-Bibliotheken und gebündelten Komponenten finden sich in [LICENSES.txt](LICENSES.txt).
