# Spec 023 (Post-v1.0): Der Setzkasten & Vektor-Werkstatt (`vtracer`)

**Status:** Post-v1.0 / Konzept  
**Baut auf:** Spec 006 (`ResourceResolver`), Spec 016 (Layout), Spec 017 (Druckvorstufe / CMYK, Pandoc-Export)  
**Ziel:** **Schreibmaschine RS** erhält ein modulares Buchschmuck-System („Der Setzkasten“) für Romane, Prosa und bibliophile Ausgaben sowie eine eingebaute, komplett abhängigkeitsfreie **Rust-Vektor-Werkstatt** auf Basis von `vtracer`. Autoren können Schmuck-Initialen, Szenentrenner, Kapitelaufmacher, lebendige Fußzeilen und eigene handgezeichnete Vignetten gestochen scharf in Print-PDFs **und** federleichte, Dark-Mode-fähige EPUBs einbinden — ohne das Prosa-Typst-Manuskript mit Layout-Code zu belasten.

---

## 1. Deklarative Stil-Pakete („Der Setzkasten“)
Buchschmuck wird strikt vom Manuskript getrennt und als Klartext-Stilpaket (TOML + SVG) organisiert.

### 1.1 Drei-Ebenen-Auflösung (`ResourceResolver`, Spec 006)
1. `<projekt>/setzkasten/<paket>/` (projektspezifischer Buchschmuck)
2. `<data_dir>/setzkasten/<paket>/` (eigene oder nachgeladene Pakete)
3. `assets/setzkasten/<paket>/` (mitgelieferte Basis-Pakete)

### 1.2 Aufbau eines Stil-Pakets
```text
setzkasten/klassischer-buchdruck/
├── paket.toml              # Metadaten, Farben, Zuordnung der Elemente
├── szene.svg               # Szenentrenner (Fleuron)
├── kapitel_kopf.svg        # Optionales Motiv über der Kapitelüberschrift
├── initiale_rahmen.svg     # Zierrahmen für Schmuck-Initialen
├── siegel.svg              # Optionales Siegel für #brief[...]
└── fortschritt.svg         # Optionales Motiv für die wandernde Fußzeile
```

**`paket.toml` (Beispiel):**
```toml
id = "klassischer-buchdruck"
name = "Klassischer Buchdruck"
description = "Feine Linien, Rauten und historische Fleuretten"

[colors]
primary = "#2b2b2b"         # Im Druckvorstufen-Modus automatisch 100 % K (cmyk)
accent = "#8b2626"          # Optionales Akzentrot für Initialen/Fleurons

[elements]
scene_break = "szene.svg"   # Alternativ: "typst:raute" | "typst:sterne"
chapter_head = "kapitel_kopf.svg"
dropcap_frame = "initiale_rahmen.svg"
footer_progress = "fortschritt.svg"
```

### 1.3 Dynamische Farb-Injektion
- SVGs nutzen den Platzhalter `currentColor` (oder `{{primary}}` / `{{accent}}`).
- `universal.typ` ersetzt beim Rendern die Farbe dynamisch aus dem aktiven Preset bzw. `paket.toml` (inkl. CMYK-Umsetzung in der Druckvorstufe) und übergibt den SVG-String direkt über `image(bytes(svg))` an Typst.
- **Mitgelieferte Basis-Pakete:** *Klassischer Buchdruck* (Linien, Rauten, Fleuretten), *Botanik* (feine Zweige/Blätter) und *Lombarden* (historische Rahmen für Initialen).

---

## 2. Prosa-Typst-Bausteine in `assets/templates/universal.typ`
Das Manuskript bleibt zu 95 % reiner Text; für die restlichen 5 % Buchschmuck reichen wenige sprechende Kommandos:

| Befehl im Manuskript | Funktion | Verhalten im Satz |
| :--- | :--- | :--- |
| `#szene` | Szenentrenner | Rendert das aktive Fleuron / SVG aus dem Setzkasten-Paket mit sauberem Vertikalabstand. |
| `#initiale[E]s war...` | Schmuck-Initiale | Setzt den Anfangsbuchstaben als 2–4-zeiligen Drop Cap (mit Textumfluss und optionalem SVG-Rahmen/Hintergrund). Per Preset-Schalter auch automatisch für den ersten Absatz jedes Kapitels aktivierbar. |
| `#brief[...]` | Brief- / Dokumentblock | Eingerückter Block, optional mit feinem Rahmen oder kleinem Siegel-SVG in der Ecke. |
| `#zierkasten[...]` | Gerahmtes Motto / Zitat | Block mit automatisch mitwachsenden Vektor-Eckornamenten. |
| `#vignette("name")` | Inline-Vignette | Winziges Vektor-Symbol mitten im Fließtext (`box` mit `baseline`-Ausrichtung), wandert im Zeilenumbruch mit. |

### 2.1 Kapitelaufmacher & lebendige Fußzeilen (Preset-gesteuert)
Ohne zusätzliche Befehle im Manuskript steuert `projekt.toml` unter `[layout.setzkasten]`:
- **Kapitelaufmacher:** Kapitelzahl im Ornament, Themen-Vignette über der Überschrift oder dezentes Hintergrund-Wasserzeichen.
- **Gerahmte Seitenzahlen:** Seitenzahl eingebettet in feine Vektor-Klammern oder Zierblätter.
- **Seiten-Spiegelung:** Eck-Ornamente in der Fußzeile werden auf geraden (linken) und ungeraden (rechten) Seiten automatisch gespiegelt.
- **Wanderndes Fußzeilen-Motiv (optional):** Berechnet aus `here().page()` und `counter(page).final()` die horizontale Position eines winzigen SVGs (z. B. Schiff, Rabe, Mondphase, Punkt), das von Seite 1 bis zur letzten Seite über die Fußzeile wandert.

