# Spec 026: 3D-Mechanik-Plugin, Sci-Fi-Effekte & Schreibtisch-Atmosphäre

- **Status:** Post-v1.0 Entwurf
- **Dateipfad:** `docs/specs/026_3d_typenhebel_plugin.md`
- **Plugin-ID:** `typenhebel-3d` (`assets/plugins/typenhebel-3d/` bzw. Benutzer-Override in `<data_dir>/plugins/typenhebel-3d/`)
- **Abhängigkeiten:** Plugin-API v3.0 (Spec 002), Material-Theming (Spec 008), Schreibtisch & Mechanik (Spec 009)

---

## 1. Ziel & Architektur-Entscheidung

Schreibmaschine RS erhält ein optionales, 100 % offline lauffähiges **3D-Mechanik-Plugin**, das beim Schreiben das haptische Gefühl einer echten Schreibmaschine (bzw. einer futuristischen Konsole) erzeugt – ohne den Editor-Kern zu belasten und jederzeit für ruhiges Korrigieren abschaltbar. Ergänzt wird dies um **vollflächige Hintergrundbilder** und eine **satinierte Plexiglas-Papiervariante** mit automatischem Kontrastschutz.

- **Hybrides UI-Layering:** Statische Gehäuse-, Lineal- und Deko-Elemente bleiben scharfe 2D-SVGs/CSS-Ebenen. Ausschließlich bewegliche mechanische Teile (primär der Typenhebel bzw. im Sci-Fi-Theme der Laser-Emitter/Gyroskop-Ringe) werden über ein transparentes Three.js-`<canvas>` (`alpha: true`, `pointer-events: none`) deckungsgleich über das Papier gelegt.
- **Ein Basis-Mesh statt 26 Einzelteile:** Über den **Sculta-MCP-Server** wird ein einzelner parametrischer Typenhebel (`typebar.glb`) erzeugt. Mehrfach-Hebel (Fächer-Modus) entstehen im Plugin durch leichtgewichtiges Klonen (`mesh.clone()`) desselben Meshes.
- **Theme-Material statt gerenderter Sprites:** Statt für jedes Theme neue WebP-Sprite-Sheets zu rendern, färbt Three.js dasselbe `.glb`-Mesh dynamisch über `MeshStandardMaterial` (Farbe, `metalness`, `roughness`) passend zum aktiven Theme ein.

---

## 2. Backend-Erweiterung (`app/src-tauri`)

Minimaler Eingriff im Rust-Protokollhandler (`protocol.rs`):
- **MIME-Type freischalten:** In den Custom-Protokollen `sm-plugin` und `sm-theme` wird die Dateiendung `.glb` mit dem MIME-Type `model/gltf-binary` ausgeliefert (inkl. bestehendem Path-Traversal-Schutz).
- **Konfiguration:** Keine neuen Rust-Crates und keine neuen Tauri-Commands nötig; Plugin-Einstellungen laufen regulär über `read_plugin_config("typenhebel-3d")` / `write_plugin_config(...)` in `<data_dir>/plugin_configs/typenhebel-3d.toml`.

---

## 3. Plugin-Struktur & Offline-Bundling

```text
assets/plugins/typenhebel-3d/
├── plugin.toml              # Metadaten (id, name, version, default_enabled = false)
├── index.js                 # ES-Modul: register(ctx) & cleanup()
├── vendor/
│   ├── three.module.min.js  # Lokales Offline-Bundle (kein CDN!)
│   ├── GLTFLoader.js
│   └── RoomEnvironment.js   # Prozedurale Reflexionsumgebung für Metallglanz
└── models/
    ├── typebar.glb          # Parametrischer Typenhebel-Rohling (aus Sculta-MCP)
    └── scifi_emitter.glb    # Optional: Sci-Fi-Laser-Emitter / Gyroskop-Ringe
```

---

## 4. Technische Vorgaben für Code & Rendering

1. **Lazy Loading:** Three.js, `GLTFLoader` und `.glb`-Assets werden erst per dynamischem `import()` geladen, wenn das Plugin tatsächlich aktiviert ist. Im deaktivierten Zustand entstehen 0 KB RAM- und 0 ms Startzeit-Overhead.
2. **Passgenaue Kamera (`OrthographicCamera`):** Das `<canvas>` sitzt im selben positionierten Container wie Papier/Chassis. Eine `OrthographicCamera` in Kombination mit einem `ResizeObserver` verhindert perspektivische Drift beim Ändern der Fenstergröße.
3. **On-Demand-Rendering (0 % Idle-Last):**
   - Es darf **keine** dauerhafte 60-FPS-Endlosschleife (`requestAnimationFrame`) laufen.
   - Ein Tastendruck startet den Render-Loop für die Dauer der Animation (~50 ms Anschlag + ~90 ms Rückfederung per Easing-Kurve).
   - Sobald alle beweglichen Teile wieder in Ruhelage sind, stoppt die Schleife vollständig (0 % GPU-/CPU-Last im Ruhezustand).
