# Spec 015: Quellen-Werkstatt (BibTeX, URL/DOI/ISBN), `stadtarchiv.csl` & SSRF-Schutz

**Status:** Bereit zur Umsetzung  
**Baut auf:** Spec 006 (`ResourceResolver`, `prosa_lexer.rs`), Spec 010 (Ressourcen-Downloader), Spec 013 (Buch-Bauplan & `hayagriva`-Staging)  
**Ziel:** Vollwertige, offline-fähige Quellen-Werkstatt am linken Rand auf Basis von `literatur.bib` (Formular ↔ Rohtext & Live-CSL-Vorschau), feste Integration von `stadtarchiv.csl` (inkl. Langversion & Archivalien-Zweig), SSRF-sicheres Opt-in-Abrufen von URLs/DOIs/ISBNs, ein 3-Schritt-Assistent zur Übernahme manueller Literaturverzeichnisse und Fußnoten in echtes BibTeX sowie eine wiederverwendbare `bib_hygiene`-Funktion für den Preflight (Spec 017).

---

## 1. Quellen-Werkstatt im linken Rand (`literatur.bib`)
Die Quellen-Werkstatt dockt als eigener Bereich am **linken Rand („Das Buch“)** neben Projekt und TaxoLang-Notizkasten an und lässt sich für längere Quellenarbeit als ruhiges Overlay maximieren.

### 1.1 BibTeX-Editor (Formular ↔ Rohtext)
* **Plaintext-First:** Arbeitet direkt auf `<projekt>/literatur.bib` (100 % UTF-8-Klartext). Unbekannte Sonderfelder bleiben beim Speichern verlustfrei erhalten.
* **Verlustfreier Umschalter:** Jeder Eintrag lässt sich jederzeit zwischen **Formular** und **Rohtext** (roher BibTeX-Block) umschalten.
* **Prominentes `shorttitle`-Feld:** Direkt unter dem Titel liegt in jeder Maske das Feld **Kurztitel (`shorttitle`)**, das von `stadtarchiv.csl` gezielt für Folgebelege (`Vorname Name: Kurztitel, (wie Anm. X), S. …`) ausgewertet wird.
* **Quellentyp-Masken (abgestimmt auf `stadtarchiv.csl`):**
  * **Buch (`@book`):** `author`, `title`, `shorttitle`, `publisher`, `year`, `address`, `isbn`
  * **Zeitschriftenaufsatz (`@article`):** `author`, `title`, `shorttitle`, `journal`, `volume`, `number`, `year`, `pages`, `doi`
  * **Sammelband / Jahrbuch (`@incollection`):** `author`, `title`, `shorttitle`, `editor`, `booktitle`, `address`, `year`, `pages`
  * **Internetquelle (`@online`):** `author`, `title`, `shorttitle`, `year`, `url`, `urldate` (ISO `YYYY-MM-DD`, wird im Stil als `(Abruf: TT.MM.JJJJ)` ausgegeben)
  * **Archivalie / Handschrift (`@misc` / CSL `manuscript`):** `title`, `shorttitle`, `archive` (Archiv), `archive_location` (Bestand), `call-number` (Signatur), `year`/`date`, `author` (optional)
* **Komfort-Funktionen:**
  * Automatischer, kollisionsfreier Zitierschlüssel-Generator (z. B. `mueller1825` oder `mueller_1825_dessau`).
  * **Live-CSL-Vorschau via `hayagriva`:** Zeigt unten im Editor in Echtzeit an, wie der Eintrag nach der aktuell im Projekt eingestellten `.csl`-Datei im Literaturverzeichnis erscheint.
  * **Direkt zitieren:** Ein Klick fügt `@schluessel` oder `#cite(<schluessel>, supplement: [S. ])` direkt an der Cursorposition im Manuskript ein.
  * **Live-Neuladen:** Nach jedem Speichern aktualisieren sich `@`-Autocomplete und CSL-Hover-Tooltips in CodeMirror 6 sofort ohne Neustart.

---

## 2. Eingebaute Hausstile (`assets/csl/`) & `hayagriva`-Referenztests
* **3-Ebenen-Auflösung:** Via `ResourceResolver` (Spec 006): `<projekt>/csl/` bzw. `<projekt>/` → `<data_dir>/csl/` → `assets/csl/`.
* **Fest an Bord (`assets/csl/`):**
  * `stadtarchiv.csl` (Kurzbeleg-Hausstil: Vollbeleg beim Erstzitat, `Ebd., (wie Anm. X)`, Folgebeleg mit `shorttitle`) — optional direkt als Standard im `jahrbuch.toml`-Preset.
  * `stadtarchiv_lang.csl` (Langversion des Hausstils).
