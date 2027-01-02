# Roadmap — Schreibmaschine RS

Verbindliche Reihenfolge aller Spezifikationen unter [`docs/specs/`](specs/).  
Neu zugeschnitten aus den ursprünglichen Entwürfen `Spec 006`–`Spec 024`, um Redundanzen zu beseitigen, gemeinsame Rust-Fundamente nur einmal zu bauen und die Umsetzungsreihenfolge konfliktfrei zu halten.

---

## Rand-Architektur (ab Spec 006)

* **Linker Rand — „Das Buch“ (Projekt, Wissen & Ein-/Ausgabe):**
  1. **Projekt & Buch-Bauplan** (Kapitel, `[[book]]`, Gliederung, Snapshots)
  2. **Notizkasten (TaxoLang)** & **Quellen-Werkstatt (`literatur.bib`)**
  3. **Import & Export** (PDF, Druckvorstufe/PDF/X, Pandoc, Preflight/Verpacken, Briefprofile, Import)
* **Rechter Rand — „Die Werkbank“ (Arbeit am Text & Atmosphäre):**
  1. **Werkstätten** (Diagramme, Tabellen, Formeln, Bilder)
  2. **Lektorat** (Rechtschreibung, Korrektur, Stil & Synonyme, Mikrotypografie, Kommas, Zitate & Belege)
  3. **Atmosphäre & Themes** (Schreibtisch, Themengalerie, Ton & Ruhe)
  4. **Diktat & KI** *(ab Spec 020 / 021)*

---

## 9 gemeinsame Kern-Bausteine (einmal bauen, mehrfach nutzen)

| Baustein | Datei / Crate | Eingeführt in | Mitgenutzt in |
| :--- | :--- | :--- | :--- |
| **`ResourceResolver`** (3-Ebenen-Suche + Traversal-Schutz) | `crates/sm-core/src/resolver.rs` | [Spec 006](specs/006_fundament_typografie_glyphen.md) | 008, 010, 011, 013, 015, 023 |
| **`prosa_lexer`** (Fließtext vs. Typst-Syntax/Code) | `crates/sm-core/src/prosa_lexer.rs` | [Spec 006](specs/006_fundament_typografie_glyphen.md) | 011, 012, 015, 021 |
| **`archive`** (Zip-Slip-sicheres ZIP-Modul) | `crates/sm-core/src/archive.rs` | [Spec 010](specs/010_ressourcen_projektverwaltung.md) | 014, 017 („Verpacken“) |
| **`ProjectVocabulary`** (`woerterbuch.txt` + TaxoLang) | `crates/sm-core/src/vocabulary.rs` | [Spec 011](specs/011_lektorat_basis.md) | 014, 020 (Whisper), 022 (Ghostwriter) |
| **`bib_hygiene`** (Quellen-Qualitätsprüfung) | `crates/sm-core/src/bib_hygiene.rs` | [Spec 015](specs/015_quellen_werkstatt.md) | 017 (`preflight.rs`) |
| **`preview`** (SVG-Rendering inkl. Seiten-Metadaten) | `crates/sm-typst/src/preview.rs` | [Spec 016](specs/016_layout_vorschau_leuchttisch.md) | `F5`-Vorschau, Leuchttisch, 018 (Brief-Sichtprobe) |
| **`hardware`** (GPU/VRAM/CUDA/Vulkan/RAM/AVX2) | `crates/sm-core/src/hardware.rs` | [Spec 020](specs/020_hardware_diktat_whisper.md) | 010 (Downloader), 020 (Diktat / `SpeechEngine`), 021 (`text_core`) |
| **`wasmLoader` & WASM-Plugin-Fundament** (`.wasm`-MIME, `beforeCompile`-Staging-Fix) | `app/ui/src/wasmLoader.js`, `app/src-tauri/src/protocol.rs`, `app/ui/src/main.js` | [Spec 028](specs/028_mikrotypografie_engine_v2.md) | 029, 030, 031, 032, 033, 034–039 |
| **`text_kern`** (Prosa-Typst-Schutz-Lexer, UTF-16-Offsets, DIN-5007-Folding, Levenshtein, Aho-Corasick, Editions-Klammerprüfung) | `blood-lab/crates/text_kern` | Post-v1.0 WASM-Schiene II | 034, 035, 036, 037/039, 038 |

---

## Übersicht aller Spezifikationen

