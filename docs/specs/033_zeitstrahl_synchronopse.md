# Spec 033: Zeitstrahl- & Synchronopse-Werkstatt (`zeitstrahl.wasm`)

* **Status:** Post-v1.0 Entwurf (Geometrie-Modul auf `svg-kern` / sprachagnostische WASM-Engine)
* **Dateipfad:** `docs/specs/033_zeitstrahl_synchronopse.md`
* **Plugin-ID:** `zeitstrahl` (`assets/plugins/zeitstrahl/`)
* **Voraussetzung:** `.wasm`-Auslieferung (`application/wasm`) im `sm-plugin`-Protokoll (Spec 028)
* **Bezug zur Verfassung (`GEMINI.md`):** Plaintext-First (lesbare `.typ`-Blöcke), 100 % offline, Vanilla JS + CodeMirror 6, rückstandsfreies Export-Staging (`beforeCompile`), PDF/X-tauglicher Buchdruck (`currentColor` / `100 % K`).

---

## 1. Ziel & Architektur-Entscheidung

Für Geschichtsbücher, Biografien, Jahrbücher und Romane mit mehreren Handlungssträngen entsteht eine eigenständige **Zeitstrahl- & Synchronopse-Werkstatt**. Die Layout- und Geometrie-Berechnung übernimmt das kompakte, zustandslose WebAssembly-Modul **`zeitstrahl.wasm`** (im `blood-lab` auf demselben `svg-kern` entwickelt wie Spec 029/030, jederzeit 1:1 durch Rust-WASM austauschbar).

