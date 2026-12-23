# Spec 006: Typografie, Semantik, interaktive Mikrotypografie & Glyphen-Plugin

## Ziel
Autoren erhalten ablenkungsarme, präzise Werkzeuge für semantische Gliederung und klassischen Buchsatz – ohne die Ruhe der Schreibfläche zu opfern und unter strikter Wahrung von **Prosa-Typst** und **UTF-8-Plaintext-First**. Bestehende Mikrotypografie wird von einer stillen Komplett-Ersetzung auf einen interaktiven Prüf-Drawer umgestellt, und ein neues Glyphen-Plugin macht seltene und historische Unicode-Zeichen (z. B. `Ↄ` / `U+2183`) mühelos zugänglich.

---

## 1. Prosa-Typst-Erweiterungen in `assets/templates/universal.typ` & Presets
- **Relative Schriftgrößen-Stufen (LaTeX-Nomenklatur):**
  Definition relativer `em`-Wrapper in `universal.typ`, damit alle Größen beim Preset-Wechsel (z. B. Taschenbuch ↔ DIN A4) sauber mitskalieren:
  - `#tiny[...]` (`0.7em`), `#scriptsize[...]` (`0.78em`), `#footnotesize[...]` (`0.82em`), `#small[...]` (`0.88em`), `#large[...]` (`1.18em`), `#Large[...]` (`1.38em`), `#LARGE[...]` (`1.6em`), `#huge[...]` (`1.85em`), `#Huge[...]` (`2.1em`).
- **Typografische Textauszeichnung:**
  - Natives Typst für `#underline[...]`, `#strike[...]` und `#smallcaps[...]` (echte OpenType-Kapitälchen).
  - Neuer Baustein `#gesperrt[...]` in `universal.typ` (`#let gesperrt(body) = text(tracking: 0.12em, body)`).
- **Halbe & ganze Leerzeilen:**
  - Nutzung von nativem Typst `#v(0.5em)` (halbe Leerzeile) und `#v(1em)` (ganze Leerzeile) — funktioniert sogar ohne Vorlage.
- **Globale Bildunterschrift-Optionen:**
  - Neue Preset-Parameter in `assets/presets/*.toml` und `sm-core`: `caption_size` (Standard: `"small"`) und `caption_italic` (Standard: `true`).
  - Umsetzung in `universal.typ` über `#show figure.caption: ...`.
  - Zwei kompakte Bedienelemente im rechten **Export-Drawer** (Größe-Dropdown `tiny`–`normal` + Kursiv-Toggle), die den Preset-Wert für den aktuellen Export überschreiben können.
- **Unicode-Fallback-Schriftkette:**
  - In `universal.typ` wird der gewählten Hauptschrift automatisch eine historische/erweiterte Fallback-Kette nachgeschaltet (z. B. `(cfg.font, "Libertinus Serif", "Noto Serif")`), damit seltene UTF-8-Glyphen wie `Ↄ` (`U+2183`) im PDF nicht als fehlende Kästchen erscheinen.

---

## 2. Schwebende Auswahl-Leiste & Live-Preview (`app/ui/src/editor/`)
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

## 3. Feste/schmale Leerzeichen & bedingte Trenner
- **Direkte Eingabe per Tastenkürzel & Befehlspalette:**
  - **Festes Leerzeichen (NBSP):** `Strg+Umschalt+Leertaste` → fügt natives Typst `~` (oder `U+00A0`, konfigurierbar; Standard: `~`) ein.
  - **Schmales festes Leerzeichen:** `Strg+Alt+Leertaste` → fügt `U+202F` ein.
  - **Bedingter Trenner (Soft Hyphen):** `Strg+-` → fügt natives Typst `-?` (oder `U+00AD`; Standard: `-?`) ein.
