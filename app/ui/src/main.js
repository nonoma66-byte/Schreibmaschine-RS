import {
  exportPdf,
  getDataDirInfo,
  isTauriRuntime,
  listPlugins,
  listPresets,
  listThemes,
  loadThemeCss,
  openManuscriptFile,
  openProjectFolder,
  pickOpenFile,
  pickProjectDir,
  pickSaveFile,
  pickSavePdf,
  readPluginConfig,
  readProjectChapters,
  saveManuscriptFile,
  setPluginEnabled,
  writePluginConfig,
} from "./api/tauri.js";
import { createBlockWidgetRegistry } from "./editor/blockWidgets.js";
import {
  createEditorFacade,
  createProsaEditor,
  refreshEditorBlockWidgets,
  replaceEditorContent,
} from "./editor/editor.js";
import { createPluginHost } from "./plugin-api.js";
import { setupCommandPalette } from "./ui/commandPalette.js";
import { setupDrawers } from "./ui/drawers.js";

const WELCOME_TEXT = `= Willkommen in Schreibmaschine RS

Hier steht nichts zwischen dir und deinem Text: ein ruhiges Blatt Papier, gedämpftes Licht und reines *Prosa-Typst* im UTF-8-Klartext.

== So startest du

- Drücke _Strg+P_ für die Befehlspalette (Kern- und Plugin-Befehle).
- Fahre an den *linken Rand* (Reiter _Projekt_), um eine Datei oder ein Projekt zu öffnen.
- Fahre an den *rechten Rand* (Reiter _Export_ oder _Plugins_), um Themes, Presets und Erweiterungen zu steuern.
- Mit _Strg+Umschalt+M_ prüft das *Mikrotypografie*-Plugin z. B. Abkürzungen und Einheiten wie 120 mm ...

\`\`\`mermaid
flowchart LR
    A[Idee] --> B[Entwurf]
    B --> C[PDF-Satz]
\`\`\`
`;

const state = {
  filePath: null,
  fileName: "Unbenannt.typ",
  dirty: false,
  project: null,
  presets: [],
  selectedPresetId: null,
  themes: [],
  activeThemeId: "papier-hell",
};

let toastTimer = null;
let docChangedTimer = null;
let editorView = null;
let blockWidgetRegistry = null;
let drawers = null;
let pluginHost = null;
let palette = null;

function showToast(message, isError = false) {
  const el = document.getElementById("toast");
  el.textContent = message;
  el.classList.toggle("is-error", isError);
  el.hidden = false;
  if (toastTimer) clearTimeout(toastTimer);
  toastTimer = setTimeout(
    () => {
      el.hidden = true;
    },
    isError ? 6000 : 3500,
  );
}

function updateDocIndicator() {
  document.getElementById("doc-name").textContent = state.fileName;
  document.getElementById("doc-dirty").hidden = !state.dirty;
}

function renderThemeSelect() {
  const select = document.getElementById("theme-select");
  const desc = document.getElementById("theme-description");
  select.innerHTML = "";

  for (const theme of state.themes) {
    const opt = document.createElement("option");
    opt.value = theme.id;
    opt.textContent = theme.source === "user" ? `${theme.name} (Benutzer)` : theme.name;
    select.appendChild(opt);
  }

  select.value = state.activeThemeId;
  const active = state.themes.find((t) => t.id === state.activeThemeId);
  desc.textContent = active?.description || "";
}

async function applyThemeById(themeId, persist = true) {
  if (!isTauriRuntime()) {
    state.activeThemeId = themeId;
    renderThemeSelect();
    return;
  }

  try {
    const css = await loadThemeCss(themeId, persist);
    document.getElementById("sm-active-theme").textContent = css;
    state.activeThemeId = themeId;
    renderThemeSelect();
  } catch (err) {
    showToast(`Theme '${themeId}' konnte nicht geladen werden: ${err}`, true);
  }
}

async function loadInitialThemes() {
  if (!isTauriRuntime()) {
    state.themes = [
      { id: "papier-hell", name: "Papier Hell", description: "Standard-Fallback im Browser." },
    ];
    state.activeThemeId = "papier-hell";
    renderThemeSelect();
    return;
  }

  try {
    const data = await listThemes();
    state.themes = data.themes || [];
    state.activeThemeId = data.active_theme || "papier-hell";
    renderThemeSelect();
    await applyThemeById(state.activeThemeId, false);
  } catch (err) {
    showToast(`Themes konnten nicht geladen werden: ${err}`, true);
  }
}

