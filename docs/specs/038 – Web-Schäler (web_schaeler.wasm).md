# Spec 038 – Web-Schäler (`web_schaeler.wasm`) [Mini-Spec]

**Status:** Entwurf / Gemeinsames Hilfsmodul (`blood-lab` WASM)  
**Ziel:** Deterministischer, komplett netzwerkfreier HTML-Extraktor (`caps: []`) für drei Einsatzorte in Schreibmaschine RS (und perspektivisch der Kochmaschine):
1. **Quellen-Werkstatt (`URL-to-Bib`):** Präzise Metadaten-Extraktion (`<meta>`, OpenGraph, Dublin Core, JSON-LD `Article`/`ScholarlyArticle`) für saubere BibTeX-Einträge.
2. **Kochmaschine / Cooklang-Werkstatt:** Befreit Rezept-Webseiten von SEO-Geschichten, Werbung und Navigation und extrahiert strukturierte Zutatenlisten, Tabellen und Zubereitungsschritte (inkl. JSON-LD `Recipe`-Blöcke) als Vorstufe für `.cook`-Dateien.
3. **Recherche-Schäler:** Wandelt gespeicherte HTML-Seiten oder kopierten Web-Quelltext in sauberen Artikeltext für Prosa-Typst oder den TaxoLang-Notizkasten um.

---

## 1. Sicherheits-Architektur (Strikt getrennt!)

* **Kein Netzwerk im WASM:** `web_schaeler.wasm` hat **keine** Netzwerk- oder Dateisystem-Rechte (`caps: []`).
* **SSRF-geschützter Abruf bleibt in Rust:** Das bestehende Rust-Backend (`sm-core` / `src-tauri`) holt eine URL wie in Spec 016 über die SSRF-geschützte Schleuse ab (oder nimmt lokal gespeichertes HTML / Zwischenablage entgegen) und reicht ausschließlich den rohen HTML-String an das WASM-Modul weiter.

---

## 2. WASM-ABI & Modi

* **Lineare Speicher-ABI (identisch zu Spec 028 / 037 / 038):**
  * `alloc(len: u32) -> u32`
  * `dealloc(ptr: u32, len: u32)`
  * `peel_html(req_ptr: u32, req_len: u32) -> u64`
* **Eingabe (`PeelRequest` JSON):**
  ```json
  {
    "html": "<!doctype html>...",
    "base_url": "https://beispiel.de/artikel",
    "mode": "bib" | "recipe" | "article"
  }
  ```
* **Ausgabe (`PeelResponse` JSON):**
  * **`mode: "bib"`:** `{ title, authors: [...], date, site_name, doi?, isbn?, abstract?, canonical_url, raw_json_ld? }`
  * **`mode: "recipe"`:** `{ title, servings?, prep_time?, cook_time?, ingredients: [...], steps: [...], tables: [...], source_url }`
  * **`mode: "article"`:** `{ title, byline?, text_plain, text_typst, tables: [...], links: [...] }`

---

## 3. Quellen & Zusatzbibliotheken (für `agy` zur Prüfung)

| Bibliothek / Referenz | GitHub-Quelle | Rolle im Modul |
| :--- | :--- | :--- |
| **`bleedability`** | `https://github.com/v2nt/bleedability` | Pure-Blood-Port von Mozilla Readability – schält den Hauptartikel als Text/Markdown/JSON aus verrauschten HTML-Seiten. |
| **`setaccio-html`** | `https://github.com/tedin7/setaccio-html` | Zero-Capability-HTML-Extraktor (`caps: []`) für Haupttext, Metadaten und Tabellen – ideal für `mode: "bib"` und `mode: "recipe"`. |

*(Hinweis für `agy`: Im `blood-lab` kurz per `blood-scanner` gegen die gepinnte Compiler-Version prüfen, welches der beiden Pakete sauberer baut – oder ob eine gezielte Kombination am schlanksten ist.)*

---

## 4. Konsolenhelfer (`blood-lab`)

* **`blood-scanner`** (`https://github.com/hashgraph-online/blood-scanner`) – Verifiziert `caps: []` vor der Übernahme.
* **`bloodywasm-optimizer`** (`https://github.com/ilyasakin/bloodywasm-optimizer`) – Hält `web_schaeler.wasm` kompakt.

---

## 5. Akzeptanzkriterien (Definition of Done)

* [ ] `web_schaeler.wasm` kompiliert als Zero-Capability-WASM (`caps: []`) ohne Netzwerkzugriff.
* [ ] `mode: "bib"` liest Titel, Autor(en), Datum und Publikation zuverlässig aus OpenGraph, Dublin Core und JSON-LD aus.
* [ ] `mode: "recipe"` erkennt JSON-LD `Recipe`-Strukturen sowie klassische Zutaten-Listen/-Tabellen und blendet Seiten-Ballast aus.
* [ ] `mode: "article"` liefert sauberen Fließtext ohne Navigations-, Cookie- oder Footer-Reste.
* [ ] Kaputtes oder unvollständiges HTML führt niemals zu einem Absturz (saubere JSON-Fehlerrückgabe).