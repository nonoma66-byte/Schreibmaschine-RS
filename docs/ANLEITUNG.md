# Schreibmaschine RS — Kurzanleitung (Beta `v0.5.0-beta.1`)

Willkommen bei **Schreibmaschine RS** – einer ablenkungsarmen Desktop-Schreibwerkstatt für Romane, Sachbücher, Artikel und Briefe. Alle deine Inhalte liegen als reiner **UTF-8-Klartext** offen in normalen Ordnern und werden offline über das eingebettete **Typst** als PDF gesetzt.

---

## 1. Erste Schritte: Einzeldatei vs. Projekt

- **Einzeldatei:** Einfach losschreiben und mit `Strg+S` als `.typ`-Datei speichern.
- **Buch- oder Sachbuch-Projekt:** Im linken Rand-Reiter **Projekt** auf *Neues Projekt anlegen…* klicken, Titel/Autor/Preset eingeben und einen Zielordner wählen. Schreibmaschine RS legt automatisch eine transparente Ordnerstruktur an:
  ```text
  Mein-Projekt/
  ├── projekt.toml            # Titel, Autor, Kapitelreihenfolge (lesbares TOML)
  ├── kapitel/
  │   └── 01_kapitel.typ      # Reines Prosa-Typst
  ├── bilder/                 # Importierte oder hineingezogene Bilder
  ├── daten/                  # Verknüpfte CSV/TSV-Tabellen
  └── notizen/                # Reine UTF-8-Klartext-Notizen (.txt, .md, .typ)
  ```
- **Kapitel verwalten (links):** Mit `+ Kapitel` neue Kapitel anlegen; beim Überfahren eines Eintrags erscheinen Knöpfe zum Sortieren (`↑`/`↓`), Umbenennen (`✎`) und Entfernen aus `projekt.toml` (`×` — die `.typ`-Datei selbst bleibt zur Sicherheit immer auf dem Datenträger erhalten).

---

## 2. Prosa-Typst-Spickzettel

In Manuskripten steht ausschließlich ruhiger Fließtext ohne Layout-Code:

| Eingabe | Bedeutung |
| :--- | :--- |
| `= Überschrift` | Kapitel / Überschrift Ebene 1 |
| `== Unterkapitel` | Überschrift Ebene 2 |
| `=== Abschnitt` | Überschrift Ebene 3 |
| `*fett*` / `_kursiv_` | Auszeichnung (`Strg+B` / `Strg+I`) |
| `#underline[Text]` | Unterstrichen |
| `- Eintrag` | Aufzählungsliste |
| `#footnote[Text]` | Fußnote |
| `#bild("bilder/foto.jpg", breite: 60%, ausrichtung: "mitte", text: [Bildunterschrift])` | Einzelbild-Karte (`Strg+Alt+B` oder Drag-&-Drop) |
| `#bildreihe(("bilder/a.jpg", [A]), ("bilder/b.jpg", [B]))` | Mehrere Bilder nebeneinander |
| `#umfluss("bilder/foto.jpg", seite: "links", breite: 35%)[Text…]` | Textumfluss um ein Bild (100 % offline) |
| `#csv-tabelle("daten/liste.csv", titel: [Tabelle], trenner: ";")` | Verknüpfte CSV/TSV-Tabelle |

> **Tipp:** Fast alle Bild- und Tabellen-Bausteine erscheinen im Editor als **interaktive Karten** mit direkter Bedienung und `</>`-Umschalter zum Bearbeiten des Klartexts.

---

## 3. Editor-Komfort & Fokus

- **Bereinigtes Einfügen (`Strg+V`):** Formatierten Text aus Browser oder Word fügt Schreibmaschine RS automatisch als sauberes Prosa-Typst ein. `Strg+Umschalt+V` fügt reinen Klartext ein.
- **Suchen & Ersetzen (`Strg+F` / `Strg+H`):** Öffnet eine schwebende Leiste ohne Verschieben des Papierblatts (`Aa`, Vorheriger/Nächster, Ersetzen, Alle ersetzen).
- **Gliederung & Statistik:** Im linken Drawer springst du per Klick auf jede Überschrift direkt zur Zeile. Unten am Fensterrand zeigt eine dezente Zeile Wörter, Zeichen, Normseiten (à 1.500 Zeichen) und geschätzte Lesezeit.
- **Schutz & Komfort:** Optionales **Auto-Save (15 s)** im linken Drawer, **Zuletzt geöffnet** und eine Rückfrage bei ungespeicherten Änderungen beim Wechseln oder Schließen.
- **Fokus- & Schreibmaschinen-Modus:**
  - **`F8`:** Blendet Lineal, Dokumentname, Statistik und Rand-Reiter aus und dimmt alle Absätze außer dem aktiven.
  - **`F9`:** Hält die aktive Tippzeile sanft in der vertikalen Mitte.

