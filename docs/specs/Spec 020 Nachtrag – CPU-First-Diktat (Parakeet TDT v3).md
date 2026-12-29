## Nachtrag: CPU-First-Diktat (`parakeet-rs`), `SpeechEngine`-Trait & `audio-core`-Vorfilter

### Motivation
Beim Live-Einsprechen zählt der Schreibfluss — auch auf normalen Laptops ohne dedizierte GPU und ohne Halluzinations-Schleifen („Pf … Pf … Pf …“).
Standard-Engine für das Offline-Diktat und den Audio-Import in **v1.0** wird daher **NVIDIA Parakeet TDT 0.6B v3 (INT8 ONNX)** über das native Rust-Crate **`altunenes/parakeet-rs` (v0.5)** auf der CPU. Durch die Kapselung hinter einem gemeinsamen `SpeechEngine`-Trait bleibt die Architektur gleichzeitig sauber offen für ein optionales `whisper.cpp`-Backend als **Post-v1.0**-Erweiterung.

### Lizenz-Guardrail (Verbindlich)
- Das Hauptprojekt bleibt strikt **MIT-lizenziert**.
- Es dürfen **keine GPL-3.0-Bibliotheken oder -Modelle** (z. B. `tinyasr`) und **keine unlizenzierten Repositories** (z. B. `n0madic/parakeet-candle`) in den Cargo-Workspace eingebunden werden.
- **Zulässige Komponenten:**
  - **`altunenes/parakeet-rs` (v0.5):** Code `MIT`.
  - **Parakeet TDT 0.6B v3 (INT8 ONNX):** Modell `CC-BY-4.0`, ONNX Runtime (`ort`) `MIT` / `Apache-2.0`.
  - **Silero VAD** (Sprechpausen-Erkennung): `MIT`.
  - **`nnnoiseless`** (reines Rust-Entrauschen, optional für Fremdaufnahmen): `BSD-3-Clause`.
  - **`whisper.cpp`** (optionales Sekundär-Backend, Post-v1.0): `MIT` / `Apache-2.0`.

---

### 1. Architektur: Gemeinsames `SpeechEngine`-Trait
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
    fn transcribe_pcm(&self, pcm_16k_mono: &[f32], opts: &TranscribeOptions) -> Result<String, SpeechError>;
}
```

### 2. Konkrete Anbindung: `altunenes/parakeet-rs` (v0.5)
- **ONNX (INT8) statt `burn` (FP32) für v1.0:** Das optionale Pure-Rust-Backend (`burn`) lädt aktuell unquantisierte FP32-Gewichte (~2,4 GB RAM). Für flüssiges CPU-Diktat auf normalen Laptops wird verbindlich das **ONNX-Backend mit INT8-Modell (~640 MB)** genutzt.
- **Gemeinsame ONNX-Umgebung (Wichtig):** ONNX Runtime darf pro Prozess nur **einmal** initialisiert werden (`parakeet_rs::ort::init()`). Silero VAD und `ParakeetEngine` müssen sich diese eine initialisierte `ort`-Umgebung teilen, um Start-Abstürze zu vermeiden.
- **Hotwords (`TurboBias`) aus dem Projektkontext:** Vor dem Diktat (bzw. bei Projektwechsel) werden die Einträge aus `woerterbuch.txt` (Spec 009) sowie Titel und `~`-Synonyme der **TaxoLang-Zettel** (Spec 012) automatisch (abschaltbar) via `model.set_hotwords(&words, weight)` an `ParakeetTDT` übergeben. So sitzen seltene Orts- und Eigennamen (z. B. *Dessau-Roßlau*, *Wilhelm Müller*) direkt beim Sprechen.
- **Chunking & Streaming-Option:** `ParakeetTDT` verarbeitet VAD-geschnittene Satz-Chunks (sowie längere Audio-Dateien in Abschnitten unter 4 Minuten). Optional kann bei der Umsetzung geprüft werden, ob `ParakeetUnified` (`set_target_lang("de")`) für noch geringere Live-Latenz (560-ms-Streaming) ohne RAM-Mehrkosten infrage kommt.

### 3. Native Audio-Vorverarbeitung in `crates/audio-core` (`speech_prep`)
Die bewährte Sprach-Aufbereitung wird direkt nativ als eigenes Modul `speech_prep` in `crates/audio-core` umgesetzt (sauber getrennt vom Playback-Modul für Tippgeräusche & Ambience):

```rust
pub struct SpeechPrepConfig {
    pub highpass_hz: f32,      // Standard: 80.0 (Trittschall, Tischstöße, 50-Hz-Brummen)
    pub normalize_rms: bool,   // Standard: true (RMS-Zielpegel + sanfter Limiter gegen Übersteuerung)
    pub denoise: bool,         // Standard: false bei sauberem Live-Mikro, true beim Import von Fremdaufnahmen
}

