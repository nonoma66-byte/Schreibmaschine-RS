# Schreibmaschine RS

![Version](https://img.shields.io/badge/Version-0.5.0--beta.1-c79a5e)
![Lizenz](https://img.shields.io/badge/Lizenz-MIT-4f7c5c)
![Platform](https://img.shields.io/badge/Platform-Windows-3b6ea5)

**Schreibmaschine RS** ist eine ablenkungsarme, moderne Desktop-Schreibwerkstatt für Autoren (Romane, Sachbücher, wissenschaftliche Texte, Briefe). Sie verbindet das ruhige Gefühl einer mechanischen Schreibmaschine mit professionellem Buch- und Artikelsatz über **eingebettetes Typst** – vollständig auf Basis offener, menschenlesbarer **UTF-8-Klartextdateien** und **100 % offline**.

*Developed by Gemini and a Human.*

---

## Dokumentation & Downloads

- **Kurzanleitung für Autoren:** [docs/ANLEITUNG.md](docs/ANLEITUNG.md) (Prosa-Typst-Spickzettel, Projekte, Karten, Tastenkürzel, Portable-Modus)
- **Änderungshistorie:** [CHANGELOG.md](CHANGELOG.md)
- **Beta-Downloads:** Auf der GitHub-Releases-Seite als **Windows-Installer (`*_Setup.exe`)** und **Portable-ZIP (`*_Portable.zip` inkl. `portable.flag`)** — kein externes `typst` nötig! *(Hinweis: Da das Binary nicht kommerziell signiert ist, kann Windows SmartScreen beim ersten Start nachfragen → „Weitere Informationen“ → „Trotzdem ausführen“.)*

---

## Kernprinzipien

- **Plaintext-First & Langzeitverfügbarkeit:** Kein Lock-in, keine Binärformate, keine versteckten Datenbanken. Manuskripte (`.typ`), Projektmanifeste (`projekt.toml`), Presets (`.toml`), Konfigurationen, Notizen und Tabellen (`.csv`) bleiben auch in jedem einfachen Texteditor vollständig lesbar und bearbeitbar.
- **Prosa-Typst statt Code-Wüste:** Layout- und Programmiercode gehört ausschließlich in die zentrale Vorlage (`assets/templates/universal.typ`).
- **Ablenkungsarm 2.0:** Im Normalzustand siehst du nur den Schreibtisch und das zentrierte Papierblatt. Struktur (**Projekt** links) sowie **Export**, **Plugins**, **Ton & Ruhe** und **Notizen** (rechts) gleiten als halbtransparente Overlay-Drawer ein, ohne das Papier zu verschieben.
- **Schlanker Tech-Stack:** Rust (`crates/sm-core`, `crates/sm-typst`, `crates/audio-core` + Tauri v2), **pures Vanilla JavaScript (ES-Module, ohne TypeScript/Frameworks)**, CodeMirror 6 und Typst `0.15.1`.

---

## Aktueller Funktionsstand

### Phase 1 — MVP ([Spec 001](docs/specs/001_mvp.md))
- UI-freier Rust-Kern (`crates/sm-core`) für UTF-8-Manuskripte, `projekt.toml` (inkl. Traversal-Schutz), TOML-Presets und gekapselten `TypstCompiler`-Trait.
- Ablenkungsfreie CodeMirror-6-Schreibfläche mit Live-Preview (`= / == / ===`, `*fett*`, `_kursiv_`, `#underline[...]`) und Whitelist-Paste (`Strg+V` bereinigt Word-/Browser-HTML nach Prosa-Typst; `Strg+Umschalt+V` fügt reinen Klartext ein).
- PDF-Export über `universal.typ` mit den Beispiel-Presets `taschenbuch.toml` (120×190 mm, doppelseitig, Kapitelstart rechts) und `artikel_a4.toml` (DIN A4, einseitig).

### Phase 2 — Plugin-System, Externe Themes & Referenz-Plugins ([Spec 002](docs/specs/002_plugins_themes.md))
- Zentraler, beschreibbarer Datenordner (Plattform-AppData; optionaler **Portable-Modus** über `portable.flag` neben der Executable → `./data/`).
- Deklarative Theme-Ordner (`theme.toml` + `style.css`) mit 2-Ebenen-Scan (`assets/themes/` + `<data_dir>/themes/`), Live-Wechsel ohne Neustart (*Papier Hell*, *Nacht*).
- **Plugin-API v3.0** (`app/ui/src/plugin-api.js`) über sicheres Custom-Protokoll `sm-plugin` (echte ES-Module inkl. relativer Imports, Fehler-Isolation, Live-Neuladen, TOML-Plugin-Configs).
- **Befehlspalette (`Strg+P`)** und rechter **Plugins**-Drawer zum Aktivieren, Deaktivieren und Neuladen.
- **Referenz-Plugins:** `mikrotypografie` (`Strg+Umschalt+M`) und offline gebündeltes `mermaid` (v11.17.2) mit Live-SVG-Widget und Vektorgrafik-Export.

### Phase 3 — Interaktive Bild- & Tabellen-Karten ([Spec 003](docs/specs/003_interaktive_karten.md))
- **Prosa-Typst-Bausteine in `universal.typ`:** `#bild`, `#bildreihe`, `#umfluss` (100 % offline) und `#csv-tabelle`.
- **Sichere lokale Assets & Import:** Custom-Protokoll `sm-asset`, kollisionsfreier Import nach `bilder/` und `daten/`, automatische CSV-Trennzeichen-Erkennung, natives Explorer-Drag-&-Drop sowie interaktive Editor-Karten mit In-Place-Bearbeitung und `</>`-Code-Schalter.
- **Komfort:** Rückfrage beim Einfügen großer HTML-Tabellen (> 8 Zeilen) per `Strg+V` und rein optische Seitentrenner (`pageGuides.js`).

### Phase 4 — Schreibmaschinen-Atmosphäre, Audio-Core & Fokus-Modi ([Spec 004](docs/specs/004_atmosphaere_audio.md))
- **Natives Rust-Audio (`crates/audio-core`):** Latenzarmer Hintergrund-Thread über `rodio 0.20` mit Stereo-Tippvariationen (brillanter Tiefpass, 2-ms-End-Fade, Zufallsauswahl ohne direkte Wiederholung) und 4 Built-in-Sound-Profilen (`mechanisch_klassisch`, `buero`, `historiker`, `steampunk`) inkl. 2-Ebenen-Scan.
- **6 prozedurale Stereo-Ambience-Presets:** `soft_room`, `rain`, `fireplace`, `clock_room` (2-s-Pendelzyklus), `clockwork_steam` und `scifi_hum` als nahtlose 24-s-Equal-Power-Loops mit RAM-Cache und Theme-Kopplung (`auto` oder manuell).
- **Theme-Lineal & Mechanik-Overlay:** Dezentes Lineal (`ruler.js`: *Antik-Messing*, *Stahl*, *Minimal*) mit einmaliger Wagenrücklauf-Klingel pro Zeile sowie 60-FPS-Canvas-Mechanik-Overlay (`mechanics.js`, 0 % Idle-Last, abschaltbarer 1-px-Rückstoß).
- **Fokus & Persistenz:** Fokus-Modus (`F8`), Schreibmaschinen-Modus (`F9`), globaler Ruhe-Schalter (`Strg+Alt+A`) und Klartext-Persistenz in `<data_dir>/settings.toml`.

### Phase 5 — Alltagstauglichkeit, eingebettetes Typst, Splashscreen & Beta-Reife ([Spec 005](docs/specs/005_alltag_beta.md))
- **Eingebettetes Typst (`crates/sm-typst`, `0.15.1`):** Offline-PDF-Export ohne externes `typst` im `PATH`, einmalig gecachter Font-Index mit Hintergrund-Warmup, zwei neue Presets (`manuskript_normseite.toml`, `brief_din5008.toml`) sowie *PDF nach Export öffnen*.
- **Splashscreen & neues Icon:** Theme-gekoppeltes Start-Poster (`620×360`, Bilder unter `assets/splash/` + Fallback-Poster, Live-Fortschritt) mit flackerfreier Übergabe nach Bild-Dekodierung.
- **Projekt- & Kapitel-Workflow:** Neues Projekt anlegen (`projekt.toml`, `kapitel/`, `bilder/`, `daten/`, `notizen/`), Kapitel hinzufügen, umbenennen, sortieren und entfernen (`.typ`-Dateien bleiben erhalten), **Zuletzt geöffnet**, optionales **Auto-Save (15 s)** und **Ungespeichert-Schutz**.
- **Schreib-Alltag & Notizen:** Schwebendes **Suchen & Ersetzen (`Strg+F` / `Strg+H`)**, Live-**Gliederung (`= / == / ===`)**, dezente **Statistik-Leiste** (in `F8` ausgeblendet) und rechter **Plaintext-Notizen-Drawer**.

---

## Wichtige Tastenkürzel

| Kürzel | Aktion |
| :--- | :--- |
| `Strg+P` | Befehlspalette öffnen |
| `Strg+S` | Speichern |
| `Strg+O` | Datei öffnen |
| `Strg+F` | Suchen |
| `Strg+H` | Suchen & Ersetzen |
| `Strg+B` / `Strg+I` | **Fett** (`*…*`) / *Kursiv* (`_…_`) |
| `Strg+V` | Bereinigtes Whitelist-Paste (Word/HTML → Prosa-Typst) |
| `Strg+Umschalt+V` | Reinen Klartext einfügen |
| `Strg+Alt+B` | Bild einfügen… (`#bild`) |
| `Strg+Umschalt+M` | Mikrotypografie auf Dokument anwenden |
| `F8` | Fokus-Modus umschalten |
| `F9` | Schreibmaschinen-Modus (aktive Zeile zentrieren) |
| `Strg+Alt+A` | Atmosphäre-Effekte (Ton, Ambience, Mechanik) stummschalten |
| `Esc` | Offene (nicht angepinnte) Drawer / Suchleiste / Palette schließen |

---

## Schnellstart (Entwicklung & Release-Build)

### Voraussetzungen
- Rust (stable, Windows: MSVC-Toolchain + WebView2)
- Node.js & npm *(kein separates Typst nötig — Typst `0.15.1` ist einkompiliert!)*

### Installieren, testen & starten

```powershell
# Frontend-Abhängigkeiten installieren
npm --prefix app/ui install

# Alle Rust-Tests (sm-core, sm-typst, audio-core) ausführen
cargo test --workspace

# Desktop-App im Entwicklungsmodus starten (aus app/src-tauri)
cd app\src-tauri
..\ui\node_modules\.bin\tauri.cmd dev

# Release-Installer (NSIS) + Portable-ZIP nach dist_installer/ bauen
.\build.ps1 -Clean
```

---

## Projektstruktur

```text
Schreibmaschine RS/
├── Cargo.toml              # Rust-Workspace
├── build.ps1               # Windows-Release-Build (NSIS-Installer + Portable-ZIP)
├── CHANGELOG.md            # Änderungshistorie
├── GEMINI.md               # Projektverfassung & aktive Spec
├── LICENSE                 # MIT-Lizenz
├── LICENSES.txt            # Lizenzen der Drittanbieter-Komponenten
├── docs/
│   ├── ANLEITUNG.md        # Kurzanleitung für Autoren
│   └── specs/              # Spezifikationen (001_mvp.md … 005_alltag_beta.md)
├── crates/
│   ├── sm-core/            # UI-freier Kern (Projekte, Presets, Notizen, Medien/CSV, Themes, Plugins)
│   ├── sm-typst/           # Eingebetteter Offline-Typst-Compiler (0.15.1)
│   └── audio-core/         # Natives Audio-Backend (Tipp-Variationen, Sound-Profile, Stereo-Ambience)
├── app/
│   ├── src-tauri/          # Tauri-v2-Backend (Commands, Splash, sm-plugin-/sm-asset-Protokolle)
│   └── ui/                 # HTML5, CSS-Variablen, Vanilla JS (ES-Module), CodeMirror 6
├── assets/
│   ├── templates/          # Parametrisierte Master-Vorlage (universal.typ)
│   ├── presets/            # Layout-Presets (.toml)
│   ├── themes/             # Deklarative Basis-Themes (theme.toml + style.css)
│   ├── sounds/             # Eingebaute Sound-Profile (profile.toml, key.wav, bell.wav)
│   ├── splash/             # Startbilder für den Splashscreen
│   └── plugins/            # Eingebaute Plugins (mikrotypografie, mermaid)
└── examples/               # Beispielmanuskripte & Beispielprojekt (reines Prosa-Typst)
```

---

## Lizenz & Credits

Eigener Quellcode von **Schreibmaschine RS** steht unter der **MIT-Lizenz** (siehe [LICENSE](LICENSE)). Hinweise zu verwendeten Drittanbieter-Bibliotheken und eingebetteten Komponenten (inkl. Typst `0.15.1`, Apache-2.0) finden sich in [LICENSES.txt](LICENSES.txt).

*Developed by Gemini and a Human.*
