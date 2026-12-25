# Spec 014 — Papier-Lesevorschau (F5), Hybrid-Ghostwriter, Briefmaschine & Alltagshelfer

**Status:** Entwurf / Bereit zur Umsetzung  
**Baut auf:** Spec 001–013 (`sm-core`, `sm-typst`, CodeMirror 6, Lektorat, Buch-Bauplan, TaxoLang, DIN-5008-Normschutz)  
**Ziel:** Blitzschnelle, echte SVG-Buchvorschau direkt aus `sm-typst` (`F5`), ruhige Offline-Wortvervollständigung (Hybrid-Ghostwriter ohne Überlappung und Zeilen-Zucken), vollwertiger Büro-/Post-Modus mit Absender-Profilen und Word-Briefvorlagen-Extraktor (`.dotx`/`.docx` → Typst) sowie optische Normseiten-Trenner und `F1`-Kurzhilfe.

---

## 1. Echte Papier-Lesevorschau (`F5`) über `sm-typst`

Statt einer genäherten HTML-Nachbildung nutzt die Lesevorschau das eingebettete `sm-typst` im Rust-Backend, um die gesetzten Seiten direkt im Arbeitsspeicher als gestochen scharfe **SVGs** zu rendern (100 % offline, ohne temporäre PDF-Viewer).

### 1.1 Rust-Backend (`crates/sm-typst/src/preview.rs`)
* `render_preview_svgs(scope, correction_mode)` → Kompiliert das Dokument im Staging-Verzeichnis und liefert ein Array aus SVG-Strings pro Seite (inkl. Gesamtseitenzahl und Seitenverhältnis).
* **Zwei Modi für den Umfang (`scope`):**
  * **Aktuelles Kapitel (Standard):** Rendert in Millisekunden nur das aktive Kapitel (inkl. Beitrags-Kopfblock) und berechnet grob die Zielseite passend zur aktuellen Cursor-Position.
  * **Gesamtes Buch:** Rendert den kompletten aktiven Buch-Bauplan (`[[book]]`) inklusive Titelei, Inhaltsverzeichnis, Registern und Literatur.

### 1.2 Ruhiges Vorschau-Overlay im Frontend (`F5` / `Esc`)
* **Umschalten:** `F5` blendet das Papier-Overlay sanft über den Editor; `F5` oder `Esc` kehrt sofort an die exakte Cursor-Position zurück.
* **Ansichten in der schwebenden Vorschau-Leiste:**
  * **Einzelseite** oder **Doppelseiten-Aufschlag** (links/rechts wie im aufgeschlagenen Buch, mit realistischem Falzschatten).
  * **Zoom-Stufen** (`Anpassen`, `100 %`, `+` / `-`, `Strg+Mausrad`) und **Blättern** per Pfeiltasten / Bild-Auf / Bild-Ab.
  * **Reinschrift ↔ Korrekturfahne:** Live-Umschalter zwischen sauberer Druckfassung und sichtbaren Korrekturmarkierungen (`#ins`, `#del`, `#notiz`-Blasen).
  * **Kapitel ↔ Gesamtbuch:** Direkter Umschalter in der Leiste.

---

## 2. Hybrid-Ghostwriter (Ruhige Offline-Wortvervollständigung)

Der Ghostwriter schlägt beim Tippen passende Wörter aus dem eigenen Projekt vor — zu 100 % offline, ohne KI und ohne das alte Qt-Überlappungsproblem.

### 2.1 Vier automatische Wortquellen (`crates/sm-core/src/ghostwriter.rs`)
`sm-core` pflegt einen leichtgewichtigen, inkrementellen Präfix-Index im Speicher aus:
1. **Aktuelles Kapitel & Projekt:** Alle bereits verwendeten Wörter, gewichtet nach Häufigkeit und Nähe zur aktuellen Datei.
2. **Projektwörterbuch & persönliches Wörterbuch (`woerterbuch.txt`, Spec 009).**
3. **TaxoLang-Notizkasten (Spec 012):** Alle Zettel-Titel und `~`-Synonyme (ideal für Figuren-, Orts- und Fachnamen).
4. **Groß-/Kleinschreibung:** Passt die Groß-/Kleinschreibung des Vorschlags sauber an den getippten Wortanfang an.

