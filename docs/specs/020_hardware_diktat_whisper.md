# Spec 020: Hardware-Erkennung & CPU-First-Offline-Diktat (Parakeet TDT v3 & `SpeechEngine`)

**Status:** Abgeschlossen  
**Baut auf:** Spec 004 (`audio-core` / `cpal`), Spec 010 (SHA-256-Ressourcen-Downloader), Spec 011 (`ProjectVocabulary`), Spec 012 (Anführungszeichen-Kaskade), Spec 014 (TaxoLang-Notizkasten)  
**Ziel:** Gemeinsame offline Hardware-/GPU-Erkennung (`crates/sm-core/src/hardware.rs`) für Ressourcen-Downloader (Spec 010) und `text_core` (Spec 021), plus schnelles, zu 100 % offline und **CPU-first** laufendes Diktat für **v1.0** über **NVIDIA Parakeet TDT 0.6B v3 (INT8 ONNX)** (`altunenes/parakeet-rs` v0.5) hinter einem engine-agnostischen **`SpeechEngine`**-Trait — mit nativer Rust-Mikrofonaufnahme, `audio-core::speech_prep`, Pre-Roll-Ringpuffer, Silero VAD, 60-FPS-Pegelkurve, automatischem Ambience-Ducking, TurboBias-Hotwords aus dem Projektkontext sowie lizenzsauberer Audio-Datei-Transkription. **`whisper.cpp`** bleibt als optionales Sekundär-Backend für **Post-v1.0** sauber vorgesehen.

---

## Lizenz-Guardrail (Verbindlich)
* Das Hauptprojekt bleibt strikt **MIT-lizenziert**.
* Es dürfen **keine GPL-3.0-Bibliotheken oder -Modelle** (z. B. `tinyasr`) und **keine unlizenzierten Repositories** (z. B. `n0madic/parakeet-candle`) in den Cargo-Workspace eingebunden werden.
* **Zulässige Komponenten:**
  * **`altunenes/parakeet-rs` (v0.5):** Code `MIT`.
  * **Parakeet TDT 0.6B v3 (INT8 ONNX):** Modell `CC-BY-4.0`, ONNX Runtime (`ort`) `MIT` / `Apache-2.0`.
  * **Silero VAD** (Sprechpausen-Erkennung): `MIT`.
  * **`nnnoiseless`** (reines Rust-Entrauschen, optional für Fremdaufnahmen): `BSD-3-Clause`.
  * **`whisper.cpp`** (optionales Sekundär-Backend, Post-v1.0): `MIT` / `Apache-2.0`.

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
* **Für das Offline-Diktat (v1.0):**
  * Markiert standardmäßig **`parakeet-tdt-0.6b-v3-int8`** (~640 MB) + die passende **ONNX Runtime (`ort`)** für CPU als **✓ Hardwarekompatibel** — auch auf normalen Laptops ohne dedizierte GPU und ohne Halluzinations-Schleifen („Pf … Pf … Pf …“).
  * Zeigt bei fehlendem **AVX2** einen klaren Hinweis auf ggf. höhere CPU-Latenz.
* **Für `text_core` (Spec 021):**
  * Empfiehlt passend zu GPU/VRAM/RAM das optimale Backend (`CUDA` / `Vulkan` / `CPU`) sowie eine realistische Modellgröße & Quantisierung.
  * Aktiviert bei **≤ 8 GB VRAM** bzw. knappem RAM automatisch als Standard den gemeinsamen RAM-/VRAM-Koordinator (gegenseitiges Entladen zwischen `SpeechEngine::unload()` und `text_core`).

---

## 2. Architektur: `crates/sm-speech` & `SpeechEngine`-Trait
Die Spracherkennung liegt in einem eigenen, entkoppelten Crate **`crates/sm-speech`** (analog `crates/sm-ai` / `crates/sm-cooklang`), sodass `crates/sm-core` vollständig frei von `ort`/ONNX-Abhängigkeiten bleibt.

Mikrofonaufnahme (inkl. sauberem Resampling & Channel-Mapping auf **16 kHz Mono `f32` PCM**), Audio-Vorverarbeitung, VAD-Chunking, Modell-Download und das Einfügen am Editor-Cursor sind komplett **engine-agnostisch** und werden nur einmal implementiert.

