# Spec 012 — TaxoLang-Notizkasten, Profil-Zettel-Editor, Kapitel-Radar & Universelle Fachverzeichnisse

**Status:** Entwurf / Bereit zur Umsetzung  
**Baut auf:** Spec 001–011 (`sm-core`, `sm-typst`, Plugin-API v3.0, Lektorat/Hunspell, Modularer Buch-Bauplan)  
**Ziel:** Native Einbindung des `taxolang`-Crates (mit Standalone-Fallback), Umzug der Projekt- & Ein-/Ausgabe-Reiter auf den linken Rand, dynamischer Profil-Zettel-Editor, inkrementeller Kapitel-Radar inkl. „Gemeinsame Auftritte“, universeller Buch-Bauplan-Baustein für Glossar/Autoren/Warenkunde/Bestimmungsbuch sowie KI-freie Weichenstellung für das spätere `text_core`-ProjektGedächtnis.

---

## 1. Ergonomische Rand-Aufteilung (Links = Buch & Material, Rechts = Werkbank)

Um den rechten Rand zu entlasten und eine klare geistige Struktur zu schaffen, werden die halbtransparenten Overlay-Drawer-Reiter klar getrennt:

* **Linker Rand — „Das Buch“ (Projekt, Wissen & Ein-/Ausgabe):**
  1. **Projekt & Buch-Bauplan** (Kapitel, Titelei, Reihenfolge, Gliederung, Snapshots)
  2. **Notizkasten (TaxoLang)** (Zettelkasten, Profil-Editor, Kapitel-Radar, Gemeinsame Auftritte)
  3. **Import & Export** (PDF/DOCX/ZIP-Ausgabe, Presets, Ränder, Dokument-Import)
* **Rechter Rand — „Die Werkbank“ (Arbeit am Text & Atmosphäre):**
  1. **Werkstätten** (Bilder, Tabellen, Formeln, Mermaid)
  2. **Lektorat** (Rechtschreibung, Korrekturmarkierungen, Synonyme, Stil, Mikrotypografie)
  3. **Atmosphäre & Themes** (Schreibtisch, Themengalerie, Ton & Ruhe)
  4. *(Reserviert für spätere Specs: KI / `text_core` und Diktat / Whisper)*

---

## 2. Rust-Backend & `taxolang`-Anbindung (`crates/sm-core/src/taxo.rs`)

### 2.1 Duale Engine: Natives Crate + Standalone-Fallback
* **Natives Crate (Standard im lokalen Workspace):** Über ein optionales Cargo-Feature `taxolang-native` (Standardmäßig aktiv, wenn `../taxolang` vorhanden ist) bindet `sm-core` das lokale Crate `taxolang` (v0.2.0) direkt nativ ohne PyO3- oder CLI-Umweg ein.
* **Eingebauter Fallback-Parser:** Ist `taxolang-native` deaktiviert (z. B. bei einem isolierten Standalone-Build), greift automatisch ein schlanker, reiner Rust-Fallback-Parser für `.taxo`-Dateien (Titel, ID, Kategorie, `parent:`, `~`-Synonyme, `#`-Tags, Key-Value-Felder, Freitext) und `.profile.toml`.

### 2.2 Plaintext-First Speicherformat & Portabilität
* **Ablageort:** `<projekt>/taxo/` — jeder Zettel ist eine einzelne, menschenlesbare UTF-8-`.taxo`-Datei; das Projektprofil liegt in `<projekt>/taxo/.profile.toml`.
* **Kein Datenbank-Cache:** Beim Öffnen eines Projekts lädt `sm-core` den Ordner in den Arbeitsspeicher und aktualisiert den Index inkrementell beim Speichern einzelner Zettel.
* **Automatischer `.zip`-Transport:** Der Ordner `taxo/` (inklusive zugehöriger Mediendateien wie `<id>.portrait.jpg`) wird vom `.zip`-Export aus Spec 011 automatisch mitgenommen.
* **Portables Kopieren aus externen Sammlungen:** Tauri-Command `import_taxo_from_external(source_path)` kopiert ausgewählte Zettel aus zentralen Recherche-/Weltbau-Ordnern samt zugehöriger Mediendateien (`.portrait.jpg`, `.png`, `.webp`) direkt nach `<projekt>/taxo/`.
* **Optionale 1-Klick-Migration:** Übernimmt bei Bedarf ältere `lexikon.yaml`- oder `zeitschiene.yaml`-Dateien aus SchreibmaschinePY-Projekten verlustfrei in `.taxo`-Zettel.

---

## 3. Linker Drawer: TaxoLang-Notizkasten & drei Sichten

