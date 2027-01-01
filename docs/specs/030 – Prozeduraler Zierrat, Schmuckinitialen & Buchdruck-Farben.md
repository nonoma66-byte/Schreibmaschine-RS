# Spec 030: Prozeduraler Zierrat, 2-Schichten-Schmuckinitialen & Buchdruck-Farbsystem

* **Status:** Post-v1.0 Entwurf (Pilotmodul auf `svg-kern` / sprachagnostische WASM-Engine)
* **Dateipfad:** `docs/specs/030_zierrat_initialen_buchdruck.md`
* **Heimat:** Erweiterung des Setzkasten-Plugins + `zierrat.wasm` + Makros in `assets/templates/universal.typ`
* **Voraussetzung:** `.wasm`-Auslieferung (`application/wasm`) im `sm-plugin`-Protokoll (Spec 028)
* **Bezug zur Verfassung (`GEMINI.md`):** Plaintext-First, 100 % offline, Vanilla JS, rückstandsfreies Export-Staging (`beforeCompile`), PDF/X-tauglicher 100-%-K-Buchdruck.

---

## 1. Ziel & Architektur-Entscheidung

Aufbauend auf den bestehenden Zierinitialen, Rahmen und per Rust (`vtracer`) vektorisierten Vignetten wird der Setzkasten um drei eng verzahnte Bausteine erweitert:

1. **Prozedurale Rahmenstriche & Deko (`zierrat.wasm`):** Mathematisch auf exakte Kastenmaße berechnete Vektor-Rahmen und Trennlinien ohne Verzerrungs-Artefakte.
2. **Echte 2-Schichten-Schmuckinitialen & Silben (`#initiale[...]`):** Kombination aus prozeduraler Ornament-Platte (`zierrat.wasm`) und typografisch gesetztem Buchstaben/Silbe (Typst) – funktioniert für `A–Z`, Umlaute (`Ä`, `Ö`, `Ü`), Akzente (`É`) und Anfangssilben (`Sch`, `St`).
3. **Einheitliches 2-Kanal-Farb- & Buchdruck-System:** Zentraler Farb- und `100 % K`-Schalter, der **Initialen, Rahmenstriche und Vignetten** (inkl. `vtracer`-SVGs) synchron steuert.

---

## 2. Prozedurale Rahmenstriche & Trennlinien (`zierrat.wasm`)

Einfache gerade Linien und Doppellinien bleiben natives Typst in `universal.typ`. Für komplexe, skalierbare Buchdruck-Geometrien erzeugt `zierrat.wasm` reine `<path>`-Vektoren exakt auf die Zielgröße (`width_mm`, `height_mm`):

* **Schwellzug- & Federstrich-Linien (`schwellzug`):** Gefüllte Vektor-Konturen mit fein auslaufenden Spitzen und kräftiger Mitte (Trennlinien & gravierte Rahmen).
* **Handdruck- & Tusche-Rahmen (`handdruck`):** Organisch leicht unruhige Feder- und Bleisatz-Kanten – über einen ganzzahligen `seed`-Parameter zu 100 % reproduzierbar.
* **Nahtlose Kachel- & Mäander-Rahmen (`maeander`, `flechtband`):** Berechnet aus Breite und Höhe exakt passende Wiederholungen und schließt alle vier Ecken sauber auf Gehrung.
* **Guillochen & Filigran (`guilloche`):** Mathematische Wellenbänder, Rosetten und feine Kupferstich-Schraffuren für Trenner, Kästen und Initialen-Platten.

---

## 3. Echte 2-Schichten-Schmuckinitialen & Silben (`#initiale[...]`)

### Das 2-Schichten-Prinzip
* **Schicht 1 (Ornament-Platte):** `zierrat.wasm` generiert ein exakt auf 2, 3 oder 4 Zeilenhöhe bemessenes Vektor-Kästchen.
* **Schicht 2 (Buchstabe / Silbe):** Typst setzt das Zeichen oder die Anfangssilbe (`E`, `Ä`, `Sch`, `St`) optisch zentriert darüber – in der Buch-Brotschrift oder einer wählbaren Zierschrift (optional mit Kapitälchen für den Wortrest und Unterstützung für OpenType-Swashes `swsh`).

