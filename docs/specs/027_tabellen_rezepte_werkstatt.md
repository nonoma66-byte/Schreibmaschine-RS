# Spec 027 (Post-v1.0): Tabellen-Werkstatt 3.0 & Flexible Rezept-Werkstatt

**Status:** Abgeschlossen  
**Baut auf:** Spec 003 (Interaktive Karten), Spec 007 (Werkstätten), Spec 016 (Layout / `#zweispaltig`), Spec 019 (Cooklang & Zutaten-Register), Spec 022 (Tabellen-/Kochbuch-Feinschliff)  
**Ziel:** Einheitliche, publikationsweit konsistente Tabellen und Rezepte über eine saubere **Projekt-Standard + Einzel-Override**-Kaskade (und völlig freie Wahl auf Einzelseiten/Briefen). Die Tabellen-Werkstatt erreicht vollständige Parität zu **SchreibmaschinePY** — nativ in Rust und durchgehend als ruhiges Prosa-Typst (`#tabelle(...)`). Die Rezept-Werkstatt wird um einen flexiblen Einfüge- & Gestaltungsdialog erweitert, der neben verknüpften `#rezept(...)`-Blöcken auch frei bearbeitbaren Prosa-Typst-Text (inkl. leerer Vorlage, Mehrspalten-/Randspalten-Satz, freier Bildplatzierung außerhalb des Dialogs und voller `zutaten_register`-Integration) unterstützt.

---

## 1. Einheitliche Projekt-Standards & Vererbungs-Kaskade

Gerade bei größeren Publikationen (Bücher, Sachbücher, Kochbücher, Jahresberichte) müssen Tabellen und Rezepte einheitlich aussehen, ohne denselben Stil an jeder Stelle neu einzustellen. Gleichzeitig bleiben Einzelseiten, Briefe und gezielte Ausnahmen völlig flexibel.

### 1.1 Drei-Ebenen-Kaskade (Plaintext-First)
1. **Preset-Default** (`assets/presets/*.toml`, z. B. `[tables]` und `[recipes]` in `kochbuch.toml` oder Buch-Presets)
2. **Projekt-Standard** (`projekt.toml` unter `[layout.overrides]`, bequem editierbar in den Projekteinstellungen)
3. **Einzel-Override** direkt am jeweiligen Baustein (`#tabelle(...)`, `#csv-tabelle(...)`, `#rezept(...)`, `#rezept-spalten(...)`) — nicht gesetzte Parameter stehen auf `auto` und erben den Projekt-Standard.

Auf **Einzelseiten und Briefen ohne Projekt** sind sämtliche Optionen direkt im Dialog frei wählbar; es werden nur die explizit gewählten Parameter in den Baustein geschrieben.

### 1.2 Konfigurationsschlüssel (`[tables]` / `[recipes]` & `projekt.toml`)

**Tabellen** (Preset `[tables]` / `projekt.toml` `[layout.overrides]`, Verdrahtung über `EffectiveExportConfig` → `sys.inputs.config`):

| Schlüssel | Wertebereich | Standard | Bedeutung |
| :--- | :--- | :--- | :--- |
| `table_border` | `"booktabs"` \| `"horizontal"` \| `"gitter"` \| `"aussen"` \| `"minimal"` \| `"none"` | `"booktabs"` | Rahmenart |
| `table_zebra` | `"none"` \| `"rows"` \| `"cols"` | `"none"` | Zebra-Streifen (aus, Zeilen, Spalten) |
| `table_header_bg` | `"none"` \| `"#RRGGBB"` | `"#EAE6DC"` | Hintergrundfarbe Kopfzeilen |
| `table_zebra_bg` | `"none"` \| `"#RRGGBB"` | `"#F5F3EE"` | Hintergrundfarbe Zebra-Streifen |
| `table_density` | `"compact"` \| `"normal"` \| `"airy"` | `"normal"` | Zellen-Innenabstand (Dichte) |
| `table_stroke_width` | `""` \| z. B. `"0.5pt"` | `""` | Globale Basis-Strichstärke (leer = Stil-Default) |
| `table_caption_pos` | `"top"` \| `"bottom"` | `"top"` | Position der Tabellenbeschriftung |
| `table_full_width` | `bool` | `true` | Volle Textbreite (`1fr`) vs. Inhaltsbreite (`auto`) |
| `table_footer_hl` | `bool` | `false` | Letzte Zeile als Summen-/Fußzeile fett & getönt |

