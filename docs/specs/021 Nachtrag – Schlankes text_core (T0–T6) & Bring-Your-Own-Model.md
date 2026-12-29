## Nachtrag zu Spec 021: Schlankes `text_core` (Portierung PY Spec 022, T0–T6) & Bring-Your-Own-Model

### Leitprinzip
**Der Autor schreibt, die Technik prüft und ordnet.**
Statt eines schweren, generativen 4B-LLMs als Pflicht-Download wird das bewährte, rein deterministische **`text_core`-Baukastensystem (T0–T6)** aus SchreibmaschinePY direkt als natives Rust-Crate (`crates/text-core`) in den Workspace von **Schreibmaschine RS** portiert — komplett ohne PyO3 und ohne Sidecar-Prozess.

---

### 1. Architektur & Synergie mit Spec 020 (`parakeet-rs`)
- **Natives Workspace-Crate:** `crates/text-core` läuft asynchron im Tauri-Backend (Tokio / Hintergrund-Thread) und streamt Ergebnisse per Tauri-Events ins rechte Werkbank-Panel.
- **Gemeinsame ONNX-Umgebung (`ort`):** Da Spec 020 (`parakeet-rs` + Silero VAD) bereits **ONNX Runtime (`ort`)** prozessweit einmalig initialisiert, nutzt `text_core` exakt dieselbe initialisierte `ort`-Umgebung — kein doppelter Runtime-Overhead, keine Init-Konflikte.
- **RAM-Hygiene:** Alle ONNX-Module implementieren `unload()` (inkl. optionalem `auto_unload_secs`), damit Diktat (`parakeet-rs`) und Lektorat (`text_core`) auf normalen Laptops nie um Arbeitsspeicher konkurrieren.

---

### 2. Die Module (T0–T6) — Anpassung von PY (Djot) auf RS (Prosa-Typst)
Alle Module sind einzeln aktivierbar; kleine ONNX-Gewichte werden opt-in über den SHA-256-Ressourcen-Downloader (Spec 010) nach `<data_dir>/models/text_core/` geladen.

| Modul | Aufgabe | Größe / Lizenz | Anpassung für Schreibmaschine RS |
| :--- | :--- | :--- | :--- |
| **T0** | **Prosa-Typst-Maskierung** | 0 MB (Rust) | Längentreues Maskieren von `#bild(...)`, `#footnote[...]`, `#notiz[...]`, `#reg(...)`, `#anker(...)`, `@key` und Codeblöcken (statt Djot-Syntax). |
| **T6** | **Spracherkennung** | 0–2 MB (Trigramm, ohne ONNX) | Erkennt fremdsprachige Zitate (`en`, `fr`, `la`, `it`, `es`); 1-Klick-Auszeichnung als `#lang("la")[Zitat]`. |
| **T1** | **Stummer Komma-Lektor** | ~150–300 MB (INT8 ONNX, MIT) | Strikter Wort-Diff-Filter (verändert niemals Wörter, nur Satzzeichen). Dockt an die vorbereitete Komma-Schnittstelle aus **Spec 012** (`quelle: "ki"`) an und kann optional Parakeet-Diktate (Spec 020) nachpolieren. |
| **T4** | **Verwechslungs-Radar** | ~70 MB (`distilbert-base-german-cased` INT8 ONNX, Apache-2.0) | Fill-Mask-Prüfung für klassische Stolperpaare (*das/dass, seid/seit, wieder/wider, viel/fiel, den/denn, wen/wenn, in/ihn, im/ihm, tod/tot, waise/weise/weiße, lehre/leere*). |
| **T2** | **Begriffs-, Orts- & Namen-Radar** | klein (ONNX / Heuristik) | Übergibt Funde als Zettelentwürfe direkt an den **TaxoLang-Notizkasten** (`<projekt>/taxo/`, Spec 014) oder in `woerterbuch.txt`. |
| **T3** | **Zeit- & Epochen-Finder** | klein (Rust / ONNX) | Erkennt Jahreszahlen und textliche Zeitangaben (*„Mitte des 18. Jahrhunderts“*) → Übergabe als Chronologie-Entwürfe nach TaxoLang. |
| **T5** | **ProjektGedächtnis & Doppelungs-Radar** | **0 MB Basis** (TF-IDF / n-Gramm) + optional MiniLM/Model2Vec ONNX | Notiz-Echo inkl. `@key` aus `literatur.bib` und Warnung vor doppelt erzählten Passagen über Kapitelgrenzen hinweg. |

---

### 3. „Bring Your Own Model“ (BYOM) für optionale große Sprachmodelle
Für Nutzer, die gezielt mit einem eigenen lokalen LLM experimentieren möchten (z. B. zum freien Glätten langer Diktate), bietet `text_core` eine schlanke **Eigen-Ablage** — **ohne** dass Schreibmaschine RS große Modelle zum Download anbietet oder pflegt:

- **Fester Ablage-Ordner:** `<data_dir>/models/llm/` (Portable-Modus inklusive).
- **Kein eingebauter Download:** Im Ressourcen-Downloader erscheinen **keine** großen LLMs (kein Qwen/Gemma/Llama-Download).
- **UI im Werkbank- / KI-Panel:**
  - Ein kompakter Bereich **„Eigene Sprachmodelle (optional)“** mit einem kurzen, klaren Hinweis auf den unterstützten Standard:
    > *Unterstütztes Format: **GGUF** (z. B. Q4_K_M / Q5_K_M, 1B–8B Parameter, ChatML/Gemma/Llama-Prompt-Format). Lege beliebige `.gguf`-Dateien einfach in den Modell-Ordner.*
  - Button **„Modell-Ordner öffnen“** (öffnet `<data_dir>/models/llm/` direkt im Datei-Explorer über Tauri) + **„Aktualisieren“**.
  - **Automatische Anzeige:** Scannt Rust beim Öffnen des Panels `.gguf`-Dateien im Ordner, werden sie automatisch im Frontend aufgelistet (Dateiname + Dateigröße in GB) und stehen als auswählbares Modell bereit.
  - **Ruhiger Standardzustand:** Liegt keine `.gguf`-Datei im Ordner, bleibt der Bereich unaufdringlich eingeklappt und es wird keinerlei LLM-Laufzeit geladen.
- **Saubere Kapselung:** Das optionale LLM-Backend wird hinter einem eigenen Trait (`LocalLlmEngine`) gekapselt und nutzt bei Lektorats-Aufgaben niedrige Temperatur (`0.0–0.1`), sodass der Autoren-Stil gewahrt bleibt.

---

### 4. Lizenz-Guardrail
- Eigener Code bleibt **MIT**.
- Über den Ressourcen-Downloader ladbare `text_core`-Kleinmodelle (T1–T5) müssen sauber unter **MIT / Apache-2.0 / CC-BY** stehen.
- Nutzer-eigene `.gguf`-Dateien in `<data_dir>/models/llm/` liegen vollständig außerhalb der App-Distribution.