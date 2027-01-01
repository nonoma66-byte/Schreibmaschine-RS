# Spec 032: Stilmetrik-Engine, Lesbarkeitsindizes & Kapitel-Röntgen (`stilmetrik.wasm`)

* **Status:** Post-v1.0 Entwurf (Regel- & Metrik-Pilotmodul für Blood-WASM / sprachagnostische WASM-Engine)
* **Dateipfad:** `docs/specs/032_stilmetrik_kapitel_roentgen.md`
* **Heimat:** Ausbau und **vollständige Ablösung** der bisherigen einfachen Füllwort-/Wiederholungs-Prüfung `analyze_style` im Lektorats-Sub-Tab *Stil & Synonyme* (`app/ui/src/ui/lektoratDrawer.js`, Spec 011) durch `stilmetrik.wasm` über den gemeinsamen Loader `app/ui/src/wasmLoader.js`
* **Voraussetzung:** `.wasm`-Auslieferung (`application/wasm`) im `sm-plugin`-Protokoll (Spec 028)
* **Bezug zur Verfassung (`GEMINI.md`):** Plaintext-First (reines UTF-8 & editierbare TOML/TXT-Listen), 100 % offline, Vanilla JS + CodeMirror 6, 0 MB KI-Gewichte, niemals automatische Textänderungen.

---

## 1. Ziel & Architektur-Entscheidung

Die bisherigen einfachen Füllwort- und Wortwiederholungs-Helfer aus dem Lektorat (Spec 011) werden durch eine schnelle, **100 % deterministische Stilmetrik-Engine (`stilmetrik.wasm`)** im WebView ersetzt – kein „Doppelt-Gemoppelt“, sondern ein einziger, ruhiger Ort für Stil, Klang und Lesbarkeit. `app/ui/src/ui/lektoratDrawer.js` bindet `stilmetrik.wasm` direkt über den gemeinsamen JS-WASM-Loader `app/ui/src/wasmLoader.js` (via `sm-plugin://stilmetrik/stilmetrik.wasm`) ein; die bisherige Rust-Doppelung `analyze_style` (`crates/sm-core/src/style_check.rs`, `app/src-tauri/src/commands.rs`, `app/src-tauri/src/lib.rs`, `app/ui/src/api/tauri.js`) wird dabei sauber entfernt.

* **Text-Spiegel statt Bevormundung:** `stilmetrik.wasm` verändert niemals automatisch Text und nutzt kein LLM. Es liefert reproduzierbare Kennzahlen, klickbare Rhythmus-Grafiken und zuschaltbare Papier-Markierungen.
* **Null Latenz im WebView:** Läuft direkt im Frontend (< 5 ms pro Kapitel) ohne IPC-Overhead; bei Projekt-Vergleichen analysiert das Modul alle Kapitel sequenziell im Hintergrund.
* **Sprach-Agnostik (`blood-lab`-kompatibel):** Strikter JSON-über-UTF-8-Vertrag; ideal für Blood-WASM inkl. Property-Testing, bei Bedarf 1:1 durch Rust-WASM austauschbar.

---

## 2. Prosa-Typst-Vorfilter & Bereichs-Trennung

Damit Fußnoten-Apparate und historische Quellenzitate die Stil- und Lesbarkeitswerte nicht verfälschen, zerlegt ein Schutz-Lexer (analog zu Spec 028) das Manuskript vor der Analyse in getrennte Bereiche:

* **Immer ausgeschlossen:** Codeblöcke (```` ```…``` ````), Inline-Code, `#bild(...)`-Parameter, `#notiz[...]`, gestrichener Text in `#del[...]`, Typst-Kommentare (`// ...`), URLs und `@zitat`-Schlüssel.
* **Per Schalter im Panel getrennt steuerbar:**
  * **Fußnoten (`#footnote[...]`):** Standardmäßig *ausgeschlossen* für Satzlänge und Lesbarkeit (per Klick einbeziehbar).
  * **Wörtliche Zitate (`„…“`, `»…«`):** Standardmäßig für *Stil, Wiederholungen & Lesbarkeit* ausblendbar, damit historische Quellen-Schachtelsätze nicht als eigener Stilfehler gezählt werden.

---

## 3. Die vier Analyse-Säulen

### Säule A: Satzrhythmus & Klang
* **Satzlängen-Verteilung:** Aufschlüsselung in kurz (< 10 Wörter), mittel (10–20), lang (21–30) und Bandwurm (> 30 Wörter, je nach Genre-Profil).
* **Rhythmus-Varianz:** Erkennt monotone Ketten (4+ aufeinanderfolgende Sätze ähnlicher Länge).
* **Satzanfangs-Monotonie:** Markiert gehäufte identische Satzanfänge oder Pronomen-Ketten innerhalb desselben Absatzes.
* **Interaktive Rhythmus-Sparkline:** Kompaktes Balken-SVG (ein Balken pro Satz, farblich dezent nach Länge abgestuft). Ein Klick auf einen Balken springt sofort zum entsprechenden Satz im Editor.

