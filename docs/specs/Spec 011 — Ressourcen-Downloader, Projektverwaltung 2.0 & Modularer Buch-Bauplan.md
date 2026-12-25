# Spec 011 — Ressourcen-Downloader, Projektverwaltung 2.0, Modularer Buch-Bauplan & Profi-Buchsatz

**Status:** Entwurf / Bereit zur Umsetzung  
**Baut auf:** Spec 001–010 (`sm-core`, `sm-typst`, Plugin-API v3.0, Lektorat/Hunspell, Material-Theming)  
**Ziel:** Offline-fähiges Nachladen geprüfter Sprach-/Satz-Ressourcen, professionelle Projektverwaltung (Snapshots, ZIP-Transport, projektweite Suche, persistente Einstellungen), ein modularer Buch-Bauplan (inkl. Jahrbuch/Sammelband, Mehrfach-Autoren, CSL-Literaturverzeichnissen und mehreren Registern), ein 2-Modi-Fußnoten-Apparat sowie klassische Buchsatz-Qualität in `universal.typ`.

---

## 1. Zentraler Ressourcen-Downloader (Opt-in & SHA-256-geprüft)

Schreibmaschine RS bleibt im regulären Betrieb zu **100 % offline**. Netzwerkzugriffe erfolgen ausschließlich auf ausdrücklichen Benutzerklick im Ressourcen-Manager (`Strg+P` → *Ressourcen verwalten…* oder über den Lektorats-/Export-Drawer).

### 1.1 Klartext-Manifest (`assets/resources.toml`)
Kuratierte Ressourcen werden deklarativ in `assets/resources.toml` gepflegt:

```toml
[[resource]]
id = "hunspell-de-de"
category = "dictionary"          # "dictionary" | "thesaurus" | "csl" | "icc"
name = "Deutsch (Deutschland, de_DE)"
version = "2024.06"
license = "GPL-2.0 / LGPL-2.1 / MPL-1.1"
url = "https://..."
sha256 = "<64-stelliger-hex-hash>"
target_subdir = "dicts"          # Relativ zu <data_dir>/
archive = "zip"                  # "none" | "zip"
size_bytes = 1250000
```

* **Kategorien:**
  * `dictionary`: Hunspell-Wörterbücher (`de_DE`, `de_AT`, `de_CH`, `en_GB`, `en_US`, `fr_FR`) → `<data_dir>/dicts/`
  * `thesaurus`: OpenThesaurus Deutsch → `<data_dir>/dicts/`
  * `csl`: Zitierstile (z. B. DIN 1505-2, Chicago, APA, Historische Zeitschrift) → `<data_dir>/csl/`
  * `icc`: Platzhalter-Kategorie für spätere ECI-ICC-Farbprofile → `<data_dir>/icc/`
* **Portable-Kompatibilität:** Bei vorhandenem `portable.flag` zeigt `<data_dir>` automatisch auf `./data/`.

### 1.2 Rust-Backend (`crates/sm-core/src/resources.rs` & Tauri-Commands)
* `list_resources()` → Liefert alle Manifest-Einträge inklusive lokalem Installationsstatus (`installed`, `local_path`).
* `download_resource(id)` → Lädt die Datei asynchron herunter, sendet Fortschritts-Events (`sm://resource-progress`), prüft zwingend den **SHA-256-Hash** (Abbruch & Löschen bei Abweichung), entpackt ZIP-Archive sicher mit **Zip-Slip-Schutz** (keine `..`-Pfade, keine Symlinks außerhalb des Zielordners) und verschiebt sie atomar in den Zielordner.
* `remove_resource(id)` → Entfernt eine heruntergeladene Ressource sauber aus `<data_dir>/`.
* **Live-Neuladen ohne Neustart:** Nach erfolgreichem Download aktualisiert `sm-core` sofort die verfügbaren Wörterbücher für das Lektorat (Spec 009) bzw. die verfügbaren `.csl`-Stile im Export-Drawer.

---

