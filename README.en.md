# Schreibmaschine RS

> **The distraction-free book machine** — from first draft to print-ready book.

![Version](https://img.shields.io/badge/Version-1.2.0-c79a5e)
![Plugin-API](https://img.shields.io/badge/Plugin--API-3.0-7c5c9a)
![WASM-Engines](https://img.shields.io/badge/blood--lab-11%20WASM--Engines-8c3b3b)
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
- **Downloads (v1.2.0):** Available on the GitHub Releases page as a **Windows installer (`Schreibmaschine-RS_v1.2.0_Setup.exe`)** and a **portable ZIP (`Schreibmaschine-RS_v1.2.0_Portable.zip` incl. `portable.flag`)** — no external `typst` installation required!
  - *(Windows SmartScreen note: The binary is not commercially code-signed, so SmartScreen may prompt on first launch → "More info" → "Run anyway".)*
  - *(Dictionaries & optional models: For licensing and bundle-size reasons, Hunspell dictionaries, `openthesaurus.txt`, and optional dictation/AI models are excluded from the download and can be fetched on demand with SHA-256 verification via the built-in **Resource Manager**.)*

---

## Core Principles

- **Plaintext-First & Long-Term Durability:** No lock-in, no binary project formats, no hidden databases. Manuscripts (`.typ`), project manifests (`projekt.toml`), presets (`.toml`), notes, bibliographies (`literatur.bib`), recipes (`.cook`), and spreadsheets (`.csv`) remain fully readable and editable in any plain text editor.
- **Prosa-Typst instead of Code Clutter:** Layout and scripting code lives strictly inside the master template (`assets/templates/universal.typ`).
- **Distraction-Free 2.0:** By default you only see the desk and the centered sheet of paper. A slim, themeable titlebar (`34 px`) holds quick actions and auto-hides in focus mode (`F8`). Every tool panel slides over the edge as a translucent overlay drawer without shifting the paper.
- **Lean Tech Stack:** Rust workspace (`sm-core`, `sm-typst`, `sm-cooklang`, `sm-speech`, `text-core`, `audio-core` + Tauri v2), **pure Vanilla JavaScript (ES modules, no TypeScript/frameworks)**, CodeMirror 6, and Typst `0.15.1`.

---

## New in v1.2.0 (Specs 023 – 025, 027 – 039)

- **11 Offline WASM Engines from [`nonoma66-byte/blood-lab`](https://github.com/nonoma66-byte/blood-lab) (MIT, optimized with `bloodywasm-opt`):**
  - *WASM Track I:* **Microtypography v2** (`mikrotypo.wasm`), **Print-Safe Charts** (`buchdiagramm.wasm`, 10 hatch patterns without `<pattern>`), **Procedural Ornaments & Dropcaps** (`zierrat.wasm`), **Historical Source Calculator** (`histcalc.wasm` incl. 7 TOML tables), **Stylometrics & Chapter X-Ray** (`stilmetrik.wasm`), and **Timeline & Synoptic Workshop** (`zeitstrahl.wasm`).
  - *WASM Track II:* **OCR / Long-s / Edition Workshop** (`ocr_fraktur.wasm`), **STEM & Scholarly Engines** (`fachsatz.wasm`: chemistry/stoichiometry/molar mass, SI units, sparklines, `100 % K` scale bars, dichotomous keys, Harris matrix, Leiden brackets), **Manuscript Detective** (`buch_detektiv.wasm`), **Book Apparatus: Index & Glossary** (`buch_apparat.wasm` incl. TaxoLang spoiler protection), and **Web Peeler** (`web_schaeler.wasm`, `caps: []` on `setaccio_html` v0.4.0 behind SSRF-guarded Rust fetch).
- **Tufte Marginalia & Historical Typesetting (Spec 024):** New `tufte_marginalien.toml` preset with mirrored outer margin column, collision-free placement, sidenotes, `#rand`/`#randbild`, vertical `#zeit` timeline with cross-page continuation, TaxoLang margin glossary (`#glossar` + auto-first staging), `#ueber`, `#rubrum`, `#rubr`, alternating red/blue `#alinea`, `#synopse`, enhanced `#gesperrt` (ligature protection), `#antiqua`, `#spitzkolumne`, and `#manicula`.
- **Scholarly & Domain Typesetting Modules A–D (Spec 025):** Humanities (`#rn`, `#stelle`, `#rolle`, `#vers`, `#glosse`), STEM/Bio (`#satz`/`#definition`/`#beispiel`/`#beweis`, `#variablen`, `#art`, `#schluessel`), Art History/Archaeology (`#werk`/`#fund`/`#tafel` with separate `Abb.`/`Taf.` counters, detail markers, `#vergleich`, `#unsicher`, automatic `bildnachweis` block), and Music (**offline `abcjs` 6.7.3 MIT plugin** for `` ```abc `` notation incipits + `#b`/`#kreuz`/`#aufloesung`/`#gb`/`#akkord`).
- **Setzkasten, Vector Workshop & Tables/Recipes 3.0 (Specs 023 & 027):** Declarative style packs, split heading/body font selection, 2-channel print colors, `vtracer`, `.docx`/`.odt`/HTML table import, `#rezept-spalten`, and `#zutat` index.
- **New App Icon, Discoverability & Resource Fixes:** Every plugin has a visible drawer/tab button; 6 broken checksums/URLs in `assets/resources.toml` fixed.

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
| `Ctrl+Alt+F` | Open STEM & scholarly workshop |
| `Ctrl+Alt+G` | Open Book Apparatus (index & glossary) |
| `Ctrl+Alt+H` | Open historical source calculator |
| `Ctrl+Alt+D` | Open Manuscript Detective |
| `Ctrl+Alt+O` | Open OCR, long-s & edition workshop |
| `Ctrl+Alt+N` | Open ABC music notation workshop (`abcjs`) |
| `Ctrl+Alt+W` | Open Web Peeler (article, BibTeX & recipe) |
| `Ctrl+Alt+R` | Insert index entry (`#reg`) |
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

Original source code of **Schreibmaschine RS** is licensed under the **MIT License** (see [LICENSE](LICENSE)). The 11 pure-Blood offline WASM engines live in the separate MIT repository **[nonoma66-byte/blood-lab](https://github.com/nonoma66-byte/blood-lab)**. Third-party library notices and embedded components (including Typst `0.15.1`, Apache-2.0, `mermaid` v11.17.2, `abcjs` v6.7.3, and `setaccio-html` v0.4.0) are documented in [LICENSES.txt](LICENSES.txt).

*Developed by Gemini and a Human.*
