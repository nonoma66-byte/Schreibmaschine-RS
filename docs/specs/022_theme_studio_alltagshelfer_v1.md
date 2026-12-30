# Spec 022: Theme-Studio, Ghostwriter, Alltagshelfer & v1.0-Finish

**Status:** Abgeschlossen (v1.0.0)  
**Baut auf:** Spec 001–021 (insb. Material-Theming Spec 008/009 inkl. Lock-Key-Indikator, `ProjectVocabulary` Spec 011/014, bestehendes `pageGuides.js` aus Spec 003, `audio-core`, Release-Build `build.ps1`)  
**Ziel:** Das große Finale zur **Version 1.0**: grafisches **Theme-Studio** mit WCAG-Kontrast-Ampel, ruhiger Offline-**Hybrid-Ghostwriter**, bewährte Alltagshelfer (Normseiten-Delta, Suchverlauf, Regex-Favoriten, Blindtext-Generator, Typenrad-Renderer, einheitliches **`F1`-Overlay** inkl. Handbuch), Windows-Dateiverknüpfungen und vollständige v1.0-Abnahme.

---

## 1. Grafisches Theme-Studio (auf Basis von Spec 008 & 009)
Ein ruhiges Overlay-Studio zum Zusammenstellen und Live-Anpassen von Themes, ohne CSS von Hand bearbeiten zu müssen:

* **Material- & Farb-Werkbank:** Live-Regler für Schreibtisch, Papier, Text, Akzent, Material-Hintergrund, Eckenradius (`--radius`), Schatten, Milchglas (`backdrop-filter`), UI-/Editor-Schriftarten, Bewegungsphysik (`--motion-duration`) und Lock-Key-Indikator-Stil (`--indicator-style` aus Spec 008).
* **WCAG-Kontrast-Ampel:** Berechnet in Echtzeit den Kontrast zwischen Text und Papier sowie zwischen UI-Text und Materialfläche und zeigt sofort *AAA / AA / Warnung*.
* **Sound- & Deko-Kopplung:** Direkte Auswahl von Tippgeräusch-Profil, Ambience-Kulisse (inkl. *Probehören*-Button über `crates/audio-core`), Lineal-Stil und optionalen Texturen/Chassis.
* **Speichern, Projekt-Theme & Teilen:** Schreibt ein autarkes Theme-Paket (`theme.toml` + `style.css`) nach `<data_dir>/themes/<id>/` — sofort sichtbar in der Themengalerie (Spec 008), optional als Projekt-Theme in `projekt.toml` verknüpfbar sowie als schlanke `.zip`/`.json` import- und exportierbar.

---

## 2. Hybrid-Ghostwriter (Ruhige Offline-Wortvervollständigung)
Der Ghostwriter schlägt beim Tippen passende Wörter aus dem eigenen Projekt vor — zu 100 % offline, ohne KI und ohne Zeilen-Zucken oder Textüberlappung.

### 2.1 Wortquellen (`crates/sm-core/src/ghostwriter.rs`)
`sm-core` pflegt einen leichtgewichtigen, inkrementellen Präfix-Index im Speicher aus:
1. **Aktuelles Kapitel & Projekt:** Alle bereits verwendeten Wörter, gewichtet nach Häufigkeit und Nähe zur aktuellen Datei.
2. **`ProjectVocabulary` (Spec 011 + Spec 014):** Projektwörterbuch, persönliches Wörterbuch (`woerterbuch.txt`) sowie alle TaxoLang-Zettel-Titel und `~`-Synonyme (ideal für Figuren-, Orts- und Fachnamen).
3. **Groß-/Kleinschreibung:** Passt die Groß-/Kleinschreibung des Vorschlags sauber an den getippten Wortanfang an.

### 2.2 Hybrid-Darstellung in CodeMirror 6 (kein Überlappen, kein Zeilen-Zucken)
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

## 3. Bewährte Alltagshelfer & Mechanik-Kür
* **Normseiten- & Brief-Trenner (Delta auf bestehendem `app/ui/src/ui/pageGuides.js`):**
  * Erweitert die bereits seit Spec 003 vorhandenen optischen Seitentrenner (30 × 60 = 1800 Zeichen, konfigurierbar) um einen groben Brief-Seitenumbruch-Modus — ohne Marker in die `.typ`-Datei zu schreiben.
  * Live-Anzeige in der Statusleiste (z. B. *„Seite 3 / 12 · 4.210 Wörter“*).
