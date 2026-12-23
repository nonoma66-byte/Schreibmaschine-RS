# Spec 003: Interaktive Bild- & Tabellen-Karten (Prosa-Typst)

## Ziel
Bilder, Bild-Reihen, Textumfluss und Tabellen erscheinen beim Schreiben als ruhige, interaktive HTML-Karten direkt im CodeMirror-Editor – ohne den Lesefluss durch Typst-Code zu stören. Auf der Festplatte bleibt trotzdem zu 100 % sauberes, im einfachen Texteditor lesbares **Prosa-Typst** liegen.

---

## 1. Prosa-Typst-Bausteine in `assets/templates/universal.typ`
Erweiterung der Master-Vorlage um vier sprechende Inhalts-Funktionen (inkl. `context { target() == "html" }`-Weiche für späteren HTML/DOCX-Export und `eval(..., mode: "markup", scope: _prosa_scope)`, damit Manuskripte keinerlei `#import` benötigen):

- **Einzelbild:**
  ```typst
  #bild("bilder/foto.jpg", breite: 60%, ausrichtung: "mitte", text: [Bildunterschrift])
  ```
- **Bild-Reihe (nebeneinander im Grid):**
  ```typst
  #bildreihe(
    ("bilder/a.jpg", [Ansicht A]),
    ("bilder/b.jpg", [Ansicht B]),
  )
  ```
- **Textumfluss** (100 % offline in reinem Typst via `wrap-content` für `paged` – ohne `@preview/wrap-it`; im HTML-Target als normales Bild vor dem Text):
  ```typst
  #umfluss("bilder/portraet.jpg", seite: "links", breite: 35%, text: [Porträt])[
    Hier steht der reguläre Fließtext, der das Bild umfließt...
  ]
  ```
- **Externe CSV/TSV-Tabelle** (nutzt Typsts natives `csv(...)` inkl. Trennzeichen-Parameter):
  ```typst
  #csv-tabelle("daten/statistik.csv", titel: [Übersicht], trenner: ";")
  ```

---

## 2. Backend-Erweiterungen (`crates/sm-core` & `app/src-tauri`)
- **Asset-Import-Commands:**
  - `import_image(source_path, project_dir)` → kopiert Bilddateien (`.png`, `.jpg`, `.jpeg`, `.webp`, `.svg`) mit kollisionsfreiem, sauberem Dateinamen in `<projekt>/bilder/` und gibt den relativen Pfad (`bilder/...`) zurück (bereits im Ordner liegende Bilder werden ohne Duplikat wiederverwendet).
  - `import_csv(source_path, project_dir)` → kopiert `.csv`/`.tsv`-Dateien nach `<projekt>/daten/`, erkennt Trennzeichen (`,` / `;` / `\t`) und gibt relativen Pfad + Vorschau der ersten 5 Zeilen zurück.
- **CSV-Lese-/Schreib-Commands:**
  - `read_csv_preview(project_dir, rel_path, max_rows)` / `read_csv_full(project_dir, rel_path)` / `write_csv_full(project_dir, rel_path, rows, delimiter)` (strikt auf den aktiven Projektordner beschränkt, Traversal-geschützt).
- **Sichere lokale Bildvorschau (`sm-asset`-Protokoll):**
  - Custom Tauri URI-Scheme (`http://sm-asset.localhost/<rel_pfad>` unter Windows, `sm-asset://localhost/<rel_pfad>` sonst), strikt begrenzt auf den aktuell aktiven Projekt-/Dokumentordner (`ActiveRootState`).
- **Export-Staging mit `source_root`:**
  - `compile_staged` kopiert vorhandene `bilder/`- und `daten/`-Ordner aus `source_root` temporär ins Staging-Verzeichnis, sodass lokale Bilder, CSV-Dateien und generierte Plugin-Assets gemeinsam fehlerfrei kompiliert werden, ohne den Projektordner zu verändern.

---

## 3. Interaktive Bild-Karten im Editor (`app/ui/src/editor/`)
Umgesetzt als CodeMirror-6-`StateField` mit `WidgetType`-Karten in purem Vanilla JS:

- **Einzelbild-Karte (`#bild(...)`):**
  - Zentrierte/links-/rechtsbündige Karte mit echtem Vorschaubild (`sm-asset`) und direkt bearbeitbarer Bildunterschrift.
  - Hover-Toolbar: Ausrichtung (`Links` | `Mitte` | `Rechts` | `Umfluss`), Breite (`35%` | `60%` | `100%`), Code-Schalter `</>`.
  - Jede Änderung aktualisiert den `#bild(...)`-Block **in-place** ohne Duplikate.