## 2. Projektverwaltung 2.0 (`crates/sm-core` & linker Drawer)

### 2.1 Rotierende Snapshots (`.snapshots/`)
* Automatische Projektsicherung beim expliziten Speichern (mit konfigurierbarem Mindestabstand, z. B. alle 10 Minuten bei Änderungen) sowie vor riskanten Aktionen (z. B. projektweites Ersetzen).
* Speicherung als kompakte Zeitstempel-Archive oder Verzeichnisse unter `<projekt>/.snapshots/` mit rotierendem Limit (Standard: letzte `20` Snapshots, konfigurierbar).
* **UI:** Schlichter Dialog *Snapshots / Versionen* im Projekt-Drawer zum Ansehen von Datum/Größe und gezielten Wiederherstellen einzelner Dateien oder des gesamten Stands (erstellt vor dem Wiederherstellen automatisch einen Sicherheits-Snapshot).

### 2.2 Portabler `.zip`-Projekttransport
* `export_project_zip(target_path)` → Packt den gesamten Projektordner nativ über das `zip`-Crate, schließt dabei `.snapshots/`, temporäre Staging-Ordner und Build-Artefakte aus.
* `import_project_zip(zip_path, target_dir)` → Entpackt mit striktem **Zip-Slip-Schutz**, prüft auf `projekt.toml` und öffnet das Projekt direkt.

### 2.3 Projektweites Suchen & Ersetzen (`Strg+Umschalt+H`)
* Schnelle Volltext- und Regex-Suche in Rust über alle aktiven `.typ`-Dateien (und optional `notizen/`) des Projekts.
* Ergebnisse gruppiert nach Datei mit Zeilennummer und Kontext-Vorschau; Klick springt direkt an die exakte Stelle im Editor.
* *Alle ersetzen* legt vorher automatisch einen Projekt-Snapshot an.

### 2.4 Projekt-Vorlagen beim Anlegen
Beim Erstellen eines neuen Projekts wählt der Benutzer eine Startvorlage:
* **Roman / Belletristik** (`taschenbuch.toml`, klassische Kapitelstruktur)
* **Sachbuch / Fachbuch** (`sachbuch.toml`, inkl. Titelei, Inhalt, Literatur, Register)
* **Jahrbuch / Sammelband** (`jahrbuch.toml`, inkl. Rubriken, Infobox, automatischem Autorenverzeichnis, kapitelweisen Fußnoten)
* **Brief / Einzelmappe** (`brief_din5008.toml`)

---

## 3. Persistente Einstellungen, Seitenformat & Ränder (3-Ebenen-Kaskade)

### 3.1 Ebene 1 — Projektweit in `projekt.toml` (einmal setzen, jederzeit änderbar)
Projektspezifische Satz-, Quellen- und UI-Einstellungen werden dauerhaft in `projekt.toml` gespeichert und reisen beim `.zip`-Export automatisch mit:

```toml
[meta]
title = "Dessauer Kalender 2027"
subtitle = "Heimatliches Jahrbuch für Dessau-Roßlau und Umgebung"
author = ""
editor = "Max Mustermann (Hrsg.)"
volume = "71. Jahrgang"
isbn = ""
lang = "de"

[layout]
preset = "jahrbuch"

[layout.overrides]
paper = "170x240mm"              # "a4" | "a5" | "170x240mm" | "120x190mm" | "custom"
width = "170mm"
height = "240mm"
orientation = "portrait"         # "portrait" | "landscape"
binding = "two-sided"            # "two-sided" | "one-sided"
margin_inside = "20mm"           # Bei one-sided: margin_left / margin_right
margin_outside = "16mm"
margin_top = "18mm"
margin_bottom = "20mm"
binding_correction = "4mm"       # Bundsteg-Ausgleich für Klebebindung
font = "Libertinus Serif"
font_size = "10.5pt"
paragraph_style = "indent"       # "indent" (Erstzeileneinzug) | "spacing" (Absatzabstand)
oldstyle_figures = true          # Mediävalziffern im Fließtext (Tabellen immer tabular)
pure_black_text = false          # Optional cmyk(0%, 0%, 0%, 100%) für Druckereien

[bibliography]
file = "literatur.bib"
csl = "din-1505-2.csl"           # Auflösung: Projektordner -> <data_dir>/csl/ -> assets/csl/
mode = "both"                    # "global" | "chapter" | "both"

[footnotes]
numbering = "chapter"            # "project" | "chapter" | "page"

[project_ui]
theme = ""                       # Optionales Projekt-Theme
hunspell_lang = "de_DE"
word_goal = 50000
```

