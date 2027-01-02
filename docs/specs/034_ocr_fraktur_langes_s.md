# Spec 034: Historische OCR-Bereinigung, Langes-s & Editions-Prüfer (`ocr_fraktur.wasm`)

* **Status:** Post-v1.0 Ergänzungs-Spec (Erweiterung zu Spec 024 – Marginalien & Historischer Satz)
* **Dateipfad:** `docs/specs/034_ocr_fraktur_langes_s.md`
* **Plugin-ID:** `ocr_fraktur` (`assets/plugins/ocr_fraktur/`)
* **Voraussetzung:** `.wasm`-Auslieferung (`application/wasm`) im `sm-plugin`-Protokoll (Spec 028)
* **Bezug zur Verfassung (`GEMINI.md`):** Plaintext-First (reines UTF-8 & editierbare TOML-Wortlisten), 100 % offline, Vanilla JS + CodeMirror 6, striktes Human-in-the-Loop-Prinzip bei inhaltlichen Vorschlägen.

---

## 1. Ziel & Architektur-Entscheidung

Beim Digitalisieren historischer Drucke (z. B. Fraktur-Kochbücher von 1795, Chroniken, Jahrbücher) scheitern klassische Regex-Regeln regelmäßig an strukturellem OCR-Datenmüll, Kustoden, Seitenumbrüchen und den feinen Regeln des langen `ſ`.

Das zustandslose WebAssembly-Modul **`ocr_fraktur.wasm`** (entwickelt im `blood-lab`, jederzeit 1:1 durch Rust-WASM austauschbar) bündelt drei deterministische Werkzeuge in einer ruhigen Nachbearbeitungs-Werkstatt:

1. **Zweistufige OCR-Datenmüll-Pipeline** (`auto`-Hygiene + gruppenweise abnickbares `review` für Strukturmüll & Fraktur-Verleser).
2. **Bidirektionale Langes-s-Engine (`ſ` ↔ `s`)** für moderne Leseausgaben ebenso wie für historische Fraktur-Editionen.
3. **Diplomatischer Editions- & Folio-Prüfer** als direkte Ergänzung zu Spec 024.

* **Prosa-Typst-Schutz:** Ein vorgeschalteter Schutz-Lexer (analog zu Spec 028) schützt Codeblöcke, `#bild(...)`, `#footnote[...]`, `#antiqua[...]`, Typst-Befehle und Kommentare vor ungewollten Eingriffen.

---

## 2. Zweistufige OCR-Datenmüll-Bereinigung

### Stufe 1: Technische Hygiene (`auto` – 1-Klick-Bereinigung)
Entfernt ausschließlich zweifelsfreien, unsichtbaren Zeichen- und PDF-Textschicht-Müll:
* Steuerzeichen, Form-Feeds (`\f`), weiche Trennstriche (`U+00AD`), Zero-Width-Spaces, Unicode-Ersatzzeichen (`\u{FFFD}`), Private-Use-Glyphen und verwaiste kombinierende Akzente.
* Mehrfache Leerzeichen und fehlerhafte Leerzeichen vor Satzzeichen (sofern nicht durch Schutz-Lexer ausgenommen).

### Stufe 2: Struktur-Datenmüll & Fraktur-Verleser (`review` – niemals blind automatisch)
Zustandsbehaftete Analyse über Zeilen- und Seitengrenzen hinweg; alle Treffer erscheinen mit Kontext-Vorschau und lassen sich **gruppenweise oder einzeln** abnicken:

* **Scan-Rauschen & Stockflecken (Müll-Score):** Bewertet verdächtige Kurzzeilen nach Zeichenklassen-Dichte und Vokal-Verhältnis (z. B. `.,'-_~|l1` → Müll). Eine Schutzregel bewahrt echte Kurzzeilen wie römische Ziffern (`IV.`), Rezeptmengen (`1 Lot`, `½ Pf.`) und Überschriften.
* **Buchfalz- & Rand-Artefakte:** Erkennt einzelne `|`, `¦`, `¬`, `—` oder Punkte, die systematisch am linken oder rechten Zeilenrand kleben.
* **Fuzzy-Kolumnentitel:** Findet kurze Zeilen, die sich in regelmäßigen Zeilenabständen (z. B. alle 25–45 Zeilen) wiederholen – auch bei leichten OCR-Fehlern (`Neues Kochbuch` vs. `Neues K0chbuch.`, Levenshtein-Abstand ≤ 2) – und bündelt sie als eine abnickbare Gruppe.
* **Kustoden & Bogensignaturen:** Erkennt alleinstehende Kustoden (Seitenanschluss-Wort am Seitenende, das mit dem ersten Wort der Folgeseite übereinstimmt) sowie typische Bogensignaturen (`A 2`, `B 3`).
* **Silbentrennung über Seitenumbrüche hinweg:** Erkennt zerrissene Wörter selbst dann, wenn dazwischen Seitenzahl, Kolumnentitel oder Kustode stehen (`Kartoffel-\n142\nNeues Kochbuch.\nsuppe` → `Kartoffelsuppe`), während echte Kopplungs-Bindestriche (`Anhalt-Dessau`) erhalten bleiben.
* **Typische Fraktur-Verleser:** Markiert verdächtige Kontext-Treffer (`f` ↔ `ſ`/`s` wie *Fuppe* → *Suppe*, `rn` ↔ `m`, `c` ↔ `e`, `ii` ↔ `ü`, `B` ↔ `V`, `N` ↔ `R`) als prüfbare `review`-Vorschläge.