function renderChapterList() {
  const metaBox = document.getElementById("project-meta");
  const titleEl = document.getElementById("project-title");
  const authorEl = document.getElementById("project-author");
  const listEl = document.getElementById("chapter-list");
  const scopeSection = document.getElementById("export-scope-section");

  listEl.innerHTML = "";

  if (state.project) {
    metaBox.hidden = false;
    scopeSection.hidden = false;
    titleEl.textContent = state.project.meta.title || "Projekt";
    authorEl.textContent = state.project.meta.author || "";

    for (const ch of state.project.chapters) {
      const li = document.createElement("li");
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "chapter-item";
      btn.classList.toggle("is-active", ch.path === state.filePath);

      const main = document.createElement("span");
      main.textContent = ch.title;
      const sub = document.createElement("span");
      sub.className = "chapter-item-sub";
      sub.textContent = ch.file;

      btn.append(main, sub);
      btn.addEventListener("click", () => handleOpenSpecificFile(ch.path));
      li.append(btn);
      listEl.appendChild(li);
    }
  } else {
    metaBox.hidden = true;
    scopeSection.hidden = true;

    const li = document.createElement("li");
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "chapter-item is-active";
    const main = document.createElement("span");
    main.textContent = state.fileName;
    const sub = document.createElement("span");
    sub.className = "chapter-item-sub";
    sub.textContent = state.filePath || "Noch nicht gespeichert";
    btn.append(main, sub);
    li.append(btn);
    listEl.appendChild(li);
  }
}

function renderPluginList() {
  const listEl = document.getElementById("plugin-list");
  listEl.innerHTML = "";
  const plugins = pluginHost.getPluginStates();

  if (plugins.length === 0) {
    const empty = document.createElement("li");
    empty.className = "field-hint";
    empty.textContent = "Keine Plugins gefunden.";
    listEl.appendChild(empty);
    return;
  }

  for (const p of plugins) {
    const li = document.createElement("li");
    li.className = "plugin-card";

    const head = document.createElement("div");
    head.className = "plugin-card-head";

    const title = document.createElement("span");
    title.className = "plugin-card-title";
    title.textContent = p.name;

    const toggleLabel = document.createElement("label");
    toggleLabel.className = "plugin-toggle";
    const checkbox = document.createElement("input");
    checkbox.type = "checkbox";
    checkbox.checked = Boolean(p.enabled);
    checkbox.addEventListener("change", async () => {
      try {
        await setPluginEnabled(p.id, checkbox.checked);
        await reloadPlugins();
        showToast(`${p.name} ${checkbox.checked ? "aktiviert" : "deaktiviert"}.`);
      } catch (err) {
        checkbox.checked = !checkbox.checked;
        showToast(`Plugin-Status konnte nicht gespeichert werden: ${err}`, true);
      }
    });
    const toggleTxt = document.createElement("span");
    toggleTxt.textContent = p.enabled ? "Aktiv" : "Aus";
    toggleLabel.append(checkbox, toggleTxt);
    head.append(title, toggleLabel);

    const badges = document.createElement("div");
    badges.className = "plugin-card-badges";
    badges.textContent = `v${p.version} · ${p.source === "user" ? "Benutzer" : "Built-in"}`;

    li.append(head, badges);

    if (p.description) {
      const desc = document.createElement("p");
      desc.className = "plugin-card-desc";
      desc.textContent = p.description;
      li.appendChild(desc);
    }

    if (p.error) {
      const errEl = document.createElement("div");
      errEl.className = "plugin-card-error";
      errEl.textContent = `Ladefehler: ${p.error}`;
      li.appendChild(errEl);
    }

    listEl.appendChild(li);
  }
}

async function reloadPlugins() {
  await pluginHost.reloadAll();
  renderPluginList();
  refreshEditorBlockWidgets(editorView);
}

async function loadDataDirInfo() {
  const el = document.getElementById("data-dir-info");
  if (!isTauriRuntime()) {
    el.textContent = "Browser-Vorschau (ohne Tauri-Backend)";
    return;
  }
  try {
    const info = await getDataDirInfo();
    const mode = info.portable ? "Portable" : "AppData";
    el.textContent = `Datenordner (${mode}): ${info.path}`;
  } catch {
    el.textContent = "";
  }
}

