# Spec 025 (Post-v1.0): Wissenschafts- & Fachsatz-Erweiterungen

**Status:** Post-v1.0 / Konzept  
**Baut auf:** Spec 002 (Plugin-API v3.0), Spec 013 (Buch-Bauplan), Spec 014 (TaxoLang), Spec 024 (Marginalienspalte)  
**Ziel:** Modulare Fachsatz-Bausteine für `assets/templates/universal.typ`, `sm-core` und das Plugin-System, damit sich **Geistes-, Rechts- und Literaturwissenschaft**, **MINT & Biologie**, **Kunstgeschichte & Archäologie** sowie **Musikwissenschaft** gleichermaßen in **Schreibmaschine RS** zu Hause fühlen — ohne den normalen Roman- oder Jahrbuch-Alltag mit zusätzlichen Menüs zu belasten. Alle Bausteine bleiben schlichtes, im Texteditor lesbares **Prosa-Typst**.

> **Modularisierungs-Hinweis für die spätere Umsetzung:** Um `universal.typ` schlank zu halten, sollten die 4 Fachbereiche bei der Implementierung als **4 unabhängige optionale Teilpakete/Plugins** (z. B. `fachsatz_geisteswiss`, `fachsatz_mint`, `fachsatz_kunst`, `abcjs`) ausgerollt werden, die nur bei Bedarf im Preset/Projekt aktiviert werden.

---

## 1. Modul A — Geistes-, Rechts- & Literaturwissenschaft

### 1.1 Randnummern (`Rn.`) & Klassiker-Zählung
In Kombination mit der Außenrand-Spalte aus **Spec 024**:
- **Automatische Randnummern (`[layout.margin_column] paragraph_numbers = true`):** Zählt Absätze automatisch durch und setzt dezente Randnummern (`Rn. 1, 2, 3 …`) außen neben die erste Zeile.
- **Klassiker- & Parallelstellen-Marker:** `#stelle("245c")` oder `#stelle("§ 242 BGB")` setzt Stephanus-/Bekker-Zählungen oder Querverweise bündig in den Außenrand.

### 1.2 Drama, Libretto & historische Arien (`#rolle(...)`)
Für Theaterstücke, Dialoge und historische Arien/Libretti, bei denen Rollennamen (*Mars*, *Cupido*) links neben dem Gesangs- oder Sprechtext stehen:
```typst
#rolle("Mars")[
  Oh, holde Isolde … \
  Ich rief dir hinterher …
]

#rolle("Cupido", anweisung: "tritt hervor")[
  So schweige still, du wilder Gott! \
  Dein Rufen wird zum Spott.
]
```
- **Satz in `universal.typ`:** Zweispaltiges Grid mit fester linker Rollenspalte (z. B. `breite: 6em`, über Preset konfigurierbar: kursiv oder Kapitälchen) und exakt ausgerichteter Text-/Versspalte rechts; optionale Regieanweisungen erscheinen dezent kursiv.
- **EPUB-/HTML-Fallback:** Nutzt sauberes CSS-Flex/Grid und bricht auf sehr schmalen E-Reader-Displays optional sauber über die Strophe um.

### 1.3 Vers- & Gedichtsatz (`#vers[...]`)
- Hängender Einzug bei überlangen Versen (damit Umbrüche sofort von neuen Versen unterscheidbar sind).
- Optionale automatische Verszählung am Außenrand (`5, 10, 15 …`, z. B. `#vers(zaehlen: 5)[...]`).

### 1.4 Interlinear-Glossen (`#glosse(...)`)
Für Linguistik, Altphilologie und historische Übersetzungen:
- Setzt Wort-für-Wort-Entsprechungen (Original / grammatische Analyse / freie Übersetzung) über `box`/`stack` exakt übereinander, während die gesamte Zeile sauber im regulären Absatz umbricht.

---

## 2. Modul B — MINT, Technik & Biologie

### 2.1 SI-Einheiten & Chemie-Formeln
- **SI-Einheiten (`#si("9.81(2) m/s^2")`):** Setzt Einheiten automatisch aufrecht, fügt schmale geschützte Leerzeichen zwischen Zahl und Einheit ein, formatiert deutsche Dezimalkommas und wandelt `x` in `×`.
- **Chemie (`#chem("2 H2 + O2 -> 2 H2O")`):** Automatisches Tief-/Hochstellen von Indizes, Ladungen und Isotopen sowie saubere Reaktions- und Gleichgewichtspfeile.

### 2.2 Satz-, Definitions- & Beweis-Boxen
- Einheitlich nummerierte Blöcke (`#satz(titel: "...")[...]`, `#definition[...]`, `#beispiel[...]`, `#beweis[...]` mit automatischem QED-Zeichen `□` am Ende), deren Optik (linke Farbleiste, Rahmen oder rein typografisch) zentral vom Preset gesteuert wird.

### 2.3 Rand-Elemente & native CSV-Datenplots
- **Variablen-Legende am Rand:** Kompakte Erklärung von Formelzeichen direkt neben abgesetzten Gleichungen in der Marginalienspalte (Spec 024).
- **Sparklines & Daten-Diagramme aus `<projekt>/daten/*.csv`:** Rendert Linien- und Streudiagramme sowie winzige Rand-Sparklines direkt aus Projekt-CSVs in Typst (in Schriftart und Farben des aktiven Presets) — komplett offline ohne Excel-Screenshots. *(Buchdruck-Balken-, Kreis- und Doughnut-Diagramme aus Projekt-CSVs werden zentral von [Spec 029](029_diagramm_daten_werkstatt.md) / `buchdiagramm.wasm` übernommen.)*
- **Biologie-Helfer:** `#art("Quercus robur", autor: "L.")` (lateinischer Artname kursiv, Autorenkürzel aufrecht) sowie dichotome Bestimmungsschlüssel mit gepunkteten Führungszeilen.

