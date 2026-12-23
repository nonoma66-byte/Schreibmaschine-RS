# Spec 008: Schreibtisch, Deko, Lineal-Knöpfe & Mechanik 2.0

## Ziel
Die Schreibmaschinen-Atmosphäre aus Spec 004 wird zur vollwertigen, komplett deklarativen **Theme- & Mechanik-Engine** ausgebaut. Themes können ohne eine einzige Zeile JavaScript eigene Schreibtisch-Hintergründe, 1–2-Grafik-Eckenrahmen, Chassis-Blenden, tipp-gekoppelte Zahnräder, fotorealistische **WebP-Sprite-Sheet-Typenhebel**, einen **Sci-Fi-Laser-Modus** (inkl. halbtransparentem Datenpad) sowie **Rohlinge für 3+3 frei belegbare Lineal-Knöpfe** mitbringen. Im Ruhezustand bleibt die CPU-Last bei 0 %.

---

## 1. Sicheres Theme-Asset-Protokoll (`sm-theme://`)
- Erweiterung des Rust-Backends (`app/src-tauri`) um ein Custom URI-Scheme `sm-theme` (analog zu `sm-plugin` und `sm-asset`, mit Path-Traversal-Schutz, korrekten MIME-Types für `.webp`, `.png`, `.svg`, `.woff2` und 2-Ebenen-Auflösung: `<data_dir>/themes/<id>/` überschreibt `assets/themes/<id>/`).
- Ermöglicht den direkten Bezug von Theme-Grafiken sowohl in `style.css` (`url(...)`) als auch im 60-FPS-Canvas (`mechanics.js`) und im Lineal (`ruler.js`).
- Alle neuen Optionen in `theme.toml` sind **optional** — bestehende schlichte Themes (*Papier Hell*, *Nacht*) funktionieren ohne Anpassung weiter.

---

## 2. Schreibtisch-Deko & 1–2-Grafik-Eckenrahmen (`app/ui/src/desk.js`)
- **Hintergrund & Papiertextur:** Themes können Hintergrundbilder für den Schreibtisch und Texturen (oder halbtransparente Glas-/Plastik-Effekte via `backdrop-filter: blur(...)`) für `.paper` über `style.css` und `theme.toml` definieren.
- **4-Ecken-Rahmen aus 1 oder 2 Grafiken:**
  - Ein leichtgewichtiges, nicht-blockierendes Deko-Overlay (`pointer-events: none`) platziert die Ecken am Fensterrand.
  - Steuerung deklarativ in `theme.toml`:
    ```toml
    [desk.corners]
    image = "corner.webp"          # 1 Grafik für alle 4 Ecken
    # oder getrennt:
    # image_top = "corner_top.webp"
    # image_bottom = "corner_bottom.webp"
    mode = "mirror"                # "mirror" (scaleX/scaleY) oder "rotate" (0/90/180/270 deg)
    size = "140px"
    opacity = 0.85
    ```
- **Optionale Schreibtisch-Requisiten (`[[desk.props]]`):**
  - Dekorative Einzelgrafiken (z. B. Federhalter, Taschenuhr, Kaffeetasse) mit relativer Position (`x`, `y`, `width`, `opacity`), die im Fokus-Modus (`F8`) automatisch ausgeblendet werden.
- **Ruhe- & Fokus-Integration:** Der globale Ruhe-Schalter (`Strg+Alt+A`) oder ein eigener Toggle im Drawer „Ton & Ruhe“ erlaubt das Ausblenden von Deko-Elementen auf kleinen Bildschirmen.

---

## 3. 3+3 frei belegbare Lineal-Knöpfe mit Theme-Rohling (`app/ui/src/ruler.js`)
- **Layout:** Am linken und rechten Ende des Theme-Lineals sitzen je **3 kompakte Knopf-Slots** (insgesamt 6). Unbelegte Slots werden dezent ausgeblendet.
- **Theme-Rohling (`ruler_button.webp`):**
  - Jedes Theme kann einen einzelnen Knopf-Rohling in `theme.toml` angeben:
    ```toml
    [ruler]
    style = "brass"
    button_image = "ruler_button.webp"
    button_pressed_image = ""      # optional; sonst CSS-Klick-Haptik (:active translateY + Abdunklung)
    button_text_color = "#2b1d0e"
    button_engraved = true         # dezenter Gravur-text-shadow (oben dunkel, unten Lichtkante)
    ```
  - Fehlt `button_image`, greift ein schlichter, zum Theme passender CSS-Fallback.
