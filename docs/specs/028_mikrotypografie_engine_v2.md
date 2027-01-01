# Spec 028: Mikrotypografie-Engine v2 (8-Gruppen-Buchsatz, Eigennamen & WASM-Plugin)

* **Status:** Post-v1.0 Entwurf (Pilotmodul für Blood-WASM / sprachagnostische WASM-Engine)
* **Dateipfad:** `docs/specs/028_mikrotypografie_engine_v2.md`
* **Plugin-ID:** `mikrotypografie` (`assets/plugins/mikrotypografie/` bzw. Nutzer-Override in `<data_dir>/plugins/mikrotypografie/`)
* **Bezug zur Verfassung (`GEMINI.md`):** Plaintext-First (reines UTF-8 `.typ`), 100 % offline, Vanilla JS + CodeMirror 6, strikte Fehler-Isolation über Plugin-API v3.0.

---

## 1. Leitprinzipien & Architektur-Entscheidung

Das bestehende Referenz-Plugin `mikrotypografie` (`Strg+Umschalt+M`) wird von einfachen zeilen-/regexbasierten Einzelersetzungen auf eine **deterministische 3-Stufen-Prüfengine** mit **8 klar strukturierten Regelgruppen** umgestellt.

### Verbindliche Grundsätze
1. **Niemals vollautomatisch (Human-in-the-Loop):**
   Die Engine verändert den Text des Autors **niemals** von selbst beim Tippen oder Speichern. Jede Änderung erfordert eine bewusste Aktion:
   * **`safe` (eindeutige Befunde):** Können einzeln oder gesammelt über den expliziten Button **„Alle sicheren übernehmen“** (`Strg+Umschalt+M`) als **ein einziger Undo-Schritt (`Strg+Z`)** angewendet werden – und jeder einzelne Befund lässt sich vorher abwählen oder dauerhaft ignorieren.
   * **`review` (mehrdeutige / stilistische Befunde):** Werden **niemals** durch „Alle sicheren übernehmen“ erfasst, sondern erscheinen ausschließlich als prüfbare Hinweise im Lektorats-Panel (`[→ Springen]`, `[Übernehmen]`, `[Ignorieren]`).
2. **Entkoppelte WASM-Engine (`mikrotypo.wasm`) im Lektorat:**
   Lexer und Regelwerk leben in einer kompakten, zustandslosen WebAssembly-Datei direkt im Frontend (WebView): null IPC-Latenz, identisches Verhalten auf Windows/Linux, vollständige Sandbox-Isolation. `app/ui/src/ui/lektoratDrawer.js` lädt `mikrotypo.wasm` (über `sm-plugin://mikrotypografie/mikrotypo.wasm` inkl. Nutzer-Override) direkt über den gemeinsamen JS-WASM-Loader `app/ui/src/wasmLoader.js`. Die bisherige Rust-Doppelung `analyze_microtypography` (in `crates/sm-core/src/style_check.rs`, `app/src-tauri/src/commands.rs`, `app/src-tauri/src/lib.rs` und `app/ui/src/api/tauri.js`) wird dabei sauber entfernt; `assets/plugins/mikrotypografie/index.js` bleibt schlanke Plugin-Brücke für Shortcut (`Strg+Umschalt+M`), Konfigurations-Registrierung und den `beforeCompile`-Staging-Hook (Gruppe 7/8).
3. **Sprach-Agnostik (Blood-Pilot mit sicherer Rückfall-Option):**
   Die Brücke zwischen `wasmLoader.js` und `mikrotypo.wasm` ist ein strikter JSON-über-UTF-8-Vertrag. Damit eignet sich der Kern ideal als **Blood-WASM-Pilotmodul** (inkl. Property-Testing). Bei Bedarf lässt sich dieselbe ABI ohne jede UI-Änderung durch ein Rust-WASM- oder JS-Modul gegen denselben Testkatalog (`tests/fixtures/mikrotypografie_cases.json`) ersetzen.
4. **Saubere Trennung zwischen Klartext und Export-Staging:**
   Sichtbare, semantische Zeichen (`U+00A0`, `U+202F`, `–`, `×`, `−`, `…`, `’`) gehören ins UTF-8-Manuskript. Rein optische Satz-Korrekturen (Kursiv-Fußnoten-Ausgleich, Wortfugen-ZWNJ) bleiben aus dem Manuskript heraus und greifen rückstandsfrei erst im temporären **Export-Staging (`beforeCompile`)**.
