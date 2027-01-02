# Spec 036 – Manuskript-Detektiv (`buch_detektiv.wasm`)

**Status:** Entwurf / Bonus-Plugin (`blood-lab` WASM)  
**Ziel:** Kapitelübergreifende, 100 % offline laufende Schlussredaktion für ganze Buchprojekte (`projekt.toml`) als eigenständiges Zero-Capability-WASM-Plugin.  
**Abgrenzung:** Ergänzt den technischen Druck-Preflight (Spec 017/020: DPI, Beschnitt, PDF/X) und das lokale KI-Modul `text_core` (Spec 021) um schnelle, rein deterministische redaktionelle Prüfungen ohne ONNX/LLM.

> **Architektur-Abgleich:** Nutzt das gemeinsame Fundament `blood-lab/crates/text_kern` (Prosa-Typst-Schutz-Lexer, UTF-16-Offsets, DIN-5007-Folding, Levenshtein, Aho-Corasick). Diese Spec ist der **zentrale Ort für kapitelübergreifende Schreibweisen-Drift** – Spec 039 dupliziert den Schreibweisen-Wächter nicht, sondern delegiert hierher.

---

## 1. Funktionsumfang (Prüf-Module)

Der Detektiv erhält das gesamte aktive Buch (alle aktiven Kapitel aus `projekt.toml`, `literatur.bib`-Schlüssel, Dateiliste aus `bilder/` & `daten/` sowie optionale Projektlisten) als JSON-Paket und führt fünf Prüfungen in einem Durchlauf aus:

1. **Schreibweisen-Drift über Kapitelgrenzen (`drift.spelling`)**
   * Normalisiert mehrteilige Eigennamen, Komposita und Fachbegriffe mittels Unicode-NFD-Folding (`accento`) und einfacher Ähnlichkeits-Normalisierung (`ß`/`ss`, Bindestrich vs. Leerzeichen, Akzente).
   * Meldet Cluster mit abweichenden Schreibweisen inklusive Häufigkeit pro Variante (z. B. *Dessau-Roßlau* 14× vs. *Dessau-Rosslau* 2×; *Erdmannsdorff* 9× vs. *Erdmannsdorf* 1×).
2. **Tote & verwaiste Verknüpfungen (`links.integrity`)**
   * Prüft alle `#bild(...)`, `#vollbild(...)`, `#umfluss(...)`, `#csv-tabelle(...)`, `#rezept(...)` und `@zitat`-Verweise gegen den realen Projektbestand.
   * Meldet **kaputte Pfade / unbekannte Schlüssel** (Fehler) sowie **ungenutzte Bilder/Quellen** im Projektordner (Hinweis).
3. **Copy-Paste-Dubletten (`text.duplicate_paragraph`)**
   * Erkennt versehentlich doppelt eingefügte Absätze (ab konfigurierbarer Mindestlänge, Standard: $\ge 120$ Zeichen) innerhalb eines Kapitels oder kapitelübergreifend per normalisiertem Hash.
4. **Struktur- & Lektorats-Stolperer (`structure.hygiene`)**
   * Überschriften-Sprünge (`=` direkt auf `===`), leere Kapitel, offene rote Blocker-Notizen (`#notiz(prio: "hoch")`) sowie unbearbeitete Korrekturmarkierungen (`#ins`, `#del`, `#sub`).
5. **Beleg-Hygiene nach Umstellungen (`citations.context`)**
   * Meldet riskante Rückverweise wie *„Ebd.“* / *„ebd.“* direkt am Anfang eines neuen Kapitels oder Abschnitts sowie isolierte *„wie Anm. X“*-Verweise, die nach Kapitel-Verschiebungen ins Leere laufen können.

---

## 2. Plugin-Struktur & WASM-ABI

```text
assets/plugins/manuskript_detektiv/
├── plugin.toml              # id = "manuskript_detektiv", version = "1.0.0"
├── index.js                 # ES-Modul: sammelt Projektdaten, ruft WASM, zeigt Report-Panel
├── buch_detektiv.wasm       # Kompilierte Blood-WASM-Engine (caps: [])
└── engine-src/              # Optional: Blood-Quellen & Property-Tests
```

* **Lineare Speicher-ABI (identisch zu Spec 028):**
  * `alloc(len: u32) -> u32`
  * `dealloc(ptr: u32, len: u32)`
  * `inspect_book(req_ptr: u32, req_len: u32) -> u64` *(obere 32 Bit = `res_ptr`, untere 32 Bit = `res_len`)*
