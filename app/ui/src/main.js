import { getCurrentWebview } from "@tauri-apps/api/webview";

import {
  exportPdf,
  getAssetBaseUrl,
  getDataDirInfo,
  importCsv,
  importImage,
  isTauriRuntime,
  listPlugins,
  listPresets,
  listThemes,
  loadThemeCss,
  openManuscriptFile,
  openProjectFolder,
  pickCsvFile,
  pickImageFiles,
  pickOpenFile,
  pickProjectDir,
  pickSaveFile,
  pickSavePdf,
  readCsvFull,
  readCsvPreview,
  readPluginConfig,
  readProjectChapters,
  saveManuscriptFile,
  setPluginEnabled,
  writeCsvFull,
  writePluginConfig,
} from "./api/tauri.js";
import { createBlockWidgetRegistry } from "./editor/blockWidgets.js";
import {
  createEditorFacade,
  createProsaEditor,
  insertAtCursor,
  refreshEditorBlockWidgets,
  refreshInteractiveCards,
  replaceEditorContent,
} from "./editor/editor.js";
import {
  serializeBild,
  serializeBildreihe,
  serializeCsvTabelle,
  serializeTable,
} from "./editor/prosaBlocks.js";
import { createPluginHost } from "./plugin-api.js";
import { setupCommandPalette } from "./ui/commandPalette.js";
import { setupCsvModal } from "./ui/csvModal.js";
import { setupDrawers } from "./ui/drawers.js";
import { setupPageGuides } from "./ui/pageGuides.js";

const IMAGE_EXTS = new Set(["png", "jpg", "jpeg", "webp", "svg"]);
const CSV_EXTS = new Set(["csv", "tsv"]);

const WELCOME_TEXT = `= Willkommen in Schreibmaschine RS

Hier steht nichts zwischen dir und deinem Text: ein ruhiges Blatt Papier, gedämpftes Licht und reines *Prosa-Typst* im UTF-8-Klartext.

== So startest du

- Drücke _Strg+P_ für die Befehlspalette (Kern- und Plugin-Befehle).
- Ziehe ein Bild oder eine CSV-Datei direkt aufs Papier (oder nutze _Strg+Alt+B_).
- Fahre an den *linken Rand* (Reiter _Projekt_), um eine Datei oder ein Projekt zu öffnen.
- Fahre an den *rechten Rand* (Reiter _Export_ oder _Plugins_), um Themes, Presets und Erweiterungen zu steuern.
- Mit _Strg+Umschalt+M_ prüft das *Mikrotypografie*-Plugin z. B. Abkürzungen und Einheiten wie 120 mm ...

#table(
  columns: 2,
  [*Baustein*], [*Zweck*],
  [Bild / Reihe / Umfluss], [Interaktive Karten ohne Layout-Code],
  [CSV-Tabelle], [Externe Daten sauber verknüpfen],
)
`;

const state = {
  filePath: null,
  fileDir: null,
  fileName: "Unbenannt.typ",
  dirty: false,
  project: null,
  presets: [],
  selectedPresetId: null,
  themes: [],
  activeThemeId: "papier-hell",
  assetBaseUrl: "",
};

let toastTimer = null;
let docChangedTimer = null;
let editorView = null;
let blockWidgetRegistry = null;
let drawers = null;
let pluginHost = null;
let palette = null;
let csvModal = null;
let pendingPasteTable = null;

function getActiveProjectDir() {
  if (state.project?.root_dir) return state.project.root_dir;
  if (state.fileDir) return state.fileDir;
  if (state.filePath) {
    const idx = Math.max(state.filePath.lastIndexOf("\\"), state.filePath.lastIndexOf("/"));
    if (idx > 0) return state.filePath.slice(0, idx);
  }
  return null;
}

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
    let styleEl = document.getElementById("sm-active-theme");
    if (!styleEl) {
      styleEl = document.createElement("style");
      styleEl.id = "sm-active-theme";
    }
    styleEl.textContent = css;
    // Sicherstellen, dass das aktive Theme immer NACH dem gebündelten Fallback-CSS steht
    document.head.appendChild(styleEl);
    document.documentElement.setAttribute("data-theme", themeId);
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

async function ensureActiveProjectDir() {
  const existing = getActiveProjectDir();
  if (existing) return existing;
  showToast("Bitte speichere das Dokument zuerst, damit bilder/ bzw. daten/ angelegt werden können.", true);
  return null;
}

async function pickAndImportImages(multiple = false) {
  if (!isTauriRuntime()) {
    showToast("Bildimport ist nur in der Desktop-App verfügbar.", true);
    return [];
  }
  const projectDir = await ensureActiveProjectDir();
  if (!projectDir) return [];
  const files = await pickImageFiles({ multiple });
  if (!files || files.length === 0) return [];

  const relPaths = [];
  for (const src of files) {
    try {
      const rel = await importImage(src, projectDir);
      relPaths.push(rel);
    } catch (err) {
      showToast(`Bildimport fehlgeschlagen: ${err}`, true);
    }
  }
  return relPaths;
}

