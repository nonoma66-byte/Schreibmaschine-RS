## Nachtrag: CPU-First-Diktat (Parakeet TDT v3), `SpeechEngine`-Trait & `audio-core`-Vorfilter

### Motivation
Beim Live-Einsprechen zählt der Schreibfluss — auch auf normalen Laptops ohne dedizierte GPU und ohne Halluzinations-Schleifen („Pf … Pf … Pf …“).
Standard-Engine für das Offline-Diktat und den Audio-Import in **v1.0** wird daher **NVIDIA Parakeet TDT 0.6B v3 (INT8 ONNX)** auf der CPU. Durch die Kapselung hinter einem gemeinsamen `SpeechEngine`-Trait bleibt die Architektur gleichzeitig sauber offen für ein optionales `whisper.cpp`-Backend (als **Post-v1.0**-Erweiterung, z. B. für GPU-Nutzer oder `initial_prompt`-Nutzung).

### Lizenz-Guardrail (Verbindlich)
- Das Hauptprojekt bleibt strikt **MIT-lizenziert**.
- Es dürfen **keine GPL-3.0-Bibliotheken oder -Modelle** (z. B. `tinyasr`) direkt in den Cargo-Workspace einkompiliert werden.
- **Zulässige Komponenten:**
  - **Parakeet TDT 0.6B v3 (INT8 ONNX):** Modell `CC-BY-4.0`, Runtime (`ort` / `parakeet-rs` / `sherpa-onnx`) `MIT` / `Apache-2.0`.
  - **Silero VAD** (Sprechpausen-Erkennung): `MIT`.
  - **`nnnoiseless`** (reines Rust-Entrauschen, optional für Fremdaufnahmen): `BSD-3-Clause`.
  - **`whisper.cpp`** (optionales Sekundär-Backend, Post-v1.0): `MIT` / `Apache-2.0`.

---

### 1. Architektur: Gemeinsames `SpeechEngine`-Trait
Mikrofonaufnahme (16 kHz Mono PCM), Audio-Vorverarbeitung, VAD-Chunking, Modell-Download und das Einfügen am Editor-Cursor sind komplett **engine-agnostisch** und werden nur einmal implementiert.

```rust
pub struct TranscribeOptions {
    pub language: String,               // z. B. "de"
    pub initial_prompt: Option<String>, // wird nur genutzt, wenn Engine es unterstützt
}

pub trait SpeechEngine: Send + Sync {
    fn id(&self) -> &'static str;               // "parakeet" | "whisper"
    fn supports_initial_prompt(&self) -> bool;  // false bei Parakeet, true bei Whisper
    fn is_loaded(&self) -> bool;
    fn load(&mut self, model_dir: &Path) -> Result<(), SpeechError>;
    fn unload(&mut self);                       // gibt RAM frei (Koexistenz mit text_core)
    fn transcribe_pcm(&self, pcm_16k_mono: &[f32], opts: &TranscribeOptions) -> Result<String, SpeechError>;
}
```

### 2. Native Audio-Vorverarbeitung in `crates/audio-core` (`speech_prep`)
Statt einer externen Filter-Pipeline wird die bewährte Sprach-Aufbereitung direkt nativ als eigenes Modul `speech_prep` in `crates/audio-core` umgesetzt (sauber getrennt vom Playback-Modul für Tippgeräusche & Ambience):

```rust
pub struct SpeechPrepConfig {
    pub highpass_hz: f32,      // Standard: 80.0 (Trittschall, Tischstöße, 50-Hz-Brummen)
    pub normalize_rms: bool,   // Standard: true (RMS-Zielpegel + sanfter Limiter gegen Übersteuerung)
    pub denoise: bool,         // Standard: false bei sauberem Live-Mikro, true beim Import von Fremdaufnahmen
}

pub fn preprocess_speech(pcm_16k_mono: &mut [f32], cfg: &SpeechPrepConfig);
```