* **UI-Verhalten:** Im Export-Drawer und im Dialog *Projekteinstellungen* passt sich die Rand-Maske automatisch an `binding` an (`Innen / Außen + Bindekorrektur` bei doppelseitig; `Links / Rechts` bei einseitig). Ein Button *„Preset-Standard“* entfernt Abweichungen aus `[layout.overrides]`.

### 3.2 Ebene 2 — Lose Einzeldokumente (ohne `projekt.toml`)
* Temporäre Änderungen im Export-Drawer merkt sich `sm-core` in `settings.toml`.
* Für dauerhafte Einstellungen direkt an einer einzelnen `.typ`-Datei (100 % Plaintext-First & valides Typst) unterstützt `sm-core` einen optionalen Kopf-Kommentar in Zeile 1:
  ```typst
  // @sm preset="fachartikel_a4" paper="a4" margin="20mm,20mm,25mm,20mm"
  ```
* CodeMirror klappt diese Kopfzeile im Editor zu einer dezenten, klickbaren Info-Zeile (*„Layout: Fachartikel A4 · angepasst“*) zusammen.

### 3.3 Ebene 3 — Sonderfall DIN-5008-Briefe (`margin_mode = "din5008"`)
* Presets deklarieren `margin_mode = "free"` (Standard) oder `margin_mode = "din5008"`.
* Bei `margin_mode = "din5008"` werden freie Rand-Felder ausgeblendet, um das Anschriftenfeld im Sichtfenster sowie Falz- und Lochmarken zu schützen. Stattdessen zeigt die UI gezielte Brief-Schalter (*Form B / Form A*, *Absender-Profil*, *Falz-/Lochmarken*, *rechter Rand*, *Fußzeilenhöhe*).
* Ein optionaler Schalter *„Norm-Sperre aufheben“* erlaubt bei Bedarf dennoch volle manuelle Kontrolle.

---

## 4. Modularer Buch-Bauplan & Jahrbuch in `universal.typ`

Statt getrennter Master-Vorlagen für Roman, Sachbuch und Jahrbuch steuert eine frei sortierbare Baustein-Liste `[[book]]` in `projekt.toml` den gesamten Buchaufbau. **Kein Baustein erzwingt automatisch einen Seitenumbruch** — Umbrüche werden explizit per `break` oder eigenem Umbruch-Block gesteuert.

*(Abwärtskompatibilität: Bestehende Projekte mit `[[chapters]]` werden automatisch als `[[book]]` mit `type = "chapter"` eingelesen.)*

### 4.1 Baustein-Typen & Felder

```toml
[[book]]
type = "schmutztitel"            # schmutztitel | titel | impressum | inhalt | infobox |
                                 # autoren | chapter | abbildungen | tabellen | glossar |
                                 # literatur | register | pagebreak
include_in_export = true
break = "right"                  # "none" (Standard) | "page" | "right" | "left"
numbering = "none"               # "none" | "roman" | "Roman" | "arabic"
reset_page = false               # Setzt Seitenzähler ab diesem Block auf 1
orientation = "portrait"         # Optionaler Block-Override (z. B. "landscape" für breite Karten)
```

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
type = "glossar"
title = "Glossar"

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

### 4.2 Beitrags-Kopfblock, Mehrfach-Autoren & Automatisches Autorenverzeichnis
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
  * Optionales Anreichern mit Kurzbiografien aus einer `autoren.toml` im Projektordner.

