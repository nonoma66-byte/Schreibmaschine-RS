# Spec 029: Vereinte Diagramm- & Daten-Werkstatt (Mermaid + Buchdruck-Diagramme via WASM)

* **Status:** Post-v1.0 Entwurf (Pilotmodul auf `svg-kern` / sprachagnostische WASM-Engine)
* **Dateipfad:** `docs/specs/029_diagramm_daten_werkstatt.md`
* **Plugin-ID:** `mermaid` (Ausbau des bestehenden Core-Modals `app/ui/src/ui/diagramModal.js` + `assets/plugins/mermaid/` zur *Diagramm- & Daten-Werkstatt*)
* **Voraussetzung:** `.wasm`-Auslieferung (`application/wasm`) im `sm-plugin`-Protokoll (Spec 028)
* **Bezug zur Verfassung (`GEMINI.md`):** Plaintext-First (lesbare `.typ`-Blöcke), 100 % offline, Vanilla JS + CodeMirror 6, rückstandsfreies Export-Staging (`beforeCompile`).

---

## 1. Ziel & Architektur-Entscheidung

Die bestehende Mermaid-Integration wird zusammen mit dem bereits vorhandenen Core-Modal `app/ui/src/ui/diagramModal.js` (inkl. CSV-/Zwischenablage-Import) nach dem bewährten Vorbild aus der Python-Version zu einer **vereinten Diagramm- & Daten-Werkstatt unter einem Dach** ausgebaut — ohne einen zweiten konkurrierenden Diagramm-Dialog einzuführen. Ein einziger Overlay-Dialog deckt beide Welten ab:

1. **Modus 1 – Struktur & Abläufe (`mermaid.min.js`):**
   Fluss-, Sequenz-, Ablauf-, Baum- und Mindmap-Diagramme bleiben bei lokalem `mermaid.min.js` (kein unnötiger Nachbau von Graph-Layout-Engines).
2. **Modus 2 – Buchdruck-Daten-Diagramme (`buchdiagramm.wasm`):**
   Balken-, gestapelte Balken-, gruppierte Balken-, Pie- und Doughnut-Diagramme werden über ein schlankes, zustandsloses WebAssembly-Modul gerendert, das **echte mathematisch geklippte Vektor-Schraffuren (`<path>`)** statt fehleranfälliger SVG-`<pattern>`-Kacheln erzeugt.

* **Sprach-Agnostik (`blood-lab`-kompatibel):** Die Schnittstelle zwischen `index.js` und `buchdiagramm.wasm` ist ein strikter JSON-über-UTF-8-Vertrag (`JSON rein → SVG-String raus`). Die Engine lässt sich im `blood-lab` auf einem gemeinsamen `svg-kern` entwickeln oder bei Bedarf 1:1 durch Rust-WASM ersetzen.

---

## 2. Das 10-Stufen-Buchdruck-Muster-Set

**Grundregel:** Jedes Balken-, Pie- oder Doughnut-Segment trägt eine geschlossene, scharfe Außenkontur (`0,75–1 pt` in `currentColor`), sodass Schraffuren niemals an Kanten ausfransen und **reines Weiß** als vollwertige Fläche auf dem Papier steht. Bei Pie/Doughnut trennt eine feine Fuge aneinandergrenzende Segmente.

| Nr. | Muster-ID | Bezeichnung | Geometrie / Druckwirkung |
|---|---|---|---|
| **1** | `vollton` | Vollton Schwarz | 100 % K Füllung + Kontur (Hauptkategorie) |
| **2** | `weiss` | Reines Weiß | 0 % Füllung + klarer Rahmen (Maximal-Kontrast / Rest-Kategorie) |
| **3** | `diag-rechts` | Diagonal rechts (weit) | +45°, weiter Abstand (~4–5 pt) |
| **4** | `diag-links` | Diagonal links (eng) | −45°, enger Abstand (~2,5–3 pt) |
| **5** | `wellen` | Wellenlinien (waagerecht) | Sinus-/Bézier-Wellen, direkt an Segmentkante geklippt |
| **6** | `waagerecht` | Waagerecht | 0°, mittlere Dichte |
| **7** | `senkrecht` | Senkrecht | 90°, mittlere Dichte |
| **8** | `kreuz` | Kreuzschraffur | +45° und −45° kombiniert (kräftige dunkle Textur) |
| **9** | `punkte` | Punkt-Raster (Stipple) | Versetzte Punkte im Dreiecksgitter (luftiges Buchdruck-Grau) |
| **10** | `wellen-diag` | Wellenlinien (diagonal) | Gedrehte/dichte Wellen als Reserve-Stufe |

