# Schreibmaschine RS — Kurzanleitung (`v1.0.0`)

Willkommen bei **Schreibmaschine RS** – deiner ablenkungsarmen Desktop-Schreibwerkstatt für Romane, Sachbücher, wissenschaftliche Texte, Briefe und Kochbücher. Alle Inhalte liegen als reiner **UTF-8-Klartext** offen in normalen Ordnern und werden vollständig offline über eingebettetes **Typst** als PDF gesetzt.

---

## 1. Erste Schritte: Einzeldatei vs. Projekt

- **Einzeldatei:** Einfach losschreiben und mit `Strg+S` als `.typ`-Datei speichern. Auch ohne Projekt lassen sich Bilder, Tabellen, Hinweisblöcke und lose `.cook`-Rezepte einfügen.
- **Buch- oder Sachbuch-Projekt:** Links über **Das Buch → Neues Projekt anlegen…** (Vorlagen: Roman, Sachbuch, Jahrbuch, Brief, Kochbuch). Die Struktur bleibt komplett transparent:
  ```text
  Mein-Projekt/
  ├── projekt.toml            # Titel, Autor, Buch-Bauplan [[book]] & Presets
  ├── kapitel/                # Reines Prosa-Typst (.typ)
  ├── bilder/                 # Importierte oder hineingezogene Bilder
  ├── daten/                  # Verknüpfte CSV/TSV-Tabellen
  ├── rezepte/                # Cooklang-Rezepte (.cook)
  ├── taxo/                   # TaxoLang-Zettel & Profil-Vorlage
  ├── notizen/                # Reine UTF-8-Klartext-Notizen (.txt, .md, .typ)
  └── literatur.bib           # BibTeX-Literaturverzeichnis
  ```
- **Buch-Bauplan (`[[book]]`):** Schmutztitel, Impressum, Inhalt, Kapitel, Abbildungs-/Tabellenverzeichnis, Register, Zutaten-Register, TaxoLang-Verzeichnis und Vakatseiten frei sortieren. Entfernte Dateien bleiben zur Sicherheit immer auf der Festplatte.

---

## 2. Obere Titelleiste & wichtigste Tastenkürzel

Die dezente Titelleiste (`34 px`, blendet im Fokus-Modus `F8` automatisch aus) bietet Schnellzugriff auf:
- **Links:** *Über* (`S`-Logo), **Neu**, **Öffnen**, **Speichern** | **Rückgängig**, **Wiederholen** | **Suchen**, **Vorschau** (`F5`), **Befehlspalette** (`⌘K`).
- **Rechts:** **Hybrid-Ghostwriter**, **Fokus-Modus**, **Ton & Atmosphäre** | **Hilfe (`?`)**, **Über (`i`)**.

| Kürzel | Aktion |
| :--- | :--- |
| `Strg+K` / `Strg+Umschalt+P` | Befehlspalette öffnen (alle Kern-, Theme- & Plugin-Befehle) |
| `Strg+P` | Hybrid-Ghostwriter ein-/ausschalten (`Tab` übernimmt Vorschlag) |
| `F1` | Einheitliche 3-Reiter-Hilfe (Kürzel, Spickzettel, Handbuch) |
| `F5` | Papier-Lesevorschau & Buch-Leuchttisch (Doppelseiten) |
| `F8` | Fokus-Modus (blendet Rand-Reiter & Titelleiste aus, dimmt Nachbarabsätze) |
| `F9` | Schreibmaschinen-Modus (aktive Zeile vertikal zentrieren) |
| `Strg+S` | Kontextsensitiv speichern (Hauptdokument oder offenes Modal/Editor) |
| `Strg+O` | Datei öffnen |
| `Strg+F` / `Strg+H` | Suchen / Suchen & Ersetzen (inkl. Verlauf, Regex & Favoriten) |
| `Strg+Umschalt+H` | Projektweit suchen & ersetzen |
| `Strg+B` / `Strg+I` | **Fett** (`*…*`) / *Kursiv* (`_…_`) |
| `Strg+V` / `Strg+Umschalt+V` | Bereinigtes Einfügen (HTML → Prosa-Typst) / reiner Klartext |
| `Strg+Alt+B` | Bild einfügen (`#bild`) |
| `Strg+Alt+F` | Fußnoten-Apparat ein-/ausblenden |
| `Strg+Alt+R` | Registereintrag (`#reg`) einfügen |
| `Strg+Umschalt+D` | Offline-Diktat starten / stoppen |
| `Strg+Alt+A` | Atmosphäre-Effekte (Ton, Ambience, Mechanik) stummschalten |
| `Esc` | Offene (nicht angepinnte) Drawer, Modals oder Leisten schließen |

---

## 3. Prosa-Typst-Spickzettel