### 2.2 Hybrid-Darstellung in CodeMirror 6 (kein Überlappen, kein Zeilen-Zucken)
Um sowohl beim flüssigen Schreiben als auch beim Überarbeiten mitten im Absatz absolut ruhig zu bleiben, nutzt das CodeMirror-6-Plugin eine **Hybrid-Strategie**:

* **Fall A — Am Zeilen- oder Absatzende (Normalfall beim Schreiben):**
  * Klassischer, blasser **Inline-Geistertext** (`Decoration.widget`) direkt hinter dem Cursor — da kein Text folgt, verschiebt sich nichts.
* **Fall B — Mitten im bestehenden Text (beim Überarbeiten):**
  * Statt den nachfolgenden Text wegzuschieben oder zu überlappen, erscheint eine winzige, halbtransparente **Vorschlags-Kapsel** direkt *unter* dem Cursor (z. B. `üller  ⇥`). Nichts überlappt, nichts zuckt in der Zeile.
* **Wortende-Regel & Debounce:**
  * Löst **ausschließlich** aus, wenn direkt hinter dem Cursor ein Leerzeichen, Satzzeichen oder Zeilenende steht — **niemals** mitten in einem bestehenden Wort (`Wilh|elm`).
  * Konfigurierbare Mindestlänge (Standard: `4` Zeichen) und kurzes Debounce (`~150 ms`), damit beim schnellen Durchtippen nichts flackert.
* **Bedienung & Ruhe-Schalter:**
  * **`Tab`** übernimmt den Vorschlag sauber; jede andere Taste oder Cursor-Bewegung lässt ihn geräuschlos verschwinden.
  * Über `Strg+P` (*Ghostwriter ein/aus*) umschaltbar; optional im Fokus-Modus (`F8`) automatisch deaktivierbar (`settings.toml`).

---

## 3. Briefmaschine-Ausbau & Word-Briefvorlagen-Extraktor

Aufbauend auf `brief_din5008.toml` (Spec 005) und dem DIN-5008-Normschutz (`margin_mode = "din5008"`, Spec 011) wird der Büro- & Post-Modus vollständig ausgebaut.

### 3.1 Absender- & Fußzeilen-Profile (`<data_dir>/brief_profile.toml`)
* Beliebig viele wiederverwendbare Profile (z. B. *Privat*, *Verein*, *Redaktion*) in einer menschenlesbaren TOML-Datei:
  ```toml
  [[profile]]
  id = "privat"
  label = "Privat (Dessau)"
  name = "Max Mustermann"
  return_address = "Max Mustermann · Musterstr. 1 · 06844 Dessau-Roßlau"
  sender_block = "Max Mustermann\nMusterstraße 1\n06844 Dessau-Roßlau"
  phone = "+49 340 ..."
  email = "max@beispiel.de"
  bank = "IBAN DE..."
  logo = ""                       # optionaler Bildpfad
  signature = ""                  # optionales Unterschriftsbild
  footer_columns = ["...", "...", "..."]
  ```
* **Verwaltung:** Schlichter Profil-Dialog im linken **Import & Export**-Drawer (Neu, Duplizieren, Bearbeiten, Löschen) und sofortige Auswahl per Dropdown.

### 3.2 Kompakter Briefkopf-Editor
* Ist das aktive Dokument ein Brief (`brief_din5008` oder eigene Briefvorlage), bietet der linke Drawer (bzw. ein Klick auf die eingeklappte `// @sm ...`-Kopfzeile bei losen `.typ`-Briefen) eine aufgeräumte Maske für:
  * Absender-Profil, DIN-5008-Form (**Form B** / **Form A**), Falz- & Lochmarken an/aus.
  * Empfänger-Anschrift, Datum (inkl. *Heute*-Button), Betreff, Ihr Zeichen / Mein Zeichen, Anlagen.
