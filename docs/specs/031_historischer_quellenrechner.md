# Spec 031: Historischer Quellen-, Einheiten- & Kalender-Rechner (`histcalc.wasm`)

* **Status:** Post-v1.0 Entwurf (Fachmathematik-Pilotmodul für Blood-WASM / sprachagnostische WASM-Engine)
* **Dateipfad:** `docs/specs/031_historischer_quellenrechner.md`
* **Plugin-ID:** `histcalc` (`assets/plugins/histcalc/` bzw. Nutzer-Override in `<data_dir>/plugins/histcalc/`)
* **Voraussetzung:** `.wasm`-Auslieferung (`application/wasm`) im `sm-plugin`-Protokoll (Spec 028)
* **Bezug zur Verfassung (`GEMINI.md`):** Plaintext-First (reines UTF-8 & editierbare TOML-Datentabellen), 100 % offline, Vanilla JS, niemals vollautomatische Textänderungen (Human-in-the-Loop).

---

## 1. Ziel & Architektur-Entscheidung

Für historische Forschung, Archivarbeit und Sachbücher bündelt das Plugin `histcalc` drei rein deterministische Fachmathematik-Werkzeuge in einem kompakten 3-Tab-Overlay-Dialog:

1. **Historischer Einheiten- & Währungsrechner** mit explizitem **Zeit- und Raumkontext** (z. B. *Quart um 1795*).
2. **Römische Zahlen (Hin & Zurück)** inkl. historischer Buchdruck-Formen (Apostrophus) und Chronogramm-Auswerter.
3. **Historischer Kalender & kirchliche Datierungen** („Grotefend im Hosentaschenformat“) inkl. Julianisch/Gregorianisch, Osterarithmetik, Urkunden-Resolver und Französischem Revolutionskalender.

### Strikte Trennung von Logik und Fachdaten
* **Rechenkern (`histcalc.wasm`):** Reine, zustandslose Kalender-, Bruch- und Parser-Mathematik ohne externe Bibliotheken (ideal für `blood-lab` + Property-Testing, jederzeit 1:1 durch Rust-WASM austauschbar).
* **Historische Maß- & Festtabellen (Klartext-TOML):** Liegen im bewährten 2-Ebenen-Scan in `assets/plugins/histcalc/data/` (mitgelieferter Grundstock) und `<data_dir>/histcalc/` (eigene regionale Ergänzungen des Autors).

---

## 2. Tab 1: Historischer Einheiten- & Währungsrechner

### Drei Filter-Achsen
1. **Kategorie:** Hohlmaße (flüssig / trocken), Längen, Flächen, Gewichte, Zählmaße (*Schock, Mandel, Dutzend, Ries*), Währungen (*Taler / Groschen / Pfennig*, *Gulden / Kreuzer*).
2. **Region / Territorium (Start-Datensatz):**
   * **`anhalt_dessau.toml`** – Anhalt-Dessau / Mitteldeutschland (Dessauer Elle, Fuß, Scheffel, Kanne/Quart, Taler-Rechnung).
   * **`kursachsen.toml`** – Kursachsen / Königreich Sachsen (Leipziger & Dresdner Elle, Scheffel, Kanne, Meißner Gulden, 24er-Groschen).
   * **`preussen.toml`** – Preußen / Brandenburg (Altpreußisch/Berliner Maß vor 1816 vs. Preußische Maß- und Gewichtsordnung ab 16. Mai 1816, z. B. Berliner Quart ~1,170 l vs. Reform-Quart 1,145 l, Taler zu 24 Gutegroschen bzw. ab 1821 zu 30 Silbergroschen).
   * **`frankreich.toml`** – Frankreich (Ancien Régime: *Pied du Roi, Toise, Aune, Livre, Pinte* + Übergang zum metrischen System ab 1795/1799 unter Revolution & Napoleon).
   * **`hrr.toml`** – Heiliges Römisches Reich (Reichsmünzfuß, Reichstaler, Konventionstaler, Kölner Mark, Nürnberger Apothekergewicht).
   * **`antike_rom.toml`** *(optionaler Basis-Satz)* – Antikes Römisches Reich (*Pes, Passus, Mille passus, Modius, Amphora, Libra, Denar, Sesterz*).
