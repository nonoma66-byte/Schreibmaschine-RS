# Spec 011: Lektorat Basis — Rechtschreibung, Korrektur, Synonyme & Mikrotypografie

**Status:** Bereit zur Umsetzung  
**Baut auf:** Spec 006 (`prosa_lexer.rs`, `ResourceResolver`), Spec 007 (Karten-Kopfzeilen), Spec 010 (Ressourcen-Downloader)  
**Ziel:** Ein gebündelter, 100 % offline laufender rechter Rand-Reiter **„Lektorat“** (ohne KI-Abhängigkeiten). Er vereint native Hunspell-Rechtschreibung in Rust (inkl. zentralem `ProjectVocabulary`-Dienst), transparente **Prosa-Typst-Korrekturmarkierungen** (inkl. 3-stufiger Dringlichkeits-Ampel, Karten-Blasen und Reinschrift-/Korrekturfahnen-Export), lokale **OpenThesaurus-Synonyme**, regelbasierte Stil-Helfer, **Browser-Nachschlagen** sowie die interaktive **Mikrotypografie-Prüfung** auf Basis von `prosa_lexer.rs`.

---

## 1. Einheitlicher Rand-Reiter „Lektorat“ (`app/ui/src/`)
- Registrierung eines einzelnen rechten Overlay-Drawers **„Lektorat“** mit vier klaren Sub-Tabs (in Spec 012 ergänzt um *Zitate & Belege*):
  1. **Rechtschreibung**
  2. **Korrektur**
  3. **Stil & Synonyme**
  4. **Mikrotypografie**

---

## 2. Rechtschreibung (Hunspell in reinem Rust) & `ProjectVocabulary`
- **Pure-Rust-Engine:** Einbindung von **`spellbook`** (reines Rust, keine C++-Abhängigkeiten unter Windows/MSVC) für `.dic`- und `.aff`-Wörterbücher im Hintergrund-Thread.
- **Lizenzsaubere Auflösung via `ResourceResolver` (Spec 006) & Downloader (Spec 010):**
  - Sucht in `assets/dicts/` und `<data_dir>/dicts/` (z. B. `de_DE.dic`/`.aff`, `en_GB`).
  - Fehlt ein Wörterbuch, bietet der Tab direkt einen Button in den Ressourcen-Manager (Spec 010) sowie den Zielordner.
- **Zentraler `ProjectVocabulary`-Dienst (`crates/sm-core/src/vocabulary.rs`):**
  - Bündelt einmalig alle projektspezifischen und persönlichen Fach-/Eigennamen als gemeinsame Ausnahmeliste und Vorschlagsquelle (später in Spec 014 um TaxoLang-Titel & `~`-Synonyme erweitert; mitgenutzt von **Ghostwriter Spec 022** und **Whisper-Kontext-Prompt Spec 020**):
    1. **Projektwörterbuch:** `<projekt>/woerterbuch.txt` (UTF-8, 1 Wort pro Zeile; reist mit dem Projekt mit).
    2. **Persönliches Wörterbuch:** `<data_dir>/woerterbuch.txt` (projektübergreifend).
- **Editor & Bedienung:**
  - Nutzt `prosa_lexer.rs` (Spec 006), um Typst-Befehle, Parameter, Kommentare und Codeblöcke strikt zu überspringen.
  - Dezente rote Wellenlinie im Editor (umschaltbar, im Fokus-Modus `F8` automatisch ausgeblendet).
  - Rechtsklick auf ein markiertes Wort bietet Korrekturvorschläge sowie `+ Projektwörterbuch` / `+ Persönliches Wörterbuch`.
  - Trefferliste im Sub-Tab **Rechtschreibung** mit Sprung zur Stelle und `[Ersetzen]`, `[+ Projekt]`, `[+ Global]`.

---

## 3. Prosa-Typst-Korrektur, Dringlichkeits-Ampel & Karten-Blasen
Alle Lektorats-Markierungen sind valides **Prosa-Typst** in `assets/templates/universal.typ` (kein automatisches Abfangen einzelner Tastendrücke, sondern gezielte Buttons & Tastenkürzel):