---

## 3. Modul C — Kunstgeschichte & Archäologie

### 3.1 Strukturierte Werk- & Fund-Legenden (`#werk(...)` / `#fund(...)`)
Statt manueller Tipp-Lotterie bei Kommas und Kursivstellungen werden Metadaten strukturiert übergeben (oder direkt aus einem TaxoLang-Profil unter `<projekt>/taxo/`, Spec 014, gezogen):
```typst
#werk(
  "bilder/wanderer.jpg",
  kuenstler: "Caspar David Friedrich",
  titel: "Der Wanderer über dem Nebelmeer",
  jahr: "um 1818",
  technik: "Öl auf Leinwand",
  masse: "94,8 × 74,8 cm",
  ort: "Hamburger Kunsthalle, Inv.-Nr. HK-5161",
  nachweis: "© bpk / Hamburger Kunsthalle",
)
```
- **Globale Hausregel im Preset:** Reihenfolge, Kursivstellung und Trennzeichen werden zentral im Preset gesteuert.
- **Automatisches Bildrechte- & Fotonachweis-Verzeichnis:** Neuer Buch-Bauplan-Baustein `type = "bildnachweis"` sammelt per `query()` alle `nachweis:`-Felder exakt synchron zur aktuellen Abbildungsnummer (`Abb. 1: …; Taf. I: …`).

### 3.2 Getrennte Zähler (`Abb.` vs. `Taf.`) & höhensynchroner Vergleich
- **`#tafel(...)`:** Eigener `figure(kind: "tafel")`-Zähler (z. B. römisch `Taf. I, II …`), unabhängig von Textabbildungen (`Abb. 1, 2 …`). Rand-Verweise via `#verweis-rand(<taf:altar>)` blenden `→ Taf. IV` dezent im Außenrand ein.
- **`#vergleich(...)`:** Stellt zwei Werke (z. B. Hochformat neben Querformat) auf **exakt gleicher Bildhöhe** gegenüber, damit Ober- und Unterkanten optisch fluchten.
- **Non-destruktive Detail-Marker:** Legt bezifferte Vektor-Kreise per Koordinaten (`marker: ((42%, 65%, "1"), (70%, 30%, "2"))`) über Originalbilder, ohne das JPG/PNG zu verändern.

### 3.3 Archäologie-Spezialbausteine
- **Vektor-Maßstabsbalken (`#massstab(laenge: 5cm, text: "5 cm", verhaeltnis: "M 1:2")`):** Zeichnet einen gestochen scharfen schwarz-weiß segmentierten Maßstabsbalken direkt unter oder in die Ecke von Fundfotos/Keramikprofilen.
- **Epigrafik / Leidener Klammersystem:** Kompakter Helfer für Inschriften mit unsicheren Buchstaben (`ạ`), Ergänzungen (`[…]`) und Auflösungen (`(…)`).

---

## 4. Modul D — Musikwissenschaft (Offline-Noten-Incipits ohne Notensatz-Engine)

### 4.1 `abcjs`-Plugin für kleine Notenbeispiele (Mermaid-Architektur)
Statt einer schweren externen Notensatz-Engine (LilyPond) wird das kompakte, offline lauffähige JS-Modul **`abcjs` (MIT)** nach exakt demselben Muster wie das Mermaid-Plugin (Spec 002/007) eingebunden (`registerBlockWidget` + `beforeCompile` → SVG → `#image(...)`):
````typst
```abc
X:1
M:4/4
L:1/4
K:C
C D E F | G2 G2 |
```
````
- Live-Notenvorschau direkt im CodeMirror-Editor; im PDF und EPUB landet ein winziges, gestochen scharfes Vektor-SVG.

### 4.2 Fließtext-Musikhelfer (auch für Romane & Liederbücher)
- **Saubere Vorzeichen im Fließtext:** `#b` (♭), `#kreuz` (♯), `#aufloesung` (♮) — exakt auf der Grundlinie via SMuFL-Font (*Bravura Text*) oder Inline-SVG.
- **Generalbass-Ziffern (`#gb("6", "4")`):** Übereinander gestapelte Ziffern für barocke Harmonielehre.
- **Liedtexte mit Akkorden (`#akkord("Am")[Der Mond ist aufgegangen]`):** Setzt Akkordkürzel exakt über die gewünschte Silbe.

---

## Akzeptanzkriterien (Definition of Done)
- [ ] `#rolle("Mars")[...]` rendert Sprecher-/Gesangsrollen sauber links neben dem Textblock (PDF) und degradiert im HTML-/EPUB-Export sauber.
- [ ] `#si(...)`, `#chem(...)` und nummerierte Satz-/Beweis-Boxen rendern fehlerfrei und respektieren das aktive Preset.
- [ ] `#werk(...)` und `#tafel(...)` trennen `Abb.`- und `Taf.`-Zähler sauber und speisen das automatische `bildnachweis`-Verzeichnis.
- [ ] `#vergleich(...)` skaliert zwei unterschiedlich proportionierte Bilder auf identische Höhe; `#massstab(...)` zeichnet einen exakten Vektor-Maßstabsbalken.
- [ ] Das `abcjs`-Plugin rendert ` ```abc `-Blöcke komplett offline als Live-Vorschau im Editor und als Vektor-SVG im PDF-/EPUB-Export.

## Explizite Nicht-Ziele für Spec 025
- Kein vollwertiger mehrstimmiger Partitur-Notensatz (dafür bleiben MuseScore / LilyPond mit SVG-Export zuständig).
- Kein interaktiver Statistik-Editor (für komplexe Berechnungen bleiben R/Python/CSV-Werkzeuge zuständig).
