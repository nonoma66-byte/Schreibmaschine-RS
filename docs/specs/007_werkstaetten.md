# Spec 007: Werkstätten — Interaktive Diagramme, Tabellen 2.0 & Formel-Editor

**Status:** Bereit zur Umsetzung  
**Baut auf:** Spec 001–006 (`sm-core`, `sm-typst`, Plugin-API v3.0, rechte Werkbank)  
**Ziel:** Autoren erhalten drei vollwertige, ablenkungsarme Werkstätten für **Diagramme**, **Tabellen** und **Formeln** — vollständig offline, auf Basis von reinem **Prosa-Typst** und **Standard-Mermaid**. Alle drei Werkstätten werden unter **einem einzigen rechten Rand-Reiter („Werkstätten“)** gebündelt und lassen sich zusätzlich direkt per Klick auf Karten im Editor öffnen.

---

## 1. Einheitlicher Rand-Reiter „Werkstätten“ (`app/ui/src/`)
- **Ein Reiter statt drei:** Registrierung eines einzelnen rechten Overlay-Drawers **„Werkstätten“** mit drei kompakten Unter-Tabs (*Diagramme*, *Tabellen*, *Formeln*).
- **Zweistufige Bedienung:**
  - Kurze Aktionen, Vorlagen und der Formel-/Diagramm-Schnellstart funktionieren direkt im Drawer.
  - Für breite Tabellen oder den Diagramm-Daten-Editor öffnet sich ein kompakter, zentrierter Overlay-Dialog (per `Esc` schließbar), der nach dem Übernehmen den Block sauber an der Cursorposition einfügt oder in-place aktualisiert.

---

## 2. Interaktive Mermaid- & Daten-Diagramm-Werkstatt (`assets/plugins/mermaid/`)
Ausbau des bestehenden Offline-Mermaid-Plugins (v11.17.2) aus Spec 002:
- **Kopf-Leiste direkt an jeder Mermaid-Karte:**
  - Dezente Hover-/Kopf-Buttons am oberen Rand jeder Diagramm-Karte im Editor: **[Bearbeiten]** (öffnet Werkstatt), **Stil-Dropdown**, **[`</>` Code]**.
- **Plaintext-Metadaten im Mermaid-Kopf:**
  - Optionen werden als valide Mermaid-Kommentarzeile am Anfang des Codeblocks gespeichert (bleibt zu 100 % kompatibel mit jedem externen Mermaid-Viewer):
    ```mermaid
    %% sm: style=schraffur-sw width=85% caption="Umsatzentwicklung"
    ```
  - Der `beforeCompile`-Export-Hook übernimmt `width` und `caption` direkt in `#figure(image(...), caption: [...])`.
- **Stile & drucktaugliche Schraffuren (SVG-Post-Processor):**
  - Auswahl zwischen Farb-Stilen (*Standard*, *Neutral/Grau*, *Pastell*, *Kontrast*) und einem speziellen **Schwarzweiß-Schraffur-Stil (`schraffur-sw`)** für den Buchdruck.
  - Ein kleiner SVG-Post-Processor injiziert `<defs><pattern>...</pattern></defs>` (diagonale Linien, Kreuzschraffur, Punkte, waagerechte Linien) in die Flächen-/Balken-Füllungen des generierten SVGs — identisch in der Live-Vorschau und im exportierten PDF.
- **Kleiner Daten-Editor & CSV/TSV-Zwischenablage:**
  - Integriertes, editierbares Mini-Tabellenraster (Spalten/Zeilen hinzufügen, Werte direkt eintippen) in der Diagramm-Werkstatt.
  - Button **„Aus Zwischenablage (CSV/TSV) einfügen“** erkennt Tabulator, Semikolon oder Komma automatisch und füllt das Raster.
  - Auswahl des Diagrammtyps (*Balkendiagramm*, *Liniendiagramm*, *Kreisdiagramm*) erzeugt daraus direkt sauberes Mermaid (`xychart-beta` bzw. `pie`) inkl. der gewählten Stil-/Schraffur-Kopfzeile.

---

