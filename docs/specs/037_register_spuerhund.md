# Spec 037 – Register-Spürhund (`register_spuerhund.wasm`)

**Status:** Entwurf / Bonus-Plugin (`blood-lab` WASM)  
**Ziel:** Deterministischer, blitzschneller Index- und Namens-Scanner für Personen-, Orts- und Sachregister im gesamten Buchprojekt – komplett ohne KI/ONNX.  
**Abgrenzung:** Nutzt vorhandene TaxoLang-Zettel (Spec 014), `eigennamen.toml` und den Buch-Bauplan (Spec 013), um das manuelle Auszeichnen von `#reg(...)`- / `#index[...]`-Stellen drastisch zu beschleunigen.

> **Architektur-Abgleich:** Wird gemeinsam mit [Spec 039](039_glossar_kompositor.md) im **vereinten 2-Tab-Plugin `buch_apparat` (`buch_apparat.wasm`, „Buch-Apparat: Register & Glossar“)** auf Basis von `blood-lab/crates/text_kern` umgesetzt. Beide teilen denselben Katalog-Scanner (TaxoLang + `eigennamen.toml` + `glossar.toml`), denselben Entdecker-Modus und dieselben No-Touch-Zonen.

---

## 1. Funktionsumfang (Zwei Arbeitsmodi)

### Modus A: Katalog-Jagd (exakt & synonym-fähig)
* Zieht sich alle bekannten Begriffe samt `~`-Synonymen aus:
  1. dem **TaxoLang-Notizkasten** (`<projekt>/taxo/`),
  2. der projektbezogenen **`eigennamen.toml`**,
  3. einer optionalen **`register_begriffe.toml`** (manuelle Stichwortliste mit Ziel-Register wie `personen`, `orte`, `sachen`).
* Durchsucht alle aktiven Kapitel in einem einzigen linearen Durchlauf ($O(n)$) über `aho_corasick` (kombiniert mit `accento`-Folding für historische Schreibweisen und Diakritika).
* Findet jede Fundstelle, die im Manuskript noch **nicht** mit einem Register-Tag versehen ist, und ordnet Synonyme automatisch dem kanonischen Haupteintrag zu.

### Modus B: Freier Entdecker-Modus (ohne KI)
* Findet zusätzlich wiederkehrende großgeschriebene Mehrwort-Namen und Titel-Konstruktionen (z. B. *Fürst Leopold III.*, *Wörlitzer Anlagen*, *Schloss Mosigkau*) außerhalb von Satzanfängen.
* Sortiert neue Kandidaten nach Häufigkeit und schlägt sie zur Übernahme in die Registerliste vor.

### Schutz- & No-Touch-Zonen (verbindlich)
Der Scanner überspringt automatisch:
* Bereits vorhandene `#reg(...)`- und `#index[...]`-Markierungen (kein doppeltes Auszeichnen!),
* Überschriften (`=`, `==`, …),
* Parameter von Prosa-Typst-Befehlen (`#bild(...)`, `#vollbild(...)`, `#csv-tabelle(...)`, `#rezept(...)`),
* Codeblöcke (`` ```...``` ``) und Inline-Code.

---

## 2. Plugin-Struktur & WASM-ABI

```text
assets/plugins/register_spuerhund/
├── plugin.toml              # id = "register_spuerhund", version = "1.0.0"
├── index.js                 # ES-Modul: Katalog-Sammler, Vorschau-Panel & 1-Undo-Anwendung
├── register_spuerhund.wasm  # Kompilierte Blood-WASM-Engine (caps: [])
└── engine-src/              # Optional: Blood-Quellen & Property-Tests
```

* **Lineare Speicher-ABI:**
  * `alloc(len: u32) -> u32`
  * `dealloc(ptr: u32, len: u32)`
  * `scan_index(req_ptr: u32, req_len: u32) -> u64`
* **Eingabe (`IndexScanRequest` JSON):**
  * `chapters`: Array aus `{ id, title, text }`
  * `catalog`: Array aus `{ canonical, register: "personen" | "orte" | "sachen", synonyms: [...] }`
  * `options`: `{ discover_unknown: true, min_occurrences: 2, accent_insensitive: true }`
