# Spec 020 — Druck-Preflight, „Verpacken“, Redaktions-Diff & Buch-Leuchttisch

**Status:** Entwurf / Bereit zur Umsetzung  
**Baut auf:** Spec 001–019 (`sm-core`, `sm-typst` 0.15.1, Bilder-Werkstatt, Lektorat Spec 009/015, Quellen-Werkstatt Spec 016, `#vollbild`/Vakat Spec 017, Pandoc-Staging Spec 013)  
**Ziel:** Drei redaktionelle Profi-Werkzeuge nach InDesign-Vorbild — ein 1-Klick-**Druck-Preflight** samt sauberem **Übergabe-Paket („Verpacken“)**, ein **Redaktions-Diff** gegen Snapshots oder zurückgesandte Dateien sowie ein **Buch-Leuchttisch** als Doppelseiten-Miniaturübersicht.

---

## 1. Gemeinsamer Dokument- & Quellen-Scanner (`crates/sm-core/src/preflight.rs`)

Statt für einzelne Prüfungen mehrfach über alle Kapitel zu laufen, bündelt `sm-core` einen einzigen Traversierungs-Pass über alle aktiven Kapitel (`include_in_export = true`), `literatur.bib`, `bilder/` und `daten/`.

### 1.1 Prüfbereiche & Ampel-System (`Blocker | Warnung | Hinweis`)
* **Bild-DPI & Beschnitt-Reserve:** Liest die Pixelmaße jeder referenzierten Datei in `bilder/`, berechnet anhand der tatsächlichen Druckbreite in `#bild(...)` / `#vollbild(...)` (inkl. +3 mm Beschnitt) die effektive DPI und warnt bei `< 250 DPI` (Warnung) bzw. `< 150 DPI` (Blocker).
* **Fehlende & ungenutzte Assets:** Meldet defekte Bild-, CSV- oder `.cook`-Pfade (Blocker) sowie ungenutzte Dateien in `bilder/` (Hinweis, z. B. zum Aufräumen vor dem Verpacken).
* **Lektorats-Altlasten:** Listet offene rote `#notiz(prio: "hoch")`-Blasen, unbearbeitete `#ins`/`#del`/`#sub`-Änderungen und unbelegte Zitate (Spec 015).
* **Quellen- & Struktur-Hygiene:** Findet tote `@`-Zitierschlüssel, doppelte Zitierschlüssel in `literatur.bib`, fehlende `urldate`-Angaben bei `@online` sowie fehlende Pflichtfelder in Jahrbuch-Beiträgen (z. B. Autoren-Ort).

### 1.2 UI & „Verpacken“ (InDesign-Prinzip)
* **Panel-Integration:** Kompakter Sub-Tab **Preflight** im rechten **Export**-Drawer mit klarer Ampel (*Grün / Gelb / Rot*), Filter nach Schweregrad und **`[→ Springen]`**-Knopf an jedem Treffer (öffnet direkt Kapitel + Zeile).
* **Übergabe-Paket („Verpacken“ → `.zip`):**
  * Schnürt auf Klick ein autarkes, sauberes Archiv für Druckerei, Verlag oder Langzeitarchiv:
    * fertiges PDF (bzw. PDF/X-Export aus Spec 013),
    * bereinigte `projekt.toml`, `literatur.bib` und aktive `.csl`-Datei,
    * ausschließlich die **tatsächlich referenzierten** Dateien aus `bilder/`, `daten/` und `rezepte/`,
    * kompakte `PREFLIGHT_BERICHT.txt` mit Prüfzeitpunkt, Warnungen und Bild-DPI-Liste.
  * Bei offenen Blockern verlangt der Dialog eine bewusste Bestätigung (*„Trotzdem verpacken“*).

---

## 2. Redaktions-Diff (`crates/sm-core/src/diff.rs`)

Für den Redaktionsalltag, wenn Autoren überarbeitete Dateien ohne aktivierte Änderungsverfolgung zurückschicken:

* **Quelle:** Vergleicht das aktuelle Kapitel mittels **`similar`**-Crate (reines Rust, wort- und absatzgenau) gegen:
  1. einen vorhandenen Projekt-Snapshot aus `.snapshots/`, oder
  2. eine extern zurückgesandte Datei (`.typ` oder frisch importierte `.docx`).
* **Ansicht:** Aufgeräumter Side-by-Side- oder Inline-Diff im Overlay-Dialog mit Sprung-Buttons (*Nächste / Vorherige Änderung*) und Statistik (*+X eingefügt / −Y gelöscht*).
* **Übernahme in den Review-Fluss:** Ein Klick auf **`[Als Korrekturmarkierungen übernehmen]`** verwandelt die ausgewählten (oder alle) Abweichungen direkt in reguläre Prosa-Typst-Markierungen (`#ins[...]`, `#del[...]`, `#sub[alt][neu]`) — als einzelner CodeMirror-6-Undo-Schritt (`Strg+Z`). Danach läuft die Annahme ganz normal über den Lektorats-Tab (Spec 009).

---

## 3. Buch-Leuchttisch (Doppelseiten-Miniaturübersicht)

Damit man bei `#vollbild`, Vakatseiten, linkem/rechtem Kapitelbeginn und Kochbuch-Doppelseiten nie den Überblick verliert:

* **Schnelles Rendering via `sm-typst`:** Kompiliert das aktive Buch auf Klick in ein leichtgewichtiges Thumbnail-Set (kompakte SVG-/PNG-Vorschauen pro Seite, gecacht im Temporärordner, im Hintergrund ohne Blockieren der Schreibfläche).
* **Echte Doppelseiten-Ansicht:** Stellt Seite 1 allein rechts (Schmutztitel/Umschlag) und danach konsequent alle **geraden/ungeraden Paare (links | rechts)** nebeneinander auf einem ruhigen, zoombaren Leuchttisch-Overlay dar.
* **Sichtbare Satz-Helfer:**
  * Markiert **Vakatseiten** dezent mit einer feinen Diagonal-Kennzeichnung (`Vakat`).
  * Zeigt kleine Badges an Seiten mit `#vollbild` oder Kapitelstart (`← Links` / `→ Rechts`).
* **Klick-Sprung:** Ein Doppelklick auf eine Miniatur-Seite schließt den Leuchttisch und springt im Editor direkt in das zugehörige Kapitel.

---

## 4. Akzeptanzkriterien (Definition of Done)

- [ ] **Preflight-Scanner:** Erkennt Bild-DPI (inkl. Beschnitt), fehlende/ungenutzte Bilder, offene `#notiz(prio: "hoch")`/`#ins`/`#del`-Altlasten, tote `@`-Keys und fehlende Pflichtfelder in einem einzigen Durchlauf.
- [ ] **Verpacken:** Erzeugt eine saubere `.zip` mit PDF, `projekt.toml`, `literatur.bib`, `.csl`, nur genutzten Assets und `PREFLIGHT_BERICHT.txt`; Zip-Slip-/Pfad-Traversal-Schutz aktiv.
- [ ] **Redaktions-Diff:** Vergleicht gegen `.snapshots/` und externe `.typ`/`.docx`-Dateien und wandelt Unterschiede per `Strg+Z`-fähigem Schritt in `#ins`/`#del`/`#sub` um.
- [ ] **Buch-Leuchttisch:** Zeigt echte Doppelseiten (`links | rechts`), kennzeichnet Vakatseiten und springt per Doppelklick ins passende Kapitel.