3. **Referenzjahr (`valid_from` – `valid_to`):**
   Gibt der Autor ein Quellenjahr (z. B. `1795`) ein, filtert bzw. markiert der Rechner nur die Maßsysteme, die in diesem Jahr tatsächlich galten.

### Kernfunktionen
* **Mehrdeutigkeits-Vergleich:** Bei Eingabe ohne feste Region (z. B. `2 Quart`, Jahr `1795`) listet die Engine alle passenden historischen Varianten samt Literwert, Gültigkeitszeitraum, Untereinheiten und kurzem Quellenhinweis übersichtlich untereinander auf.
* **Exakte historische Unterteilungen:** Rechnet nicht nur nach SI (Meter, Liter, Gramm), sondern auch intern exakt in historischen Bruchteilen (z. B. `1 Eimer = 60 Quart = 120 Össel`, `1 Pfund = 32 Lot = 128 Quentchen`, `3 Taler 14 Groschen 6 Pfennig`).

```toml
# Beispiel-Schema: assets/plugins/histcalc/data/einheiten/preussen.toml
[[unit]]
id = "preussen_quart_alt"
name = "Quart (Berliner / Altpreußisch)"
category = "volume_liquid"
region = "Preußen / Brandenburg"
valid_from = 1714
valid_to = 1816
si_unit = "l"
si_factor = 1.170346
subdivisions = "1 Quart = 2 Össel (Nößel); 60 Quart = 1 Eimer"
note = "Vor der Preußischen Maß- und Gewichtsordnung vom 16. Mai 1816"
```

---

## 3. Tab 2: Römische Zahlen, Apostrophus & Chronogramme

### Arabisch → Römisch (alle Stile parallel)
Bei Eingabe einer Zahl (z. B. `1795`) erscheinen alle historischen Druckvarianten gleichzeitig mit 1-Klick-Übernahme:
* **Klassisch:** `MDCCXCV`
* **Titeldruck mit Punkten (18. Jh.):** `M.DCC.XCV.`
* **Historischer Apostrophus (Früh-/Barockdruck):** `CIↃIↃCCXCV` *(nutzt `U+2183` `Ↄ`)*
* **Kleinbuchstaben / Urkundenstil:** `mdccxcv` (optional mit historischem Schluss-`j`, z. B. `viij` für 8)

### Römisch → Arabisch (fehlertoleranter Quellen-Parser)
Akzeptiert neben klassischem Schul-Römisch ausdrücklich echte historische Schreibweisen:
* Additive Formen (`IIII`, `XXXX`, `MDCCLXXXXV` = 1795)
* Doppelte Subtraktionen (`IIX` = 8, `XIIX` = 18)
* Apostrophus-Formen (`IↃ` = 500, `CIↃ` = 1000, `IↃↃ` = 5000, `CCIↃↃ` = 10 000) sowie Schluss-`J` (`VIIJ` = 8)

### Chronogramm-Auswerter
* Nimmt eine lateinische oder barocke Inschrift entgegen, extrahiert alle als römische Zahl lesbaren Großbuchstaben (`I, V, X, L, C, D, M` – optional umschaltbar inkl. `U = V`, `W = VV`), summiert sie und zeigt die versteckte Jahreszahl samt transparenter Aufschlüsselung.

---

## 4. Tab 3: Historischer Kalender, Osterarithmetik & kirchliche Datierungen

Reine Ganzzahl-Arithmetik auf Basis der Julianischen Tageszahl (JDN) und der Gauß-/Meeus-Osterformel für die Jahre **500 bis 2200**.

### 1. Kalenderwelten & regionale Wechsel-Tabelle
* **Julianisch ↔ Gregorianisch** mit wählbarem Territorium:
  * Katholische Territorien (1582)
  * Protestantische Reichsstände inkl. Anhalt, Preußen & Kursachsen (1700 – Sprung vom 18. Feb. auf 1. März)
  * England (1752)
  * Russland (1918)