## 3. Tabellen-Werkstatt 2.0: Zwischenablage, Verbundene Zellen & Verschachtelung
Ausbau der Tabellen-Karten aus Spec 003, zweigleisig nach Anwendungsfall:
- **Externe CSV-Dateien bleiben unangetastet:** `#csv-tabelle("daten/...")` funktioniert unverändert für ausgelagerte Datentabellen.
- **Visueller Tabelleneditor für natives Typst (`#table(...)` / `#tabelle(...)`):**
  - **Direkter Zwischenablage-Import:** Button **„Aus Zwischenablage (Excel/Calc/CSV/TSV) einfügen“** im visuellen Editor füllt das Raster sofort (inkl. automatischer Spalten- und Zeilenanpassung).
  - **Verbundene Zellen (`colspan` / `rowspan`):** Mehrere markierte Zellen im Raster lassen sich per Button oder Rechtsklick verbinden und wieder trennen — erzeugt sauberes Typst `table.cell(colspan: …, rowspan: …)[...]`.
  - **Verschachtelte Tabellen:** Rechtsklick auf eine beliebige Zelle → **„Untertabelle bearbeiten…“** öffnet ein eigenes kompaktes Unter-Raster mit Breadcrumb-Navigation (*Haupttabelle › Zelle B2*) und schreibt natives verschachteltes `#table(...)` direkt in die Zelle.
  - **In-Place-Bearbeitung:** Klick auf eine bestehende `#table(...)`-Karte im Editor lädt Raster, verbundene Zellen und Untertabellen wieder vollständig in den visuellen Editor.

---

## 4. Formel-Werkstatt & Live-Inline-Formeln (`crates/sm-typst` & `app/ui/`)
Natives Offline-Mathe-Rendering über das bereits einkompilierte **Typst 0.15.1** (kein KaTeX/MathJax nötig — 100 % identisch zum späteren PDF):
- **Neuer Tauri-Command `render_math_svg(formula, display)`:**
  - Kompiliert einen Typst-Math-Ausdruck (`display = false` für Inline `$...$`, `display = true` für Block `$ ... $`) mit transparentem Hintergrund und angepasster Textfarbe (Hell-/Dunkel-Theme) in wenigen Millisekunden zu einem SVG.
  - In-Memory-LRU-Cache im Rust-Backend (z. B. 256 Einträge), sodass bereits gerenderte Formeln beim Scrollen sofort ohne Neukompilierung erscheinen.
- **Live-SVG-Widgets im CodeMirror-Editor:**
  - **Inline-Formeln (`$E = m c^2$`):** Sobald der Cursor die Formel verlässt, wird sie direkt im Fließtext als gestochen scharfes, sauber an der Grundlinie ausgerichtetes SVG dargestellt. Bewegt man den Cursor hinein, erscheint sofort wieder der Plaintext-Code.
  - **Blockformeln (`$ a^2 + b^2 = c^2 $`):** Werden zentriert als SVG-Karte mit kleinem **[Bearbeiten]**-Button am Kopf gerendert.
- **Formel-Werkstatt (im „Werkstätten“-Tab & per Doppelklick):**
  - **Symbol-Palette** in klaren Gruppen (*Brüche & Wurzeln*, *Griechisch*, *Operatoren & Relationen*, *Summen & Integrale*, *Klammern & Matrizen*) — Klick fügt den passenden Typst-Math-Ausdruck ein.
  - **Live-SVG-Vorschau** während des Tippens.
  - Umschalter **Inline / Block** sowie bei Blockformeln eine optionale Checkbox **„Nummerierte Gleichung“** mit Label-Feld (z. B. `eq:energie` → erzeugt `<eq:energie>` für Querverweise per `@eq:energie`).

---

## Akzeptanzkriterien (Definition of Done)
- [ ] Alle drei Werkstätten sind gebündelt unter dem einzigen rechten Rand-Reiter **„Werkstätten“** erreichbar; die rechte Randleiste bleibt schlank.
- [ ] Mermaid-Karten zeigen am Kopf den Bearbeiten-Button und Stil-Wechsel; `%% sm: style=schraffur-sw ...` rendert drucktaugliche Schwarzweiß-Schraffuren sowohl im Editor als auch im PDF.
- [ ] Der kleine Diagramm-Daten-Editor erlaubt manuelles Editieren sowie CSV/TSV-Zwischenablage-Import und erzeugt daraus ein funktionierendes Diagramm.
- [ ] Der visuelle Tabelleneditor unterstützt Excel/CSV/TSV-Zwischenablage-Import, verbundene Zellen (`colspan`/`rowspan`) sowie verschachtelte Untertabellen und exportiert sie fehlerfrei über Typst.
- [ ] `render_math_svg` rendert sowohl kurze **Inline-Formeln** (`$E = m c^2$`) als auch **Blockformeln** (inkl. optionaler Nummerierung/Label) live als SVG im Editor — ohne externe JS-Bibliothek und 100 % deckungsgleich mit dem PDF-Export.

---

## Explizite Nicht-Ziele für Spec 007
- Noch kein Lektorats-Tab (Kommentare, Einfügungen/Streichungen, Hunspell-Rechtschreibung) — folgt in **Spec 011**.
- Noch kein Material-Theming, keine Schreibtisch-Deko, Eckenrahmen, Lineal-Knopf-Rohlinge oder Sprite-Sheet-Typenhebel — folgen in **Spec 008** und **Spec 009**.
