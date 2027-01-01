# Spec 024 (Post-v1.0): Marginalien-Layout, TaxoLang-Randglossar & Historischer Satz

**Status:** Post-v1.0 / Konzept  
**Baut auf:** Spec 006 (`#gesperrt[...]`, Glyphen-Plugin), Spec 014 (TaxoLang-Notizkasten), Spec 023 (Setzkasten / `vtracer`)  
**Ziel:** Erweiterung von `universal.typ`, `sm-core` und CodeMirror 6 um zwei eng verwandte Buchsatz-Welten:
1. Ein vollwertiges **Marginalien-Layout (Tufte-Modus)** mit breiter Außenrand-Spalte für Rand-Fußnoten (*Sidenotes*), Rand-Bilder, einen **vertikalen Zeitstrahl** und ein direkt an **TaxoLang** gekoppeltes **Randglossar** (ideal für Romane, Biografien und Sachbücher).
2. Ein sauberes Prosa-Typst-Instrumentarium für den **historischen Satz** (übergeschriebene Vokale, Rubrizierungen, synoptischer Satz, erweitertes `#gesperrt[...]` mit Zwangsligatur-Schutz und Maniculae).

---

## 1. Marginalien-Layout (Tufte-Modus in `universal.typ`)
Über einen einfachen Schalter im Preset oder in `projekt.toml` wechselt das Buch in ein asymmetrisches Layout mit breiter Außenrand-Spalte:

```toml
[layout.margin_column]
enabled = true
width = "48mm"              # Breite der Außenrand-Spalte
gutter = "6mm"              # Abstand zum Haupttext
footnotes = "margin"        # "bottom" (klassisch) | "margin" (Sidenotes)
```

### 1.1 Automatische Spiegelung & Kollisionsschutz
- Über `context` + `calc.even(here().page())` wandert die Marginalienspalte auf geraden (linken) Seiten automatisch nach links und auf ungeraden (rechten) Seiten nach rechts.
- Stehen zwei Rand-Elemente dicht untereinander, verschiebt `universal.typ` das untere Element automatisch nach unten, sodass es niemals zu Überlappungen kommt.

### 1.2 Rand-Fußnoten (*Sidenotes*) — ohne neues Markup
- Im Manuskript bleibt alles beim Standard-`#footnote[...]`.
- Ist `footnotes = "margin"` aktiv, leitet `universal.typ` alle Fußnoten automatisch auf Zeilenhöhe in den Außenrand um.

### 1.3 Randglossen, Folio-Angaben & Randbilder
- `#rand[fol. 12r]` — setzt Stichworte, Quellen-Blattangaben oder kurze Kommentare bündig neben die aktuelle Zeile in den Außenrand.
- `#randbild("bilder/wappen.svg", text: [Stadtwappen 1540])` — platziert kleine Porträts, Wappen oder Karten-Ausschnitte direkt in der Randspalte.

