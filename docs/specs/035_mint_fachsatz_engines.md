# Spec 035: MINT- & Fachsatz-Engines (`fachsatz.wasm` + `svg-kern`)

* **Status:** Post-v1.0 Ergänzungs-Spec (Erweiterung zu Spec 025 – Wissenschaft & Fachsatz)
* **Dateipfad:** `docs/specs/035_mint_fachsatz_engines.md`
* **Plugin-ID:** `fachsatz` (`assets/plugins/fachsatz/`)
* **Voraussetzung:** `.wasm`-Auslieferung (`application/wasm`) im `sm-plugin`-Protokoll (Spec 028)
* **Bezug zur Verfassung (`GEMINI.md`):** Plaintext-First (lesbares Prosa-Typst), 100 % offline, Vanilla JS + CodeMirror 6, rückstandsfreies Export-Staging (`beforeCompile`), PDF/X-tauglicher `100 % K`-Buchdruck.

---

## 1. Ziel & Architektur-Entscheidung

Ergänzt die nativen Typst-Bausteine aus Spec 025 (`#werk`, `#fund`, Bildrechte-Verzeichnis, getrennte `Abb.`/`Taf.`-Zähler) um rein deterministische Parser, Logik-Prüfer und Vektor-Mini-Generatoren in **`fachsatz.wasm`** (entwickelt im `blood-lab` auf dem gemeinsamen `svg-kern`, jederzeit 1:1 durch Rust-WASM austauschbar).

---

## 2. Chemie-Parser & Stöchiometrie-Prüfer (`#chem(...)`)

* **Syntax-Übersetzung (Plaintext → Typst):**
  Parst kompakte chemische Schreibweisen deterministisch in typografisch korrekten Satz:
  * Reaktionsgleichungen & Pfeile: `2 H2 + O2 -> 2 H2O`, Gleichgewichte (`<=>`), Phasen (`(g)`, `(aq)`).
  * Komplexe & Hydrate: `Fe2(SO4)3`, `CuSO4 * 5 H2O`.
  * Ionenladungen & Isotope: `SO4^2-`, `Fe^3+`, `^14_6 C`.
* **Stöchiometrie- & Ladungsbilanz-Prüfer (Editor-Mehrwert):**
  * Prüft per exakter Ganzzahl-Bilanzierung, ob die Anzahl aller Elemente sowie die Gesamtladung links und rechts vom Reaktionspfeil übereinstimmen – und meldet Unstimmigkeiten im Prüf-Panel.
  * Berechnet auf Wunsch die **molare Masse** (`g/mol`) einer Formel aus einer kompakten, eingebetteten Periodensystem-Tabelle.

---

## 3. SI-Einheiten- & Messunsicherheits-Parser (`#si(...)`)

* Zerlegt physikalische und technische Angaben wie `#si("9.81(2) m/s^2")` oder `#si("1.2e-5 kg*m/s^2")` deterministisch in normgerechten deutschen Buchsatz:
  * Aufrechte Einheiten, deutsches Dezimalkomma, schmales geschütztes Leerzeichen (`\u{202F}`) zwischen Zahl und Einheit, echtes Multiplikationskreuz (`×`) und echtes Minus (`−`).
  * Saubere Formatierung von Hochzahlen (`m s⁻²` bzw. `m/s²`), Temperatur (`°C`) und Messunsicherheiten (`9,81(2)` oder `9,81 ± 0,02`).

---

## 4. Vektor-Mini-Generatoren auf `svg-kern`

* **Tufte-Sparklines für die Marginalienspalte (`#sparkline(...)`):**
  * Liest eine Spalte aus einer Projekt-CSV (`daten/...`) oder eine kompakte Inline-Zahlenreihe und erzeugt ein winziges, gestochen scharfes Verlaufs-SVG.
  * Optional: Min-/Max-Endpunkte, schraffiertes Normbereichs-Band (aus `svg-kern`, ohne `<pattern>`) und `currentColor` für EPUB-Dark-Mode.
* **Archäologische & technische Maßstabsbalken (`#massstab(...)`):**
  * Berechnet sauber segmentierte S/W-Maßstabsbalken (z. B. `M 1:2`, `5 cm` in 1-cm-Wechselblöcken) als exaktes Vektor-SVG in reinem `100 % K` zur direkten Platzierung unter Fund- oder Objektfotos.