function populatePresetSelect() {
  const select = document.getElementById("preset-select");
  select.innerHTML = "";

  if (state.presets.length === 0) {
    const opt = document.createElement("option");
    opt.value = "";
    opt.textContent = "Keine Presets gefunden";
    select.append(opt);
    return;
  }

  for (const preset of state.presets) {
    const opt = document.createElement("option");
    opt.value = preset.id;
    opt.textContent = preset.name;
    select.append(opt);
  }

  if (!state.selectedPresetId || !state.presets.some((p) => p.id === state.selectedPresetId)) {
    state.selectedPresetId = state.presets[0].id;
  }
  select.value = state.selectedPresetId;
  applyPresetDefaultsToForm(getSelectedPreset());
}

function getSelectedPreset() {
  return state.presets.find((p) => p.id === state.selectedPresetId) || null;
}

function applyPresetDefaultsToForm(preset) {
  const desc = document.getElementById("preset-description");
  if (!preset) {
    desc.textContent = "";
    return;
  }
  desc.textContent = preset.description || "";
  document.getElementById("opt-font-size").value = String(preset.typography.font_size_pt);
  document.getElementById("opt-chapter-start").value = preset.structure.chapter_start;
  document.getElementById("opt-header-mode").value = preset.headers.header_mode;
  document.getElementById("opt-justify").checked = Boolean(preset.typography.justify);
  document.getElementById("opt-two-sided").checked = Boolean(preset.page.two_sided);
}

function handleNewFile() {
  state.filePath = null;
  state.fileName = "Unbenannt.typ";
  state.dirty = false;
  replaceEditorContent(editorView, "");
  updateDocIndicator();
  renderChapterList();
  editorView.focus();
  pluginHost.emit("document:opened", { path: null, name: state.fileName, content: "" });
  showToast("Neues Dokument angelegt.");
}

async function handleOpenSpecificFile(path) {
  if (!isTauriRuntime()) {
    showToast("Dateizugriff ist nur in der Desktop-App (Tauri) verfügbar.", true);
    return;
  }
  try {
    const opened = await openManuscriptFile(path);
    state.filePath = opened.path;
    state.fileName = opened.name;
    state.dirty = false;
    replaceEditorContent(editorView, opened.content);
    updateDocIndicator();
    renderChapterList();
    editorView.focus();
    pluginHost.emit("document:opened", {
      path: opened.path,
      name: opened.name,
      content: opened.content,
    });
    showToast(`Geöffnet: ${opened.name}`);
  } catch (err) {
    showToast(`Fehler beim Öffnen: ${err}`, true);
  }
}

async function handleOpenFile() {
  const path = await pickOpenFile();
  if (!path) return;
  state.project = null;
  await handleOpenSpecificFile(path);
}

async function handleOpenProject() {
  const dir = await pickProjectDir();
  if (!dir) return;
  try {
    const project = await openProjectFolder(dir);
    state.project = project;

    if (
      project.meta.default_preset &&
      state.presets.some((p) => p.id === project.meta.default_preset)
    ) {
      state.selectedPresetId = project.meta.default_preset;
      document.getElementById("preset-select").value = state.selectedPresetId;
      applyPresetDefaultsToForm(getSelectedPreset());
    }

    if (project.chapters.length > 0) {
      await handleOpenSpecificFile(project.chapters[0].path);
    } else {
      renderChapterList();
    }
    showToast(`Projekt geöffnet: ${project.meta.title}`);
  } catch (err) {
    showToast(`Projekt konnte nicht geöffnet werden: ${err}`, true);
  }
}

async function handleSaveFile() {
  if (!isTauriRuntime()) {
    showToast("Speichern ist nur in der Desktop-App (Tauri) verfügbar.", true);
    return;
  }

  let targetPath = state.filePath;
  if (!targetPath) {
    targetPath = await pickSaveFile(state.fileName);
    if (!targetPath) return;
  }

  try {
    const content = editorView.state.doc.toString();
    await saveManuscriptFile(targetPath, content);
    state.filePath = targetPath;
    state.fileName = targetPath.split(/[\\/]/).pop() || targetPath;
    state.dirty = false;
    updateDocIndicator();
    renderChapterList();
    pluginHost.emit("document:saved", {
      path: targetPath,
      name: state.fileName,
      content,
    });
    showToast(`Gespeichert: ${state.fileName}`);
  } catch (err) {
    showToast(`Fehler beim Speichern: ${err}`, true);
  }
}

