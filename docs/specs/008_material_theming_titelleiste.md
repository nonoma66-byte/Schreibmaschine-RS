# Spec 008: Material-Theming, `sm-theme://`, Titelleiste, Lock-Keys & Themengalerie

**Status:** Bereit zur Umsetzung  
**Baut auf:** Spec 001–007 (`ResourceResolver` aus Spec 006, 2-Ebenen-Themes aus Spec 002, Tauri v2)  
**Ziel:** Das fundamentale Theme-Gerüst in einem Guss: sicheres `sm-theme://`-Asset-Protokoll, standardisierte CSS-Material-Variablen, eine eigene theme-fähige Titelleiste inkl. **CapsLock-/NumLock-Indikator** (0 % Idle-Last), Bewegungsphysik, Null-Last-Atmosphäre und eine visuelle Themengalerie.

**Oberste Leitlinie:** *Ruhe aufs Papier, Liebe in die Werkzeuge drumherum.* Das Schreibblatt und der Text bleiben jederzeit maximal lesbar. Alle optischen Extras müssen bei **0 % Idle-CPU-Last** arbeiten und sich zentral reduzieren oder abschalten lassen.

---

## 1. Sicheres Theme-Asset-Protokoll (`sm-theme://`)
- Erweiterung des Rust-Backends (`app/src-tauri`) um ein Custom URI-Scheme `sm-theme` (analog zu `sm-plugin` und `sm-asset`, auf Basis des `ResourceResolver` aus Spec 006, mit Path-Traversal-Schutz und korrekten MIME-Types für `.webp`, `.png`, `.svg`, `.woff2`).
- Ermöglicht den direkten Bezug von Theme-Grafiken und lokalen Schriften sowohl in `style.css` (`url(...)`) als auch im 60-FPS-Canvas (`mechanics.js`) und im Lineal (`ruler.js`, Spec 009).
- Alle neuen Optionen in `theme.toml` sind **optional** — bestehende schlichte Themes (*Papier Hell*, *Nacht*) funktionieren ohne Anpassung weiter.

---

## 2. Material-Variablen-Vertrag & Theme-fähige Bedienelemente (`app/ui`)

### 2.1 Standardisierte CSS Custom Properties
Die Basis-UI (`app/ui/src/styles/main.css`) definiert ein festes Set an Material-Variablen in `:root`, das von jeder `themes/<id>/style.css` überschrieben werden kann:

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

  /* Lock-Key-Indikatoren */
  --indicator-style: "badge";
  --indicator-caps-color: #d97706;
  --indicator-num-color: #16a34a;
}
```

* **Strikte Entkopplung:** Die Papierfläche (`.paper-sheet`, CodeMirror-Textfarbe, Zeilenhöhe, Schriftart) nutzt weiterhin eigene, ruhige Papier-Variablen und wird nicht von `--material-bg` oder `--material-backdrop` überschrieben.
* **Performance-Regel für `backdrop-filter`:** Milchglas-Effekte (`blur(...)`) dürfen nur auf den großen Containern (Overlay-Drawer, Befehlspalette `Strg+P`, Modals, Titelleiste) liegen — niemals auf einzelnen Listeneinträgen.

### 2.2 Einheitliche Bedienelemente (`appearance: none`)
Alle interaktiven Steuerelemente in Drawern, Dialogen und der Titelleiste erhalten einheitliche Klassen (`.sm-btn`, `.sm-tab`, `.sm-input`, `.sm-slider`, `.sm-toggle`, `.sm-checkbox`) und nutzen `appearance: none`:
* **Schieberegler (`.sm-slider`):** Track und Thumb sind vollständig über CSS-Variablen und Pseudo-Elemente (`::-webkit-slider-runnable-track`, `::-webkit-slider-thumb`) gestaltbar (z. B. Messing-Rädchen vs. leuchtender Energie-Balken).
* **Kippschalter & Checkboxen:** Rein über CSS gestaltbar, sodass Themes ohne JavaScript-Änderung eigene Schalter-Optiken liefern können.

### 2.3 Ornament-Anker & lokale Theme-Assets
* **Reservierte Pseudo-Element-Slots:** Overlay-Drawer (`.sm-drawer`), Befehlspalette (`.sm-palette`), Dialoge (`.sm-modal`) und die Titelleiste (`.sm-titlebar`) halten `::before` und `::after` frei für reine Theme-Ornamente (z. B. Messing-Nieten, abgeschrägte HUD-Ecken, feine Scanlines).
* **Lokale Schriften & Texturen:** Themes dürfen `.woff2`-Schriften (`@font-face`) sowie kleine, nahtlos gekachelte Texturen (z. B. `128x128` `.webp` für Papierfasern oder gebürstetes Metall) direkt im eigenen Ordner `themes/<id>/` ablegen und via `sm-theme://` bzw. relativ aus ihrer `style.css` laden.

---

