# Spec 010: Material-Theming, eigene Titelleiste, Themengalerie & Null-Last-Atmosphäre

## Ziel
Die Oberfläche von **Schreibmaschine RS** erhält eine volle, theme-gesteuerte Materialität (z. B. gebürstetes Messing im Steampunk-Theme, Hologramm-Glas im Sci-Fi-Theme, ruhiges Papier im Klassik-Theme), eine eigene theme-fähige Titelleiste, eine visuelle Themengalerie sowie zusätzliche prozedurale Ambientesounds (*Meeresrauschen*, *Nachtzug*, *Wind am Fenster*).

**Oberste Leitlinie:** *Ruhe aufs Papier, Liebe in die Werkzeuge drumherum.* Das Schreibblatt und der Text bleiben jederzeit maximal lesbar. Alle optischen Extras müssen bei **0 % Idle-CPU-Last** arbeiten und sich zentral reduzieren oder abschalten lassen.

---

## 1. Material-Variablen-Vertrag & Theme-fähige Bedienelemente (`app/ui`)

### 1.1 Standardisierte CSS Custom Properties
Die Basis-UI (`app/ui/src/style.css`) definiert ein festes Set an Material-Variablen in `:root`, das von jeder `themes/<id>/style.css` (geladen über das bestehende 2-Ebenen-Theme-System aus Spec 002) überschrieben werden kann:

```css
:root {
  /* Typografie & Text */
  --font-ui: system-ui, -apple-system, sans-serif;
  --ui-text-color: #222222;
  --ui-text-shadow: none;
  --accent: #3b82f6;
  --accent-glow: none;

  /* Materialität der Bedienelemente & Panels */
  --material-bg: #f5f5f5;
  --material-panel-bg: rgba(255, 255, 255, 0.92);
  --material-backdrop: none;
  --border-top: 1px solid rgba(0, 0, 0, 0.12);
  --border-bottom: 1px solid rgba(0, 0, 0, 0.18);
  --border-side: 1px solid rgba(0, 0, 0, 0.12);
  --element-shadow: 0 2px 6px rgba(0, 0, 0, 0.08);
  --radius: 6px;

  /* Bewegungsphysik */
  --motion-duration: 180ms;
  --motion-easing: cubic-bezier(0.2, 0.8, 0.2, 1);

  /* Papier- & Fokus-Details */
  --selection-bg: rgba(59, 130, 246, 0.22);
  --selection-color: inherit;
  --caret-color: var(--accent);
  --desk-vignette: none;
}
```

* **Strikte Entkopplung:** Die Papierfläche (`.paper-sheet`, CodeMirror-Textfarbe, Zeilenhöhe, Schriftart) nutzt weiterhin eigene, ruhige Papier-Variablen und wird nicht von `--material-bg` oder `--material-backdrop` überschrieben.
* **Performance-Regel für `backdrop-filter`:** Milchglas-Effekte (`blur(...)`) dürfen nur auf den großen Containern (Overlay-Drawer, Befehlspalette `Strg+P`, Modals, Titelleiste) liegen – niemals auf einzelnen Listeneinträgen.

### 1.2 Einheitliche Bedienelemente (`appearance: none`)
Alle interaktiven Steuerelemente in Drawern, Dialogen und der Titelleiste erhalten einheitliche Klassen (`.sm-btn`, `.sm-tab`, `.sm-input`, `.sm-slider`, `.sm-toggle`, `.sm-checkbox`) und nutzen `appearance: none`:
* **Schieberegler (`.sm-slider`):** Track und Thumb sind vollständig über CSS-Variablen und Pseudo-Elemente (`::-webkit-slider-runnable-track`, `::-webkit-slider-thumb`) gestaltbar (z. B. Messing-Rädchen vs. leuchtender Energie-Balken).
* **Kippschalter & Checkboxen:** Rein über CSS gestaltbar, sodass Themes ohne JavaScript-Änderung eigene Schalter-Optiken liefern können.

### 1.3 Ornament-Anker & lokale Theme-Assets
* **Reservierte Pseudo-Element-Slots:** Overlay-Drawer (`.sm-drawer`), Befehlspalette (`.sm-palette`), Dialoge (`.sm-modal`) und die Titelleiste (`.sm-titlebar`) halten `::before` und `::after` frei für reine Theme-Ornamente (z. B. Messing-Nieten, abgeschrägte HUD-Ecken, feine Scanlines).
* **Lokale Schriften & Texturen:** Themes dürfen `.woff2`-Schriften (`@font-face`) sowie kleine, nahtlos gekachelte Texturen (z. B. `128x128` `.webp` für Papierfasern oder gebürstetes Metall) direkt im eigenen Ordner `themes/<id>/` ablegen und relativ aus ihrer `style.css` laden.

