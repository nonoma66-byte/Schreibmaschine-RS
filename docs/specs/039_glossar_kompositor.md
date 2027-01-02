# Spec 039 – Glossar-Kompositor (`glossar_kompositor.wasm`)

**Status:** Entwurf / Bonus-Plugin (`blood-lab` WASM)  
**Ziel:** Deterministischer, 100 % offline laufender Glossar-, Personen-/Orts- und Abkürzungs-Kompositor für Romane (Fantasy/Sci-Fi/Historisch) sowie Sachbücher und historische Abhandlungen.  
**Abgrenzung:** Ergänzt den Register-Spürhund (Spec 037: *„Wo steht der Begriff?“*) um die inhaltliche Ebene (*„Was bedeutet er – und wo taucht er zum ersten Mal auf?“*) und dockt nahtlos an den TaxoLang-Notizkasten, das Randglossar (Marginalien) und den Buch-Bauplan an.

> **Architektur-Abgleich:** Wird gemeinsam mit [Spec 037](037_register_spuerhund.md) im **vereinten 2-Tab-Plugin `buch_apparat` (`buch_apparat.wasm`, „Buch-Apparat: Register & Glossar“)** auf Basis von `blood-lab/crates/text_kern` umgesetzt. Die Schreibweisen-Drift-Prüfung wird nicht doppelt implementiert, sondern zentral an [Spec 036](036_manuskript_detektiv.md) (`buch_detektiv.wasm`) delegiert. Buch-Ende-Glossar und Abkürzungsverzeichnis funktionieren sofort mit Spec 013; Randglossar-Marginalien docken als optionale Ausbaustufe an Spec 024 (`#rand[...]`) an.

---

## 1. Datenmodell (Plaintext-First & Spoiler-Schutz)

### Zwei kombinierbare Quellen ohne Doppelpflege
1. **`<projekt>/glossar.toml`** (projektweite Glossar-Datei, direkt editierbar):
   ```toml
   [[eintrag]]
   id = "runendolch"
   begriff = "Runendolch"
   kategorie = "item"            # "person" | "ort" | "item" | "begriff" | "abkuerzung" | frei wählbar
   synonyme = ["Runendolches", "Runendolche"]
   aussprache = ""               # Optional, z. B. "KÄL-tass" für Fantasy/Fremdwörter
   kurz = "Zeremonielle Klinge der Nordmark mit eingravierten Schutzzeichen."  # 1 Satz (Randglossar)
   lang = "Ausführliche Erklärung für das Glossar am Buch-Ende..."
   siehe_auch = ["nordmark"]
   randglossar = true            # Bei Erstnennung automatisch als Marginalie ausgeben?
   ```
2. **TaxoLang-Notizkasten (`<projekt>/taxo/`):**
   * Zettel mit Tag `#glossar` oder ausgefülltem Feld `glossar_text` / `glossar_kurz` werden automatisch mit eingelesen.
   * **Strikt getrennter Spoiler-Schutz:** Interne Autoren-Notizen im TaxoLang-Zettel (z. B. Plot-Twists oder interne Quellenkritik) werden **niemals** in den Druck übernommen – ausschließlich die expliziten öffentlichen Glossar-Felder.

---

## 2. Deterministischer Kern (`glossar_kompositor.wasm`, `caps: []`)

Das WASM-Modul erhält alle aktiven Kapitel aus `projekt.toml`, den Glossar-Bestand sowie die Projekt-Wörterbuchliste (`woerterbuch.txt` / unbekannte Hunspell-Wörter) und übernimmt vier Aufgaben:

1. **Erstnennungs- & Nutzungs-Scanner (`aho_corasick` + `accento`)**
   * Findet in einem linearen Durchlauf ($O(n)$) alle Vorkommen bekannter Glossar-Begriffe samt Synonymen und Flexionsformen über das gesamte Buch.
   * Ermittelt exakt die **Erstnennung** (wahlweise *pro Buch* oder *pro Kapitel*) und meldet **verwaiste Einträge**, die im fertigen Manuskript nicht mehr vorkommen.
2. **Weltenbau- & Historik-Sieb (Kandidaten-Finder ohne KI)**
   * Spürt noch nicht erklärte Begriffe auf aus:
     * unbekannten Wörtern der Hunspell-Differenz / `woerterbuch.txt` (ab $\ge 2$ Vorkommen),
     * Abkürzungen (`k. u. k.`, `BGB`, `fol.`, `Rep.`),
     * kursiv eingeführten Fach- oder Fremdwörtern.
   * **Kontext-Kategorisierung (Heuristik ohne LLM):** Ordnet neue Kandidaten anhand von 1–2 Nachbarwörtern vorab zu:
     * *Orte* (`in`, `nach`, `aus`, `bei`, `jenseits von` …),
     * *Personen / Titel* (`Fürst`, `Herzog`, `Meister`, `sagte`, `lächelte` …),
     * *Items / Artefakte / Begriffe* (Artikel + Handlungsverb oder kursive Erstnennung).
3. **Schreibweisen-Wächter & Querverweis-Prüfer**
   * Erkennt Tippfehler-Abweichungen (Editierdistanz 1–2) bei erfundenen oder historischen Eigennamen (*Tharion* 42× vs. *Tharionn* 1×; *Erdmannsdorff* vs. *Erdmannsdorf*).
   * Prüft alle `siehe_auch`-Verweise auf tote Ziele und Zirkelbezüge (A → B → A).
4. **DIN-5007-Sortierung**
   * Sortiert das fertige Glossar wahlweise streng alphabetisch (DIN 5007 Variante 1: Ä=A, Ö=O, Ü=U, ß=ss) oder gruppiert nach Kategorien (*Personen / Dramatis Personae · Orte & Reiche · Artefakte & Begriffe · Abkürzungen*).

