# Spec 017 — Cooklang-Modul, Kochbuch-Werkstatt, Moderne Bildformate & Zweispaltigkeit

**Status:** Entwurf / Bereit zur Umsetzung  
**Baut auf:** Spec 001–016 (`sm-core`, `sm-typst`, CodeMirror 6, Bilder-Werkstatt, Buch-Bauplan, TaxoLang-Notizkasten, Druckvorstufe/Beschnitt, Pandoc-Staging)  
**Ziel:** Wiederverwendbares `sm-cooklang`-Crate (Basis auch für eine spätere *Kochmaschine*), interaktive `#rezept(...)`-Karten samt kleinem `.cook`-Rezepteditor, Warenkunde-Brücke zu TaxoLang, fertiges `kochbuch.toml`-Preset sowie Ausbau von `universal.typ` um `#vollbild(...)` (ganz- & halbseitig, Vakat-Steuerung), Satzspiegel-Ausbruch an `#bild(...)`, linken Kapitelbeginn (`"left"`) und zweispaltigen Satz.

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
* **Bewusstes Nicht-Ziel:** Keine Einkaufslisten-Funktion in Schreibmaschine RS (bleibt für die spätere Koch-App reserviert).

---

## 2. Editor-Integration, Rezepteditor & Kochbuch-Preset

### 2.1 Interaktive `#rezept(...)`-Karte (CodeMirror 6)
* Ersetzt `#rezept(...)` bei inaktivem Cursor durch eine ruhige, kompakte Karte: Rezepttitel, Portionen-Regler mit Live-Neuberechnung, Zutaten-Vorschau, `</>`-Code-Schalter und Button zum Öffnen des Rezepteditors.

### 2.2 Kleiner `.cook`-Rezepteditor (Overlay)
* Öffnet sich per Klick auf eine `#rezept(...)`-Karte oder eine `.cook`-Datei im linken Projektbaum (analog zum `TaxoCardEditor`):
  * Sanfte Syntax-Hervorhebung für `@Zutat{Menge%Einheit}`, `#Geschirr{}`, `~Timer{}` und `>> Metadaten`.
  * Kleine Schnell-Buttons (*+ Zutat*, *+ Timer*, *+ Geschirr*) für rasche Korrekturen.
  * Live-Vorschau nebenan mit geparster Zutatenliste, skalierten Mengen und etwaigen Syntax-Hinweisen.

### 2.3 Warenkunde-Brücke (TaxoLang, Spec 012) & Zutaten-Register
* **Zutaten-Abgleich:** `sm-cooklang` gleicht Rezeptzutaten gegen `<projekt>/taxo/` (Titel & `~`-Synonyme) ab. Gefundene Treffer erscheinen als dezente Info-Badges (*Saison*, *Lagerung*, *Ersatz*) in der Rezeptkarte mit Klick-Sprung zum Zettel.
* **Buch-Bauplan-Baustein `type = "zutaten_register"`:** Erzeugt automatisch ein alphabetisches Zutaten-Register mit Seitenverweisen auf alle Rezepte des Buches (ergänzt `type = "taxo_verzeichnis"` für die Warenkunde).
* **Preset `assets/presets/kochbuch.toml`:** Druckreifes Kochbuch-Layout mit Zutaten-Randspalte, Zeit-/Portions-Kopfzeile und sauberer Umbruch-Hygiene (Rezepte möglichst auf einer Seite oder Doppelseite).

---

## 3. Moderne Bildformate (`#vollbild`, Vakat & Satzspiegel-Ausbruch)

Alle neuen Bildformate stehen projektübergreifend in `universal.typ` sowie in der rechten **Bilder-Werkstatt** bereit.

### 3.1 Ganz- & halbseitiges Vollbild (`#vollbild(...)`)
```typst
// Ganzseitig auf linker Seite mit Overlay-Textbox
#vollbild(
  "bilder/kartoffelsuppe.jpg",
  seite: "links",              // "auto" | "links" (even) | "rechts" (odd)
  hoehe: 100%,                 // 100% (ganze Seite) oder z. B. 45% (halbseitig)
  position: "oben",            // nur bei hoehe < 100%: "oben" | "unten"
  beschnitt: true,             // randabfallend bis in den 3-mm-Beschnitt (Spec 013)
  danach: "auto",              // "auto" | "vakat" (leere Rückseite ohne Kopf-/Fußzeile)
  box_position: "unten-links", // "oben-links" | "oben-rechts" | "mitte" | "unten-links" | "unten-rechts" | "unten-band"
  box_stil: "hell",            // "hell" | "dunkel" | "rahmen"
)[
  == Großmutters Kartoffelsuppe
  Am besten schmeckt sie am zweiten Tag.
]
```

* **Ganzseitig (`hoehe: 100%`):**
  * Nutzt `#pagebreak(to: "even" | "odd", weak: true)` für exakte Seitenwahl (links/rechts) ohne ungewollte Extraseiten.
  * Läuft in eigener `#page(margin: 0pt, header: none, footer: none, columns: 1)`-Kapsel mit `fit: "cover"` (bei aktivem Druckvorstufen-Beschnitt automatisch +3 mm). Seitenzählung läuft still weiter.
  * Optionale Textbox `[...]` wird über `#place(...)` mit festem **Sicherheitsabstand zum Rand (Safe Zone)** gesetzt.