5. **Klare Aufgabentrennung im Lektorat:**
   Mehrzeilenfeste Anführungszeichen (`„…“`, `»…«`) und Zitate-Belegprüfungen verbleiben im bestehenden Dokument-Scanner des Lektorats.

---

## 2. Gemeinsames WASM-Fundament (für Spec 028–033)

Als kleines gemeinsames Fundament für alle WASM-Specs (`028`–`033`) werden drei überschaubare Bausteine direkt mit Spec 028 umgesetzt:

1. **`app/src-tauri/src/protocol.rs` (`.wasm`-MIME-Type):**
   Analog zur `.glb`-Freischaltung (Spec 026) liefert der Custom-Protokollhandler `sm-plugin` Dateien mit Endung `.wasm` als `application/wasm` aus (unter Beibehaltung von Path-Traversal-Schutz und `Cache-Control: no-store`). Keine neuen Rust-Crates, keine neuen Tauri-Commands.
2. **`app/ui/src/main.js` (`beforeCompile`-Staging-Fix):**
   * `pluginHost.runBeforeCompile(...)` wird zusätzlich auch vor `exportPandoc(...)` (EPUB/DOCX/ODT/HTML) ausgeführt, damit generierte SVGs (`_sm_gen/*.svg`) und Text-Staging nicht nur in PDF/F5-Vorschau, sondern auch im EPUB-Export greifen.
   * Im PDF- und Vorschau-Export wird `staged_chapters` immer übergeben, sobald Kapitelinhalte durch einen Hook verändert wurden — nicht nur, wenn `job.assets` nicht leer ist (sonst würden reine Text-Staging-Hooks wie Italic-Kerning/ZWNJ im Projekt-PDF still verworfen).
3. **`app/ui/src/wasmLoader.js` (gemeinsamer WASM-Loader):**
   Kompaktes, wiederverwendbares ES-Modul für die einheitliche lineare Speicher-ABI (`alloc`, `dealloc`, `u64`-Rückgabe mit `ptr`/`len`, UTF-8-JSON-Übergabe, Instanz-Caching und saubere Fehler-Isolation), das von allen WASM-Modulen (`028`–`033`) gemeinsam genutzt wird.

* Einstellungen laufen unverändert über `read_plugin_config("mikrotypografie")` / `write_plugin_config(...)` als Klartext-TOML (`<data_dir>/plugin_configs/mikrotypografie.toml`).

---

## 3. Die 3-Stufen-Pipeline der Engine

### Stufe 1: Prosa-Typst-fähiger Schutz-Lexer (No-Touch-Zones)
Vor jeder Regelanwendung zerlegt ein Scanner den UTF-8-Quelltext in *geschützte Spans* und *prüfbaren Fließtext*:

* **Strikt geschützt (Byte-für-Byte unantastbar):**
  * Eingezäunte Codeblöcke (```` ```…``` ```` inkl. Mermaid/Code) und Inline-Code (`` `…` ``)
  * URLs, E-Mails, `@zitat`-Schlüssel und `<labels>`
  * Typst-Makronamen samt `(...)`-Parameterlisten (`#bild(...)`, `#werk(...)`, `#tafel(...)`, `#rezept(...)`, `#notiz(...)`, `#anker(...)` usw.)
  * ISO-8601-Daten (`YYYY-MM-DD`), Versionsnummern / SemVer (`v5.6.0.0`, `0.15.1`), IP-Adressen
  * Archiv- und Aktensignaturen (`Sign. A-14/2026`, `Rep. C 9e Nr. 12-1`, `Best. ...`, `Inv.-Nr. HK-5161`)
  * Echte Kopplungs-Bindestriche und Doppelnamen (`1920er-Jahre`, `Mai-Ausgabe`, `Dessau-Roßlau`, `Sachsen-Anhalt`, `Johann-Sebastian-Bach-Straße`, `Champs-Élysées`, `Saint-Germain`)
  * Typst-Fettschrift (`*wort*`, `*1827*`) und mathematische Ausdrücke (`$3 * 4$`)
* **Explizit durchlässig (Fließtext-Container):**
  * Inhalte innerhalb eckiger Klammern `[...]` von Prosa-Typst-Bausteinen (`#footnote[...]`, `#infobox[...]`, `#ohne-einzug[...]`, `#einzug[...]`, `#ins[...]`, `#sub[...]`, `#mark[...]`, `#notiz[...]`).