* **Deterministisches Buchsatz-Layout:** Exakte Koordinaten, kollisionsfreies Ausweichen von Textboxen und echte Buchdruck-Schraffuren für Epochen-Bänder – ohne SVG-`<pattern>`-Risiko.
* **Eigenständige Werkstatt:** Eigener Overlay-Dialog, erreichbar über Befehlspalette (`Strg+P` → *Zeitstrahl-Werkstatt*), Klick auf eine bestehende Zeitstrahl-Karte im Editor oder den Knopf *„Zeitstrahl erzeugen“* direkt im TaxoLang-Notizkasten (Spec 014).
* **Abgrenzung zu Spec 024 §1.4:** `#zeit(...)` aus Spec 024 ist ein fließtextbegleitender *Rand-Zeitstrahl in der Marginalienspalte*. Spec 033 ergänzt dies als eigenständige *Block-Grafik bzw. 2-Spur-Synchronopse* (```` ```zeitstrahl ````) für Kapitelübersichten und Vergleiche.

---

## 2. Drei Buchsatz-Layouts (inkl. 2-Spur-Synchronopse)

1. **Vertikal (`vertikal`, Standard für den Buchsatz):**
   Läuft von oben nach unten im normalen Satzspiegel. Links sitzen optionale Epochen-Bänder (mit Buchdruck-Schraffuren), in der Mitte die Zeitachse, rechts die Ereigniskarten mit sauberen Führungslinien.
2. **Horizontal (`horizontal`):**
   Klassischer Quer-Zeitstrahl – ideal für kurze Zeiträume, Übersichten oder Querformat-Seiten (`orientation = "landscape"` im Buch-Bauplan).
3. **2-Spur-Synchronopse (`synchronopse`):**
   Zwei parallele, unabhängig benannte Spuren an einer gemeinsamen Mittelachse – im Geschichtsbuch z. B. links *Reichs-/Weltgeschichte* und rechts *Anhalt-Dessau / Fürst Franz*, im Roman *Handlungsstrang A* gegen *Handlungsstrang B*.

* **Mehrseiten-Hinweis (Satzspiegel-Grenze):** Da `#figure(image(...))` in Typst nicht über Seiten umbricht, zeigt die Werkstatt bei langen vertikalen Zeitstrahlen (ab ca. 20–25 Einträgen bzw. geschätzter Überschreitung der Seitenhöhe) eine dezente Höhen-Warnung mit Empfehlung auf den Modus `kompakt` oder eine Aufteilung in zwei ```` ```zeitstrahl ````-Blöcke.

---

## 3. Historische & literarische Zeitangaben

Der integrierte Zeit-Parser versteht sowohl historische als auch fiktionale Zeitachsen:
* **Exakte Daten & Jahre:** `1795`, `12. Mai 1819`, `1819-05-12`
* **Spannen (Epochen-Balken):** `1763–1768`, `1740–1817`
* **Unscharfe Angaben:** `um 1765`, `vor 1500`, `nach 1806`, `18./19. Jh.` (visuell durch weiche/gestrichelte Enden markiert)
* **Relative Roman-Achsen:** `Tag 1`, `Woche 3`, `Kapitel 4`
* **Zwei Skalen-Modi:**
  * `proportional`: Echte zeitliche Abstände mit automatischer **Achsen-Unterbrechung (`//`)** bei großen Sprüngen (z. B. `1524 // 1758`).
  * `kompakt`: Gleichmäßige Abstände für dichte Ereignisfolgen.

---

## 4. Datenquellen & Plaintext-First-Syntax

Drei Datenquellen stehen in der Werkstatt bereit:
1. **Direkter ```` ```zeitstrahl ````-Block im Manuskript** (Plaintext-First).
2. **Verknüpfte Projekt-CSV/TSV** aus `<projekt>/daten/`.
3. **TaxoLang-Brücke:** 1-Klick-Ausleitung aus `<projekt>/taxo/` (filterbar nach Datumsfeld, Kategorien und Tags).

```text
```zeitstrahl
layout: synchronopse
skala: proportional
stil: buchdruck-sw
spur_links: "Europa & Reich"
spur_rechts: "Anhalt-Dessau"
breite: 100%
unterschrift: "Fürst Franz im europäischen Kontext (1758–1817)"
---
1758 | rechts | Regierungsantritt | Leopold III. Friedrich Franz
1763–1768 | rechts | Grand Tour | Italien, Frankreich & England [epoche: diag-rechts]
1789 | links | Französische Revolution | Sturm auf die Bastille
1806 | links | Schlacht bei Jena | Napoleon in Dessau
```
```

* **Editor-Widget:** `ctx.editor.registerBlockWidget({ language: "zeitstrahl", ... })` zeigt die gerenderte SVG-Grafik live im Papierblatt; ein Klick öffnet die Werkstatt.
* **Export (`beforeCompile`):** Rendert das SVG rückstandsfrei nach `_sm_gen/zeitstrahl_<n>.svg` und bindet es als `#figure(image(...), caption: [...])` ein. Im EPUB-Export sorgt `currentColor` für saubere Dark-Mode-Invertierung.

---

## 5. WASM-Schnittstelle (ABI) & Property-Test-Invarianten

```text
assets/plugins/zeitstrahl/
├── plugin.toml
├── index.js                 # Zeitstrahl-Werkstatt, Live-Vorschau, TaxoLang-Import & Staging-Hook
└── zeitstrahl.wasm          # Layout- & SVG-Engine (Blood-WASM / Rust-WASM)
```

### Lineare Speicher-ABI (`zeitstrahl.wasm`)
Das Plugin lädt `zeitstrahl.wasm` über den gemeinsamen Loader `app/ui/src/wasmLoader.js` (aus Spec 028, via `sm-plugin://zeitstrahl/zeitstrahl.wasm`):
* `alloc(len: u32) -> u32`
* `dealloc(ptr: u32, len: u32)`
* `render_timeline(req_ptr: u32, req_len: u32) -> u64`

### Schriftmetrik-Schätzung
Da `zeitstrahl.wasm` zustandslos ohne Zugriff auf die Font-Binaries der späteren Buchschrift rendert, beruht die Kollisionsfreiheits-Invariante (`intersect(box_i, box_j) == false`) auf einer konservativen Zeichenbreiten-Tabelle + Sicherheitspuffer und deterministischem Zeilenumbruch per `<tspan>`.

### Formale Property-Test-Invarianten (im `blood-lab`)
1. **Überlappungsfreiheit:** Keine zwei gerenderten Ereignis-Textboxen überschneiden sich (`intersect(box_i, box_j) == false`).
2. **ViewBox-Treue:** Sämtliche Pfade, Achsen und Textboxen liegen strikt innerhalb der deklarierten `viewBox`.
3. **Chronologische Monotonie:** Ereignisse erscheinen streng in aufsteigender Zeitfolge; keine `NaN`-Koordinaten bei identischen Daten oder Einzel-Ereignissen.

---

## 6. Akzeptanzkriterien (Definition of Done)

- [ ] Eigenständige Zeitstrahl-Werkstatt erreichbar über `Strg+P`, Klick auf Block-Widget und TaxoLang-Notizkasten.
- [ ] Alle drei Layouts (`vertikal`, `horizontal`, `synchronopse`) sowie `proportional` (mit `//`-Unterbrechung) und `kompakt` rendern als reine `<path>`-SVGs.
- [ ] Epochen-Bänder nutzen Buchdruck-Schraffuren ohne SVG-`<pattern>`.
- [ ] ```` ```zeitstrahl ````-Blöcke werden über `beforeCompile` rückstandsfrei in PDF und EPUB eingebunden.
- [ ] Alle drei Property-Test-Invarianten laufen grün durch.

## 7. Explizite Nicht-Ziele für Spec 033
* Keine fließtextbegleitenden Rand-Zeitstrahlen in der Marginalienspalte (dafür existiert `#zeit(...)` in Spec 024 §1.4).
* Kein automatisches Mehrseiten-Splitting eines einzelnen Zeitstrahl-SVGs in v1 (stattdessen Höhen-Warnung + manuelle Aufteilung in zwei Blöcke).
* Keine Stammbäume oder Familienbeziehungen (siehe Spec 034).
* Keine interaktiven Web-Animationen (Fokus liegt auf druckreifem Vektor-Buchsatz).
