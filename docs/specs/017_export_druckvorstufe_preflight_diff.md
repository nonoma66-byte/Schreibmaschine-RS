# Spec 017: Export, Druckvorstufe, Preflight, „Verpacken“ & Redaktions-Diff

**Status:** Bereit zur Umsetzung  
**Baut auf:** Spec 006 (linker Import-&-Export-Drawer), Spec 010 (Ressourcen-Downloader, `archive.rs`), Spec 011 (Korrekturmarkierungen), Spec 013 (Buch-Bauplan), Spec 015 (`bib_hygiene.rs`, Quellen-Assistent), Spec 016 (`#vollbild`/Vakat/Zweispaltigkeit)  
**Ziel:** Vollständiger Ausbau des **linken Import-&-Export-Drawers** um flexible Export-Umfänge, optionale Ghostscript-Druckvorstufe (`/ebook`, PDF/X-3/4, PDF/A-2b), optionalen Pandoc-Export (DOCX, EPUB, ODT, HTML), Dokument-Import samt Struktur-Assistent, einen **einzigen zentralen Druck-Preflight** (`preflight.rs`) samt **„Verpacken“** (`.zip` via `archive.rs`) sowie einen **Redaktions-Diff** (`similar`).

---

## 1. Leitprinzip: Optionale Werkzeuge, null Zwang
Der reguläre PDF-Export über das eingebettete `sm-typst` bleibt zu **100 % autark und offline**. **Ghostscript** und **Pandoc** sind rein optionale externe Werkzeuge:

* **Automatische Erkennung (`crates/sm-core/src/tools.rs`):**
  * Sucht `gswin64c.exe` / `gs` sowie `pandoc.exe` / `pandoc` automatisch im `PATH`, an gängigen Windows-/Linux-/macOS-Standardpfaden oder an einem benutzerdefinierten Pfad aus `settings.toml`.
  * Zeigt im **linken Import-&-Export-Drawer** ein dezentes Status-Badge (*Gefunden + Version* / *Nicht installiert*).
  * Fehlt ein Werkzeug, bleiben nur die davon abhängigen Optionen mit einem kurzen Hinweis deaktiviert; der gesamte PDF-Workflow läuft uneingeschränkt weiter.

---

## 2. Export-Umfang & Titelei-Steuerung (Einheitlich für alle Formate)
Aufbauend auf dem modularen Buch-Bauplan (`[[book]]`, Spec 013) steuern zwei schlichte Schalter im linken Import-&-Export-Drawer den Umfang — einheitlich für **PDF**, **DOCX**, **ODT** und **EPUB**:

### 2.1 Umfang (`export_scope`)
* **Gesamtes Projekt:** Alle aktiven Bausteine (`include_in_export = true`).
* **Aktuelles Kapitel:** Nur die gerade geöffnete Datei (inklusive ihres Beitrags-Kopfblocks aus `[[book]]` und optional ihres Kapitel-Literaturverzeichnisses).
* **Kapitelweise (Stapel-Export):** Erzeugt auf einen Klick für jeden aktiven `type = "chapter"`-Block eine eigene Datei im gewählten Zielordner (z. B. `01_mueller.pdf`, `02_kapitel.pdf` …). Ideal in Kombination mit *Korrekturfahne + `/ebook`* für den Versand an einzelne Jahrbuch-Autoren.

### 2.2 Titelei-Schalter (`include_frontmatter`)
* **Mit Titelei (Standard bei Gesamtprojekt):** Nimmt die Vorspann-Blöcke (`schmutztitel`, `titel`, `impressum`, `inhalt`, `infobox`, `autoren`) wie im Buch-Bauplan mit.
* **Ohne Titelei:** Überspringt den Vorspann und beginnt direkt mit dem ersten Kapitel bzw. dem gewählten Einzelkapitel.

### 2.3 Korrektur-Modus (aus Spec 011)
* **Reinschrift:** Blendet `#del[...]` und `#notiz[...]` aus, übernimmt `#ins[...]` und `#sub[...]` als sauberen Text.
* **Korrekturfahne:** Rendert alle Korrekturmarkierungen und Notiz-Blasen sichtbar im Dokument.

---