### Abgeschlossen (`v0.5.0-beta.1`)

| Spec | Datei | Schwerpunkt |
| :--- | :--- | :--- |
| **001** | [`001_mvp.md`](specs/001_mvp.md) | MVP: Rust-Kern, Tauri v2, CodeMirror 6, `universal.typ` |
| **002** | [`002_plugins_themes.md`](specs/002_plugins_themes.md) | Plugin-System API v3.0, externe Themes, Mermaid, Mikrotypografie |
| **003** | [`003_interaktive_karten.md`](specs/003_interaktive_karten.md) | Bild-/Tabellen-Karten, `pageGuides.js` |
| **004** | [`004_atmosphaere_audio.md`](specs/004_atmosphaere_audio.md) | `audio-core`, Ambience, `mechanics.js`, `ruler.js`, Fokus-Modi |
| **005** | [`005_alltag_beta.md`](specs/005_alltag_beta.md) | Eingebettetes Typst (`sm-typst`), Splashscreen, Beta-Packaging |
| **006** | [`006_fundament_typografie_glyphen.md`](specs/006_fundament_typografie_glyphen.md) | Rand-Aufteilung, `ResourceResolver`, `prosa_lexer`, Typografie (`#tiny`–`#Huge`), Glyphen-Plugin |
| **007** | [`007_werkstaetten.md`](specs/007_werkstaetten.md) | Rechter Reiter „Werkstätten“: Mermaid (`%% sm:`, Schraffuren), Tabellen 2.0, Live-Formeln |
| **008** | [`008_material_theming_titelleiste.md`](specs/008_material_theming_titelleiste.md) | `sm-theme://`, Material-CSS, eigene Titelleiste, Lock-Keys (`CAPS`/`NUM`), Themengalerie |
| **009** | [`009_schreibtisch_mechanik_audio.md`](specs/009_schreibtisch_mechanik_audio.md) | Schreibtisch-Deko, 3+3 Lineal-Knöpfe, Mechanik 2.0, neue Ambience-Sounds, Reference-Themes |
| **010** | [`010_ressourcen_projektverwaltung.md`](specs/010_ressourcen_projektverwaltung.md) | SHA-256-Ressourcen-Downloader, Snapshots, `archive.rs`, globale Suche, 3-Ebenen-Kaskade |
| **011** | [`011_lektorat_basis.md`](specs/011_lektorat_basis.md) | Lektorat Basis: `spellbook`, `ProjectVocabulary`, Korrekturmarkierungen, OpenThesaurus, Mikrotypografie |
| **012** | [`012_lektorat_komma_zitate.md`](specs/012_lektorat_komma_zitate.md) | 80/20-Kommavorschläge, Anführungszeichen-Zustandsautomat, Zitate- & Beleg-Prüfer |
| **013** | [`013_buch_bauplan_buchsatz.md`](specs/013_buch_bauplan_buchsatz.md) | Modularer Buch-Bauplan (`[[book]]`), CSL, Register, 2-Modi-Fußnoten-Apparat, Einzüge |
| **014** | [`014_taxolang_notizkasten.md`](specs/014_taxolang_notizkasten.md) | TaxoLang-Notizkasten, Profil-Editor, Kapitel-Radar, `taxo_verzeichnis`, KI-Hooks |
| **015** | [`015_quellen_werkstatt.md`](specs/015_quellen_werkstatt.md) | Quellen-Werkstatt (`literatur.bib`), `stadtarchiv.csl`, SSRF-Schutz, BibTeX-Assistent, `bib_hygiene` |
| **016** | [`016_layout_vorschau_leuchttisch.md`](specs/016_layout_vorschau_leuchttisch.md) | `#vollbild`/Vakat, Ausbruch, linker Start, `#zweispaltig`, `F5`-Vorschau + Buch-Leuchttisch |
| **017** | [`017_export_druckvorstufe_preflight_diff.md`](specs/017_export_druckvorstufe_preflight_diff.md) | Ghostscript/PDF/X/A, Pandoc, Import, einheitlicher `preflight.rs` + Verpacken, Redaktions-Diff |
| **018** | [`018_briefmaschine.md`](specs/018_briefmaschine.md) | Absender-Profile (`brief_profile.toml`), Briefkopf-Editor, `.dotx`/`.docx`-Extraktor |
| **019** | [`019_cooklang_kochbuch.md`](specs/019_cooklang_kochbuch.md) | `crates/sm-cooklang`, `#rezept(...)`-Karte, `.cook`-Editor, `kochbuch.toml`, Zutaten-Register |
| **020** | [`020_hardware_diktat_whisper.md`](specs/020_hardware_diktat_whisper.md) | `hardware.rs`, `sm-speech` (`SpeechEngine` + `parakeet-rs` INT8 ONNX), `audio-core::speech_prep`, Silero VAD, TurboBias-Hotwords, Audio-Import |
| **021** | [`021_lokale_ki_text_core.md`](specs/021_lokale_ki_text_core.md) | `crates/text-core` (T0–T6, gemeinsame `ort`-Runtime), Async-Streaming, ProjektGedächtnis, Prosa-Typst-Schutzschild & BYOM (`.gguf`) |

