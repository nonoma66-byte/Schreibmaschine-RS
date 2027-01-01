# Spec 028: Mikrotypografie-Engine v2 (Datums-/Archivsatz & WASM-Plugin-Architektur)

* **Status:** Post-v1.0 Entwurf (Pilotmodul für Blood-WASM / sprachagnostische WASM-Engine)
* **Dateipfad:** `docs/specs/028_mikrotypografie_engine_v2.md`
* **Plugin-ID:** `mikrotypografie` (`assets/plugins/mikrotypografie/` bzw. Nutzer-Override in `<data_dir>/plugins/mikrotypografie/`)
* **Bezug zur Verfassung (`GEMINI.md`):** Plaintext-First (reines UTF-8 `.typ`), 100 % offline, Vanilla JS + CodeMirror 6, strikte Fehler-Isolation über Plugin-API v3.0.

---

## 1. Ziel & Architektur-Entscheidung

Das bestehende Referenz-Plugin `mikrotypografie` (`Strg+Umschalt+M`) wird von einfachen zeilen-/regexbasierten Einzelersetzungen auf eine **deterministische 3-Stufen-Prüfengine** umgestellt. Fokus sind die kniffligen Fälle im deutschen Buch-, Jahrbuch- und Archivsatz – insbesondere ausgeschriebene Daten, Zifferndaten, Zeitspannen, historische Epochen und Quellenverweise – ohne Prosa-Typst-Befehle, ISO-Daten oder Archivsignaturen zu beschädigen.

### Kernentscheidungen
1. **Entkoppelte WASM-Engine (`mikrotypo.wasm`):**
   Die gesamte Lexer- und Regel-Logik lebt in einer kompakten, zustandslosen WebAssembly-Datei, die direkt im Frontend-Plugin (WebView) geladen wird. Das garantiert null IPC-Latenz, identisches Verhalten auf Windows und Linux sowie vollständige Sandbox-Isolation.
2. **Sprach-Agnostik (Blood-Pilot mit sicherer Rückfall-Option):**
   Die Schnittstelle zwischen `index.js` und `mikrotypo.wasm` ist ein strikter JSON-über-UTF-8-Vertrag. Damit eignet sich der Kern ideal als **Blood-WASM-Pilotmodul** (inkl. eingebautem Property-Testing). Sollte ein Pre-Alpha-Update von Blood klemmen, lässt sich dieselbe ABI ohne jede Änderung am Frontend durch ein Rust-WASM- oder JS-Modul gegen denselben Testkatalog (`tests/fixtures/mikrotypografie_cases.json`) ersetzen.
3. **Klare Aufgabentrennung im Lektorat:**
   Mehrzeilenfeste Anführungszeichen (`„…“`, `»…«`) und Zitate-Belegprüfungen verbleiben im bestehenden Dokument-Scanner des Lektorats. Spec 028 kümmert sich strikt um **Daten, Spannen, historische Angaben, geschützte/schmale Leerzeichen (`U+00A0` / `U+202F`), Abkürzungen, Einheiten, Auslassungspunkte und Mehrfachleerzeichen**.

---

## 2. Minimale Backend-Erweiterung (`app/src-tauri`)

Analog zur `.glb`-Freischaltung aus Spec 026 benötigt das Rust-Backend lediglich eine einzige Ergänzung im Custom-Protokollhandler `sm-plugin`:

* Dateiendung `.wasm` mit MIME-Type `application/wasm` ausliefern (unter Beibehaltung von Path-Traversal-Schutz und `Cache-Control: no-store`).
* Keine neuen Rust-Crates, keine neuen Tauri-Commands.
* Plugin-Einstellungen laufen unverändert über `read_plugin_config("mikrotypografie")` / `write_plugin_config(...)` als Klartext-TOML (`<data_dir>/plugin_configs/mikrotypografie.toml`).

---

## 3. Die 3-Stufen-Pipeline der Engine