---

## 3. Eingebaute Vektor-Werkstatt in Rust (`vtracer`)
Um externe Abhängigkeiten (Inkscape, Potrace) zu vermeiden, wird die reine Rust-Bibliothek **`vtracer`** (bzw. `visioncortex`) direkt in `crates/sm-core` eingebunden.

### 3.1 Unterstützte Konvertierungs-Modi
1. **Schwarz/Weiß (Tusche, Fineliner, Holzschnitt, Unterschrift):**
   - Entfernt weißen/hellen Papierhintergrund über einstellbaren Schwellwert.
   - Erzeugt ein einfarbiges, pfadoptimiertes SVG und setzt standardmäßig `fill="currentColor"`.
2. **Zweifarbig (z. B. Schwarz/Rot für historische Drucke & Faksimile-Absätze):**
   - Reduziert Scans (etwa historische Titelblätter, Rubrizierungen oder ganze mittelalterliche Textabsätze) auf zwei saubere Vektor-Ebenen (Schwarz + Rubrikrot).
3. **Farbig (reduzierte Palette):**
   - Einstellbare Farbanzahl (z. B. 3–8 Farben) für einfache Illustrationen, Wappen oder Skizzen.

### 3.2 Backend-Commands (`app/src-tauri`)
- `vectorize_preview(source_path, options)` → gibt optimierten SVG-String sowie Originalgröße vs. SVG-Größe (in KB) zurück.
- `vectorize_save(source_path, target_rel_path, options)` → speichert das fertige `.svg` in `<projekt>/bilder/vektoren/` oder direkt in ein eigenes Setzkasten-Paket unter `<projekt>/setzkasten/`.

### 3.3 UI-Werkstatt (Overlay-Modal / Sub-Tab in „Werkstätten“)
- Drag & Drop von Fotos/Scans (`.png`, `.jpg`, `.webp`).
- Split-Vorschau (Original vs. Vektor-SVG, inklusive **Dark-Mode-Testschalter**, um die `currentColor`-Umkehrung sofort zu prüfen).
- Schlanke Regler: Modus (S/W · Zweifarbig · Farbe), Schwellwert, Detailgrad/Glättung, Dateigrößen-Anzeige.
- 1-Klick-Aktionen: *„Als Bild einfügen“*, *„Als Szenentrenner speichern“*, *„Als Unterschrift speichern“*.

---

## 4. Editor-Integration (CodeMirror 6) & Dual-Export
- **Ruhiges Papier:** `#szene` wird im Editor als dezente zentrierte Trennlinie/Vignette dargestellt; `#vignette(...)` als kleines Inline-Symbol.
- **EPUB- & HTML-Kompatibilität (`target() == "html"`):**
  - Vektorisierte S/W-Grafiken mit `fill="currentColor"` invertieren auf E-Readern (Kindle, Tolino) im Nachtmodus automatisch ohne weißen Hintergrundkasten.
  - Die wandernde Fußzeile und reine Druck-Eckornamente werden im HTML/EPUB-Target sauber ausgeblendet.

---

## 5. Projekt-Schriftarten-Auswahl (Überschriften & Fließtext)
* **Getrennte Schriftwahl in den Projekteinstellungen (`projekt.toml`):** Autoren können unabhängig voneinander eine **Überschriften-Schrift (`heading_font`)** und eine **Fließtext-Schrift (`body_font`)** festlegen (jeweils inkl. sauberer Fallback-Kette).
* **Offline-Quellen mit Live-Schriftprobe:** Auswahl aus installierten System-Schriften, eingebetteten Typst-Standardschriften und optionalen projektlokalen Fonts (`<projekt>/fonts/` über `ResourceResolver`, Spec 006).
* **Saubere Trennung vom Manuskript:** `universal.typ` setzt `#show heading: set text(font: ...)` und `#set text(font: ...)` zentral per `sys.inputs.config` — die `.typ`-Manuskripte bleiben vollständig frei von Layout-Code.

---

## Akzeptanzkriterien (Definition of Done)
- [ ] Stil-Pakete werden über `ResourceResolver` aus den 3 Ebenen geladen und lassen sich pro Projekt in `projekt.toml` umschalten, ohne eine Zeile im Manuskript zu ändern.
- [ ] `#szene`, `#initiale[...]`, `#brief[...]`, `#zierkasten[...]` und `#vignette(...)` rendern fehlerfrei im PDF-Export und nutzen die Farben des aktiven Pakets.
- [ ] Das wandernde Fußzeilen-Motiv positioniert sich korrekt proportional zur Seitenzahl.
- [ ] `vtracer` vektorisiert S/W-Zeichnungen und zweifarbige Schwarz/Rot-Scans komplett offline in Rust ohne externe Binaries.
- [ ] Erzeugte S/W-SVGs nutzen `currentColor` und bestehen den Dark-Mode-Test im EPUB-/HTML-Export.
- [ ] Projekt-Schriftarten für Überschriften (`heading_font`) und Fließtext (`body_font`) lassen sich getrennt in `projekt.toml` wählen (System-, eingebettete und `<projekt>/fonts/`-Schriften) und wirken direkt in `universal.typ`.

## Explizite Nicht-Ziele für Spec 023
- Keine Vektorisierung von Fotos (UI weist bei fotorealistischen Bildern dezent auf WebP/JPG hin).
- Kein integrierter freier SVG-Zeicheneditor (dafür bleiben Inkscape/Affinity zuständig).
- Marginalien-Spalte, Randglossar und historische Text-Bausteine folgen getrennt in **Spec 024**.
