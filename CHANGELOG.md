# Changelog — Schreibmaschine RS

Alle wesentlichen Änderungen an **Schreibmaschine RS** werden in dieser Datei dokumentiert.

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
- **Phase 2 — Plugin-System API v3.0 & Themes (`Spec 002`):** Extern ladbare Themes (`theme.toml` + `style.css`), Plugin-Manager (`sm-plugin`-Protokoll), Befehlspalette (`Strg+P`), Referenz-Plugins `mikrotypografie` & `mermaid`, Portable-Modus (`portable.flag`).
- **Phase 1 — MVP (`Spec 001`):** `crates/sm-core`, Tauri-v2-Fenster, CodeMirror-6-Live-Preview, Whitelist-Paste und erste Typst-Presets (`taschenbuch`, `artikel_a4`).