- **Konfiguration per Rechtsklick & Klartext-Persistenz:**
  - **Linksklick:** Führt den hinterlegten Kern- oder Plugin-Befehl aus (`ctx.commands`).
  - **Rechtsklick auf einen Slot:** Öffnet ein kompaktes Auswahl-Menü mit allen registrierten Befehlen aus der Befehlspalette + Feld für ein kurzes Gravur-Label (1–3 Zeichen oder Symbol, z. B. `H1`, `B`, `Ↄ`, `PDF`) sowie „Slot leeren“.
  - Speicherung als reines UTF-8-TOML in `<data_dir>/settings.toml`:
    ```toml
    [ruler.buttons]
    left = [
      { command = "format.heading1", label = "H1" },
      { command = "format.bold",     label = "B" },
      { command = "format.italic",   label = "I" },
    ]
    right = [
      { command = "glyphen.open",    label = "Ↄ" },
      { command = "media.image",     label = "IMG" },
      { command = "export.pdf",      label = "PDF" },
    ]
    ```

---

## 4. Mechanik 2.0 im 60-FPS-Canvas (`app/ui/src/mechanics.js`)
Ausbau des bestehenden Canvas-Overlays (weiterhin `pointer-events: none`, 0 % CPU-Last im Ruhezustand):

### A. Chassis-Blende & tipp-gekoppelte Zahnräder
- **Chassis (`chassis.webp`):** Statische, einmalig gecachte Frontblende am unteren Rand (darf transparente Sichtfenster/Ausschnitte enthalten). Reagiert auf Wunsch weiterhin mit dem 1-px-Rückstoß bei `Enter`.
- **Zahnräder (`[[mechanics.gears]]`):**
  - Statisches `.webp` pro Zahnrad, wird im Canvas rotiert.
  - **Schicht-Reihenfolge (`layer`):** `"behind"` (hinter der Chassis-Blende, sichtbar durch Ausschnitte) oder `"front"` (aufgesetzt).
  - **Tipp-Antrieb:** Jeder Tastenanschlag gibt dem Getriebe einen Dreh-Impuls, der mit leichter Trägheit sanft ausläuft; `Enter` erzeugt einen kurzen Rücklauf-Schwung. Im Leerlauf schläft der Loop ein (optional `idle_rpm > 0` für langsamen meditativen Dauerlauf).
  - **Physikalischer Schatten:** Das Canvas zeichnet einen festen `shadowOffsetX/Y`, damit der Schatten beim Drehen nicht mitrotiert.
  - **Schema in `theme.toml`:**
    ```toml
    [mechanics]
    mode = "typebar"               # "typebar" | "laser" | "none"
    chassis_image = "chassis.webp"

    [[mechanics.gears]]
    image = "gear_big.webp"
    x = 0.08                       # 0.0..1.0 relativ zur Canvas-Breite
    y = 0.90                       # 0.0..1.0 relativ zur Canvas-Höhe
    scale = 1.0
    teeth = 24                     # Übersetzungsverhältnis wird automatisch berechnet
    direction = 1                  # 1 = Uhrzeigersinn, -1 = gegenläufig
    layer = "behind"               # "behind" | "front"
    ```

### B. Fotorealistische WebP-Sprite-Sheet-Typenhebel
- Lädt ein horizontales Filmstreifen-`.webp` (`typebar_sprite.webp`) einmalig in den Grafikspeicher.
- Bei jedem Tastendruck startet ein unabhängiges Typenhebel-Objekt am passenden Tastenwinkel (mehrere Hebel gleichzeitig bei schnellem Tippen):
  - **Anschlag (`strike_ms`, z. B. 35 ms):** Spielt Frames `0 → N-1` vorwärts ab.
  - **Rückfall (`return_ms`, z. B. 95 ms):** Spielt Frames `N-1 → 0` sanft rückwärts ab.
- Ist kein `typebar_sprite` angegeben, greift wie bisher der schlanke Vektor-Typenhebel als Fallback.
- **Schema in `theme.toml`:**
  ```toml
  [mechanics]
  typebar_sprite = "typebar_sprite.webp"
  frames = 8
  pivot_x = 0.5                    # Drehpunkt innerhalb eines Einzel-Frames (0.0..1.0)
  pivot_y = 0.92
  strike_ms = 35
  return_ms = 95
  ```

### C. Sci-Fi-Laser-Modus (`mode = "laser"`)
- Additiver Lichtstrahl (`globalCompositeOperation = "lighter"`) von der unteren Emitter-Position zur aktuellen Cursor-X-Position: weiß-heißer Kern + farbiger Glow (`shadowBlur`).
- **Nachglühen am Einschlagpunkt:** Für `afterglow_ms` (z. B. 220 ms) glimmt ein kleiner Lichtpunkt (optional 2–3 Mikro-Funken) an der Einschlagstelle nach und verglimmt sanft.
- **Schema in `theme.toml`:**
  ```toml
  [mechanics]
  mode = "laser"
  color = "#00f0ff"
  core_color = "#ffffff"
  glow = 14
  afterglow_ms = 220
  ```