* Alle Angaben bleiben Plaintext-First im Dokument bzw. in `projekt.toml`.

### 3.3 Word-Briefvorlagen-Extraktor (`.dotx` / `.docx` → Typst)
* **Reines Rust ohne Word & ohne Pandoc (`crates/sm-core/src/word_letter.rs`):**
  * Öffnet `.dotx`- und `.docx`-Dateien direkt als ZIP-Archiv (`zip` + `quick-xml`).
  * Extrahiert eingebettete Logos und Kopf-/Fußzeilen-Grafiken (`word/media/*`), Seitenränder (`w:pgMar`), Standardschriften sowie Kopf-/Fußzeilen-Textblöcke (`word/header*.xml`, `word/footer*.xml`).
  * Erzeugt daraus eine saubere, editierbare Typst-Briefvorlage samt zugehörigem Preset unter `<data_dir>/templates/<name>/`.
* **Blindtext-Sichtprobe:** Direkt nach der Extraktion lässt sich die neue Briefvorlage mit einem Klick per **Blindtext** in der `F5`-Papier-Lesevorschau prüfen (inkl. Sichtfenster-Kontrolle für DIN-5008-Umschläge).

---

## 4. Kleine Alltagshelfer

### 4.1 Optische Normseiten- & Brief-Trenner
* Optionale, dezente horizontale Trennlinien im CodeMirror-Editor nach jeweils einer Normseite (Standard: 30 Zeilen × 60 Zeichen / 1800 Zeichen, konfigurierbar) bzw. grobem Brief-Seitenumbruch — **ohne** jegliche Marker in die `.typ`-Datei zu schreiben.
* Live-Anzeige in der Statusleiste (z. B. *„Seite 3 / 12 · 4.210 Wörter“*).

### 4.2 Durchsuchbarer Shortcut-Spickzettel & `F1`-Kurzhilfe
* **`F1`** (oder über `Strg+P`) öffnet ein ruhiges Overlay-Modal mit zwei Reitern:
  1. **Tastenkürzel:** Automatisch gespeist aus allen registrierten Kern- und Plugin-Befehlen (`ctx.commands`), live durchsuchbar.
  2. **Prosa-Typst-Spickzettel:** Kompakte Referenz aller wichtigen Bausteine (`#bild`, `#csv-tabelle`, `#footnote`, `#reg`, `#anker`, `#infobox`, `#ins`/`#del`/`#notiz`, `#klein`–`#riesig`) mit Klick-zum-Kopieren.

---

## 5. Akzeptanzkriterien (Definition of Done)

- [ ] **Papier-Lesevorschau (`F5`):** Rendert Kapitel und Gesamtbuch direkt über `sm-typst` als scharfe SVGs; Einzelseite, Doppelseiten-Aufschlag, Zoom, Blättern und Live-Wechsel *Reinschrift ↔ Korrekturfahne* funktionieren flüssig.
- [ ] **Hybrid-Ghostwriter:** Zeigt am Zeilenende Inline-Geistertext und mitten im bestehenden Text eine nicht-überlappende Vorschlags-Kapsel unter dem Cursor; respektiert die Wortende-Regel, nutzt Projekt + `woerterbuch.txt` + TaxoLang und übernimmt sauber per `Tab`.
- [ ] **Briefmaschine:** Absender-/Fußzeilen-Profile (`brief_profile.toml`) und der Briefkopf-Editor arbeiten nahtlos mit `brief_din5008.toml` zusammen.
- [ ] **Word-Briefvorlagen-Extraktor:** Liest `.dotx`/`.docx` komplett offline in Rust aus, erzeugt eine lauffähige Typst-Briefvorlage inkl. Logos und zeigt sie auf Klick als Blindtext-Sichtprobe in `F5`.
- [ ] **Alltagshelfer:** Optische Normseiten-Trenner erscheinen ohne Datei-Modifikation; die `F1`-Kurzhilfe zeigt alle Shortcuts und Prosa-Typst-Bausteine durchsuchbar an.