# Spec 018: Briefmaschine & Word-Briefvorlagen-Extraktor

**Status:** Bereit zur Umsetzung  
**Baut auf:** Spec 005 (`brief_din5008.toml`), Spec 010 (`margin_mode = "din5008"` & `// @sm`-Kopfzeile), Spec 016 (`F5`-Vorschau)  
**Ziel:** Vollständiger Büro- und Post-Modus mit beliebig vielen wiederverwendbaren Absender-/Fußzeilen-Profilen (`brief_profile.toml`), einem kompakten Briefkopf-Editor im linken Import-&-Export-Drawer sowie einem reinen Rust-**Word-Briefvorlagen-Extraktor** (`.dotx`/`.docx` → Typst-Vorlage) samt Blindtext-Sichtprobe in `F5`.

---

## 1. Absender- & Fußzeilen-Profile (`<data_dir>/brief_profile.toml`)
* Beliebig viele wiederverwendbare Profile (z. B. *Privat*, *Verein*, *Redaktion*) in einer menschenlesbaren UTF-8-TOML-Datei:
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
* **Verwaltung:** Schlichter Profil-Dialog im **linken Import-&-Export-Drawer** (Neu, Duplizieren, Bearbeiten, Löschen) und sofortige Auswahl per Dropdown.

---

## 2. Kompakter Briefkopf-Editor
* Ist das aktive Dokument ein Brief (`brief_din5008` oder eigene Briefvorlage mit `margin_mode = "din5008"` aus Spec 010), bietet der linke Import-&-Export-Drawer (bzw. ein Klick auf die eingeklappte `// @sm ...`-Kopfzeile bei losen `.typ`-Briefen) eine aufgeräumte Maske für:
  * Absender-Profil, DIN-5008-Form (**Form B** / **Form A**), Falz- & Lochmarken an/aus.
  * Empfänger-Anschrift, Datum (inkl. *Heute*-Button), Betreff, Ihr Zeichen / Mein Zeichen, Anlagen.
* Alle Angaben bleiben Plaintext-First im Dokument bzw. in `projekt.toml`.

---

## 3. Word-Briefvorlagen-Extraktor (`.dotx` / `.docx` → Typst)
* **Reines Rust ohne Word & ohne Pandoc (`crates/sm-core/src/word_letter.rs`):**
  * Öffnet `.dotx`- und `.docx`-Dateien direkt als ZIP-Archiv (`zip` + `quick-xml`).
  * Extrahiert eingebettete Logos und Kopf-/Fußzeilen-Grafiken (`word/media/*`), Seitenränder (`w:pgMar`), Standardschriften sowie Kopf-/Fußzeilen-Textblöcke (`word/header*.xml`, `word/footer*.xml`).
  * Erzeugt daraus eine saubere, editierbare Typst-Briefvorlage samt zugehörigem Preset unter `<data_dir>/templates/<name>/`.
* **Blindtext-Sichtprobe:** Direkt nach der Extraktion lässt sich die neue Briefvorlage mit einem Klick per **Blindtext** in der `F5`-Papier-Lesevorschau (Spec 016) prüfen — inklusive Sichtfenster-Kontrolle für DIN-5008-Umschläge.

---

## Akzeptanzkriterien (Definition of Done)
- [ ] Absender-/Fußzeilen-Profile (`brief_profile.toml`) und der Briefkopf-Editor arbeiten nahtlos mit `brief_din5008.toml` und dem DIN-5008-Normschutz (Spec 010) zusammen.
- [ ] Der Word-Briefvorlagen-Extraktor liest `.dotx`/`.docx` komplett offline in Rust aus, erzeugt eine lauffähige Typst-Briefvorlage inkl. Logos und zeigt sie auf Klick als Blindtext-Sichtprobe in `F5`.