* **Zitat-Schutz für Eigennamen:**
  * Inhalte in Anführungszeichen (`„…“`, `»…«`) sind für `name.proper_nouns` geschützt (historische Quellenschreibweisen bleiben originalgetreu; maximal dezenter `review`-Hinweis).

---

### Stufe 2: Die 8 Regelgruppen (Taxonomie & Regel-Präfixe)

Legende: `·` = geschütztes Leerzeichen (`U+00A0`), `⍽` = schmales geschütztes Leerzeichen (`U+202F`), `‑` = geschützter Bindestrich (`U+2011`).

#### Gruppe 1: Datum & Zeit (`date.*`)
* Ausgeschriebene & gekürzte Daten: `1. Mai 1827` → `1.·Mai·1827`, `3. Feb. 1912` → `3.·Feb.·1912`, `im Jänner 1848` → `im Jänner·1848` (`safe`).
* Doppeldaten (jul./greg.): `12./24. Mai 1819` → `12./24.·Mai·1819` (`safe`).
* Zifferndaten: `01.01.2027` bleibt kompakt (`preserve`), `1. 1. 2027` → `1.⍽1.⍽2027` (`safe`), nacktes `1. 5.` → `review`.
* Uhrzeiten: `14 Uhr` → `14·Uhr`, `14:30 Uhr` → `14:30·Uhr` (`safe`).

#### Gruppe 2: Namen, Titel, Eigennamen & Orte (`name.*`, `addr.*`)
* **Herrscher-, Fürsten- & Papstnamen (`name.regnal`):** `Leopold I.` → `Leopold·I.`, `Leopold III. Friedrich Franz` → `Leopold·III. Friedrich Franz`, `Friedrich II.` → `Friedrich·II.` (`safe`). Gliederungen am Zeilenanfang (`I. Einleitung`) bleiben unberührt.
* **Ordnungszahlen vor Titeln & Büchern (`name.ordinal`):** Kuratierte, erweiterbare Wortliste (`König`, `Buch`, `Auflage`, `Kapitel`, `Band`, `Bürgermeister`, `Regiment`, `Stock` …): `1. König` → `1.·König`, `2. Auflage` → `2.·Auflage` (`safe`). Satzenden (`Platz 1. Danach …`) bleiben unberührt.
* **Historische Eigennamen & Deklination (`name.proper_nouns`):** Datengetrieben aus Klartext-TOML (`eigennamen_historisch.toml` + optional `<projekt>/eigennamen.toml`), standardmäßig im **`review`-Modus**:
  * **1-Wort-Kasus-Lookbehind** für Zahl-Eigennamen (`1. Weltkrieg`, `2. Weltkrieg`, `30-jähriger Krieg`):
    * Satzanfang / Überschrift / Klammer → starker Nominativ (`Erster Weltkrieg`)
    * nach `der`/`das`/`die` → schwacher Nominativ (`der Erste Weltkrieg`)
    * nach `im`/`dem`/`des`/`den`/`zum`/`vom`/`am`/`beim`/`eines`/`einem`/`einen` → obliquer Kasus (`im Ersten Weltkrieg`, `des Zweiten Weltkriegs`)
  * **Feststehende Großschreibung** (Lookup-Map): `in der französischen Revolution` → `in der Französischen Revolution`, `heiligen römischen Reich` → `Heiligen Römischen Reich`.
* **Initialen, Titel & Heiligennamen (`name.initials`, `name.title`):** `J. W. von Goethe` → `J.⍽W.·von Goethe`, `F. W. v. Erdmannsdorff` → `F.⍽W.·v.·Erdmannsdorff`, `Prof. Dr. h. c. Müller` → `Prof.·Dr.·h.⍽c.·Müller`, `St. Johannis` → `St.·Johannis` (`safe`).
* **Europäische Straßen, Plätze & Adressen (`addr.*`):** Zwei erweiterbare Gattungslisten (nachgestellt DE/EN, vorangestellt FR/IT/ES):
  * **DE:** `Kavalierstraße 12` → `Kavalierstraße·12`, `Poststraße 12-14` → `Poststraße·12–14`, `Askanische Straße 4 a` → `Askanische Straße·4⍽a`, `06844 Dessau-Roßlau` → `06844·Dessau-Roßlau` (`safe`).
  * **FR:** `12, rue de Rivoli` → `12,·rue de Rivoli`, `Boulevard Saint-Germain 45` → `Boulevard Saint-Germain·45`, `Place Vendôme 8` → `Place Vendôme·8` (`safe`).
  * **IT:** `Via del Corso 18` → `Via del Corso·18`, `Via Condotti, n. 12` → `Via Condotti, n.·12`, `Piazza di Spagna 26` → `Piazza di Spagna·26` (`safe`).
  * **ES:** `Calle de Alcalá 42` → `Calle de Alcalá·42`, `Plaza Mayor, n.º 4` → `Plaza Mayor, n.º·4` (`safe`).
  * **EN:** `10 Downing Street` → `10·Downing Street`, `221B Baker Street` → `221B·Baker Street`, `12-14 Fleet Street` → `12–14·Fleet Street`, `St. James’s Place 4` → `St.·James’s Place·4` (`safe`).

