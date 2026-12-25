# Spec 019 — Lokale KI (`text_core`) & Gemeinsame Hardware-/GPU-Erkennung

**Status:** Entwurf / Bereit zur Umsetzung  
**Baut auf:** Spec 001–018 (`sm-core`, Korrekturmarkierungen aus Spec 009, SHA-256-Ressourcen-Downloader aus Spec 011, TaxoLang-Notizkasten aus Spec 012, Komma-Weiche aus Spec 015, Whisper-Sidecar aus Spec 018)  
**Ziel:** Native, 100 % offline laufende Integration des lokalen Rust-Crates `text_core` (ohne PyO3), ein gemeinsamer Hardware-/GPU-Erkenner für `whisper.cpp` und `text_core`, ressourcenschonendes Async-Streaming sowie das Scharfschalten der vorbereiteten KI-Schnittstellen (T2/T3-Zettelentwürfe, T5-ProjektGedächtnis, KI-Kommaregeln, Prosa-Typst-Lektorat).

---

## 1. Gemeinsame Hardware- & GPU-Erkennung (`crates/sm-core/src/hardware.rs`)

Sowohl das Offline-Diktat (Spec 018) als auch `text_core` (Spec 019) greifen auf eine zentrale, offline laufende Hardware-Prüfung in `sm-core` zurück (Windows: DXGI via `windows`-Crate + Prüfung auf `nvcuda.dll` + `sysinfo` für RAM/CPU/AVX2):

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

### 1.1 Automatische Empfehlungen im Ressourcen-Downloader (Spec 011)
* **Für `whisper.cpp` (Spec 018):**
  * **NVIDIA mit CUDA** (und ≥ 4 GB VRAM) → markiert `whisper-cuda` + `large-v3-turbo-q5_0` als **★ Empfohlen**.
  * **AMD / Intel / GPU mit Vulkan** → empfiehlt `whisper-vulkan` + `medium` bzw. `large-v3-turbo-q5_0`.
  * **Nur CPU / wenig VRAM** → empfiehlt `whisper-cpu` (AVX2) + `small`.
* **Für `text_core` (Spec 019):**
  * Empfiehlt passend zu GPU/VRAM/RAM das optimale Backend (`CUDA` / `Vulkan` / `CPU`) sowie eine realistische Modellgröße & Quantisierung.
  * Aktiviert bei ≤ 8 GB VRAM automatisch als Standard das **gegenseitige RAM-/VRAM-Entladen** zwischen `whisper-server` und `text_core`.

---

## 2. Architektur & Ressourcen-Schutz (`crates/sm-ai`)

* **Entkoppelter Adapter-Crate (`crates/sm-ai`):**
  * Bindet das lokale `text_core`-Crate über eine optionale Pfad-Abhängigkeit (z. B. `../text_core`) hinter dem Cargo-Feature **`local-ai`** ein (analog zu `taxolang` in Spec 012).
  * Ohne aktiviertes Feature (z. B. bei einem frischen GitHub-Clone ohne lokales `text_core`-Repo) greift ein kompakter No-Op-/Fallback-Adapter, sodass das gesamte Projekt jederzeit fehlerfrei baut und 100 % nutzbar bleibt.
* **Echtes Async-Streaming:**
  * Alle Anfragen laufen im Tokio-Hintergrund-Thread und streamen Token für Token per Tauri-Channel (`ai://stream`) ins rechte Werkbank-Panel.
  * Laufende Anfragen lassen sich jederzeit verzögerungsfrei abbrechen (`Esc` / Stop-Button).
* **RAM-/VRAM-Hygiene & Koordination mit Spec 018:**
  * **Lazy-Load:** Modelle werden erst bei tatsächlicher Nutzung geladen.
  * **Idle-Unload:** Nach konfigurierbarer Leerlaufzeit (Standard: 10 Minuten) gibt `sm-ai` das Modell automatisch frei.
  * **Gegenseitige Rücksichtnahme:** Startet der Nutzer das Diktat (Spec 018) bei aktivem RAM-/VRAM-Schutz, wird das `text_core`-Modell sauber entladen (und umgekehrt).