## 3. Theme-fähige eigene Titelleiste (`decorations: false`)

### 3.1 Tauri-Konfiguration & Fallback
* In `app/src-tauri/tauri.conf.json` wird für das Hauptfenster `"decorations": false` und `"shadow": true` gesetzt.
* **Einstellung in `settings.toml`:** `ui.custom_titlebar = true` (Standard). Schaltet der Nutzer dies in den Einstellungen aus, ruft das Backend `window.set_decorations(true)` auf und blendet die HTML-Titelleiste aus (klassischer Windows-Rahmen als Fallback).

### 3.2 Aufbau der HTML-Titelleiste (`.sm-titlebar`)
* Höhe: `34px`, feste Position oben, mit `data-tauri-drag-region` zum Verschieben und Doppelklick-Maximieren.
* **Links:** Dezentes App-Symbol + optionaler Schnellzugriff auf die Befehlspalette (`Strg+P`).
* **Mitte:** Ruhige Anzeige von `Projektname — Kapitelname` (bei Einzeldateien Dateiname), Ungespeichert-Indikator (`•`) und dem **Speicher-Lämpchen** (siehe Abschnitt 6.2).
* **Rechts:** Lock-Key-Indikator (`CAPS` / `NUM`, siehe Abschnitt 4) sowie drei theme-gestaltete Fenster-Buttons (`Minimieren`, `Maximieren/Wiederherstellen`, `Schließen`), die direkt die Tauri-Window-API (`minimize`, `toggleMaximize`, `close`) aufrufen.
* **Fokus-Modus (`F8`):** Im Fokus-Modus fährt die Titelleiste sanft nach oben aus dem Bild (`transform: translateY(-100%)`) und erscheint erst wieder, wenn der Mauszeiger an die oberste Bildschirmkante (`<= 6px`) fährt.

---

## 4. CapsLock- & NumLock-Indikator (0 % Idle-Last)
Kompakter, theme-fähiger Status-Indikator für `CAPS` und `NUM` ohne Hintergrund-Polling:

* **Zuverlässige Erkennung:**
  * **Beim Tippen (Frontend):** Nutzt `event.getModifierState("CapsLock")` und `event.getModifierState("NumLock")` direkt im `keydown`/`keyup`-Handler.
  * **Beim Start & Fensterwechsel (Rust):** Ein schlanker Tauri-Command `get_lock_key_states` (unter Windows `GetKeyState` für `VK_CAPITAL` / `VK_NUMLOCK`) synchronisiert den Zustand exakt beim App-Start und bei `window.focus`.
* **Theme-Steuerung:**
  * Gesteuert über CSS-Variablen (`--indicator-style`, `--indicator-caps-color`, `--indicator-num-color`).
  * **Wählbare Stile:** *Minimal-Badge* (Papier/Büro), *Glimmlampe* (Steampunk/Historiker, warmes Bernstein-/Messingglimmen), *HUD-LED* (Sci-Fi) oder *Aus*.
* **Fokus-Modus (`F8`):** `NUM` bleibt im Fokus-Modus ausgeblendet; **`CAPS`** zeigt sich auf Wunsch als dezenter Warnpunkt, sobald es aktiv ist, um versehentliche Großbuchstaben-Absätze zu verhindern.

---

## 5. Theme-spezifische Bewegungsphysik
Alle UI-Übergänge nutzen `--motion-duration` und `--motion-easing` (Richtwert: **120–260 ms**, niemals tipp-blockierend). Themes können eigene `@keyframes` für folgende Zustände definieren:
* **Overlay-Drawer öffnen/schließen** (`.sm-drawer.is-open`): z. B. sattes mechanisches Einschieben mit leichtem Overshoot (*Steampunk*) vs. `clip-path`-Aufklappen mit Kanten-Glow (*Sci-Fi*) vs. ruhiges Gleiten (*Papier*).
* **Befehlspalette (`Strg+P`) & Modals** (`.sm-palette.is-open`): z. B. Karteikasten-Einblendung vs. vertikales Aufziehen aus einer Lichtlinie.
* **Tastendruck-Haptik** (`.sm-btn:active`, `.sm-tab:active`): physisches Eindrücken um `1–2px` inkl. Schatten-Reduktion im mechanischen Theme vs. kurzer Rahmen-Puls im Sci-Fi-Theme.
* **Sanfter Theme-Wechsel:** Beim Umschalten eines Themes blenden Hintergrundfarben, Rahmen und Schatten weich über (`transition: background-color 260ms ease, border-color 260ms ease`).

---

## 6. Null-Last-Extras (0 % Idle-CPU)