### Säule B: Satzbau & Klarheit
* **Schachtelsatz-Score:** Zählt Kommas, Klammern, Gedankenstriche und Nebensatz-Einleiter pro Satz.
* **Nominalstil-Radar:** Erkennt Ballungen von Substantivierungen (`-ung`, `-heit`, `-keit`, `-tion`, `-ität`) sowie konfigurierbare Funktionsverbgefüge (TOML-Liste).
* **Passiv- & Hilfsverb-Anteil:** Deterministische Heuristik für `werden`-Passiv sowie Häufungen von `sein` / `haben` / Modalverben.

### Säule C: Wortschatz, Echos & persönliche Lieblingsmarotten
* **Stemming-Wiederholungen im Nahbereich:** Einstellbares Wortfenster (Standard: 50 Wörter) mit leichtem deutschem Suffix-Stemming (erkennt z. B. *bauen / baute / erbauten*). Eigennamen aus `woerterbuch.txt` und `<projekt>/taxo/` (Titel & `~`-Synonyme) werden automatisch ausgenommen. Klick auf ein Echo bietet direkten Sprung zum lokalen **OpenThesaurus**.
* **Kategorisierte Füllwörter & Weichmacher (TOML-Listen):** Getrennt nach *Füllwörtern*, *Verstärkern*, *Weichmachern/Modalwörtern* und *Kanzleisprache*.
* **Persönliche Lieblingsmarotten (`stil_marotten.txt`):**
  * 2-Ebenen-Ablage (1 Wort/Phrase pro Zeile): `<projekt>/stil_marotten.txt` (projektspezifisch) + `<data_dir>/stil_marotten.txt` (persönliche Autoren-Marotten über alle Bücher hinweg, z. B. *plötzlich*, *blickte*, *schließlich*, *irgendwie*).
  * Erscheint als eigener, übersichtlicher Zähler-Block mit Treffer-Sprüngen – bewusst als individuelles Stil-Bewusstsein des Autors.
* **Wortschatz-Vielfalt (MATTR):** *Moving-Average Type-Token Ratio* (Fenster z. B. 100 Wörter) statt naivem TTR, damit kurze und lange Kapitel fair vergleichbar bleiben.

### Säule D: Lesbarkeitsindizes & Text-Balance
* **LIX (Lesbarkeitsindex nach Björnsson):** Extrem robust für deutsche Texte ohne Silbenzähl-Fehler (`Ø Satzlänge + Anteil langer Wörter > 6 Buchstaben`).
* **Wiener Sachtextformel (WSTF 1):** Klassischer deutscher Index für Sach- und Fachtexte (deterministischer deutscher Silbenzähler).
* **Flesch-DE (nach Amstad):** Bekannter 0–100-Wert für die schnelle Einordnung.
* **Text-Balance:** Verhältnis **Dialog vs. Erzähltext** (Belletristik) sowie **Eigenanteil vs. Zitat- & Fußnoten-Dichte** (Sachbuch/Jahrbuch).

---

## 4. Genre-Profile (Ziel-Korridore statt starrer Ampeln)

Konfigurierbar in `<data_dir>/plugin_configs/stilmetrik.toml` (und pro Projekt in `projekt.toml` überschreibbar):

| Profil | Ø Satzlänge (Ziel) | LIX-Korridor | Schwerpunkt |
|---|---|---|---|
| **Roman / Belletristik** | 10–18 Wörter | 35–48 | Rhythmus-Varianz, Wort-Echos, Marotten, Dialoganteil |
| **Sachbuch / Biografie** *(Standard)* | 14–22 Wörter | 45–55 | Schachtelsätze, Nominalstil, LIX/WSTF, Zitat-Trennung |
| **Wissenschaft / Archiv** | 16–26 Wörter | 55–65 | Bandwurm-Ausreißer (> 40 W.), Funktionsverbgefüge, Fußnoten getrennt |
| **Brief / Klar & Direkt** | 10–16 Wörter | 35–45 | Kanzleisprache, Passiv, Schachtelsätze |

---

## 5. Benutzeroberfläche: Aktuelles Kapitel & Kapitel-Röntgen

Wohnt ruhig im rechten **Lektorat**-Drawer im aufgewerteten Sub-Tab **Stil & Synonyme** (aktualisiert sich nur bei geöffnetem Tab per Button oder sanftem Debounce – kein Gezappel beim Tippen):

1. **Ansicht „Aktuelles Kapitel“:**
   * Profil-Auswahl + Bereichs-Schalter (*Fußnoten einbeziehen*, *Zitate ausblenden*).
   * Kompakte Kennzahlen-Karten (**LIX**, **WSTF**, **Flesch-DE**, **MATTR**, **Ø Satzlänge**, **Dialog-/Zitatanteil**).
   * **Interaktive Satzrhythmus-Sparkline** (Klick → Sprung zum Satz).
   * **Zuschaltbare Papier-Heatmap (1 Kategorie aktiv):** Filter-Chips (*Bandwurmsätze*, *Wiederholungen*, *Füllwörter*, *Lieblingsmarotten*, *Nominalstil*, *Passiv*) legen auf Wunsch eine dezente CodeMirror-Markierung über exakt diese Treffer im Papier.
   * Trefferlisten + direkter Zugang zum **OpenThesaurus**.
