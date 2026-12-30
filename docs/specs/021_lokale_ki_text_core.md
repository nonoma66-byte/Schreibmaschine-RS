# Spec 021: Lokale KI (`text_core`, T0–T6), ProjektGedächtnis & Bring-Your-Own-Model

**Status:** Bereit zur Umsetzung  
**Baut auf:** Spec 006 (`prosa_lexer.rs`), Spec 010 (Ressourcen-Downloader), Spec 011 (Korrekturmarkierungen), Spec 012 (Komma-Weiche), Spec 014 (TaxoLang-Hooks), Spec 020 (`hardware.rs` & `SpeechEngine` / `parakeet-rs`)  
**Leitprinzip:** **Der Autor schreibt, die Technik prüft und ordnet.**  
**Ziel:** Statt eines schweren, generativen 4B-LLMs als Pflicht-Download wird das bewährte, rein deterministische **`text_core`-Baukastensystem (T0–T6)** aus SchreibmaschinePY (Spec 022) direkt als natives Rust-Crate (`crates/text-core`) in den Workspace von **Schreibmaschine RS** portiert — komplett ohne PyO3 und ohne Sidecar-Prozess. Ergänzt wird es durch echtes Async-Streaming, das Scharfschalten der vorbereiteten Schnittstellen (T2/T3-Zettelentwürfe, T5-ProjektGedächtnis, KI-Kommaregeln, Prosa-Typst-Lektorat) sowie eine optionale **Bring-Your-Own-Model (BYOM)**-Eigenablage für nutzereigene `.gguf`-Dateien.

---

## 1. Architektur, Synergie mit Spec 020 & Ressourcen-Schutz

* **Natives Workspace-Crate (`crates/text-core`):**
  * Wird direkt als natives Rust-Crate in den Workspace aufgenommen (komplett ohne PyO3 und ohne Sidecar-Prozess).
  * Optionale/feature-entkoppelte Einbindung bzw. kompakter No-Op-/Fallback-Adapter, sodass der gesamte Workspace jederzeit fehlerfrei baut und auch ohne heruntergeladene ONNX-Gewichte 100 % nutzbar bleibt.
* **Echtes Async-Streaming:**
  * `crates/text-core` läuft asynchron im Tauri-Backend (Tokio / Hintergrund-Thread) und streamt Ergebnisse bzw. Tokens per Tauri-Events / Channel (`ai://stream`) ins rechte Werkbank-Panel.
  * Laufende Anfragen lassen sich jederzeit verzögerungsfrei abbrechen (`Esc` / Stop-Button).
* **Gemeinsame ONNX-Umgebung (`ort`):**
  * Da Spec 020 (`parakeet-rs` + Silero VAD) bereits **ONNX Runtime (`ort`)** prozessweit einmalig initialisiert, nutzt `text_core` exakt dieselbe initialisierte `ort`-Umgebung — kein doppelter Runtime-Overhead, keine Init-Konflikte.
* **RAM-/VRAM-Hygiene & Koordination mit Spec 020:**
  * Nutzt `sm-core::hardware` (Spec 020) für Backend-/Modell-Empfehlungen im Ressourcen-Downloader (Spec 010).
  * **Lazy-Load:** Modelle werden erst bei tatsächlicher Nutzung geladen.
  * **Explizites `unload()` & Idle-Unload:** Alle ONNX-Module implementieren `unload()` (inkl. konfigurierbarem `auto_unload_secs`, Standard: 600 s / 10 Minuten), damit Diktat (`parakeet-rs`) und Lektorat (`text_core`) auf normalen Laptops nie um Arbeitsspeicher konkurrieren.
  * **Gegenseitige Rücksichtnahme:** Startet der Nutzer das Diktat (Spec 020) bei aktivem RAM-/VRAM-Schutz (Standard bei ≤ 8 GB VRAM), werden aktive `text_core`-Modelle sauber entladen (und umgekehrt).
* **Modell-Ablage:** Kleine ONNX-Gewichte liegen unter `<data_dir>/models/text_core/` (oder in einem vom Nutzer gewählten lokalen Modell-Ordner) und werden opt-in über den SHA-256-Ressourcen-Downloader (Spec 010) nachgeladen.

---

## 2. Die deterministischen Module (T0–T6) — Prosa-Typst statt Djot

Alle Module sind einzeln aktivierbar; kleine ONNX-Gewichte werden opt-in über den SHA-256-Ressourcen-Downloader (Spec 010) nach `<data_dir>/models/text_core/` geladen.