async function handleInsertImage() {
  const rels = await pickAndImportImages(false);
  if (rels.length === 0) return;
  insertBlockSnippet(serializeBild({ path: rels[0] }));
  showToast(`Bild eingefügt: ${rels[0]}`);
}

async function handleInsertImageRow() {
  const rels = await pickAndImportImages(true);
  if (rels.length === 0) return;
  const snippet =
    rels.length === 1
      ? serializeBild({ path: rels[0] })
      : serializeBildreihe(rels.map((p) => ({ path: p, caption: "" })));
  insertBlockSnippet(snippet);
  showToast(`${rels.length} Bild(er) eingefügt.`);
}

function insertBlockSnippet(snippet) {
  const main = editorView.state.selection.main;
  const atEnd = main.to >= editorView.state.doc.length;
  const trailing = atEnd ? "\n\n" : "\n";
  insertAtCursor(editorView, `\n${snippet}${trailing}`);
}

function handleInsertTable() {
  const snippet = serializeTable({
    columns: 2,
    rows: [
      ["*Spalte 1*", "*Spalte 2*"],
      ["Wert A", "Wert B"],
    ],
  });
  insertBlockSnippet(snippet);
}

async function handleLinkCsv() {
  if (!isTauriRuntime()) {
    showToast("CSV-Import ist nur in der Desktop-App verfügbar.", true);
    return;
  }
  const projectDir = await ensureActiveProjectDir();
  if (!projectDir) return;
  const file = await pickCsvFile();
  if (!file) return;

  try {
    const preview = await importCsv(file, projectDir);
    const snippet = serializeCsvTabelle({
      path: preview.rel_path,
      title: "",
      delimiter: preview.delimiter,
    });
    insertBlockSnippet(snippet);
    showToast(`CSV verknüpft: ${preview.rel_path}`);
  } catch (err) {
    showToast(`CSV-Import fehlgeschlagen: ${err}`, true);
  }
}

async function handleDroppedPaths(paths) {
  if (!paths || paths.length === 0) return;
  const projectDir = await ensureActiveProjectDir();
  if (!projectDir) return;

  const images = [];
  const csvs = [];
  for (const p of paths) {
    const ext = p.split(".").pop()?.toLowerCase() || "";
    if (IMAGE_EXTS.has(ext)) images.push(p);
    else if (CSV_EXTS.has(ext)) csvs.push(p);
  }

  if (images.length > 0) {
    const rels = [];
    for (const src of images) {
      try {
        rels.push(await importImage(src, projectDir));
      } catch (err) {
        showToast(`Bildimport fehlgeschlagen: ${err}`, true);
      }
    }
    if (rels.length === 1) {
      insertBlockSnippet(serializeBild({ path: rels[0] }));
      showToast(`Bild abgelegt: ${rels[0]}`);
    } else if (rels.length > 1) {
      insertBlockSnippet(serializeBildreihe(rels.map((p) => ({ path: p, caption: "" }))));
      showToast(`Bild-Reihe eingefügt (${rels.length} Bilder).`);
    }
  }

  for (const csvPath of csvs) {
    try {
      const preview = await importCsv(csvPath, projectDir);
      insertBlockSnippet(
        serializeCsvTabelle({ path: preview.rel_path, delimiter: preview.delimiter }),
      );
      showToast(`CSV verknüpft: ${preview.rel_path}`);
    } catch (err) {
      showToast(`CSV-Import fehlgeschlagen: ${err}`, true);
    }
  }

  if (images.length === 0 && csvs.length === 0) {
    showToast("Unterstützt werden Bilder (.png, .jpg, .webp, .svg) sowie .csv / .tsv.", true);
  }
}

function showLargeTablePrompt(payload) {
  pendingPasteTable = payload;
  const banner = document.getElementById("paste-prompt");
  document.getElementById("paste-prompt-text").textContent =
    `Große Tabelle erkannt (${payload.rows.length} Zeilen). Wie einfügen?`;
  banner.hidden = false;
}

function hideLargeTablePrompt() {
  pendingPasteTable = null;
  document.getElementById("paste-prompt").hidden = true;
}