async function handleExportPdf() {
  if (!isTauriRuntime()) {
    showToast("PDF-Export ist nur in der Desktop-App (Tauri) verfügbar.", true);
    return;
  }

  const preset = getSelectedPreset();
  if (!preset) {
    showToast("Kein Layout-Preset ausgewählt.", true);
    return;
  }

  const scope = state.project ? document.getElementById("export-scope").value : "current";
  const baseName =
    scope === "project" && state.project?.meta.title
      ? state.project.meta.title.replace(/[^\p{L}\p{N}_-]+/gu, "_")
      : state.fileName.replace(/\.typ$/i, "");
  const outputPdf = await pickSavePdf(`${baseName}_${preset.id}.pdf`);
  if (!outputPdf) return;

  const btn = document.getElementById("btn-export-pdf");
  btn.disabled = true;
  btn.textContent = "Exportiere…";

  try {
    const fontSizeVal = parseFloat(document.getElementById("opt-font-size").value);
    const overrides = {
      font_size_pt: Number.isFinite(fontSizeVal) ? fontSizeVal : undefined,
      chapter_start: document.getElementById("opt-chapter-start").value,
      header_mode: document.getElementById("opt-header-mode").value,
      justify: document.getElementById("opt-justify").checked,
      two_sided: document.getElementById("opt-two-sided").checked,
      title:
        scope === "project" ? state.project?.meta.title : state.fileName.replace(/\.typ$/i, ""),
    };

    // Alle Kapitel für Plugin-`beforeCompile`-Hooks sammeln (Originaldateien bleiben unberührt)
    let jobChapters = [];
    if (scope === "project" && state.project?.manifest_path) {
      const loadedChapters = await readProjectChapters(state.project.manifest_path);
      jobChapters = loadedChapters.map((ch) => ({
        title: ch.title,
        file: ch.file,
        content: ch.content,
      }));
    } else {
      jobChapters = [
        {
          title: state.fileName.replace(/\.typ$/i, ""),
          file: "manuscript.typ",
          content: editorView.state.doc.toString(),
        },
      ];
    }

    const job = await pluginHost.runBeforeCompile({
      scope,
      presetId: preset.id,
      chapters: jobChapters,
      assets: {},
      overrides,
    });

    const hasAssets = job.assets && Object.keys(job.assets).length > 0;
    const request = {
      preset_id: preset.id,
      output_pdf: outputPdf,
      scope,
      project_path: scope === "project" ? state.project?.manifest_path : null,
      file_path: scope === "current" ? state.filePath : null,
      content: scope === "current" ? job.chapters[0]?.content ?? "" : null,
      staged_chapters: hasAssets
        ? job.chapters.map((ch) => ({ file: ch.file, content: ch.content }))
        : null,
      generated_assets: hasAssets ? job.assets : null,
      overrides: job.overrides || overrides,
    };

    const res = await exportPdf(request);
    const outName = res.output_pdf.split(/[\\/]/).pop() || res.output_pdf;
    if (res.warnings && res.warnings.length > 0) {
      showToast(`PDF erstellt (${outName}) — ${res.warnings.length} Hinweis(e).`);
    } else {
      showToast(`PDF erstellt: ${outName}`);
    }
  } catch (err) {
    showToast(`Export fehlgeschlagen: ${err}`, true);
  } finally {
    btn.disabled = false;
    btn.textContent = "Als PDF exportieren…";
  }
}

async function loadInitialPresets() {
  if (!isTauriRuntime()) {
    state.presets = [
      {
        id: "taschenbuch",
        name: "Taschenbuch (120×190 mm)",
        description: "Browser-Vorschau ohne Tauri-Backend.",
        page: { two_sided: true },
        typography: { font_size_pt: 10.5, justify: true },
        structure: { chapter_start: "right" },
        headers: { header_mode: "section" },
      },
      {
        id: "artikel_a4",
        name: "Artikel (DIN A4)",
        description: "Browser-Vorschau ohne Tauri-Backend.",
        page: { two_sided: false },
        typography: { font_size_pt: 11.0, justify: true },
        structure: { chapter_start: "flow" },
        headers: { header_mode: "none" },
      },
    ];
    populatePresetSelect();
    return;
  }

  try {
    state.presets = await listPresets();
    populatePresetSelect();
  } catch (err) {
    showToast(`Presets konnten nicht geladen werden: ${err}`, true);
  }
}

