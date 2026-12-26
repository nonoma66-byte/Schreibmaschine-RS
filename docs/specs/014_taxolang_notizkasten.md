# Spec 014: TaxoLang-Notizkasten, Profil-Editor, Kapitel-Radar & Fachverzeichnisse

**Status:** Bereit zur Umsetzung  
**Baut auf:** Spec 006 (Rand-Aufteilung bereits umgesetzt), Spec 010 (ZIP-Transport), Spec 011 (`ProjectVocabulary`), Spec 013 (Modularer Buch-Bauplan)  
**Ziel:** Native Einbindung des `taxolang`-Crates (mit Standalone-Fallback), linker Drawer **Notizkasten**, dynamischer Profil-Zettel-Editor, inkrementeller Kapitel-Radar inkl. „Gemeinsame Auftritte“, universeller Buch-Bauplan-Baustein `taxo_verzeichnis` (für Glossar, Autorenbiografien, Warenkunde & Bestimmungsbuch) sowie KI-freie Weichenstellung für das spätere `text_core`-ProjektGedächtnis (Spec 021).

---

## 1. Rust-Backend & `taxolang`-Anbindung (`crates/sm-core/src/taxo.rs`)

### 1.1 Duale Engine: Natives Crate + Standalone-Fallback
* **Natives Crate (Standard im lokalen Workspace):** Über ein optionales Cargo-Feature `taxolang-native` (standardmäßig aktiv, wenn `../taxolang` vorhanden ist) bindet `sm-core` das lokale Crate `taxolang` (v0.2.0) direkt nativ ohne PyO3- oder CLI-Umweg ein.
* **Eingebauter Fallback-Parser:** Ist `taxolang-native` deaktiviert (z. B. bei einem isolierten Standalone-Build), greift automatisch ein schlanker, reiner Rust-Fallback-Parser für `.taxo`-Dateien (Titel, ID, Kategorie, `parent:`, `~`-Synonyme, `#`-Tags, Key-Value-Felder, Freitext) und `.profile.toml`.

### 1.2 Plaintext-First Speicherformat & Portabilität
* **Ablageort:** `<projekt>/taxo/` — jeder Zettel ist eine einzelne, menschenlesbare UTF-8-`.taxo`-Datei; das Projektprofil liegt in `<projekt>/taxo/.profile.toml`.
* **Kein Datenbank-Cache:** Beim Öffnen eines Projekts lädt `sm-core` den Ordner in den Arbeitsspeicher und aktualisiert den Index inkrementell beim Speichern einzelner Zettel.
* **Automatischer `.zip`-Transport:** Der Ordner `taxo/` (inklusive zugehöriger Mediendateien wie `<id>.portrait.jpg`) wird vom `.zip`-Export (`archive.rs`, Spec 010) automatisch mitgenommen.
* **Portables Kopieren aus externen Sammlungen:** Tauri-Command `import_taxo_from_external(source_path)` kopiert ausgewählte Zettel aus zentralen Recherche-/Weltbau-Ordnern samt zugehöriger Mediendateien (`.portrait.jpg`, `.png`, `.webp`) direkt nach `<projekt>/taxo/`.
* **Optionale 1-Klick-Migration:** Übernimmt bei Bedarf ältere `lexikon.yaml`- oder `zeitschiene.yaml`-Dateien aus SchreibmaschinePY-Projekten verlustfrei in `.taxo`-Zettel.

---

## 2. Linker Drawer: TaxoLang-Notizkasten & drei Sichten
Der linke Overlay-Drawer **Notizkasten** (Links = „Das Buch“, Spec 006) bietet eine ruhige, kompakte Übersicht ohne Baum-Overkill:

* **Drei umschaltbare Sichten:**
  * **Baum:** Hierarchische Darstellung über `parent:`-Verknüpfungen (ideal für Weltbau, Organisationen, Taxonomien).
  * **Kategorie:** Gruppiert nach Zettel-Kategorie (z. B. Figuren, Orte, Autoren, Zutaten, Arten, Begriffe).
  * **Chronologie:** Sortiert nach Zeit-/Datumsfeldern aus dem Profil (ersetzt die frühere `zeitschiene.yaml`).
* **Live-Filter & Suche:** Sofortige Filterung nach Titel, `~`-Synonymen, `#`-Tags und Kategorie.
* **Vorschaukarte im Drawer:** Klick auf einen Zettel zeigt direkt im Drawer Kurzinfo, optionales Porträtbild (über das Tauri-Asset-Protokoll), Aktions-Buttons (*Bearbeiten*, *Ins Manuskript*) und die Fundstellen aus dem Kapitel-Radar.

---

## 3. Dynamischer Profil-Zettel-Editor (Overlay / Maximierbar)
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

## 4. Inkrementeller Kapitel- & Abschnitts-Radar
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

## 5. Direkte Synergien mit Editor, `ProjectVocabulary` & Buch-Bauplan