### Weg zur v1.0 (`022`)

| Spec | Datei | Schwerpunkt |
| :--- | :--- | :--- |
| **022** | [`022_theme_studio_alltagshelfer_v1.md`](specs/022_theme_studio_alltagshelfer_v1.md) | **Abgeschlossen (v1.0.0):** Theme-Studio, Ghostwriter, Alltagshelfer, Tabellen-Feinschliff, 3-Reiter-`F1`-Overlay, Packaging & v1.0-Abnahme |

### Post-v1.0 (`023` – `027`)

| Spec | Datei | Schwerpunkt |
| :--- | :--- | :--- |
| **023** | [`023_setzkasten_vektor_werkstatt.md`](specs/023_setzkasten_vektor_werkstatt.md) | **Abgeschlossen:** Deklarative Stil-Pakete („Der Setzkasten“), Projekt-Fontauswahl (Überschriften/Fließtext) & Rust-Vektor-Werkstatt (`vtracer`) |
| **024** | [`024_marginalien_historischer_satz.md`](specs/024_marginalien_historischer_satz.md) | **Abgeschlossen:** Tufte-Marginalien (Spiegelung, Kollisionsschutz, Sidenotes), `#rand`/`#randbild`, vertikaler `#zeit`-Zeitstrahl, TaxoLang-Randglossar (`#glossar` + Auto-Erstnennung) & Historischer Satz (`#ueber`, `#rubrum`, `#rubr`, `#alinea`, `#synopse`, erweitertes `#gesperrt`, `#antiqua`, `#spitzkolumne`, `#manicula`) |
| **025** | [`025_wissenschaft_fachsatz.md`](specs/025_wissenschaft_fachsatz.md) | **Abgeschlossen:** 4 Fachsatz-Module — Geisteswiss. (`#rn`, `#stelle`, `#rolle`, `#vers`, `#glosse`), MINT/Bio (`#satz`, `#definition`, `#beispiel`, `#beweis`, `#variablen`, `#art`, `#schluessel`), Kunst/Archäologie (`#werk`, `#fund`, `#tafel`, `#vergleich`, `#verweis-rand`, Detail-Marker, `#unsicher`, `bildnachweis`-Block) & Musik (`abcjs`-Plugin 6.7.3 offline, `#b`/`#kreuz`/`#aufloesung`, `#gb`, `#akkord`) |
| **026** | [`026_3d_typenhebel_plugin.md`](specs/026_3d_typenhebel_plugin.md) | 3D-Mechanik-Plugin (`typenhebel-3d`, Three.js/Sculta, On-Demand 0 % Idle), Sci-Fi-Laser/Gyroskop, Hintergrundbilder & satiniertes Plexiglas |
| **027** | [`027_tabellen_rezepte_werkstatt.md`](specs/027_tabellen_rezepte_werkstatt.md) | **Abgeschlossen:** Tabellen-Werkstatt 3.0 (PY-Parität, `.docx`/`.odt`/HTML-Import, Projekt-Standards) & Flexible Rezept-Werkstatt (Dialog, bearbeitbarer Text, `#rezept-spalten`, `#zutat`-Register) |

### Post-v1.0 WASM-Schiene I (`028` – `033`, abgeschlossen)

Empfohlene Umsetzungsreihenfolge: **028** (Fundament + Pilot) → **031** / **032** (reine Logik/Mathe) → **`svg-kern`:** **029** → **033** → **030**.