### 4.3 CSL-Literaturverzeichnisse (Global & Kapitelweise)
* **CSL-Auflösung:** Projektordner → `<data_dir>/csl/` → `assets/csl/`.
* **Global (`type = "literatur"`):** Direkt über Typsts natives `#bibliography(...)` mit der gewählten `.csl`.
* **Kapitelweise (`bibliography = "chapter"`):** Da Typst nativ nur ein `#bibliography(...)` pro Dokument erlaubt, nutzt `sm-core` im Export-Staging direkt das `hayagriva`-Crate: Alle im Kapitel zitierten `@schluessel` werden nach der eingestellten `.csl` formatiert und als fertiger Typst-Literaturblock ans Kapitelende gehängt. So funktionieren **Kapitel-Literaturverzeichnisse und ein globales Gesamtverzeichnis sogar gleichzeitig**.

### 4.4 Glossar & Mehrere Register (Nativ in Typst)
* **Glossar (`type = "glossar"`):** Liest Einträge aus `glossar.toml` (oder `glossar.typ`) im Projektordner — schnittstellenkompatibel für die spätere TaxoLang-Anbindung.
* **Mehrere Register (`type = "register"`, `id = "..."`):**
  * **Prosa-Typst-Makro im Manuskript:**
    ```typst
    In #reg("Dessau", art: "orte") lebte #reg("Müller, Wilhelm", art: "personen").
    Mit Untereintrag: #reg("Dessau", unter: "Schloss", art: "orte").
    Kurzform (sichtbarer Text = Begriff): #reg[Dessau]
    ```
  * **Typst-Umsetzung (`universal.typ`):** `#reg(...)` setzt unsichtbare `<sm-register>`-Metadaten samt `counter(page)`. Jeder `register`-Block filtert `query(<sm-register>)` nach seiner `id`, sortiert nach deutscher Sortierregel, fasst Seitenbereiche (`12, 14–16, 42`) zusammen und setzt das Register sauber mehrspaltig.
  * **Editor-Integration:** CodeMirror stellt `#reg(...)` als kompakte, dezente Register-Badges dar; per Kontextmenü / Shortcut lässt sich markierter Text direkt als Registereintrag auszeichnen.

---

## 5. Fußnoten-Apparat & Zählweisen

### 5.1 Zählweise im Satz (`[footnotes]`)
* In Prosa-Typst stehen Fußnoten immer inline als `#footnote[...]` — manuelle IDs (`fn1`, `fn7`) und Nummerierungs-Chaos entfallen vollständig.
* `universal.typ` steuert die Zählweise über `[footnotes].numbering`:
  * `"project"`: Durchgehend über das gesamte Buch.
  * `"chapter"`: `counter(footnote).update(0)` zu Beginn jedes `chapter`-Blocks.
  * `"page"`: Zurücksetzen auf jeder Druckseite.

### 5.2 Editor-Darstellung & 2-Modi-Fußnoten-Apparat (`Strg+Alt+F`)
* **Fließtext-Ansicht (CodeMirror 6):** Jedes `#footnote[...]` wird als kompakte, hochgestellte Live-Zahl (`¹`, `²`, `³` …) gerendert und zählt beim Einfügen/Löschen sofort in Echtzeit neu durch (im Projektweit-Modus optional inklusive Offset aus den vorherigen Kapiteln). Ein Klick öffnet eine kleine Editier-Blase; `</>` zeigt den Rohtext.
* **Fußnoten-Apparat (`Strg+Alt+F`):** Einblendbares Panel unter dem Papierblatt (oder als Sub-Tab im rechten Drawer) für den 2-Schritt-Korrekturworkflow:
  * **Modus 1 — „Alle im Kapitel“:** Zeigt alle Fußnoten des Kapitels nummeriert untereinander als direkt editierbare Liste (inkl. Hunspell-Prüfung).
  * **Modus 2 — „Aktuelle Seite / Sichtbereich“:** Filtert automatisch auf die Fußnoten, deren Nummern im aktuellen Editor-Sichtbereich liegen.
  * **Live-Sync:** Jede Änderung im Apparat wird sofort ins zugehörige `#footnote[...]` zurückgeschrieben; Klick auf die Nummer springt bidirektional zwischen Textstelle und Fußnote.