```rust
pub struct TranscribeOptions {
    pub language: String,               // z. B. "de"
    pub hotwords: Vec<String>,          // für Parakeet TurboBias (Eigennamen/Fachbegriffe)
    pub hotword_weight: f32,            // Standard: 1.0
    pub initial_prompt: Option<String>, // für optionales Whisper-Backend (Post-v1.0)
}

pub trait SpeechEngine: Send + Sync {
    fn id(&self) -> &'static str;               // "parakeet" | "whisper"
    fn supports_hotwords(&self) -> bool;        // true bei parakeet-rs
    fn supports_initial_prompt(&self) -> bool;  // false bei Parakeet, true bei Whisper
    fn is_loaded(&self) -> bool;
    fn load(&mut self, model_dir: &Path) -> Result<(), SpeechError>;
    fn unload(&mut self);                       // gibt RAM frei (Koexistenz mit text_core)
    fn transcribe_pcm(&mut self, pcm_16k_mono: &[f32], opts: &TranscribeOptions) -> Result<String, SpeechError>;
}
```

> **Hinweis zu `&mut self`:** In `ort` v2 / `parakeet-rs` benötigen Inferenzaufrufe häufig veränderlichen Zugriff auf interne Session-/Decoder-States. Da die Transkription ohnehin seriell in einem dedizierten Worker-Thread läuft, vermeidet `&mut self` im Trait unnötiges `Mutex`-Wrapping in jeder Engine-Implementierung.

### 2.1 Konkrete Anbindung: `altunenes/parakeet-rs` (v0.5)
* **ONNX (INT8) statt `burn` (FP32) für v1.0:** Das optionale Pure-Rust-Backend (`burn`) lädt aktuell unquantisierte FP32-Gewichte (~2,4 GB RAM). Für flüssiges CPU-Diktat auf normalen Laptops wird verbindlich das **ONNX-Backend mit INT8-Modell (~640 MB)** genutzt.
* **Windows-DLL-Strategie (`ort` mit `load-dynamic`):** Die ONNX Runtime (`onnxruntime.dll`) wird **nicht** statisch eingelinkt, sondern opt-in über den SHA-256-Downloader (Spec 010) nach `<data_dir>/bin/` geladen und beim Start per explizitem Pfad (`ORT_DYLIB_PATH` / `ort::init_from(...)`) initialisiert. So bleibt die App-Binary schlank und Kollisionen mit der veralteten System-DLL (`C:\Windows\System32\onnxruntime.dll`) werden sicher ausgeschlossen.
* **Einmalige gemeinsame ONNX-Umgebung (wichtig):** ONNX Runtime darf pro Prozess nur **einmal** initialisiert werden (`parakeet_rs::ort::init()`). Silero VAD und `ParakeetEngine` müssen sich diese eine initialisierte `ort`-Umgebung teilen, um Start-Abstürze zu vermeiden.
* **Hotwords (`TurboBias`) aus `ProjectVocabulary` (Spec 011 + Spec 014):** Vor dem Diktat (bzw. bei Projektwechsel) werden die Einträge aus `woerterbuch.txt` (Spec 011) sowie Titel und `~`-Synonyme aus dem **TaxoLang-Notizkasten** (`<projekt>/taxo/`, Spec 014) automatisch (abschaltbar) via `model.set_hotwords(&words, weight)` an `ParakeetTDT` übergeben. So sitzen seltene Orts- und Eigennamen (z. B. *Dessau-Roßlau*, *Wilhelm Müller*) direkt beim Sprechen.
* **Chunking & Streaming-Option:** `ParakeetTDT` verarbeitet VAD-geschnittene Satz-Chunks (sowie längere Audio-Dateien in Abschnitten unter 4 Minuten). Optional kann bei der Umsetzung geprüft werden, ob `ParakeetUnified` (`set_target_lang("de")`) für noch geringere Live-Latenz (560-ms-Streaming) ohne RAM-Mehrkosten infrage kommt.
* **Opt-in-Ablage:** Modell und ONNX-Runtime werden **nicht** mit der App ausgeliefert, sondern erst auf ausdrücklichen Klick über den SHA-256-geprüften Ressourcen-Downloader (Spec 010) nach `<data_dir>/models/speech/<engine>/` bzw. `<data_dir>/bin/` geladen.
* **RAM-Schutz:** Bei Deaktivierung des Diktats oder nach konfigurierbarer Inaktivität (`auto_unload_secs`, Standard: 300 s) ruft der Koordinator `SpeechEngine::unload()` auf und gibt den Arbeitsspeicher für `text_core` (Spec 021) frei.