### 6.1 Reines CSS (statisch gerendert)
* **Schreibtischlampen-Lichtkegel & Vignette:** Ein statisches Overlay (`pointer-events: none`) nutzt `--desk-vignette` (z. B. `radial-gradient(...)`) für warmes Lampenlicht auf dem Schreibtisch oder dezente Monitor-Ränder.
* **Theme-Scrollbars:** Gestaltung von `::-webkit-scrollbar`, `::-webkit-scrollbar-track` und `::-webkit-scrollbar-thumb` über Theme-Variablen (keine grauen Standard-Browser-Scrollbalken).
* **Cursor & Textmarkierung:** Theme-spezifische `::selection`-Farben und Cursor-Stile (klassisches Strichlein vs. leuchtender Block-Cursor im Sci-Fi-Theme).

### 6.2 Event-gesteuerte Mikro-Details (wachen nur bei Aktion auf)
* **Status-Lämpchen beim Speichern (`Strg+S`):** Winzige Kontrollleuchte in der Titelleiste/Statuszeile, die beim erfolgreichen Speichern für ~900 ms weich aufglimmt und wieder abdimmt (Farbe & Glow per Theme steuerbar, z. B. Bernstein-Glühlampe vs. grüne HUD-LED).
* **Absatz-Spotlight (Schreibfokus):** Optionaler Schalter in den Einstellungen / Befehlspalette (`ui.paragraph_spotlight = false`). Ist er aktiv, erhalten alle Absätze außer dem aktuellen Cursor-Absatz per CodeMirror-Dekoration eine reduzierte Deckkraft (`opacity: 0.45`). Aktualisiert sich ausschließlich bei Cursor-Zeilenwechsel.
* **Tagesziel-Faden:** Ist ein Wort-Tagesziel gesetzt, wächst am unteren Rand der Titelleiste (oder im Lineal) ein `2px` dünner Fortschrittsstrich (`width: X%`) mit. Aktualisiert sich nur bei Änderung der Wortzahl.
* **Automatischer Tag-/Nacht-Wechsel:** Option in `settings.toml` (`theme.auto_mode = "off" | "system" | "schedule"`), inkl. `theme.day_theme` und `theme.night_theme`. Reagiert auf `prefers-color-scheme` (Windows Hell/Dunkel) oder auf konfigurierbare Uhrzeiten.

---

## 7. Visuelle Themengalerie
Die bisherige schlichte Theme-Auswahl wird im Drawer **„Atmosphäre & Themes“** zu einer kompakten **Themengalerie (2-Spalten-Kartenraster)** erweitert:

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

## 8. Performance- & Ruhe-Sicherung
* **Schalter *„Reduzierte UI-Effekte“*** in den Einstellungen (`ui.reduced_effects = false`), zusätzlich automatische Erkennung von `@media (prefers-reduced-motion: reduce)`.
* Aktiviert eine globale Klasse `body.reduced-effects`, die:
  * `--motion-duration` auf `0ms` setzt,
  * `backdrop-filter` überall auf `none` setzt (ersetzt durch solide Fallback-Hintergründe),
  * Glows, Vignette und Übergangs-Animationen sauber deaktiviert.

---

## Akzeptanzkriterien (Definition of Done)
- [ ] `sm-theme://` liefert lokale Theme-Grafiken und Schriften über `ResourceResolver` sicher und ohne `file://`-Sperre aus.
- [ ] Alle Basis-Bedienelemente (Buttons, Tabs, Inputs, Slider, Kippschalter, Scrollbars) reagieren vollständig auf die Material-Variablen der aktiven `themes/<id>/style.css`.
- [ ] Das Schreibpapier bleibt bei jedem Theme ruhig und gut lesbar; keine `backdrop-filter`-Effekte auf langen Listen.
- [ ] Die eigene Titelleiste (`decorations: false`) erlaubt Verschieben, Doppelklick-Maximieren, Minimieren/Schließen, blendet sich im Fokus-Modus (`F8`) sauber aus und lässt sich per Einstellung wieder auf den Systemrahmen zurückschalten.
- [ ] Der CapsLock-/NumLock-Indikator aktualisiert ohne Polling beim Tippen, beim Start und bei Fensterfokus (`get_lock_key_states`), unterstützt alle Stile und zeigt `CAPS` im Fokus-Modus als dezenten Warnpunkt.
- [ ] Die visuelle Themengalerie zeigt alle gefundenen Themes mit automatischer Miniaturkarte (oder `preview.png`) und schaltet live um.
- [ ] Speicher-Lämpchen, Absatz-Spotlight, Tagesziel-Faden, Auto-Tag/Nacht-Wechsel und *„Reduzierte UI-Effekte“* funktionieren zuverlässig bei 0 % Idle-Last.

---

## Explizite Nicht-Ziele für Spec 008
- Schreibtisch-Deko, 3+3 Lineal-Knöpfe, 60-FPS-Canvas-Mechanik 2.0, neue prozedurale Ambientesounds und die Showcase-Themes (*Steampunk*, *Sci-Fi*) folgen direkt in **Spec 009**.
- Grafisches Theme-Studio mit WCAG-Kontrast-Ampel folgt in **Spec 022**.
