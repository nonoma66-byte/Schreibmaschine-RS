import {
  isTauriRuntime,
  listProjectRecipes,
  pickStandaloneCookFile,
  renderRecipeAsProsa,
} from "../api/tauri.js";
import { serializeRezept } from "../editor/prosaBlocks.js";

function parseTriBool(raw) {
  const t = String(raw ?? "").trim().toLowerCase();
  if (t === "true") return true;
  if (t === "false") return false;
  return null;
}

function buildFallbackProsaPreview({ title, servings, layout, markRegister }) {
  const heading = `== ${(title || "Neues Rezept").trim()}`;
  const meta = `_${servings || 4} Portionen · Vorbereitung: 15 Min. · Kochzeit: 20 Min._`;
  const z = (name) => (markRegister ? `#zutat[${name}]` : name);
  const ing = [
    "*Zutaten*",
    "",
    `- *500 g* ${z("Kartoffeln")}, _festkochend_`,
    `- *1 Stk.* ${z("Zwiebel")}`,
    `- *500 ml* ${z("Gemüsebrühe")}`,
    "",
    "*Kochgeschirr:* Topf",
  ].join("\n");
  const steps = [
    "*Zubereitung*",
    "",
    "1. Zutaten vorbereiten und nach Bedarf zerkleinern.",
    "2. Im Topf zubereiten und nach Geschmack abschmecken.",
  ].join("\n");
  if (layout === "einspaltig") return `${heading}\n\n${meta}\n\n${ing}\n\n${steps}\n`;
  if (layout === "zweispaltig") {
    return `${heading}\n\n${meta}\n\n#zweispaltig[\n${ing}\n\n#spaltenumbruch\n\n${steps}\n]\n`;
  }
  return `${heading}\n\n${meta}\n\n#rezept-spalten[\n${ing}\n][\n${steps}\n]\n`;
}

/**
 * Zentraler Einfüge- & Gestaltungsdialog für Rezepte (Spec 027):
 * - Quellen: Projekt-`.cook`, lose `.cook`-Datei oder leere bearbeitbare Vorlage
 * - Modi: Verknüpfter `#rezept(...)`-Block oder frei bearbeitbarer Prosa-Typst-Text
 * - Vererbung: Projekt-Standard mit optionalen Einzel-Overrides
 * - Bewusst ohne Bild-Schalter (Bilder werden frei im Prosa-Text gesetzt)
 */
