# Spec 012: Lektorat Erweiterung — Kommavorschläge, Anführungszeichen & Zitate-Prüfer

**Status:** Bereit zur Umsetzung  
**Baut auf:** Spec 006 (`prosa_lexer.rs`), Spec 010 (`projekt.toml` / `// @sm`-Kaskade), Spec 011 (Lektorats-Drawer & Korrekturmarkierungen)  
**Ziel:** KI-freie 80/20-Kommavorschläge im Lektorats-Tab (mit sauberer Weiche für spätere KI-Regeln in Spec 021), mehrzeilenfeste Anführungszeichen mit 3-Stufen-Kaskade (Sprache → Projekt → Override) sowie ein interaktiver Redaktions- und Zitate-Prüfer inklusive Zitat-Anteil-Balken, kontrolliertem Kursivsetzen und Beleg-/Fußnoten-Hinweis.

---

## 1. 80/20-Interaktive Kommavorschläge (`crates/sm-core/src/comma_check.rs`)
Erweitert den rechten **Lektorats-Drawer** (Spec 011) um eine schnelle, zu 100 % offline laufende Komma-Prüfung mit konservativen Regeln (geringe Fehlalarm-Quote, hoher Alltags-Nutzen).

### 1.1 Konservative 80/20-Regeln (ohne KI)
* **Einleitende Nebensatz-Konjunktionen:** *weil, obwohl, obgleich, dass, damit, während, nachdem, bevor, sobald, falls, indem, sofern* (sofern davor kein Komma, kein Satzanfang und kein *und/oder* steht).
* **Infinitivgruppen mit Signalwort:** *um … zu*, *ohne … zu*, *statt/anstatt … zu*, *außer … zu*, *als … zu*.
* **Entgegensetzende Konjunktionen:** *aber, sondern, jedoch, allerdings, doch* (bei eindeutiger Satzgrenze).
* **Wörtliche Rede & Begleitsatz:** Prüft die Nahtstelle am Ende wörtlicher Rede (*„…“, sagte er* vs. *„…?“ fragte er*).
* **Einschübe & Anreden am Satzanfang:** *Ja, … / Nein, … / Ach, … / Übrigens, …*.
* **Typst-Schutz:** Nutzt `prosa_lexer.rs` (Spec 006) und überspringt konsequent Prosa-Typst-Befehle, Parameter, Kommentare, Codeblöcke und URLs.

### 1.2 Interaktive Bedienung & KI-Weiche
* **Darstellung:** Dezente türkise/blaue Punkt-Markierungen im Editor; im Lektorats-Tab listet jeder Treffer Kontext und kurze Begründung (z. B. *„Nebensatz mit ‚obwohl‘“*) mit den Aktionen **`[Komma setzen]`** und **`[Ignorieren]`**.
* **Einheitliches Datenformat für spätere KI (`text_core`, Spec 021):**
  ```rust
  pub struct CommaHint {
      pub start: usize,
      pub end: usize,
      pub rule_id: String,
      pub message: String,
      pub suggestion: String,
      pub source: HintSource, // RuleBased | Ai (vorbereitet für Spec 021)
  }
  ```

---

## 2. Anführungszeichen: 3-Stufen-Kaskade & Mehrzeilen-Zustandsautomat

### 2.1 3-Stufen-Kaskade (Sprache → Projekt → Override)
1. **Stufe 1 — Sprachweit (Standard):** Über `lang` greift automatisch der passende Stil:
   * `de` → `„…“` / `‚…‘`
   * `de-CH` → `«…»` / `‹…›`
   * `en` → `“…”` / `‘…’`
   * `fr` → `« … »`
2. **Stufe 2 — Projektweit (`projekt.toml`):** Überschreibt den Sprachstandard für das gesamte Buch:
   ```toml
   [typography]
   quotes = "de-guillemets"       # "de-standard" | "de-guillemets" | "ch-guillemets" | "en" | "fr" | "custom"
   italicize_quote_marks = false  # Ob Anführungszeichen beim Kursivsetzen mit kursiv stehen
   ```
3. **Stufe 3 — Lokaler Override:**
   * Lose Einzeldateien über den Kopf-Kommentar (Spec 010): `// @sm quotes="de-guillemets"`.
   * Fremdsprachige Passagen im Text über `#lang("en")[...]` (im PDF-Export schaltet `universal.typ` für diesen Block automatisch um).
   * Beim Tippen lässt sich ein gerades `"` jederzeit per `Strg+Z` als bewusste Ausnahme stehen lassen.

### 2.2 Echter Dokument-Zustandsautomat (Lösung des Mehrzeilen-Problems)
Statt zeilenweiser Regex-Prüfungen scannt ein Prosa-Typst-Zustandsautomat (in Rust `crates/sm-core/src/quotes.rs` auf Basis von `prosa_lexer.rs`, sowie als CodeMirror-6-`StateField`) das **gesamte Dokument vom Anfang bis zum Ende**:
* **Mehrzeilige & mehrabsätzige Zitate:** Der Öffnungs-/Schließzustand bleibt über beliebig viele Zeilen und Absätze stabil erhalten. Fehlt ein schließendes Zeichen, zeigt der Prüfer exakt die zugehörige Öffnungsstelle (auch wenn sie 20 Zeilen weiter oben liegt).
* **Typst-Parameter-Schutz:** Gerade `"` innerhalb von Typst-Aufrufen (`#bild("...")`, `#reg("...")`, `#anker("...")`), Kommentaren und Codeblöcken werden strikt ignoriert.
* **Kontext-Tippen:** Setzt beim Tippen automatisch das korrekte öffnende oder schließende Zeichen (inkl. verschachtelter halber Anführungszeichen `‚…‘` / `›…‹`).
* **1-Klick-Projekt-Umstellung:** Im Lektorats-Tab findet ein Umwandler gemischte oder reinkopierte Stile im gesamten Projekt und stellt sie auf Wunsch mit Vorschau-Liste verlustfrei um (z. B. `„…“` → `»…«`).
* **Export-Absicherung:** `universal.typ` setzt `#set smartquote(quotes: ...)` passend zur Projekteinstellung, sodass selbst vereinzelte gerade `"` im Fließtext sauber gesetzt werden.