### Sechs Stile unter einem Dach
| Stil-ID | Aufbau | Druckwirkung |
|---|---|---|
| `klassisch` | Reiner Drop Cap über 2–4 Zeilen ohne Kasten (farbig oder schwarz) | Zeitloser Standard für Romane & Sachbücher |
| `rahmen` | Einfach-, Doppel-, Schwellzug- oder Handdruck-Rahmen mit Weißraum | Ruhig, modern, edel |
| `kupferstich` | Kästchen mit Diagonal-, Kreuz- oder Wellen-Schraffur + Freistellungs-Saum | Klassischer Buchdruck-Stich |
| `negativ` | Vollton-Fläche (Schwarz oder Schmuckfarbe) + Innenlinie + weißer Buchstabe | Starker Renaissance-/Frühdruck-Akzent |
| `maeander` | Geometrische Kachel-Bordüre rund um das Quadrat | Klassik, Architektur, historische Werke |
| `guilloche` | Feines mathematisches Wellen-/Rosettenmuster im Hintergrund | Briefe, Märchen, Steampunk, Historienroman |

*(Zusätzlich bleibt der Import eigener Vektor-Initialen aus `<projekt>/bilder/` bzw. dem Setzkasten vollständig unterstützt.)*

---

## 4. Einheitliches 2-Kanal-Farb- & Buchdruck-System

Initialen, Zierrahmen **und** alle Vignetten (eingebaute sowie per `vtracer` vektorisierte) teilen sich exakt dieselben zwei Farbkanäle (`primaer` und `akzent`) und vier global umschaltbare Ausgabe-Modi in `projekt.toml`:

```toml
[setzkasten.farben]
modus = "buchdruck-sw"        # "buchdruck-sw" | "zweifarb" | "frei"
primaer = "#1a1a1a"           # Hauptfarbe (Linien, Drop Cap, einfarbige Vignetten)
akzent = "#9e1b1b"            # Schmuckfarbe (z. B. Rubrikrot im Zweifarbdruck)
```

1. **Reines Buchdruck-Schwarz (`buchdruck-sw`, Standard für S/W-Druck-Presets):**
   Zwingt sämtliche Initialen, Rahmen und Vignetten im PDF-Export automatisch auf lupenreines `cmyk(0%, 0%, 0%, 100%)` (plus Papierweiß für Negativ-Flächen) – ohne manuelles Umfärben im Manuskript.
2. **Zweifarbdruck (`zweifarb`):**
   `100 % K` kombiniert mit genau einer Schmuckfarbe (`akzent`, z. B. Rubrikrot, Ultramarin, Sepia).
3. **Freie Farbauswahl (`frei`):**
   Farb-Picker + kuratierte Buchdruck-Paletten im Setzkasten-Dialog; sowohl projektweit als auch als gezielte Überschreibung an einem einzelnen Element (`farbe: "#9e1b1b"`).
4. **EPUB / Dark-Mode-Automatik:**
   Im HTML-/EPUB-Export werden reine S/W-Elemente über `currentColor` ausgegeben, sodass Initialen, Rahmen und Vignetten im Nachtmodus von E-Readern sauber invertieren.

---

## 5. Plaintext-First-Syntax (`universal.typ`) & Staging

```typst
// Nutzt Stil & Farb-Modus zentral aus projekt.toml:
#initiale[E]s war ein kühler Morgen im Mai 1766 …
#initiale[Sch]on früh am Tage brachen sie auf …

// Optionale Einzel-Überschreibung:
#initiale(stil: "negativ", zeilen: 4, farbe: "akzent")[D]ie Reise begann …

#zierrahmen(stil: "handdruck", seed: 42, farbe: "auto")[
  Inhalt des Briefes oder Mottos …
]

#vignette("fleuron-blatt", farbe: "akzent", breite: 2.5cm)
```