- **Live-Diktat:** Hochpass (80 Hz) + sanfte RMS-Normalisierung laufen direkt vor Silero VAD mit nahezu null Latenz.
- **Audio-Datei-Import (Fremdaufnahmen / Interviews / Handy-Memos):** Im Import-Dialog gibt es eine zuschaltbare Checkbox **„Sprach-Optimierung (Entrauschen & Pegeln)“**, die zusätzlich `nnnoiseless` aktiviert, bevor die Datei in VAD-Chunks an Parakeet übergeben wird.

### 3. Live-Diktat-Pipeline (CPU-First mit Parakeet TDT v3)
1. **Aufnahme + Vorfilter + VAD:** Die laufende 16-kHz-Mono-Aufnahme durchläuft `audio_core::speech_prep` und wird von Silero VAD an natürlichen Sprechpausen geschnitten (Standard ~600 ms Stille; Sicherheits-Maximalchunk 25 s). Reine Stille und Atemgeräusche erreichen die Engine nicht.
2. **Schnelle CPU-Transkription:** Jeder abgeschlossene Satz-Chunk geht an `ParakeetEngine` (INT8 ONNX). Latenz auf normaler CPU typischerweise < 0,5 s — inklusive Groß-/Kleinschreibung und Satzzeichen.
3. **Flüssiges Einfügen im Editor:** Der Text wird per Tauri-Event (`diktat:chunk`) direkt an der Cursorposition in CodeMirror eingefügt — gekapselt als **ein einzelner Undo-Schritt** pro Satz (`Strg+Z` macht den letzten Satz sauber rückgängig).
4. **Opt-in-Modellverwaltung:** Das Modell (~640 MB) und ggf. die ONNX-Runtime werden **nicht** mit der App ausgeliefert, sondern erst auf ausdrücklichen Klick über den SHA-256-geprüften **Ressourcen-Downloader (Spec 011)** nach `<data_dir>/models/speech/<engine>/` geladen.

### 4. Lokaler Post-Processor & Zusammenspiel mit `text_core`
- **Sofort-Filter (< 1 ms, immer lokal in Rust):**
  - **Wiederholungs-Schutz:** Verwirft offensichtliche Stör-Artefakte (z. B. > 4× dieselbe kurze Silbe hintereinander bei defektem Mikrofon oder Kontaktwackler).
  - **Eigennamen-Ersetzung (optional):** Liest bei Bedarf eine einfache Klartext-Tabelle `diktat_ersetzungen.toml` im Projektordner (z. B. `"Dessau Rosslau" = "Dessau-Roßlau"`).
- **Nachbearbeitung im Schreibfluss:** Alles Übrige fängt beim Korrekturlesen das vorhandene Lektorat (Spec 009 + TaxoLang aus Spec 012) ab — oder auf Knopfdruck die lokale KI (`text_core` / Qwen, Spec 019), die nach dem Entladen von Parakeet (`unload()`) den vollen Arbeitsspeicher für eine optionale Glättung (*„Diktat glätten“*) zur Verfügung hat.

### 5. Konfiguration (`settings.toml`)
```toml
[diktat]
engine = "parakeet"                  # Standard in v1.0: "parakeet" (CPU-First)
model = "parakeet-tdt-0.6b-v3-int8"
vad_silence_ms = 600
import_denoise = true                # nnnoiseless-Vorfilter für importierte Fremdaufnahmen
auto_unload_secs = 300               # Entlädt Modell nach 5 Min. Inaktivität (RAM-Schutz für text_core)
```

### 6. Umsetzungs-Reihenfolge
- **v1.0 (Kernlieferung Spec 020):** `SpeechEngine`-Trait, `audio_core::speech_prep`, Mikrofon-Capture, Silero-VAD-Chunking, Post-Processor, UI-Steuerung (Drawer/Shortcut + Datei-Import) und **Parakeet TDT v3 (INT8)** als produktive Standard-Engine.
- **Post-v1.0 (Optional):** **`whisper.cpp`** als zweite Implementierung desselben Traits.