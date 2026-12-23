# Spec 002: Plugin-System (API v3.0), Externe Themes & Referenz-Plugins

## Ziel
Schreibmaschine RS wird über eine schlanke, Qt-freie **Plugin-API v3.0** (pures Vanilla JS, ohne Build-Schritt) und deklarative **Theme-Ordner** erweiterbar. Zwei eingebaute Referenz-Plugins (**Mikrotypografie** und **Mermaid-Diagramme**) beweisen, dass Laden, Befehlspalette, Overlay-Drawer, Editor-Widgets und Export-Hooks sauber zusammenspielen.

---

## 1. Datenordner, 2-Ebenen-Auflösung & Scanner (`crates/sm-core`, `app/src-tauri`)
- Zentraler, beschreibbarer Datenordner:
  - Standard: Plattform-AppData (`app_data_dir`).
  - Optionaler Portable-Modus: Liegt `portable.flag` neben der Executable (oder im Entwicklungs-Workspace), liegt der Datenordner in `./data/`.
- 2-Ebenen-Scan beim Start (Benutzerordner überschreibt Built-in bei gleicher `id`):
  - **Built-in:** `assets/themes/` und `assets/plugins/`
  - **Benutzer:** `<data_dir>/themes/` und `<data_dir>/plugins/`
- **Dateischema:**
  - `themes/<id>/theme.toml` + `style.css`
  - `plugins/<id>/plugin.toml` + `index.js`
- **Persistenz im Klartext (TOML):**
  - `<data_dir>/settings.toml` (`active_theme`, `plugin_states`)
  - `<data_dir>/plugin_configs/<id>.toml` (für Plugins transparent als JSON-Objekt les-/schreibbar)
- **Tauri-Commands:**
  - `list_themes` / `load_theme_css(id, persist?)`
  - `list_plugins` / `set_plugin_enabled(id, bool)`
  - `read_plugin_config(id)` / `write_plugin_config(id, json)`
  - `get_data_dir_info` / `read_project_chapters(path)`
- **Sicheres Plugin-Protokoll (`sm-plugin`):**
  - Custom Tauri URI-Scheme (`http://sm-plugin.localhost/<id>/<pfad>` unter Windows, `sm-plugin://localhost/<id>/<pfad>` sonst) mit striktem Path-Traversal-Schutz, korrekten MIME-Types und `Cache-Control: no-store`.
  - Ermöglicht echte ES-Module inkl. relativer Imports (`./mermaid.min.js`) ohne WebView2-`file://`-Sperre.

## 2. Deklarative Themes (Ohne Code)
- Bestehende Basis-Themes (*Papier Hell*, *Nacht*) liegen als Theme-Ordner unter `assets/themes/<id>/`.
- Live-Wechsel über den rechten Drawer oder die Befehlspalette (`Strg+P`) ohne Neustart.

## 3. Plugin-Loader & API v3.0 (`app/ui/src/plugin-api.js`)
- Dynamisches Laden aktivierter Plugins als ES-Module (`import(entry_url + "?v=" + nonce)`) mit vollständiger Fehler-Isolation: Ein defektes Plugin darf den Editor nicht blockieren, sondern erscheint mit Fehlerhinweis im Plugin-Manager und als dezente Statusmeldung.
- Jedes Plugin exportiert `register(ctx)` und optional `cleanup()`.
- **Schnittstellen auf `ctx`:**
  - `ctx.commands.register({ id, title, shortcut, run })` — Befehlspalette (`Strg+P`) & Tastenkürzel.
  - `ctx.ui.addDrawer({ id, side, label, mount(el) })` — eigener halbtransparenter Rand-Reiter (vertikale Reiter-Gruppe je Seite) als Overlay-Drawer.
  - `ctx.editor.getText()`, `setText(text)`, `getSelection()`, `insert(text)`, `replaceSelection(text)` — stabile CodeMirror-6-Fassade.
  - `ctx.editor.registerBlockWidget({ language, render(code, container) })` — ersetzt eingezäunte Codeblöcke (```` ```<lang> ````) bei inaktivem Cursor durch ein HTML/SVG-Widget (`StateField`).
  - `ctx.export.beforeCompile(async (job) => job)` — Vor-Export-Hook über alle Kapitel (`job.chapters`, `job.assets`).
  - `ctx.config.read()` / `ctx.config.write(obj)` — persistente Plugin-Konfiguration als TOML.
  - `ctx.on(event, cb)` — Events: `document:opened`, `document:saved`, `document:changed`.
  - `ctx.notify(message, isError?)` — dezente Statusmeldung.

## 4. Export-Staging ohne Projekt-Verschmutzung
- Generierte Export-Assets (z. B. `_sm_gen/mermaid_1.svg`) und transformierte Kapiteltexte landen niemals im Original-Manuskript oder Projektordner.
- `sm-core::compile_staged` schreibt alles in ein temporäres Staging-Verzeichnis (RAII-Cleanup nach Typst-Lauf).

## 5. Referenz-Plugins & Plugin-Manager
- **Plugin-Manager** (erreichbar über `Strg+P` oder den rechten Rand-Reiter „Plugins“): Listet erkannte Plugins, erlaubt Ein-/Ausschalten, zeigt Ladefehler und bietet „Plugins neu laden“.
- **Referenz-Plugin 1 (`assets/plugins/mikrotypografie/`):** Schmale geschützte Leerzeichen (`\u202F`) bei deutschen Abkürzungen und Einheiten, typografische Auslassungspunkte (`…`) und Mehrfachleerzeichen-Bereinigung; Codeblöcke bleiben unangetastet.
- **Referenz-Plugin 2 (`assets/plugins/mermaid/`):** Lokales Offline-Bundle `mermaid.min.js` mit `htmlLabels: false` (damit Typst echte SVG-`<text>`-Knoten statt `<foreignObject>` rendert), Live-SVG-Widget im Editor und SVG-Export via `beforeCompile` + `#figure(image(...))`.

---

## Akzeptanzkriterien (Definition of Done)
- [ ] `Strg+P` öffnet eine schnelle Befehlspalette mit Kern- und Plugin-Befehlen.
- [ ] Ein eigenes Theme im `themes/`-Ordner wird automatisch erkannt und live angewendet.
- [ ] Beide Referenz-Plugins werden dynamisch über `sm-plugin` geladen und lassen sich ohne Neustart deaktivieren/neu laden.
- [ ] Ein absichtlich defektes Test-Plugin verhindert nicht den Start der App.
- [ ] Ein Dokument mit einem ```` ```mermaid ````-Block zeigt im Editor das Diagramm als SVG und rendert es sauber in das exportierte Typst-PDF.

---

## Explizite Nicht-Ziele für Spec 002
- Noch keine interaktiven Bild- & Tabellen-Karten (`#bild`, `#bildreihe`, `#umfluss`, `#csv-tabelle`) — folgen in **Spec 003**.
- Noch kein `audio-core` / Tippgeräusche / 60-FPS-Mechanik-Overlay — folgen in **Spec 004**.
- Noch kein `taxolang`, `text_core` oder Whisper-Sidecar.
