# Schreibmaschine RS

![Version](https://img.shields.io/badge/Version-1.0.0-c79a5e)
![Plugin-API](https://img.shields.io/badge/Plugin--API-3.0-7c5c9a)
![License](https://img.shields.io/badge/License-MIT-4f7c5c)
![Platform](https://img.shields.io/badge/Platform-Windows-3b6ea5)

[Deutsche README](README.md) · **English**

**Schreibmaschine RS** is a distraction-free, modern desktop writing workshop for authors (novels, non-fiction, academic papers, letters, and cookbooks). It blends the calm feel of a mechanical typewriter with professional book and article typesetting powered by **embedded Typst** — built entirely on open, human-readable **UTF-8 plaintext files** and **100% offline**.

*(Note: The application UI itself is currently in German; internationalization is not implemented yet.)*

*Developed by Gemini and a Human.*

---

## Documentation & Downloads

- **Author Quick-Start Guide (DE):** [docs/ANLEITUNG.md](docs/ANLEITUNG.md)
- **Code Reference (generated):** [docs/CODE_REFERENZ.md](docs/CODE_REFERENZ.md) (via `tools/generate_docs.py`)
- **Changelog (DE):** [CHANGELOG.md](CHANGELOG.md)
- **Downloads (v1.0.0):** Available on the GitHub Releases page as a **Windows installer (`Schreibmaschine-RS_v1.0.0_Setup.exe`)** and a **portable ZIP (`Schreibmaschine-RS_v1.0.0_Portable.zip` incl. `portable.flag`)** — no external `typst` installation required!
  - *(Windows SmartScreen note: The binary is not commercially code-signed, so SmartScreen may prompt on first launch → "More info" → "Run anyway".)*
  - *(Dictionaries & optional models: For licensing and bundle-size reasons, Hunspell dictionaries, `openthesaurus.txt`, and optional dictation/AI models are excluded from the download and can be fetched on demand with SHA-256 verification via the built-in **Resource Manager**.)*

---

## Core Principles

- **Plaintext-First & Long-Term Durability:** No lock-in, no binary project formats, no hidden databases. Manuscripts (`.typ`), project manifests (`projekt.toml`), presets (`.toml`), notes, bibliographies (`literatur.bib`), recipes (`.cook`), and spreadsheets (`.csv`) remain fully readable and editable in any plain text editor.
- **Prosa-Typst instead of Code Clutter:** Layout and scripting code lives strictly inside the master template (`assets/templates/universal.typ`).
- **Distraction-Free 2.0:** By default you only see the desk and the centered sheet of paper. A slim, themeable titlebar (`34 px`) holds quick actions and auto-hides in focus mode (`F8`). Every tool panel slides over the edge as a translucent overlay drawer without shifting the paper.
- **Lean Tech Stack:** Rust workspace (`sm-core`, `sm-typst`, `sm-cooklang`, `sm-speech`, `text-core`, `audio-core` + Tauri v2), **pure Vanilla JavaScript (ES modules, no TypeScript/frameworks)**, CodeMirror 6, and Typst `0.15.1`.

---

## Highlights in v1.0.0 (Specs 001 – 022)

- **Editor, Typography & Daily Flow:** CodeMirror 6 with live preview, whitelist paste (`Ctrl+V`), **Hybrid Ghostwriter (`Ctrl+P`)** with inline ghost text at line end and a non-overlapping floating capsule mid-line, page/normseite/letter guides (`pageGuides.js`), search history & regex favorites (`regex_patterns.toml`), project-wide search & replace (`Ctrl+Shift+H`), snapshots/versioning, and context-sensitive `Ctrl+S`.
- **Workshops Drawer (right):** 6 focused tabs — **Diagrams** (offline Mermaid v11.17.2 + SVG), **Tables 2.1** (`#tabelle`, merged cells, nested sub-tables, `booktabs`/`gitter`/`aussen`/`minimal`/`zebra`), **Formulas** (live SVG Typst math), **Images & Layout** (incl. callout blocks 2.0 `#infobox`), **Recipes** (Cooklang `.cook` usable even in standalone non-project documents + single-recipe PDF export), and **Blindtext** (editable placeholder templates saved to `plugin_configs/blindtext.toml`).
- **Book Blueprint, Sources & TaxoLang:** Modular `[[book]]` manifest in `projekt.toml`, footnote apparatus (`Ctrl+Alt+F`), **TaxoLang** note box, **Sources Workshop** (`literatur.bib`, `stadtarchiv.csl`, SSRF protection, BibTeX assistant), and **F5 Live Preview + Lighttable**.
- **Letters & Cookbooks:** `DIN 5008` letter presets with sender profiles (`brief_profile.toml`) and offline Word template extractor (`.dotx`/`.docx`); dedicated `crates/sm-cooklang` crate for `.cook` parsing, live serving scaling, and ingredient matching.
- **Proofreading 1.0:** Opt-in Hunspell spellchecking, editorial proof marks (`#ins`/`#del`/`#sub`/`#notiz`), style/filler checks, synonyms, microtypography, conservative 80/20 comma suggestions, and quote state-machine checking.
- **Export & Prepress:** Embedded Typst (`0.15.1`), optional **Ghostscript** (`PDF/X`, `PDF/A`, `/ebook`) and **Pandoc** (`DOCX`/`EPUB`/`ODT`/`HTML`) integration, document import, unified preflight, print-package ZIP, and editorial diff.
- **Themes, Theme Studio, Audio & Plugin-API v3.0:** Visual **Theme Studio** with live **WCAG contrast indicator** & `.zip`/`.json` import/export, **Steampunk** & **Sci-Fi 2300** themes with aspect-locked chassis and key-coupled gears/lasers, native `audio_core` (sound profiles & 9 stereo ambience presets), `daisy_wheel` renderer plugin, **single-instance** mode, and Windows file associations (`.smproj`, `.typ`, `.cook`).
- **Optional Local AI & Dictation (100% Opt-in):** CPU-first offline dictation (`sm-speech`, `Parakeet TDT 0.6B v3` INT8 ONNX + Silero VAD + `nnnoiseless`) and lean `text_core` (`T0–T6`, project memory & BYOM `.gguf` folder). Builds cleanly without local AI via `--no-default-features`.
- **Unified Help & About Dialog:** 3-tab `F1` help overlay (live shortcuts, Prosa-Typst cheatsheet, rendered offline handbook) and **About Schreibmaschine RS** featuring the **Gemini** constellation medallion, **Human** avatar, active build features, data folder button, and formatted third-party licenses.

---

## Key Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Ctrl+K` / `Ctrl+Shift+P` | Open command palette |
| `Ctrl+P` | Toggle Hybrid Ghostwriter (`Tab` accepts) |
| `F1` | Unified Help (shortcuts, cheatsheet, handbook) |
| `F5` | Live paper preview & book lighttable |
| `F8` | Toggle focus mode |
| `F9` | Toggle typewriter mode (center active line) |
| `Ctrl+S` / `Ctrl+O` | Context-sensitive save / Open file |
| `Ctrl+F` / `Ctrl+H` | Find / Find & Replace (history, regex, favorites) |
| `Ctrl+Shift+H` | Project-wide find & replace |
| `Ctrl+B` / `Ctrl+I` | **Bold** (`*…*`) / *Italic* (`_…_`) |
| `Ctrl+Alt+B` | Insert image (`#bild`) |
| `Ctrl+Alt+F` / `Ctrl+Alt+R` | Footnote apparatus / Index entry (`#reg`) |
| `Ctrl+Shift+D` | Start / stop offline dictation |
| `Ctrl+Alt+A` | Mute all atmosphere effects |
| `Esc` | Close unpinned drawers / modals |

---

## Quick Start (Development & Release Build)

### Prerequisites
- Rust (stable, Windows: MSVC toolchain + WebView2)
- Node.js & npm *(no separate Typst needed — Typst `0.15.1` is compiled in!)*

### Install, Test & Build

```powershell
# Install frontend dependencies
npm --prefix app/ui install

# Run all Rust tests
cargo test --workspace

# Check lean build without local AI
cargo check -p schreibmaschine-rs --no-default-features

# Regenerate code reference (Python 3 stdlib)
python tools/generate_docs.py

# Launch desktop app in dev mode
cd app\src-tauri
..\ui\node_modules\.bin\tauri.cmd dev

# Build Windows NSIS installer + portable ZIP into dist_installer/
.\build.ps1 -Clean
```

---

## License & Credits

Original source code of **Schreibmaschine RS** is licensed under the **MIT License** (see [LICENSE](LICENSE)). Third-party library notices and embedded components (including Typst `0.15.1`, Apache-2.0) are documented in [LICENSES.txt](LICENSES.txt).

*Developed by Gemini and a Human.*
