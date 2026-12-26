# Spec 006: Fundamente, Typografie, Semantik & Glyphen-Plugin

**Status:** Bereit zur Umsetzung  
**Baut auf:** Spec 001–005 (`sm-core`, `sm-typst`, Plugin-API v3.0, CodeMirror 6)  
**Ziel:** Drei schlanke Architektur-Weichen vorab legen (finale Links/Rechts-Randaufteilung, generischer 3-Ebenen-`ResourceResolver`, zentraler Prosa-Typst-Lexer) und Autoren ablenkungsarme, präzise Werkzeuge für semantische Gliederung, klassischen Buchsatz sowie seltene und historische Unicode-Zeichen (z. B. `Ↄ` / `U+2183`) geben — strikt unter Wahrung von **Prosa-Typst** und **UTF-8-Plaintext-First**.

---

## 1. Architektur-Weichen (vorab für Spec 007–025)

### 1.1 Finale Rand-Aufteilung (Links = „Das Buch“, Rechts = „Die Werkbank“)
Um spätere Drawer-Umzüge zu sparen, wird die klare Trennung sofort eingeführt:

* **Linker Rand — „Das Buch“ (Projekt, Wissen & Ein-/Ausgabe):**
  1. **Projekt & Buch-Bauplan** (Kapitel, Titelei, Reihenfolge, Gliederung; ab Spec 010 Snapshots; ab Spec 013 `[[book]]`)
  2. **Notizkasten / Quellen** (Platzhalter-Anker für TaxoLang in Spec 014 und Quellen-Werkstatt in Spec 015)
  3. **Import & Export** (PDF-/Fremdformat-Ausgabe, Presets, Ränder, Bildunterschrift-Optionen, Korrekturfahne, Preflight, Dokument-Import)
* **Rechter Rand — „Die Werkbank“ (Arbeit am Text & Atmosphäre):**
  1. **Werkstätten** (Diagramme, Tabellen, Formeln — ab Spec 007; Bilder-Integration)
  2. **Lektorat** (Rechtschreibung, Korrekturmarkierungen, Stil & Synonyme, Mikrotypografie — Spec 011; Kommas, Anführungszeichen & Zitate — Spec 012)
  3. **Atmosphäre & Themes** (Schreibtisch, Themengalerie, Ton & Ruhe — Spec 008/009)
  4. *(Reserviert für spätere Specs: Diktat / Whisper in Spec 020 und KI / `text_core` in Spec 021)*

### 1.2 Generischer 3-Ebenen-`ResourceResolver` (`crates/sm-core/src/resolver.rs`)
Eine einzige Hilfsfunktion für sämtliche erweiterbaren Ressourcen-Kategorien (`themes`, `dicts`, `csl`, `icc`, `setzkasten`, `templates`), die in fester Reihenfolge auflöst:
1. `<projekt>/<kategorie>/<name>` (projektspezifischer Override, falls Projekt aktiv)
2. `<data_dir>/<kategorie>/<name>` (Benutzer- oder heruntergeladene Dateien; portable-sicher bei `portable.flag` → `./data/`)
3. `assets/<kategorie>/<name>` (mitgelieferte Basis-Dateien)

Inklusive striktem Path-Traversal-Schutz (keine `..`-Komponenten, kanonisierte Zielprüfung).

### 1.3 Zentraler Prosa-Typst-Lexer (`crates/sm-core/src/prosa_lexer.rs`)
Ein leichter, deterministischer Scanner, der ein `.typ`-Dokument in typisierte Spans zerlegt und **Fließtext** zuverlässig trennt von:
* Zeilen- und Blockkommentaren (`// ...`, `/* ... */`)
* Raw-/Codeblöcken (`` `...` ``, ```` ```...``` ````)
* Typst-Aufrufen und ihren String-Parametern (`#bild("...")`, `#reg("...")`, `#anker("...")`)
* Math-Blöcken (`$...$`)

Dieser eine Lexer wird anschließend von **Mikrotypografie & Hunspell (Spec 011)**, **Komma-Check & Anführungszeichen-Automat (Spec 012)**, **Zitate-/Quellen-Prüfung (Spec 015)** und dem **KI-Syntax-Schutzschild (Spec 021)** gemeinsam genutzt.

---