| Eingabe | Bedeutung |
| :--- | :--- |
| `= / == / ===` | Überschriften Ebene 1–3 |
| `*fett*` / `_kursiv_` | Auszeichnung im Fließtext |
| `- Eintrag` / `+ Eintrag` | Aufzählung / nummerierte Liste |
| `#footnote[Text]` | Fußnote |
| `@schluessel2024` | Literaturverweis aus `literatur.bib` |
| `#bild("bilder/foto.jpg", breite: 60%, ausrichtung: "mitte")` | Bild-Karte (auch `ausbruch: "aussen"` / `"rand"`) |
| `#vollbild("bilder/titel.jpg")` | Ganzseitiges Bild (optional mit Vakat danach) |
| `#tabelle(columns: 3, stil: "booktabs", zebra: true, …)` | Inline-Tabelle (`booktabs`, `gitter`, `aussen`, `minimal`) |
| `#csv-tabelle("daten/liste.csv", stil: "booktabs")` | Verknüpfte CSV/TSV-Tabelle |
| `#infobox(titel: "Tipp", variante: "tipp", stil: "linie")[…]` | Hinweisblock (`hinweis`, `tipp`, `achtung`, `exkurs`, `zitat`) |
| `#rezept("rezepte/suppe.cook", layout: "randspalte-links")` | Cooklang-Rezept (funktioniert auch mit losen `.cook`-Dateien) |
| `#reg("Begriff")` / `#anker("id")` | Registereintrag / TaxoLang-Anker |
| `#ins[neu]` / `#del[alt]` / `#sub[alt][neu]` | Korrekturfahnen-Markierungen |
| `#notiz(prio: "info")[Kommentar]` | Lektorats-Randnotiz (`hoch`, `mittel`, `info`) |

---

## 4. Werkstätten, Lektorat & Atmosphäre

- **Werkstätten (rechts):** Sechs Reiter für **Diagramme** (offline Mermaid + SVG), **Tabellen** (verbundene Zellen, Untertabellen, Stile), **Formeln** (Live-SVG-Typst-Math), **Bilder & Layout**, **Rezepte** (`.cook` einfügen, öffnen, neu anlegen & Einzel-PDF) und **Blindtext** (editierbare Vorlagen in `plugin_configs/blindtext.toml`).
- **Lektorat (rechts):** Rechtschreibung (Opt-in-Wörterbücher über den Ressourcen-Manager), Korrektur, Stil/Füllwörter, Mikrotypografie, 80/20-Kommavorschläge & Zitate-Prüfer.
- **Notizkasten & Quellen (links):** TaxoLang-Zettel (`taxo/`) plus klassische Plaintext-Notizen (`notizen/`), sowie die BibTeX-Quellen-Werkstatt mit `stadtarchiv.csl`.
- **Theme-Studio:** Im Reiter *Themes & Ruhe* grafisch eigene Themes mit Live-**WCAG-Kontrast-Ampel** und Sound-Kopplung erstellen, als Projekt-Theme verknüpfen oder als `.zip`/`.json` teilen.
- **Diktat & KI-Werkstatt (rechts):** Optionales Offline-Diktat (`Parakeet TDT 0.6B v3`, Opt-in) und lokales `text_core` (`T0–T6` + eigene `.gguf`-Modelle). Ohne Download bleibt die App vollständig nutzbar und lädt keinerlei Modelle.

---

## 5. Import, Export & Druckvorstufe

Im linken Drawer **Import & Export**:
- **PDF-Export:** Eingebettetes Typst (`0.15.1`) ohne externe Installation. Optional **Ghostscript** (`PDF/X`, `PDF/A`, `/ebook`) und **Pandoc** (`DOCX`, `EPUB`, `ODT`, `HTML`).
- **Briefe nach DIN 5008:** Absender-Profile (`brief_profile.toml`) pflegen oder bestehende Word-Briefvorlagen (`.dotx`/`.docx`) direkt extrahieren.
- **Preflight & Verpacken:** Prüft Bilder/DPI, Verweise, Schriften und Rechte vor dem Druck; verpackt das Projekt bei Bedarf als `.zip`. **Lizenzhinweis:** Schriftarten (inkl. `<projekt>/fonts/` und eingebetteter PDF-Schriften) dürfen nur mit gültiger, passender Lizenz weitergegeben werden.

---

## 6. Portable-Modus & Datenordner

- **Standard:** Einstellungen, eigene Themes, Ressourcen, Plugins und Wörterbücher liegen im Plattform-AppData-Ordner.
- **Portable-Modus:** Liegt eine leere Datei namens `portable.flag` neben `schreibmaschine-rs.exe`, nutzt die App automatisch `./data/` im selben Ordner.
- Den aktiven Datenordner kannst du jederzeit über **Über (`i`) → Datenordner öffnen** direkt im Explorer öffnen.