| Modul | Aufgabe | Größe / Lizenz | Anpassung für Schreibmaschine RS |
| :--- | :--- | :--- | :--- |
| **T0** | **Prosa-Typst-Maskierung** | 0 MB (Rust) | Längentreues Maskieren auf Basis von `prosa_lexer.rs` (Spec 006) für `#bild(...)`, `#vollbild(...)`, `#rezept(...)`, `#footnote[...]`, `#notiz[...]`, `#reg(...)`, `#anker(...)`, `@key` und Codeblöcke (statt Djot-Syntax). Zitierschlüssel und Bildpfade werden nach der Verarbeitung exakt wieder eingesetzt. |
| **T6** | **Spracherkennung** | 0–2 MB (Trigramm, ohne ONNX) | Erkennt fremdsprachige Zitate (`en`, `fr`, `la`, `it`, `es`); 1-Klick-Auszeichnung als `#lang("la")[Zitat]`. |
| **T1** | **Stummer Komma-Lektor** | ~150–300 MB (INT8 ONNX, MIT) | Strikter Wort-Diff-Filter (verändert niemals Wörter, nur Satzzeichen). Dockt an die vorbereitete Komma-Schnittstelle aus **Spec 012** (`CommaHint` / `HintSource::Ai`, `quelle: "ki"`) an und kann optional Parakeet-Diktate (Spec 020) nachpolieren. |
| **T4** | **Verwechslungs-Radar** | ~70 MB (`distilbert-base-german-cased` INT8 ONNX, Apache-2.0) | Fill-Mask-Prüfung für klassische Stolperpaare (*das/dass, seid/seit, wieder/wider, viel/fiel, den/denn, wen/wenn, in/ihn, im/ihm, tod/tot, waise/weise/weiße, lehre/leere*). |
| **T2** | **Begriffs-, Orts- & Namen-Radar** | klein (ONNX / Heuristik) | Übergibt Funde als `.taxo`-Zettelentwürfe passend zur aktiven `.profile.toml` direkt an den **TaxoLang-Notizkasten** (`<projekt>/taxo/`, Spec 014) oder in `woerterbuch.txt`. |
| **T3** | **Zeit- & Epochen-Finder** | klein (Rust / ONNX) | Erkennt Jahreszahlen und textliche Zeitangaben (*„Mitte des 18. Jahrhunderts“*) → Übergabe als Chronologie-Entwürfe nach TaxoLang. |
| **T5** | **ProjektGedächtnis & Doppelungs-Radar** | **0 MB Basis** (TF-IDF / n-Gramm) + optional MiniLM/Model2Vec ONNX | Notiz-Echo inkl. `@key` aus `literatur.bib`, `build_chapter_context`-Konsistenz-Check (Spec 014) und Warnung vor doppelt erzählten Passagen über Kapitelgrenzen hinweg. |

---

## 3. Scharfschalten der Schnittstellen & Rechtes Werkbank-Panel

### 3.1 TaxoLang-Notizkasten (Spec 014)
* **T2/T3-Zettelentwürfe:** Im `TaxoCardEditor` oder per Rechtsklick auf eine markierte Textstelle erzeugt `text_core` einen `.taxo`-Zettelentwurf passend zur aktiven `.profile.toml` (inkl. Felder und `~`-Synonyme). Der Entwurf öffnet sich stets im Editor zur Prüfung vor dem Speichern.
* **T5-ProjektGedächtnis (Konsistenz-Check & Doppelungs-Radar):** Nutzt `build_chapter_context` aus Spec 014, um relevante Zettel aus `<projekt>/taxo/` als Fakten-Kontext heranzuziehen und das aktuelle Kapitel auf Widersprüche bei Namen, Jahreszahlen, Ortsangaben oder Figuren-Merkmalen sowie auf doppelt erzählte Passagen über Kapitelgrenzen hinweg zu prüfen.

### 3.2 KI-Kommaregeln (Spec 012)
* Dockt direkt an `CommaHint` mit `HintSource::Ai` (`quelle: "ki"`) im Lektorats-Tab an und ergänzt die schnellen 80/20-Regeln optional um die kniffligen ~20 % (verschachtelte Nebensätze, Appositionen, erweiterte Infinitive) sowie um das optionale Nachpolieren von Parakeet-Diktaten (Spec 020).

### 3.3 Prosa-Typst-Lektorat (Spec 011)
* Vorschläge überschreiben **niemals** stillschweigend den Manuskripttext.
* Per Klick lassen sich Ergebnisse wahlweise übernehmen als:
  * **Korrekturmarkierung:** `#sub[alt][neu]` (bleibt im normalen Review-Fluss mit `[Annehmen]` / `[Ablehnen]`),
  * **Lektorats-Blase:** `#notiz(prio: "info")[...]`,
  * **Sprachauszeichnung (T6):** `#lang("...")[...]`,
  * oder schlicht in die Zwischenablage kopieren.

### 3.4 Rechtes Werkbank-Panel (Sub-Tab „KI-Werkstatt“)
* **Aufgaben statt Prompt-Raten:**
  * *Absatz glätten / straffen*
  * *Stil- & Lesbarkeits-Feedback*
  * *Abstract / Zusammenfassung* (ideal für Jahrbuch-Beiträge)
  * *Konsistenz-Check (ProjektGedächtnis)*
  * Freies Rückfragefeld zum aktuell markierten Abschnitt
* **Prosa-Typst-Schutzschild (Modul T0 auf Basis von `prosa_lexer.rs`, Spec 006):** Maskiert vor jeder Verarbeitung automatisch Prosa-Typst-Bausteine (`#bild(...)`, `#vollbild(...)`, `#rezept(...)`, `@key`, `#footnote[...]`, `#notiz[...]`, `#reg(...)`, `#anker(...)`, Codeblöcke) längentreu durch eindeutige Platzhalter und setzt sie in der Antwort exakt wieder ein.