### Stufe 1: Prosa-Typst-fähiger Schutz-Lexer (No-Touch-Zones)
Vor jeder Regelanwendung zerlegt ein Scanner den UTF-8-Quelltext in *geschützte Spans* und *prüfbaren Fließtext*:

* **Strikt geschützt (Byte-für-Byte unantastbar):**
  * Eingezäunte Codeblöcke (```` ```…``` ```` inkl. Mermaid/Code) und Inline-Code (`` `…` ``)
  * URLs, E-Mails, `@zitat`-Schlüssel und `<labels>`
  * Typst-Makronamen samt `(...)`-Parameterlisten: `#bild(...)`, `#werk(...)`, `#tafel(...)`, `#rezept(...)`, `#notiz(...)`, `#anker(...)`, `#verweis-rand(...)` usw.
  * ISO-8601-Daten (`YYYY-MM-DD`, z. B. `2027-01-01`)
  * Versionsnummern / SemVer (`v5.6.0.0`, `0.15.1`) und IP-Adressen
  * Archiv- und Aktensignaturen (`Sign. A-14/2026`, `Rep. C 9e Nr. 12-1`, `Best. ...`, `Inv.-Nr. HK-5161`)
  * Echte Kopplungs-Bindestriche (`1920er-Jahre`, `Mai-Ausgabe`)
* **Explizit durchlässig (Fließtext-Container):**
  * Inhalte innerhalb eckiger Inhaltsklammern `[...]` von Prosa-Typst-Bausteinen wie `#footnote[...]`, `#infobox[...]`, `#ohne-einzug[...]`, `#einzug[...]`, `#ins[...]`, `#sub[...]`, `#mark[...]`, `#notiz[...]`.

### Stufe 2: Semantischer Parser & Profil-Formatierer
Statt isolierte Punkte oder Bindestriche zu ersetzen, erkennt die Engine zusammenhängende Strukturen (`date.full`, `date.abbrev_month`, `date.month_year`, `date.day_month`, `date.numeric_compact`, `date.numeric_spaced`, `date.dual_calendar`, `range.years`, `range.date_compound`, `range.day_month`, `range.open_end`, `hist.century`, `hist.era`, `ref.page_range`, `ref.section`, `abbr.thin_unit`) und formatiert sie gemäß Profil:

```toml
[mikrotypografie]
date_space = "nbsp"          # "nbsp" (U+00A0, Standard) | "nnbsp" (U+202F)
numeric_date = "preserve"    # "preserve" (01.01.2027 bleibt eng, 1. 1. 2027 -> 1.⍽1.⍽2027) | "compact" | "spaced"
austrian_months = true       # erkennt auch Jänner / Feber
tight_year_ranges = true     # 1810 - 1815 -> 1810–1815
archive_signature_guard = true
```

### Stufe 3: Strukturierte Befunde statt stummem Überschreiben
Die Engine liefert eine streng sortierte, überlappungsfreie Liste von Befunden mit Konfidenzstufe:

* **`auto`:** Eindeutige Fälle (z. B. `1. Mai 1827`, `1810-1815`, `z. B.`, `3. Jh. v. Chr.`). Dürfen über `Strg+Umschalt+M` (*„Alle sicheren Korrekturen anwenden“*) in **einem** CodeMirror-Undo-Schritt (`Strg+Z`) angewendet werden.
* **`review`:** Mehrdeutige Stellen (z. B. nacktes `12-14`, `fol. 12v-14r`, `1. 5.`). Werden **niemals** automatisch ersetzt, sondern im Mikrotypografie-Abschnitt des Lektorats-Drawers mit `[→ Springen]`, `[Übernehmen]` und `[Ignorieren]` angezeigt.

---

## 4. WASM-Schnittstelle (ABI) & Plugin-Struktur

```text
assets/plugins/mikrotypografie/
├── plugin.toml              # id = "mikrotypografie", version = "2.0.0"
├── index.js                 # ES-Modul: lädt mikrotypo.wasm, bindet Lektorat-UI & Strg+Umschalt+M
├── mikrotypo.wasm           # Kompilierte Regel-Engine (Blood-WASM oder Rust-WASM)
└── engine-src/              # Optional im Repo (nicht im Runtime-Bundle): Quellen & Property-Tests
```