* **Vakat-Steuerung & aufeinanderfolgende Vollseiten:**
  * `danach: "vakat"` fügt direkt nach der Vollseite eine garantierte weiße Rückseite ohne Kopfzeile und Seitenzahl ein (ideal für Kapiteltrenner auf rechts → leere Rückseite links → Kapitelstart rechts).
  * `danach: "auto"` erlaubt zwei `#vollbild(...)` direkt hintereinander (z. B. Kapiteltrenner rechts + Foto auf der Rückseite links + Rezept rechts, oder Bild-Doppelseiten) ohne Leerseite dazwischen.
  * Zusätzlich steht `#vakat` als eigenständiger Baustein sowie `type = "vakat"` im Buch-Bauplan bereit.
* **Halbseitig (`hoehe < 100%`, z. B. `45%`):**
  * Reserviert über `place(..., float: true)` den oberen oder unteren Seitenbereich und zieht das Bild per `context` + `pad(...)` bis an die Papier-/Beschnittkanten, während der normale Satzspiegel darunter bzw. darüber weiterfließt.
  * Bei `position: "oben"` unterdrückt `universal.typ` auf dieser Seite automatisch die Kopfzeile.

### 3.2 Ausbruch aus dem Satzspiegel (`ausbruch` an `#bild(...)`)
```typst
#bild("bilder/kraeuter.jpg", ausbruch: "aussen", unterschrift: [Frische Gartenkräuter])
#bild("bilder/panorama.jpg", ausbruch: "rand", hoehe: 6cm, unterschrift: [Blick über das Elbtal])
```
* **`ausbruch: "aussen"`:** Ragt über `context` + `calc.even(here().page())` automatisch auf geraden Seiten nach links und auf ungeraden Seiten nach rechts in den Außenrand; Bildunterschrift bleibt am Satzspiegel ausgerichtet.
* **`ausbruch: "rand"`:** Läuft mitten im Fließtext über die volle Papierbreite (inkl. Beschnitt), ohne Seitenumbruch.
* **Pandoc-Fallback (Spec 013):** Sowohl `ausbruch` als auch halbseitiges `#vollbild` fallen im DOCX/EPUB-Staging automatisch auf ein reguläres 100 %-breites Bild zurück.

---

## 4. Linker Kapitelbeginn (`"left"`)

* **Global (`projekt.toml` / Presets):** `chapter_start = "auto" | "page" | "right" | "left"`
* **Buch-Bauplan (`[[book]]`):** `break = "none" | "page" | "right" | "left"`
* **Umsetzung in `universal.typ`:** `"left"` nutzt `pagebreak(weak: true, to: "even")`; eine eventuell entstehende leere rechte Ausgleichsseite bleibt automatisch eine echte Vakatseite ohne Kopfzeile und Seitenzahl.

---

## 5. Zweispaltiger Satz (`columns = 2` & `#zweispaltig[...]`)

* **Global & pro Baustein:** `columns = 1 | 2` (plus optional `column_gutter = "5mm"`) in `projekt.toml`, Presets und einzelnen `[[book]]`-Blöcken (z. B. Register, Glossar, Warenkunde, einzelne Jahrbuch-Beiträge).
  * Auf zweispaltigen Seiten stehen Kapitelüberschriften und Jahrbuch-Beitragsköpfe per `place(top, scope: "parent", float: true)` automatisch über beide Spalten; Fußnoten sammeln sich sauber über die volle Seitenbreite.
* **Abschnittsweise im Fließtext:**
  ```typst
  #zweispaltig(abstand: 5mm, linie: false)[
    Linke Spalte ...
    #spaltenumbruch
    Rechte Spalte ...
  ]
  ```
* **Bilder & Tabellen in zwei Spalten:**
  * Standard-`#bild(...)` skaliert auf Spaltenbreite.
  * `spalten: "alle"` an `#bild(...)` und `#csv-tabelle(...)` hebt breite Elemente über `scope: "parent", float: true` sauber über beide Spalten.
  * `#umfluss(...)` fällt bei `columns == 2` automatisch auf ein spaltenbreites `#bild(...)` zurück.
  * Im Pandoc-Staging (Spec 013) wird `#zweispaltig[...]` verlustfrei in normalen Fließtext aufgelöst.

---

## 6. Akzeptanzkriterien (Definition of Done)

- [ ] **`sm-cooklang`:** Eigenständiges Workspace-Crate mit `cooklang-rs` (MIT), Portionsskalierung, Unit-Tests und MIT-Eintrag in `LICENSES.txt`; keine Online-`@preview`-Abhängigkeit.
- [ ] **Rezeptkarte & Editor:** `#rezept(...)` rendert als interaktive Karte in CodeMirror 6 (inkl. Portionen-Regler und TaxoLang-Warenkunde-Badges); der `.cook`-Rezepteditor öffnet und speichert `.cook`-Dateien mit Live-Vorschau.
- [ ] **Kochbuch-Preset & Register:** `kochbuch.toml` und `type = "zutaten_register"` im Buch-Bauplan liefern ein druckreifes PDF.
- [ ] **`#vollbild` & Vakat:** Ganzseitige (inkl. Overlay-Textbox & Safe Zone) und halbseitige Vollbilder funktionieren mit `seite: "links" | "rechts"`, `danach: "vakat"` sowie zwei direkt aufeinanderfolgenden Vollseiten ohne überflüssige Leerseiten.
- [ ] **Satzspiegel-Ausbruch & linker Beginn:** `ausbruch: "aussen" | "rand"` reagiert korrekt auf gerade/ungerade Seiten; `chapter_start = "left"` / `break = "left"` arbeitet sauber mit Vakat-Ausgleich.
- [ ] **Zweispaltigkeit:** `columns = 2` (global & pro Baustein), `#zweispaltig[...]` inkl. `#spaltenumbruch` sowie `spalten: "alle"` an Bildern/Tabellen rendern sauber in Typst und fallen im Pandoc-Export sauber zurück.