function handleNewFile() {
  state.filePath = null;
  state.fileDir = null;
  state.fileName = "Unbenannt.typ";
  state.dirty = false;
  replaceEditorContent(editorView, "");
  refreshInteractiveCards(editorView);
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
    state.fileDir = opened.dir || state.fileDir;
    state.fileName = opened.name;
    state.dirty = false;
    replaceEditorContent(editorView, opened.content);
    refreshInteractiveCards(editorView);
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
      refreshInteractiveCards(editorView);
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
    const idx = Math.max(targetPath.lastIndexOf("\\"), targetPath.lastIndexOf("/"));
    state.fileDir = idx > 0 ? targetPath.slice(0, idx) : null;
    state.fileName = targetPath.split(/[\\/]/).pop() || targetPath;
    state.dirty = false;
    updateDocIndicator();
    renderChapterList();
    refreshInteractiveCards(editorView);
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
    id: "core.insertImage",
    title: "Bild einfügen…",
    shortcut: "Mod-Alt-B",
    run: handleInsertImage,
  });
  pluginHost.registerCoreCommand({
    id: "core.insertImageRow",
    title: "Bild-Reihe einfügen…",
    run: handleInsertImageRow,
  });
  pluginHost.registerCoreCommand({
    id: "core.insertTable",
    title: "Tabelle einfügen…",
    run: handleInsertTable,
  });
  pluginHost.registerCoreCommand({
    id: "core.linkCsv",
    title: "CSV/TSV-Tabelle verknüpfen…",
    run: handleLinkCsv,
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

async function setupNativeDragDrop() {
  if (!isTauriRuntime()) return;
  const overlay = document.getElementById("drop-overlay");
  try {
    await getCurrentWebview().onDragDropEvent((event) => {
      const { type, paths } = event.payload;
      if (type === "enter" || type === "over") {
        overlay.hidden = false;
      } else if (type === "leave") {
        overlay.hidden = true;
      } else if (type === "drop") {
        overlay.hidden = true;
        handleDroppedPaths(paths);
      }
    });
  } catch (err) {
    showToast(`Drag-&-Drop konnte nicht initialisiert werden: ${err}`, true);
  }
}

async function init() {
  if (isTauriRuntime()) {
    try {
      state.assetBaseUrl = await getAssetBaseUrl();
    } catch {
      state.assetBaseUrl = "";
    }
  }

  blockWidgetRegistry = createBlockWidgetRegistry(() => {
    refreshEditorBlockWidgets(editorView);
  });

  csvModal = setupCsvModal({
    readCsvFullFn: readCsvFull,
    writeCsvFullFn: writeCsvFull,
    notify: showToast,
    onSaved: () => refreshInteractiveCards(editorView),
  });

  const cardContext = {
    getAssetBaseUrl: () => state.assetBaseUrl,
    getProjectDir: getActiveProjectDir,
    pickAndImportImages,
    readCsvPreview,
    openCsvEditor: (relPath) => csvModal.open(getActiveProjectDir(), relPath),
  };

  editorView = createProsaEditor({
    parent: document.getElementById("editor-host"),
    initialContent: WELCOME_TEXT,
    blockWidgetRegistry,
    cardContext,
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
    onInsertImage: handleInsertImage,
    onLargeTablePaste: showLargeTablePrompt,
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

  window.addEventListener(
    "keydown",
    (event) => {
      if (event.repeat) return;
      const mod = event.ctrlKey || event.metaKey;
      const key = event.key.toLowerCase();
      if (mod && !event.altKey && key === "p") {
        event.preventDefault();
        event.stopPropagation();
        palette.toggle();
      }
    },
    { capture: true },
  );

  document.getElementById("paste-btn-inline").addEventListener("click", () => {
    if (!pendingPasteTable) return;
    const { inlineTypst, view } = pendingPasteTable;
    hideLargeTablePrompt();
    view.dispatch(view.state.replaceSelection(inlineTypst));
    view.focus();
  });

  document.getElementById("paste-btn-csv").addEventListener("click", async () => {
    if (!pendingPasteTable) return;
    const payload = pendingPasteTable;
    hideLargeTablePrompt();
    const projectDir = await ensureActiveProjectDir();
    if (!projectDir) {
      payload.view.dispatch(payload.view.state.replaceSelection(payload.inlineTypst));
      return;
    }
    try {
      const relPath = `daten/tabelle_${Date.now()}.csv`;
      await writeCsvFull(projectDir, relPath, payload.rows, ";");
      const snippet = serializeCsvTabelle({ path: relPath, title: "", delimiter: ";" });
      payload.view.dispatch(payload.view.state.replaceSelection(snippet));
      payload.view.focus();
      showToast(`Tabelle als CSV gespeichert: ${relPath}`);
    } catch (err) {
      showToast(`CSV-Export beim Einfügen fehlgeschlagen: ${err}`, true);
    }
  });

  document.getElementById("paste-btn-cancel").addEventListener("click", hideLargeTablePrompt);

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
  setupPageGuides(
    document.getElementById("paper"),
    document.getElementById("page-guides"),
  );
  setupNativeDragDrop();

  await Promise.all([loadInitialPresets(), loadInitialThemes(), loadDataDirInfo()]);
  registerThemeCommands();
  await reloadPlugins();
}

init();