#### Gruppe 3: Zahlen, Maße & Symbole (`num.*`, `unit.*`)
* **Kunsthistorische & technische Maße (`unit.dim`):** Ersetzt `x`/`X` und `*` zwischen Zahlen (2D und 3D) durch das echte Malzeichen `×` (`U+00D7`): `45 x 60 cm` → `45⍽×⍽60⍽cm`, `45 * 60 * 12 cm` → `45⍽×⍽60⍽×⍽12⍽cm`, `12,5x19,0 cm` → `12,5⍽×⍽19,0⍽cm` (`safe`).
* **Winkelgrad vs. Temperatur & Prozent (`unit.degree`, `unit.percent`):** `45 °` → `45°` (ohne Leerzeichen), aber `18 °C` → `18⍽°C`, `50 %` → `50⍽%`, `3 ‰` → `3⍽‰`, `12,50 €` → `12,50⍽€` (`safe`). `50%ig` bleibt eng.
* **Echtes Minus (`num.minus`):** `-5 °C` → `−5⍽°C` (`U+2212`) (`safe`).
* **Prime & Doppelprime (`unit.prime`):** Koordinaten und Zoll/Fuß (`51° 50' 18" N` → `51°⍽50′⍽18″⍽N`) (`review`).
* **Tausendergliederung (`num.thousands`):** `10.000` → `10⍽000` ab 5 Stellen (`review`, schützt Jahreszahlen, PLZ, SemVer).
* **Genealogie (`num.genealogy`):** `† 1827` → `†·1827` (`safe`), `+ 1827` im Lebensdaten-Kontext → `†·1827` (`review`).

#### Gruppe 4: Striche & Kopplungen (`dash.*`, `range.*`)
* **Jahres- & Datumsspannen (`range.*`):** `1810-1815` / `1810 - 1815` → `1810–1815`, `3. Mai - 12. Juni 1827` → `3.·Mai·– 12.·Juni·1827`, `12.-14. Mai 1827` → `12.–14.·Mai·1827`, `geb. 1819-` → `geb. 1819–` (`safe`). Nacktes `12-14` bleibt `review`.
* **Gedankenstrich (`dash.parenthetical`):** `Der Bau - ein Hauptwerk - wurde` → `Der Bau·– ein Hauptwerk·– wurde` (`safe`, geschütztes Leerzeichen davor verhindert Zeilenanfangs-Strich).
* **Streckenstrich (`dash.route`):** `Bahnstrecke Dessau-Leipzig` → `review` (niemals `safe`, schützt Doppelnamen wie `Dessau-Roßlau`).
* **Preisstrich (`dash.price`):** `12,-- €` → `12,—⍽€` (`safe`).
* **Geschützter Bindestrich (`dash.nbhyphen`):** Ein-Buchstaben-Vorsilben `E-Mail`, `U-Bahn`, `T-Shirt` → `E‑Mail`, `U‑Bahn`, `T‑Shirt` (`U+2011`, `safe`).
* **Ergänzungsstrich-Schutz:** `Ein- und Ausgang` bleibt strikt kurzer Bindestrich `-`.

#### Gruppe 5: Interpunktion & Apostroph (`punct.*`)
* **Auslassungspunkte (`punct.ellipsis`):**
  * `...` → `…` (`U+2026`), `[...]` → `[…]` (`safe`).
  * Vor `…` bei ausgelassenen Wörtern geschütztes Leerzeichen (`und so weiter·…`), bei abgebrochenem Wort kein Leerzeichen (`verfl…`).
  * Kein vierter Punkt am Satzende (`Er ging …. ` → `Er ging·… `).