4. **Passive Event-Isolation:** Tastatur-Listener arbeiten rein passiv (`{ passive: true }`, **kein** `e.preventDefault()`), damit CodeMirror 6, IME-Eingaben und Tastenkürzel völlig unberührt bleiben.
5. **Metall-Beleuchtung ohne HDRI-Ballast:** Beim Initialisieren erzeugt das Plugin einmalig eine winzige `PMREMGenerator`-Environment-Map über `RoomEnvironment` plus ein dezentes gerichtetes Schreibtisch-Licht. So glänzen Messing, Stahl und Chrom plastisch statt grau/flach.
6. **Sauberes `cleanup()`:** Beim Deaktivieren oder Live-Neuladen des Plugins werden alle Event-Listener, `ResizeObserver`, Three.js-Geometrien, Materialien, `PMREMGenerator`, der WebGL-Kontext (`renderer.dispose()`) sowie das `<canvas>` rückstandslos entfernt.

---

## 5. Abschaltbarkeit & Korrektur-Auto-Pause

Die 3D-Mechanik darf beim Lektorieren und Korrigieren niemals im Weg sein:
- **Globaler Ruhe-Schalter (`Strg+Alt+A`):** Koppelt direkt an den bestehenden Atmosphäre-Umschalter (*Ton, Ambience, Mechanik stummschalten*).
- **Schnell-Aus im Drawer:** Ein eigener Schalter im *Ton & Ruhe*-Drawer schaltet die 3D-Ebene sofort stumm und blendet das `<canvas>` aus.
- **Auto-Pause im Korrekturmodus (konfigurierbar, Standard: an):**
  - Sobald der rechte Lektorats-Drawer geöffnet ist, pausiert die 3D-Mechanik automatisch.
  - Bei schnellen Lösch-/Korrektur-Serien (`Backspace` / `Delete`) bleibt der Hebel bzw. Laser ruhig, damit nichts vor dem Cursor flackert.
- **Barrierefreiheit:** Bei aktiver App-Option *„Reduzierte UI-Effekte“* oder `prefers-reduced-motion: reduce` pausiert das Plugin automatisch.

---

## 6. Theme-Anbindung & Modi (`theme.toml`)

Themes können den 3D-Modus deklarativ über `[mechanics_3d]` steuern. Fehlt der Abschnitt, greift ein schlichter Fallback (brünierter Stahl, Einzelschläger) bzw. die Plugin-Konfiguration.

### 6.1 Klassische Schreibmaschine & Steampunk
```toml
[mechanics_3d]
style = "typebar"        # "typebar" | "scifi"
mode = "fan"             # "single" (folgt Cursor) | "fan" (Fächer aus 9–13 Hebeln)
color = "#c59b38"        # Messing (#c59b38), brünierter Stahl (#4a4f55), Chrom (#d8dde2)
head_color = "#2b2b2b"   # dunklere Tintenpatina am Typenkopf
metalness = 0.85
roughness = 0.28
```
*Optionale spätere Erweiterungen (streng ereignisgesteuert, 0 % Idle-Last):* Farbbandspulen (drehen pro Taste), Zahnräder / Schrittschaltwerk (klicken pro Taste um einen Zahn weiter, exakte Übersetzung per `winkel * (z1 / z2)`), Wagenrücklaufhebel & Randglocke (bei `Enter` / Zeilenende).

### 6.2 Sci-Fi-Modus (Roter Laser & Gyroskop-Ringe)
```toml
[mechanics_3d]
style = "scifi"
laser_color = "#e11d48"  # Scharfer roter Laser als Kontrast zum blauen Sci-Fi-Theme
laser_pulse_ms = 40      # Kurzer, präziser Lichtimpuls pro Tastendruck
gyro_rings = true        # Konzentrische Kardan-/Gyroskop-Ringe in der Gehäuse-Ecke
```
- **Roter Laser-Emitter:** Ein schwebender, kantiger 3D-Projektor am Papierrand gleitet mit dem Cursor mit und sendet pro Tastendruck einen kurzen, scharfen roten Lichtimpuls (`#e11d48` / `#ff1e42`) auf die Schreibstelle. Der Rot-Kontrast bleibt sowohl auf dunklem Milchglas als auch auf hellem Plexiglas glasklar sichtbar.
- **Gyroskop- / Kardan-Ringe:** Zwei bis drei hauchdünne konzentrische Ringe in der Bildschirmecke erhalten pro Tastendruck einen kleinen magnetischen Drehimpuls; bei `Enter` richten sie sich kurz synchron aus und kommen sofort wieder zur Ruhe (0 % Idle-Last).