* **Live-Vorschau im Setzkasten-Dialog:** Regler für Stil, Zeilenhöhe, Strichstärke, Ornament-Dichte, Unruhe (`seed`) und Farb-Modus rendern das SVG sofort über `zierrat.wasm`.
* **Export-Staging (`beforeCompile`):** Generierte Rahmen- und Initialen-Platten landen als saubere SVGs in `_sm_gen/zierrat_<hash>.svg` und werden von `universal.typ` über `image(...)` eingebunden. Das Original-Manuskript bleibt frei von SVG-Code.

---

## 6. WASM-Schnittstelle (ABI)

```text
assets/plugins/setzkasten/
├── plugin.toml
├── index.js                 # Setzkasten-Dialog, Live-Regler, Farb-Modus & Staging-Hook
└── zierrat.wasm             # Prozeduraler Vektor-Generator (Blood-WASM / Rust-WASM)
```

### Lineare Speicher-ABI (`zierrat.wasm`)
* `alloc(len: u32) -> u32`
* `dealloc(ptr: u32, len: u32)`
* `render_ornament(req_ptr: u32, req_len: u32) -> u64` *(obere 32 Bit = `res_ptr`, untere 32 Bit = `res_len`)*

**JSON-Vertrag:**
* **Request:** `{ "kind": "initial_plate" | "frame" | "divider", "style": "handdruck", "width_mm": 18.0, "height_mm": 18.0, "stroke_pt": 0.8, "seed": 42, "primary": "currentColor", "accent": "#9e1b1b" }`
* **Response:** `{ "ok": true, "svg": "<svg xmlns=...>", "warnings": [] }`

---

## 7. Optionale Ausbaustufe (Phase 2 – sauber abgegrenzt)

Erst nach stabiler Umsetzung von Phase 1 (Rahmen, 2-Schichten-Initialen, Buchdruck-Farbsystem):

* **Halb-prozedurale Klick-Anker-Ranken:** In der Setzkasten-Vorschau klickt der Autor auf 1–2 Buchstabenenden einer gesetzten Initiale/Silbe (z. B. `Sch`) und wählt Stil (*Ranke mit Blättern*, *Spirale*, *Kalligrafie-Schwung*) und Richtung. `zierrat.wasm` generiert ab genau diesen Koordinaten eine Schwellzug-Ranke als SVG-Überlagerung und speichert sie als Projekt-Asset. (Für echtes Durchflechten vor/hinter Buchstabenstämmen bleibt der Import eigener Vektor-Initialen vorgesehen.)

---

## 8. Akzeptanzkriterien (Definition of Done – Phase 1)

- [ ] `zierrat.wasm` generiert Schwellzug-, Handdruck- (`seed`-deterministisch), Mäander- und Guilloche-Vektoren ohne offene Pfade oder `NaN`-Koordinaten.
- [ ] `#initiale[...]` unterstützt Einzelbuchstaben, Umlaute/Akzente und Anfangssilben (`Sch`, `St`) in allen 6 Stilen.
- [ ] Der globale Modus `buchdruck-sw` zwingt Initialen, Rahmen und alle Vignetten (inkl. `vtracer`-SVGs) im PDF-Export zuverlässig auf `100 % K` Schwarz; `zweifarb` und `frei` färben alle drei Elementtypen synchron ein.
- [ ] Im EPUB-/HTML-Export invertieren S/W-Elemente sauber über `currentColor`.
- [ ] Bei fehlender `zierrat.wasm` fällt `#initiale[...]` sauber auf den klassischen Drop Cap und `#zierrahmen[...]` auf einen schlichten nativen Typst-Rahmen zurück.

## 9. Explizite Nicht-Ziele für Spec 030
* Keine Daten- oder Mermaid-Diagramme (siehe Spec 029).
* Keine vollautomatische Kontur-Skelettierung beliebiger `.ttf`/`.otf`-Schriften für automatische Ranken.