| Spec | Datei | Schwerpunkt |
| :--- | :--- | :--- |
| **028** | [`028_mikrotypografie_engine_v2.md`](specs/028_mikrotypografie_engine_v2.md) | Mikrotypografie-Engine v2 (8 Gruppen, `mikrotypo.wasm`, `wasmLoader.js`, `sm-plugin` `.wasm`, `beforeCompile`-Fix, 53 Fixtures) |
| **029** | [`029_diagramm_daten_werkstatt.md`](specs/029_diagramm_daten_werkstatt.md) | Vereinte Diagramm- & Daten-Werkstatt (`diagramModal.js`, Mermaid + `buchdiagramm.wasm`, 10 Buchdruck-Schraffuren ohne `<pattern>`) |
| **030** | [`030_zierrat_initialen_buchdruck.md`](specs/030_zierrat_initialen_buchdruck.md) | Prozeduraler Zierrat (`zierrat.wasm`), 2-Schichten-Schmuckinitialen & 2-Kanal-Buchdruck-Farbsystem im Core-Setzkasten (abgeglichen mit Spec 023) |
| **031** | [`031_historischer_quellenrechner.md`](specs/031_historischer_quellenrechner.md) | Historischer Quellen-, Einheiten- & Kalender-Rechner (`histcalc.wasm`, TOML-Maßtabellen, Römisch/Apostrophus, Osterarithmetik, Revolutionskalender) |
| **032** | [`032_stilmetrik_kapitel_roentgen.md`](specs/032_stilmetrik_kapitel_roentgen.md) | Stilmetrik-Engine & Kapitel-Röntgen (`stilmetrik.wasm` in `lektoratDrawer.js`, LIX/WSTF/Flesch-DE/MATTR, `stil_marotten.txt`, löst `analyze_style` ab) |
| **033** | [`033_zeitstrahl_synchronopse.md`](specs/033_zeitstrahl_synchronopse.md) | Zeitstrahl- & Synchronopse-Werkstatt (`zeitstrahl.wasm`, `vertikal`/`horizontal`/`synchronopse`, TaxoLang-Brücke, Abgrenzung zu Spec 024 §1.4) |

### Post-v1.0 WASM-Schiene II (`034` – `039`, abgeschlossen)

Gemeinsames Fundament: **`blood-lab/crates/text_kern`**, **`svg_kern`** sowie **`setaccio_html`** (`v0.4.0`, MIT, `caps: []`). Alle WASM-Module werden per `bloodywasm-opt.exe` (`-Oz --converge`) geschrumpft und sind sichtbar im Werkstätten-, Lektorat- und Preflight-UI verankert.  
Umgesetzte Reihenfolge: **`text_kern`** → **034** / **036** → **037+039 (`buch_apparat.wasm`)** → **035** → **038**.

| Spec | Datei | Schwerpunkt |
| :--- | :--- | :--- |
| **034** | [`034_ocr_fraktur_langes_s.md`](specs/034_ocr_fraktur_langes_s.md) | `ocr_fraktur.wasm`: zweistufige OCR-Hygiene, bidirektionale Langes-s-Engine, Editions-/Folio-Prüfer (`text_kern` + `histcalc`-Brücke) |
| **035** | [`035_mint_fachsatz_engines.md`](specs/035_mint_fachsatz_engines.md) | `fachsatz.wasm`: Chemie/SI, Sparklines & Maßstabsbalken auf `svg_kern`, Bestimmungsschlüssel/Harris-Matrix/Leidener Klammern auf `text_kern`; schlanke Typst-Fallbacks in `universal.typ` |
| **036** | [`036_manuskript_detektiv.md`](specs/036_manuskript_detektiv.md) | `buch_detektiv.wasm`: zentrale Read-Only-Schlussredaktion inkl. kapitelübergreifender Schreibweisen-Drift, tote/verwaiste Assets, Absatzdubletten & Struktur-/„Ebd.“-Hygiene (Sub-Tab im Preflight/Lektorat) |
| **037 + 039** *(vereint)* | [`037_register_spuerhund.md`](specs/037_register_spuerhund.md) + [`039_glossar_kompositor.md`](specs/039_glossar_kompositor.md) | **`buch_apparat.wasm`**: gemeinsames 2-Tab-Werkzeug *Buch-Apparat (Register & Glossar)* auf `text_kern` (ein Katalog-Scanner & Entdecker-Modus für `#reg(...)`, `glossar.toml` & TaxoLang-Spoiler-Schutz; ohne doppelten Schreibweisen-Wächter, da zentral in 036; Randglossar-Marginalien optional über Spec 024) |
| **038** | [`038_web_schaeler.md`](specs/038_web_schaeler.md) | `web_schaeler.wasm` (`caps: []`, auf `setaccio_html` + `text_kern`): Zero-Capability-HTML-Extraktor hinter der SSRF-geschützten Rust-Schleuse (`fetch_safe_html`) mit 3-Modus-Werkstatt (Artikel → Prosa-Typst, Quelle → BibTeX, Rezept → Cooklang) |