- **Bausteine:**
  - **`#ins[neu]`** (*Einfügen*): Bei freiem Cursor wird `#ins[]` eingefügt und der Cursor direkt zwischen die Klammern gesetzt; bei markiertem Text wird die Auswahl umschlossen.
  - **`#del[alt]`** (*Streichen*) und **`#sub[alt][neu]`** (*Ersetzen*): Umschließen markierten Text (bei `#sub` springt der Cursor ins zweite Klammerpaar).
  - **`#mark[Text]`** (*Textmarker*) und **`#notiz[Hinweis]`** (*Haftnotiz / Blase*).
- **Optionale Attribute (kurz im Alltag, mächtig bei Bedarf):**
  - **Staffelmarkierung (`prio`):** `"hoch"` (**Rot** — Blocker), Standard ohne Attribut = `"mittel"` (**Gelb/Amber** — prüfen), `"info"` (**Blau** — Idee/Hinweis).
  - **Begründung & Status:** Optional `notiz: "..."` an `#del`, `#sub`, `#mark` sowie `erledigt: true` und `autor: "..."`.
  - Beispiel: `#mark(prio: "hoch", notiz: "Jahreszahl prüfen")[1842]`
- **Die „Blase“ im Fließtext & an Karten:**
  - Im Fließtext erscheint `#notiz(...)` als dezentes, farbiges `💬`-Symbol; Klick oder Hover öffnet eine schwebende **CSS-Sprechblase** mit Textfeld, 3-Farben-Umschalter und `[Erledigt]`-Knopf.
  - Steht `#notiz(...)` direkt über einer `#bild`-, `#tabelle`/`#csv-tabelle`- oder ` ```mermaid `-Karte, heftet CodeMirror sie als **farbige Post-it-Blase an die obere Ecke der Karte** (z. B. *„Bild austauschen…“*). Jede Karte erhält in ihrer Kopfzeile einen kleinen `💬`-Button zum Anheften.
- **Lektorats-Liste im Sub-Tab „Korrektur“:**
  - Farb-Filter oben (`🔴 Hoch` | `🟡 Mittel` | `🔵 Info`) + Ausblenden erledigter Einträge.
  - Chronologische Liste aller Markierungen mit Sprung zur Stelle und `[Annehmen]`, `[Ablehnen]` (einzeln oder gesamt) sowie `[Erledigt]`.
- **Export-Schalter (Reinschrift vs. Korrekturfahne):**
  - Schalter im **linken Import-&-Export-Drawer** (über `sys.inputs` an `universal.typ`):
    - **Reinschrift (Standard):** `#del` und `#notiz` sind unsichtbar; `#ins` und `#mark` werden als normaler Fließtext gedruckt.
    - **Korrekturfahne:** `#ins` grün unterstrichen, `#del` rot durchgestrichen, `#mark` farbig hinterlegt, `#notiz` als farbig umrandete Box (optional mit dezentem Wasserzeichen „KORREKTURFAHNE“).

---

## 4. Stil & Synonyme (100 % offline, ohne KI)
- **OpenThesaurus (`openthesaurus.txt`):**
  - Auflösung über `ResourceResolver` (`assets/dicts/` und `<data_dir>/dicts/`).
  - Rust-Command `lookup_synonyms(word)` baut beim ersten Aufruf einen schnellen In-Memory-Index (< 1 ms pro Abfrage).
  - **Rechtsklick auf ein Wort:** Untermenü *„Synonyme“* ersetzt das Wort per Klick unter Beibehaltung der Groß-/Kleinschreibung.
  - **Sub-Tab „Stil & Synonyme“:** Zeigt alle Bedeutungsgruppen sauber getrennt mit Klick zum Ersetzen.
- **Regelbasierte Stil-Helfer:**
  - **Füllwort-Prüfung:** Konfigurierbare Klartext-Liste `fuellwoerter.txt` (Built-in + Benutzer-Override) mit dezentem Hervorheben und Trefferliste.
  - **Wortwiederholungen:** Erkennt doppelte Inhaltswörter (Stoppwörter ignoriert) innerhalb eines einstellbaren Wortabstands (z. B. 25 Wörter).
  - **80/20-Lesbarkeitshinweise:** Markiert auf Wunsch sehr lange Schachtelsätze (Schwellwert einstellbar, z. B. > 35 Wörter) und identische direkte Satzanfänge.

---