**Rezepte** (Preset `[recipes]` / `projekt.toml` `[layout.overrides]`):
- Die bereits in `crates/sm-core/src/project.rs` angelegten Felder `rezept_layout`, `rezept_spalte`, `rezept_akzent`, `rezept_sw`, `rezept_bild_pos`, `rezept_zeiten`, `rezept_geschirr`, `rezept_tags`, `rezept_hervorhebung` werden vollständig über `EffectiveExportConfig` bis nach `universal.typ` verdrahtet.
- Neu hinzu kommt `rezept_text_stil` (`"einspaltig"` \| `"zweispaltig"` \| `"randspalte-links"` \| `"randspalte-rechts"`) als Standard für den bearbeitbaren Prosa-Text-Modus.

**Beispiel (`projekt.toml`):**
```toml
[layout.overrides]
table_border = "booktabs"
table_zebra = "rows"
table_header_bg = "#EAE6DC"
table_zebra_bg = "#F5F3EE"
table_density = "normal"
table_caption_pos = "top"
table_full_width = true
table_footer_hl = false

rezept_layout = "randspalte-links"
rezept_text_stil = "randspalte-links"
rezept_spalte = "34%"
rezept_akzent = "#b54708"
rezept_sw = false
rezept_zeiten = true
rezept_geschirr = true
rezept_tags = true
rezept_hervorhebung = true
```

---

## 2. Tabellen-Werkstatt 3.0 (SchreibmaschinePY-Parität in Rust & Prosa-Typst)

### 2.1 Einheitliche Prosa-Typst-Syntax (`#tabelle(...)`)
Im Manuskript gibt es **kein** rohes Typst-Gefrickel (`#with-table-style(...)`, `#figure(kind: table, table(...))` oder verschachtelte `stroke:`-Funktionen). Alle Tabellen nutzen einheitlich den sprechenden Baustein **`#tabelle(...)`** (abwärtskompatibel zu bestehenden `#table(...)`- und `#tabelle(...)`-Aufrufen inkl. altem `zebra: true` → `"rows"`).