---

## Mapping: Ursprüngliche GitHub-Specs → Neuer Zuschnitt

| Ursprünglich (GitHub) | Neu | Bemerkung |
| :--- | :--- | :--- |
| Spec 006 (§1–3, §5) | **006** | §4 (Mikrotypografie) → **011** (ohne Wegwerf-Regex für Anführungszeichen) |
| Spec 007 | **007** | 1:1 übernommen |
| Spec 008 (§1) | **008** | `sm-theme://` vorgezogen zum Material-Fundament |
| Spec 008 (§2–5 + Anhang) | **009** | Zusammen mit Audio & Referenz-CSS |
| Spec 009 | **011** | Ergänzt um `ProjectVocabulary` & Mikrotypografie |
| Spec 010 (§1–5, §7) | **008** | Vorgezogen vor Schreibtisch/Referenz-Themes |
| Spec 010 (§6 Audio, §8 CSS) | **009** | Direkt mit Mechanik 2.0 & Referenz-Themes |
| Spec 011 (§1–3) | **010** | Downloader bewusst vor Lektorat (**011**) |
| Spec 011 (§4–6) | **013** | Ohne Wegwerf-`glossar.toml`/`autoren.toml`, ohne `#rand` (→ 024), ohne doppelten DPI-Check (→ 017) |
| Spec 012 (§1 Rand-Aufteilung) | **006** | Sofort eingeführt (spart späteren Drawer-Umzug) |
| Spec 012 (§2–7) | **014** | Nutzt `ProjectVocabulary` aus **011** |
| Spec 013 (ohne doppelten Tab 2) | **017** | Literatur-Fußnoten-Übernahme liegt zentral in **015** |
| Spec 014 (§1 `F5`-Vorschau) | **016** | Vereint mit Buch-Leuchttisch (eine `preview.rs`-Pipeline) |
| Spec 014 (§2 Ghostwriter, §4 Alltagshelfer) | **022** | `pageGuides.js`-Delta + einheitliches 3-Reiter-`F1`-Overlay |
| Spec 014 (§3 Briefmaschine) | **018** | Eigenes fokussiertes Paket |
| Spec 015 | **012** | Direkt an Lektorat Basis (**011**) angeschlossen |
| Spec 016 (§1–5) | **015** | Quellen-Werkstatt + wiederverwendbares `bib_hygiene` |
| Spec 016 (§6 Buchsatz-Einzüge) | **013** | Zum Profi-Buchsatz verschoben |
| Spec 017 (§1–2 Cooklang) | **019** | Eigenes Domänen-Crate `sm-cooklang` |
| Spec 017 (§3–5 Layout) | **016** | Allgemeine Buch-Layout-Features |
| Spec 018 | **020** | Nach `hardware.rs` aus orig. Spec 019 §1 |
| Spec 019 (§1 `hardware.rs`) | **020** | Vorgezogen, da Spec 020 direkt davon abhängt |
| Spec 019 (§2–5 `text_core`) | **021** | Eigenes Adapter-Crate `sm-ai` |
| Spec 020 (§1–2 Preflight, Verpacken, Diff) | **017** | Einheitlicher `preflight.rs` im **linken** Import-&-Export-Drawer |
| Spec 020 (§3 Buch-Leuchttisch) | **016** | Ansichtsmodus der `F5`-Vorschau |
| Spec 021 (§1, §3, §4) | **022** | Einheitliches `F1`-Overlay + v1.0-Finish |
| Spec 021 (§2 Lock-Key-Indikator) | **008** | Direkt in die eigene Titelleiste integriert |
| Spec 022 | **023** | Post-v1.0: Setzkasten & `vtracer` |
| Spec 023 | **024** | Post-v1.0: `#gesperrt[...]` erweitert statt doppeltem `#sperr` |
| Spec 024 | **025** | Post-v1.0: 4 unabhängige optionale Fachsatz-Module |