### 5.1 Ins Manuskript einfügen
Direkt aus der Vorschaukarte oder per Kontextmenü im Editor:
* **Infobox:** `#infobox(titel: "...")[...]` (sauber in `universal.typ` gestylt).
* **Anker:** `#anker("ID")` an der Cursorposition.
* **Register-Brücke (Spec 013):** Fügt den Zettel direkt als `#reg("Begriff", art: "...")`-Eintrag im passenden Register ein.

### 5.2 Anbindung an `ProjectVocabulary` (Spec 011)
* `sm-core` speist alle aktiven Zettel-Titel und `~`-Synonyme automatisch in `ProjectVocabulary` (`vocabulary.rs`, Spec 011) ein.
* Dadurch profitieren sofort ohne Doppelarbeit:
  1. **Hunspell (Spec 011):** Figuren-, Orts- und Fachnamen werden nicht mehr fälschlich als Rechtschreibfehler markiert.
  2. **Whisper-Kontext-Prompt (Spec 020):** Bessere Erkennung von Eigennamen beim Diktat.
  3. **Hybrid-Ghostwriter (Spec 022):** Intelligente Wortvervollständigung für Projektnamen.

### 5.3 Universeller Buch-Bauplan-Baustein: `type = "taxo_verzeichnis"`
Ein einziger, generischer Baustein im Buch-Bauplan (Spec 013) deckt **Glossar, Autorenbiografien, Warenkunde (Kochbuch) und Bestimmungsbücher** ohne doppelte Datenpflege ab:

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
  * **Autorenbiografien (Jahrbuch):** `filter_category = "autor"`, `layout = "autoren"`, `show_portrait = true` (kombiniert sich nahtlos mit dem automatischen Autorenverzeichnis aus Spec 013)
  * **Warenkunde (Kochbuch):** `filter_category = "zutat"`, `layout = "karten"` (direkt gekoppelt mit `sm-cooklang` in Spec 019)
  * **Bestimmungsbuch:** `sort = "tree"`, `layout = "bestimmung"`, `show_portrait = true`

---

## 6. Weichenstellung für „ProjektGedächtnis“ (`text_core`, KI-frei)
Ohne bereits eine KI-Abhängigkeit einzuführen, stellt `crates/sm-core/src/taxo.rs` zwei saubere, interne Schnittstellen für die spätere `text_core`-Integration (**Spec 021**) bereit:

1. **Kapitel-Kontextpaket (`build_chapter_context(chapter_path, section_range)`):**
   * Nutzt den laufenden Kapitel-Radar, um alle im aktuellen Kapitel bzw. Abschnitt vorkommenden Zettel als kompaktes, token-sparsames JSON-Faktenpaket (`id`, `title`, `synonyms`, `core_fields`, `relations`, `summary`) zusammenzustellen.
2. **Zettel-Entwurfs-Schnittstelle (`TaxoDraft`):**
   * Definiert ein schlankes Datenformat für ungespeicherte Zettel-Vorschläge, die der Profil-Zettel-Editor direkt als prüfbaren Entwurf (mit *Übernehmen* / *Verwerfen*) öffnen kann, ohne jemals ungefragt `.taxo`-Dateien zu überschreiben.

---

## Akzeptanzkriterien (Definition of Done)
- [ ] **Engine & Fallback:** `taxolang` kompiliert nativ über das Feature `taxolang-native` (`../taxolang`); ein Build ohne dieses Feature liest und schreibt `.taxo`-Dateien fehlerfrei über den Rust-Fallback-Parser.
- [ ] **Notizkasten & Editor:** Alle drei Sichten (*Baum / Kategorie / Chronologie*), Live-Filter, Porträt-Vorschau sowie der dynamische, maximierbare Profil-Editor (Formular ↔ Rohtext) funktionieren zuverlässig.
- [ ] **Kapitel-Radar:** Erkennt Titel, `~`-Synonyme und `#anker("ID")`, filtert *Gemeinsame Auftritte* bei Mehrfachauswahl und springt per Klick exakt an die Textstelle.
- [ ] **Synergien:** `#infobox`, `#anker` und `#reg` lassen sich einfügen; Zettel-Titel/Synonyme fließen automatisch in `ProjectVocabulary` (Hunspell-Entlastung).
- [ ] **Buch-Bauplan (`taxo_verzeichnis`):** Mindestens die Layouts `glossar`, `autoren`, `karten` und `bestimmung` (inkl. `sort = "tree"` und `show_portrait = true`) rendern sauber in `universal.typ`.
- [ ] **ProjektGedächtnis-Hooks:** `build_chapter_context` und `TaxoDraft` sind als saubere, KI-freie Rust-Schnittstellen mit Unit-Tests vorhanden.

---

## Explizite Nicht-Ziele für Spec 014
- KI-gestützte Zettelentwürfe und Konsistenz-Checks folgen erst in **Spec 021**.
- TaxoLang-Randglossar in der Tufte-Marginalienspalte folgt als Post-v1.0-Feature in **Spec 024**.
