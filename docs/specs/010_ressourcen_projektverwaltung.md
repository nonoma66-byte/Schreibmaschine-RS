# Spec 010: Ressourcen-Downloader, Projektverwaltung 2.0 & Einstellungs-Kaskade

**Status:** Bereit zur Umsetzung  
**Baut auf:** Spec 001–009 (`sm-core`, `ResourceResolver` aus Spec 006, linker Projekt-/Export-Rand)  
**Ziel:** Offline-fähiges, SHA-256-geprüftes Nachladen kuratierter Sprach-, Satz-, Farb- und KI-Ressourcen (bewusst **vor** dem Lektorat), professionelle Projektverwaltung (rotierende Snapshots, gemeinsames ZIP-Archiv-Modul, projektweites Suchen & Ersetzen, Projekt-Vorlagen) sowie eine dauerhafte 3-Ebenen-Kaskade für Seitenformat, Ränder und den DIN-5008-Normschutz.

---

## 1. Zentraler Ressourcen-Downloader (Opt-in & SHA-256-geprüft)
Schreibmaschine RS bleibt im regulären Betrieb zu **100 % offline**. Netzwerkzugriffe erfolgen ausschließlich auf ausdrücklichen Benutzerklick im Ressourcen-Manager (`Strg+P` → *Ressourcen verwalten…* oder über den Lektorats-/Import-&-Export-Drawer).

### 1.1 Klartext-Manifest (`assets/resources.toml`)
Kuratierte Ressourcen werden deklarativ in `assets/resources.toml` gepflegt:

```toml
[[resource]]
id = "hunspell-de-de"
category = "dictionary"          # "dictionary" | "thesaurus" | "csl" | "icc" | "whisper" | "text_core"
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
  * `icc`: ECI-ICC-Farbprofile für die Druckvorstufe (Spec 017) → `<data_dir>/icc/`
  * `whisper` / `text_core`: Vorgesehene Kategorien für Offline-Diktat (Spec 020) und lokale KI (Spec 021) inkl. späterer **★ Empfohlen**-Markierung durch `hardware.rs`.
* **Portable-Kompatibilität:** Bei vorhandenem `portable.flag` zeigt `<data_dir>` automatisch auf `./data/`.

### 1.2 Rust-Backend (`crates/sm-core/src/resources.rs` & Tauri-Commands)
* `list_resources()` → Liefert alle Manifest-Einträge inklusive lokalem Installationsstatus (`installed`, `local_path`).
* `download_resource(id)` → Lädt die Datei asynchron herunter, sendet Fortschritts-Events (`sm://resource-progress`), prüft zwingend den **SHA-256-Hash** (Abbruch & Löschen bei Abweichung), entpackt ZIP-Archive sicher über `archive.rs` mit **Zip-Slip-Schutz** (keine `..`-Pfade, keine Symlinks außerhalb des Zielordners) und verschiebt sie atomar in den Zielordner.
* `remove_resource(id)` → Entfernt eine heruntergeladene Ressource sauber aus `<data_dir>/`.
* **Live-Neuladen ohne Neustart:** Nach erfolgreichem Download aktualisiert `sm-core` sofort die verfügbaren Ressourcen über `ResourceResolver` (Wörterbücher für Spec 011, `.csl`-Stile für Spec 013/015, ICC-Profile für Spec 017).

---

## 2. Projektverwaltung 2.0 (`crates/sm-core` & linker Projekt-Drawer)

### 2.1 Rotierende Snapshots (`.snapshots/`)
* Automatische Projektsicherung beim expliziten Speichern (mit konfigurierbarem Mindestabstand, z. B. alle 10 Minuten bei Änderungen) sowie vor riskanten Aktionen (z. B. projektweites Ersetzen).
* Speicherung als kompakte Zeitstempel-Archive oder Verzeichnisse unter `<projekt>/.snapshots/` mit rotierendem Limit (Standard: letzte `20` Snapshots, konfigurierbar).
* **UI:** Schlichter Dialog *Snapshots / Versionen* im linken Projekt-Drawer zum Ansehen von Datum/Größe und gezielten Wiederherstellen einzelner Dateien oder des gesamten Stands (erstellt vor dem Wiederherstellen automatisch einen Sicherheits-Snapshot).

