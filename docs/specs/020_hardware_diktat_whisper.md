# Spec 020: Hardware-/GPU-Erkennung & Offline-Diktat (`whisper.cpp`)

**Status:** Bereit zur Umsetzung  
**Baut auf:** Spec 004 (`audio-core` / `cpal`), Spec 010 (SHA-256-Ressourcen-Downloader), Spec 011 (`ProjectVocabulary`), Spec 012 (Anführungszeichen-Kaskade), Spec 014 (TaxoLang-Notizkasten)  
**Ziel:** Gemeinsame offline Hardware-/GPU-Erkennung für `whisper.cpp` **und** `text_core` (Spec 021) vorweg, plus schnelles, zu 100 % offline laufendes Diktat über `whisper.cpp` (Sidecar) mit nativer Rust-Mikrofonaufnahme, Pre-Roll-Ringpuffer, echtem Sprachdetektor (VAD), 60-FPS-Pegelkurve, automatischem Ambience-Ducking, Projekt-Kontext-Prompt sowie lizenzsauberer Audio-Datei-Transkription.

---

## 1. Gemeinsame Hardware- & GPU-Erkennung (`crates/sm-core/src/hardware.rs`)
Sowohl das Offline-Diktat (diese Spec) als auch `text_core` (**Spec 021**) greifen auf eine zentrale, offline laufende Hardware-Prüfung in `sm-core` zurück (Windows: DXGI via `windows`-Crate + Prüfung auf `nvcuda.dll` + `sysinfo` für RAM/CPU/AVX2):

```rust
pub struct HardwareProfile {
    pub gpu_name: Option<String>,
    pub gpu_vendor: GpuVendor, // Nvidia | Amd | Intel | Unknown
    pub vram_mb: u64,
    pub has_cuda: bool,
    pub has_vulkan: bool,
    pub ram_mb: u64,
    pub has_avx2: bool,
}
```

### 1.1 Automatische Empfehlungen im Ressourcen-Downloader (Spec 010)
* **Für `whisper.cpp`:**
  * **NVIDIA mit CUDA (≥ 4 GB VRAM):** Markiert `whisper-cuda` + `ggml-large-v3-turbo-q5_0.bin` als **★ Empfohlen**.
  * **AMD / Intel / GPU mit Vulkan:** Empfiehlt `whisper-vulkan` + `ggml-medium.bin` bzw. `ggml-large-v3-turbo-q5_0.bin`.
  * **Nur CPU / wenig VRAM:** Empfiehlt `whisper-cpu` (AVX2) + `ggml-small.bin`.
* **Für `text_core` (Spec 021):**
  * Empfiehlt passend zu GPU/VRAM/RAM das optimale Backend (`CUDA` / `Vulkan` / `CPU`) sowie eine realistische Modellgröße & Quantisierung.
  * Aktiviert bei **≤ 8 GB VRAM** automatisch als Standard den gemeinsamen RAM-/VRAM-Koordinator (gegenseitiges Entladen zwischen `whisper-server` und `text_core`).

---

## 2. Native Rust-Audio-Aufnahme & Sprachdetektor (`crates/sm-core/src/dictation.rs`)
Die gesamte Mikrofon- und Signalverarbeitung läuft direkt in einem dedizierten Rust-Hintergrund-Thread (kein Python, kein WebRTC-Browser-Umweg):

* **Native Aufnahme (`cpal` / WASAPI):** Greift direkt auf das gewählte System-Mikrofon zu und führt ein sauberes Live-Resampling auf **16 kHz Mono (PCM f32/i16)** durch (das native Eingabeformat von `whisper.cpp`).
* **Pre-Roll-Ringpuffer (~400 ms):** Hält fortlaufend die letzten ~400 ms Audio im RAM bereit. Sobald Sprache erkannt wird, wird dieser Vorlauf automatisch vorangestellt, damit keine Anfangssilben abgeschnitten werden.
* **Echter Sprachdetektor (VAD) + Pausen-Erkennung:**
  * Kombiniert ein leichtgewichtiges, reines Rust-VAD-Modul (z. B. `earshot` / WebRTC-VAD) mit einer sichtbaren, vom Nutzer feinjustierbaren **Lautstärke-Schwelle** und **Pausen-Dauer** (Standard z. B. `900 ms`).
  * Unterscheidet zuverlässig menschliche Sprache von Tastaturklicken oder Raumgeräuschen; optionaler 1-Klick-Button zur kurzen Grundrauschen-Kalibrierung.
* **Automatisches Ambience-Ducking (`audio-core`):** Sobald das Mikrofon scharf geschaltet wird, blendet das Backend laufende `audio-core`-Kulissen (Regen, Kamin, Meeresrauschen, Nachtzug, Wind) sanft aus und fährt sie nach Beendigung des Diktats weich wieder hoch.
* **60-FPS-Pegel- & Wellenform-Stream:** Sendet kompakte Pegel-/Wellenform-Pakete (ca. alle 33 ms) per Tauri-Event (`dictation://level`) an ein kleines `<canvas>` im rechten Diktat-Panel (theme-fähig: z. B. analoges VU-Meter im Steampunk-Theme, Oszilloskop im Sci-Fi-Theme).

---

## 3. Persistenter `whisper.cpp`-Sidecar
Um die Haupt-Binary schlank und frei von C++/CMake-Build-Abhängigkeiten zu halten, wird `whisper.cpp` als externer Sidecar angebunden:

* **Primär-Modus (`whisper-server`):** Beim Aktivieren des Diktats startet Rust einmalig `whisper-server` auf einem freien lokalen Loopback-Port (`127.0.0.1`). Das Sprachmodell bleibt warm im RAM/VRAM (inkl. optionaler GPU-Beschleunigung via Vulkan/CUDA), sodass einzelne Sätze nach einer Sprechpause in der Regel in unter einer Sekunde im Editor erscheinen.
* **RAM-/VRAM-Schutz:** Beim Deaktivieren des Diktats oder nach konfigurierbarer Inaktivität (Standard: 5 Minuten) beendet Rust den Sidecar sauber und gibt den Speicher frei (koordiniert sich über Abschnitt 1.1 mit `text_core` aus Spec 021).
* **CLI-Fallback (`whisper-cli`):** Ist nur `whisper-cli` vorhanden, wechselt das Backend automatisch und transparent in den Einzelaufruf-Modus.
* **Ablage:** `<data_dir>/bin/` (Binary) bzw. `<data_dir>/models/whisper/` (Modelle).

---

## 4. Projekt-Kontext-Prompt & Diktier-Kommandos

### 4.1 Automatischer `initial_prompt` (abschaltbar)
Vor jeder Transkription baut Rust (sofern aktiviert) einen kompakten Kontext-Prompt für `whisper.cpp` zusammen aus:
1. **`ProjectVocabulary` (Spec 011 + Spec 014):** Projektbezogene `woerterbuch.txt` sowie Titel und `~`-Synonyme aus dem TaxoLang-Notizkasten (`<projekt>/taxo/`).
2. Den letzten 1–2 Sätzen direkt vor der aktuellen Cursorposition im Manuskript.

### 4.2 Gesprochene Satzzeichen & Prosa-Typst-Filter
Ein leichter, abschaltbarer Nachbearbeitungs-Filter in Rust übersetzt typische Diktier-Befehle sauber in Prosa-Typst:
* *„Neuer Absatz“* → `\n\n`, *„Neue Zeile“* → `\n`
* *„Komma“*, *„Punkt“*, *„Fragezeichen“*, *„Ausrufezeichen“*, *„Doppelpunkt“*, *„Gedankenstrich“* (`–`)
* *„Zitat auf“* / *„Zitat zu“* → verwendet automatisch den aktiven **Anführungszeichen-Stil aus Spec 012** (Sprache → Projekt → Override).

---

## 5. Offline-Transkription von Audio-Dateien (Interviews & Sprachmemos)
Im selben Diktat-Panel lassen sich fertige Audio-Dateien per Drag & Drop oder Dateiauswahl offline transkribieren:

* **Strikt lizenz- & patentfreie Formate:** Unterstützt ausschließlich **`.wav`**, **`.ogg`** (Vorbis/Opus), **`.flac`** und **`.mp3`** (reines Rust-Decoding via `symphonia` mit deaktivierten AAC/M4A-Features — **`.m4a`/AAC wird bewusst nicht unterstützt**).
* **Segmentierte Verarbeitung:** Rust dekodiert die Datei lokal zu 16 kHz Mono, transkribiert sie abschnittsweise mit Fortschrittsbalken und Abbruch-Button.
* **Ausgabe-Optionen:** Einfügen am Cursor oder als neues Projekt-Kapitel — wahlweise als reiner Fließtext oder mit optionalen Zeitstempeln als `#notiz[01:24]`-Markierungen.

---

## 6. UI & Bedienung (Rechte Werkbank)
* **Platzierung:** Kompakter Sub-Tab **Diktat** in der rechten Werkbank (sowie optionale schwebende Mini-Kapsel im Fokus-Modus `F8`).
* **Steuerung:**
  * Mikrofon-Auswahl, Modell-Auswahl, Sprache (`de`, `en`, `auto`), Push-to-Talk oder Dauer-Diktat mit Pausen-Erkennung.
  * Tastenkürzel (über Befehlspalette `Strg+P` & konfigurierbar): Start/Stopp Diktat.
  * Live-Pegelkurve (`<canvas>`), Status-Anzeige (*Bereit · Lauscht · Transkribiert…*) und Schalter für *Projekt-Kontext-Prompt* sowie *Diktier-Kommandos*.
  * Einfügen am Cursor erfolgt als sauberer CodeMirror-6-Undo-Schritt (`Strg+Z` macht den letzten diktierten Satz komplett rückgängig).

---

## Akzeptanzkriterien (Definition of Done)
- [ ] **Hardware-Erkennung:** `sm-core::hardware` erkennt GPU, VRAM, CUDA/Vulkan, RAM und AVX2 und markiert im Ressourcen-Downloader (Spec 010) passende `whisper.cpp`- und `text_core`-Pakete als **★ Empfohlen**.
- [ ] **Rust-Audio & VAD:** Mikrofonaufnahme (16 kHz Mono), ~400 ms Pre-Roll-Ringpuffer, VAD + Pausen-Erkennung, 60-FPS-Pegelkurve und automatisches `audio-core`-Ambience-Ducking funktionieren stabil.
- [ ] **Whisper-Sidecar:** `whisper-server` hält das Modell warm im RAM/VRAM, beendet sich nach Inaktivität/Stopp sauber und fällt bei Bedarf auf `whisper-cli` zurück.
- [ ] **Kontext & Kommandos:** `initial_prompt` speist sich aus `ProjectVocabulary` und den letzten Sätzen; Diktier-Kommandos (inkl. Zitat-Stil aus Spec 012) lassen sich ein-/ausschalten.
- [ ] **Datei-Transkription:** `.wav`, `.ogg`, `.flac` und `.mp3` werden offline mit Fortschrittsbalken transkribiert; AAC/`.m4a` ist in `symphonia` explizit deaktiviert.
- [ ] **Editor-Integration:** Diktierter Text landet sauber am Cursor und lässt sich satzweise per `Strg+Z` rückgängig machen.