* **Wortanfangs-Apostroph & Deppen-Akzente (`punct.apostrophe`):** `’ne`, `’s`, `’90er` (korrigiert falsches `‚ne`/`‘ne` → `’ne`) sowie `geht´s` / ``geht`s`` → `geht’s` (`safe`).
* **Schrägstrich (`punct.slash`):** Eng zwischen Einzelwörtern/Zahlen (`1819/20`, `und/oder`), geschützt vor dem Strich bei mehrteiligen Ausdrücken (`Dessau-Roßlau·/ Wittenberg`).

#### Gruppe 6: Abkürzungen & Belege (`abbr.*`, `ref.*`)
* **Historische Angaben (`ref.century`, `ref.era`):** `18./19. Jh.` → `18./19.·Jh.`, `3. Jh. v. Chr.` → `3.·Jh.·v.⍽Chr.` (`safe`).
* **Quellen & Seiten (`ref.page_range`, `ref.folio`, `ref.section`):** `vgl. Anm. 4, S. 12-14.` → `vgl.·Anm.·4, S.·12–14.`, `S. 12f.` → `S.·12⍽f.`, `S. 12ff.` → `S.·12⍽ff.`, `§ 12 Abs. 3` → `§·12 Abs.·3` (`safe`). `fol. 12v-14r` → `review`.
* **Zweigliedrige Abkürzungen (`abbr.thin`):** `z. B.`, `u. a.`, `d. h.` → `z.⍽B.`, `u.⍽a.`, `d.⍽h.` (`safe`).
* **Doppelter Punkt nach Abkürzung (`abbr.double_dot`):** `usw..` → `usw.` (`safe`).

#### Gruppe 7: Prosa-Typst-Hygiene & Export-Staging (`typst.*`)
* **Leerzeichen vor Fußnote (`typst.footnote_space`):** `Dessau #footnote[…]` → `Dessau#footnote[…]`, `_“_ #footnote[…]` → `_“_#footnote[…]` (`safe`).
* **Kursiv-Zitat-Schachtelung (`typst.italic_quote_nesting`):** `„_Zitat_“` → `_„Zitat“_`, `»_Zitat_«` → `_»Zitat«_` (`review` oder per Profil `safe`).
* **Optische Italic-Correction für kursive Fußnoten (Export-Staging, kein Text-Müll):**
  Im `beforeCompile`-Staging-Hook (für PDF & F5-Vorschau) wird vor jedem `#footnote[` unmittelbar nach einem schließenden Kursiv-Marker (`_#footnote[`, `“_#footnote[`, `«_#footnote[`) ein schriftspezifisches Kerning `#h(0.14em, weak: false)` eingefügt (konfigurierbar in `projekt.toml` unter `[typography] footnote_italic_kern`). Die Original-`.typ`-Datei bleibt 100 % sauber.

#### Gruppe 8: Feinsatz / Typo-Nerd (`nerd.*`, Opt-in)
* **Wortfugen-Ligaturen (`nerd.ligature_fuge`):** Erkennt verbotene deutsche Wortfugen-Ligaturen (`Auf|lage`, `Kauf|frau`, `Dorf|fest`, `Schilf|insel`, `auf|essen`). Standardmäßig rückstandsfrei als `ZWNJ`-Regel im **Export-Staging** (optional als `review`-Hinweis im Panel).

---

### Stufe 3: Konfiguration & Befund-Struktur

#### Profil-Konfiguration (`<data_dir>/plugin_configs/mikrotypografie.toml`)
```toml
[mikrotypografie]
profile = "buchsatz"                 # "buchsatz" (Standard) | "feinsatz" (inkl. Gruppe 8)
date_space = "nbsp"                  # "nbsp" (U+00A0) | "nnbsp" (U+202F)
numeric_date = "preserve"            # "preserve" | "compact" | "spaced"
dim_space = "nnbsp"                  # "nnbsp" (45⍽×⍽60⍽cm) | "nbsp" | "tight"
austrian_months = true
tight_year_ranges = true
archive_signature_guard = true
proper_nouns_mode = "review"         # "review" (Standard) | "safe"
extra_ordinal_nouns = []
extra_street_prefixes = []           # z. B. ["Lungotevere", "Passaggio"]
extra_street_suffixes = []

[mikrotypografie.groups]
date = true
name_addr = true
num_unit = true
dash_range = true
punct = true
abbr_ref = true
typst = true
nerd = false
```

---

## 4. WASM-Schnittstelle (ABI) & Plugin-Struktur