---

## 2. Theme-fähige eigene Titelleiste (`decorations: false`)

### 2.1 Tauri-Konfiguration & Fallback
* In `app/src-tauri/tauri.conf.json` wird für das Hauptfenster `"decorations": false` und `"shadow": true` gesetzt.
* **Einstellung in `settings.toml`:** `ui.custom_titlebar = true` (Standard). Schaltet der Nutzer dies in den Einstellungen aus, ruft das Backend `window.set_decorations(true)` auf und blendet die HTML-Titelleiste aus (klassischer Windows-Rahmen als Fallback).

### 2.2 Aufbau der HTML-Titelleiste (`.sm-titlebar`)
* Höhe: `34px`, feste Position oben, mit `data-tauri-drag-region` zum Verschieben und Doppelklick-Maximieren.
* **Links:** Dezentes App-Symbol + optionaler Schnellzugriff auf die Befehlspalette (`Strg+P`).
* **Mitte:** Ruhige Anzeige von `Projektname — Kapitelname` (bei Einzeldateien Dateiname), Ungespeichert-Indikator (`•`) und dem **Speicher-Lämpchen** (siehe Abschnitt 4.2).
* **Rechts:** Drei theme-gestaltete Fenster-Buttons (`Minimieren`, `Maximieren/Wiederherstellen`, `Schließen`), die direkt die Tauri-Window-API (`minimize`, `toggleMaximize`, `close`) aufrufen.
* **Fokus-Modus (`F8`):** Im Fokus-Modus fährt die Titelleiste sanft nach oben aus dem Bild (`transform: translateY(-100%)`) und erscheint erst wieder, wenn der Mauszeiger an die oberste Bildschirmkante (`<= 6px`) fährt.

---

## 3. Theme-spezifische Bewegungsphysik

Alle UI-Übergänge nutzen `--motion-duration` und `--motion-easing` (Richtwert: **120–260 ms**, niemals tipp-blockierend). Themes können eigene `@keyframes` für folgende Zustände definieren:
* **Overlay-Drawer öffnen/schließen** (`.sm-drawer.is-open`): z. B. sattes mechanisches Einschieben mit leichtem Overshoot (*Steampunk*) vs. `clip-path`-Aufklappen mit Kanten-Glow (*Sci-Fi*) vs. ruhiges Gleiten (*Papier*).
* **Befehlspalette (`Strg+P`) & Modals** (`.sm-palette.is-open`): z. B. Karteikasten-Einblendung vs. vertikales Aufziehen aus einer Lichtlinie.
* **Tastendruck-Haptik** (`.sm-btn:active`, `.sm-tab:active`): physisches Eindrücken um `1–2px` inkl. Schatten-Reduktion im mechanischen Theme vs. kurzer Rahmen-Puls im Sci-Fi-Theme.
* **Sanfter Theme-Wechsel:** Beim Umschalten eines Themes blenden Hintergrundfarben, Rahmen und Schatten weich über (`transition: background-color 260ms ease, border-color 260ms ease`).

---

## 4. Null-Last-Extras (0 % Idle-CPU)

### 4.1 Reines CSS (statisch gerendert)
* **Schreibtischlampen-Lichtkegel & Vignette:** Ein statisches Overlay (`pointer-events: none`) nutzt `--desk-vignette` (z. B. `radial-gradient(...)`) für warmes Lampenlicht auf dem Schreibtisch oder dezente Monitor-Ränder.
* **Theme-Scrollbars:** Gestaltung von `::-webkit-scrollbar`, `::-webkit-scrollbar-track` und `::-webkit-scrollbar-thumb` über Theme-Variablen (keine grauen Standard-Browser-Scrollbalken).
* **Cursor & Textmarkierung:** Theme-spezifische `::selection`-Farben und Cursor-Stile (klassisches Strichlein vs. leuchtender Block-Cursor im Sci-Fi-Theme).

