# Spec 016: Moderne Bildformate, Zweispaltigkeit & Einheitliche `F5`-Vorschau + Leuchttisch

**Status:** Bereit zur Umsetzung  
**Baut auf:** Spec 001–015 (`sm-core`, `sm-typst`, Buch-Bauplan Spec 013, Korrekturfahne Spec 011)  
**Ziel:** Zwei eng verzahnte Bausteine in einem Guss: (1) modernes Buch-Layout in `universal.typ` (`#vollbild`, Vakat-Steuerung, Satzspiegel-Ausbruch, linker Kapitelbeginn, Zweispaltigkeit) und (2) **eine einzige SVG-Render-Pipeline** (`crates/sm-typst/src/preview.rs`) für die schnelle `F5`-Papier-Lesevorschau inklusive **Buch-Leuchttisch** als Doppelseiten-Miniaturübersicht.

---

## 1. Moderne Bildformate (`#vollbild`, Vakat & Satzspiegel-Ausbruch)
Alle neuen Bildformate stehen projektübergreifend in `universal.typ` sowie in der rechten **Werkstätten**-Ansicht (Bilder) bereit.

### 1.1 Ganz- & halbseitiges Vollbild (`#vollbild(...)`)
```typst
// Ganzseitig auf linker Seite mit Overlay-Textbox
#vollbild(
  "bilder/kartoffelsuppe.jpg",
  seite: "links",              // "auto" | "links" (even) | "rechts" (odd)
  hoehe: 100%,                 // 100% (ganze Seite) oder z. B. 45% (halbseitig)
  position: "oben",            // nur bei hoehe < 100%: "oben" | "unten"
  beschnitt: true,             // randabfallend bis in den 3-mm-Beschnitt (Spec 017)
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
  * Zusätzlich steht `#vakat` als eigenständiger Baustein sowie `type = "vakat"` im Buch-Bauplan (Spec 013) bereit.
* **Halbseitig (`hoehe < 100%`, z. B. `45%`):**
  * Reserviert über `place(..., float: true)` den oberen oder unteren Seitenbereich und zieht das Bild per `context` + `pad(...)` bis an die Papier-/Beschnittkanten, während der normale Satzspiegel darunter bzw. darüber weiterfließt.
  * Bei `position: "oben"` unterdrückt `universal.typ` auf dieser Seite automatisch die Kopfzeile.

### 1.2 Ausbruch aus dem Satzspiegel (`ausbruch` an `#bild(...)`)
```typst
#bild("bilder/kraeuter.jpg", ausbruch: "aussen", unterschrift: [Frische Gartenkräuter])
#bild("bilder/panorama.jpg", ausbruch: "rand", hoehe: 6cm, unterschrift: [Blick über das Elbtal])
```
* **`ausbruch: "aussen"`:** Ragt über `context` + `calc.even(here().page())` automatisch auf geraden Seiten nach links und auf ungeraden Seiten nach rechts in den Außenrand; Bildunterschrift bleibt am Satzspiegel ausgerichtet.
* **`ausbruch: "rand"`:** Läuft mitten im Fließtext über die volle Papierbreite (inkl. Beschnitt), ohne Seitenumbruch.
* **Pandoc-Fallback (Spec 017):** Sowohl `ausbruch` als auch halbseitiges `#vollbild` fallen im DOCX/EPUB-Staging automatisch auf ein reguläres 100 %-breites Bild zurück.

---

## 2. Linker Kapitelbeginn (`"left"`)
* **Global (`projekt.toml` / Presets):** `chapter_start = "auto" | "page" | "right" | "left"`
* **Buch-Bauplan (`[[book]]`):** `break = "none" | "page" | "right" | "left"`
* **Umsetzung in `universal.typ`:** `"left"` nutzt `pagebreak(weak: true, to: "even")`; eine eventuell entstehende leere rechte Ausgleichsseite bleibt automatisch eine echte Vakatseite ohne Kopfzeile und Seitenzahl.

---

## 3. Zweispaltiger Satz (`columns = 2` & `#zweispaltig[...]`)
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
  * Im Pandoc-Staging (Spec 017) wird `#zweispaltig[...]` verlustfrei in normalen Fließtext aufgelöst.

---

## 4. Einheitliche `F5`-Papier-Lesevorschau & Buch-Leuchttisch
Statt zweier getrennter Render-Pipelines nutzt die Lesevorschau **und** der Buch-Leuchttisch das eingebettete `sm-typst` im Rust-Backend, um die gesetzten Seiten direkt im Arbeitsspeicher als gestochen scharfe **SVGs** zu rendern (100 % offline, ohne temporäre PDF-Viewer).

