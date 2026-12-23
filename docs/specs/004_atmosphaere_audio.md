# Spec 004: Schreibmaschinen-Atmosphäre, Audio-Core & Fokus-Modi

## Ziel
Schreibmaschine RS erhält das unverwechselbare, ruhige Gefühl einer echten mechanischen Schreibmaschine – ohne die ablenkungsarme Oberfläche zu überladen. Der reine Rust-DSP-Kern wird nativ (ohne PyO3 und ohne schwere Speech-Crates) als `crates/audio-core` in den Workspace eingebunden und sorgt über `rodio` für extrem latenzarme Tippgeräusche, ergänzt durch ein dezentes Theme-Lineal, ein 0-%-Idle-Canvas-Mechanik-Overlay sowie Fokus- (`F8`) und Schreibmaschinen-Modus (`F9`).

---

## 1. Natives Rust-Audio-Backend (`crates/audio-core` & `app/src-tauri`)
- **Workspace-Integration:** Eigenständiges Rust-Crate `crates/audio-core` (DSP, organische Pitch-/Filter-Variationen, prozedurale Ambience, `hound` + `rodio 0.20` ohne PyO3/Symphonia).
- **Latenzarmer Audio-Thread:** Eigener Hintergrund-Thread (`std::sync::mpsc`), alle Samples vorab im RAM dekodiert (Stereo-Erhalt, brillanter Tiefpass, 2-ms-End-Fade) und per Zufall ohne direkte Wiederholung variiert (`char`, `space`, `enter`, `backspace`, `bell`). Bei fehlendem Ausgabegerät graceful fallback ohne Absturz.
- **6 prozedurale Stereo-Ambience-Presets (`ambience.rs`, portiert aus SchreibmaschinePY):**
  - `soft_room` (*Sanfte Raumruhe*), `rain` (*Regen / Noir*), `fireplace` (*Kaminfeuer*), `clock_room` (*Standuhr & Archiv*, 2-s-Pendelzyklus), `clockwork_steam` (*Uhrwerk & Dampf*), `scifi_hum` (*Orbital-Brummen*).
  - Nahtloser 24-s-Loop mit Equal-Power-Crossfade und RAM-Cache; wählbar über `auto` (vom Theme) oder manuell.
- **2-Ebenen-Sound-Profile:**
  - Built-in unter `assets/sounds/<id>/` (`profile.toml`, `key.wav`, `bell.wav`): `mechanisch_klassisch`, `buero`, `historiker`, `steampunk`.
  - Benutzer-Profile unter `<data_dir>/sounds/<id>/` überschreiben Built-ins bei gleicher ID.
- **Tauri-Commands:**
  - `audio_trigger_key(kind)` — `kind` ∈ `["char", "space", "enter", "backspace", "bell"]`
  - `audio_set_config({ enabled, volume, profile, ambience_enabled, ambience_volume, ambience_preset })`
  - `audio_list_profiles()`
  - `audio_list_ambience_presets()`
  - `get_atmosphere_settings()` / `save_atmosphere_settings(settings)`
- **Persistenz:** `[atmosphere]` (inkl. `ambience_preset`) im Klartext in `<data_dir>/settings.toml`.

---

## 2. Interaktives Theme-Lineal & Fokus-Modi (`app/ui/`)
- **Ruhiges Lineal über dem Papierblatt (`ruler.js`):**
  - Stile: `brass` (*Antik-Messing*), `steel` (*Stahl*), `minimal` – automatisch vom Theme vorgeschlagen (`auto`) oder manuell wählbar.
  - Zeigt Cursor-Spalte live; bei Erreichen der Warngrenze (Standard Spalte 72, konfigurierbar 50–80) erklingt einmalig pro Zeile die Klingel (`bell`) und der Randmarker glimmt kurz auf.
- **Schreibmaschinen-Modus (`F9`):**
  - Hält die aktive Tippzeile sanft in der vertikalen Mitte des Fensters.
- **Fokus-Modus (`F8`):**
  - Blendet Lineal, Indikator und Rand-Reiter aus (Hover am Fensterrand holt sie zurück) und dimmt Absätze außerhalb des aktiven Absatzes sanft ab.

---

## 3. 60-FPS-Mechanik-Overlay (`app/ui/src/mechanics.js`)
- Transparentes, nicht-blockierendes (`pointer-events: none`) HTML5-Canvas am unteren Rand.
- **0 % CPU im Leerlauf:** `requestAnimationFrame` startet nur bei Tastendruck und schläft nach ~250 ms automatisch ein.
- **Eingebaute Effekte:** Animierter Vektor-Typenhebel pro Anschlag sowie abschaltbarer 1-px-Chassis-Rückstoß bei `Enter`.
- **Globaler Ruhe-Schalter (`Strg+Alt+A`):** Schaltet Ton, Ambience, Klingel und Mechanik sofort global stumm.

---

## 4. Theme- & Plugin-API-Erweiterung (API v3.0)
- **Theme-Kopplung (`theme.toml`):** Optionale Sektion `[atmosphere]` mit `sound_profile`, `ruler_style` und `ambience_preset`.
- **Mechanik-Hook für Plugins:** `ctx.mechanics.registerRenderer(id, (canvasCtx, event, state) => ...)` mit automatischem Cleanup beim Deaktivieren/Neuladen.

---

## 5. Befehlspalette (`Strg+P`) & Atmosphäre-Drawer
- `Fokus-Modus umschalten` (`F8`)
- `Schreibmaschinen-Modus (Zeile zentrieren)` (`F9`)
- `Atmosphäre-Effekte (Ton & Mechanik) ein/aus` (`Strg+Alt+A`)
- `Atmosphäre & Sound öffnen`
- Rechter Reiter **Atmosphäre**: Global-Schalter, Sound-Profil-Auswahl + *Probehören*, Lautstärke, Ambience + Pegel, Lineal-Stil & Sichtbarkeit, Randklingel + Spalte, Mechanik-Overlay & 1-px-Rückstoß, `F8` / `F9`.

---

## Akzeptanzkriterien (Definition of Done)
- [x] Tastenanschläge, Leertaste, Backspace und Enter lösen über `audio-core` latenzarme, organisch variierte Geräusche aus.
- [x] Bei Erreichen der Warngrenze (Spalte 72–80) ertönt die Wagenrücklauf-Klingel einmal pro Zeile.
- [x] Das Lineal passt sich dem aktiven Theme an und verschiebt den Textfluss nicht.
- [x] `F8` (Fokus-Modus) und `F9` (Schreibmaschinen-Modus) funktionieren flüssig.
- [x] Das Canvas-Mechanik-Overlay rendert mit 60 FPS beim Tippen und schläft im Leerlauf ein.
- [x] Der globale Ruhe-Schalter schaltet Ton und Mechanik sofort aus; alle Einstellungen überleben einen Neustart über `settings.toml`.
