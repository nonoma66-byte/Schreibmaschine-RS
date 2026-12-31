import {
  exportSingleRecipePdf,
  isTauriRuntime,
  parseRecipePreview,
  parseStandaloneRecipe,
  pickRecipePdfOutput,
  readRecipeFile,
  readStandaloneRecipe,
  saveRecipeFile,
  saveStandaloneRecipe,
} from "../api/tauri.js";

function escapeHtml(raw) {
  return String(raw ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;");
}

function highlightCooklang(text) {
  const lines = String(text ?? "").split("\n");
  let inFrontmatter = false;
  let frontmatterClosed = false;
  return lines
    .map((line, idx) => {
      if (idx === 0 && /^\s*---\s*$/.test(line)) {
        inFrontmatter = true;
        return `<span class="cook-hl-meta">${escapeHtml(line)}</span>`;
      }
      if (inFrontmatter && !frontmatterClosed) {
        if (/^\s*---\s*$/.test(line)) {
          frontmatterClosed = true;
          inFrontmatter = false;
        }
        return `<span class="cook-hl-meta">${escapeHtml(line)}</span>`;
      }
      if (/^\s*>>/.test(line)) {
        return `<span class="cook-hl-meta">${escapeHtml(line)}</span>`;
      }
      if (/^\s*==/.test(line)) {
        return `<span class="cook-hl-section">${escapeHtml(line)}</span>`;
      }
      if (/^\s*--/.test(line)) {
        return `<span class="cook-hl-comment">${escapeHtml(line)}</span>`;
      }
      let esc = escapeHtml(line);
      // Zutaten @Name{Menge%Einheit} oder @Wort
      esc = esc.replace(
        /(@[^#@~{}\n]+?\{[^}\n]*\}|@[^\s.,;:!?#@~]+)/g,
        '<span class="cook-hl-ing">$1</span>',
      );
      // Kochgeschirr #Name{...} oder #Wort
      esc = esc.replace(
        /(#[^#@~{}\n]+?\{[^}\n]*\}|#[^\s.,;:!?#@~]+)/g,
        '<span class="cook-hl-cw">$1</span>',
      );
      // Timer ~Name{Menge%Einheit}
      esc = esc.replace(
        /(~[^#@~{}\n]*?\{[^}\n]*\})/g,
        '<span class="cook-hl-timer">$1</span>',
      );
      return esc;
    })
    .join("\n");
}

/**
 * Overlay-Editor für `.cook`-Rezepte mit Syntax-Highlighting, Schnell-Buttons & Live-Vorschau (Spec 019).
 */
export function setupRecipeEditorModal({
  getProjectDir,
  onSaved,
  onInsertRezept,
  onOpenTaxoCardById,
  notify,
}) {
  const backdrop = document.getElementById("recipe-editor-backdrop");
  if (!backdrop) {
    return {
      isOpen: () => false,
      open: async () => {},
      close: () => {},
    };
  }

  const titleEl = document.getElementById("re-modal-title");
  const pathEl = document.getElementById("re-modal-path");
  const textarea = document.getElementById("re-textarea");
  const highlightEl = document.getElementById("re-highlight");
  const previewEl = document.getElementById("re-preview");
  const servValEl = document.getElementById("re-servings-val");
  const btnServMinus = document.getElementById("re-btn-serv-minus");
  const btnServPlus = document.getElementById("re-btn-serv-plus");
  const btnClose = document.getElementById("re-btn-close");
  const btnCancel = document.getElementById("re-btn-cancel");
  const btnSave = document.getElementById("re-btn-save");
  const btnInsert = document.getElementById("re-btn-insert");
  const btnExportPdf = document.getElementById("re-btn-export-pdf");

  const btnAddIng = document.getElementById("re-tool-ing");
  const btnAddTimer = document.getElementById("re-tool-timer");
  const btnAddCw = document.getElementById("re-tool-cw");
  const btnAddSec = document.getElementById("re-tool-sec");
  const btnAddMeta = document.getElementById("re-tool-meta");

  let activeRelPath = "";
  let isStandalone = false;
  let targetServings = null;
  let debounceTimer = null;
  let previewToken = 0;

  function syncHighlight() {
    highlightEl.innerHTML = `${highlightCooklang(textarea.value)}\n`;
    highlightEl.scrollTop = textarea.scrollTop;
    highlightEl.scrollLeft = textarea.scrollLeft;
  }

  function insertSnippet(snippet) {
    const start = textarea.selectionStart ?? textarea.value.length;
    const end = textarea.selectionEnd ?? textarea.value.length;
    const before = textarea.value.slice(0, start);
    const after = textarea.value.slice(end);
    textarea.value = `${before}${snippet}${after}`;
    textarea.focus();
    const pos = start + snippet.length;
    textarea.setSelectionRange(pos, pos);
    syncHighlight();
    schedulePreview();
  }

  function renderPreviewPayload(payload) {
    previewEl.innerHTML = "";
    const r = payload?.recipe;
    if (!r) return;

    const head = document.createElement("div");
    head.className = "re-prev-head";
    const h = document.createElement("h3");
    h.className = "re-prev-title";
    h.textContent = r.title || "Rezept";
    head.append(h);

    const metaParts = [];
    if (r.servings) metaParts.push(`Portionen: ${r.servings}`);
    if (r.prep_time) metaParts.push(`Vorbereitung: ${r.prep_time}`);
    if (r.cook_time) metaParts.push(`Kochzeit: ${r.cook_time}`);
    if (r.course) metaParts.push(r.course);
    if (metaParts.length > 0) {
      const m = document.createElement("div");
      m.className = "re-prev-meta";
      m.textContent = metaParts.join(" · ");
      head.append(m);
    }
    if (servValEl) {
      servValEl.textContent = `${targetServings || r.servings || r.base_servings || 4} Port.`;
    }
    previewEl.append(head);

    if (r.warnings?.length) {
      const wBox = document.createElement("div");
      wBox.className = "re-prev-warn";
      wBox.textContent = r.warnings.join(" | ");
      previewEl.append(wBox);
    }

    const ingSec = document.createElement("div");
    ingSec.className = "re-prev-box";
    const ingTitle = document.createElement("div");
    ingTitle.className = "section-label";
    ingTitle.textContent = `Zutaten (${r.ingredients.length})`;
    ingSec.append(ingTitle);
    const ingList = document.createElement("ul");
    ingList.className = "re-prev-list";
    for (const ing of r.ingredients) {
      const li = document.createElement("li");
      li.innerHTML = ing.quantity
        ? `<strong>${escapeHtml(ing.quantity)}</strong> ${escapeHtml(ing.display_name)}`
        : escapeHtml(ing.display_name);
      if (ing.note) {
        const nt = document.createElement("span");
        nt.className = "re-prev-note";
        nt.textContent = `, ${ing.note}`;
        li.append(nt);
      }
      ingList.append(li);
    }
    ingSec.append(ingList);
    previewEl.append(ingSec);

    if (payload.warenkunde?.length) {
      const wkBox = document.createElement("div");
      wkBox.className = "sm-rezept-badges";
      for (const wk of payload.warenkunde) {
        const b = document.createElement("button");
        b.type = "button";
        b.className = "sm-warenkunde-badge";
        const bits = [wk.title];
        if (wk.saison) bits.push(`Saison: ${wk.saison}`);
        if (wk.lagerung) bits.push(`Lager: ${wk.lagerung}`);
        if (wk.ersatz) bits.push(`Ersatz: ${wk.ersatz}`);
        b.textContent = `◈ ${bits.join(" · ")}`;
        b.addEventListener("click", () => {
          close();
          onOpenTaxoCardById?.(wk.card_id);
        });
        wkBox.append(b);
      }
      previewEl.append(wkBox);
    }

    if (r.cookware?.length) {
      const cwSec = document.createElement("div");
      cwSec.className = "re-prev-cw";
      cwSec.innerHTML = `<strong>Kochgeschirr:</strong> ${r.cookware.map((c) => escapeHtml(c.name)).join(", ")}`;
      previewEl.append(cwSec);
    }

    const stepsSec = document.createElement("div");
    stepsSec.className = "re-prev-steps";
    for (const sec of r.sections || []) {
      if (sec.name) {
        const sh = document.createElement("div");
        sh.className = "re-prev-sec-title";
        sh.textContent = sec.name;
        stepsSec.append(sh);
      }
      for (const entry of sec.content || []) {
        if (entry.type === "step") {
          const p = document.createElement("p");
          p.className = "re-prev-step";
          const num = document.createElement("strong");
          num.className = "cook-hl-ing";
          num.textContent = `${entry.number}. `;
          p.append(num);
          for (const run of entry.runs || []) {
            const sp = document.createElement("span");
            if (run.kind === "ingredient") sp.className = "cook-hl-ing";
            else if (run.kind === "cookware") sp.className = "cook-hl-cw";
            else if (run.kind === "timer") sp.className = "cook-hl-timer";
            else if (run.kind === "quantity") sp.style.fontWeight = "600";
            sp.textContent = run.text || "";
            p.append(sp);
          }
          stepsSec.append(p);
        } else if (entry.type === "note") {
          const n = document.createElement("p");
          n.className = "re-prev-note-par";
          n.textContent = entry.text;
          stepsSec.append(n);
        }
      }
    }
    previewEl.append(stepsSec);
  }

  async function refreshPreview() {
    if (!isTauriRuntime()) {
      previewEl.textContent = "Live-Vorschau ist nur in der Desktop-App verfügbar.";
      return;
    }
    const token = ++previewToken;
    try {
      const payload = isStandalone
        ? await parseStandaloneRecipe({
            absPath: activeRelPath || null,
            rawSource: textarea.value,
            targetServings,
          })
        : await parseRecipePreview({
            projectDir: getProjectDir?.() || null,
            relPath: activeRelPath || null,
            rawSource: textarea.value,
            targetServings,
          });
      if (token !== previewToken) return;
      renderPreviewPayload(payload);
    } catch (err) {
      if (token !== previewToken) return;
      previewEl.innerHTML = `<div class="re-prev-warn">${escapeHtml(String(err))}</div>`;
    }
  }

  function schedulePreview() {
    clearTimeout(debounceTimer);
    debounceTimer = setTimeout(refreshPreview, 180);
  }

  async function save() {
    if (!isTauriRuntime() || !activeRelPath) return;
    if (!isStandalone && !getProjectDir?.()) return;
    try {
      const payload = isStandalone
        ? await saveStandaloneRecipe(activeRelPath, textarea.value)
        : await saveRecipeFile(getProjectDir(), activeRelPath, textarea.value);
      renderPreviewPayload(payload);
      if (!isStandalone) onSaved?.(activeRelPath, payload);
      notify?.(`Rezept gespeichert: ${activeRelPath}`);
    } catch (err) {
      notify?.(`Rezept konnte nicht gespeichert werden: ${err}`, true);
    }
  }

  async function open(relPath, initialServings = null) {
    const projDir = getProjectDir?.();
    if (!projDir || !relPath) return;
    isStandalone = false;
    activeRelPath = relPath;
    targetServings = initialServings && initialServings > 0 ? initialServings : null;
    titleEl.textContent = `Rezept-Editor (.cook)`;
    pathEl.textContent = relPath;
    if (btnInsert) btnInsert.hidden = false;
    backdrop.hidden = false;
    try {
      const raw = await readRecipeFile(projDir, relPath);
      textarea.value = raw;
      syncHighlight();
      await refreshPreview();
      textarea.focus();
    } catch (err) {
      notify?.(`Rezept konnte nicht geladen werden: ${err}`, true);
      close();
    }
  }

  function collectRecipeFormatOptions() {
    return {
      layout: document.getElementById("ws-rezept-layout")?.value || "randspalte-links",
      spalte: document.getElementById("ws-rezept-spalte")?.value || "34%",
      akzent: document.getElementById("ws-rezept-akzent")?.value || "",
      sw: Boolean(document.getElementById("ws-rezept-sw")?.checked),
      bild_pos: document.getElementById("ws-rezept-bild-pos")?.value || "oben",
      zeiten: document.getElementById("ws-rezept-zeiten")?.checked ?? true,
      geschirr: document.getElementById("ws-rezept-geschirr")?.checked ?? true,
      tags: document.getElementById("ws-rezept-tags")?.checked ?? true,
      hervorhebung: document.getElementById("ws-rezept-hl")?.checked ?? true,
    };
  }

  async function openStandalone(absPath) {
    if (!absPath) return;
    isStandalone = true;
    activeRelPath = absPath;
    targetServings = null;
    titleEl.textContent = `Einzelrezept-Editor (.cook)`;
    pathEl.textContent = absPath;
    if (btnInsert) btnInsert.hidden = false;
    backdrop.hidden = false;
    try {
      const raw = await readStandaloneRecipe(absPath);
      textarea.value = raw;
      syncHighlight();
      await refreshPreview();
      textarea.focus();
    } catch (err) {
      notify?.(`Einzelrezept konnte nicht geladen werden: ${err}`, true);
      close();
    }
  }

  async function exportCurrentAsPdf() {
    if (!isTauriRuntime() || !activeRelPath) return;
    await save();
    const cookAbs = isStandalone
      ? activeRelPath
      : `${(getProjectDir() || "").replace(/[\\/]+$/, "")}/${activeRelPath}`;
    const baseName = cookAbs.split(/[\\/]/).pop().replace(/\.cook$/i, ".pdf");
    const dest = await pickRecipePdfOutput(baseName);
    if (!dest) return;
    try {
      const opts = {
        portionen: targetServings || null,
        layout: document.getElementById("ws-rezept-layout")?.value || "randspalte-links",
        spalte: document.getElementById("ws-rezept-spalte")?.value || "34%",
        akzent: document.getElementById("ws-rezept-akzent")?.value || "",
        sw: Boolean(document.getElementById("ws-rezept-sw")?.checked),
        bild_pos: document.getElementById("ws-rezept-bild-pos")?.value || "oben",
        zeiten: document.getElementById("ws-rezept-zeiten")?.checked ?? true,
        geschirr: document.getElementById("ws-rezept-geschirr")?.checked ?? true,
        tags: document.getElementById("ws-rezept-tags")?.checked ?? true,
        hervorhebung: document.getElementById("ws-rezept-hl")?.checked ?? true,
      };
      const out = await exportSingleRecipePdf({ cookPath: cookAbs, outputPdf: dest, options: opts });
      notify?.(`Einzelrezept-PDF erstellt: ${out}`);
    } catch (err) {
      notify?.(`PDF-Export fehlgeschlagen: ${err}`, true);
    }
  }

  function close() {
    clearTimeout(debounceTimer);
    backdrop.hidden = true;
  }

  textarea?.addEventListener("input", () => {
    syncHighlight();
    schedulePreview();
  });
  textarea?.addEventListener("scroll", () => {
    highlightEl.scrollTop = textarea.scrollTop;
    highlightEl.scrollLeft = textarea.scrollLeft;
  });

  btnServMinus?.addEventListener("click", () => {
    const cur = targetServings || parseInt(servValEl?.textContent || "4", 10) || 4;
    targetServings = Math.max(1, cur - 1);
    if (servValEl) servValEl.textContent = `${targetServings} Port.`;
    refreshPreview();
  });
  btnServPlus?.addEventListener("click", () => {
    const cur = targetServings || parseInt(servValEl?.textContent || "4", 10) || 4;
    targetServings = Math.min(99, cur + 1);
    if (servValEl) servValEl.textContent = `${targetServings} Port.`;
    refreshPreview();
  });

  btnAddIng?.addEventListener("click", () => insertSnippet("@Zutat{100%g}"));
  btnAddTimer?.addEventListener("click", () => insertSnippet("~{10%min}"));
  btnAddCw?.addEventListener("click", () => insertSnippet("#Topf{}"));
  btnAddSec?.addEventListener("click", () => insertSnippet("\n== Zubereitung ==\n"));
  btnAddMeta?.addEventListener("click", () => {
    const hasFrontmatter = /^\s*---\s*(\r?\n)/.test(textarea.value);
    if (hasFrontmatter) {
      insertSnippet("key: wert\n");
    } else {
      const start = textarea.value;
      textarea.value = `---\ntitle: \nservings: 4\nprep time: 15 min\ncook time: 20 min\n---\n\n${start}`;
      textarea.focus();
      textarea.setSelectionRange(11, 11);
      syncHighlight();
      schedulePreview();
    }
  });

  btnSave?.addEventListener("click", save);
  btnExportPdf?.addEventListener("click", exportCurrentAsPdf);
  btnInsert?.addEventListener("click", () => {
    if (!activeRelPath) return;
    const normPath = activeRelPath.replace(/\\/g, "/");
    onInsertRezept?.(
      normPath,
      targetServings || 4,
      collectRecipeFormatOptions(),
      { isStandalone, rawSource: textarea.value },
    );
    close();
  });
  btnClose?.addEventListener("click", close);
  btnCancel?.addEventListener("click", close);
  backdrop.addEventListener("click", (e) => {
    if (e.target === backdrop) close();
  });

  window.addEventListener("keydown", (e) => {
    if (backdrop.hidden) return;
    if (e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      close();
    } else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "s") {
      e.preventDefault();
      e.stopPropagation();
      save();
    }
  }, { capture: true });

  return {
    isOpen: () => !backdrop.hidden,
    open,
    openStandalone,
    save,
    exportCurrentAsPdf,
    close,
  };
}
