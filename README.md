# Schreibmaschine RS

> **Die ablenkungsarme Buchmaschine** — vom ersten Entwurf bis zum druckfertigen Buch.

![Version](https://img.shields.io/badge/Version-1.2.0-c79a5e)
![Plugin-API](https://img.shields.io/badge/Plugin--API-3.0-7c5c9a)
![WASM-Engines](https://img.shields.io/badge/blood--lab-11%20WASM--Engines-8c3b3b)
![Lizenz](https://img.shields.io/badge/Lizenz-MIT-4f7c5c)
![Platform](https://img.shields.io/badge/Platform-Windows-3b6ea5)

**Deutsch** · [English README](README.en.md)

**Schreibmaschine RS** ist eine ablenkungsarme, moderne Desktop-Schreibwerkstatt für Autoren (Romane, Sachbücher, wissenschaftliche Texte, Briefe und Kochbücher). Sie verbindet das ruhige Gefühl einer mechanischen Schreibmaschine mit professionellem Buch- und Artikelsatz über **eingebettetes Typst** – vollständig auf Basis offener, menschenlesbarer **UTF-8-Klartextdateien** und **100 % offline**.

*Developed by Gemini and a Human.*

---

## Dokumentation & Downloads

- **Kurzanleitung für Autoren:** [docs/ANLEITUNG.md](docs/ANLEITUNG.md) (Shortcuts, Prosa-Typst-Spickzettel, Werkstätten, Portable-Modus)
- **Code-Referenz:** [docs/CODE_REFERENZ.md](docs/CODE_REFERENZ.md) (automatisch erzeugt via `tools/generate_docs.py`)
- **Änderungshistorie:** [CHANGELOG.md](CHANGELOG.md)
- **Downloads (v1.2.0):** Auf der GitHub-Releases-Seite als **Windows-Installer (`Schreibmaschine-RS_v1.2.0_Setup.exe`)** und **Portable-ZIP (`Schreibmaschine-RS_v1.2.0_Portable.zip` inkl. `portable.flag`)** — kein externes `typst` nötig!
  - *(Hinweis zu Windows SmartScreen: Da das Binary nicht kommerziell signiert ist, kann SmartScreen beim ersten Start nachfragen → „Weitere Informationen“ → „Trotzdem ausführen“.)*
  - *(Hinweis zu Wörterbüchern & Modellen: Aus Lizenz- und Größengründen sind Hunspell-Wörterbücher, `openthesaurus.txt` sowie optionale Diktat-/KI-Modelle nicht im Download enthalten, sondern lassen sich bei Bedarf per SHA-256-Prüfung im integrierten **Ressourcen-Manager** nachladen.)*

---

## Kernprinzipien

- **Plaintext-First & Langzeitverfügbarkeit:** Kein Lock-in, keine Binärformate, keine versteckten Datenbanken. Manuskripte (`.typ`), Projektmanifeste (`projekt.toml`), Presets (`.toml`), Notizen, Literatur (`literatur.bib`), Rezepte (`.cook`) und Tabellen (`.csv`) bleiben auch in jedem einfachen Texteditor vollständig lesbar und bearbeitbar.
- **Prosa-Typst statt Code-Wüste:** Layout- und Programmiercode gehört ausschließlich in die zentrale Master-Vorlage (`assets/templates/universal.typ`).
- **Ablenkungsarm 2.0:** Im Normalzustand siehst du nur den Schreibtisch und das zentrierte Papierblatt. Eine dezente, theme-fähige Titelleiste (`34 px`) bietet Schnellaktionen, blendet im Fokus-Modus (`F8`) jedoch automatisch aus. Alle Werkzeuge gleiten als halbtransparente Overlay-Drawer ein, ohne das Papier zu verschieben.
- **Schlanker Tech-Stack:** Rust-Workspace (`sm-core`, `sm-typst`, `sm-cooklang`, `sm-speech`, `text-core`, `audio-core` + Tauri v2), **pures Vanilla JavaScript (ES-Module, ohne TypeScript/Frameworks)**, CodeMirror 6 und Typst `0.15.1`.

---

## Neu in v1.2.0 (Specs 023 – 025, 027 – 039)

- **11 Offline-WASM-Engines aus [`nonoma66-byte/blood-lab`](https://github.com/nonoma66-byte/blood-lab) (MIT, optimiert mit `bloodywasm-opt`):**
  - *WASM-Schiene I:* **Mikrotypografie v2** (`mikrotypo.wasm`), **Buchdruck-Diagramme** (`buchdiagramm.wasm`, 10 Schraffuren ohne `<pattern>`), **Prozeduraler Zierrat & Initialen** (`zierrat.wasm`), **Historischer Quellenrechner** (`histcalc.wasm` inkl. 7 TOML-Tabellen), **Stilmetrik & Kapitel-Röntgen** (`stilmetrik.wasm`) und **Zeitstrahl & Synchronopse** (`zeitstrahl.wasm`).
  - *WASM-Schiene II:* **OCR-/Langes-s-/Editions-Werkstatt** (`ocr_fraktur.wasm`), **MINT- & Fachsatz-Werkstatt** (`fachsatz.wasm`: Chemie/Stöchiometrie, SI-Einheiten, Sparklines, `100 % K`-Maßstab, Bestimmungsschlüssel, Harris-Matrix, Leidener Klammern), **Manuskript-Detektiv** (`buch_detektiv.wasm`), **Buch-Apparat: Register & Glossar** (`buch_apparat.wasm` inkl. TaxoLang-Spoiler-Schutz) und **Web-Schäler** (`web_schaeler.wasm`, `caps: []` auf `setaccio_html` v0.4.0 hinter SSRF-geschützter Rust-Schleuse).
- **Tufte-Marginalien & Historischer Satz (Spec 024):** Neues Preset `tufte_marginalien.toml` mit gespiegelter Außenrand-Spalte, Kollisionsschutz, Sidenotes, `#rand`/`#randbild`, vertikalem `#zeit`-Zeitstrahl, TaxoLang-Randglossar (`#glossar` + Auto-Erstnennung), `#ueber`, `#rubrum`, `#rubr`, rot/blauem `#alinea`, `#synopse`, erweitertem `#gesperrt` (Zwangsligaturen), `#antiqua`, `#spitzkolumne` und `#manicula`.
- **Wissenschafts- & Fachsatz-Module A–D (Spec 025):** `#rn`, `#stelle`, `#rolle`, `#vers`, `#glosse`; `#satz`/`#definition`/`#beispiel`/`#beweis`, `#variablen`, `#art`, `#schluessel`; `#werk`/`#fund`/`#tafel` (getrennte `Abb.`/`Taf.`-Zähler), Detail-Marker, `#vergleich`, `#unsicher`, automatischer **`bildnachweis`**-Block; **Offline-`abcjs`-Plugin 6.7.3 (MIT)** für `` ```abc ``-Noten-Incipits + `#b`/`#kreuz`/`#aufloesung`/`#gb`/`#akkord`.
- **Setzkasten, Vektor-Werkstatt & Tabellen/Rezepte 3.0 (Specs 023 & 027):** Stil-Pakete, Projekt-Schriftwahl, 2-Kanal-Buchdruckfarben, `vtracer`, `.docx`/`.odt`/HTML-Tabellenimport, `#rezept-spalten` & `#zutat`-Register.
- **Neues App-Icon, bessere Auffindbarkeit & Ressourcen-Fixes:** Alle Plugins sichtbar über Buttons/Tabs/Drawer erreichbar, 6 Prüfsummen/URLs in `assets/resources.toml` repariert.

## Highlights in v1.0.0 (Specs 001 – 022)

- **Editor, Typografie & Alltag:** CodeMirror 6 mit Live-Preview, Whitelist-Paste (`Strg+V`), **Hybrid-Ghostwriter (`Strg+P`)** mit Inline-Text am Zeilenende & Vorschlags-Kapsel mitten im Text, Normseiten-/Brief-Trenner (`pageGuides.js`), Suchverlauf & Regex-Favoriten (`regex_patterns.toml`), projektweite Suche & Ersetzen (`Strg+Umschalt+H`), Snapshots/Versionen und kontextsensitives `Strg+S`.
- **Werkstätten (rechts):** 6 kompakte Reiter — **Diagramme** (offline Mermaid v11.17.2 + SVG), **Tabellen 2.1** (`#tabelle`, verbundene Zellen, verschachtelte Untertabellen, `booktabs`/`gitter`/`aussen`/`minimal`/`zebra`), **Formeln** (Live-SVG-Typst-Math), **Bilder & Layout** (inkl. Hinweisblöcke 2.0 `#infobox`), **Rezepte** (Cooklang `.cook` auch außerhalb von Projekten einfügbar & als Einzel-PDF exportierbar) und **Blindtext** (editierbare Vorlagen in `plugin_configs/blindtext.toml`).
- **Buch-Bauplan, Quellen & TaxoLang:** Modulares `[[book]]` in `projekt.toml` (Schmutztitel, Impressum, Inhalt, Kapitel, Register, Zutaten- & TaxoLang-Verzeichnisse), **Fußnoten-Apparat (`Strg+Alt+F`)**, **TaxoLang-Notizkasten**, **Quellen-Werkstatt** (`literatur.bib`, `stadtarchiv.csl`, SSRF-Schutz, BibTeX-Assistent) und **F5-Vorschau + Buch-Leuchttisch**.
- **Briefmaschine & Kochbuch:** DIN-5008-Briefe mit Absender-Profilen (`brief_profile.toml`) und Offline-Extraktor für Word-Briefvorlagen (`.dotx`/`.docx`); eigenes `crates/sm-cooklang`-Modul für `.cook`-Rezepte mit Live-Portionsskalierung & Warenkunde-Abgleich.
- **Lektorat 1.0:** Hunspell-Rechtschreibprüfung (Opt-in), Korrekturfahnen (`#ins`/`#del`/`#sub`/`#notiz`), Stil- & Füllwortanalyse, Synonyme, Mikrotypografie, 80/20-Kommavorschläge & Anführungszeichen-Zustandsautomat.
- **Export & Druckvorstufe:** Eingebettetes Typst (`0.15.1`), optionale **Ghostscript**- (`PDF/X`, `PDF/A`, `/ebook`) und **Pandoc**-Anbindung (`DOCX`/`EPUB`/`ODT`/`HTML`), Dokument-Import, einheitlicher Preflight, Druckpaket-ZIP & Redaktions-Diff.
- **Themes, Theme-Studio, Audio & Plugin-API v3.0:** Grafisches **Theme-Studio** mit Echtzeit-**WCAG-Kontrast-Ampel** & `.zip`/`.json`-Teilen, **Steampunk**- & **Sci-Fi-2300**-Themes mit verzerrungsfreier Chassis & tipp-gekoppelten Zahnrädern/Lasern, natives `crates/audio-core` (Sound-Profile & 9 Stereo-Ambience-Presets), `daisy_wheel`-Renderer-Plugin, **Single-Instance** & Windows-Dateiverknüpfungen (`.smproj`, `.typ`, `.cook`).
- **Optionale lokale KI & Diktat (100 % Opt-in):** CPU-First-Offline-Diktat (`crates/sm-speech`, `Parakeet TDT 0.6B v3` INT8 ONNX + Silero VAD + `nnnoiseless`) und schlankes `crates/text-core` (`T0–T6`, ProjektGedächtnis & BYOM-`.gguf`-Eigenablage). Auch ohne lokale KI über `--no-default-features` baubar.
- **Integrierte Hilfe & Über-Dialog:** 3-Reiter-`F1`-Hilfe (Kürzel, Spickzettel, gerendertes Handbuch) und **Über Schreibmaschine RS** mit Dual-Medaillon (Sternbild **Gemini** & **Human**-Avatar) und formatierten Lizenzen.

---

## Wichtige Tastenkürzel

| Kürzel | Aktion |
| :--- | :--- |
| `Strg+K` / `Strg+Umschalt+P` | Befehlspalette öffnen |
| `Strg+P` | Hybrid-Ghostwriter ein-/ausschalten (`Tab` übernimmt) |
| `F1` | Hilfe, Tastenkürzel, Spickzettel & Handbuch |
| `F5` | Papier-Lesevorschau & Buch-Leuchttisch |
| `F8` | Fokus-Modus umschalten |
| `F9` | Schreibmaschinen-Modus (aktive Zeile zentrieren) |
| `Strg+S` / `Strg+O` | Kontextsensitiv speichern / Datei öffnen |
| `Strg+F` / `Strg+H` | Suchen / Suchen & Ersetzen (Verlauf, Regex, Favoriten) |
| `Strg+Umschalt+H` | Projektweit suchen & ersetzen |
| `Strg+B` / `Strg+I` | **Fett** (`*…*`) / *Kursiv* (`_…_`) |
| `Strg+Alt+B` | Bild einfügen (`#bild`) |
| `Strg+Alt+F` | MINT- & Fachsatz-Werkstatt öffnen |
| `Strg+Alt+G` | Buch-Apparat (Register & Glossar) öffnen |
| `Strg+Alt+H` | Historischer Quellenrechner öffnen |
| `Strg+Alt+D` | Manuskript-Detektiv (Schlussredaktion) öffnen |
| `Strg+Alt+O` | OCR-, Langes-s- & Editions-Werkstatt öffnen |
| `Strg+Alt+N` | Notensatz-Incipits (ABC / `abcjs`) öffnen |
| `Strg+Alt+W` | Web-Schäler (Artikel, BibTeX & Rezept) öffnen |
| `Strg+Alt+R` | Registereintrag (`#reg`) |
| `Strg+Umschalt+D` | Offline-Diktat starten / stoppen |
| `Strg+Alt+A` | Atmosphäre-Effekte stummschalten |
| `Esc` | Offene (nicht angepinnte) Drawer / Modals schließen |

---

## Schnellstart (Entwicklung & Release-Build)

### Voraussetzungen
- Rust (stable, Windows: MSVC-Toolchain + WebView2)
- Node.js & npm *(kein separates Typst nötig — Typst `0.15.1` ist einkompiliert!)*

### Installieren, testen & starten

```powershell
# Frontend-Abhängigkeiten installieren
npm --prefix app/ui install

# Alle Rust-Tests ausführen
cargo test --workspace

# Schlankes Build ohne lokale KI testen
cargo check -p schreibmaschine-rs --no-default-features

# Code-Referenz neu erzeugen (Python 3 stdlib)
python tools/generate_docs.py

# Desktop-App im Entwicklungsmodus starten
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
├── GEMINI.md               # Projektverfassung & Spec-Status
├── LICENSE                 # MIT-Lizenz
├── LICENSES.txt            # Lizenzen der Drittanbieter-Komponenten
├── README.md / README.en.md
├── tools/
│   └── generate_docs.py    # Erzeugt docs/CODE_REFERENZ.md (Rust + JS + Assets)
├── docs/
│   ├── ANLEITUNG.md        # Kurzanleitung für Autoren
│   ├── CODE_REFERENZ.md    # Automatische Modul-, Command- & Asset-Übersicht
│   ├── ROADMAP.md          # Gesamtplan (v1.0 & Post-v1.0)
│   └── specs/              # Spezifikationen (001 … 039)
├── crates/
│   ├── sm-core/            # UI-freier Kern (Projekte, Ghostwriter, Themes, Lektorat, Preflight)
│   ├── sm-typst/           # Eingebetteter Offline-Typst-Compiler (0.15.1)
│   ├── sm-cooklang/        # Cooklang-Parser, Skalierung, Staging & Warenkunde
│   ├── sm-speech/          # Optionales CPU-First-Offline-Diktat (Parakeet TDT 0.6B v3)
│   ├── text-core/          # Optionales lokales text_core (T0–T6 & BYOM .gguf)
│   └── audio-core/         # Natives Audio-Backend (Tipp-Variationen, Ambience, Entrauschung)
├── app/
│   ├── src-tauri/          # Tauri-v2-Backend (Commands, Splash, Single-Instance, Protokolle)
│   └── ui/                 # HTML5, CSS-Variablen, Vanilla JS (ES-Module), CodeMirror 6
└── assets/
    ├── templates/          # Parametrisierte Master-Vorlage (universal.typ)
    ├── presets/            # Layout-Presets (.toml)
    ├── themes/             # Deklarative Basis-Themes (theme.toml + style.css)
    ├── plugins/            # Built-in-Plugins (mikrotypografie, mermaid, glyphen, daisy_wheel)
    ├── sounds/             # Sound-Profile (profile.toml, key.wav, bell.wav)
    ├── splash/             # Startbilder für den Splashscreen
    ├── dicts/              # Lizenzsaubere Wortlisten (keine .dic/.aff im Repo/ZIP)
    ├── csl/                # Zitierstile (inkl. stadtarchiv.csl)
    └── resources.toml      # Manifest für SHA-256-verifizierte Opt-in-Downloads
```

---

## Lizenz & Credits

Eigener Quellcode von **Schreibmaschine RS** steht unter der **MIT-Lizenz** (siehe [LICENSE](LICENSE)). Hinweise zu Drittanbieter-Bibliotheken und eingebetteten Komponenten (inkl. Typst `0.15.1`, Apache-2.0) finden sich in [LICENSES.txt](LICENSES.txt).

*Developed by Gemini and a Human.*