---

## 4. „Bring Your Own Model“ (BYOM) für optionale große Sprachmodelle

Für Nutzer, die gezielt mit einem eigenen lokalen LLM experimentieren möchten (z. B. zum freien Glätten langer Diktate), bietet `text_core` eine schlanke **Eigen-Ablage** — **ohne** dass Schreibmaschine RS große Modelle zum Download anbietet oder pflegt:

* **Fester Ablage-Ordner:** `<data_dir>/models/llm/` (Portable-Modus inklusive).
* **Kein eingebauter Download:** Im Ressourcen-Downloader (Spec 010) erscheinen **keine** großen LLMs (kein Qwen/Gemma/Llama-Download).
* **UI im Werkbank- / KI-Panel:**
  * Ein kompakter Bereich **„Eigene Sprachmodelle (optional)“** mit einem kurzen, klaren Hinweis auf den unterstützten Standard:
    > *Unterstütztes Format: **GGUF** (z. B. Q4_K_M / Q5_K_M, 1B–8B Parameter, ChatML/Gemma/Llama-Prompt-Format). Lege beliebige `.gguf`-Dateien einfach in den Modell-Ordner.*
  * Button **„Modell-Ordner öffnen“** (öffnet `<data_dir>/models/llm/` direkt im Datei-Explorer über Tauri) + **„Aktualisieren“**.
  * **Automatische Anzeige:** Scannt Rust beim Öffnen des Panels `.gguf`-Dateien im Ordner, werden sie automatisch im Frontend aufgelistet (Dateiname + Dateigröße in GB) und stehen als auswählbares Modell bereit.
  * **Ruhiger Standardzustand:** Liegt keine `.gguf`-Datei im Ordner, bleibt der Bereich unaufdringlich eingeklappt und es wird keinerlei LLM-Laufzeit geladen.
* **Saubere Kapselung:** Das optionale LLM-Backend wird hinter einem eigenen Trait (`LocalLlmEngine`) gekapselt und nutzt bei Lektorats-Aufgaben niedrige Temperatur (`0.0–0.1`), sodass der Autoren-Stil gewahrt bleibt.

---

## 5. Lizenz-Guardrail

* Eigener Code bleibt **MIT**.
* Über den Ressourcen-Downloader ladbare `text_core`-Kleinmodelle (T1–T5) müssen sauber unter **MIT / Apache-2.0 / CC-BY** stehen.
* Nutzer-eigene `.gguf`-Dateien in `<data_dir>/models/llm/` liegen vollständig außerhalb der App-Distribution.

---

## Akzeptanzkriterien (Definition of Done)
- [ ] **Natives Crate & gemeinsame `ort`-Umgebung:** `crates/text-core` baut sauber im Workspace (ohne PyO3/Sidecar), teilt sich die in Spec 020 initialisierte ONNX-Runtime (`ort`) und bleibt auch ohne heruntergeladene ONNX-Modelle vollständig funktionsfähig.
- [ ] **Module T0–T6:** T0-Maskierung (Unit-Tests belegen unverändertes Erhalten von `#bild`, `#vollbild`, `#rezept`, `#footnote`, `#notiz`, `#reg`, `#anker`, `@key`, Codeblöcken), T6-Spracherkennung (`#lang("...")[...]`), T1-Komma-Lektor (strikter Wort-Diff-Filter, `HintSource::Ai`), T4-Verwechslungs-Radar, T2/T3-TaxoLang-Entwürfe und T5-ProjektGedächtnis/Doppelungs-Radar funktionieren zuverlässig.
- [ ] **Streaming & RAM-Hygiene:** Ergebnisse streamen asynchron ins Werkbank-Panel, lassen sich jederzeit abbrechen (`Esc` / Stop-Button) und alle ONNX-Module implementieren `unload()` inkl. `auto_unload_secs` und Koordination mit `SpeechEngine` (Spec 020).
- [ ] **Kein stilles Überschreiben:** Übernahmen ins Manuskript erfolgen nur nach expliziter Nutzeraktion als `#sub[alt][neu]`, `#notiz(prio: "info")[...]`, `#lang("...")[...]` oder über die Zwischenablage.
- [ ] **BYOM-Eigenablage:** `<data_dir>/models/llm/` wird auf `.gguf`-Dateien gescannt (Dateiname + Größe in GB), „Modell-Ordner öffnen“ und „Aktualisieren“ funktionieren, der Bereich bleibt bei leerem Ordner ruhig eingeklappt ohne LLM-Laufzeit und im Downloader erscheinen keine großen LLMs.

---

## Explizite Nicht-Ziele für Spec 021
- Keine Pflicht-Downloads oder eingebaute Downloads großer generativer LLMs (Qwen/Gemma/Llama).
- Keine PyO3-/Python-Anbindung und kein Sidecar-Prozess.
- Die gemeinsame Hardware-/GPU-Erkennung liegt bereits in **Spec 020** (`crates/sm-core/src/hardware.rs`).