### 4.2 Event-gesteuerte Mikro-Details (wachen nur bei Aktion auf)
* **Status-Lämpchen beim Speichern (`Strg+S`):** Winzige Kontrollleuchte in der Titelleiste/Statuszeile, die beim erfolgreichen Speichern für ~900 ms weich aufglimmt und wieder abdimmt (Farbe & Glow per Theme steuerbar, z. B. Bernstein-Glühlampe vs. grüne HUD-LED).
* **Absatz-Spotlight (Schreibfokus):** Optionaler Schalter in den Einstellungen / Befehlspalette (`ui.paragraph_spotlight = false`). Ist er aktiv, erhalten alle Absätze außer dem aktuellen Cursor-Absatz per CodeMirror-Dekoration eine reduzierte Deckkraft (`opacity: 0.45`). Aktualisiert sich ausschließlich bei Cursor-Zeilenwechsel.
* **Tagesziel-Faden:** Ist ein Wort-Tagesziel gesetzt, wächst am unteren Rand der Titelleiste (oder im Lineal) ein `2px` dünner Fortschrittsstrich (`width: X%`) mit. Aktualisiert sich nur bei Änderung der Wortzahl.
* **Automatischer Tag-/Nacht-Wechsel:** Option in `settings.toml` (`theme.auto_mode = "off" | "system" | "schedule"`), inkl. `theme.day_theme` und `theme.night_theme`. Reagiert auf `prefers-color-scheme` (Windows Hell/Dunkel) oder auf konfigurierbare Uhrzeiten.

---

## 5. Visuelle Themengalerie

Die bisherige schlichte Theme-Auswahl wird im Drawer zu einer kompakten **Themengalerie (2-Spalten-Kartenraster)** erweitert:

* **Metadaten in `theme.toml`:** Jedes Theme kann optional einen `[preview]`-Block sowie `tags` angeben:
  ```toml
  tags = ["Dunkel", "Messing", "Uhrwerk"]

  [preview]
  image = "preview.png"   # Optional; falls nicht vorhanden, wird Live-Miniatur gerendert
  desk_color = "#1f1812"
  paper_color = "#f6efe2"
  accent_color = "#c59b38"
  text_color = "#2b1d04"
  ```
* **Automatische Live-Miniatur:** Fehlt `preview.png`, zeichnet das Frontend aus den vier Farben automatisch eine kleine Miniaturkarte (Schreibtisch + Mini-Papierblatt + Akzent-Button + Schriftmuster `Aa`).
* **Sofort-Vorschau:** Ein Klick auf eine Karte aktiviert das Theme sofort live, ohne Neustart und ohne den Drawer zu schließen, sodass der Nutzer das Ergebnis direkt im Hintergrund sieht.

---

## 6. Prozedurale Ambientesounds & UI-Mikro-Klicks (`crates/audio-core`)

Erweiterung des bestehenden Rust-DSP-Crates `crates/audio-core` (0 KB externe Audiodateien, einmalig im RAM als nahtlose ~24-Sekunden-Loops vorgerendert, dadurch ~0 % Extra-CPU im Betrieb):

1. **Meeresrauschen (`ocean`):** Gefiltertes Rosa-/Braunrauschen, dessen Amplitude und Tiefpass-Grenzfrequenz von zwei leicht gegeneinander verschobenen, langsamen LFO-Wellen (~7 s und ~11 s) moduliert werden – organisches An- und Abschwellen ohne hörbares Loop-Muster.
2. **Nachtzug (`night_train`):** Tiefes, weiches Rollgeräusch (Tiefpass-Braunrauschen) kombiniert mit sehr dezentem, rhythmischem Schienenstoß-Pulsen im Hintergrund.
3. **Wind am Fenster (`window_wind`):** Bandpass-gefiltertes Rauschen mit langsamer, unregelmäßiger Böen-Modulation.
4. **Optionale UI-Mikro-Klicks (`audio.ui_clicks = false`):** Winziger, gedämpfter Impuls beim Öffnen/Schließen eines Drawers oder Umlegen eines Kippschalters (pro Theme wählbar: mechanisches *Klack* vs. weicher Sci-Fi-Impuls).

* Alle neuen Klänge erscheinen im bestehenden *Ton & Ruhe*-Drawer mit dem gewohnten Lautstärkeregler und gehorchen strikt dem globalen Ruhe-Schalter (`Strg+Alt+A`).

---

## 7. Performance- & Ruhe-Sicherung