* **Archivalien-Zweig (`manuscript`):** Beide Hausstile erhalten einen einheitlichen `<else-if type="manuscript">`-Zweig für Archiv, Bestand, Signatur, Titel und Datum.
* **Automatisierte `hayagriva`-Referenztests (`crates/sm-typst`):**
  * Prüfen `stadtarchiv.csl` und `stadtarchiv_lang.csl` automatisiert gegen ein kleines Test-Set: Erstbeleg, direkter Folgebeleg (`Ebd., (wie Anm. X), S. 200.`), späterer Folgebeleg mit `shorttitle`, Mehrfachautoren (` / ` sowie `et-al-min="4"`), `@online` mit `(Abruf: TT.MM.JJJJ)`, Archivalien (`manuscript`) sowie Literaturverzeichnis-Sortierung.

---

## 3. URL-to-Bib, DOI & ISBN (strikt Opt-in & SSRF-sicher)
Es erfolgen **niemals** automatische Netzwerkzugriffe im Hintergrund. Erst ein expliziter Klick auf **`[Abrufen]`** startet eine einzelne Anfrage aus dem Rust-Backend (`crates/sm-core/src/bib_fetch.rs`).

### 3.1 Harte Sicherheits-Schleuse (SSRF-Schutz & URL-Hygiene)
* **Strenge Schema-Whitelist:** Ausschließlich `https://` und `http://` sind zulässig. Alle anderen Schemata (`file://`, `ftp://`, `data:`, `javascript:`, lokale Pfade) werden sofort abgewiesen.
* **IP- & Netz-Blocklist (inkl. Redirect-Prüfung):** Vor dem Verbindungsaufbau löst Rust den Hostnamen per DNS auf und blockiert strikt:
  * Loopback (`127.0.0.0/8`, `::1`)
  * Private Netze (`10.0.0.0/8`, `172.16.0.0/12`, `192.168.0.0/16`, `fc00::/7`)
  * Link-Local (`169.254.0.0/16`, `fe80::/10`)
  * Weiterleitungen (maximal **3 Hops**) werden **bei jedem einzelnen Hop erneut** gegen diese Sperrliste geprüft.
* **URL-Hygiene:** Entfernt vor dem Abruf und vor dem Speichern im `url`-Feld automatisch Steuerzeichen, Leerzeichen sowie gängige Tracking-Parameter (`utm_*`, `fbclid`, `gclid`, `mc_cid`, `si`).
* **Ressourcen-Limits:** Festes Timeout (`10 s`), maximale Antwortgröße (`2 MB`), reines HTML-Text-Parsing im Backend ohne Skriptausführung.

### 3.2 Unterstützte Quellen
* **Web-URLs (`@online`):** Liest HTML-Metadaten (OpenGraph, Dublin Core, `citation_*`, `<title>`, Autor, Datum), erzeugt konsequent **`@online`** (damit der `webpage`-Zweig in `stadtarchiv.csl` sicher greift) und trägt automatisch das heutige `urldate` (`YYYY-MM-DD`) ein.
* **DOI (`10.xxxx/...`):** Ruft per Content Negotiation direkt den BibTeX-Datensatz von Crossref / DOI.org ab.
* **ISBN (`978-...`):** Fragt optional die Deutsche Nationalbibliothek (DNB) bzw. OpenLibrary ab.
* **BibTeX-Zwischenablage:** Übernimmt kopierte `@book{...}`-Blöcke (z. B. aus Zotero, Google Scholar oder Bibliothekskatalogen) direkt ins Formular, prüft Syntax/Umlaute und ergänzt fehlende Pflichtfelder.

---

## 4. Interaktiver 3-Schritt-Assistent: Fließtext-Literaturverzeichnis & Fußnoten → BibTeX
*(Zentrale Heimat für diese Funktion — der Dokument-Import in Spec 017 verweist direkt hierher.)*

Für eingesandte Beiträge mit manuell getipptem Literaturverzeichnis oder reinen Text-Fußnoten, um echtes `Ebd., (wie Anm. X)` über `hayagriva` zu ermöglichen:

1. **Text-Literaturverzeichnis einlesen:**
   * Der Nutzer markiert die manuelle Literaturliste am Kapitelende (oder wählt einen automatisch erkannten Abschnitt `== Literatur` / `== Quellen`) und klickt **`[In Quellen-Werkstatt einlesen]`**.
2. **Heuristisch zerlegen, prüfen & übernehmen:**
   * Rust zerlegt jeden Absatz/Listeneintrag offline in *Autor*, *Jahr*, *Titel*, *Ort/Verlag/Zeitschrift* sowie ggf. *DOI/ISBN/URL*, vergibt kollisionsfreie Schlüssel und prüft sofort auf **Dubletten** in `literatur.bib`. Nach kurzer Korrektur in der Vorschau-Tabelle werden die Einträge übernommen.
3. **Interaktiver Rückwärts-Abgleich (`[Fußnoten → Bib]`):**
   * Scannt alle `#footnote[...]` und Textverweise des Kapitels gegen `literatur.bib` (z. B. *„Vgl. Müller 1825, S. 42.“*).
   * Zeigt jeden Treffer einzeln mit Originaltext und genauem Ersetzungsvorschlag (inkl. erkannter Seitenzahl als `supplement`, z. B. `#cite(<mueller1825>, supplement: [S. 42])`).
   * **Kein Blindflug:** Bestätigung einzeln per **`[Ersetzen]`** oder **`[Überspringen]`** (gesammelt in einem einzigen `Strg+Z`-Schritt). Danach kann die alte manuelle Literaturliste sauber entfernt werden.

---

## 5. Quellen-Radar & wiederverwendbare `bib_hygiene`-Funktion
* **Verwendungs-Radar:** Zeigt zu jeder Quelle in `literatur.bib`, in welchen Kapiteln `@schluessel` (erkannt über `prosa_lexer.rs`) zitiert wird — inkl. Klick-Sprung zur exakten Textstelle.
* **Gemeinsame `bib_hygiene`-Funktion (`crates/sm-core/src/bib_hygiene.rs`):**
  * Prüft einmalig und wird in **Spec 017 (`preflight.rs`)** direkt wiederverwendet: doppelte Schlüssel, identische DOIs/ISBNs, sehr ähnliche Titel, fehlende Pflichtfelder (z. B. fehlendes `urldate` bei `@online`) sowie **tote `@`-Verweise** im Text.
* **Filter in der Quellen-Werkstatt:** *Alle* | *Im Text zitiert* | *Ungenutzt* | *Unvollständig*.

---

## Akzeptanzkriterien (Definition of Done)
- [ ] **BibTeX-Editor:** Formular-Masken (inkl. `shorttitle` & Archivalien), verlustfreier Formular↔Rohtext-Umschalter, Zitierschlüssel-Generator, Live-CSL-Vorschau via `hayagriva` und Direkt-Zitieren funktionieren zuverlässig.
- [ ] **Hausstile & Tests:** `stadtarchiv.csl` und `stadtarchiv_lang.csl` (inkl. `manuscript`-Zweig) liegen in `assets/csl/` und bestehen alle `hayagriva`-Referenztests (`cargo test`).
- [ ] **SSRF-Schutz:** Unit-Tests belegen, dass Nicht-HTTP(S)-Schemata, Loopback-/LAN-/Link-Local-IPs (auch nach Redirects) blockiert und Tracking-Parameter aus URLs entfernt werden; Web-URLs erzeugen stets `@online` mit `urldate`.
- [ ] **Literaturverzeichnis-/Fußnoten-Assistent:** Übernimmt manuelle Literaturlisten in `literatur.bib` und ersetzt passende Fußnoten-Verweise interaktiv ohne Blindflug (mit 1 Undo-Schritt).
- [ ] **Quellen-Radar & `bib_hygiene`:** Zeigt Verwendungen pro Kapitel, warnt vor Dubletten/toten `@`-Verweisen, aktualisiert `@`-Autocomplete sofort nach dem Speichern und liefert wiederverwendbare Befunde für `preflight.rs` (Spec 017).

---

## Explizite Nicht-Ziele für Spec 015
- Buchsatz-Einzüge (`hanging`, `#ohne-einzug`, `#einzug`) liegen bereits zentral in **Spec 013**.