---

## 6. Professionelle Buchsatz-Basics (`universal.typ` & `sm-core`)

* **Wirklich leere Vakatseiten:** Ausgleichsseiten vor `break = "right"` erhalten weder Kopfzeile noch Seitenzahl.
* **Kapitelanfangsseiten:** Keine lebende Kopfzeile auf der ersten Seite eines Kapitels/Beitrags.
* **Umbruch-Hygiene:** Vermeidung von Schusterjungen/Hurenkindern sowie `sticky: true` für alle Überschriften.
* **Erstzeileneinzug vs. Absatzabstand:** Saubere Trennung über `paragraph_style` (bei `indent` kein Einzug direkt nach Überschrift, Zitat oder Leerzeile).
* **OpenType-Ziffern:** Optional Mediävalziffern (`number-type: "old-style"`) im Fließtext; in `#table` und `#csv-tabelle` zwingend Tabellenziffern (`number-width: "tabular"`).
* **Silbentrennungs-Ausnahmen:** Optionale projektspezifische `trennung.txt` (Wörter mit bedingten Trennern), die `sm-core` im Export-Staging anwendet.
* **Marginalien & Querverweise:** Prosa-Typst-Helfer `#rand[...]` für äußere Randnotizen sowie saubere Unterstützung von Typst-Labels/Querverweisen (`<abb-1>`, `@abb-1`).
* **Automatischer Bild-Preflight (< 300 DPI):** Vor dem PDF-Export berechnet `sm-core` anhand der Bildpixel und der gedruckten Breite im Layout die effektive Auflösung und zeigt bei Unterschreitung von **300 DPI** eine klare, nicht-blockierende Warnung im Export-Drawer an.

---

## 7. Akzeptanzkriterien (Definition of Done)

- [ ] **Ressourcen-Downloader:** Hunspell-Wörterbücher, OpenThesaurus und CSL-Stile lassen sich opt-in mit SHA-256-Prüfung herunterladen, sicher entpacken und ohne Neustart im Lektorat bzw. Export nutzen.
- [ ] **Projektverwaltung 2.0:** Rotierende Snapshots (`.snapshots/`), `.zip`-Export/-Import (Zip-Slip-sicher), projektweites Suchen & Ersetzen (`Strg+Umschalt+H`) und Projekt-Vorlagen funktionieren zuverlässig.
- [ ] **Einstellungen & Ränder:** Seitenformat/Ränder lassen sich in `projekt.toml` dauerhaft speichern, für lose Einzeldokumente über `// @sm ...` sichern und bei `din5008`-Briefen normgeschützt bedienen.
- [ ] **Modularer Buch-Bauplan:** Alle Baustein-Typen (`schmutztitel` bis `register`) lassen sich ohne Zwangs-Umbruch frei anordnen; `jahrbuch.toml` setzt Beitrags-Kopfblöcke mit mehreren Autoren/Orten und erzeugt das sortierte, deduplizierte Autorenverzeichnis automatisch.
- [ ] **CSL & Register:** Globale und kapitelweise Literaturverzeichnisse (via `hayagriva`) sowie mehrere getrennte Register (`personen`, `orte`, …) rendern fehlerfrei im PDF.
- [ ] **Fußnoten-Apparat:** `#footnote[...]` zeigt Live-Zahlen im Editor, unterstützt projekt-/kapitel-/seitenweise Zählung und lässt sich im 2-Modi-Apparat (*Alle im Kapitel* / *Sichtbereich*) direkt korrigieren.
- [ ] **Buchsatz-Basics:** Vakatseiten bleiben leer, Kapitelstarts ohne Kopfzeile, Überschriften kleben am Folgeabsatz, Tabellen nutzen Tabellenziffern und der 300-DPI-Preflight warnt bei zu kleinen Bildern.