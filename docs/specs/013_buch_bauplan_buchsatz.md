# Spec 013: Modularer Buch-Bauplan, Register, Fußnoten-Apparat & Profi-Buchsatz

**Status:** Bereit zur Umsetzung  
**Baut auf:** Spec 006 (`ResourceResolver`, Rand-Aufteilung), Spec 010 (Ressourcen-Downloader, `projekt.toml`-Kaskade), Spec 011 (Hunspell für Fußnoten-Apparat)  
**Ziel:** Ein frei sortierbarer Buch-Bauplan (`[[book]]`) in `universal.typ` (inkl. Jahrbuch/Sammelband, Mehrfach-Autoren, globalen und kapitelweisen CSL-Literaturverzeichnissen sowie mehreren Registern), ein 2-Modi-Fußnoten-Apparat sowie klassische Buchsatz-Qualität inklusive umschaltbarem Fußnoten-Einzug und `#ohne-einzug[...]`/`#einzug[...]`.

---

## 1. Modularer Buch-Bauplan & Jahrbuch in `universal.typ`
Statt getrennter Master-Vorlagen für Roman, Sachbuch und Jahrbuch steuert eine frei sortierbare Baustein-Liste `[[book]]` in `projekt.toml` den gesamten Buchaufbau. **Kein Baustein erzwingt automatisch einen Seitenumbruch** — Umbrüche werden explizit per `break` oder eigenem Umbruch-Block gesteuert.

*(Abwärtskompatibilität: Bestehende Projekte mit `[[chapters]]` werden automatisch als `[[book]]` mit `type = "chapter"` eingelesen.)*

### 1.1 Baustein-Typen & Felder

```toml
[[book]]
type = "schmutztitel"            # schmutztitel | titel | impressum | inhalt | infobox |
                                 # autoren | chapter | abbildungen | tabellen |
                                 # taxo_verzeichnis (Spec 014) | zutaten_register (Spec 019) |
                                 # literatur | register | pagebreak | vakat (Spec 016)
include_in_export = true
break = "right"                  # "none" (Standard) | "page" | "right" | "left" (Spec 016)
numbering = "none"               # "none" | "roman" | "Roman" | "arabic"
reset_page = false               # Setzt Seitenzähler ab diesem Block auf 1
orientation = "portrait"         # Optionaler Block-Override (z. B. "landscape" für breite Karten)
```

*(Hinweis: Glossar, Autorenbiografien, Warenkunde und Bestimmungsbücher nutzen direkt den universellen Baustein `type = "taxo_verzeichnis"` aus **Spec 014** — keine Wegwerf-Zwischenformate wie separate `glossar.toml` oder `autoren.toml`.)*

Beispiel für ein Jahrbuch (Autorenverzeichnis und Redaktions-Infobox direkt nach dem Inhalt, ohne Zwangs-Umbruch dazwischen):

```toml
[[book]]
type = "schmutztitel"
break = "right"
numbering = "none"

[[book]]
type = "titel"
break = "page"

[[book]]
type = "impressum"
file = "titelei/impressum.typ"   # Optional; sonst automatisch aus [meta]
break = "right"

[[book]]
type = "inhalt"
title = "Inhalt"
numbering = "roman"
reset_page = true

[[book]]
type = "infobox"
file = "titelei/redaktion.typ"

[[book]]
type = "autoren"
title = "Verzeichnis der Autorinnen und Autoren"
break = "right"

[[book]]
type = "chapter"
file = "kapitel/01_mueller.typ"
section = "Aufsätze"
title = "Wilhelm Müller und die Dessauer Bibliothek"
subtitle = "Neue Funde aus dem Nachlass"
header_style = "block"           # "block" (Kopfblock auf S. 1) | "cover" (eigene Startseite) | "simple"
numbering = "arabic"
reset_page = true
bibliography = "chapter"         # "inherit" | "none" | "chapter"
status = "lektorat"              # "entwurf" | "lektorat" | "fertig"
authors = [
  { name = "Dr. Anna Beispiel", ort = "Dessau-Roßlau", sort = "Beispiel, Anna" },
  { name = "Prof. Karl Muster", ort = "Halle (Saale) / Leipzig" }
]

[[book]]
type = "abbildungen"
title = "Abbildungsverzeichnis"
break = "page"

[[book]]
type = "literatur"
title = "Gesamtliteraturverzeichnis"

[[book]]
type = "register"
id = "personen"
title = "Personenregister"

[[book]]
type = "register"
id = "orte"
title = "Ortsregister"
```