### Lineare Speicher-ABI (`mikrotypo.wasm`)
* `alloc(len: u32) -> u32`
* `dealloc(ptr: u32, len: u32)`
* `analyze(req_ptr: u32, req_len: u32) -> u64` *(gepackter Rückgabewert: obere 32 Bit = `res_ptr`, untere 32 Bit = `res_len`)*

### JSON-Vertrag (`AnalyzeRequest` → `AnalyzeResponse`)
Offsets (`start`, `end`) werden als **UTF-16-Code-Unit-Indizes** geliefert, damit CodeMirror 6 sie direkt und ohne Umrechnung an `changes: { from, to, insert }` übergeben kann.

```json
// Request
{
  "text": "Vgl. Brief vom 12. Mai 1819, S. 10-12.",
  "options": {
    "date_space": "nbsp",
    "numeric_date": "preserve",
    "austrian_months": true,
    "tight_year_ranges": true,
    "archive_signature_guard": true
  }
}

// Response
{
  "engine": "blood-wasm",
  "version": "2.0.0",
  "findings": [
    {
      "start": 15,
      "end": 27,
      "rule_id": "date.full",
      "confidence": "auto",
      "original": "12. Mai 1819",
      "replacement": "12.\u00A0Mai\u00A01819",
      "reason": "Geschützte Leerzeichen im ausgeschriebenen Datum"
    }
  ]
}
```

---

## 5. Qualitätssicherung & Property-Test-Invarianten

Neben den 32 konkreten Testfällen in `tests/fixtures/mikrotypografie_cases.json` muss jede Engine-Implementierung vier formale Invarianten gegen zufällige Eingaben (Fuzzing / Blood-Property-Tests) bestehen:

1. **Idempotenz:** `apply_auto(apply_auto(text)) == apply_auto(text)`
2. **Substanzerhalt:** Entfernt man alle Leerzeichen und normalisiert `-`/`–`, sind Eingabe und `apply_auto(text)` zeichenidentisch (kein Buchstabe und keine Ziffer darf je verschwinden).
3. **No-Touch-Garantie:** Jeder durch Stufe 1 markierte geschützte Span bleibt Byte für Byte unangetastet.
4. **Span-Hygiene:** Alle `findings` sind streng aufsteigend sortiert, überlappungsfrei (`findings[i].end <= findings[i+1].start`) und liegen auf gültigen UTF-16-Zeichengrenzen.

---

## 6. Akzeptanzkriterien (Definition of Done)

- [ ] `sm-plugin` liefert `.wasm`-Dateien mit `application/wasm` aus.
- [ ] Alle 32 Testfälle aus `tests/fixtures/mikrotypografie_cases.json` laufen grün durch.
- [ ] Alle vier Property-Test-Invarianten bestehen automatisierte Prüfläufe.
- [ ] `Strg+Umschalt+M` wendet ausschließlich `auto`-Befunde als **einen** Undo-Schritt (`Strg+Z`) an; `review`-Fälle bleiben unangetastet und erscheinen im Lektorats-Panel.
- [ ] Durch die sichtbaren Leerzeichen-Markierungen (Spec 006) sind neu gesetzte `U+00A0` und `U+202F` im Papier sofort erkennbar.
- [ ] Bei fehlender oder defekter `.wasm`-Datei fängt die Plugin-Isolation den Fehler sauber ab, ohne den Editor zu beeinträchtigen.

## 7. Explizite Nicht-Ziele

* Keine doppelte Anführungszeichen-Logik (verbleibt im Lektorats-Scanner).
* Keine automatische Silbentrennung oder Grammatik-/Kommaprüfung.
* Kein Eingriff in `sm-typst` oder `universal.typ` (das Manuskript enthält direkt sauberes UTF-8).