## 3. Ghostscript-Nachbearbeitung & Druckvorstufe (`crates/sm-core/src/ghostscript.rs`)
Nach dem regulären Typst-PDF-Lauf im Staging-Verzeichnis kann optional ein **PDF-Ausgabeprofil** über Ghostscript nachgeschaltet werden:

| Profil | Ghostscript-Modus | Einsatzzweck |
| :--- | :--- | :--- |
| **Standard (Typst direkt)** | *Kein Ghostscript* | Schneller Alltags-Export, volle Bildqualität |
| **E-Mail / Korrekturfahne** | `-dPDFSETTINGS=/ebook` (150 DPI) | Extrem kleine Dateien für E-Mail-Versand; Schriften bleiben gestochen scharfe Vektoren, Korrekturmarkierungen bleiben erhalten |
| **Minimal (Vorschau)** | `-dPDFSETTINGS=/screen` (72 DPI) | Maximale Verkleinerung für strenge Postfach-Limits |
| **Druckvorstufe (PDF/X-3 / X-4)** | CMYK + ECI-ICC-Ausgabeprofil | Offset- & Print-on-Demand-Druckereien |
| **Langzeitarchiv (PDF/A-2b)** | Normgerechtes PDF/A | Behördenpost, Bibliotheken, Langzeitarchivierung |

### 3.1 Details zur `/ebook`-Komprimierung
* Nach dem Lauf zeigt die UI-Statusmeldung direkt die Größenersparnis an (z. B. *„Korrekturfahne gespeichert: 3,8 MB (vorher 64,2 MB)“*).
* Funktioniert nahtlos auch im **Kapitelweise (Stapel-Export)**-Modus.

### 3.2 Details zur Druckvorstufe (PDF/X)
* **ECI-ICC-Farbprofile:** Nutzt die über den Ressourcen-Downloader (Spec 010) in `<data_dir>/icc/` abgelegten Profile (z. B. *PSO Coated v3*, *PSO Uncoated v3*, *ISO Coated v2 300 %*), wählbar per Dropdown.
* **100 % K Textschwarz:** Im Druckvorstufen-Modus setzt `universal.typ` Fließtext direkt auf `cmyk(0%, 0%, 0%, 100%)`.
* **Beschnitt & Schnittmarken (optional):** Zuschaltbare 3-mm-Beschnittzugabe (`bleed = "3mm"`) inklusive dezenter Schnittmarken für randabfallende Bilder oder Umschläge.
* **Preflight-Zusammenfassung:** Bezieht Bild-DPI und Warnungen direkt aus dem einheitlichen `preflight.rs` (Abschnitt 6) — keine zweite separate DPI-Prüfung.

---

## 4. Fremdformat-Export über Pandoc (`crates/sm-core/src/pandoc.rs`)
Für die Zusammenarbeit mit Verlagen, Lektoren und E-Book-Plattformen nutzt `sm-core` das bestehende temporäre Staging (`compile_staged`):

### 4.1 Prosa-Typst-Vor-Übersetzer
Bevor Pandoc die Datei liest, löst Rust im Staging-Ordner alle projektspezifischen Prosa-Typst-Bausteine in schlichtes Standard-Typst auf:
* `#bild(...)` (inkl. `ausbruch`), halbseitiges `#vollbild(...)`, `#bildreihe(...)`, `#umfluss(...)` → Standard-`#figure(image(...), caption: [...])`
* `#zweispaltig[...]` → normaler Fließtext (Spec 016)
* `#csv-tabelle(...)` → Standard-`#table(...)`
* `#infobox(...)` und `#taxo_verzeichnis` → saubere Abschnitte / Listen
* `#anker(...)` → entfernt
* Korrekturmarkierungen (`#ins`, `#del`, `#sub`, `#notiz`) → gemäß gewähltem Modus (*Reinschrift* oder *Korrekturfahne*) aufgelöst.

### 4.2 Unterstützte Zielformate
* **Word (`.docx`):** `pandoc -f typst -t docx --citeproc` (nutzt `literatur.bib` und die gewählte `.csl` aus `projekt.toml`) plus optionales `--reference-doc` (eigene Word-Mustervorlage aus dem Projektordner oder `<data_dir>/templates/`).
* **E-Book (`.epub`):** EPUB 3 inklusive Metadaten aus `[meta]` und optionalem Titelbild.
* **LibreOffice (`.odt`)** und **Web (`.html`)** aus derselben Pipeline.

