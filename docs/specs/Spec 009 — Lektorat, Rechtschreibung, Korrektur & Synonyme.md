# Spec 009: Lektorats-Tab — Rechtschreibung, Prosa-Typst-Korrektur, Synonyme & Nachschlagen

## Ziel
Schreibmaschine RS erhält einen gebündelten, 100 % offline laufenden rechten Rand-Reiter **„Lektorat“** (ohne KI-Abhängigkeiten). Er vereint native Hunspell-Rechtschreibung in Rust, transparente **Prosa-Typst-Korrekturmarkierungen** (inkl. 3-stufiger Dringlichkeits-Ampel, Karten-Blasen und Reinschrift-/Korrekturfahnen-Export), lokale **OpenThesaurus-Synonyme**, regelbasierte Stil-Helfer, **Browser-Nachschlagen** sowie den interaktiven Mikrotypografie-Prüfer aus Spec 006.

---

## 1. Einheitlicher Rand-Reiter „Lektorat“ (`app/ui/src/`)
- Registrierung eines einzelnen rechten Overlay-Drawers **„Lektorat“** mit vier klaren Sub-Tabs:
  1. **Rechtschreibung**
  2. **Korrektur**
  3. **Stil & Synonyme**
  4. **Mikrotypografie** *(integriert den interaktiven Prüfer aus Spec 006 an einem gemeinsamen Ort)*

---

## 2. Rechtschreibung (Hunspell in reinem Rust) & Wörterbücher (`crates/sm-core`, `app/src-tauri`)
- **Pure-Rust-Engine:** Einbindung von **`spellbook`** (reines Rust, keine C++-Abhängigkeiten unter Windows/MSVC) für `.dic`- und `.aff`-Wörterbücher im Hintergrund-Thread.
- **Lizenzsaubere 2-Ebenen-Suche:**
  - `assets/dicts/` und `<data_dir>/dicts/` (z. B. `de_DE.dic`/`.aff`, `en_GB`). Fehlt ein Wörterbuch, zeigt der Tab einen freundlichen Hinweis mit dem Zielordner.
- **Zwei eigene Klartext-Wortlisten (UTF-8, 1 Wort pro Zeile):**
  - **Projektwörterbuch:** `<projekt>/woerterbuch.txt` (reist mit dem Projekt mit — Figuren, Orte, Fachbegriffe).
  - **Persönliches Wörterbuch:** `<data_dir>/woerterbuch.txt` (gilt projektübergreifend).
- **Editor & Bedienung:**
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
  - Schalter im Export-Drawer (über `sys.inputs` an `universal.typ`):
    - **Reinschrift (Standard):** `#del` und `#notiz` sind unsichtbar; `#ins` und `#mark` werden als normaler Fließtext gedruckt.
    - **Korrekturfahne:** `#ins` grün unterstrichen, `#del` rot durchgestrichen, `#mark` farbig hinterlegt, `#notiz` als farbig umrandete Box (optional mit dezentem Wasserzeichen „KORREKTURFAHNE“).

---

## 4. Stil & Synonyme (100 % offline, ohne KI)
- **OpenThesaurus (`openthesaurus.txt`):**
  - 2-Ebenen-Suche in `assets/dicts/` und `<data_dir>/dicts/`.
  - Rust-Command `lookup_synonyms(word)` baut beim ersten Aufruf einen schnellen In-Memory-Index (< 1 ms pro Abfrage).
  - **Rechtsklick auf ein Wort:** Untermenü *„Synonyme“* ersetzt das Wort per Klick unter Beibehaltung der Groß-/Kleinschreibung.
  - **Sub-Tab „Stil & Synonyme“:** Zeigt alle Bedeutungsgruppen sauber getrennt mit Klick zum Ersetzen.
- **Regelbasierte Stil-Helfer:**
  - **Füllwort-Prüfung:** Konfigurierbare Klartext-Liste `fuellwoerter.txt` (Built-in + Benutzer-Override) mit dezentem Hervorheben und Trefferliste.
  - **Wortwiederholungen:** Erkennt doppelte Inhaltswörter (Stoppwörter ignoriert) innerhalb eines einstellbaren Wortabstands (z. B. 25 Wörter).
  - **80/20-Lesbarkeitshinweise:** Markiert auf Wunsch sehr lange Schachtelsätze (Schwellwert einstellbar, z. B. > 35 Wörter) und identische direkte Satzanfänge.

---

## 5. Nachschlagen im Browser (`tauri-plugin-opener`)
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
- [ ] `spellbook` prüft mit lokal abgelegten Hunspell-Wörterbüchern sowie Projekt- und Benutzerwörterbuch (`woerterbuch.txt`) ohne spürbare Tippverzögerung.
- [ ] `#ins`, `#del`, `#sub`, `#mark` und `#notiz` (inkl. 3-stufiger Dringlichkeit `hoch`/`mittel`/`info`) lassen sich per Button einfügen, im Tab filtern/annehmen/ablehnen und sauber als **Reinschrift** oder **Korrekturfahne** exportieren.
- [ ] Eine `#notiz(...)` direkt über einem Bild, einer Tabelle oder einem Diagramm erscheint als farbige Post-it-Blase an der jeweiligen Karte.
- [ ] OpenThesaurus liefert offline Synonyme per Rechtsklick und im Sub-Tab; Füllwörter und Wortwiederholungen werden ohne KI erkannt.
- [ ] Rechtsklick → *„Nachschlagen…“* öffnet das gewählte Wort in Duden/DWDS/Wiktionary/Wikipedia im Standardbrowser und liest eigene Quellen aus `settings.toml`.

---

## Explizite Nicht-Ziele für Spec 009
- Keine KI-Textanalyse / kein `text_core`.
- Kein automatischer „Änderungen verfolgen“-Tippmodus (Track Changes auf jedem Tastendruck).