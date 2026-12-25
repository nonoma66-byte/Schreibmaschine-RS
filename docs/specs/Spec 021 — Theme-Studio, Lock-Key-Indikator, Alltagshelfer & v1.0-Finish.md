# Spec 021 — Theme-Studio, Lock-Key-Indikator, Alltagshelfer & v1.0-Finish

**Status:** Entwurf / Bereit zur Umsetzung  
**Baut auf:** Spec 001–020 (insb. Material-Theming Spec 010, Plugin-API v3.0, Mechanik-Overlay, `audio-core`, Release-Build `build.ps1`)  
**Ziel:** Das große Finale zur **Version 1.0**: grafisches **Theme-Studio** mit WCAG-Kontrast-Ampel, theme-fähiger **CapsLock-/NumLock-Indikator**, bewährte Alltagshelfer (Suchverlauf, Regex-Favoriten, Blindtext-Generator, Typenrad-Renderer, internes Handbuch `F1`), Windows-Dateiverknüpfungen und vollständige v1.0-Abnahme.

---

## 1. Grafisches Theme-Studio (auf Basis von Spec 010)

Ein ruhiges Overlay-Studio zum Zusammenstellen und Live-Anpassen von Themes, ohne CSS von Hand bearbeiten zu müssen:

* **Material- & Farb-Werkbank:** Live-Regler für Schreibtisch, Papier, Text, Akzent, Material-Hintergrund, Eckenradius (`--radius`), Schatten, Milchglas (`backdrop-filter`), UI-/Editor-Schriftarten und Bewegungsphysik (`--motion-duration`).
* **WCAG-Kontrast-Ampel:** Berechnet in Echtzeit den Kontrast zwischen Text und Papier sowie zwischen UI-Text und Materialfläche und zeigt sofort *AAA / AA / Warnung*.
* **Sound- & Deko-Kopplung:** Direkte Auswahl von Tippgeräusch-Profil, Ambience-Kulisse (inkl. *Probehören*-Button über `crates/audio-core`), Lineal-Stil und optionalen Texturen/Chassis.
* **Speichern, Projekt-Theme & Teilen:** Schreibt ein autarkes Theme-Paket (`theme.toml` + `style.css`) nach `<data_dir>/themes/<id>/` — sofort sichtbar in der Themengalerie, optional als Projekt-Theme in `projekt.toml` verknüpfbar sowie als schlanke `.zip`/`.json` import- und exportierbar.

---

## 2. CapsLock- & NumLock-Indikator (0 % Idle-Last)

Kompakter, theme-fähiger Status-Indikator für `CAPS` und `NUM` ohne Hintergrund-Polling:

* **Zuverlässige Erkennung:**
  * **Beim Tippen (Frontend):** Nutzt `event.getModifierState("CapsLock")` und `event.getModifierState("NumLock")` direkt im `keydown`/`keyup`-Handler.
  * **Beim Start & Fensterwechsel (Rust):** Ein schlanker Tauri-Command `get_lock_key_states` (unter Windows `GetKeyState` für `VK_CAPITAL` / `VK_NUMLOCK`) synchronisiert den Zustand exakt beim App-Start und bei `window.focus`.
* **Material-Theming im Theme-Studio:**
  * Gesteuert über CSS-Variablen (`--indicator-style`, `--indicator-caps-color`, `--indicator-num-color`).
  * **Wählbare Stile:** *Minimal-Badge* (Papier/Büro), *Glimmlampe* (Steampunk/Historiker, warmes Bernstein-/Messingglimmen), *HUD-LED* (Sci-Fi) oder *Aus*.
* **Fokus-Modus (`F8`):** `NUM` bleibt im Fokus-Modus ausgeblendet; **`CAPS`** zeigt sich auf Wunsch als dezenter Warnpunkt, sobald es aktiv ist, um versehentliche Großbuchstaben-Absätze zu verhindern.

---

## 3. Bewährte Alltagshelfer & Mechanik-Kür

* **Suchverlauf & Regex-Favoriten:** Erweitert lokales (`Strg+F`) und projektweites (`Strg+Umschalt+H`) Suchen & Ersetzen um einen automatischen Verlauf (letzte 20 Suchen) und dauerhaft speicherbare, benannte Regex-Favoriten (`<data_dir>/regex_patterns.toml`, Portable-sicher).
* **Blindtext-Generator (Befehlspalette):** Fügt auf Wunsch klassischen Blindtext, deutschen Prosa-Blindtext oder ein **Prosa-Typst-Muster** (Überschriften, Zitat, Liste, Fußnote) zum schnellen Testen von Presets, Schriften und Themes ein.
* **Typenrad-Renderer (`daisy_wheel`):** Schlankes Built-in-Plugin über den bestehenden Mechanik-Hook (`ctx.mechanics.registerRenderer("daisy-wheel", ...)`) — drehendes Typenrad als Alternative zu den Typenhebeln.
* **Internes Handbuch (`F1`) & Shortcut-Spickzettel:** Durchsuchbares, 100 % offline nutzbares Lese-Overlay für `docs/ANLEITUNG.md` (sowie einen schnellen Tastenkürzel-Spickzettel).

---

## 4. v1.0-Packaging, Dateiverknüpfungen & Abnahme

* **Windows-Dateiverknüpfungen & Single-Instance:** Der NSIS-Installer registriert optional `.smproj` und `.typ` mit eigenem App-Icon. Per `tauri-plugin-single-instance` öffnet ein Doppelklick im Explorer das Projekt sauber im bestehenden Fenster.
* **Portable-Build & `LICENSES.txt`:** Doppel-Release (`Setup.exe` ohne Admin-Rechte + `Portable.zip` mit `portable.flag`) samt aktueller `LICENSES.txt` für alle Drittanbieter-Komponenten (inkl. Apache-2.0 für Typst und MIT für `cooklang-rs`).
* **„Über Schreibmaschine RS“-Dialog:** Kompakte Übersicht zu Version, aktivierten Cargo-Features (z. B. `local-ai`), Pfad zum Datenordner (*Ordner öffnen*-Knopf), Lizenzen und Vermerk *„Developed by Gemini and a Human“*.
* **v1.0-Abnahme-Checkliste:**
  * [ ] Clean-Build **mit** und **ohne** `--features local-ai` erfolgreich.
  * [ ] 100 % Offline-Betrieb & Portable-Modus (`portable.flag`) ohne Schreibzugriffe außerhalb von `./data/`.
  * [ ] Theme-Studio, WCAG-Ampel und CapsLock-/NumLock-Indikator funktionieren in allen Basis-Themes inkl. Fokus-Modus (`F8`).
  * [ ] Suchverlauf, Regex-Favoriten, Blindtext-Generator, `daisy_wheel`-Renderer und `F1`-Handbuch arbeiten fehlerfrei.
  * [ ] PDF-, PDF/X-, DOCX-Export und `Verpacken`-ZIP sowie sauberes Beenden aller Sidecars (`whisper-server`, `text_core`) erfolgreich getestet.