### 1.2 Beitrags-Kopfblock, Mehrfach-Autoren & Automatisches Autorenverzeichnis
* **Beitrags-Kopfblock (`assets/presets/jahrbuch.toml` + `universal.typ`):**
  * `header_style = "block"`: Setzt Rubrik, Titel, Untertitel und alle Autoren samt Ort kompakt oben auf der ersten Beitragsseite.
  * `header_style = "cover"`: Eigene Kapitelstartseite vor dem Text.
  * `header_style = "simple"`: Normale Kapitelüberschrift.
  * Lebende Kolumnentitel zeigen im Sammelband-Modus links die Beitragsautoren und rechts den Kurztitel.
* **UI im linken Projekt-Drawer:** Drag & Drop für alle `[[book]]`-Bausteine, Export-Häkchen, Status-Badge, Wortzähler sowie ein kompakter Bearbeiten-Dialog pro Kapitel mit **`[+ Autor]`**-Liste (Name, Ort(e), optionaler Sortierschlüssel).
* **Automatisches Autorenverzeichnis (`type = "autoren"`):**
  * Sammelt automatisch alle Autoren aus allen aktiven `chapter`-Blöcken ein.
  * Alphabetische Sortierung nach Nachname (deutsche Umlaut-Regel `ä → a`, `ö → o`, `ü → u`, `ß → ss`, vorrangig über `sort`).
  * Automatische Deduplizierung bei Mehrfachbeiträgen (optional mit Verweis auf alle Beitrags-Startseiten).
  * Kurzbiografien können ab **Spec 014** nahtlos über TaxoLang-Zettel (`taxo_verzeichnis`) ergänzt werden.

### 1.3 CSL-Literaturverzeichnisse (Global & Kapitelweise)
* **CSL-Auflösung:** Über `ResourceResolver` (Spec 006): Projektordner → `<data_dir>/csl/` → `assets/csl/`.
* **Global (`type = "literatur"`):** Direkt über Typsts natives `#bibliography(...)` mit der gewählten `.csl`.
* **Kapitelweise (`bibliography = "chapter"`):** Da Typst nativ nur ein `#bibliography(...)` pro Dokument erlaubt, nutzt `sm-core` im Export-Staging direkt das `hayagriva`-Crate: Alle im Kapitel zitierten `@schluessel` werden nach der eingestellten `.csl` formatiert und als fertiger Typst-Literaturblock ans Kapitelende gehängt. So funktionieren **Kapitel-Literaturverzeichnisse und ein globales Gesamtverzeichnis sogar gleichzeitig**.

### 1.4 Mehrere Register (Nativ in Typst)
* **Prosa-Typst-Makro im Manuskript:**
  ```typst
  In #reg("Dessau", art: "orte") lebte #reg("Müller, Wilhelm", art: "personen").
  Mit Untereintrag: #reg("Dessau", unter: "Schloss", art: "orte").
  Kurzform (sichtbarer Text = Begriff): #reg[Dessau]
  ```
* **Typst-Umsetzung (`universal.typ`):** `#reg(...)` setzt unsichtbare `<sm-register>`-Metadaten samt `counter(page)`. Jeder `register`-Block filtert `query(<sm-register>)` nach seiner `id`, sortiert nach deutscher Sortierregel, fasst Seitenbereiche (`12, 14–16, 42`) zusammen und setzt das Register sauber mehrspaltig.
* **Editor-Integration:** CodeMirror stellt `#reg(...)` als kompakte, dezente Register-Badges dar; per Kontextmenü / Shortcut lässt sich markierter Text direkt als Registereintrag auszeichnen.

