# Spec 018 — Offline-Diktat (`Whisper.cpp`), Rust-VAD & Projekt-Kontext-Prompt

**Status:** Entwurf / Bereit zur Umsetzung  
**Baut auf:** Spec 001–017 (`sm-core`, `audio-core` / `cpal`, SHA-256-Ressourcen-Downloader aus Spec 011, TaxoLang-Notizkasten aus Spec 012, Anführungszeichen-Kaskade aus Spec 015, gemeinsame Hardware-Erkennung aus Spec 019)  
**Ziel:** Schnelles, zu 100 % offline laufendes Diktat über `whisper.cpp` (Sidecar) mit nativer Rust-Mikrofonaufnahme, Pre-Roll-Ringpuffer, echtem Sprachdetektor (VAD), 60-FPS-Pegelkurve, automatischem Ambience-Ducking, GPU-gestützter Paket-Empfehlung, Projekt-Kontext-Prompt (`woerterbuch.txt` + TaxoLang) sowie lizenzsauberer Audio-Datei-Transkription.

---

## 1. Native Rust-Audio-Aufnahme & Sprachdetektor (`crates/sm-core/src/dictation.rs`)

Die gesamte Mikrofon- und Signalverarbeitung läuft direkt in einem dedizierten Rust-Hintergrund-Thread (kein Python, kein WebRTC-Browser-Umweg):

* **Native Aufnahme (`cpal` / WASAPI):** Greift direkt auf das gewählte System-Mikrofon zu und führt ein sauberes Live-Resampling auf **16 kHz Mono (PCM f32/i16)** durch (das native Eingabeformat von `whisper.cpp`).
* **Pre-Roll-Ringpuffer (~400 ms):** Hält fortlaufend die letzten ~400 ms Audio im RAM bereit. Sobald Sprache erkannt wird, wird dieser Vorlauf automatisch vorangestellt, damit keine Anfangssilben abgeschnitten werden.
* **Echter Sprachdetektor (VAD) + Pausen-Erkennung:**
  * Kombiniert ein leichtgewichtiges, reines Rust-VAD-Modul (z. B. `earshot` / WebRTC-VAD) mit einer sichtbaren, vom Nutzer feinjustierbaren **Lautstärke-Schwelle** und **Pausen-Dauer** (Standard z. B. `900 ms`).
  * Unterscheidet zuverlässig menschliche Sprache von Tastaturklicken oder Raumgeräuschen; optionaler 1-Klick-Button zur kurzen Grundrauschen-Kalibrierung.
* **Automatisches Ambience-Ducking (`audio-core`):** Sobald das Mikrofon scharf geschaltet wird, blendet das Backend laufende `audio-core`-Kulissen (Regen, Kamin, Meeresrauschen) sanft aus und fährt sie nach Beendigung des Diktats weich wieder hoch.
* **60-FPS-Pegel- & Wellenform-Stream:** Sendet kompakte Pegel-/Wellenform-Pakete (ca. alle 33 ms) per Tauri-Event (`dictation://level`) an ein kleines `<canvas>` im rechten Diktat-Panel (theme-fähig: z. B. analoges VU-Meter im Steampunk-Theme, Oszilloskop im Sci-Fi-Theme).

---

## 2. Persistenter `whisper.cpp`-Sidecar & GPU-Paket-Empfehlung

Um die Haupt-Binary schlank und frei von C++/CMake-Build-Abhängigkeiten zu halten, wird `whisper.cpp` als externer Sidecar angebunden:

* **Primär-Modus (`whisper-server`):** Beim Aktivieren des Diktats startet Rust einmalig `whisper-server` auf einem freien lokalen Loopback-Port (`127.0.0.1`). Das Sprachmodell bleibt warm im RAM/VRAM (inkl. optionaler GPU-Beschleunigung via Vulkan/CUDA), sodass einzelne Sätze nach einer Sprechpause in der Regel in unter einer Sekunde im Editor erscheinen.
* **RAM-/VRAM-Schutz:** Beim Deaktivieren des Diktats oder nach konfigurierbarer Inaktivität (Standard: 5 Minuten) beendet Rust den Sidecar sauber und gibt den Speicher frei (koordiniert sich optional mit `text_core` aus Spec 019).
* **CLI-Fallback (`whisper-cli`):** Ist nur `whisper-cli` vorhanden, wechselt das Backend automatisch und transparent in den Einzelaufruf-Modus.
* **GPU-Erkennung & automatischer Paket-Vorschlag (Nachtrag):**
  * Nutzt die gemeinsame Hardware-Erkennung (`sm-core::hardware`, Spec 019), um im **SHA-256-Ressourcen-Downloader (Spec 011)** direkt die passende `whisper.cpp`-Variante und Modellgröße als **★ Empfohlen** hervorzuheben:
    * **NVIDIA + CUDA (≥ 4 GB VRAM):** `whisper-cuda` + `ggml-large-v3-turbo-q5_0.bin`
    * **AMD / Intel / GPU mit Vulkan:** `whisper-vulkan` + `ggml-medium.bin` bzw. `ggml-large-v3-turbo-q5_0.bin`
    * **Nur CPU / wenig VRAM:** `whisper-cpu` (AVX2) + `ggml-small.bin`
  * Ablage sauber unter `<data_dir>/bin/` (Binary) bzw. `<data_dir>/models/whisper/` (Modelle).