---

## 5. Dokument-Import & Struktur-Assistent (`crates/sm-core/src/import.rs`)

### 5.1 Unterstützte Quellen & Prosa-Typst-Bereinigung
* **Formate:** `.docx`, `.odt`, `.html`, `.md` (über Pandoc `-t typst`, mit schlankem Rust-Fallback für einfaches Markdown/HTML ohne Pandoc) sowie optional `.dj` (Djot-Altprojekte aus SchreibmaschinePY).
* **Automatische Bereinigung nach Prosa-Typst:**
  * Entfernt überflüssige `#box`/`#block`-Verschachtelungen und Layout-Müll.
  * Extrahiert eingebettete Medien nach `<projekt>/bilder/` und erzeugt saubere `#bild(...)`-Aufrufe.
  * Wandelt nummerierte Fußnoten-Referenzen (`[^fn7]`) direkt in saubere inline-`#footnote[...]` um.
  * Übersetzt Djot-Einzugsblöcke (`::: kein-einzug` + `>`) direkt in `#ohne-einzug[...]` und `#einzug[...]` (Spec 013).
* **Zielwahl:** Als neues Kapitel direkt in `[[book]]` des aktiven Projekts einhängen oder als neue lose `.typ`-Datei öffnen.

### 5.2 Schlanker Import-Assistent (Overlay-Modal)
Nach dem Import kann der Nutzer den Assistenten öffnen:
* **Struktur- & Formatprüfung:** Erkennt und behebt auf Klick typische Import-Altlasten (mehrfache Leerzeilen, harte Zeilenumbrüche mitten im Absatz, uneinheitliche Anführungszeichen, leere Überschriften, kaputte Tabellen).
* **Direkter Sprung für Literatur-Fußnoten:** Bietet einen Button *„Literatur & Fußnoten in Quellen-Werkstatt übernehmen…“*, der direkt in den zentralen 3-Schritt-Assistenten aus **Spec 015 §4** springt (keine doppelte Umsetzung).

---

## 6. Einheitlicher Druck-Preflight (`preflight.rs`) & „Verpacken“ (InDesign-Prinzip)
Statt verteilter Einzelprüfungen bündelt `crates/sm-core/src/preflight.rs` einen **einzigen Traversierungs-Pass** über alle aktiven Kapitel (`include_in_export = true`), `literatur.bib`, `bilder/`, `daten/` und `rezepte/`.

### 6.1 Prüfbereiche & einheitliche Ampel (`Blocker | Warnung | Hinweis`)
* **Bild-DPI & Beschnitt-Reserve:** Liest die Pixelmaße jeder referenzierten Datei in `bilder/`, berechnet anhand der tatsächlichen Druckbreite in `#bild(...)` / `#vollbild(...)` (inkl. +3 mm Beschnitt) die effektive DPI und meldet verbindlich:
  * **`< 250 DPI`:** Warnung *(Hinweis auf Zielwert 300 DPI für hochwertigen Offsetdruck)*
  * **`< 150 DPI`:** Blocker
* **Fehlende & ungenutzte Assets:** Meldet defekte Bild-, CSV- oder `.cook`-Pfade (Blocker) sowie ungenutzte Dateien in `bilder/` (Hinweis, z. B. zum Aufräumen vor dem Verpacken).
* **Lektorats-Altlasten:** Listet offene rote `#notiz(prio: "hoch")`-Blasen, unbearbeitete `#ins`/`#del`/`#sub`-Änderungen und unbelegte Zitate (Spec 012).
* **Quellen- & Struktur-Hygiene:** Ruft direkt **`bib_hygiene`** aus **Spec 015** auf (tote `@`-Keys, doppelte Schlüssel, fehlende `urldate` bei `@online`) und prüft fehlende Pflichtfelder in Jahrbuch-Beiträgen (z. B. Autoren-Ort).