### 4.1 Rust-Backend (`crates/sm-typst/src/preview.rs`)
* `render_preview_svgs(scope, correction_mode)` → Kompiliert das Dokument im Staging-Verzeichnis und liefert je Seite ein SVG plus kompakte Metadaten:
  * Gesamtseitenzahl & Seitenverhältnis
  * Seiten-Flags (`is_vakat`, `has_fullscreen`, `chapter_start: "left" | "right" | null`, `chapter_file`)
* **Zwei Modi für den Umfang (`scope`):**
  * **Aktuelles Kapitel (Standard):** Rendert in Millisekunden nur das aktive Kapitel (inkl. Beitrags-Kopfblock) und berechnet grob die Zielseite passend zur aktuellen Cursor-Position.
  * **Gesamtes Buch:** Rendert den kompletten aktiven Buch-Bauplan (`[[book]]`) inklusive Titelei, Inhaltsverzeichnis, Registern und Literatur.
* **Caching:** Ergebnis-SVGs werden pro Dokument-Hash im Temporärordner/Speicher gecacht, damit der Wechsel zwischen Einzelseite, Doppelseite und Leuchttisch sofort ohne Neukompilierung geschieht.

### 4.2 Ruhiges Vorschau-Overlay (`F5` / `Esc`) mit 3 Ansichtsmodi
* **Umschalten:** `F5` blendet das Papier-Overlay sanft über den Editor; `F5` oder `Esc` kehrt sofort an die exakte Cursor-Position zurück.
* **Schwebende Vorschau-Leiste:**
  * **Ansicht (3 Modi aus derselben Pipeline):**
    1. **Einzelseite:** Fokussiertes Lesen einzelner Seiten.
    2. **Doppelseiten-Aufschlag:** Links/rechts wie im aufgeschlagenen Buch, mit realistischem Falzschatten.
    3. **Buch-Leuchttisch (Raster):** Stellt Seite 1 allein rechts (Schmutztitel/Umschlag) und danach konsequent alle **geraden/ungeraden Paare (links | rechts)** als zoombare Miniatur-Doppelseiten nebeneinander dar — ideal zur Kontrolle von `#vollbild`, Vakatseiten, linkem/rechtem Kapitelbeginn und Kochbuch-Doppelseiten.
       * Markiert **Vakatseiten** dezent mit einer feinen Diagonal-Kennzeichnung (`Vakat`).
       * Zeigt kleine Badges an Seiten mit `#vollbild` oder Kapitelstart (`← Links` / `→ Rechts`).
       * Ein Doppelklick auf eine Miniatur-Seite schließt das Overlay und springt im Editor direkt in das zugehörige Kapitel.
  * **Zoom-Stufen** (`Anpassen`, `100 %`, `+` / `-`, `Strg+Mausrad`) und **Blättern** per Pfeiltasten / Bild-Auf / Bild-Ab.
  * **Reinschrift ↔ Korrekturfahne:** Live-Umschalter zwischen sauberer Druckfassung und sichtbaren Korrekturmarkierungen (`#ins`, `#del`, `#notiz`-Blasen).
  * **Kapitel ↔ Gesamtbuch:** Direkter Umschalter in der Leiste.

---

## Akzeptanzkriterien (Definition of Done)
- [ ] **`#vollbild` & Vakat:** Ganzseitige (inkl. Overlay-Textbox & Safe Zone) und halbseitige Vollbilder funktionieren mit `seite: "links" | "rechts"`, `danach: "vakat"` sowie zwei direkt aufeinanderfolgenden Vollseiten ohne überflüssige Leerseiten.
- [ ] **Satzspiegel-Ausbruch & linker Beginn:** `ausbruch: "aussen" | "rand"` reagiert korrekt auf gerade/ungerade Seiten; `chapter_start = "left"` / `break = "left"` arbeitet sauber mit Vakat-Ausgleich.
- [ ] **Zweispaltigkeit:** `columns = 2` (global & pro Baustein), `#zweispaltig[...]` inkl. `#spaltenumbruch` sowie `spalten: "alle"` an Bildern/Tabellen rendern sauber in Typst und fallen im Pandoc-Export (Spec 017) sauber zurück.
- [ ] **`F5`-Lesevorschau & Buch-Leuchttisch:** Eine einzige `preview.rs`-Pipeline rendert Kapitel und Gesamtbuch als scharfe SVGs; Einzelseite, Doppelseiten-Aufschlag, Leuchttisch (inkl. `Vakat`-Diagonalen, Badges & Doppelklick-Sprung), Zoom und Live-Wechsel *Reinschrift ↔ Korrekturfahne* funktionieren flüssig.

---

## Explizite Nicht-Ziele für Spec 016
- Cooklang-Rezeptmodul, Rezepteditor und `kochbuch.toml` sind als eigenes Domänen-Paket in **Spec 019** abgetrennt.