* **Modell-Ablage:** Standardmäßig `<data_dir>/models/text_core/` oder ein vom Nutzer gewählter lokaler Modell-Ordner; optionales Nachladen über den SHA-256-Ressourcen-Downloader (Spec 011).

---

## 3. Scharfschalten der vorbereiteten Schnittstellen

### 3.1 TaxoLang-Notizkasten (Spec 012)
* **T2/T3-Zettelentwürfe:** Im `TaxoCardEditor` oder per Rechtsklick auf eine markierte Textstelle erzeugt `text_core` einen `.taxo`-Zettelentwurf passend zur aktiven `.profile.toml` (inkl. Felder und `~`-Synonyme). Der Entwurf öffnet sich stets im Editor zur Prüfung vor dem Speichern.
* **T5-ProjektGedächtnis (Konsistenz-Check):** Zieht relevante Zettel aus `<projekt>/taxo/` als Fakten-Kontext heran und prüft das aktuelle Kapitel auf Widersprüche bei Namen, Jahreszahlen, Ortsangaben oder Figuren-Merkmalen.

### 3.2 KI-Kommaregeln (Spec 015)
* Dockt direkt an `CommaHint` mit `HintSource::Ai` im Lektorats-Tab an und ergänzt die schnellen 80/20-Regeln optional um die kniffligen ~20 % (verschachtelte Nebensätze, Appositionen, erweiterte Infinitive).

### 3.3 Prosa-Typst-Lektorat (Spec 009)
* Vorschläge überschreiben **niemals** stillschweigend den Manuskripttext.
* Per Klick lassen sich Ergebnisse wahlweise übernehmen als:
  * **Korrekturmarkierung:** `#sub[alt][neu]` (bleibt im normalen Review-Fluss mit `[Annehmen]` / `[Ablehnen]`),
  * **Lektorats-Blase:** `#notiz(prio: "info")[...]`,
  * oder schlicht in die Zwischenablage kopieren.

---

## 4. Rechtes Werkbank-Panel & Prosa-Typst-Schutzschild

* **Aufgaben statt Prompt-Raten (Sub-Tab „KI-Werkstatt“):**
  * *Absatz glätten / straffen*
  * *Stil- & Lesbarkeits-Feedback*
  * *Abstract / Zusammenfassung* (ideal für Jahrbuch-Beiträge)
  * *Konsistenz-Check (ProjektGedächtnis)*
  * Freies Rückfragefeld zum aktuell markierten Abschnitt
* **Prosa-Typst-Schutzschild:**
  * Vor der Übergabe an `text_core` maskiert `sm-ai` automatisch Prosa-Typst-Bausteine (`#bild(...)`, `#vollbild(...)`, `#rezept(...)`, `@zitat`, `#footnote[...]`, `#reg(...)`, `#anker(...)`) durch eindeutige Platzhalter und setzt sie in der Antwort exakt wieder ein — Zitierschlüssel und Bildpfade bleiben garantiert unbeschädigt.

---

## 5. Akzeptanzkriterien (Definition of Done)

- [ ] **Hardware-Erkennung:** `sm-core::hardware` erkennt GPU, VRAM, CUDA/Vulkan, RAM und AVX2 und markiert im Ressourcen-Downloader passende `whisper.cpp`- und `text_core`-Pakete als *Empfohlen*.
- [ ] **Feature-Entkopplung:** Workspace baut und testet fehlerfrei sowohl **ohne** als auch **mit** `--features local-ai`.
- [ ] **Streaming & RAM-Schutz:** Antworten streamen flüssig ins Werkbank-Panel, lassen sich jederzeit abbrechen und entladen das Modell nach Idle-Zeit sowie bei Koordination mit `whisper-server`.
- [ ] **Schnittstellen:** T2/T3-Zettelentwürfe, T5-Konsistenz-Check, `HintSource::Ai`-Kommahinweise und die Übernahme als `#sub[alt][neu]` / `#notiz(prio: "info")[...]` funktionieren zuverlässig.
- [ ] **Syntax-Schutzschild:** Unit-Tests belegen, dass Prosa-Typst-Bausteine (`#bild`, `@zitat`, `#footnote`, `#rezept`) durch das Maskieren/Demaskieren unverändert erhalten bleiben.