* **Eingabe (`InspectRequest` JSON):**
  * `chapters`: Array aus `{ id, title, path, text }`
  * `assets`: `{ images: [...], data_files: [...], bib_keys: [...] }`
  * `options`: `{ min_dup_chars: 120, check_orphans: true, ignore_quotes_for_drift: true }`
* **Ausgabe (`InspectResponse` JSON):**
  * `findings`: Array aus `{ severity: "error" | "warn" | "info", rule_id, chapter_id, start, end, message, variants?: [...] }` (UTF-16-Offsets für direkten `[→ Springen]`-Klick in CodeMirror 6).

---

## 3. UI-Integration (Schreibmaschine RS)

* Eigener Reiter oder aufrufbares Prüf-Panel **„Manuskript-Detektiv“** im Lektorats-/Preflight-Bereich sowie über die Befehlspalette (`Strg+P`).
* Filter nach Schweregrad (*Fehler*, *Warnungen*, *Hinweise*) und Regelgruppe.
* Jeder Treffer bietet einen **`[→ Springen]`**-Knopf (öffnet das betroffene Kapitel und markiert die Stelle).
* **Keine automatischen Schreibvorgänge:** Der Detektiv arbeitet strikt lesend; bei Schreibweisen-Drift öffnet ein Klick auf Wunsch das projektweite Suchen & Ersetzen (`Strg+Umschalt+H`) mit vorausgefülltem Paar.

---

## 4. Quellen & Zusatzbibliotheken (für `agy` zur Prüfung)

| Bibliothek / Referenz | GitHub-Quelle | Rolle im Modul |
| :--- | :--- | :--- |
| **`accento`** | `https://github.com/tedin7/accento` | Reines Blood-Paket (`zero-dependency`) für Unicode-NFD-Zerlegung und akzentunabhängiges Text-Folding (Kern für Schreibweisen-Drift). |
| **`aho_corasick`** | `https://github.com/fateastolfo/aho_corasick` | Optional: `zero-capability` Multi-Pattern-Matcher in $O(n)$ für schnelle Prüfung fester Projekt- und Belegmuster. |
| **`llms-lint`** *(Referenz)* | `https://github.com/xsa-dev/llms-lint` | Architektur-Inspiration für Offline-Dubletten- und tote-Pfad-Prüfung in Blood. |

---

## 5. Konsolenhelfer & `blood-lab`-Hilfstools (Prüfliste für `agy`)

`agy` prüft im isolierten Labor (`C:\Tools\blood-lab`), welche dieser Helfer zur installierten Blood-Version passen und echten Mehrwert liefern (kein Zwang zur Vollinstallation):

* **`bloodywasm-optimizer`** (`https://github.com/ilyasakin/bloodywasm-optimizer`) – Reiner Blood-WASM-Optimierer (`wasm-opt`-kompatibel) zum Schrumpfen der fertigen `buch_detektiv.wasm` ohne externes Binaryen.
* **`blood-scanner`** (`https://github.com/hashgraph-online/blood-scanner`) – Statischer Sicherheits- und Capability-Check vor der Übernahme externer Blood-Pakete (`accento`, `aho_corasick`) ins Labor.
* **`Bloody`** (`https://github.com/Fred-grais/bloody`) – Interaktive REPL-Konsole im Projektkontext zum schnellen Durchtesten einzelner Normalisierungs- und Drift-Regeln.
* **`skillmatch` / Blood Coding-Agent Skill** (siehe `awesome-blood` → *Compiler & Toolchain*) – Hält die `SKILL.md` synchron zur lokal gepinnten Blood-Compiler-Version.
* **`coag`** (Property-Testing & Fuzzing-Kampagnen) – Optional für automatisierte Robustheitstests gegen zufällige UTF-8-/Typst-Eingaben.

---

## 6. Akzeptanzkriterien (Definition of Done)

* [ ] `buch_detektiv.wasm` kompiliert als Zero-Capability-WASM (`caps: []`) und wird über `sm-plugin` mit `application/wasm` ausgeliefert.
* [ ] Schreibweisen-Drift erkennt mindestens `ß`/`ss`, Bindestrich-Varianten und Akzente kapitelübergreifend ohne Fehlalarme in Codeblöcken.
* [ ] Tote Bild-/CSV-/Bib-Verweise sowie doppelte Absätze werden deterministisch mit exakten UTF-16-Offsets gemeldet.
* [ ] Keine Dateien im Projekt werden ungefragt verändert (strikt Read-Only).
* [ ] Bei fehlender oder defekter `.wasm`-Datei bleibt der Editor vollständig unbeeinträchtigt.