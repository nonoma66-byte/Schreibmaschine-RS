import {
  exportPdf,
  isTauriRuntime,
  listPresets,
  openManuscriptFile,
  openProjectFolder,
  pickOpenFile,
  pickProjectDir,
  pickSaveFile,
  pickSavePdf,
  saveManuscriptFile,
} from "./api/tauri.js";
import { createProsaEditor, replaceEditorContent } from "./editor/editor.js";
import { setupDrawers } from "./ui/drawers.js";

const THEME_KEY = "sm-rs-theme";

const WELCOME_TEXT = `= Willkommen in Schreibmaschine RS

Hier steht nichts zwischen dir und deinem Text: ein ruhiges Blatt Papier, gedämpftes Licht und reines *Prosa-Typst* im UTF-8-Klartext.

== So startest du

- Fahre an den *linken Rand* (Reiter _Projekt_), um eine Datei oder ein Projekt zu öffnen.
- Fahre an den *rechten Rand* (Reiter _Export_), um ein Layout-Preset zu wählen und als PDF zu setzen.
- Füge Texte aus Word oder dem Browser einfach per _Strg+V_ ein – überflüssiger Formatierungsmüll wird automatisch entfernt.
- Mit _Strg+S_ speicherst du, mit _Strg+B_ und _Strg+I_ zeichnest du *fett* und _kursiv_ aus.
`;

const state = {
  filePath: null,
  fileName: "Unbenannt.typ",
  dirty: false,
  project: null,
  presets: [],
  selectedPresetId: null,
};

let toastTimer = null;
let editorView = null;

function showToast(message, isError = false) {
  const el = document.getElementById("toast");
  el.textContent = message;
  el.classList.toggle("is-error", isError);
  el.hidden = false;
  if (toastTimer) clearTimeout(toastTimer);
  toastTimer = setTimeout(() => {
    el.hidden = true;
  }, isError ? 6000 : 3500);
}

function updateDocIndicator() {
  document.getElementById("doc-name").textContent = state.fileName;
  document.getElementById("doc-dirty").hidden = !state.dirty;
}

function applyTheme(theme) {
  const normalized = theme === "nacht" ? "nacht" : "papier-hell";
  document.documentElement.setAttribute("data-theme", normalized);
  try {
    localStorage.setItem(THEME_KEY, normalized);
  } catch {
    // localStorage optional
  }
  document.querySelectorAll("[data-theme-choice]").forEach((btn) => {
    btn.classList.toggle("is-active", btn.getAttribute("data-theme-choice") === normalized);
  });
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
      listEl.append(li);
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
    listEl.append(li);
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

  const scope = state.project
    ? document.getElementById("export-scope").value
    : "current";
  const baseName =
    scope === "project" && state.project?.meta.title
      ? state.project.meta.title.replace(/[^\p{L}\p{N}_-]+/gu, "_")
      : state.fileName.replace(/\.typ$/i, "");
  const outputPdf = await pickSavePdf(`${baseName}_${preset.id}.pdf`);
  if (!outputPdf) return;

  const fontSizeVal = parseFloat(document.getElementById("opt-font-size").value);
  const overrides = {
    font_size_pt: Number.isFinite(fontSizeVal) ? fontSizeVal : undefined,
    chapter_start: document.getElementById("opt-chapter-start").value,
    header_mode: document.getElementById("opt-header-mode").value,
    justify: document.getElementById("opt-justify").checked,
    two_sided: document.getElementById("opt-two-sided").checked,
    title:
      scope === "project"
        ? state.project?.meta.title
        : state.fileName.replace(/\.typ$/i, ""),
  };

  const request = {
    preset_id: preset.id,
    output_pdf: outputPdf,
    scope,
    project_path: scope === "project" ? state.project?.manifest_path : null,
    file_path: scope === "current" ? state.filePath : null,
    content: scope === "current" ? editorView.state.doc.toString() : null,
    overrides,
  };

  const btn = document.getElementById("btn-export-pdf");
  btn.disabled = true;
  btn.textContent = "Exportiere…";

  try {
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

function init() {
  let savedTheme = "papier-hell";
  try {
    savedTheme = localStorage.getItem(THEME_KEY) || "papier-hell";
  } catch {
    // localStorage optional
  }
  applyTheme(savedTheme);

  editorView = createProsaEditor({
    parent: document.getElementById("editor-host"),
    initialContent: WELCOME_TEXT,
    onChange: () => {
      if (!state.dirty) {
        state.dirty = true;
        updateDocIndicator();
      }
    },
    onSave: handleSaveFile,
    onOpen: handleOpenFile,
  });

  setupDrawers({
    onCloseFocus: () => editorView.focus(),
  });

  document.getElementById("btn-new-file").addEventListener("click", handleNewFile);
  document.getElementById("btn-save-file").addEventListener("click", handleSaveFile);
  document.getElementById("btn-open-file").addEventListener("click", handleOpenFile);
  document.getElementById("btn-open-project").addEventListener("click", handleOpenProject);
  document.getElementById("btn-export-pdf").addEventListener("click", handleExportPdf);

  document.getElementById("preset-select").addEventListener("change", (event) => {
    state.selectedPresetId = event.target.value;
    applyPresetDefaultsToForm(getSelectedPreset());
  });

  document.querySelectorAll("[data-theme-choice]").forEach((btn) => {
    btn.addEventListener("click", () => {
      applyTheme(btn.getAttribute("data-theme-choice"));
    });
  });

  updateDocIndicator();
  renderChapterList();
  loadInitialPresets();
}

init();