---

## 2. Fußnoten-Apparat & Zählweisen

### 2.1 Zählweise & Einzug im Satz (`[footnotes]`)
* In Prosa-Typst stehen Fußnoten immer inline als `#footnote[...]` — manuelle IDs (`fn1`, `fn7`) und Nummerierungs-Chaos entfallen vollständig.
* `universal.typ` steuert Zählweise und Einzug flexibel pro Projekt/Preset:
  ```toml
  [footnotes]
  numbering = "chapter"        # "project" | "chapter" | "page"
  style = "hanging"            # "hanging" (hängender Einzug) | "block" (bündig) | "indent" (Erstzeileneinzug)
  hanging_indent = "1.5em"     # Breite der Nummernspalte bei "hanging"
  ```
  * `"project"`: Durchgehend über das gesamte Buch.
  * `"chapter"`: `counter(footnote).update(0)` zu Beginn jedes `chapter`-Blocks.
  * `"page"`: Zurücksetzen auf jeder Druckseite.
  * `"hanging"` (Standard im `jahrbuch.toml`): Setzt jede `footnote.entry` als sauberes 2-Spalten-Raster (feste Nummernspalte links, bündiger Fließtext rechts).

### 2.2 Editor-Darstellung & 2-Modi-Fußnoten-Apparat (`Strg+Alt+F`)
* **Fließtext-Ansicht (CodeMirror 6):** Jedes `#footnote[...]` wird als kompakte, hochgestellte Live-Zahl (`¹`, `²`, `³` …) gerendert und zählt beim Einfügen/Löschen sofort in Echtzeit neu durch (im Projektweit-Modus optional inklusive Offset aus den vorherigen Kapiteln). Ein Klick öffnet eine kleine Editier-Blase; `</>` zeigt den Rohtext.
* **Fußnoten-Apparat (`Strg+Alt+F`):** Einblendbares Panel unter dem Papierblatt (oder als Sub-Tab im rechten Drawer) für den 2-Schritt-Korrekturworkflow:
  * **Modus 1 — „Alle im Kapitel“:** Zeigt alle Fußnoten des Kapitels nummeriert untereinander als direkt editierbare Liste (inkl. Hunspell-Prüfung aus Spec 011).
  * **Modus 2 — „Aktuelle Seite / Sichtbereich“:** Filtert automatisch auf die Fußnoten, deren Nummern im aktuellen Editor-Sichtbereich liegen.
  * **Live-Sync:** Jede Änderung im Apparat wird sofort ins zugehörige `#footnote[...]` zurückgeschrieben; Klick auf die Nummer springt bidirektional zwischen Textstelle und Fußnote.

---

## 3. Professionelle Buchsatz-Basics & Einzüge (`universal.typ` & CodeMirror 6)
* **Wirklich leere Vakatseiten:** Ausgleichsseiten vor `break = "right"` (und ab Spec 016 auch vor `break = "left"`) erhalten weder Kopfzeile noch Seitenzahl.
* **Kapitelanfangsseiten:** Keine lebende Kopfzeile auf der ersten Seite eines Kapitels/Beitrags.
* **Umbruch-Hygiene:** Vermeidung von Schusterjungen/Hurenkindern sowie `sticky: true` für alle Überschriften.
* **Erstzeileneinzug ohne Sonderregeln am Kapitel-/Überschriftenstart:**
  * `universal.typ` setzt als Buchsatz-Standard `#set par(first-line-indent: (amount: 1.2em, all: false))` (umschaltbar per `paragraph_style = "indent" | "spacing"`).
  * Damit startet der erste Absatz direkt am Kapitelanfang (auch nach dem Jahrbuch-Beitragskopfblock), nach jeder Überschrift sowie nach Bildern, Tabellen und Infoboxen automatisch bündig ohne Einzug.