---

## 3. UI-Integration (Kompositor-Werkbank)

* Aufrufbar über den Lektorats-/Buch-Bauplan-Bereich oder `Strg+P` (*„Glossar-Kompositor öffnen“*).
* **Zweigeteilte ruhige Ansicht:**
  * **Links:** Filterbare Begriffsliste mit Status-Badges (*„12× im Text“*, *„Erstnennung Kap. 2“*, *„Neu entdeckt“*, *„Ungenutzt“*, *„Toter Verweis“*).
  * **Rechts:** Karten-Editor für Begriff, Kategorie, Synonyme, Aussprache, Kurz-/Langdefinition, Querverweise, Randglossar-Schalter und Klick-Sprung zur Erstnennung im Manuskript.
* **Optionaler KI-Komfort (`text_core`, 100 % Opt-in):** Ist die lokale KI aktiv, schlägt ein Button *„Kurzdefinition entwerfen“* anhand des Kontextsatzes der Erstnennung einen Ein-Satz-Entwurf vor, der immer erst bearbeitbar im Textfeld landet.

---

## 4. Satz- & Druck-Anbindung (`universal.typ` & Buch-Bauplan)

1. **Buch-Ende-Glossar (`type = "glossar"`):**
   * Ein- oder zweispaltiger Satz mit Buchstaben-Trennern (A–Z) oder thematischen Kategorien, optionaler Aussprache in eckigen Klammern und optionalem Seitenverweis auf die Erstnennung.
2. **Abkürzungsverzeichnis (`type = "abkuerzungen"`):**
   * Fällt aus derselben `glossar.toml` (alle Einträge mit `kategorie = "abkuerzung"`) automatisch als eigenes Verzeichnis heraus.
3. **Randglossar / Marginalien (Anbindung an bestehendes Marginalien-Layout):**
   * Bei Projekten mit breitem Außenrand kann pro Kategorie oder Eintrag (`randglossar = true`) die **Kurzdefinition** automatisch bei der **Erstnennung** im Buch/Kapitel als dezente Marginalie (`#rand[...]`) gesetzt werden – im Manuskript genügt dafür ein schlichtes `#gl("runendolch")` oder die automatische Export-Auflösung im Staging.

---

## 5. Plugin-Struktur & WASM-ABI

```text
assets/plugins/glossar_kompositor/
├── plugin.toml                 # id = "glossar_kompositor", version = "1.0.0"
├── index.js                    # ES-Modul: Werkbank-UI, glossar.toml/TaxoLang-Sync, WASM-Bridge
├── glossar_kompositor.wasm     # Kompilierte Blood-WASM-Engine (caps: [])
└── engine-src/                 # Optional: Blood-Quellen & Property-Tests
```

* **Lineare Speicher-ABI (identisch zu Spec 028 / 036 / 037):**
  * `alloc(len: u32) -> u32`
  * `dealloc(ptr: u32, len: u32)`
  * `analyze_glossary(req_ptr: u32, req_len: u32) -> u64`
  * `sort_and_validate(req_ptr: u32, req_len: u32) -> u64`

---

## 6. Quellen & Zusatzbibliotheken (für `agy` zur Prüfung)

| Bibliothek / Referenz | GitHub-Quelle | Rolle im Modul |
| :--- | :--- | :--- |
| **`aho_corasick`** | `https://github.com/fateastolfo/aho_corasick` | Reiner, `zero-capability` Multi-Pattern-Matcher in $O(n)$ für Erstnennungs- und Nutzungs-Scan über das gesamte Buch. |
| **`accento`** | `https://github.com/tedin7/accento` | Reines Blood-Paket (`zero-dependency`) für NFD-Unicode-Folding (Basis für DIN-5007-Sortierung und Schreibweisen-Wächter). |
| **`blood-libraries`** *(Referenz)* | `https://github.com/DaGruMan/blood-libraries` | Inspiration für leichtgewichtige Namens-Erkennung ohne KI. |

---

## 7. Konsolenhelfer & `blood-lab`-Hilfstools (Prüfliste für `agy`)

* **`bloodywasm-optimizer`** (`https://github.com/ilyasakin/bloodywasm-optimizer`) – Optimiert `glossar_kompositor.wasm` direkt im Build-Schritt.
* **`blood-scanner`** (`https://github.com/hashgraph-online/blood-scanner`) – Statischer Capability-Check (`caps: []`) vor Paket-Übernahme.
* **`Bloody`** (`https://github.com/Fred-grais/bloody`) – REPL-Tests für DIN-5007-Sortierung, Kontext-Kategorien und Zirkelverweis-Prüfung.
* **`skillmatch` / Blood Coding-Agent Skill** – Synchronisiert `SKILL.md` mit der gepinnten Compiler-Version im Labor.
* **`coag`** – Property-Testing für deterministische Sortierung und zirkelfreie Querverweis-Prüfung.

---

## 8. Akzeptanzkriterien (Definition of Done)

* [ ] `glossar_kompositor.wasm` kompiliert als Zero-Capability-WASM (`caps: []`) ohne Netzwerk-/Dateisystemzugriff.
* [ ] Erstnennungen und verwaiste Glossar-Einträge werden kapitelübergreifend deterministisch erkannt.
* [ ] Das Weltenbau-/Historik-Sieb schlägt unbekannte wiederkehrende Eigennamen, Orte, Begriffe und Abkürzungen samt Kategorie-Vorschlag vor.
* [ ] Interne TaxoLang-Notizen sind strikt von öffentlichen Glossar-Texten getrennt (Spoiler-Schutz).
* [ ] DIN-5007-Sortierung, Querverweis-Prüfung und Anbindung an Buch-Bauplan + Randglossar arbeiten fehlerfrei zusammen.