* **Französischer Revolutionskalender (1792–1805):** Exakte Hin- und Rückumrechnung (z. B. `12. Mai 1795` ↔ `23 Floréal an III`, inkl. *Sansculottides*).

### 2. Vollständige Jahres-Festtafel
Zu jedem eingegebenen Jahr erzeugt die Engine auf Knopfdruck die chronologische Festtafel (wahlweise julianisch, gregorianisch oder im Parallelvergleich):
* **Bewegliche Feste (relativ zu Ostern):** Septuagesimae, Sexagesimae, Estomihi, Fastnacht, Aschermittwoch, alle 6 Fastensonntage (*Invocavit, Reminiscere, Oculi, Laetare, Judica, Palmarum*), Gründonnerstag, Karfreitag, **Ostern**, *Quasimodogeniti, Misericordias Domini, Jubilate, Cantate, Rogate*, Christi Himmelfahrt, Exaudi, **Pfingsten**, **Trinitatis**, Fronleichnam, Sonntage nach Trinitatis (*1.–27. p. Trin.*), Buß- und Bettag sowie alle 4 Adventssonntage.
* **Feste Kirchen- & Zinstage (erweiterbare TOML-Liste):** *Epiphanias* (6. 1.), *Lichtmess* (2. 2.), *Matthias* (24. 2. – **inkl. historischer Schaltjahr-Verschiebung auf 25. 2.**), *Verkündigung* (25. 3.), *Walpurgis* (1. 5.), *Johannis* (24. 6.), *Jacobi* (25. 7.), *Laurentii* (10. 8.), *Bartholomäi* (24. 8.), *Michaelis* (29. 9.), *Allerheiligen* (1. 11.), *Martini* (11. 11.), *Katharina* (25. 11.), *Nicolai* (6. 12.), *Thomas* (21. 12.).

### 3. Relativ-Datierungs-Resolver (Urkunden & Chroniken)
Löst deutsch- und lateinischsprachige Quellenangaben deterministisch auf:
* `Dienstag nach Quasimodogeniti 1524` → `Dienstag, 5. April 1524 (jul.)`
* `Montag vor Martini 1795` → `Montag, 9. November 1795 (greg.)`
* `Feria IV post Laetare 1612` → automatische *Feria*-Auflösung (*Feria II* = Montag … *Feria VII* = Samstag)
* Zeigt bei Bedarf einen kurzen Hinweis auf mögliche historische Sonderfälle (Schaltjahr vor 25. Feb., mittelalterlicher Jahresanfang).

### 4. Rückwärts-Steckbrief & Lektorats-Brücke
* **Datum → Steckbrief:** Ein einzelnes Datum (`12. Mai 1795`) liefert gleichzeitig Wochentag, Lage im Kirchenjahr, julianische Parallele (inkl. Tagesdifferenz) und Datum im Französischen Revolutionskalender.
* **Optionale Plausibilitätsprüfung im Lektorat (Brücke zu Spec 028):** Prüft Datumsangaben mit Wochentag im offenen Manuskript (z. B. *„Montag, den 12. Mai 1819“*) oder unmögliche Schaltjahre (`29. Februar 1900`) und meldet Abweichungen ausschließlich als **`review`-Hinweis** – niemals automatisch. **Wichtig:** Die Prüfung berücksichtigt dabei zwingend das konfigurierte regionale Kalender-Umstellungsjahr (z. B. `1582` katholisch vs. `1700` protestantische Reichsstände inkl. Anhalt, Sachsen & Preußen), um Fehlalarme bei Quellen des 16.–17. Jahrhunderts auszuschließen.

---

## 5. Benutzeroberfläche & Prosa-Typst-Integration