- **Bild-Reihe-Karte (`#bildreihe(...)`):**
  - Nebeneinander dargestelltes Grid mit Vorschaubildern und bearbeitbaren Bildunterschriften.
  - Hover-Aktionen: `+ Bild`, Reihenfolge tauschen (`←` / `→`), Entfernen (`×`), Code-Schalter `</>`.
- **Umfluss-Darstellung (`#umfluss(...)`):**
  - Nur der Kopf (`#umfluss("...", ...)[`) wird als kompakte Bild-Badge (Thumbnail + `Links`/`Rechts` + Breite + Bildunterschrift + `</>`) gerendert, die schließende `]` als dezente Endmarkierung. Der Fließtext dazwischen bleibt 100 % normal im Editor editierbar.
- **Natives Explorer-Drag-&-Drop (Tauri v2):**
  - Über `getCurrentWebview().onDragDropEvent`: Zieht der Autor 1 Bild aufs Papier → `import_image` + `#bild(...)`; mehrere Bilder → `#bildreihe(...)`; `.csv`/`.tsv` → `import_csv` + `#csv-tabelle(...)`.

---

## 4. Interaktive Tabellen-Karten & CSV-Werkstatt
- **Inline-Tabellen (`#table(...)`):**
  - Kompakte Vorschau-Karte (schlichte HTML-Tabelle) statt rohem Typst-Code.
  - Klick auf `Bearbeiten` öffnet ein Inline-Grid (Zellen direkt editierbar, `+ Zeile`, `+ Spalte`, Zeilen/Spalten löschen, `Übernehmen`) und schreibt sauberes `#table(columns: N, ...)` zurück. Code-Schalter `</>` bleibt immer verfügbar.
- **CSV/TSV-Karten (`#csv-tabelle(...)`):**
  - Ruhige Karte mit Dateiname, Titel, Trennzeichen und den ersten 5 Zeilen als Vorschau.
  - `Tabelle bearbeiten` öffnet die CSV-Datei im Overlay-Modal und speichert Änderungen direkt als reines UTF-8-CSV zurück.
- **Paste-Erweiterung (auf Basis von Spec 001):**
  - Beim Einfügen großer HTML-/Excel-Tabellen (> 8 Zeilen) per `Strg+V` erscheint eine dezente, nicht-blockierende Rückfrage: *„Als Inline-Tabelle einfügen“* oder *„Als CSV in daten/ speichern & verlinken“*.

---

## 5. Befehlspalette (`Strg+P`)
Neue Befehle:
- `Bild einfügen…` (`Strg+Alt+B`)
- `Bild-Reihe einfügen…`
- `Tabelle einfügen…`
- `CSV/TSV-Tabelle verknüpfen…`

---

## Akzeptanzkriterien (Definition of Done)
- [ ] Ziehen einer Bilddatei ins Papier kopiert sie nach `bilder/`, fügt sauberes `#bild(...)` ein und zeigt sofort die interaktive Bild-Karte.
- [ ] Ausrichtung, Breite und Bildunterschrift lassen sich an der Bild-Karte ändern und aktualisieren den `.typ`-Quelltext sauber in-place.
- [ ] `#bildreihe(...)` zeigt mehrere Bilder nebeneinander und rendert im PDF-Export als sauberes Grid.
- [ ] Bei `#umfluss(...)` bleibt der Fließtext direkt im Editor bearbeitbar und umfließt das Bild im exportierten PDF (offline, ohne `@preview/wrap-it`).
- [ ] Eine `.csv`-Datei lässt sich per Drag & Drop verknüpfen, in der Vorschau-Karte ansehen, bearbeiten und fehlerfrei über Typst als PDF-Tabelle exportieren.
- [ ] Jede gespeicherte `.typ`-Datei bleibt im einfachen Texteditor (z. B. Notepad) sauber lesbar und frei von Layout-Code.

---

## Explizite Nicht-Ziele für Spec 003
- Noch kein `audio-core` / Tippgeräusche / 60-FPS-Mechanik-Overlay / Messing-Lineal — folgen in **Spec 004**.
- Noch kein eingebettetes Typst (`typst-as-lib`), kein `hayagriva`-`@`-Autocomplete und kein Pandoc-DOCX-Export — folgen in **Spec 005**.
- Noch kein `taxolang`, `text_core` oder Whisper-Sidecar.
