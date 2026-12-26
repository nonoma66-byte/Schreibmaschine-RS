# Spec 019: Cooklang-Modul (`sm-cooklang`) & Kochbuch-Werkstatt

**Status:** Bereit zur Umsetzung  
**Baut auf:** Spec 013 (Buch-Bauplan), Spec 014 (TaxoLang-Notizkasten / Warenkunde), Spec 016 (`#vollbild`, Vakat, Zweispaltigkeit)  
**Ziel:** Wiederverwendbares Workspace-Crate `crates/sm-cooklang` (gemeinsame Basis auch für eine spätere eigenständige *Kochmaschine*), interaktive `#rezept(...)`-Karten samt kleinem `.cook`-Rezepteditor, Warenkunde-Brücke zu TaxoLang, Zutaten-Register und fertiges `kochbuch.toml`-Preset.

---

## 1. Wiederverwendbares Cooklang-Crate (`crates/sm-cooklang`)
Um Parser, Skalierung und Warenkunde-Abgleich später ohne Doppelarbeit auch in einer eigenständigen *Kochmaschine* (Desktop/Android) nutzen zu können, wird die Cooklang-Logik als eigenes Workspace-Crate gekapselt:

* **Natives Rust-Parsing via `cooklang-rs` (MIT):** Parst `.cook`-Dateien (Zutaten `@`, Kochgeschirr `#`, Timer `~`, Metadaten `>>`, Abschnitte) komplett offline. MIT-Lizenzhinweis wird in `LICENSES.txt` ergänzt.
* **Portionsskalierung & Einheiten:** Skaliert Zutatenmengen anhand von `portionen` (inkl. sinnvoller Bruch-/Dezimalrundung) und normalisiert Einheiten.
* **Plaintext-First-Ablage:** Rezepte liegen als offene `.cook`-Dateien in `<projekt>/rezepte/` und werden im Manuskript über Prosa-Typst eingebunden:
  ```typst
  #rezept("rezepte/kartoffelsuppe.cook", portionen: 4, bild: "bilder/suppe.jpg")
  ```
* **Offline-Typst-Rendering (ohne `@preview`-Download):** Beim Export-Staging serialisiert `sm-core` das geparste `cooklang::Recipe` (inkl. skalierter Mengen) als strukturiertes JSON für `universal.typ` (optional alternativ über lokal mitgeliefertes `cooklang.wasm`). Das Rezept-Layout orientiert sich am MIT-Beispiel `examples/neapolitan-pizza.typ` aus `cooklang-rs`, sauber auf Deutsch lokalisiert und an die Buchsatz-Schriften angepasst.

---

## 2. Editor-Integration, Rezepteditor & Kochbuch-Preset

### 2.1 Interaktive `#rezept(...)`-Karte (CodeMirror 6)
* Ersetzt `#rezept(...)` bei inaktivem Cursor durch eine ruhige, kompakte Karte: Rezepttitel, Portionen-Regler mit Live-Neuberechnung, Zutaten-Vorschau, `</>`-Code-Schalter und Button zum Öffnen des Rezepteditors.

### 2.2 Kleiner `.cook`-Rezepteditor (Overlay)
* Öffnet sich per Klick auf eine `#rezept(...)`-Karte oder eine `.cook`-Datei im linken Projektbaum (analog zum `TaxoCardEditor` aus Spec 014):
  * Sanfte Syntax-Hervorhebung für `@Zutat{Menge%Einheit}`, `#Geschirr{}`, `~Timer{}` und `>> Metadaten`.
  * Kleine Schnell-Buttons (*+ Zutat*, *+ Timer*, *+ Geschirr*) für rasche Korrekturen.
  * Live-Vorschau nebenan mit geparster Zutatenliste, skalierten Mengen und etwaigen Syntax-Hinweisen.

### 2.3 Warenkunde-Brücke (TaxoLang, Spec 014) & Zutaten-Register
* **Zutaten-Abgleich:** `sm-cooklang` gleicht Rezeptzutaten gegen `<projekt>/taxo/` (Titel & `~`-Synonyme) ab. Gefundene Treffer erscheinen als dezente Info-Badges (*Saison*, *Lagerung*, *Ersatz*) in der Rezeptkarte mit Klick-Sprung zum Zettel.
* **Buch-Bauplan-Baustein `type = "zutaten_register"`:** Erzeugt automatisch ein alphabetisches Zutaten-Register mit Seitenverweisen auf alle Rezepte des Buches (ergänzt `type = "taxo_verzeichnis"` für die Warenkunde aus Spec 014).
* **Preset `assets/presets/kochbuch.toml`:** Druckreifes Kochbuch-Layout mit Zutaten-Randspalte, Zeit-/Portions-Kopfzeile und sauberer Umbruch-Hygiene (Rezepte möglichst auf einer Seite oder Doppelseite; kombiniert sich ideal mit `#vollbild` und Vakat aus Spec 016).

---

## Akzeptanzkriterien (Definition of Done)
- [ ] **`sm-cooklang`:** Eigenständiges Workspace-Crate mit `cooklang-rs` (MIT), Portionsskalierung, Unit-Tests und MIT-Eintrag in `LICENSES.txt`; keine Online-`@preview`-Abhängigkeit.
- [ ] **Rezeptkarte & Editor:** `#rezept(...)` rendert als interaktive Karte in CodeMirror 6 (inkl. Portionen-Regler und TaxoLang-Warenkunde-Badges); der `.cook`-Rezepteditor öffnet und speichert `.cook`-Dateien mit Live-Vorschau.
- [ ] **Kochbuch-Preset & Register:** `kochbuch.toml` und `type = "zutaten_register"` im Buch-Bauplan liefern ein druckreifes PDF.

---

## Explizite Nicht-Ziele für Spec 019
- Keine Einkaufslisten-Funktion in Schreibmaschine RS (bleibt für die spätere eigenständige *Kochmaschine* reserviert).
- Allgemeine Layout-Features (`#vollbild`, Vakat, Ausbruch, `#zweispaltig`) liegen bereits zentral in **Spec 016**.