* **Suchverlauf & Regex-Favoriten:** Erweitert lokales (`Strg+F`) und projektweites (`Strg+Umschalt+H`) Suchen & Ersetzen um einen automatischen Verlauf (letzte 20 Suchen) und dauerhaft speicherbare, benannte Regex-Favoriten (`<data_dir>/regex_patterns.toml`, Portable-sicher).
* **Blindtext-Generator (Befehlspalette):** Fügt auf Wunsch klassischen Blindtext, deutschen Prosa-Blindtext oder ein **Prosa-Typst-Muster** (Überschriften, Zitat, Liste, Fußnote) zum schnellen Testen von Presets, Schriften und Themes ein.
* **Tabellen-Werkstatt 2.1 (Feinschliff nach PY-Vorbild):** Konfigurierbare Spaltenbreiten (`auto` / `%` / `fr`), spalten- und zellenweise Ausrichtung (links / zentriert / rechts) sowie Rahmen- & Stil-Optionen (Booktabs, klassisches Gitter, Außenrahmen, Zebra-Streifen) mit sauberer Abbildung in Prosa-Typst (`#tabelle(...)` / `#csv-tabelle(...)`) und `universal.typ`.
* **Kochbuch-Werkstatt 1.1 (Einzelrezepte & Format-Feinschliff):**
  * **Einzelrezepte ohne Projekt & Einzelseiten-Export:** Lose `.cook`-Dateien lassen sich direkt öffnen/bearbeiten, und einzelne Rezepte (lose oder aus einem Projekt) können als eigenständiges, je nach Umfang sauber gesetztes Einzelrezept-PDF weitergegeben werden.
  * **Rezepte-Tab mit Format-Feintuning:** Eigener Sub-Tab für Rezepte zum Anpassen des Layouts statt fester Vorlage (Layout-Variante: Randspalte links/rechts, klassisch untereinander, Kompakt-Karte; Spaltenbreite; Farbakzent/Schwarz-Weiß; Bildplatzierung; Ein-/Ausblenden von Zeiten, Kochgeschirr, Tags und Inline-Hervorhebungen — Plaintext-First in Preset / `projekt.toml` / `#rezept(...)`).
* **Hinweisblöcke / Infoboxen 2.0 (Flexibles Layout):** Analog zur Tabellen-Werkstatt lassen sich Hinweisblöcke statt über eine starre Vorlage flexibel anpassen (Rahmen-/Karten-Stil: linke Akzentlinie, voller Rahmen, getönte Karte, minimalistisch; Akzent-/Hintergrundfarbe & Druck-S/W; Eckenradius; optionales Icon/Titelzeile; Varianten wie *Hinweis / Tipp / Achtung / Exkurs / Zitat*) — sauber abgebildet in Prosa-Typst (`#infobox(...)`), `universal.typ` und optional als Projekt-Standard in `projekt.toml`.
* **Darstellung & Splashscreen-Feinschliff (v1.0-Polish):**
  * **Verzerrungsfreie Darstellung & Vollbildmodus-Fix:** Seitenverhältnis und Skalierung (insb. bei Schreibtisch-/Theme-Hintergründen, Deko bzw. Fenstergrößenwechseln) prüfen und Verzerrungen auch beim Wechsel in den und aus dem Vollbildmodus sauber beheben.
  * **Themenspezifischer Splashscreen:** `get_splash_info` / `find_splash_image` wieder sauber an das aktive Theme koppeln (inkl. Prüfung von `settings.theme`, Theme-Ordner-Assets und themenspezifischen Splash-Bildern).
  * **Konsistentes `Strg+S` in allen Unter-Editoren & Modals:** Kontextsensitives `Strg+S` auch in Notizkasten, TaxoLang-Zettel-Editor, Quellen-Editor (BibTeX), Briefprofil-Editor und Projekteinstellungen (Manuskript-`Strg+S` greift bereits global).
  * **Sachliche Hardware-Bezeichnungen (EU AI Act):** Durchgängig neutrale Kennzeichnungen wie *„Hardwarekompatibel“* / *„geeignet“* statt „Empfohlen“ in Ressourcen-Manager, Diktat und `text_core`-UI.