* **Aufruf:** Befehlspalette (`Strg+P` → *Historischer Quellenrechner*) oder optionaler Lineal-Button.
* **Drei kompakte Tabs:** `Einheiten` | `Römisch` | `Kalender & Feste`.
* **1-Klick-Übernahme am Cursor:**
  * **[Als Text einfügen]:** Fügt das formatierte Ergebnis direkt ein (z. B. `MDCCXCV`, `5. April 1524` oder `23 Floréal an III`).
  * **[Als Fußnote einfügen]:** Erzeugt sauberes Prosa-Typst direkt an der Cursorposition, z. B.:
    `#footnote[1 Berliner Quart (vor 1816) entsprach ca. 1,17 Litern.]`

---

## 6. WASM-Schnittstelle (ABI) & Property-Test-Invarianten

```text
assets/plugins/histcalc/
├── plugin.toml
├── index.js                      # 3-Tab-Overlay-UI, TOML-Loader & Cursor-Einfügen
├── histcalc.wasm                 # Fachmathematik-Engine (Blood-WASM / Rust-WASM)
└── data/
    ├── einheiten/
    │   ├── anhalt_dessau.toml
    │   ├── kursachsen.toml
    │   ├── preussen.toml
    │   ├── frankreich.toml
    │   ├── hrr.toml
    │   └── antike_rom.toml
    └── feste_kirchenjahr.toml
```

### Lineare Speicher-ABI (`histcalc.wasm`)
Das Plugin lädt `histcalc.wasm` über den gemeinsamen Loader `app/ui/src/wasmLoader.js` (aus Spec 028, via `sm-plugin://histcalc/histcalc.wasm`):
* `alloc(len: u32) -> u32`
* `dealloc(ptr: u32, len: u32)`
* `query(req_ptr: u32, req_len: u32) -> u64` *(obere 32 Bit = `res_ptr`, untere 32 Bit = `res_len`)*

### Formale Property-Test-Invarianten (im `blood-lab`)
1. **Römisch-Bijektion:** `decode_roman(encode_roman(n, style)) == n` für alle `1 <= n <= 100_000` und alle Stile.
2. **Kalender-Bijektion:** `from_jdn(to_jdn(date, cal), cal) == date` für alle gültigen Daten von `500–2200` (julianisch, gregorianisch und Revolutionskalender `1792–1805`).
3. **Oster-Sonntags-Invariante:** Das berechnete Osterdatum fällt für jedes Jahr `500–2200` in beiden Kalendern zwingend auf einen **Sonntag** zwischen dem 22. März und 25. April.
4. **Einheiten-Konsistenz:** Umrechnung `A -> SI -> A` weicht maximal um `< 1e-9` ab; keine `NaN`- oder `Infinity`-Ausgaben.

---

## 7. Akzeptanzkriterien (Definition of Done)

- [ ] Alle 5 historischen Kernregionen (Anhalt-Dessau, Kursachsen, Preußen/Brandenburg, Frankreich, HRR) sowie optional Antikes Rom sind als saubere TOML-Dateien hinterlegt und über Jahr/Region filterbar.
- [ ] Mehrdeutige Einheiten (z. B. `Quart` für `1795`) werden im Vergleich nebeneinander mit Gültigkeitszeitraum und SI-Wert angezeigt.
- [ ] Römische Zahlen funktionieren vorwärts und rückwärts inkl. Apostrophus (`Ↄ`), additiver Formen (`IIII`) und Chronogramm-Auswertung.
- [ ] Osterarithmetik, Festtafel, Urkunden-Resolver (deutsch & lateinisch *Feria*), julianisch/gregorianischer Parallelvergleich und Französischer Revolutionskalender liefern verifizierte Ergebnisse.
- [ ] Ergebnisse lassen sich per 1-Klick als Klartext oder `#footnote[...]` am Cursor einfügen.
- [ ] Alle vier Property-Test-Invarianten laufen grün durch.

## 8. Explizite Nicht-Ziele für Spec 031
* Keine vollautomatische Umrechnung oder Veränderung von Maßen/Daten im Manuskript.
* Keine Online-Abfragen oder externen Kalender-APIs (100 % offline).
* Keine Druckvorstufen- oder Barcode-Funktionen.