function registerCoreCommands() {
  pluginHost.registerCoreCommand({
    id: "core.newFile",
    title: "Neues Dokument",
    run: handleNewFile,
  });
  pluginHost.registerCoreCommand({
    id: "core.openFile",
    title: "Datei öffnen…",
    shortcut: "Mod-O",
    run: handleOpenFile,
  });
  pluginHost.registerCoreCommand({
    id: "core.openProject",
    title: "Projekt öffnen…",
    run: handleOpenProject,
  });
  pluginHost.registerCoreCommand({
    id: "core.saveFile",
    title: "Speichern",
    shortcut: "Mod-S",
    run: handleSaveFile,
  });
  pluginHost.registerCoreCommand({
    id: "core.exportPdf",
    title: "Als PDF exportieren…",
    run: handleExportPdf,
  });
  pluginHost.registerCoreCommand({
    id: "core.openPlugins",
    title: "Plugins verwalten",
    run: () => drawers.open("plugins"),
  });
  pluginHost.registerCoreCommand({
    id: "core.reloadPlugins",
    title: "Plugins neu laden",
    run: async () => {
      await reloadPlugins();
      showToast("Plugins neu geladen.");
    },
  });
}

function registerThemeCommands() {
  for (const theme of state.themes) {
    pluginHost.registerCoreCommand({
      id: `theme.${theme.id}`,
      title: `Theme: ${theme.name}`,
      source: "Theme",
      run: () => applyThemeById(theme.id, true),
    });
  }
}

async function init() {
  blockWidgetRegistry = createBlockWidgetRegistry(() => {
    refreshEditorBlockWidgets(editorView);
  });

  editorView = createProsaEditor({
    parent: document.getElementById("editor-host"),
    initialContent: WELCOME_TEXT,
    blockWidgetRegistry,
    onChange: (text) => {
      if (!state.dirty) {
        state.dirty = true;
        updateDocIndicator();
      }
      if (docChangedTimer) clearTimeout(docChangedTimer);
      docChangedTimer = setTimeout(() => {
        pluginHost?.emit("document:changed", {
          path: state.filePath,
          name: state.fileName,
          content: text,
        });
      }, 250);
    },
    onSave: handleSaveFile,
    onOpen: handleOpenFile,
    onOpenPalette: () => palette?.toggle(),
  });

  drawers = setupDrawers({
    onCloseFocus: () => editorView.focus(),
  });

  pluginHost = createPluginHost({
    createEditorFacade: (track) => createEditorFacade(editorView, blockWidgetRegistry, track),
    drawers,
    notify: showToast,
    configStore: {
      read: (id) => (isTauriRuntime() ? readPluginConfig(id) : Promise.resolve({})),
      write: (id, cfg) => (isTauriRuntime() ? writePluginConfig(id, cfg) : Promise.resolve()),
    },
    listPluginsFn: () => (isTauriRuntime() ? listPlugins() : Promise.resolve([])),
  });

  palette = setupCommandPalette({
    getCommands: () => pluginHost.listAllCommands(),
    onCloseFocus: () => editorView.focus(),
  });

  pluginHost.attachShortcutListener();
  registerCoreCommands();

  document.addEventListener("keydown", (event) => {
    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "p") {
      event.preventDefault();
      palette.toggle();
    }
  });

  document.getElementById("btn-new-file").addEventListener("click", handleNewFile);
  document.getElementById("btn-save-file").addEventListener("click", handleSaveFile);
  document.getElementById("btn-open-file").addEventListener("click", handleOpenFile);
  document.getElementById("btn-open-project").addEventListener("click", handleOpenProject);
  document.getElementById("btn-export-pdf").addEventListener("click", handleExportPdf);
  document.getElementById("btn-open-palette").addEventListener("click", () => palette.open());
  document.getElementById("btn-reload-plugins").addEventListener("click", async () => {
    await reloadPlugins();
    showToast("Plugins neu geladen.");
  });

  document.getElementById("preset-select").addEventListener("change", (event) => {
    state.selectedPresetId = event.target.value;
    applyPresetDefaultsToForm(getSelectedPreset());
  });

  document.getElementById("theme-select").addEventListener("change", (event) => {
    applyThemeById(event.target.value, true);
  });

  updateDocIndicator();
  renderChapterList();

  await Promise.all([loadInitialPresets(), loadInitialThemes(), loadDataDirInfo()]);
  registerThemeCommands();
  await reloadPlugins();
}

init();