- **Dezente Visualisierung im Editor:**
  - CodeMirror-Dekoration zeigt diese Sonderzeichen im Textfluss hauchzart und farblich gedimmt an: festes Leerzeichen (`°`), schmales festes Leerzeichen (`·`), bedingter Trenner (`¬`).
  - Über die Befehlspalette (`Unsichtbare Typografie-Zeichen ein-/ausblenden`) jederzeit umschaltbar und in `settings.toml` gespeichert.

---

## 4. Interaktives Mikrotypografie-Plugin (`assets/plugins/mikrotypografie/`)
Umbau des bestehenden Plugins aus Spec 002 von einer stillen Komplett-Ersetzung auf einen **interaktiven Prüf-Drawer** (rechts, über `ctx.ui.addDrawer` und `Strg+Umschalt+M`):
- **Regel-Filter (Checkboxen oben im Drawer):**
  - *Typografische Anführungszeichen* (`"..."` → `„…“` / `‚…‘` — bewusst getrennt schaltbar, da Anführungszeichen über Zeilenumbrüche hinweg kontextabhängig sind)
  - *Schmale Leerzeichen* (`z. B.`, `u. a.`, `d. h.`, Einheiten wie `10 cm`, `50 %`)
  - *Gedankenstriche* (` - ` → ` – `)
  - *Auslassungspunkte* (`...` → `…`) und *Mehrfachleerzeichen*
- **Trefferliste mit Kontext:**
  - Scannt das aktive Dokument (Codeblöcke und rohe Typst-Parameter bleiben unangetastet).
  - Zeigt je Fund die Zeilennummer und einen kurzen Kontextausschnitt (`Vorher → Nachher`).
  - Klick auf einen Treffer springt direkt zur Fundstelle im Editor und markiert sie.
- **Kontrolliertes Anwenden:**
  - Einzel-Buttons `[Übernehmen]` und `[Ignorieren]` pro Fund.
  - Sammel-Button `[Alle sicheren anwenden]` (wendet nur unkritische Regeln wie Abkürzungen, Auslassungspunkte und Mehrfachleerzeichen an; Anführungszeichen nur, wenn explizit angehakt).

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
- [ ] Markierter Text zeigt die schwebende Auswahl-Leiste mit `H1`–`H4`, `B/I/U/S`, `Kap`, `Gesp` und LaTeX-Größen (`tiny`–`Huge`); alle Formatierungen werden in der Live-Preview sichtbar und sauber ins PDF exportiert.
- [ ] Globale Bildunterschrift-Einstellungen (Größe + Kursiv) lassen sich im Export-Drawer steuern und wirken sich auf das exportierte PDF aus.
- [ ] Halbe (`#v(0.5em)`) und ganze (`#v(1em)`) Leerzeilen lassen sich per Kürzel einfügen und erscheinen im Editor als dezente Abstands-Markierung.
- [ ] Feste/schmale Leerzeichen und bedingte Trenner sind per Tastenkürzel einfügbar und werden dezent (umschaltbar) im Editor markiert.
- [ ] Das Mikrotypografie-Plugin öffnet den interaktiven Prüf-Drawer, erlaubt gezieltes Springen, einzelnes Übernehmen/Ignorieren und überschreibt keine Anführungszeichen mehr blind.
- [ ] `Strg+G` öffnet das Glyphen-Plugin; Suche nach `2183` liefert `Ↄ`, fügt es als UTF-8 ein und Typst exportiert es dank Fallback-Schrift ohne fehlendes Kästchen ins PDF.

---

## Explizite Nicht-Ziele für Spec 006
- Noch keine interaktive Mermaid-Werkstatt (Schraffuren/Stile/CSV-Generator), kein Tabellen-Ausbau (`colspan`/`rowspan`/Verschachtelung) und keine Formel-Werkstatt — folgen in **Spec 007**.
- Noch keine Schreibtisch-Deko, 1–2-Grafiken-Eckenrahmen, Chassis-Overlay oder WebP-Sprite-Sheet-Typenhebel — folgen in **Spec 008**.