pub fn preprocess_speech(pcm_16k_mono: &mut [f32], cfg: &SpeechPrepConfig);
```

- **Live-Diktat:** Resampling auf 16 kHz Mono + Hochpass (80 Hz) + sanfte RMS-Normalisierung laufen direkt vor Silero VAD mit nahezu null Latenz.
- **Audio-Datei-Import (`.wav`, `.ogg`, `.flac`, `.mp3` — ohne `.m4a`/AAC):** Im Import-Dialog gibt es eine zuschaltbare Checkbox **„Sprach-Optimierung (Entrauschen & Pegeln)“**, die zusätzlich `nnnoiseless` aktiviert, bevor die Datei in VAD-Chunks an Parakeet übergeben wird.

### 4. Live-Diktat-Pipeline (CPU-First)
1. **Aufnahme + Vorfilter + VAD:** Die laufende 16-kHz-Mono-Aufnahme durchläuft `audio_core::speech_prep` und wird von Silero VAD an natürlichen Sprechpausen geschnitten (Standard ~600 ms Stille; Sicherheits-Maximalchunk 25 s). Reine Stille und Atemgeräusche erreichen die Engine nicht.
2. **Schnelle CPU-Transkription:** Jeder abgeschlossene Satz-Chunk geht an `ParakeetEngine` (INT8 ONNX, inkl. aktiver Projekt-Hotwords). Latenz auf normaler CPU typischerweise < 0,5 s — inklusive Groß-/Kleinschreibung und Satzzeichen.
3. **Flüssiges Einfügen im Editor:** Der Text wird per Tauri-Event (`diktat:chunk`) direkt an der Cursorposition in CodeMirror eingefügt — gekapselt als **ein einzelner Undo-Schritt** pro Satz (`Strg+Z` macht den letzten Satz sauber rückgängig).
4. **Opt-in-Modellverwaltung:** Das Modell (~640 MB) und ggf. die ONNX-Runtime werden **nicht** mit der App ausgeliefert, sondern erst auf ausdrücklichen Klick über den SHA-256-geprüften **Ressourcen-Downloader (Spec 011)** nach `<data_dir>/models/speech/<engine>/` geladen.

### 5. Lokaler Post-Processor & Zusammenspiel mit `text_core`
- **Sofort-Filter (< 1 ms, immer lokal in Rust):**
  - **Wiederholungs-Schutz:** Verwirft offensichtliche Stör-Artefakte (z. B. > 4× dieselbe kurze Silbe hintereinander bei defektem Mikrofon oder Kontaktwackler).
  - **Eigennamen-Ersetzung (optional):** Liest bei Bedarf eine einfache Klartext-Tabelle `diktat_ersetzungen.toml` im Projektordner (z. B. `"Dessau Rosslau" = "Dessau-Roßlau"`).
- **Nachbearbeitung im Schreibfluss:** Alles Übrige fängt beim Korrekturlesen das vorhandene Lektorat (Spec 009 + TaxoLang aus Spec 012) ab — oder auf Knopfdruck die lokale KI (`text_core` / Qwen, Spec 019), die nach dem Entladen von Parakeet (`unload()`) den vollen Arbeitsspeicher für eine optionale Glättung (*„Diktat glätten“*) zur Verfügung hat.

### 6. Konfiguration (`settings.toml`)
```toml
[diktat]
engine = "parakeet"                  # Standard in v1.0: "parakeet" (CPU-First)
model = "parakeet-tdt-0.6b-v3-int8"
vad_silence_ms = 600
use_project_hotwords = true          # woerterbuch.txt + TaxoLang via TurboBias
hotword_weight = 1.0
import_denoise = true                # nnnoiseless-Vorfilter für importierte Fremdaufnahmen
auto_unload_secs = 300               # Entlädt Modell nach 5 Min. Inaktivität (RAM-Schutz für text_core)
```

### 7. Umsetzungs-Reihenfolge
- **v1.0 (Kernlieferung Spec 020):** `SpeechEngine`-Trait, `audio_core::speech_prep`, Mikrofon-Capture (16 kHz Mono), geteilte ONNX-Umgebung für Silero VAD + **`altunenes/parakeet-rs` (v0.5, INT8)** inkl. Projekt-Hotwords, Post-Processor, UI-Steuerung (Drawer/Shortcut + Datei-Import).
- **Post-v1.0 (Optional):** **`whisper.cpp`** als zweite Implementierung desselben Traits sowie ggf. Sprechererkennung (`MultitalkerTDT`) für Mehrpersonen-Interviews.