### 6.2 UI & Übergabe-Paket („Verpacken“ → `.zip`)
* **Panel-Integration:** Kompakter Sub-Tab **Preflight** im **linken Import-&-Export-Drawer** mit klarer Ampel (*Grün / Gelb / Rot*), Filter nach Schweregrad und **`[→ Springen]`**-Knopf an jedem Treffer (öffnet direkt Kapitel + Zeile).
* **Übergabe-Paket („Verpacken“ → `.zip`):** Nutzt `archive.rs` (Spec 010) mit Filter-Modus `PrintPackage` und schnürt auf Klick ein autarkes Archiv für Druckerei, Verlag oder Langzeitarchiv:
  * fertiges PDF (bzw. PDF/X-Export),
  * bereinigte `projekt.toml`, `literatur.bib` und aktive `.csl`-Datei,
  * ausschließlich die **tatsächlich referenzierten** Dateien aus `bilder/`, `daten/` und `rezepte/`,
  * kompakte `PREFLIGHT_BERICHT.txt` mit Prüfzeitpunkt, Warnungen und Bild-DPI-Liste.
  * Bei offenen Blockern verlangt der Dialog eine bewusste Bestätigung (*„Trotzdem verpacken“*).

---

## 7. Redaktions-Diff (`crates/sm-core/src/diff.rs`)
Für den Redaktionsalltag, wenn Autoren überarbeitete Dateien ohne aktivierte Änderungsverfolgung zurückschicken:

* **Quelle:** Vergleicht das aktuelle Kapitel mittels **`similar`**-Crate (reines Rust, wort- und absatzgenau) gegen:
  1. einen vorhandenen Projekt-Snapshot aus `.snapshots/` (Spec 010), oder
  2. eine extern zurückgesandte Datei (`.typ` oder frisch importierte `.docx`).
* **Ansicht:** Aufgeräumter Side-by-Side- oder Inline-Diff im Overlay-Dialog mit Sprung-Buttons (*Nächste / Vorherige Änderung*) und Statistik (*+X eingefügt / −Y gelöscht*).
* **Übernahme in den Review-Fluss:** Ein Klick auf **`[Als Korrekturmarkierungen übernehmen]`** verwandelt die ausgewählten (oder alle) Abweichungen direkt in reguläre Prosa-Typst-Markierungen (`#ins[...]`, `#del[...]`, `#sub[alt][neu]`) — als einzelner CodeMirror-6-Undo-Schritt (`Strg+Z`). Danach läuft die Annahme ganz normal über den Lektorats-Tab (Spec 011).

---

## Akzeptanzkriterien (Definition of Done)
- [ ] **Werkzeug-Erkennung:** Ghostscript und Pandoc werden automatisch erkannt (inkl. eigenem Pfad in `settings.toml`); ohne sie bleibt der reguläre PDF-Export uneingeschränkt nutzbar.
- [ ] **Export-Umfang & Titelei:** *Gesamtes Projekt*, *Aktuelles Kapitel* und *Kapitelweise (Stapel-Export)* funktionieren jeweils wahlweise *Mit Titelei* und *Ohne Titelei* für alle Exportformate.
- [ ] **Ghostscript `/ebook`, PDF/X & PDF/A:** Korrekturfahnen zeigen die Größenersparnis; PDF/X-3/X-4 (ECI-ICC, 100 % K, 3 mm Bleed) und PDF/A-2b laufen sauber durch.
- [ ] **Pandoc-Export:** DOCX (inkl. `--reference-doc` und `--citeproc`), EPUB, ODT und HTML lösen Prosa-Typst-Bausteine im Staging sauber auf, ohne das Original-Manuskript zu verändern.
- [ ] **Dokument-Import:** `.docx`, `.odt`, `.html`, `.md` und `.dj` werden bereinigt nach Prosa-Typst importiert; der Struktur-Assistent repariert Import-Altlasten und verweist für Literatur-Fußnoten sauber auf Spec 015.
- [ ] **Preflight & „Verpacken“:** Ein einziger Scanner-Pass im linken Import-&-Export-Drawer erkennt Bild-DPI (inkl. Beschnitt), fehlende/ungenutzte Assets, Lektorats-Altlasten, `bib_hygiene`-Befunde und Pflichtfelder; „Verpacken“ erzeugt eine Zip-Slip-sichere `.zip` inkl. `PREFLIGHT_BERICHT.txt`.
- [ ] **Redaktions-Diff:** Vergleicht gegen `.snapshots/` und externe `.typ`/`.docx`-Dateien und wandelt Unterschiede per `Strg+Z`-fähigem Schritt in `#ins`/`#del`/`#sub` um.