Der neue linke Overlay-Drawer **Notizkasten** bietet eine ruhige, kompakte Übersicht ohne Baum-Overkill:

* **Drei umschaltbare Sichten:**
  * **Baum:** Hierarchische Darstellung über `parent:`-Verknüpfungen (ideal für Weltbau, Organisationen, Taxonomien).
  * **Kategorie:** Gruppiert nach Zettel-Kategorie (z. B. Figuren, Orte, Autoren, Zutaten, Arten, Begriffe).
  * **Chronologie:** Sortiert nach Zeit-/Datumsfeldern aus dem Profil (ersetzt die frühere `zeitschiene.yaml`).
* **Live-Filter & Suche:** Sofortige Filterung nach Titel, `~`-Synonymen, `#`-Tags und Kategorie.
* **Vorschaukarte im Drawer:** Klick auf einen Zettel zeigt direkt im Drawer Kurzinfo, optionales Porträtbild (über das Tauri-Asset-Protokoll), Aktions-Buttons (*Bearbeiten*, *Ins Manuskript*) und die Fundstellen aus dem Kapitel-Radar.

---

## 4. Dynamischer Profil-Zettel-Editor (Overlay / Maximierbar)

Das Frontend rendert den Zettel-Editor vollständig dynamisch aus `<projekt>/taxo/.profile.toml` (Vanilla JS, ohne starre Masken):

* **Formular-Ansicht:**
  * Kernfelder laut `.profile.toml` direkt sichtbar oben.
  * Einklappbarer Bereich *Weitere Felder* + Button **`[+ Feld]`** für spontane Zusatzattribute.
  * Autocomplete für `parent:`-Verknüpfungen zu bestehenden Zetteln.
  * Vertikaler Splitter zwischen Metadaten-Feldern und dem Freitext-Bereich.
* **Sigil-Hilfe & Rohtext-Umschalter:**
  * Dezente Eingabehilfe für `@` (Verweise), `~` (Synonyme), `#` (Tags) und `&` (Relationen).
  * Verlustfreier Umschalter zwischen **Formular** und **Rohtext** (direkte Bearbeitung der `.taxo`-Datei).
* **Maximierbar:** Per Button lässt sich der Editor als großes, ruhiges Overlay über den Schreibtisch aufziehen, um längere Biografien, Recherche-Notizen oder Warenkunde-Texte bequem zu verfassen.

---

## 5. Inkrementeller Kapitel- & Abschnitts-Radar

Der Radar läuft nativ in Rust im Hintergrund und aktualisiert sich inkrementell bei Textänderungen:

* **Erkannte Trefferquellen:**
  1. Zettel-Titel
  2. Alle `~`-Synonyme des Zettels
  3. Unsichtbare Prosa-Typst-Anker im Manuskript: `#anker("ID")`
* **Editor- & Export-Verhalten von `#anker("ID")`:**
  * CodeMirror 6 stellt `#anker("ID")` als winziges, dezentes Stecknadel-Icon dar (mit Tooltip des Zettel-Titels).
  * `universal.typ` definiert `#let anker(id) = none`, sodass Anker im PDF-Export komplett unsichtbar bleiben.
* **„Gemeinsame Auftritte“ (Mehrfachauswahl):**
  * Wählt der Nutzer im Notizkasten zwei oder mehr Zettel gleichzeitig aus (z. B. *Figur A + Ort B*), filtert der Radar sofort alle Kapitel und Abschnitte heraus, in denen alle gewählten Zettel gemeinsam vorkommen.
  * Ein Klick auf einen Treffer springt direkt an die exakte Zeile/Stelle im Editor.

---

## 6. Direkte Synergien mit Editor, Lektorat & Buch-Bauplan

### 6.1 Ins Manuskript einfügen
Direkt aus der Vorschaukarte oder per Kontextmenü im Editor:
* **Infobox:** `#infobox(titel: "...")[...]` (sauber in `universal.typ` gestylt).
* **Anker:** `#anker("ID")` an der Cursorposition.
* **Register-Brücke (Spec 011):** Fügt den Zettel direkt als `#reg("Begriff", art: "...")`-Eintrag im passenden Register ein.

### 6.2 Hunspell-Entlastung (Spec 009)
* `sm-core` reicht alle aktiven Zettel-Titel und `~`-Synonyme automatisch als temporäre Ausnahmeliste an `spellbook` durch, sodass Figuren-, Orts- oder Fachnamen im Manuskript nicht mehr fälschlich als Rechtschreibfehler markiert werden.