---

## 7. Vollflächige Hintergrundbilder & Satiniertes Plexiglas

### 7.1 Vollflächige Hintergrundbilder (Theme & Nutzer-Override)
- **Theme-Hintergrund:** Jedes Theme kann über `sm-theme://` ein eigenes vollflächiges Hintergrundbild (`bg.webp` / `bg.jpg`, z. B. Walnussholz, Sternenkarte, Messing-Werkbank) einbinden:
  ```css
  body {
    background-image: url("sm-theme://<id>/bg.webp");
    background-size: cover;
    background-position: center;
    background-attachment: fixed;
  }
  ```
- **Individuelles Nutzerbild:** In den Einstellungen / im Theme-Studio kann optional ein eigenes Bild aus dem Dateisystem als Override gewählt werden.
- **Lesbarkeits-Schicht:** Ein reiner CSS-Overlay-Layer ermöglicht eine dezente, einstellbare Abdunklung/Vignette (und optional leichten Blur) über dem Hintergrundbild, damit das Papierblatt ruhig im Vordergrund bleibt.

### 7.2 Satiniertes Plexiglas („Frosted Acrylic“) & Auto-Kontrast
Ergänzend zum dunklen Milchglas (Nacht-Brücke) erhält das Sci-Fi-Theme eine helle, transluzente Papier-Variante im Look einer **angerauten Plexiglasscheibe** (Tages-Konsole):
- **CSS-Materialität:**
  - Kühle, halbtransparente Grundfläche: `background: rgba(236, 244, 252, 0.78);`
  - Weichzeichner für den durchschimmernden Hintergrund: `backdrop-filter: blur(18px) saturate(130%);`
  - Angeraute Haptik: Ultrafeine Inline-SVG-Rauschtextur (`opacity: ~0.04`) plus feine, lichtfangende Kante (`border: 1px solid rgba(255, 255, 255, 0.55)`).
- **Ruhe-Fallback:** Bei aktiviertem *„Reduzierte UI-Effekte“* wird `backdrop-filter` automatisch deaktiviert und die Deckkraft auf `0.96` erhöht (GPU-Schonung & maximaler Kontrast).
- **Flexibler Kontrast für Text & Cursor:**
  - Standard auf hellem Plexiglas: Text in tiefem Nachtblau/Anthrazit (`#0f172a`), Cursor dunkel oder als feiner roter Strich passend zum Laser (`#e11d48`).
  - **WCAG-Auto-Kontrast:** Werden Papierfarbe oder Deckkraft vom Nutzer angepasst, berechnet das Frontend über die effektive Luminanz automatisch, ob `--text-main` und `--caret-color` auf dunkel oder hell umschalten müssen.

---

## 8. Rohling-Entwurf (`typebar.glb`) & Sculta-MCP-Prompt

### Konstruktions-Spezifikation (glTF-Standard)
- **Einheiten:** 1 Einheit = 1 Meter; Gesamtlänge: `0.120 m` (120 mm).
- **Achsen:** `+X` rechts, `+Y` oben (Richtung Papier/Walze), `+Z` vorne (Richtung Nutzer/Kamera).
- **Pivot-Punkt:** Exakt im lokalen Ursprung `(0, 0, 0)` in der Mitte des Gelenkauges.
- **Bewegungsrichtung:**
  - Ruhelage (`rotation.x = 0`): Hebel liegt nach vorne entlang `+Z`.
  - Anschlag (`rotation.x = -1.45 rad` ≈ `-83°`): Hebel schwenkt um die lokale X-Achse nach oben (`+Y`) gegen die Schreibzeile.
- **Mesh-Hierarchie:**
  - `typebar_root` (Empty/Group bei `(0, 0, 0)`)
    - `typebar_arm` (Gelenkauge + schlanker, leicht verjüngter Hebelschaft)
    - `typebar_head` (abgeschrägter Typenkopf / Type Slug am distalen Ende)
- **Polygon-Budget:** Maximal ~1.200–1.500 Dreiecke, saubere Bevels für Lichtkanten, keine eingebetteten Texturen.