---

## 5. Struktur- & Logik-Validatoren (Graphen- & Klammer-Prüfung)

Ein ruhiges Prüf-Panel im Fachsatz-Plugin validiert komplexe wissenschaftliche Strukturen ohne Eingriff in den Text:

1. **Dichotome Bestimmungsschlüssel (Biologie / Geologie):**
   Prüft, ob jedes Sprungziel (`→ 14`) tatsächlich existiert, ob Schritte unerreichbar (verwaist) sind oder ob sich versehentliche Endlosschleifen (Zyklen) eingeschlichen haben.
2. **Stratigrafie / Harris-Matrix (Archäologie):**
   Prüft Schichtbeziehungen (*„Grube 14 schneidet Mauer 8“*, *„Schicht 3 über Schicht 5“*) per topologischer Sortierung auf logisch unmögliche **Zyklen** und kann bei Bedarf eine bereinigte, transitiv reduzierte Übersicht ausgeben.
3. **Epigrafik / Leidener Klammersystem:**
   Prüft verschachtelte Inschriften-Klammern (`[...]`, `(...)`, `<...>`, `{...}`, `⟦...⟧`) auf korrekte Balancierung und meldet fehlende oder überkreuzte Klammern mit exakter Position.

---

## 6. Export-Staging & WASM-Schnittstelle (ABI)

```text
assets/plugins/fachsatz/
├── plugin.toml
├── index.js                 # Prüf-Panel, Live-Widgets (Sparkline/Maßstab) & Staging-Hook
└── fachsatz.wasm            # Chemie-, SI-, SVG- & Graphen-Engine (Blood-WASM / Rust-WASM)
```

* **Export (`beforeCompile`):** Generierte Sparklines und Maßstabsbalken landen als saubere SVGs in `_sm_gen/fachsatz_<hash>.svg`; `#chem(...)` und `#si(...)` werden in natives Prosa-Typst aufgelöst. Das Original-Manuskript bleibt unberührt.

### Lineare Speicher-ABI (`fachsatz.wasm`)
* `alloc(len: u32) -> u32`
* `dealloc(ptr: u32, len: u32)`
* `run_fachsatz(req_ptr: u32, req_len: u32) -> u64`

### Formale Property-Test-Invarianten (im `blood-lab`)
1. **Stöchiometrie-Korrektheit:** Balancierte Gleichungen liefern stets Differenz `0` für alle Elemente und Ladungen; gezielte Änderungen an einem Koeffizienten werden deterministisch erkannt.
2. **Graphen-Zyklen-Garantie:** Jeder zyklische Bestimmungsschlüssel oder jede zyklische Harris-Matrix liefert garantiert einen Zyklus-Report ohne Endlosschleife.
3. **ViewBox-Treue:** Alle Sparklines und Maßstabsbalken rendern ohne `NaN`-Koordinaten strikt innerhalb ihrer `viewBox`.

---

## 7. Akzeptanzkriterien (Definition of Done)

- [ ] `#chem(...)` parst Formeln, Ladungen, Isotope und Gleichungen sauber und prüft Atom-/Ladungsbilanz sowie molare Masse.
- [ ] `#si(...)` formatiert Werte, Zehnerpotenzen, Einheiten und Unsicherheiten normgerecht für den deutschen Buchsatz.
- [ ] Sparklines und Maßstabsbalken rendern als reine `<path>`-SVGs (ohne `<pattern>`) und werden über `beforeCompile` rückstandsfrei in PDF und EPUB eingebunden.
- [ ] Bestimmungs-Schlüssel-, Harris-Matrix- und Leidener-Klammer-Prüfer melden Fehler mit exakter Stelle im Manuskript.
- [ ] Alle drei Property-Test-Invarianten laufen grün durch.

## 8. Explizite Nicht-Ziele für Spec 035
* Kein Ersatz für das `abcjs`-Notensatz-Plugin aus Spec 025.
* Kein Eingriff in native Typst-Layout-Makros (`#werk`, `#fund`, Bildrechte-Verzeichnis, `Abb.`/`Taf.`-Zähler).