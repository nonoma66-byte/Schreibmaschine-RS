# Spec 013 — Export, Import, Korrekturfahnen & Druckvorstufe (Ghostscript & Pandoc)

**Status:** Entwurf / Bereit zur Umsetzung  
**Baut auf:** Spec 001–012 (`sm-core`, `sm-typst`, Ressourcen-Downloader, Modularer Buch-Bauplan, Linker Import/Export-Drawer)  
**Ziel:** Ausbau des linken **Import & Export**-Drawers um flexible Export-Umfänge (Gesamt, Einzelkapitel, Stapel-Export — jeweils mit oder ohne Titelei), optionale Ghostscript-Nachbearbeitung (kleine `/ebook`-Korrekturfahnen per E-Mail, PDF/X-3/4 mit ECI-ICC-Profilen, PDF/A-2b), optionalen Fremdformat-Export über Pandoc (DOCX, EPUB, ODT, HTML) sowie Dokument-Import nach Prosa-Typst samt 2-Tab-Format-Assistent.

---

## 1. Leitprinzip: Optionale Werkzeuge, null Zwang

Der reguläre PDF-Export über das eingebettete `sm-typst` bleibt zu **100 % autark und offline**. **Ghostscript** und **Pandoc** sind rein optionale externe Werkzeuge:

* **Automatische Erkennung (`crates/sm-core/src/tools.rs`):**
  * Sucht `gswin64c.exe` / `gs` sowie `pandoc.exe` / `pandoc` automatisch im `PATH`, an gängigen Windows-/Linux-/macOS-Standardpfaden oder an einem benutzerdefinierten Pfad aus `settings.toml`.
  * Zeigt im linken **Import & Export**-Drawer ein dezentes Status-Badge (*Gefunden + Version* / *Nicht installiert*).
  * Fehlt ein Werkzeug, bleiben nur die davon abhängigen Optionen mit einem kurzen Hinweis deaktiviert; der gesamte PDF-Workflow läuft uneingeschränkt weiter.

---

## 2. Export-Umfang & Titelei-Steuerung (Einheitlich für alle Formate)

Aufbauend auf dem modularen Buch-Bauplan (`[[book]]` aus Spec 011) steuern zwei schlichte Schalter im linken Export-Drawer den Umfang — einheitlich für **PDF**, **DOCX**, **ODT** und **EPUB**:

### 2.1 Umfang (`export_scope`)
* **Gesamtes Projekt:** Alle aktiven Bausteine (`include_in_export = true`).
* **Aktuelles Kapitel:** Nur die gerade geöffnete Datei (inklusive ihres Beitrags-Kopfblocks aus `[[book]]` und optional ihres Kapitel-Literaturverzeichnisses).
* **Kapitelweise (Stapel-Export):** Erzeugt auf einen Klick für jeden aktiven `type = "chapter"`-Block eine eigene Datei im gewählten Zielordner (z. B. `01_mueller.pdf`, `02_kapitel.pdf` …). Ideal in Kombination mit *Korrekturfahne + `/ebook`* für den Versand an einzelne Jahrbuch-Autoren.

### 2.2 Titelei-Schalter (`include_frontmatter`)
* **Mit Titelei (Standard bei Gesamtprojekt):** Nimmt die Vorspann-Blöcke (`schmutztitel`, `titel`, `impressum`, `inhalt`, `infobox`, `autoren`) wie im Buch-Bauplan mit.
* **Ohne Titelei:** Überspringt den Vorspann und beginnt direkt mit dem ersten Kapitel bzw. dem gewählten Einzelkapitel.

### 2.3 Korrektur-Modus (aus Spec 009)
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
* **ECI-ICC-Farbprofile:** Nutzt die über den Ressourcen-Downloader (Spec 011) in `<data_dir>/icc/` abgelegten Profile (z. B. *PSO Coated v3*, *PSO Uncoated v3*, *ISO Coated v2 300 %*), wählbar per Dropdown.
* **100 % K Textschwarz:** Im Druckvorstufen-Modus setzt `universal.typ` Fließtext direkt auf `cmyk(0%, 0%, 0%, 100%)`.
* **Beschnitt & Schnittmarken (optional):** Zuschaltbare 3-mm-Beschnittzugabe (`bleed = "3mm"`) inklusive dezenter Schnittmarken für randabfallende Bilder oder Umschläge.
* **Preflight-Zusammenfassung:** Zeigt nach dem Lauf kompakt Seitenanzahl, Ziel-Standard, eingebettete Schriften, Dateigröße und eventuelle Bilder unter **300 DPI** (aus Spec 011) an.

---

## 4. Fremdformat-Export über Pandoc (`crates/sm-core/src/pandoc.rs`)

Für die Zusammenarbeit mit Verlagen, Lektoren und E-Book-Plattformen nutzt `sm-core` das bestehende temporäre Staging (`compile_staged`):