2. **Ansicht „Buch-Vergleich“ (Kapitel-Röntgen):**
   * Bei geöffnetem Projekt lädt die UI die Kapitel über den bestehenden Tauri-Command `read_project_chapters`; `stilmetrik.wasm` analysiert alle im Buch-Bauplan aktiven Kapitel und zeigt eine sortierbare Vergleichstabelle:
     `Kapitel | Wörter | Ø Satzlänge | LIX | WSTF | MATTR | Dialog/Zitat % | Mini-Sparkline`
   * Ausreißer-Kapitel (z. B. ein plötzlich extrem zähes oder ungewöhnlich kurzes Kapitel) werden dezent hervorgehoben; ein Klick öffnet das Kapitel direkt im Editor.

---

## 6. WASM-Schnittstelle (ABI) & Property-Test-Invarianten

```text
assets/plugins/stilmetrik/
├── plugin.toml
├── index.js                      # Schlanke Plugin-Brücke (Konfig & optionaler Shortcut)
├── stilmetrik.wasm               # Stil- & Lesbarkeits-Engine (Blood-WASM / Rust-WASM)
└── lists/
    ├── fuellwoerter_de.toml      # Kategorisierte Füllwörter, Verstärker, Kanzleisprache
    └── funktionsverben_de.toml   # Typische Nominalstil-/Funktionsverbgefüge
```

`app/ui/src/ui/lektoratDrawer.js` (Sub-Tab *Stil & Synonyme*) lädt `stilmetrik.wasm` direkt über den gemeinsamen Loader `app/ui/src/wasmLoader.js` (`sm-plugin://stilmetrik/stilmetrik.wasm`).

### Lineare Speicher-ABI (`stilmetrik.wasm`)
* `alloc(len: u32) -> u32`
* `dealloc(ptr: u32, len: u32)`
* `analyze_style(req_ptr: u32, req_len: u32) -> u64` *(obere 32 Bit = `res_ptr`, untere 32 Bit = `res_len`)*

### Formale Property-Test-Invarianten (im `blood-lab`)
1. **Kein Absturz bei Extremtexten:** Leerer Text, reine Satzzeichen, Emoji oder reine Typst-Befehle liefern gültiges JSON ohne `NaN` oder Division durch Null.
2. **Span-Korrektheit:** Alle zurückgegebenen Heatmap-/Treffer-Spans liegen strikt innerhalb der UTF-16-Textgrenzen (`0 <= start <= end <= len`).
3. **Monotonie der Lesbarkeit:** Künstliches Verdoppeln der Satzlänge erhöht den LIX-Wert deterministisch.
4. **Filter-Treue:** Bei deaktivierten Fußnoten ändert ein langer Text innerhalb von `#footnote[...]` weder Wortzahl noch LIX oder Satzlängen-Schnitt.

---

## 7. Akzeptanzkriterien (Definition of Done)

- [ ] Die alten einfachen Füllwort-/Wiederholungs-Prüfungen aus Spec 011 (inkl. Rust-Doppelung `analyze_style` in `style_check.rs`, `commands.rs`, `lib.rs` und `tauri.js`) sind sauber entfernt und durch `stilmetrik.wasm` (via `app/ui/src/wasmLoader.js`) in `app/ui/src/ui/lektoratDrawer.js` abgelöst (keine doppelten Menüs).
- [ ] LIX, Wiener Sachtextformel (WSTF), Flesch-DE und MATTR werden deterministisch berechnet; Fußnoten und wörtliche Zitate lassen sich sauber ein- und ausblenden.
- [ ] Persönliche Lieblingsmarotten werden aus `<projekt>/stil_marotten.txt` und `<data_dir>/stil_marotten.txt` geladen und als eigene Kategorie angezeigt.
- [ ] Die Satzrhythmus-Sparkline und die zuschaltbare Papier-Heatmap (1 Kategorie aktiv) springen präzise an die richtige Textstelle.
- [ ] Die Ansicht **Buch-Vergleich (Kapitel-Röntgen)** nutzt den bestehenden Command `read_project_chapters` und listet alle Projektkapitel mit Kennzahlen und Mini-Sparklines übersichtlich nebeneinander.
- [ ] Alle vier Property-Test-Invarianten laufen grün durch.

## 8. Explizite Nicht-Ziele für Spec 032
* Keine automatischen Textänderungen oder KI-Umformulierungen (bleibt bei `text_core` / Spec 021).
* Keine dauerhafte Live-Ampel im Fokus-Modus (`F8`).