## 5. Interaktive Mikrotypografie (Umbau `assets/plugins/mikrotypografie/`)
Umbau des bestehenden Plugins aus Spec 002 von einer stillen Komplett-Ersetzung auf den Sub-Tab **„Mikrotypografie“** im Lektorats-Drawer (auch direkt erreichbar per `Strg+Umschalt+M`):
- **Regel-Filter (Checkboxen oben im Tab):**
  - *Schmale Leerzeichen* (`z. B.`, `u. a.`, `d. h.`, Einheiten wie `10 cm`, `50 %`)
  - *Gedankenstriche* (` - ` → ` – `)
  - *Auslassungspunkte* (`...` → `…`) und *Mehrfachleerzeichen*
  - *(Bewusst **nicht** hier als Regex: typografische Anführungszeichen — diese übernimmt der echte, mehrzeilenfeste Zustandsautomat in **Spec 012**.)*
- **Trefferliste mit Kontext:**
  - Scannt ausschließlich Fließtext-Spans aus `prosa_lexer.rs` (Codeblöcke und Typst-Parameter bleiben unangetastet).
  - Zeigt je Fund die Zeilennummer und einen kurzen Kontextausschnitt (`Vorher → Nachher`).
  - Klick auf einen Treffer springt direkt zur Fundstelle im Editor und markiert sie.
- **Kontrolliertes Anwenden:**
  - Einzel-Buttons `[Übernehmen]` und `[Ignorieren]` pro Fund.
  - Sammel-Button `[Alle sicheren anwenden]` (als einzelner `Strg+Z`-Schritt).

---

## 6. Nachschlagen im Browser (`tauri-plugin-opener`)
- **Rechtsklick-Untermenü „Nachschlagen…“** auf dem markierten Wort (oder Wort unter dem Cursor) öffnet den externen System-Browser (Schreibmaschine RS selbst bleibt 100 % offline).
- **Vorkonfiguriert & in `settings.toml` frei erweiterbar:**
  ```toml
  [[lektorat.lookup]]
  name = "Duden"
  url = "https://www.duden.de/suchen/dudenonline/{wort}"

  [[lektorat.lookup]]
  name = "DWDS"
  url = "https://www.dwds.de/wb/{wort}"

  [[lektorat.lookup]]
  name = "Wiktionary"
  url = "https://de.wiktionary.org/wiki/{wort}"

  [[lektorat.lookup]]
  name = "Wikipedia"
  url = "https://de.wikipedia.org/wiki/Spezial:Suche?search={wort}"
  ```

---

## Akzeptanzkriterien (Definition of Done)
- [ ] Alle vier Lektorats-Bereiche (*Rechtschreibung*, *Korrektur*, *Stil & Synonyme*, *Mikrotypografie*) sind unter dem einzigen rechten Rand-Reiter **„Lektorat“** gebündelt.
- [ ] `spellbook` prüft über `prosa_lexer.rs` mit lokal abgelegten/heruntergeladenen Hunspell-Wörterbüchern sowie `ProjectVocabulary` (`woerterbuch.txt`) ohne spürbare Tippverzögerung.
- [ ] `#ins`, `#del`, `#sub`, `#mark` und `#notiz` (inkl. 3-stufiger Dringlichkeit `hoch`/`mittel`/`info`) lassen sich per Button einfügen, im Tab filtern/annehmen/ablehnen und über den linken Import-&-Export-Drawer sauber als **Reinschrift** oder **Korrekturfahne** exportieren.
- [ ] Eine `#notiz(...)` direkt über einem Bild, einer Tabelle oder einem Diagramm erscheint als farbige Post-it-Blase an der jeweiligen Karte.
- [ ] OpenThesaurus liefert offline Synonyme per Rechtsklick und im Sub-Tab; Füllwörter und Wortwiederholungen werden ohne KI erkannt.
- [ ] Der Sub-Tab *Mikrotypografie* erlaubt gezieltes Springen, einzelnes Übernehmen/Ignorieren und überschreibt keine Anführungszeichen blind.
- [ ] Rechtsklick → *„Nachschlagen…“* öffnet das gewählte Wort in Duden/DWDS/Wiktionary/Wikipedia im Standardbrowser und liest eigene Quellen aus `settings.toml`.

---

## Explizite Nicht-Ziele für Spec 011
- Anführungszeichen-Zustandsautomat, 80/20-Kommavorschläge und Zitate-Prüfer folgen in **Spec 012**.
- Keine KI-Textanalyse / kein `text_core` (folgt in **Spec 021**).
- Kein automatischer „Änderungen verfolgen“-Tippmodus (Track Changes auf jedem Tastendruck).