---

## 5. Mitgelieferte Referenz-Themes (Showcase)
- **Steampunk / Werkstatt (`assets/themes/steampunk/`):** Beispiel-Konfiguration mit `theme.toml` für Chassis, Zahnräder, Sprite-Sheet-Typenhebel, Eckenrahmen und Messing-Lineal-Rohling (mit sauberen Platzhalter-/Vektor-Assets, die direkt durch eigene Blender-Renders ersetzt werden können).
- **Sci-Fi / 23. Jahrhundert (`assets/themes/scifi/`):**
  - Leicht getöntes, halbtransparentes **Datenpad-Papier** (`rgba(8, 18, 30, 0.74)` + `backdrop-filter: blur(8px) saturate(130%)`, feine Cyan-Lichtkante, dezenter diagonaler Glasglanz).
  - Aktiviert `mode = "laser"` mit Nachglühen, `scifi_hum`-Ambience und dezenten Hover-Glows an Rand-Reitern und Lineal-Knöpfen.

---

## Akzeptanzkriterien (Definition of Done)
- [ ] `sm-theme://` liefert lokale Theme-Grafiken aus Built-in- und Benutzerordnern sicher und ohne `file://`-Sperre aus.
- [ ] Ein 4-Ecken-Rahmen lässt sich in `theme.toml` mit nur 1 oder 2 Grafiken (`mirror` / `rotate`) sauber darstellen.
- [ ] Alle 3+3 Lineal-Knöpfe zeigen den Theme-Rohling mit graviertem Label, lassen sich per Rechtsklick frei mit jedem Befehl belegen und überleben einen Neustart über `settings.toml`.
- [ ] Ein WebP-Sprite-Sheet-Typenhebel animiert flüssig bei 60 FPS (auch bei schnellem Tippen mehrerer Tasten gleichzeitig) und verbraucht im Leerlauf 0 % CPU.
- [ ] Zahnräder drehen sich tipp-gekoppelt im exakten Zähnezahl-Verhältnis (sowohl hinter als auch vor dem Chassis) und kommen im Leerlauf sanft zur Ruhe.
- [ ] Das Sci-Fi-Theme zeigt das halbtransparente Milchglas-Datenpad und den Laser-Strahl samt Nachglühen; der globale Ruhe-Schalter (`Strg+Alt+A`) schaltet alle Effekte sofort stumm.

---

## Explizite Nicht-Ziele für Spec 008
- Kein visuelles Theme-Studio mit Farbwähler-Dialogen (Themes bleiben bewusst schlank und deklarativ in `theme.toml` + `style.css`).
- Keine Änderungen an der Typst-Export-Pipeline oder den Werkstätten aus Spec 007.

---

## Anhang: Asset-Spickzettel für Blender & ImageMagick

| Asset | Dateiname | Empfohlene Größe (HiDPI) | Tipps für Blender |
| :--- | :--- | :--- | :--- |
| **Typenhebel-Sprite** | `typebar_sprite.webp` | 8–10 Frames à `256 × 640 px` nebeneinander | Kamera leicht von oben, `Film → Transparent`. Drehpunkt unten mittig (`x = 50 %`, `y = 92 %`) in jedem Frame fix lassen. |
| **Zahnrad** | `gear_*.webp` | `256 × 256 px` (quadratisch, zentriert) | Weich und frontal beleuchten (keine harten seitlichen Schatten einbacken — den Schatten wirft das Canvas). |
| **Chassis** | `chassis.webp` | `1600 × 260 px` (transparenter Hintergrund) | Sichtfenster für `layer = "behind"`-Zahnräder einfach transparent aussparen. |
| **Lineal-Knopf-Rohling** | `ruler_button.webp` | `96 × 96 px` (rund, transparent) | Ruhige, gleichmäßige Mitte mit leichter Fase am Rand, damit gravierte Symbole klar lesbar bleiben. |
| **Ecken-Grafik** | `corner.webp` | `280 × 280 px` (für oben links ausrichten) | Für `mode = "mirror"` oder `"rotate"` immer als **oben-links**-Ecke rendern; die anderen 3 Ecken erzeugt CSS automatisch. |

**ImageMagick-Einzeiler für das Typenhebel-Sprite-Sheet:**
```bash
magick hebel_*.png +append -quality 90 typebar_sprite.webp
```