### Direkt nutzbarer Prompt für den Sculta-MCP-Server
> Erstelle parametrisch einen einzelnen, klassischen Schreibmaschinen-Typenhebel als `.glb` (`typebar.glb`) nach glTF-Standard (Y-up, 1 Einheit = 1 Meter) mit folgender exakter Geometrie:
>
> 1. **Root & Pivot:** Lege eine Root-Gruppe `typebar_root` exakt auf den Ursprung `(0, 0, 0)` an. Die Rotationsachse für den Anschlag ist die lokale **X-Achse**.
> 2. **Gelenkauge (`typebar_arm`, Teil 1):** Ein kleiner Zylinder entlang der X-Achse, zentriert exakt auf `(0, 0, 0)`, Außendurchmesser `0.008 m`, Breite entlang X `0.003 m`, mit einer zentralen Achsbohrung (Durchmesser `0.0035 m`).
> 3. **Hebelschaft (`typebar_arm`, Teil 2):** Ein schlankes Flachprofil, das nahtlos am Gelenkauge ansetzt und sich in Ruhelage entlang der positiven **+Z-Achse** bis `z = 0.112 m` erstreckt. Breite entlang X: `0.0018 m` (konstant flach), Höhe entlang Y verjüngt sich von `0.006 m` am Gelenk auf `0.0035 m` kurz vor dem Kopf. Leichter klassischer Bogen/Knick nach oben (`+Y` ca. `0.008 m` bei `z = 0.085 m`). Alle Längskanten mit einem feinen Bevel (`0.0003 m`) für metallische Glanzlichter versehen. Vereinige Gelenkauge und Schaft zu einem sauberen Mesh namens `typebar_arm`.
> 4. **Typenkopf / Type Slug (`typebar_head`):** Ein separates Mesh am distalen Ende bei `z = 0.112 m` bis `0.120 m`, leicht nach oben angewinkelt (ca. `12°`), Breite entlang X `0.0045 m`, Höhe entlang Y `0.011 m`, Tiefe entlang Z `0.004 m`, mit feinen Fasen an den Kanten und zwei angedeuteten, leicht erhabenen Typen-Blöcken (Groß-/Kleinbuchstaben-Sockel) auf der dem Papier zugewandten Seite, so ausgerichtet, dass sie bei `rotation.x = -83°` plan nach `-Z` aufs Papier treffen.
> 5. **Export-Vorgaben:** Keine eingebetteten Bildtexturen, zwei neutrale PBR-Platzhalter-Materialien (`mat_arm`, `mat_head`), sauber berechnete Normalen, Gesamt-Polygonzahl unter 1.500 Dreiecken, alle Transformationen angewendet (Scale `1, 1, 1`), Pivot bleibt exakt bei `(0, 0, 0)`.

---

## 9. Akzeptanzkriterien (Definition of Done)

- [ ] `sm-plugin` und `sm-theme` liefern `.glb`-Dateien sauber mit `model/gltf-binary` aus.
- [ ] Das Plugin lässt sich im Plugin-Manager ohne Neustart aktivieren/deaktivieren; nach Deaktivierung existieren keine offenen WebGL-Kontexte oder `<canvas>`-Reste.
- [ ] Typenhebel (Klassisch) und roter Laser/Gyroskop (Sci-Fi) reagieren verzögerungsfrei auf Tastendrücke, ohne Texteingabe, IME oder Shortcuts zu beeinflussen.
- [ ] Im Ruhezustand (> 200 ms nach letztem Tastendruck) finden 0 `requestAnimationFrame`-Aufrufe statt (0 % Idle-Last).
- [ ] Auto-Pause im Korrekturmodus (Lektorats-Drawer offen oder `Backspace`/`Delete`-Serien) sowie `Strg+Alt+A` und *„Reduzierte UI-Effekte“* schalten die 3D-Animation zuverlässig stumm.
- [ ] Vollflächige Hintergrundbilder (Theme & Nutzer-Override) funktionieren inklusive einstellbarer Abdunklung/Vignette.
- [ ] Die helle Plexiglas-Papiervariante im Sci-Fi-Theme stellt Text und Cursor über den Auto-Kontrast jederzeit gut lesbar dar und fällt bei reduzierten UI-Effekten sauber auf hohe Deckkraft zurück.

## 10. Explizite Nicht-Ziele für Spec 026

- Keine vollständige 3D-Schreibmaschine (Gehäuse und statische Deko bleiben 2D-SVG/CSS).
- Keine 26 individuell modellierten Hebel im `.glb`-Asset.
- Kein eigener 3D-Asset-Editor innerhalb der App.