### 4.1 Prosa-Typst-Vor-Übersetzer
Bevor Pandoc die Datei liest, löst Rust im Staging-Ordner alle projektspezifischen Prosa-Typst-Bausteine in schlichtes Standard-Typst auf:
* `#bild(...)`, `#bildreihe(...)`, `#umfluss(...)` → Standard-`#figure(image(...), caption: [...])`
* `#csv-tabelle(...)` → Standard-`#table(...)`
* `#infobox(...)` und `#taxo_verzeichnis` → saubere Abschnitte / Listen
* `#anker(...)` → entfernt
* Korrekturmarkierungen (`#ins`, `#del`, `#sub`, `#notiz`) → gemäß gewähltem Modus (*Reinschrift* oder *Korrekturfahne*) aufgelöst.

### 4.2 Unterstützte Zielformate
* **Word (`.docx`):** `pandoc -f typst -t docx --citeproc` (nutzt `literatur.bib` und die gewählte `.csl` aus `projekt.toml`) plus optionales `--reference-doc` (eigene Word-Mustervorlage aus dem Projektordner oder `<data_dir>/templates/`).
* **E-Book (`.epub`):** EPUB 3 inklusive Metadaten aus `[meta]` und optionalem Titelbild.
* **LibreOffice (`.odt`)** und **Web (`.html`)** aus derselben Pipeline.

---

## 5. Dokument-Import & 2-Tab-Format-Assistent (`crates/sm-core/src/import.rs`)

### 5.1 Unterstützte Quellen & Prosa-Typst-Bereinigung
* **Formate:** `.docx`, `.odt`, `.html`, `.md` (über Pandoc `-t typst`, mit schlankem Rust-Fallback für einfaches Markdown/HTML ohne Pandoc) sowie optional `.dj` (Djot-Altprojekte aus SchreibmaschinePY).
* **Automatische Bereinigung nach Prosa-Typst:**
  * Entfernt überflüssige `#box`/`#block`-Verschachtelungen und Layout-Müll.
  * Extrahiert eingebettete Medien nach `<projekt>/bilder/` und erzeugt saubere `#bild(...)`-Aufrufe.
  * Wandelt nummerierte Fußnoten-Referenzen (`[^fn7]`) direkt in saubere inline-`#footnote[...]` um.
* **Zielwahl:** Als neues Kapitel direkt in `[[book]]` des aktiven Projekts einhängen oder als neue lose `.typ`-Datei öffnen.

### 5.2 Optionaler 2-Tab-Import-Assistent (Overlay-Modal)
Nach dem Import kann der Nutzer den bewährten Assistenten öffnen:
* **Tab 1 — Struktur- & Formatprüfung:** Erkennt und behebt auf Klick typische Import-Altlasten (mehrfache Leerzeilen, harte Zeilenumbrüche mitten im Absatz, uneinheitliche Anführungszeichen, leere Überschriften, kaputte Tabellen).
* **Tab 2 — Fußnoten- & Quellen-Übernahme:** Listet alle erkannten Literatur-Fußnoten auf und erlaubt die offline 1-Klick-Übernahme als saubere Einträge in `literatur.bib` samt Ersetzung im Text durch `@schluessel`.

---

## 6. Explizite Nicht-Ziele für Spec 013 (Vorgemerkt für Spec 014)
* **Ghostwriter** (ruhige Offline-Wortvervollständigung per `Tab` aus Projekt, Wörterbuch & TaxoLang).
* **Papier-Lesevorschau (`F5`)** (gerenderte Buch-Leseansicht aus `sm-typst`).
* **Word-Briefvorlagen-Extraktor** (`.dotx`/`.docx` → DIN-5008-Typst-Vorlage).

---

## 7. Akzeptanzkriterien (Definition of Done)

- [ ] **Werkzeug-Erkennung:** Ghostscript und Pandoc werden automatisch erkannt (inkl. eigenem Pfad in `settings.toml`); ohne sie bleibt der reguläre PDF-Export uneingeschränkt nutzbar.
- [ ] **Export-Umfang & Titelei:** *Gesamtes Projekt*, *Aktuelles Kapitel* und *Kapitelweise (Stapel-Export)* funktionieren jeweils wahlweise *Mit Titelei* und *Ohne Titelei* für alle Exportformate.
- [ ] **Ghostscript `/ebook`:** Korrekturfahnen werden zuverlässig komprimiert, behalten scharfen Vektortext und Korrekturmarkierungen und zeigen die Dateigrößen-Ersparnis an.
- [ ] **Druckvorstufe & Archiv:** PDF/X-3 / PDF/X-4 (mit ECI-ICC-Profil, 100 % K Textschwarz, optional 3 mm Bleed) und PDF/A-2b laufen sauber durch und liefern eine Preflight-Zusammenfassung.
- [ ] **Pandoc-Export:** DOCX (inkl. `--reference-doc` und `--citeproc`), EPUB, ODT und HTML lösen Prosa-Typst-Bausteine im Staging sauber auf, ohne das Original-Manuskript zu verändern.
- [ ] **Dokument-Import:** `.docx`, `.odt`, `.html`, `.md` (und `.dj`) werden bereinigt nach Prosa-Typst importiert; der 2-Tab-Assistent repariert Struktur-Altlasten und übernimmt Literatur-Fußnoten sauber in `literatur.bib`.