```text
assets/plugins/mikrotypografie/
├── plugin.toml                     # id = "mikrotypografie", version = "2.0.0"
├── index.js                        # Schlanke Brücke: Shortcut Strg+Umschalt+M, Konfig & beforeCompile-Hook
├── mikrotypo.wasm                  # Kompilierte Regel-Engine (Blood-WASM oder Rust-WASM)
├── lists/
│   ├── eigennamen_historisch.toml  # Deklinierbare & feststehende historische Eigennamen
│   └── strassen_europa.toml        # DE/FR/IT/ES/EN Straßengattungen
└── engine-src/                     # Optional im Repo (nicht im Runtime-Bundle)
```

Die Lektorat-UI in `app/ui/src/ui/lektoratDrawer.js` spricht `mikrotypo.wasm` direkt über den gemeinsamen Loader `app/ui/src/wasmLoader.js` (`sm-plugin://mikrotypografie/mikrotypo.wasm`) an.

### Lineare Speicher-ABI (`mikrotypo.wasm`)
* `alloc(len: u32) -> u32`
* `dealloc(ptr: u32, len: u32)`
* `analyze(req_ptr: u32, req_len: u32) -> u64` *(obere 32 Bit = `res_ptr`, untere 32 Bit = `res_len`)*

### JSON-Vertrag (`AnalyzeRequest` → `AnalyzeResponse`)
Offsets (`start`, `end`) sind **UTF-16-Code-Unit-Indizes** für direkte Übergabe an CodeMirror 6 (`changes: { from, to, insert }`).

```json
{
  "engine": "blood-wasm",
  "version": "2.0.0",
  "findings": [
    {
      "start": 17,
      "end": 27,
      "group": "num_unit",
      "rule_id": "unit.dim",
      "confidence": "safe",
      "original": "45 * 60 cm",
      "replacement": "45\u202F\u00D7\u202F60\u202Fcm",
      "reason": "Echtes Malzeichen (×) statt Sternchen in Maßangabe"
    }
  ]
}
```

---

## 5. Qualitätssicherung & Property-Test-Invarianten

Neben den 53 konkreten Fällen in `tests/fixtures/mikrotypografie_cases.json` muss jede Engine-Implementierung vier formale Invarianten bestehen:

1. **Idempotenz:** `apply_safe(apply_safe(text)) == apply_safe(text)`
2. **Substanzerhalt:** Kein Buchstabe und keine Ziffer geht je verloren (außer bei explizit bestätigten `name.proper_nouns`-Ersetzungen).
3. **No-Touch-Garantie:** Jeder durch Stufe 1 geschützte Span bleibt Byte für Byte unverändert.
4. **Span-Hygiene:** Alle `findings` sind streng aufsteigend sortiert, überlappungsfrei (`findings[i].end <= findings[i+1].start`) und liegen auf gültigen UTF-16-Zeichengrenzen.

---

## 6. Akzeptanzkriterien (Definition of Done)

- [ ] `sm-plugin` liefert `.wasm`-Dateien mit `application/wasm` aus.
- [ ] `beforeCompile`-Staging greift auch bei reinen Text-Änderungen (ohne `job.assets`) im Projekt-PDF sowie vor `exportPandoc(...)` (EPUB/DOCX/ODT/HTML).
- [ ] Der gemeinsame Loader `app/ui/src/wasmLoader.js` kapselt `alloc`/`dealloc`/`u64`-JSON-Aufrufe mit Instanz-Caching und Fehler-Isolation.
- [ ] `app/ui/src/ui/lektoratDrawer.js` bindet `mikrotypo.wasm` direkt über `wasmLoader.js` ein; die alte Rust-Doppelung `analyze_microtypography` ist sauber entfernt.
- [ ] Keine vollautomatischen Textänderungen; Änderungen erfolgen ausschließlich nach explizitem Klick auf **„Alle sicheren übernehmen“** (1 Undo-Schritt) oder einzelnes `[Übernehmen]`.
- [ ] Alle 53 Testfälle aus `tests/fixtures/mikrotypografie_cases.json` laufen grün durch.
- [ ] Alle vier Property-Test-Invarianten bestehen automatisierte Prüfläufe.
- [ ] Kursive Zitate vor `#footnote[...]` erhalten im Export-Staging das konfigurierbare Ausgleichs-Kerning ohne Änderung an der `.typ`-Quelldatei.
- [ ] Bei fehlender oder defekter `.wasm`-Datei fängt die Fehler-Isolation in `wasmLoader.js` den Fehler sauber ab, ohne den Editor zu beeinträchtigen.