### 2.2 Gemeinsames ZIP-Archiv-Modul (`crates/sm-core/src/archive.rs`)
Ein einziges, Zip-Slip-sicheres Archiv-Modul für die gesamte App (wird in Spec 017 für das Druckerei-„Verpacken“ mit eigenem Filter-Modus wiederverwendet):
* `export_project_zip(target_path)` → Packt den gesamten Projektordner (inkl. `taxo/`, `rezepte/`, `literatur.bib`, `bilder/`, `daten/`), schließt dabei `.snapshots/`, temporäre Staging-Ordner und Build-Artefakte aus.
* `import_project_zip(zip_path, target_dir)` → Entpackt mit striktem **Zip-Slip-Schutz**, prüft auf `projekt.toml` und öffnet das Projekt direkt.
* `extract_zip_safe(zip_path, target_dir)` → Gemeinsamer Helfer für Ressourcen-Downloader und Projekt-Import.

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
csl = "din-1505-2.csl"           # Auflösung via ResourceResolver
mode = "both"                    # "global" | "chapter" | "both"

[footnotes]
numbering = "chapter"            # "project" | "chapter" | "page"

[project_ui]
theme = ""                       # Optionales Projekt-Theme
hunspell_lang = "de_DE"
word_goal = 50000
```

* **UI-Verhalten:** Im linken **Import-&-Export-Drawer** und im Dialog *Projekteinstellungen* passt sich die Rand-Maske automatisch an `binding` an (`Innen / Außen + Bindekorrektur` bei doppelseitig; `Links / Rechts` bei einseitig). Ein Button *„Preset-Standard“* entfernt Abweichungen aus `[layout.overrides]`.

### 3.2 Ebene 2 — Lose Einzeldokumente (ohne `projekt.toml`)
* Temporäre Änderungen im linken Import-&-Export-Drawer merkt sich `sm-core` in `settings.toml`.
* Für dauerhafte Einstellungen direkt an einer einzelnen `.typ`-Datei (100 % Plaintext-First & valides Typst) unterstützt `sm-core` einen optionalen Kopf-Kommentar in Zeile 1:
  ```typst
  // @sm preset="fachartikel_a4" paper="a4" margin="20mm,20mm,25mm,20mm"
  ```
* CodeMirror klappt diese Kopfzeile im Editor zu einer dezenten, klickbaren Info-Zeile (*„Layout: Fachartikel A4 · angepasst“*) zusammen.

### 3.3 Ebene 3 — Sonderfall DIN-5008-Briefe (`margin_mode = "din5008"`)
* Presets deklarieren `margin_mode = "free"` (Standard) oder `margin_mode = "din5008"`.
* Bei `margin_mode = "din5008"` werden freie Rand-Felder ausgeblendet, um das Anschriftenfeld im Sichtfenster sowie Falz- und Lochmarken zu schützen. Stattdessen zeigt die UI gezielte Brief-Schalter (*Form B / Form A*, *Absender-Profil* aus Spec 018, *Falz-/Lochmarken*, *rechter Rand*, *Fußzeilenhöhe*).
* Ein optionaler Schalter *„Norm-Sperre aufheben“* erlaubt bei Bedarf dennoch volle manuelle Kontrolle.

---

## Akzeptanzkriterien (Definition of Done)
- [ ] **Ressourcen-Downloader:** Hunspell-Wörterbücher, OpenThesaurus und CSL-Stile lassen sich opt-in mit SHA-256-Prüfung herunterladen, sicher über `archive.rs` entpacken und ohne Neustart über `ResourceResolver` nutzen.
- [ ] **Projektverwaltung 2.0:** Rotierende Snapshots (`.snapshots/`), `.zip`-Export/-Import (Zip-Slip-sicher), projektweites Suchen & Ersetzen (`Strg+Umschalt+H`) und die 4 Projekt-Vorlagen funktionieren zuverlässig.
- [ ] **Einstellungen & Ränder:** Seitenformat/Ränder lassen sich in `projekt.toml` dauerhaft speichern, für lose Einzeldokumente über `// @sm ...` sichern und bei `din5008`-Briefen normgeschützt bedienen.

---

## Explizite Nicht-Ziele für Spec 010
- Modularer Buch-Bauplan (`[[book]]`), CSL-/Register-Ausbau, Fußnoten-Apparat und Buchsatz-Basics folgen getrennt in **Spec 013**.
- Brief-Profile und Word-Briefvorlagen-Extraktor folgen in **Spec 018**.