---

## 3. Bidirektionale Langes-s-Engine (`ſ` ↔ `s`)

* **Modus A – Modernisieren (`ſ` → `s` / `ss` / `ß`):**
  Für moderne Leseausgaben historischer Quellen. Ersetzt historisches `ſ` (sowie typische OCR-Fehlgriffe im Wortinneren) sauber durch rundes `s`, `ss` oder `ß`, ohne echte `f`-Wörter (*Ofen, Hafen, Saft*) anzutasten.
* **Modus B – Historischer Fraktur-Satz (`s` → `ſ`):**
  Für Faksimile- oder Fraktur-Editionen. Setzt nach deterministischen deutschen Regeln das lange `ſ` (inkl. `ſt`, `ſp`, `ſſ`), erkennt Auslaut-`s` und Wortfugen über eine erweiterbare TOML-Wortliste (*Wachſtube* vs. *Wachs-tube*, 2-Ebenen-Scan `assets/` + `<data_dir>/`) und schützt `#antiqua[...]`-Passagen sowie Fremdwörter.

---

## 4. Diplomatischer Editions-Prüfer & Brücke zu Spec 031

* **Foliierungs-Check:** Prüft laufende Folio-Angaben (`fol. 12r` → `12v` → `13r`) auf Sprünge, Dubletten oder Rückwärtsgänge.
* **Klammer- & Zeilenzähler-Check:** Prüft diplomatische Editionsklammern (`[...]`, `(...)`, `<...>`) auf sauberes Schließen und kontrolliert laufende Zeilenzähler (`|5|`, `|10|`) auf Lücken.
* **Praxis-Brücke zum Quellenrechner (Spec 031):** Optionale Markierung erkannter historischer Maßangaben (*Quart, Össel, Lot, Pfund, Elle*) mit 1-Klick-Sprung in `histcalc`, um direkt eine moderne Umrechnungs-Fußnote (`#footnote[...]`) einzufügen.

---

## 5. WASM-Schnittstelle (ABI) & Property-Test-Invarianten

```text
assets/plugins/ocr_fraktur/
├── plugin.toml
├── index.js                      # Nachbearbeitungs-Werkstatt, Gruppen-Review & Editor-Sprünge
├── ocr_fraktur.wasm              # OCR-, Langes-s- & Editions-Engine (Blood-WASM / Rust-WASM)
└── lists/
    ├── wortfugen_langes_s.toml   # Wortfugen- & Ausnahmeliste für ſ/s
    └── fraktur_verleser.toml     # Typische OCR-Verleser-Muster
```

### Lineare Speicher-ABI (`ocr_fraktur.wasm`)
* `alloc(len: u32) -> u32`
* `dealloc(ptr: u32, len: u32)`
* `process_ocr(req_ptr: u32, req_len: u32) -> u64`

### Formale Property-Test-Invarianten (im `blood-lab`)
1. **Schutz-Treue:** Text innerhalb von `#antiqua[...]`, `#bild(...)` und Codeblöcken bleibt in beiden `ſ`/`s`-Modi sowie im OCR-Putzer byte-identisch.
2. **Span-Korrektheit:** Alle `review`-Spans liegen strikt innerhalb der UTF-16-Dokumentgrenzen (`0 <= start <= end <= len`).
3. **Idempotenz:** Ein zweiter Durchlauf von Stufe 1 (`auto`) oder Modus A (`ſ` → `s`) erzeugt 0 neue Änderungen.
4. **Folio-Monotonie:** Korrekte Folgen (`1r, 1v, 2r, 2v`) melden 0 Fehler; jeder Sprung oder Zahlendreher wird deterministisch gemeldet.

---

## 6. Akzeptanzkriterien (Definition of Done)

- [ ] Stufe-1-Hygiene (`auto`) und Stufe-2-Strukturmüll (`review` inkl. Müll-Score, Fuzzy-Kolumnentitel, Kustoden und seitenübergreifender Silbentrennung) arbeiten sauber getrennt.
- [ ] Beide Richtungen der Langes-s-Engine (`ſ` → `s` und `s` → `ſ`) beachten Wortfugen-TOML und schützen `#antiqua[...]`.
- [ ] Diplomatischer Folio-, Klammer- und Zeilenzähler-Check meldet Lücken und Fehler präzise mit Zeilensprung.
- [ ] Alle vier Property-Test-Invarianten laufen grün durch.

## 7. Explizite Nicht-Ziele für Spec 034
* Keine Bild-zu-Text-OCR-Engine (arbeitet rein auf vorhandenem Rohtext / importierten OCR-Ergebnissen).
* Kein automatisches, ungeprüftes Löschen von Textzeilen im Stufe-2-Modus.