## 2. Prosa-Typst-Erweiterungen in `assets/templates/universal.typ` & Presets
- **Verbindliche relative Schriftgrößen-Stufen (LaTeX-Nomenklatur):**
  Definition relativer `em`-Wrapper in `universal.typ`, damit alle Größen beim Preset-Wechsel (z. B. Taschenbuch ↔ DIN A4) sauber mitskalieren:
  - `#tiny[...]` (`0.7em`), `#scriptsize[...]` (`0.78em`), `#footnotesize[...]` (`0.82em`), `#small[...]` (`0.88em`), `#large[...]` (`1.18em`), `#Large[...]` (`1.38em`), `#LARGE[...]` (`1.6em`), `#huge[...]` (`1.85em`), `#Huge[...]` (`2.1em`).
  *(Diese englische LaTeX-Nomenklatur gilt verbindlich in allen Specs, UI-Dropdowns und Spickzetteln — keine parallelen `#klein`–`#riesig`-Aliase.)*
- **Typografische Textauszeichnung:**
  - Natives Typst für `#underline[...]`, `#strike[...]` und `#smallcaps[...]` (echte OpenType-Kapitälchen).
  - Neuer Baustein `#gesperrt[...]` in `universal.typ` (`#let gesperrt(body) = text(tracking: 0.12em, body)` — wird in Spec 024 um optionalen Zwangsligatur-Schutz erweitert).
- **Halbe & ganze Leerzeilen:**
  - Nutzung von nativem Typst `#v(0.5em)` (halbe Leerzeile) und `#v(1em)` (ganze Leerzeile) — funktioniert sogar ohne Vorlage.
- **Globale Bildunterschrift-Optionen:**
  - Neue Preset-Parameter in `assets/presets/*.toml` und `sm-core`: `caption_size` (Standard: `"small"`) und `caption_italic` (Standard: `true`).
  - Umsetzung in `universal.typ` über `#show figure.caption: ...`.
  - Zwei kompakte Bedienelemente im **linken Import-&-Export-Drawer** (Größe-Dropdown `tiny`–`normal` + Kursiv-Toggle), die den Preset-Wert für den aktuellen Export überschreiben können.
- **Unicode-Fallback-Schriftkette:**
  - In `universal.typ` wird der gewählten Hauptschrift automatisch eine historische/erweiterte Fallback-Kette nachgeschaltet (z. B. `(cfg.font, "Libertinus Serif", "Noto Serif")`), damit seltene UTF-8-Glyphen wie `Ↄ` (`U+2183`) im PDF nicht als fehlende Kästchen erscheinen.

---

## 3. Schwebende Auswahl-Leiste & Live-Preview (`app/ui/src/editor/`)
- **Floating-Bubble-Toolbar (nur bei aktiver Textmarkierung):**
  - Erscheint dezent und schwebend über markiertem Text und verschwindet sofort beim Weitertippen oder `Esc` (keine dauerhafte Symbolleiste).
  - **Semantik-Buttons:** `H1` (`= `), `H2` (`== `), `H3` (`=== `), `H4` (`==== `), `¶` (Überschrift entfernen).
  - **Auszeichnung:** **`B`** (`*…*`), *`I`* (`_…_`), `U` (`#underline[…]`), `S` (`#strike[…]`), `Kap` (`#smallcaps[…]`), `Gesp` (`#gesperrt[…]`).
  - **Schriftgröße:** Kompaktes Dropdown (`tiny` bis `Huge` + `Normal` zum Entfernen des Wrappers).
- **Erweiterte CodeMirror-6-Live-Preview:**
  - Blendet bei inaktivem Cursor auch `#strike[...]`, `#smallcaps[...]`, `#gesperrt[...]` sowie `#tiny[...]`–`#Huge[...]` aus und rendert die jeweilige Optik direkt im Textfluss (`line-through`, `font-variant: small-caps`, `letter-spacing: 0.12em`, proportionale Schriftgröße).
  - Stellt `#v(0.5em)` und `#v(1em)` als hauchzarte, beschriftete Abstands-Markierung („½ Zeile“ / „1 Zeile“) mit kleinem `×`-Entfernen-Knopf dar.
- **Schnell-Einfügen für Leerzeilen:**
  - Tastenkürzel `Strg+Alt+Enter` (halbe Leerzeile `#v(0.5em)`) und `Strg+Umschalt+Enter` (ganze Leerzeile `#v(1em)`) sowie Einträge in der Befehlspalette (`Strg+P`).

---

## 4. Feste/schmale Leerzeichen & bedingte Trenner
- **Direkte Eingabe per Tastenkürzel & Befehlspalette:**
  - **Festes Leerzeichen (NBSP):** `Strg+Umschalt+Leertaste` → fügt natives Typst `~` (oder `U+00A0`, konfigurierbar; Standard: `~`) ein.
  - **Schmales festes Leerzeichen:** `Strg+Alt+Leertaste` → fügt `U+202F` ein.
  - **Bedingter Trenner (Soft Hyphen):** `Strg+-` → fügt natives Typst `-?` (oder `U+00AD`; Standard: `-?`) ein.