---

## 3. Native Audio-Aufnahme, `crates/audio-core` (`speech_prep`) & Silero VAD
Die gesamte Mikrofon- und Signalverarbeitung läuft direkt in einem dedizierten Rust-Hintergrund-Thread (kein Python, kein WebRTC-Browser-Umweg):

### 3.1 Sprach-Vorverarbeitung (`crates/audio-core/src/speech_prep.rs`)
Die Sprach-Aufbereitung wird nativ als eigenes Modul `speech_prep` in `crates/audio-core` umgesetzt (sauber getrennt vom Playback-Modul für Tippgeräusche & Ambience):

```rust
pub struct SpeechPrepConfig {
    pub highpass_hz: f32,      // Standard: 80.0 (Trittschall, Tischstöße, 50-Hz-Brummen)
    pub normalize_rms: bool,   // Standard: true (RMS-Zielpegel + sanfter Limiter gegen Übersteuerung)
    pub denoise: bool,         // Standard: false bei sauberem Live-Mikro, true beim Import von Fremdaufnahmen
}

pub fn preprocess_speech(pcm_16k_mono: &mut [f32], cfg: &SpeechPrepConfig);
```

* **Verbindliche Sample-Rate-Reihenfolge für `nnnoiseless`:** Das optionale Entrauschen über `nnnoiseless` (RNNoise-Port, `BSD-3-Clause`) erwartet strikt **48 kHz** und Frames von exakt **480 Samples (10 ms)**. Bei aktiviertem Entrauschen (`denoise = true`, insb. beim Import von Fremdaufnahmen) muss die Pipeline daher in dieser Reihenfolge laufen:
  1. Dekodierung → Resampling auf **48 kHz Mono**,
  2. **`nnnoiseless`** in 480-Sample-Frames (inkl. Restpuffer-Behandlung),
  3. Downsampling auf **16 kHz Mono**,
  4. Hochpass (**80 Hz**) & sanfte RMS-Normalisierung (`preprocess_speech` mit `denoise = false`),
  5. Silero VAD → `SpeechEngine`.
* **Live-Diktat (Standard `denoise = false`):** `cpal`/WASAPI → Resampling auf **16 kHz Mono `f32`** → Hochpass (80 Hz) & sanfte RMS-Normalisierung → Pre-Roll-Ringpuffer & Silero VAD (nahezu null Latenz).

### 3.2 Aufnahme, Pre-Roll, Silero VAD, Ducking & Pegelkurve
* **Pre-Roll-Ringpuffer (~400 ms):** Hält fortlaufend die letzten ~400 ms Audio im RAM bereit. Sobald Sprache erkannt wird, wird dieser Vorlauf automatisch vorangestellt, damit keine Anfangssilben abgeschnitten werden.
* **Silero VAD (`MIT`) + Pausen-Erkennung:** Schneidet die laufende Aufnahme an natürlichen Sprechpausen (Standard: `600 ms` Stille; Sicherheits-Maximalchunk: `25 s`), sodass reine Stille und Atemgeräusche die Engine nicht erreichen. Ergänzt um eine sichtbare, feinjustierbare Empfindlichkeits-Schwelle und optional einen 1-Klick-Button zur kurzen Grundrauschen-Kalibrierung.
* **Automatisches Ambience-Ducking (`audio-core`):** Sobald das Mikrofon scharf geschaltet wird, blendet das Backend laufende `audio-core`-Kulissen (Regen, Kamin, Meeresrauschen, Nachtzug, Wind) sanft aus und fährt sie nach Beendigung des Diktats weich wieder hoch.
* **60-FPS-Pegel- & Wellenform-Stream:** Sendet kompakte Pegel-/Wellenform-Pakete (ca. alle 33 ms) per Tauri-Event (`dictation://level`) an ein kleines `<canvas>` im rechten Diktat-Panel (theme-fähig: z. B. analoges VU-Meter im Steampunk-Theme, Oszilloskop im Sci-Fi-Theme).