* **Typenrad-Renderer (`daisy_wheel`):** Schlankes Built-in-Plugin über den bestehenden Mechanik-Hook (`ctx.mechanics.registerRenderer("daisy-wheel", ...)`) — drehendes Typenrad als Alternative zu den Typenhebeln.
* **Einheitliches `F1`-Hilfe-Overlay (3 Reiter, 100 % offline):**
  1. **Tastenkürzel:** Automatisch gespeist aus allen registrierten Kern- und Plugin-Befehlen (`ctx.commands`), live durchsuchbar.
  2. **Prosa-Typst-Spickzettel:** Kompakte Referenz aller wichtigen Bausteine (`#bild`, `#csv-tabelle`, `#footnote`, `#reg`, `#anker`, `#infobox`, `#ins`/`#del`/`#notiz`, `#tiny`–`#Huge` nach Spec 006) mit Klick-zum-Kopieren.
  3. **Handbuch:** Durchsuchbares Lese-Overlay für `docs/ANLEITUNG.md`.

---

## 4. v1.0-Packaging, Dateiverknüpfungen & Abnahme
* **Windows-Dateiverknüpfungen & Single-Instance:** Der NSIS-Installer registriert optional `.smproj` und `.typ` mit eigenem App-Icon. Per `tauri-plugin-single-instance` öffnet ein Doppelklick im Explorer das Projekt sauber im bestehenden Fenster.
* **Portable-Build & `LICENSES.txt`:** Doppel-Release (`Setup.exe` ohne Admin-Rechte + `Portable.zip` mit `portable.flag`) samt aktueller `LICENSES.txt` für alle Drittanbieter-Komponenten (inkl. Apache-2.0 für Typst und MIT für `cooklang-rs`).
* **„Über Schreibmaschine RS“-Dialog:** Kompakte Übersicht zu Version, aktivierten Cargo-Features (z. B. `local-ai`, `taxolang-native`), Pfad zum Datenordner (*Ordner öffnen*-Knopf), Lizenzen und Vermerk *„Developed by Gemini and a Human“*.

---

## Akzeptanzkriterien (Definition of Done / v1.0-Abnahme)
- [ ] Clean-Build **mit** und **ohne** `--features local-ai` (und mit/ohne `taxolang-native`) erfolgreich.
- [ ] 100 % Offline-Betrieb & Portable-Modus (`portable.flag`) ohne Schreibzugriffe außerhalb von `./data/`.
- [ ] Theme-Studio und WCAG-Ampel funktionieren in allen Basis-Themes inkl. Fokus-Modus (`F8`) und Lock-Key-Indikator (Spec 008).
- [ ] Hybrid-Ghostwriter zeigt am Zeilenende Inline-Geistertext und im Text die Vorschlags-Kapsel ohne Überlappung; respektiert Wortende-Regel und übernimmt sauber per `Tab`.
- [ ] Normseiten-/Brief-Trenner (`pageGuides.js`-Delta), Suchverlauf, Regex-Favoriten, Blindtext-Generator, `daisy_wheel`-Renderer und das 3-Reiter-`F1`-Overlay arbeiten fehlerfrei.
- [ ] Tabellen-Werkstatt 2.1 unterstützt konfigurierbare Spaltenbreiten, Ausrichtung und Rahmen-/Stil-Optionen (Booktabs, Gitter, Außenrahmen, Zebra-Streifen) in Prosa-Typst und `universal.typ`.
- [ ] Kochbuch-Werkstatt 1.1 unterstützt lose `.cook`-Einzelrezepte inkl. Einzelseiten-PDF-Export sowie den Rezepte-Tab mit Plaintext-First-Formatoptionen.
- [ ] Hinweisblöcke / Infoboxen 2.0 ermöglichen konfigurierbare Rahmen-/Karten-Stile, Farben, Eckenradius und Varianten in `#infobox(...)`, `universal.typ` und `projekt.toml`.
- [ ] Darstellung & Splashscreen: keine Verzerrungen bei Fenstergrößenwechseln oder im/aus dem Vollbildmodus; der Splashscreen zeigt zuverlässig das themenspezifische Bild des aktiven Themes.
- [ ] Tastenkürzel & EU-AI-Act-Wording: `Strg+S` speichert konsistent im Haupteditor sowie in allen Unter-Editoren/Modals; Hardware-Hinweise nutzen durchgängig neutrale Begriffe (*„Hardwarekompatibel“* / *„geeignet“*).
- [ ] PDF-, PDF/X-, DOCX-Export und `Verpacken`-ZIP sowie sauberes Beenden von Diktat-Engine (`SpeechEngine`) und `text_core` erfolgreich getestet.
- [ ] NSIS-Dateiverknüpfungen (`.smproj`, `.typ`), Single-Instance, Portable-ZIP, `LICENSES.txt` und „Über“-Dialog verifiziert.