- **Dezente Visualisierung im Editor:**
  - CodeMirror-Dekoration zeigt diese Sonderzeichen im Textfluss hauchzart und farblich gedimmt an: festes Leerzeichen (`°`), schmales festes Leerzeichen (`·`), bedingter Trenner (`¬`).
  - Über die Befehlspalette (`Unsichtbare Typografie-Zeichen ein-/ausblenden`) jederzeit umschaltbar und in `settings.toml` gespeichert.

---

## 5. Neues Plugin: Glyphen-Picker (`assets/plugins/glyphen/`)
Eigenständiges Built-in-Plugin auf Basis von API v3.0, erreichbar über **`Strg+G`** (und Befehlspalette) als kompakter rechter Drawer oder schwebendes Such-Popup:
- **Kategorien (Tabs / Filter):**
  - *Leerzeichen & Trennung:* Festes Leerzeichen (`~` / `U+00A0`), schmales festes Leerzeichen (`U+202F`), bedingter Trenner (`-?` / `U+00AD`), geschützter Bindestrich (`‑` `U+2011`).
  - *Typografie:* `„`, `“`, `‚`, `‘`, `»`, `«`, `–`, `—`, `…`, `§`, `†`, `‡`, `¶`, `•`, `·`.
  - *Historisch & Buchsatz:* `Ↄ` (`U+2183` — umgedrehtes römisches C), `ↀ` (`U+2180`), `ↁ` (`U+2181`), `ↂ` (`U+2182`), langes `ſ` (`U+017F`), `☞` (`U+261E`), `❦` (`U+2766`), `æ`, `œ`, `Æ`, `Œ`.
  - *Pfeile, Einheiten & Brüche:* `→`, `←`, `↔`, `×`, `÷`, `±`, `‰`, `°`, `½`, `¼`, `¾`, `©`, `®`, `™`.
- **Schnellsuche:** Filtert live nach deutschem/englischem Namen **oder** Unicode-Hexcode (z. B. `2183` findet sofort `Ↄ`).
- **Klick zum Einfügen:** Fügt die gewählte Glyphe direkt an der Cursorposition über `ctx.editor.insert(...)` ein.
- **Zuletzt verwendet & eigene Favoriten:**
  - Die letzten 10 genutzten Glyphen erscheinen ganz oben.
  - Eigene Zusatz-Glyphen können als reines UTF-8-TOML in `<data_dir>/plugin_configs/glyphen.toml` gepflegt werden.

---

## Akzeptanzkriterien (Definition of Done)
- [ ] Finale Rand-Aufteilung aktiv: *Projekt* und *Import & Export* sitzen links, *Werkstätten*, *Lektorat* (noch leer/Platzhalter) und *Atmosphäre & Themes* sitzen rechts.
- [ ] `ResourceResolver` (3-Ebenen-Auflösung inkl. Traversal-Schutz) und `prosa_lexer.rs` sind mit Unit-Tests in `sm-core` vorhanden.
- [ ] Markierter Text zeigt die schwebende Auswahl-Leiste mit `H1`–`H4`, `B/I/U/S`, `Kap`, `Gesp` und LaTeX-Größen (`tiny`–`Huge`); alle Formatierungen werden in der Live-Preview sichtbar und sauber ins PDF exportiert.
- [ ] Globale Bildunterschrift-Einstellungen (Größe + Kursiv) lassen sich im linken Import-&-Export-Drawer steuern und wirken sich auf das exportierte PDF aus.
- [ ] Halbe (`#v(0.5em)`) und ganze (`#v(1em)`) Leerzeilen lassen sich per Kürzel einfügen und erscheinen im Editor als dezente Abstands-Markierung.
- [ ] Feste/schmale Leerzeichen und bedingte Trenner sind per Tastenkürzel einfügbar und werden dezent (umschaltbar) im Editor markiert.
- [ ] `Strg+G` öffnet das Glyphen-Plugin; Suche nach `2183` liefert `Ↄ`, fügt es als UTF-8 ein und Typst exportiert es dank Fallback-Schrift ohne fehlendes Kästchen ins PDF.

---

## Explizite Nicht-Ziele für Spec 006
- Interaktive Mikrotypografie zieht gebündelt in **Spec 011** (*Lektorat*) — hier kein provisorischer eigener Drawer und keine Regex-Anführungszeichen-Ersetzung (Zustandsautomat folgt in **Spec 012**).
- Werkstätten (Mermaid, Tabellen 2.0, Formeln) folgen in **Spec 007**.
- Material-Theming, Titelleiste, Schreibtisch-Deko und Mechanik 2.0 folgen in **Spec 008** und **Spec 009**.