---

## 3. Interaktiver Zitate- & Beleg-Prüfer (Redaktions-Werkzeug)
Auf Basis der vom Zustandsautomaten erkannten Zitate bietet der rechte **Lektorats-Drawer** einen eigenen Sub-Tab **Zitate & Belege**.

### 3.1 Zitat-Anteil-Balken (Redaktions-Waage)
* Zeigt ganz oben kompakt die Statistik für das aktive Kapitel:
  * *Beispiel:* `14 Zitate · 840 von 2.100 Wörtern (40 % Zitat-Anteil)`
* Überschreitet der Anteil einen konfigurierbaren Schwellenwert (Standard: `30 %`), färbt sich der Balken dezent bernsteinfarben.

### 3.2 Filter & Visuelle Hervorhebung
* **Mindestlänge:** Standardmäßig **ab 3 Wörtern** (per Regler auf *Alle* umstellbar), um ironische Einzelbegriffe (*das „neue“ Rathaus*) sofort auszublenden.
* **Status-Filter:** *Alle* | *Nicht kursiv* | *Ohne Beleg/Fußnote*.
* **Schalter „Zitate im Text hervorheben“:** Legt vorübergehend einen zarten Farbschimmer über alle erkannten Zitate im Editor für den schnellen optischen Gesamteindruck.

### 3.3 Kontrolliertes Kursivsetzen (mit Sicherheitsnetz)
Jeder Treffer zeigt Textanfang, Wortanzahl und Status-Badges (`Nicht kursiv`, `⚠ Kein Beleg`):
* **Einzeln per Klick (`[Kursiv]`):** Formatiert genau dieses Zitat kursiv (respektiert `italicize_quote_marks` aus `projekt.toml`; mehrabsätzige Zitate werden sauber über `#emph[...]` oder absatzweise formatiert).
* **Auswahl-Sammelaktion:** Checkbox pro Zeile (ironische Begriffe oder Werktitel abwählbar) + Button **`[Ausgewählte kursiv setzen]`** als ein einziger, per `Strg+Z` rückgängig machbarer Schritt.

### 3.4 Fußnoten- & Quellen-Hinweis (bewusst **ohne** 1-Klick-Automatik)
* Prüft direkt hinter dem schließenden Anführungszeichen (tolerant bis zum Satzende) auf `#footnote[...]` oder einen `@zitat`-Schlüssel.
* Fehlt beides, erscheint ausschließlich ein Hinweis (`⚠ Kein Beleg`) — **niemals** eine automatische Änderung.
* **Drei sichere Handgriffe pro Treffer:**
  1. **`[→ Springen]`:** Springt exakt an die Textstelle im Editor.
  2. **`[💬 Beleg anfordern]` (Synergie mit Spec 011):** Fügt eine rote Korrektur-Blase `#notiz(prio: "hoch")[Quellenbeleg fehlt]` direkt am Zitatende ein (erscheint in der `/ebook`-Korrekturfahne sofort sichtbar für den Autor).
  3. **`[+ Fußnote]` / `[Ignorieren]`:** Fügt ein leeres `#footnote[]` mit dem Cursor in den Klammern ein oder blendet den Treffer aus (z. B. bei wörtlicher Rede).

---

## Akzeptanzkriterien (Definition of Done)
- [ ] **80/20-Kommavorschläge:** Erkennt die konservativen Komma-Regeln zuverlässig, ignoriert Typst-Syntax und bietet `[Komma setzen]` / `[Ignorieren]` im Lektorats-Tab; Datenstruktur ist für `HintSource::Ai` (Spec 021) vorbereitet.
- [ ] **Anführungszeichen-Kaskade:** Sprachstandard, `projekt.toml` und lokale Overrides (`// @sm ...`, `#lang("...")`) greifen sauber ineinander; `universal.typ` übernimmt den Stil über `smartquote`.
- [ ] **Mehrzeilen-Zustandsautomat:** Erkennt mehrzeilige und mehrabsätzige Zitate fehlerfrei, meldet fehlende schließende Zeichen an der exakten Öffnungsstelle und fasst `"` in Typst-Parametern niemals an.
- [ ] **Zitate-Prüfer:** Zitat-Anteil-Balken, Mindestlängen-Filter (Standard ≥ 3 Wörter), Text-Hervorhebung sowie einzelnes und Checkbox-basiertes Kursivsetzen (1 Undo-Schritt) funktionieren zuverlässig.
- [ ] **Beleg-Prüfung:** Erkennt fehlende `#footnote[...]` / `@zitat`-Belege ohne automatische Änderung und bietet `[→ Springen]`, `[💬 Beleg anfordern]` (`#notiz(prio: "hoch")`), `[+ Fußnote]` und `[Ignorieren]`.

---

## Explizite Nicht-Ziele für Spec 012
- KI-Kommaregeln (`HintSource::Ai`) folgen in **Spec 021**.