### 1.4 Vertikaler Zeitstrahl am Rand
Für Chroniken, Biografien, Jahrbücher und historische Romane:
```typst
#zeit("1524", "Bauernkrieg")
Im Frühjahr des Jahres 1524 breiteten sich die Unruhen rasch aus ...
```
- Im Außenrand läuft eine feine vertikale Linie über die Höhe des Satzspiegels.
- Exakt auf Höhe des `#zeit(...)`-Markers setzt Typst einen Knotenpunkt (oder ein kleines Vektor-Symbol) mit Jahreszahl und Kurztext.
- **Seitenübergreifende Orientierung:** Auf Folgeseiten ohne neuen Marker läuft die Linie optional dezent weiter und zeigt oben am Rand klein die zuletzt aktive Jahreszahl.
- **Abgrenzung zu Spec 033:** Eigenständige Block-Zeitstrahlen und 2-Spur-Synchronopsen (```` ```zeitstrahl ````) werden separat in [`033_zeitstrahl_synchronopse.md`](033_zeitstrahl_synchronopse.md) (`zeitstrahl.wasm`) umgesetzt.

---

## 2. TaxoLang-Randglossar (für Romane & Sachbücher)
Direkte Brücke zum bestehenden TaxoLang-Notizkasten (`<projekt>/taxo/`, Spec 014) inklusive `~`-Synonymen:

- **Expliziter Aufruf:** `#glossar("Gaffelsegel")` (oder `#glossar("begriff", text: [eigene Kurzform])`).
- **Optionaler Automatik-Modus (Preset-Schalter `glossary_auto_first = true`):** `sm-core` gleicht beim Export-Staging den Kapiteltext gegen markierte Glossar-Zettel aus `<projekt>/taxo/` ab und injiziert bei der **Erstnennung pro Kapitel** automatisch die Kurzdefinition in den Außenrand.
- **Darstellung im Rand:** Fett gesetzter Begriff + kompakte 1–3-zeilige Erklärung aus dem TaxoLang-Zettel — der Leser muss weder bei Fantasy-/Dialektbegriffen noch bei historischen Fachwörtern hinten im Anhang blättern.

---

## 3. Historischer Satz & Mittelalter-Bausteine
Alle Bausteine bleiben schlichtes Prosa-Typst im Manuskript und funktionieren ohne externe Spezialprogramme.

### 3.1 Übergeschriebene Buchstaben (`uͤ`, `uͦ`, `oͤ`, `aͤ`)
- **Unicode-First im Manuskript:** Im Text stehen reguläre, durchsuchbare Unicode-Kombinationen (z. B. `u\u{0364}` für *uͤ*, `u\u{0366}` für *uͦ*).
- **Automatischer Typst-Fallback:** Falls die gewählte Brotschrift keine kombinierten mittelalterlichen Zeichen enthält, fängt `universal.typ` diese per `#show`-Regel ab und stapelt das hochgestellte Zeichen in der aktiven Brotschrift exakt zentriert über dem Grundbuchstaben (erbt Schriftart, Größe, Farbe und Kursivstellung).
- Zusätzlich steht ein expliziter Helfer `#ueber("u", "e")` für seltene Kombinationen bereit.

### 3.2 Rubrizierungen (Gliederung im laufenden Text)
- `#rubrum[Ein ander spise von hůnern.]` — setzt rote Überschriften/Rezept-Einleitungen mitten im laufenden Absatz ohne Umbruch (Farbe aus Preset, im Druck als CMYK).
- `#rubr[D]` — zeichnet einen feinen senkrechten roten Zierstrich durch den normalen schwarzen Anfangsbuchstaben eines Satzes.
- `#alinea` — setzt das klassische mittelalterliche Absatzzeichen mitten in die Zeile (wahlweise als Typografie-Glyphe `¶` oder als per `vtracer` vektorisiertes Handschriften-SVG aus Spec 023). Über eine Preset-Option (`alinea_alternate = true`) wechselt Typst per `counter("alinea")` automatisch zwischen **Zinnoberrot** und **Ultramarinblau**.

### 3.3 Synoptischer Satz (Original & Übersetzung)
```typst
#synopse[
  Daz buͦch von guͦter spise ...
][
  Das Buch von guter Speise ...
]
```
- Rendert Original und moderne Übersetzung in einem 2-Spalten-Grid **absatzweise exakt auf gleicher Höhe**.

### 3.4 Weitere historische Satz-Helfer
- **Erweitertes `#gesperrt[...]` (aus Spec 006 — kein zweites `#sperr`-Makro):** Erweitert den Zeichenabstand (Standard `0.12em`, im historischen Modus optional `0.15em`) und hält per Preset-Option (`keep_zwangsligaturen = true`) Zwangsligaturen (`ch`, `ck`, `tz`, `st`) optisch zusammen.
- **Antiqua-Wechsel in Fraktur (`#antiqua[...]`):** Schaltet für Fremdwörter, lateinische Zitate oder Namen auf die im Preset definierte Antiqua-Partnerschrift um.
- **Historische Ligaturen & langes s (`ſ`):** Preset-Schalter für Typst-OpenType-Features (`historical-ligatures: true`).
- **Spitzkolumne (`#spitzkolumne[...]`):** Lässt die letzten Zeilen eines Kapitels zentriert dreieckig auslaufen (*Cul-de-lampe*).
- **Maniculae (`#manicula`):** Setzt eine kleine vektorisierte Zeigehand (aus dem Setzkasten, Spec 023) bündig in den Außenrand neben die aktuelle Zeile.

---

## 4. Editor-Integration (CodeMirror 6) & Dual-Export
- **Live-Preview im Editor:**
  - `#rubrum[...]` erscheint direkt in Rubrikrot, `#alinea` als kleines rotes Absatzzeichen.
  - `#zeit(...)`, `#rand[...]` und `#glossar(...)` werden als dezente, nicht störende Chips dargestellt.
  - Der Glyphen-Picker (Spec 006) erhält eine kompakte Sektion *„Historisch“* (`ſ`, `uͤ`, `uͦ`, `oͤ`, `¶`, `[…]`, `|`).
- **Sauberer EPUB-/HTML-Fallback (`target() == "html"`):**
  - Sidenotes und `#glossar(...)` klappen automatisch in reguläre Fußnoten (oder dezente `<aside>`-/Tooltip-Blöcke) zurück.
  - `#zeit(...)` wird als kompaktes Datums-Badge vor dem Absatz ausgegeben.
  - `#synopse[...][...]` stapelt Original und Übersetzung sauber untereinander.
  - `#rubrum[...]` erhält `<span class="rubrum">` mit Schwarz-Weiß-E-Reader-Fallback (z. B. halbfett/Kapitälchen per CSS-Media-Query).

---

## Akzeptanzkriterien (Definition of Done)
- [ ] Bei aktivem `margin_column` spiegelt `universal.typ` die Randspalte auf linken und rechten Buchseiten korrekt und verhindert Überlappungen bei dicht aufeinanderfolgenden Sidenotes.
- [ ] Normale `#footnote[...]`-Aufrufe erscheinen im Tufte-Modus ohne Manuskript-Änderung als Sidenotes.
- [ ] `#zeit(...)` zeichnet einen sauberen vertikalen Zeitstrahl im Außenrand inklusive seitenübergreifender Fortführung.
- [ ] Das TaxoLang-Randglossar zieht Kurzdefinitionen aus `<projekt>/taxo/` direkt in die Randspalte.
- [ ] Übergeschriebene Vokale (`uͤ`, `uͦ`), `#rubrum`, `#rubr`, automatisch rot/blaue `#alinea`, `#synopse` und das erweiterte `#gesperrt[...]` rendern fehlerfrei im PDF-Export und degradieren im HTML-/EPUB-Export sauber.

## Explizite Nicht-Ziele für Spec 024
- Wissenschafts- und Fachsatz-Erweiterungen (Randnummern `Rn.`, Interlinear-Glossen, Vers-/Dramasatz, `#si(...)`, `#chem(...)`, Satz-/Beweis-Boxen, native CSV-Plots) werden separat in **Spec 025** ausgearbeitet.