### 3.3 Live-Diktat-Pipeline (CPU-First)
1. **Aufnahme + Vorfilter + VAD:** Die laufende 16-kHz-Mono-Aufnahme durchläuft `audio_core::speech_prep`, den ~400-ms-Pre-Roll-Ringpuffer und Silero VAD.
2. **Schnelle CPU-Transkription:** Jeder abgeschlossene Satz-Chunk geht an `ParakeetEngine` (INT8 ONNX, inkl. aktiver Projekt-Hotwords). Latenz auf normaler CPU typischerweise < 0,5 s — inklusive Groß-/Kleinschreibung und Satzzeichen.
3. **Flüssiges Einfügen im Editor:** Der Text wird per Tauri-Event (`dictation://chunk`) direkt an der Cursorposition in CodeMirror 6 eingefügt — gekapselt als **ein einzelner Undo-Schritt** pro Satz (`Strg+Z` macht den letzten Satz sauber rückgängig).

---

## 4. Lokaler Post-Processor & Diktier-Kommandos
* **Sofort-Filter (< 1 ms, immer lokal in Rust):**
  * **Wiederholungs-Schutz:** Verwirft offensichtliche Stör-Artefakte (z. B. > 4× dieselbe kurze Silbe hintereinander bei defektem Mikrofon oder Kontaktwackler).
  * **Eigennamen-Ersetzung (optional):** Liest bei Bedarf eine einfache Klartext-Tabelle `diktat_ersetzungen.toml` im Projektordner (z. B. `"Dessau Rosslau" = "Dessau-Roßlau"`).
* **Optionale Diktier-Kommandos (abschaltbar):**
  * Parakeet TDT v3 liefert bereits gute Groß-/Kleinschreibung und reguläre Satzzeichen. Der abschaltbare Prosa-Typst-Filter übersetzt daher primär **Struktur- und Zitatbefehle** sowie optional explizite Sonderzeichen:
    * *„Neuer Absatz“* → `\n\n`, *„Neue Zeile“* → `\n`
    * *„Zitat auf“* / *„Zitat zu“* → verwendet automatisch den aktiven **Anführungszeichen-Stil aus Spec 012** (Sprache → Projekt → Override)
    * *„Gedankenstrich“* → `–` (sowie optional explizit gesprochene Satzzeichen wie *„Doppelpunkt“* / *„Fragezeichen“*)
* **Zusammenspiel mit Lektorat & `text_core`:** Alles Übrige fängt beim Korrekturlesen das vorhandene Lektorat (Spec 011 + TaxoLang aus Spec 014) ab — oder auf Knopfdruck die lokale KI (`text_core`, **Spec 021**), die nach dem Entladen von Parakeet (`unload()`) den vollen Arbeitsspeicher für eine optionale Glättung (*„Diktat glätten“*) zur Verfügung hat.

---

## 5. Offline-Transkription von Audio-Dateien (Interviews & Sprachmemos)
Im selben Diktat-Panel lassen sich fertige Audio-Dateien per Drag & Drop oder Dateiauswahl offline transkribieren:

* **Strikt lizenz- & patentfreie Formate:** Unterstützt ausschließlich **`.wav`**, **`.ogg`** (Vorbis/Opus), **`.flac`** und **`.mp3`** (reines Rust-Decoding via `symphonia` mit deaktivierten AAC/M4A-Features — **`.m4a`/AAC wird bewusst nicht unterstützt**).
* **Sprach-Optimierung (optional):** Zuschaltbare Checkbox **„Sprach-Optimierung (Entrauschen & Pegeln)“**, die vor dem Downsampling auf 16 kHz die 48-kHz-`nnnoiseless`-Pipeline aus Abschnitt 3.1 aktiviert.
* **Segmentierte Verarbeitung:** Transkribiert die Datei in VAD-Chunks / Abschnitten unter 4 Minuten mit Fortschrittsbalken und Abbruch-Button.
* **Ausgabe-Optionen:** Einfügen am Cursor oder als neues Projekt-Kapitel — wahlweise als reiner Fließtext oder mit optionalen Zeitstempeln als `#notiz[01:24]`-Markierungen.

---

## 6. Konfiguration (`settings.toml`) & UI (Rechte Werkbank)

### 6.1 Konfiguration
```toml
[diktat]
engine = "parakeet"                  # Standard in v1.0: "parakeet" (CPU-First)
model = "parakeet-tdt-0.6b-v3-int8"
vad_silence_ms = 600
use_project_hotwords = true          # woerterbuch.txt + TaxoLang via TurboBias
hotword_weight = 1.0
import_denoise = true                # nnnoiseless-Vorfilter (48 kHz) für importierte Fremdaufnahmen
auto_unload_secs = 300               # Entlädt Modell nach 5 Min. Inaktivität (RAM-Schutz für text_core)
```