export function setupRecipeInsertModal({
  getProjectDir,
  getProjectDefaults,
  resolveRecipeRefPath,
  onInsertSnippet,
  notify,
}) {
  const backdrop = document.getElementById("recipe-insert-backdrop");
  if (!backdrop) {
    return {
      open: async () => {},
      close: () => {},
      isOpen: () => false,
    };
  }

  const closeBtn = document.getElementById("ri-btn-close");
  const cancelBtn = document.getElementById("ri-btn-cancel");
  const insertBtn = document.getElementById("ri-btn-insert");

  const sourceBtns = Array.from(backdrop.querySelectorAll("[data-ri-source]"));
  const modeBtns = Array.from(backdrop.querySelectorAll("[data-ri-mode]"));
  const projRow = document.getElementById("ri-source-project-row");
  const projSelect = document.getElementById("ri-project-select");
  const projHint = document.getElementById("ri-project-hint");
  const fileRow = document.getElementById("ri-source-file-row");
  const filePathEl = document.getElementById("ri-file-path");
  const pickFileBtn = document.getElementById("ri-btn-pick-file");

  const titleInput = document.getElementById("ri-title-input");
  const servingsWrap = document.getElementById("ri-servings-wrap");
  const servingsInput = document.getElementById("ri-servings-input");
  const layoutSelect = document.getElementById("ri-layout-select");
  const registerWrap = document.getElementById("ri-register-wrap");
  const markRegisterCb = document.getElementById("ri-mark-register-cb");

  const styleToggleBtn = document.getElementById("ri-btn-toggle-style");
  const stylePanel = document.getElementById("ri-style-panel");
  const spalteInput = document.getElementById("ri-spalte-input");
  const akzentInput = document.getElementById("ri-akzent-input");
  const akzentPicker = document.getElementById("ri-akzent-picker");
  const swSelect = document.getElementById("ri-sw-select");
  const zeitenSelect = document.getElementById("ri-zeiten-select");
  const geschirrSelect = document.getElementById("ri-geschirr-select");
  const tagsSelect = document.getElementById("ri-tags-select");
  const hlSelect = document.getElementById("ri-hl-select");
  const resetStyleBtn = document.getElementById("ri-btn-reset-style");

  const previewEl = document.getElementById("ri-live-preview");

  let sourceKind = "project"; // "project" | "file" | "empty"
  let insertMode = "block"; // "block" | "prosa"
  let pickedAbsPath = "";
  let prefilledRawSource = null;
  let prefilledRelPath = "";
  let projectRecipes = [];
  let previewTimer = null;
  let previewToken = 0;
  let lastPreviewText = "";
  let previewDirty = false;

  function hasStyleOverrides() {
    return Boolean(
      (spalteInput?.value || "").trim() ||
        (akzentInput?.value || "").trim() ||
        (swSelect?.value || "") ||
        (zeitenSelect?.value || "") ||
        (geschirrSelect?.value || "") ||
        (tagsSelect?.value || "") ||
        (hlSelect?.value || ""),
    );
  }

  function updateStyleToggleLabel() {
    if (!styleToggleBtn) return;
    const expanded = !stylePanel?.hidden;
    const arrow = expanded ? "▾" : "▸";
    const suffix = hasStyleOverrides() ? " (angepasst)" : "";
    styleToggleBtn.textContent = `${arrow} Rezept-Stil${suffix}`;
    styleToggleBtn.setAttribute("aria-expanded", String(expanded));
  }

  function syncUiState() {
    if (sourceKind === "empty") {
      insertMode = "prosa";
    }
    for (const btn of sourceBtns) {
      btn.classList.toggle("is-active", btn.dataset.riSource === sourceKind);
    }
    for (const btn of modeBtns) {
      const m = btn.dataset.riMode;
      const disabled = sourceKind === "empty" && m === "block";
      btn.disabled = disabled;
      btn.classList.toggle("is-active", m === insertMode);
    }
    if (projRow) projRow.hidden = sourceKind !== "project";
    if (fileRow) fileRow.hidden = sourceKind !== "file";
    if (servingsWrap) servingsWrap.hidden = sourceKind === "empty";
    if (registerWrap) registerWrap.hidden = insertMode !== "prosa";

    // "Kompakt-Karte" existiert nur für verknüpftes #rezept(...)
    const kompaktOpt = layoutSelect?.querySelector('option[value="kompakt"]');
    if (kompaktOpt) {
      kompaktOpt.disabled = insertMode === "prosa";
      if (insertMode === "prosa" && layoutSelect.value === "kompakt") {
        layoutSelect.value = "";
      }
    }
    updateStyleToggleLabel();
  }

  function collectCommonOptions() {
    const rawServ = parseInt(servingsInput?.value || "", 10);
    const servings = Number.isFinite(rawServ) && rawServ > 0 ? rawServ : null;
    const spalte = (spalteInput?.value || "").trim();
    const akzent = (akzentInput?.value || "").trim();
    return {
      title: (titleInput?.value || "").trim(),
      servings,
      layout: (layoutSelect?.value || "").trim(),
      spalte,
      akzent,
      sw: parseTriBool(swSelect?.value),
      zeiten: parseTriBool(zeitenSelect?.value),
      geschirr: parseTriBool(geschirrSelect?.value),
      tags: parseTriBool(tagsSelect?.value),
      hervorhebung: parseTriBool(hlSelect?.value),
      markRegister: Boolean(markRegisterCb?.checked),
    };
  }

  function getActiveSourceRef() {
    if (sourceKind === "empty") return { empty: true };
    if (sourceKind === "project") {
      const rel = projSelect?.value || prefilledRelPath || "";
      return { empty: false, relPath: rel, absPath: "" };
    }
    return { empty: false, relPath: "", absPath: pickedAbsPath || "" };
  }

  function buildBlockSnippet() {
    const ref = getActiveSourceRef();
    const rawPath = ref.relPath || ref.absPath || "";
    if (!rawPath) return "";
    const refPath = resolveRecipeRefPath ? resolveRecipeRefPath(rawPath) : rawPath.replace(/\\/g, "/");
    const opts = collectCommonOptions();
    const blockLayout = opts.layout === "einspaltig" ? "klassisch" : opts.layout;
    return serializeRezept({
      path: refPath,
      portionen: opts.servings,
      titel: opts.title,
      layout: blockLayout,
      spalte: opts.spalte,
      akzent: opts.akzent,
      sw: opts.sw,
      zeiten: opts.zeiten,
      geschirr: opts.geschirr,
      tags: opts.tags,
      hervorhebung: opts.hervorhebung,
    });
  }

  function buildProsaRequest() {
    const ref = getActiveSourceRef();
    const opts = collectCommonOptions();
    const projDefs = getProjectDefaults?.() || {};
    const effectiveLayout =
      opts.layout ||
      projDefs.rezept_text_stil ||
      projDefs.rezept_layout ||
      "randspalte-links";

    const useRaw =
      !ref.empty &&
      prefilledRawSource !== null &&
      ((sourceKind === "project" && ref.relPath === prefilledRelPath) ||
        (sourceKind === "file" && ref.absPath === pickedAbsPath));

    return {
      project_dir: sourceKind === "project" ? getProjectDir?.() || null : null,
      rel_path: sourceKind === "project" && ref.relPath ? ref.relPath : null,
      abs_path: sourceKind === "file" && ref.absPath ? ref.absPath : null,
      raw_source: useRaw ? prefilledRawSource : null,
      target_servings: ref.empty ? null : opts.servings,
      empty_template: ref.empty,
      options: {
        layout: effectiveLayout,
        spalte: opts.spalte || null,
        akzent: opts.akzent || null,
        sw: opts.sw,
        explicit_seite: Boolean(opts.layout && opts.layout !== "einspaltig" && opts.layout !== "zweispaltig"),
        zeiten: opts.zeiten ?? projDefs.rezept_zeiten ?? true,
        geschirr: opts.geschirr ?? projDefs.rezept_geschirr ?? true,
        tags: opts.tags ?? projDefs.rezept_tags ?? true,
        hervorhebung: opts.hervorhebung ?? projDefs.rezept_hervorhebung ?? true,
        mark_ingredients_for_register: opts.markRegister,
        title_override: opts.title || null,
      },
    };
  }

  async function refreshPreview() {
    previewDirty = false;
    const token = ++previewToken;
    if (insertMode === "block") {
      const code = buildBlockSnippet();
      lastPreviewText = code;
      if (previewEl) {
        previewEl.value = code || "// Bitte zuerst ein .cook-Rezept auswählen.";
      }
      return code;
    }

    const ref = getActiveSourceRef();
    if (!ref.empty && !ref.relPath && !ref.absPath) {
      lastPreviewText = "";
      if (previewEl) previewEl.value = "// Bitte zuerst ein .cook-Rezept auswählen.";
      return "";
    }

    if (!isTauriRuntime()) {
      const opts = collectCommonOptions();
      const fb = buildFallbackProsaPreview({
        title: opts.title || "Neues Rezept",
        servings: opts.servings || 4,
        layout: opts.layout || "randspalte-links",
        markRegister: opts.markRegister,
      });
      lastPreviewText = fb;
      if (previewEl) previewEl.value = fb;
      return fb;
    }

    try {
      const req = buildProsaRequest();
      const text = await renderRecipeAsProsa(req);
      if (token !== previewToken) return lastPreviewText;
      lastPreviewText = text;
      if (previewEl) previewEl.value = text;
      return text;
    } catch (err) {
      if (token !== previewToken) return lastPreviewText;
      lastPreviewText = "";
      if (previewEl) previewEl.value = `// Vorschaufehler: ${err}`;
      return "";
    }
  }

  function schedulePreview() {
    previewDirty = true;
    clearTimeout(previewTimer);
    if (insertMode === "block") {
      refreshPreview();
    } else {
      previewTimer = setTimeout(refreshPreview, 140);
    }
  }

  async function loadProjectRecipeOptions(selectedRel = "") {
    const projDir = getProjectDir?.();
    projectRecipes = [];
    if (projDir && isTauriRuntime()) {
      try {
        projectRecipes = (await listProjectRecipes(projDir)) || [];
      } catch {
        projectRecipes = [];
      }
    }
    if (projSelect) {
      projSelect.innerHTML = "";
      for (const r of projectRecipes) {
        const opt = document.createElement("option");
        opt.value = r.rel_path;
        opt.textContent = r.servings ? `${r.title} (${r.servings} Port.)` : r.title;
        projSelect.append(opt);
      }
      if (selectedRel && projectRecipes.some((r) => r.rel_path === selectedRel)) {
        projSelect.value = selectedRel;
      }
    }
    if (projHint) {
      if (!projDir) {
        projHint.textContent = "Kein Projekt geöffnet — nutze „Einzeldatei (.cook)“ oder „Leere Vorlage“.";
        projHint.hidden = false;
      } else if (projectRecipes.length === 0) {
        projHint.textContent = "Im Ordner rezepte/ liegen noch keine .cook-Dateien.";
        projHint.hidden = false;
      } else {
        projHint.hidden = true;
      }
    }
  }

  function resetStyleFields() {
    if (spalteInput) spalteInput.value = "";
    if (akzentInput) akzentInput.value = "";
    if (swSelect) swSelect.value = "";
    if (zeitenSelect) zeitenSelect.value = "";
    if (geschirrSelect) geschirrSelect.value = "";
    if (tagsSelect) tagsSelect.value = "";
    if (hlSelect) hlSelect.value = "";
    updateStyleToggleLabel();
  }

  function close() {
    clearTimeout(previewTimer);
    backdrop.hidden = true;
    prefilledRawSource = null;
    prefilledRelPath = "";
  }

  async function open({
    source = null,
    mode = null,
    relPath = "",
    absPath = "",
    rawSource = null,
    servings = null,
  } = {}) {
    prefilledRawSource = typeof rawSource === "string" ? rawSource : null;
    prefilledRelPath = relPath || "";
    pickedAbsPath = absPath || "";
    if (filePathEl) filePathEl.value = pickedAbsPath;
    if (titleInput) titleInput.value = "";
    if (servingsInput) servingsInput.value = String(servings && servings > 0 ? servings : 4);
    if (layoutSelect) layoutSelect.value = "";
    if (markRegisterCb) markRegisterCb.checked = true;
    resetStyleFields();
    if (stylePanel) stylePanel.hidden = true;

    await loadProjectRecipeOptions(prefilledRelPath);

    if (source) {
      sourceKind = source;
    } else if (pickedAbsPath) {
      sourceKind = "file";
    } else if (prefilledRelPath || projectRecipes.length > 0) {
      sourceKind = "project";
    } else {
      sourceKind = "empty";
    }
    insertMode = sourceKind === "empty" ? "prosa" : mode || "block";

    syncUiState();
    backdrop.hidden = false;
    await refreshPreview();
  }

  // --- Event-Wiring ---
  for (const btn of sourceBtns) {
    btn.addEventListener("click", () => {
      sourceKind = btn.dataset.riSource || "project";
      syncUiState();
      schedulePreview();
    });
  }
  for (const btn of modeBtns) {
    btn.addEventListener("click", () => {
      if (btn.disabled) return;
      insertMode = btn.dataset.riMode || "block";
      syncUiState();
      schedulePreview();
    });
  }

  projSelect?.addEventListener("change", () => {
    const picked = projectRecipes.find((r) => r.rel_path === projSelect.value);
    if (picked?.servings && servingsInput && projSelect.value !== prefilledRelPath) {
      servingsInput.value = String(picked.servings);
    }
    schedulePreview();
  });

  pickFileBtn?.addEventListener("click", async () => {
    if (!isTauriRuntime()) {
      notify?.("Dateiauswahl erfordert die Desktop-App.", true);
      return;
    }
    const sel = await pickStandaloneCookFile();
    if (!sel) return;
    if (sel !== pickedAbsPath) prefilledRawSource = null;
    pickedAbsPath = sel;
    if (filePathEl) filePathEl.value = sel;
    schedulePreview();
  });

  styleToggleBtn?.addEventListener("click", () => {
    if (!stylePanel) return;
    stylePanel.hidden = !stylePanel.hidden;
    updateStyleToggleLabel();
  });

  resetStyleBtn?.addEventListener("click", () => {
    resetStyleFields();
    schedulePreview();
  });

  const onInputChange = () => {
    if (akzentPicker && /^#[0-9a-fA-F]{6}$/.test((akzentInput?.value || "").trim())) {
      akzentPicker.value = akzentInput.value.trim();
    }
    updateStyleToggleLabel();
    schedulePreview();
  };

  titleInput?.addEventListener("input", schedulePreview);
  servingsInput?.addEventListener("input", schedulePreview);
  layoutSelect?.addEventListener("change", schedulePreview);
  markRegisterCb?.addEventListener("change", schedulePreview);
  spalteInput?.addEventListener("input", onInputChange);
  akzentInput?.addEventListener("input", onInputChange);
  akzentPicker?.addEventListener("input", () => {
    if (akzentInput) akzentInput.value = akzentPicker.value.toUpperCase();
    onInputChange();
  });
  swSelect?.addEventListener("change", onInputChange);
  zeitenSelect?.addEventListener("change", onInputChange);
  geschirrSelect?.addEventListener("change", onInputChange);
  tagsSelect?.addEventListener("change", onInputChange);
  hlSelect?.addEventListener("change", onInputChange);

  insertBtn?.addEventListener("click", async () => {
    const ref = getActiveSourceRef();
    if (!ref.empty && !ref.relPath && !ref.absPath) {
      notify?.("Bitte zuerst eine Rezeptdatei auswählen oder „Leere Vorlage“ wählen.", true);
      return;
    }
    clearTimeout(previewTimer);
    const snippet = previewDirty || !lastPreviewText ? await refreshPreview() : lastPreviewText;
    if (!snippet) {
      notify?.("Kein Rezepttext zum Einfügen erzeugt.", true);
      return;
    }
    onInsertSnippet?.(snippet, { sourceKind, insertMode });
    notify?.(
      insertMode === "block"
        ? "Rezeptblock (#rezept) eingefügt."
        : sourceKind === "empty"
          ? "Leere Rezept-Vorlage eingefügt."
          : "Rezept als bearbeitbarer Text eingefügt.",
    );
    close();
  });

  closeBtn?.addEventListener("click", close);
  cancelBtn?.addEventListener("click", close);
  backdrop.addEventListener("mousedown", (e) => {
    if (e.target === backdrop) close();
  });
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && !backdrop.hidden) {
      e.stopPropagation();
      close();
    }
  });

  return {
    open,
    close,
    isOpen: () => !backdrop.hidden,
  };
}