### Buchdruck-Details der Engine
* **Kein `<pattern>`:** Alle Linien, Wellen und Punkte werden mathematisch gegen die Rechteck-Kante bzw. Kreisbogen-Strahlen geklippt und als reine `<path>`-Elemente ausgegeben (100 % PDF/X-3/4-sicher).
* **Freistellungs-Fenster hinter Labels:** Prozent- und Zahlenwerte auf schraffierten Flächen erhalten optional ein kleines weißes Schutzrechteck bzw. ausgesparte Schraffurlinien für perfekte Lesbarkeit.
* **Schriftmetrik-Schätzung:** Da `buchdiagramm.wasm` zustandslos ohne Zugriff auf Font-Binaries rendert, berechnet es Label-Größen und Freistellungs-Fenster über eine konservative Zeichenbreiten-Tabelle + Sicherheitspuffer und nutzt saubere `<tspan>`-Umbrüche.
* **Synchronisierte Legende:** Legenden-Kästchen nutzen exakt dieselbe Strichstärke, Dichte und Geometrie wie das zugehörige Segment.
* **Presets:** *Buchdruck S/W* (Standard, `currentColor`), *Buchdruck + Akzentfarbe*, *Farbe + Schraffur* (barrierefrei für Farbsehschwächen).

---

## 3. Benutzeroberfläche & Daten-Import (Werkstatt-Dialog)

Erreichbar über Befehlspalette (`Strg+P` → *Diagramm- & Daten-Werkstatt*) oder per Klick auf eine bestehende Diagramm-Karte im Editor (Ausbau des bestehenden Modals `app/ui/src/ui/diagramModal.js`):

* **Modus-Umschalter:** `Struktur (Mermaid)` | `Daten (Buchdruck-Diagramm)`.
* **Vorlagen-Auswahl (Daten-Modus):**
  * Balken vertikal (`bar`), Balken horizontal (`bar-h`), Gestapelte Balken (`bar-stacked`), Gruppierte Balken (`bar-grouped`), Kreis (`pie`), Ring (`doughnut`, optional mit Summen-Label im Zentrum).
* **Drei Datenquellen mit einem Klick:**
  1. **Aus Zwischenablage einfügen (Excel / LibreOffice Calc / TSV):** Automatische Erkennung von Trennzeichen (`\t`, `;`, `,`) und deutschen Dezimalkommas (`12,5` → `12.5`).
  2. **Projekt-CSV/TSV verknüpfen (`daten/...`):** Auswahl einer bestehenden Datei aus `<projekt>/daten/` (analog zu `#csv-tabelle(...)`).
  3. **Kompaktes Mini-Raster im Dialog:** Direktes Editieren einzelner Zellen, Hinzufügen/Entfernen von Reihen und Spalten.
* **Gezielte Muster-Auswahl:** Pro Datenreihe bzw. Segment ein kompaktes Dropdown mit Mini-Vorschau der 10 Muster (plus optionale Farbwahl im Farb-Preset).
* **Live-Vorschau:** Verzögerungsfreies SVG-Rendering aus `buchdiagramm.wasm` neben den Einstellungen.

---

## 4. Plaintext-First-Syntax im Manuskript & Export-Staging