**Parameter** (alle Stil-Parameter stehen standardmäßig auf `auto` und werden nur bei explizitem Override serialisiert):
- **Struktur:** `columns`, `kopfzeilen` (`0`–`4`, Standard `1`, erzeugt automatisch wiederholbares `table.header(...)`), `fusszeile` (`bool`), `breiten` (z. B. `(2.2cm, 1fr, auto)`), `ausrichtung` (Array je Spalte oder Kurzform wie `"lcr"`), `titel: [...]`.
- **Stil-Overrides:** `stil`, `zebra`, `kopf_farbe`, `zebra_farbe`, `dichte`, `strichstaerke`, `titel_pos`, `volle_breite`, `fuss_hervorheben`.
- **Zellen-Funktionen:** `table.cell(colspan: ..., rowspan: ...)[...]`, Zeilenumbrüche in Zellen (`\` → `\ `), sowie weiterhin unterstützte **verschachtelte Untertabellen** (`#tabelle(...)` in einer Zelle).
- **Typst-Kopfzeilen-Schutz:** Ein `rowspan` darf in Typst niemals über die Grenze zwischen `table.header(...)` und Datenzeilen hinausragen. Wie in SchreibmaschinePY (`sanitize_spans_for_header` / `infer_safe_header_rows`) wird diese Grenze beim Verbinden und Ändern von `kopfzeilen` aktiv überwacht, sicher angepasst und mit einem ruhigen Hinweis erklärt.

```typst
#tabelle(
  columns: 3,
  kopfzeilen: 2,
  breiten: (2.2cm, 1fr, auto),
  ausrichtung: "lcr",
  titel: [Entwicklung der Betriebsarten],
  table.cell(colspan: 2)[*Bereich*], table.cell(rowspan: 2)[*Anteil*],
  [*Typ*], [*Einheit*],
  [Dampf], [Lok], [12 %],
  [Diesel], [Triebwagen], [88 %],
)
```

*Für Einzel-Ausnahmen ergänzt man z. B. einfach `stil: "gitter", dichte: "compact", kopf_farbe: "#E8EEF5"`.*

### 2.2 Satz-Engine in `assets/templates/universal.typ`
`#tabelle(...)` und `#csv-tabelle(...)` werden nach dem Vorbild von `assets/templates/table_style.typ` aus SchreibmaschinePY ausgebaut:
- **Saubere Booktabs- & Horizontal-Regeln:** Echte `table.hline(y: 0, ...)`, Trennlinie direkt nach `table.header(...)` und echte Schlusslinie per `table.hline(...)` statt `block(stroke: (bottom: ...))`. Dadurch brechen mehrseitige Tabellen inkl. wiederholtem Kopf sauber um.
- **Automatische Auszeichnung:** Fett für alle Zeilen `0..kopfzeilen` sowie optional für die letzte Zeile (`fusszeile` / `table_footer_hl`).
- **Beschriftungsposition:** `figure(kind: table, caption: ...)` respektiert `titel_pos` (`top` | `bottom`).
- **Dichte, Strichstärke & Breite:** `compact` / `normal` / `airy`-Insets, proportional skalierbare Linienstärken über `strichstaerke`, Zeilen- und Spalten-Zebra sowie Wechsel zwischen voller Textbreite (`1fr`) und Inhaltsbreite (`auto`).
- **Übersichtliche Vererbung:** Nicht gesetzte Stil-Parameter (`auto`) lesen die aktiven Dokument-Defaults aus `sys.inputs.config` (Projekt-Standard / Preset).

### 2.3 Rust-Tabellenkern & Office-/HTML-Import (`crates/sm-core/src/tables.rs`)
Ohne eine einzige neue externe Cargo-Abhängigkeit (nutzt die bereits in `crates/sm-core/Cargo.toml` vorhandenen Crates `zip`, `quick-xml` und `regex`):
- **`.docx`-Import (`extract_docx_tables`):** Parst `word/document.xml` inkl. `w:tbl`, `w:gridSpan`, `w:vMerge`, `w:tblHeader`, `w:jc` (Ausrichtung), `w:rPr` (fett/kursiv), `w:br` und Mehrabsatz-Zellumbrüchen.
- **`.odt`-Import (`extract_odt_tables`):** Parst `content.xml` inkl. `table:table`, `table:table-header-rows`, `table:number-columns-spanned`, `table:number-rows-spanned`, `table:covered-table-cell` und Schutz vor aufgeblähten leeren `number-columns-repeated`-Füllzellen am Zeilenende.
- **HTML-Zwischenablage-Import (Frontend `DOMParser` + CSV/TSV-Fallback):** Liest `text/html` über `navigator.clipboard.read()` sowie beim direkten Einfügen (`paste`-Event / `Strg+V`) aus Word, LibreOffice Writer/Calc, Excel und Browsern — übernimmt `colspan`/`rowspan`, `<thead>`/`<tfoot>`, Ausrichtung, `<caption>`, `*fett*`/`_kursiv_` sowie `<br>`/`<p>`-Zellumbrüche.
- **Defensives Typst-Escaping (roundtrip-sicher):** Bewahrt gepaarte `*fett*`- und `_kursiv_`-Auszeichnungen, escaped zuverlässig ungepaarte `*`, `_`, Kommentare (`//`, `/*`), Typst-Sonderzeichen (`#`, `$`, `@`, `<`, `>`, `[`, `]`, `` ` ``) sowie Zeilenanfangs-Syntax (`- `, `+ `, `= `) und entschlüsselt alles beim erneuten Öffnen im Editor sauber zurück.
- **Tauri-Command:** `extract_office_tables(path)` liefert alle gefundenen Tabellen inkl. Vorschau-Metadaten (bei mehreren Tabellen zeigt das Modal eine kompakte Auswahl-Liste).

### 2.4 Verbesserter Tabellen-Dialog (`app/ui/src/ui/tableModal.js`) & Editor-Karte (`interactiveCards.js`)
- **Obere Steuerleiste:** Spinboxen für Zeilen (`1–200`) und Spalten (`1–30`), `+ Zeile`-Menü (darüber / darunter / am Ende), `− Zeile`, `+ Spalte`-Menü (links / rechts / am Ende), `− Spalte`, *Zwischenablage* (HTML + CSV/TSV) sowie *Aus .docx/.odt…*.
- **Aktive Spaltenleiste:** `Spalte N:` mit Ausrichtungs-Schaltern (`Std` / `←` / `↔` / `→`), direktem Breitenfeld (`auto / 2.2cm`), *Zellen verbinden* und *Verbindung lösen*. Spaltenköpfe zeigen Ausrichtungssymbol und Breite (z. B. `A → [2.2cm]`), Zeilenköpfe zeigen `Kopf` / `Kopf 1..n` / `Fuß` oder Zeilennummer.
- **Bearbeitungs-Komfort:**
  - `Tab` in der letzten Zelle hängt automatisch eine neue Zeile an; `Strg+Enter` hängt jederzeit eine Zeile an.
  - `\` in einer Zelle erzeugt einen echten Zeilenumbruch im Satz.
  - **Rechtsklick** öffnet ein echtes Kontextmenü (Zeile/Spalte einfügen/entfernen, verbinden/trennen, **Untertabelle bearbeiten/entfernen**), sodass die bestehenden RS-Untertabellen erhalten bleiben, ohne den Rechtsklick zu blockieren.
- **Optionen & Vorschau:** Kopfzeilen-Spinbox (`0–4`), Fuß-/Summenzeilen-Checkbox, Beschriftungsfeld (`titel`), einklappbares Panel *▸ Tabellenstil…* (zeigt `(angepasst)` bei Abweichungen vom Projekt-Standard + `↺` Zurücksetzen auf Projekt-Standard) sowie einklappbare Live-Vorschau des erzeugten `#tabelle(...)`-Quelltexts.

---

## 3. Flexible Rezept-Werkstatt 2.0

### 3.1 Drei gleichwertige Arbeitsweisen in einer Werkstatt
Da Autoren sehr unterschiedliche Anforderungen an Rezepte haben (mal strukturiertes Daten-Rezept, mal frei gesetzter Kochbuch-Text), unterstützt die Rezept-Werkstatt drei Wege:
1. **Verknüpfter Rezeptblock (`#rezept("rezepte/…cook", …)`):** Bleibt an die `.cook`-Quelldatei gekoppelt, übernimmt die Projekt-Standards und erlaubt gezielte Einzel-Overrides.
2. **Aus `.cook` als bearbeitbarer Prosa-Text einfügen:** Erweitert und skaliert eine bestehende `.cook`-Datei (inkl. gewünschter Portionszahl) über `sm-cooklang` in sauberes, frei bearbeitbares Prosa-Typst im Manuskript.
3. **Leere bearbeitbare Rezept-Vorlage:** Fügt ein aufgeräumtes Prosa-Typst-Grundgerüst (Überschrift, Meta-Zeile, Zutaten, Zubereitung) direkt am Cursor ein — ganz ohne `.cook`-Datei.

### 3.2 Zentraler Rezept-Einfüge- & Gestaltungsdialog (`app/ui/src/ui/recipeInsertModal.js`)
Analog zum Tabellen-Dialog (geöffnet aus dem *Rezepte*-Tab der Werkstätten, über *„Ins Dokument einfügen…“* im `.cook`-Editor oder per Befehlspalette):
- **Quelle:** Projekt-`.cook`, lose `.cook`-Datei oder *Leere bearbeitbare Vorlage*.
- **Einfüge-Modus:** *Verknüpfter Block (`#rezept`)* vs. *Bearbeitbarer Prosa-Text*.
- **Portions-Regler:** Live-Skalierung via `sm-cooklang` bei `.cook`-Quellen.
- **Layout-Wahl** (Standard: *Projekt-Standard*, optionaler Einzel-Override):
  - *Einspaltig (klassisch)*
  - *Zweispaltig (50:50)* (`#zweispaltig[...]`)
  - *Randspalte links* (Zutaten links, Zubereitung rechts)
  - *Randspalte rechts* (Zubereitung links, Zutaten rechts)
  - *Kompakt-Karte* (nur für `#rezept(...)`)
- **Aufklappbares Panel *▸ Rezept-Stil…*:** Spaltenbreite, Farbakzent, Druck-S/W sowie Ein-/Ausblenden von Zeiten, Kochgeschirr, Tags und Inline-Hervorhebungen — mit `(angepasst)`-Hinweis und `↺` Zurücksetzen auf Projekt-Standard.
- **Register-Option:** Checkbox *„Zutaten fürs Register markieren (`#zutat[...]`)“* (im Prosa-Text-Modus standardmäßig aktiv).
- **Bewusst kein Bild-Schalter / Bild-Wähler im Dialog:** Bilder (einzeln im Text, ganzseitig via `#vollbild`, Galerien als `#bildreihe` oder auch mehrere pro Rezept) fügt der Autor frei über die Bild-Werkstatt direkt in den Prosa-Text ein. Bestehende `bild`-/`bild_pos`-Parameter auf `#rezept(...)` bleiben aus Kompatibilitätsgründen in `universal.typ` erhalten.
- **Live-Vorschau:** Zeigt den exakt erzeugten Prosa-Typst- bzw. `#rezept(...)`-Code vor dem Einfügen an.

### 3.3 Bearbeitbarer Randspalten-Baustein (`#rezept-spalten`) in `universal.typ`
- Einspaltige Rezepte und 50:50-Satz nutzen die bestehenden Prosa-Typst-Mittel (`== Titel`, `#zweispaltig[...]`, `#spaltenumbruch`).
- Für asymmetrische, dennoch frei bearbeitbare Rezept-Texte ergänzt `universal.typ` den schlanken Baustein:
  ```typst
  #rezept-spalten(seite: auto, breite: auto, akzent: auto, sw: auto)[...Zutaten...][...Zubereitung...]
  ```
- Nicht gesetzte Parameter erben `rezept_layout`, `rezept_spalte`, `rezept_akzent` und `rezept_sw` aus dem Projekt-Standard.
- Im **PDF** rendert ein ruhiges 2-Spalten-Raster mit dezenter Akzentlinie; im **HTML/EPUB-Export** (`target() == "html"`) fällt es automatisch auf gestapelte Blöcke zurück.
- In CodeMirror 6 bleiben beide `[...]`-Inhalte direkt als normaler Text bearbeitbar (analog zum `#umfluss(...)`-Editorverhalten).

**Beispiel (erzeugter bearbeitbarer Prosa-Text):**
```typst
== Kartoffelsuppe

_4 Portionen · Vorbereitung: 15 Min. · Kochzeit: 25 Min._

#rezept-spalten[
*Zutaten*

- 800 g #zutat[Kartoffeln]
- 1 Stk. #zutat[Lauch]
- 1 l #zutat[Gemüsebrühe]
- 200 ml #zutat[Sahne]

*Kochgeschirr:* Großer Topf, Pürierstab
][
*Zubereitung*

1. Kartoffeln schälen, würfeln und mit dem geschnittenen Lauch in einem großen Topf kurz anschwitzen.
2. Mit Gemüsebrühe ablöschen und etwa 20 Minuten weich kochen.
3. Fein pürieren, Sahne unterrühren und abschmecken.
]
```

### 3.4 Automatisches Zutaten-Register (`zutaten_register`) auch für Text-Rezepte (`#zutat[...]`)
- `universal.typ` ergänzt das schlanke Inline-Makro:
  ```typst
  #zutat(name: auto, rezept: auto)[Anzeigetext]
  ```
- Es gibt den Anzeigetext als sauberen Fließtext aus (optional dezent hervorgehoben gemäß Projekt-Standard `rezept_hervorhebung`) und platziert unsichtbar `[#metadata((zutat: ..., rezept: ...)) <sm-zutat>]` — exakt dasselbe Label, das `_sm_render_zutaten_register` (`type = "zutaten_register"` im Buch-Bauplan) bereits auswertet.
- Wird `rezept:` nicht explizit angegeben, ermittelt Typst den aktuellen Rezepttitel per `context` automatisch aus der letzten vorangehenden Überschrift (`query(selector(heading).before(here())).last()`).
- In **CodeMirror 6** wird `#zutat[Kartoffeln]` bei inaktivem Cursor unauffällig als `Kartoffeln` dargestellt (dezenter Hinweis bei Fokus/Hover), damit das Papier ruhig und ablenkungsfrei bleibt.

### 3.5 Rust-Prosa-Renderer (`crates/sm-cooklang/src/prosa_render.rs`)
- Deterministische Funktionen `render_recipe_to_prosa_typst(...)` und `render_empty_recipe_template(...)` direkt im UI-freien Crate `sm-cooklang` (damit auch für eine spätere eigenständige *Kochmaschine* wiederverwendbar).
- Berücksichtigt Layout-Modus (`einspaltig` | `zweispaltig` | `randspalte-links` | `randspalte-rechts`), optionale `#zutat[...]`-Auszeichnung, bereits skalierte Portionsmengen sowie die sichtbaren Metadaten (Zeiten, Kochgeschirr, Tags).
- Anbindung über den neuen Tauri-Command `render_recipe_as_prosa`.

---

## 4. Projekteinstellungen & Einzelseiten-Komfort
- In den **Projekteinstellungen** erscheinen zwei kompakte, ruhige Gruppen: **Tabellen-Standard** und **Rezept-Standard** (speichern direkt in `projekt.toml` unter `[layout.overrides]`).
- Eine Änderung am Projekt-Standard wirkt beim nächsten Export/Vorschau-Lauf sofort auf **alle** Tabellen und Rezepte der Publikation, die keine expliziten Einzel-Overrides gesetzt haben.
- Auf **Einzelseiten und Briefen** ohne Projekt stehen beide Dialoge ohne jede Einschränkung mit freier Stilwahl zur Verfügung.

---

## 5. Akzeptanzkriterien (Definition of Done)
- [x] **Projekt-Standards & Vererbung:** `[tables]` / `[recipes]` in Presets und `[layout.overrides]` in `projekt.toml` werden vollständig über `EffectiveExportConfig` bis nach `universal.typ` durchgereicht; Einzel-Overrides auf `#tabelle`, `#csv-tabelle`, `#rezept` und `#rezept-spalten` überschreiben gezielt nur die gesetzten Felder.
- [x] **Einheitliches `#tabelle(...)`:** Keine rohen `#with-table-style`- oder `#figure`-Wrapper in Manuskripten; bestehende `#table(...)`- und `#tabelle(...)`-Blöcke (inkl. `zebra: true`) bleiben abwärtskompatibel.
- [x] **Mehrseitige Tabellen & Satzqualität:** `universal.typ` rendert Booktabs-Tabellen mit echten `table.hline`-Regeln, wiederholtem `table.header`, optionaler Fußzeile, konfigurierbarer Dichte/Strichstärke, Beschriftungsposition (`top`/`bottom`) und voller vs. Inhaltsbreite.
- [x] **Office- & HTML-Import (ohne neue Cargo-Crates):** Rust-Unit-Tests für `extract_docx_tables` (`gridSpan`, `vMerge`, `tblHeader`), `extract_odt_tables` (`covered-table-cell`, trailing `number-columns-repeated`), defensives Typst-Escaping (Roundtrip-Test) sowie Header-Grenzen-Validierung; Frontend-HTML-Zwischenablage-Import via `DOMParser` (Word/Writer/Excel/Calc/Browser) inkl. CSV/TSV-Fallback.
- [x] **Tabellen-Dialog 3.0:** Spinboxen, Einfüge-Dropdowns, Spalten-Ausrichtung/Breite pro aktiver Spalte, `Tab`/Strg+Enter-Zeilenanhang, `\`-Zellumbruch, Kontextmenü inkl. RS-Untertabellen, aufklappbares Stil-Panel mit Projekt-Standard-Reset und Live-Vorschau funktionieren flüssig.
- [x] **Rezept-Einfüge-Dialog & Prosa-Text:** `recipeInsertModal.js` bietet verknüpftes `#rezept(...)`, bearbeitbaren Prosa-Text aus `.cook` (inkl. Skalierung) und leere Rezept-Vorlage; kein Bild-Schalter im Dialog.
- [x] **`#rezept-spalten` & `#zutat[...]`:** Typst-Integrationstests bestätigen PDF- und HTML-Fallback-Kompilierung für `#rezept-spalten`, die direkte Editierbarkeit in CodeMirror 6 sowie ein gemeinsames, alphabetisches `zutaten_register` aus gemischten `#rezept(...)`- und `#zutat[...]`-Einträgen.

---

## Explizite Nicht-Ziele für Spec 027
- Keine Tabellenkalkulations-/Formel-Engine (Summen, Mittelwerte, Bezüge) innerhalb von `#tabelle(...)`.
- Keine automatische Rück-Synchronisation von frei bearbeitetem Prosa-Text zurück in `.cook`-Dateien (bewusste Einweg-Konvertierung zugunsten maximaler Gestaltungsfreiheit).
- Kein integrierter Bild-Wähler oder Bild-Platzierungs-Schalter im Rezept-Einfüge-Dialog (Bilder werden frei im Prosa-Text über die Bild-Werkstatt gesetzt).