---

## 3. Projekt-Kontext-Prompt & Diktier-Kommandos

### 3.1 Automatischer `initial_prompt` (abschaltbar)
Vor jeder Transkription baut Rust (sofern aktiviert) einen kompakten Kontext-Prompt für `whisper.cpp` zusammen aus:
1. Begriffen aus der projektbezogenen `woerterbuch.txt` (Eigennamen, historische Fachbegriffe).
2. Titeln und `~`-Synonymen aus dem **TaxoLang-Notizkasten** (`<projekt>/taxo/`, Spec 012).
3. Den letzten 1–2 Sätzen direkt vor der aktuellen Cursorposition im Manuskript.

### 3.2 Gesprochene Satzzeichen & Prosa-Typst-Filter
Ein leichter, abschaltbarer Nachbearbeitungs-Filter in Rust übersetzt typische Diktier-Befehle sauber in Prosa-Typst:
* *„Neuer Absatz“* → `\n\n`, *„Neue Zeile“* → `\n`
* *„Komma“*, *„Punkt“*, *„Fragezeichen“*, *„Ausrufezeichen“*, *„Doppelpunkt“*, *„Gedankenstrich“* (`–`)
* *„Zitat auf“* / *„Zitat zu“* → verwendet automatisch den aktiven **Anführungszeichen-Stil aus Spec 015** (Sprache → Projekt → Override).

---

## 4. Offline-Transkription von Audio-Dateien (Interviews & Sprachmemos)

Im selben Diktat-Panel lassen sich fertige Audio-Dateien per Drag & Drop oder Dateiauswahl offline transkribieren:

* **Strikt lizenz- & patentfreie Formate:** Unterstützt ausschließlich **`.wav`**, **`.ogg`** (Vorbis/Opus), **`.flac`** und **`.mp3`** (reines Rust-Decoding via `symphonia` mit deaktivierten AAC/M4A-Features — **`.m4a`/AAC wird bewusst nicht unterstützt**).
* **Segmentierte Verarbeitung:** Rust dekodiert die Datei lokal zu 16 kHz Mono, transkribiert sie abschnittsweise mit Fortschrittsbalken und Abbruch-Button.
* **Ausgabe-Optionen:** Einfügen am Cursor oder als neues Projekt-Kapitel — wahlweise als reiner Fließtext oder mit optionalen Zeitstempeln als `#notiz[01:24]`-Markierungen.

---

## 5. UI & Bedienung (Rechte Werkbank)

* **Platzierung:** Kompakter Sub-Tab **Diktat** in der rechten Werkbank (sowie optionale schwebende Mini-Kapsel im Fokus-Modus `F8`).
* **Steuerung:**
  * Mikrofon-Auswahl, Modell-Auswahl, Sprache (`de`, `en`, `auto`), Push-to-Talk oder Dauer-Diktat mit Pausen-Erkennung.
  * Tastenkürzel (über Befehlspalette `Strg+P` & konfigurierbar): Start/Stopp Diktat.
  * Live-Pegelkurve (`<canvas>`), Status-Anzeige (*Bereit · Lauscht · Transkribiert…*) und Schalter für *Projekt-Kontext-Prompt* sowie *Diktier-Kommandos*.
  * Einfügen am Cursor erfolgt als sauberer CodeMirror-6-Undo-Schritt (`Strg+Z` macht den letzten diktierten Satz komplett rückgängig).

---

## 6. Akzeptanzkriterien (Definition of Done)

- [ ] **Rust-Audio & VAD:** Mikrofonaufnahme (16 kHz Mono), ~400 ms Pre-Roll-Ringpuffer, VAD + Pausen-Erkennung, 60-FPS-Pegelkurve und automatisches `audio-core`-Ambience-Ducking funktionieren stabil.
- [ ] **Whisper-Sidecar & GPU-Empfehlung:** `whisper-server` hält das Modell warm im RAM/VRAM, beendet sich nach Inaktivität/Stopp sauber und fällt bei Bedarf auf `whisper-cli` zurück; der Ressourcen-Downloader (Spec 011) empfiehlt anhand `sm-core::hardware` automatisch die passende Binary/Modellgröße.
- [ ] **Kontext & Kommandos:** `initial_prompt` speist sich aus `woerterbuch.txt`, TaxoLang und den letzten Sätzen; Diktier-Kommandos (inkl. Zitat-Stil aus Spec 015) lassen sich ein-/ausschalten.
- [ ] **Datei-Transkription:** `.wav`, `.ogg`, `.flac` und `.mp3` werden offline mit Fortschrittsbalken transkribiert; AAC/`.m4a` ist in `symphonia` explizit deaktiviert.
- [ ] **Editor-Integration:** Diktierter Text landet sauber am Cursor und lässt sich satzweise per `Strg+Z` rückgängig machen.