* **Abschnitte ohne Einzug (`#ohne-einzug[...]`) & gezielte Einrückung (`#einzug[...]`):**
  Für Quellentranskriptionen, historische Briefe, Urkunden oder Gedichte:
  ```typst
  #ohne-einzug[
    Dessau, den 12. Mai 1819

    #einzug[die Sendung aus Leipzig ist wohlbehalten eingetroffen.]
    #einzug(stufe: 2)[Vermerk am Rande: Beilage geprüft.]
  ]
  ```
  * **`universal.typ`:** `#ohne-einzug[...]` setzt für seinen Inhalt `#set par(first-line-indent: 0pt)`; `#einzug(stufe: 1)[...]` rückt den Block per `#pad(left: ...)` gestuft ein.
  * **Komfort-Eingabe in CodeMirror 6:** Tippt der Nutzer am Zeilenanfang `> ` (oder `>> `), wandelt der Editor die Zeile automatisch in `#einzug[...]` (bzw. `#einzug(stufe: 2)[...]`) um und zeigt sie in der Live-Preview ruhig eingerückt mit einer hauchzarten grauen Randlinie an.
  * **Altprojekt-Import (Spec 017):** Djot-Blöcke (`::: kein-einzug` + `>`) werden beim Import automatisch in `#ohne-einzug[...]` und `#einzug[...]` übersetzt.
* **OpenType-Ziffern:** Optional Mediävalziffern (`number-type: "old-style"`) im Fließtext; in `#table` und `#csv-tabelle` zwingend Tabellenziffern (`number-width: "tabular"`).
* **Silbentrennungs-Ausnahmen:** Optionale projektspezifische `trennung.txt` (Wörter mit bedingten Trennern), die `sm-core` im Export-Staging anwendet.
* **Querverweise:** Saubere Unterstützung von Typst-Labels/Querverweisen (`<abb-1>`, `@abb-1`).

---

## Akzeptanzkriterien (Definition of Done)
- [ ] **Modularer Buch-Bauplan:** Alle Baustein-Typen lassen sich ohne Zwangs-Umbruch frei anordnen; `[[chapters]]`-Altprojekte bleiben abwärtskompatibel; `jahrbuch.toml` setzt Beitrags-Kopfblöcke mit mehreren Autoren/Orten und erzeugt das sortierte, deduplizierte Autorenverzeichnis automatisch.
- [ ] **CSL & Register:** Globale und kapitelweise Literaturverzeichnisse (via `hayagriva`) sowie mehrere getrennte Register (`personen`, `orte`, …) rendern fehlerfrei im PDF.
- [ ] **Fußnoten-Apparat:** `#footnote[...]` zeigt Live-Zahlen im Editor, unterstützt projekt-/kapitel-/seitenweise Zählung sowie `style = "hanging" | "block" | "indent"` und lässt sich im 2-Modi-Apparat direkt korrigieren.
- [ ] **Buchsatz-Basics & Einzüge:** Vakatseiten bleiben leer, Kapitelstarts ohne Kopfzeile, Überschriften kleben am Folgeabsatz, Tabellen nutzen Tabellenziffern, erste Absätze nach Überschriften sind einzugsfrei (`all: false`), und `#ohne-einzug[...]`/`#einzug[...]` inkl. `> `-Eingabeautomatik funktionieren in Editor und PDF-Export.

---

## Explizite Nicht-Ziele für Spec 013
- Ein einheitlicher Bild-DPI- & Druck-Preflight kommt zentral in **Spec 017** (`preflight.rs`) — keine doppelte Prüfung hier.
- Echtes Marginalien-Layout (`#rand[...]`, Sidenotes, Spiegelung, Kollisionsschutz) folgt als Post-v1.0-Erweiterung in **Spec 024**.
- Glossar-/Autoren-/Warenkunde-Verzeichnisse via `taxo_verzeichnis` folgen in **Spec 014**.