### 6.3 Universeller Buch-Bauplan-Baustein: `type = "taxo_verzeichnis"`
Ein einziger, generischer Baustein im Buch-Bauplan (Spec 011) deckt **Glossar, Autorenbiografien, Warenkunde (Kochbuch) und Bestimmungsbücher** ohne doppelte Datenpflege ab:

```toml
[[book]]
type = "taxo_verzeichnis"
title = "Warenkunde"
filter_category = "zutat"        # optional: Kategorie
filter_tag = ""                  # optional: z. B. "glossar"
filter_parent = ""               # optional: nur Unterbaum eines bestimmten Knotens
layout = "karten"                # "liste" | "glossar" | "autoren" | "karten" | "bestimmung"
fields = ["saison", "lagerung", "ersatz"]
show_portrait = true             # bindet automatisch <id>.portrait.jpg ein, falls vorhanden
sort = "alpha"                   # "alpha" (deutsch) | "tree" (Stammbaum) | "chrono"
break = "page"
```

* **Export-Staging (`sm-core` → `universal.typ`):** Beim PDF-Export filtert und sortiert Rust die passenden Zettel, löst optionale Porträt-Pfade auf und übergibt sie als strukturiertes JSON an `universal.typ`.
* **Typische Einsatzfälle:**
  * **Glossar:** `filter_tag = "glossar"`, `layout = "glossar"`
  * **Autorenbiografien (Jahrbuch):** `filter_category = "autor"`, `layout = "autoren"`, `show_portrait = true` (kombiniert sich nahtlos mit dem automatischen Autorenverzeichnis aus Spec 011)
  * **Warenkunde (Kochbuch):** `filter_category = "zutat"`, `layout = "karten"` (später direkt koppelbar mit `cooklang-rs`)
  * **Bestimmungsbuch:** `sort = "tree"`, `layout = "bestimmung"`, `show_portrait = true`

---

## 7. Weichenstellung für „ProjektGedächtnis“ (`text_core`, KI-frei)

Ohne bereits eine KI-Abhängigkeit einzuführen, stellt `crates/sm-core/src/taxo.rs` zwei saubere, interne Schnittstellen für die spätere `text_core`-Integration bereit:

1. **Kapitel-Kontextpaket (`build_chapter_context(chapter_path, section_range)`):**
   * Nutzt den laufenden Kapitel-Radar, um alle im aktuellen Kapitel bzw. Abschnitt vorkommenden Zettel als kompaktes, token-sparsames JSON-Faktenpaket (`id`, `title`, `synonyms`, `core_fields`, `relations`, `summary`) zusammenzustellen.
2. **Zettel-Entwurfs-Schnittstelle (`TaxoDraft`):**
   * Definiert ein schlankes Datenformat für ungespeicherte Zettel-Vorschläge, die der Profil-Zettel-Editor direkt als prüfbaren Entwurf (mit *Übernehmen* / *Verwerfen*) öffnen kann, ohne jemals ungefragt `.taxo`-Dateien zu überschreiben.

---

## 8. Akzeptanzkriterien (Definition of Done)

- [ ] **Rand-Aufteilung:** Projekt, Notizkasten und Import/Export sitzen sauber am linken Rand; Werkstätten, Lektorat und Atmosphäre bleiben am rechten Rand.
- [ ] **Engine & Fallback:** `taxolang` kompiliert nativ über das Feature `taxolang-native` (`../taxolang`); ein Build ohne dieses Feature liest und schreibt `.taxo`-Dateien fehlerfrei über den Rust-Fallback-Parser.
- [ ] **Notizkasten & Editor:** Alle drei Sichten (*Baum / Kategorie / Chronologie*), Live-Filter, Porträt-Vorschau sowie der dynamische, maximierbare Profil-Editor (Formular ↔ Rohtext) funktionieren zuverlässig.
- [ ] **Kapitel-Radar:** Erkennt Titel, `~`-Synonyme und `#anker("ID")`, filtert *Gemeinsame Auftritte* bei Mehrfachauswahl und springt per Klick exakt an die Textstelle.
- [ ] **Synergien:** `#infobox`, `#anker` und `#reg` lassen sich einfügen; Zettel-Titel/Synonyme werden von Hunspell (Spec 009) ignoriert.
- [ ] **Buch-Bauplan (`taxo_verzeichnis`):** Mindestens die Layouts `glossar`, `autoren`, `karten` und `bestimmung` (inkl. `sort = "tree"` und `show_portrait = true`) rendern sauber in `universal.typ`.
- [ ] **ProjektGedächtnis-Hooks:** `build_chapter_context` und `TaxoDraft` sind als saubere, KI-freie Rust-Schnittstellen mit Unit-Tests vorhanden.