### 6.2 Bedienung
* **Platzierung:** Kompakter Sub-Tab **Diktat** in der rechten Werkbank (sowie optionale schwebende Mini-Kapsel im Fokus-Modus `F8`).
* **Steuerung:**
  * Mikrofon-Auswahl, Modell-Auswahl, Sprache (`de`, `en`, `auto`), Push-to-Talk oder Dauer-Diktat mit Silero-VAD-Pausen-Erkennung.
  * Tastenkürzel (über Befehlspalette `Strg+P` & konfigurierbar): Start/Stopp Diktat.
  * Live-Pegelkurve (`<canvas>` via `dictation://level`), Status-Anzeige (*Bereit · Lauscht · Transkribiert…*) und Schalter für *Projekt-Hotwords (TurboBias)* sowie *Diktier-Kommandos*.
  * Einfügen am Cursor erfolgt via `dictation://chunk` als sauberer CodeMirror-6-Undo-Schritt (`Strg+Z` macht den letzten diktierten Satz komplett rückgängig).

---

## 7. Post-v1.0-Erweiterungen (Optional)
* **`whisper.cpp` als zweites `SpeechEngine`-Backend:** Einbindung über `whisper-server` (Loopback `127.0.0.1`, optional Vulkan/CUDA) bzw. `whisper-cli`-Fallback als zweite Implementierung desselben Traits (`supports_initial_prompt() == true`). Ablage unter `<data_dir>/bin/` und `<data_dir>/models/speech/whisper/`.
* **Sprechererkennung (`MultitalkerTDT`):** Optionale Diarisierung für Mehrpersonen-Interviews.

---

## Akzeptanzkriterien (Definition of Done)
- [x] **Lizenz-Guardrail:** Keine GPL-3.0-Bibliotheken/-Modelle (z. B. `tinyasr`) und keine unlizenzierten Repos im Workspace; nur zulässige MIT/Apache-2.0/BSD-3-Clause/CC-BY-4.0-Komponenten.
- [x] **Hardware-Erkennung:** `sm-core::hardware` erkennt GPU, VRAM, CUDA/Vulkan, RAM und AVX2 und markiert im Ressourcen-Downloader (Spec 010) für Diktat v1.0 `parakeet-tdt-0.6b-v3-int8` + ONNX Runtime (CPU) sowie passende `text_core`-Pakete als **✓ Hardwarekompatibel**.
- [x] **`sm-speech` & `ParakeetEngine`:** Engine-agnostisches `SpeechEngine`-Trait (mit `&mut self` auf `transcribe_pcm`), `crates/sm-speech` frei von `sm-core`-ONNX-Kopplung, `ort` mit `load-dynamic` (`<data_dir>/bin/onnxruntime.dll`), einmalige gemeinsame `ort`-Umgebung für Silero VAD + `ParakeetTDT` (INT8 ONNX) sowie `TurboBias`-Hotwords aus `ProjectVocabulary` (Spec 011 + Spec 014).
- [x] **Audio-Pipeline & VAD:** `audio-core::speech_prep` (80-Hz-Hochpass, RMS-Normalisierung; optionales `nnnoiseless` strikt bei **48 kHz / 480-Sample-Frames** vor Downsampling auf 16 kHz), ~400 ms Pre-Roll-Ringpuffer, Silero VAD (~600 ms Stille, 25 s Max-Chunk), 60-FPS-Pegelkurve (`dictation://level`) und automatisches `audio-core`-Ambience-Ducking laufen stabil.
- [x] **Post-Processor & Kommandos:** Wiederholungs-Schutz (< 1 ms), optionale `diktat_ersetzungen.toml` im Projektordner und abschaltbare Diktier-Kommandos (inkl. Zitat-Stil aus Spec 012) funktionieren zuverlässig.
- [x] **Datei-Transkription:** `.wav`, `.ogg`, `.flac` und `.mp3` werden offline mit Fortschrittsbalken und optionaler 48-kHz-Sprach-Optimierung transkribiert; AAC/`.m4a` ist in `symphonia` explizit deaktiviert.
- [x] **RAM-Schutz & Editor-Integration:** `auto_unload_secs` und Koordination mit `text_core` (Spec 021) geben den Speicher sauber frei; diktierter Text landet per `dictation://chunk` am Cursor und lässt sich satzweise per `Strg+Z` rückgängig machen.