* **Schalter *„Reduzierte UI-Effekte“*** in den Einstellungen (`ui.reduced_effects = false`), zusätzlich automatische Erkennung von `@media (prefers-reduced-motion: reduce)`.
* Aktiviert eine globale Klasse `body.reduced-effects`, die:
  * `--motion-duration` auf `0ms` setzt,
  * `backdrop-filter` überall auf `none` setzt (ersetzt durch solide Fallback-Hintergründe),
  * Glows, Vignette und Übergangs-Animationen sauber deaktiviert.

---

## 8. Referenz-Beispiele für `themes/<id>/style.css`

### Steampunk (Messing & Mechanik)
```css
:root {
  --font-ui: 'Georgia', serif;
  --ui-text-color: #2b1d04;
  --ui-text-shadow: 0 1px 0 rgba(255, 240, 170, 0.5);
  --material-bg:
    repeating-linear-gradient(0deg, rgba(0,0,0,0.04) 0px, rgba(0,0,0,0.04) 1px, transparent 1px, transparent 3px),
    linear-gradient(135deg, #f3e098 0%, #c59b38 35%, #8f6819 100%);
  --material-backdrop: none;
  --border-top: 2px solid #fff3bd;
  --border-bottom: 2px solid #4a3306;
  --element-shadow: 2px 4px 10px rgba(0, 0, 0, 0.55);
  --radius: 8px;
  --accent: #d97706;
  --motion-duration: 240ms;
  --motion-easing: cubic-bezier(0.34, 1.4, 0.64, 1);
  --desk-vignette: radial-gradient(circle at 50% 45%, rgba(255, 220, 150, 0.12) 0%, rgba(10, 6, 2, 0.65) 100%);
}
```

### Sci-Fi (Hologramm-Glas & HUD)
```css
:root {
  --font-ui: 'Orbitron', system-ui, sans-serif;
  --ui-text-color: #e0f7fa;
  --ui-text-shadow: 0 0 8px rgba(0, 229, 255, 0.55);
  --material-bg: rgba(10, 25, 47, 0.68);
  --material-backdrop: blur(12px);
  --border-top: 1px solid rgba(0, 229, 255, 0.6);
  --border-bottom: 1px solid rgba(0, 229, 255, 0.25);
  --element-shadow: 0 0 14px rgba(0, 229, 255, 0.2);
  --radius: 2px;
  --accent: #00e5ff;
  --motion-duration: 150ms;
  --motion-easing: cubic-bezier(0.16, 1, 0.3, 1);
  --selection-bg: rgba(0, 229, 255, 0.28);
}
```

---

## Akzeptanzkriterien (Definition of Done)
- [ ] Alle Basis-Bedienelemente (Buttons, Tabs, Inputs, Slider, Kippschalter, Scrollbars) reagieren vollständig auf die Material-Variablen der aktiven `themes/<id>/style.css`.
- [ ] Das Schreibpapier bleibt bei jedem Theme ruhig und gut lesbar; keine `backdrop-filter`-Effekte auf langen Listen.
- [ ] Die eigene Titelleiste (`decorations: false`) erlaubt Verschieben, Doppelklick-Maximieren, Minimieren/Schließen, blendet sich im Fokus-Modus (`F8`) sauber aus und lässt sich per Einstellung wieder auf den Systemrahmen zurückschalten.
- [ ] Die visuelle Themengalerie zeigt alle gefundenen Themes mit automatischer Miniaturkarte (oder `preview.png`) und schaltet live um.
- [ ] Speicher-Lämpchen, Absatz-Spotlight, Tagesziel-Faden und automatischer Tag-/Nacht-Wechsel funktionieren zuverlässig und erzeugen 0 % Idle-Last.
- [ ] `crates/audio-core` generiert *Meeresrauschen* (`ocean`), *Nachtzug* (`night_train`) und *Wind am Fenster* (`window_wind`) nahtlos ohne hörbare Loop-Klicks; `Strg+Alt+A` schaltet alles sofort stumm.
- [ ] Der Schalter *„Reduzierte UI-Effekte“* deaktiviert Animationen, Glows und `backdrop-filter` sofort.

---

## Explizite Nicht-Ziele für Spec 010
- Keine Änderung am Plaintext-Dateiformat (`.typ`, `projekt.toml`) oder am Typst-Export.
- Keine 60-FPS-Canvas-Mechanik (Typenhebel, Zahnräder, Laser-Funken) — diese bleibt strikt in **Spec 008**.
- Keine externen MP3/WAV-Dateien für die neuen Ambientesounds (alles bleibt prozedural in `crates/audio-core`).