---

## 4. Overlay-Drawer (Rand-Reiter)

Alle Werkzeuge liegen als halbtransparente Overlays am Rand und verschieben das Papierblatt nicht. Ein Klick ins Papier oder `Esc` schließt un-angepinnte Drawer (Pin-Knopf oben rechts hält sie offen).

- **Links — Projekt:** Neu, Speichern, Datei/Projekt öffnen, Neues Projekt, Kapitelverwaltung, Gliederung, Zuletzt geöffnet, Auto-Save, Befehlspalette (`Strg+P`).
- **Rechts — Export:** Theme-Auswahl, Umfang (*Gesamtes Projekt* vs. *Aktuelles Dokument*), Layout-Preset (`taschenbuch`, `artikel_a4`, `manuskript_normseite`, `brief_din5008`), Schriftgröße/Kapitelstart/Blocksatz, *PDF nach Export öffnen*.
- **Rechts — Plugins:** Eingebaute und eigene Erweiterungen (`mikrotypografie`, `mermaid`) verwalten und live neu laden.
- **Rechts — Ton & Ruhe:** Tippgeräusche & 4 Sound-Profile (`mechanisch_klassisch`, `buero`, `historiker`, `steampunk`), **6 Stereo-Ambience-Presets** (*Sanfte Raumruhe*, *Regen*, *Kaminfeuer*, *Standuhr & Archiv*, *Uhrwerk & Dampf*, *Orbital-Brummen* — oder *Vom Theme*), Lineal-Stil & Wagenrücklauf-Klingel, 60-FPS-Typenhebel-Overlay & 1-px-Rückstoß. Globaler Ruhe-Schalter: **`Strg+Alt+A`**.
- **Rechts — Notizen:** Reine UTF-8-Textdateien (`.txt`, `.md`, `.typ`) aus `<projekt>/notizen/` (oder globale Notizen im Datenordner).

---

## 5. PDF-Export (100 % offline)

Typst (`v0.15.1`) ist direkt in Schreibmaschine RS einkompiliert — du musst **nichts zusätzlich installieren**. Im Export-Drawer kannst du optional **„PDF nach Export öffnen“** aktivieren.

---

## 6. Eigene Themes, Sounds, Splash-Bilder & Portable-Modus

Alle Benutzerdateien liegen im zentralen Datenordner (im **Plugins**-Drawer angezeigt). Lege eine leere Datei namens **`portable.flag`** direkt neben `schreibmaschine-rs.exe`, um alle Einstellungen und eigenen Erweiterungen portabel in `./data/` zu speichern (in der `_Portable.zip` ist diese bereits enthalten).

Unterordner im Datenordner überschreiben bei gleicher ID die eingebauten Vorlagen:
- `themes/<id>/` (`theme.toml` + `style.css`)
- `plugins/<id>/` (`plugin.toml` + ES-Modul)
- `sounds/<id>/` (`profile.toml` + `key.wav`, `bell.wav`, optional `space.wav`/`enter.wav`/`backspace.wav`)
- `splash/` (eigene Startbilder, z. B. `splash_<theme-id>.jpg`)
- `notizen/` (globale Klartext-Notizen)

---

## 7. Tastenkürzel

| Kürzel | Aktion |
| :--- | :--- |
| `Strg+P` | Befehlspalette öffnen |
| `Strg+S` | Speichern |
| `Strg+O` | Datei öffnen |
| `Strg+F` | Suchen |
| `Strg+H` | Suchen & Ersetzen |
| `Strg+B` / `Strg+I` | **Fett** / *Kursiv* |
| `Strg+V` | Bereinigtes Einfügen (HTML/Word → Prosa-Typst) |
| `Strg+Umschalt+V` | Reinen Klartext einfügen |
| `Strg+Alt+B` | Bild einfügen… (`#bild`) |
| `Strg+Umschalt+M` | Mikrotypografie anwenden |
| `F8` | Fokus-Modus umschalten |
| `F9` | Schreibmaschinen-Modus umschalten |
| `Strg+Alt+A` | Atmosphäre-Effekte (Ton, Ambience, Mechanik) stummschalten |
| `Esc` | Offene (nicht angepinnte) Drawer, Suchleiste oder Palette schließen |