* **Ausgabe (`IndexScanResponse` JSON):**
  * `matches`: Gruppiert nach `canonical` mit allen Fundstellen `{ chapter_id, start, end, matched_text, context_snippet, suggested_tag }`.
  * `discoveries`: Liste neu entdeckter Mehrwort-Kandidaten mit Häufigkeit.

---

## 3. UI-Integration & Kontrolliertes Auszeichnen

* Aufrufbar über den Lektorats-/Buch-Bauplan-Bereich oder `Strg+P` (*„Register-Spürhund starten“*).
* **Kein Blindflug:** Treffer werden gruppiert nach Begriff und Register-Typ angezeigt (mit Kontext-Ausschnitt und Häkchen pro Fundstelle oder pro Begriff).
* **1-Undo-Garantie:** Das Übernehmen der angehakten `#reg(...)`-Markierungen im aktiven Kapitel erfolgt in CodeMirror 6 als **ein einziger Undo-Schritt (`Strg+Z`)**.
* Optionale Rückkopplung: Neu entdeckte Kandidaten lassen sich per 1-Klick in `register_begriffe.toml` (oder als neuer TaxoLang-Zettel) sichern.

---

## 4. Quellen & Zusatzbibliotheken (für `agy` zur Prüfung)

| Bibliothek / Referenz | GitHub-Quelle | Rolle im Modul |
| :--- | :--- | :--- |
| **`aho_corasick`** | `https://github.com/fateastolfo/aho_corasick` | Reiner, `zero-capability` Multi-Pattern-Matcher in $O(n)$ – Kern für den blitzschnellen Katalog-Scan über ganze Bücher. |
| **`accento`** | `https://github.com/tedin7/accento` | Reines Blood-Paket (`zero-dependency`) für NFD-Unicode-Zerlegung und akzentunabhängiges Matching historischer Namen. |
| **`blood-libraries`** *(Referenz)* | `https://github.com/DaGruMan/blood-libraries` | Enthält leichtgewichtige Namens-Erkennungs-Bausteine als Inspiration für Modus B (Entdecker-Modus). |

---

## 5. Konsolenhelfer & `blood-lab`-Hilfstools (Prüfliste für `agy`)

`agy` prüft im isolierten Labor (`C:\Tools\blood-lab`), welche Helfer für Build, Test und Verifikation sinnvoll sind:

* **`bloodywasm-optimizer`** (`https://github.com/ilyasakin/bloodywasm-optimizer`) – Optimiert `register_spuerhund.wasm` direkt im Build-Schritt.
* **`blood-scanner`** (`https://github.com/hashgraph-online/blood-scanner`) – Prüft `aho_corasick` und `accento` vor der Einbindung statisch auf `caps: []` und fremde Abhängigkeiten.
* **`Bloody`** (`https://github.com/Fred-grais/bloody`) – Schnelle REPL-Tests für Wortgrenzen-Erkennung und No-Touch-Zonen.
* **`skillmatch` / Blood Coding-Agent Skill** (siehe `awesome-blood` → *Compiler & Toolchain*) – Sichert aktuelle Blood-Syntax für `agy`.
* **`coag`** – Property-Testing für Idempotenz (ein zweiter Scan nach dem Auszeichnen darf **0** neue Treffer für dieselben Stellen liefern) und Span-Hygiene (keine Überlappungen).

---

## 6. Akzeptanzkriterien (Definition of Done)

* [ ] `register_spuerhund.wasm` läuft als Zero-Capability-WASM (`caps: []`) ohne Netzwerk-/Dateisystemzugriff.
* [ ] Katalog-Jagd findet alle unmarkierten Begriffe und `~`-Synonyme aus TaxoLang/`eigennamen.toml` in einem Durchlauf.
* [ ] **Idempotenz-Test:** Bereits mit `#reg(...)` oder `#index[...]` versehene Stellen sowie Überschriften, Bild-Parameter und Codeblöcke werden niemals erneut vorgeschlagen.
* [ ] Übernahme im Editor erfolgt kontrolliert nach Auswahl und lässt sich mit einem `Strg+Z` rückgängig machen.
* [ ] Alle gelieferten Spans sind streng aufsteigend, überlappungsfrei und auf gültigen UTF-16-Grenzen.