Im `.typ`-Manuskript steht ein lesbarer ```` ```chart ````-Block – wahlweise mit verknüpfter CSV-Datei oder eingebetteten Daten:

```text
```chart
typ: doughnut
stil: buchdruck-sw
breite: 75%
unterschrift: "Verteilung der Archivbestände (1820)"
quelle: daten/bestaende_1820.csv
muster: [vollton, weiss, diag-rechts, wellen, punkte]
labels_freistellen: true
```
```

* **Editor-Integration:** `ctx.editor.registerBlockWidget({ language: "chart", ... })` zeigt bei inaktivem Cursor direkt die gerenderte SVG-Karte an; ein Klick öffnet die Werkstatt mit den geladenen Parametern.
* **Export (`beforeCompile`):** Der Vor-Export-Hook rendert alle ```` ```chart ````-Blöcke über `buchdiagramm.wasm` als SVG ins temporäre Staging (`_sm_gen/chart_<n>.svg`) und ersetzt den Block im Staging-Manuskript durch `#figure(image("_sm_gen/chart_<n>.svg", width: ...), caption: [...])`. Das Original-Manuskript bleibt unberührt.
* **EPUB / Dark-Mode:** Im S/W-Modus nutzt das SVG `currentColor` (Konturen/Schraffuren) und `transparent` / Papier-Variable für Weiß-Flächen, sodass E-Reader sauber invertieren können.

---

## 5. WASM-Schnittstelle (ABI)

```text
assets/plugins/mermaid/
├── plugin.toml              # Ausbau zur Diagramm- & Daten-Werkstatt
├── index.js                 # Mermaid-Plugin-Brücke + beforeCompile-Hook (chart & mermaid)
├── mermaid.min.js           # Lokales Mermaid-Bundle
└── buchdiagramm.wasm        # Vektor-Daten-Diagramm-Engine (Blood-WASM / Rust-WASM)
```

`app/ui/src/ui/diagramModal.js` und der `beforeCompile`-Hook laden `buchdiagramm.wasm` über den gemeinsamen Loader `app/ui/src/wasmLoader.js` (`sm-plugin://mermaid/buchdiagramm.wasm`).

### Lineare Speicher-ABI (`buchdiagramm.wasm`)
* `alloc(len: u32) -> u32`
* `dealloc(ptr: u32, len: u32)`
* `render_chart(req_ptr: u32, req_len: u32) -> u64` *(obere 32 Bit = `res_ptr`, untere 32 Bit = `res_len`)*

**JSON-Vertrag:**
* **Request:** `{ "type": "doughnut", "style": "buchdruck-sw", "width": 520, "height": 340, "patterns": ["vollton", "weiss", "wellen"], "clear_label_bg": true, "series": [...] }`
* **Response:** `{ "ok": true, "svg": "<svg xmlns=...>", "warnings": [] }`

---

## 6. Akzeptanzkriterien (Definition of Done)

- [ ] Ein einziger Werkstatt-Dialog vereint Mermaid-Strukturdiagramme und Buchdruck-Datendiagramme.
- [ ] Alle 6 Diagrammtypen (Balken v/h, gestapelt, gruppiert, Pie, Doughnut) und alle 10 Muster (inkl. Wellenlinien & gerahmtem Weiß) rendern ohne SVG-`<pattern>` als reine `<path>`-Vektoren.
- [ ] Zwischenablage-Import (Excel/Calc mit Semikolon/Tab und deutschem Dezimalkomma), Projekt-CSV-Verknüpfung und Mini-Raster funktionieren fehlerfrei.
- [ ] ```` ```chart ````-Blöcke erscheinen im Editor als Live-SVG-Karte und werden beim PDF-/EPUB-Export rückstandsfrei über `_sm_gen/` eingebunden.
- [ ] Bei fehlender oder defekter `buchdiagramm.wasm` bleibt der Mermaid-Modus voll funktionsfähig und die Plugin-Isolation meldet den Fehler sauber.

## 7. Explizite Nicht-Ziele für Spec 029
* Keine Schmuckinitialen, keine Zierrahmen, keine Vignetten (siehe Spec 030).
* Kein Ersatz von `mermaid.min.js` für Fluss- oder Sequenzdiagramme.
* **Abgrenzung zu Spec 025 §2.3:** Balken-, Kreis- und Doughnut-Diagramme aus Projekt-CSVs werden zentral hier in Spec 029 (`buchdiagramm.wasm`) umgesetzt, nicht doppelt als native Typst-Plots in Spec 025.
