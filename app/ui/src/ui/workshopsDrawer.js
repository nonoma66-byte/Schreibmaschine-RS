import { parseDelimitedText } from "../editor/prosaBlocks.js";
import { importedTableToModalData, parseHtmlTable } from "../editor/tableHtmlImport.js";
import { loadWasmModule } from "../wasmLoader.js";
import { repeatBlindtext } from "./blindtext.js";

const DIAGRAM_TEMPLATES = {
  flowchart: `%% sm: style=neutral width=85%
flowchart LR
    A[Idee] --> B[Entwurf]
    B --> C[Lektorat]
    C --> D[Buch-PDF]`,
  bar: `%% sm: style=schraffur-sw width=85% caption="Beispiel-Balkendiagramm"
xychart-beta
    title "Quartalszahlen"
    x-axis ["Q1", "Q2", "Q3", "Q4"]
    y-axis "Wert" 0 --> 120
    bar "2026" [45, 72, 68, 98]`,
  line: `%% sm: style=neutral width=85% caption="Verlaufskurve"
xychart-beta
    title "Entwicklung"
    x-axis ["2022", "2023", "2024", "2025", "2026"]
    y-axis "Index" 0 --> 100
    line "Wert" [20, 38, 52, 71, 88]`,
  pie: `%% sm: style=pastell width=75% caption="Verteilung"
pie showData
    title Anteile
    "Gruppe A" : 45
    "Gruppe B" : 35
    "Gruppe C" : 20`,
  sequence: `%% sm: style=neutral width=90%
sequenceDiagram
    Autor->>Editor: Text eingeben
    Editor->>Typst: Satz berechnen
    Typst-->>Autor: Druckfertiges PDF`,
};

const SYMBOL_GROUPS = [
  {
    id: "fractions",
    label: "Brüche & Wurzeln",
    symbols: [
      { label: "a/b", insert: "(a)/(b)", title: "Bruch" },
      { label: "√x", insert: "sqrt(x)", title: "Quadratwurzel" },
      { label: "ⁿ√x", insert: "root(n, x)", title: "n-te Wurzel" },
      { label: "x²", insert: "x^2", title: "Hochgestellt" },
      { label: "xᵢ", insert: "x_i", title: "Tiefgestellt" },
      { label: "|x|", insert: "abs(x)", title: "Betrag" },
      { label: "x̄", insert: "overline(x)", title: "Überstrich" },
      { label: "x⃗", insert: "arrow(x)", title: "Vektorpfeil" },
    ],
  },
  {
    id: "greek",
    label: "Griechisch",
    symbols: [
      { label: "α", insert: "alpha", title: "alpha" },
      { label: "β", insert: "beta", title: "beta" },
      { label: "γ", insert: "gamma", title: "gamma" },
      { label: "δ", insert: "delta", title: "delta" },
      { label: "ε", insert: "epsilon", title: "epsilon" },
      { label: "θ", insert: "theta", title: "theta" },
      { label: "λ", insert: "lambda", title: "lambda" },
      { label: "μ", insert: "mu", title: "mu" },
      { label: "π", insert: "pi", title: "pi" },
      { label: "σ", insert: "sigma", title: "sigma" },
      { label: "φ", insert: "phi", title: "phi" },
      { label: "ω", insert: "omega", title: "omega" },
      { label: "Δ", insert: "Delta", title: "Delta" },
      { label: "Σ", insert: "Sigma", title: "Sigma" },
      { label: "Ω", insert: "Omega", title: "Omega" },
    ],
  },
  {
    id: "operators",
    label: "Operatoren",
    symbols: [
      { label: "±", insert: "plus.minus", title: "Plusminus" },
      { label: "×", insert: "times", title: "Mal" },
      { label: "·", insert: "dot.op", title: "Malpunkt" },
      { label: "≠", insert: "eq.not", title: "Ungleich" },
      { label: "≤", insert: "<=", title: "Kleiner gleich" },
      { label: "≥", insert: ">=", title: "Größer gleich" },
      { label: "≈", insert: "approx", title: "Ungefähr" },
      { label: "∞", insert: "oo", title: "Unendlich" },
      { label: "∈", insert: "in", title: "Element von" },
      { label: "→", insert: "->", title: "Pfeil rechts" },
      { label: "⇒", insert: "=>", title: "Implikation" },
      { label: "∀", insert: "forall", title: "Für alle" },
    ],
  },
  {
    id: "sums",
    label: "Summen & Integrale",
    symbols: [
      { label: "∑", insert: "sum_(i=1)^n ", title: "Summe" },
      { label: "∏", insert: "product_(i=1)^n ", title: "Produkt" },
      { label: "∫", insert: "integral_a^b f(x) dif x", title: "Integral" },
      { label: "∮", insert: "integral.cont ", title: "Kurvenintegral" },
      { label: "lim", insert: "lim_(x -> oo) ", title: "Grenzwert" },
      { label: "∂", insert: "partial / (partial x)", title: "Partielle Ableitung" },
      { label: "∇", insert: "nabla ", title: "Nabla" },
    ],
  },
  {
    id: "matrices",
    label: "Klammern & Matrizen",
    symbols: [
      { label: "(a; b)", insert: "vec(a, b)", title: "Vektor" },
      { label: "[M]", insert: "mat(delim: \"[\", a, b; c, d)", title: "2×2-Matrix" },
      { label: "(M)", insert: "mat(a, b; c, d)", title: "2×2-Matrix (rund)" },
      { label: "{ …", insert: "cases(a & \"falls\" x >= 0, b & \"sonst\")", title: "Fallunterscheidung" },
      { label: "(n k)", insert: "binom(n, k)", title: "Binomialkoeffizient" },
      { label: "⌊x⌋", insert: "floor(x)", title: "Abrunden" },
      { label: "⌈x⌉", insert: "ceil(x)", title: "Aufrunden" },
    ],
  },
];

/**
 * Steuert den einheitlichen rechten Rand-Reiter „Werkstätten“ (Diagramme, Tabellen, Formeln).
 */
export function setupWorkshopsDrawer({
  openDrawer,
  openDiagramModal,
  openTableModal,
  linkCsv,
  insertDiagramCode,
  insertFormula,
  insertImage,
  insertImageRow,
  insertAusbruch,
  insertVollbild,
  insertVakat,
  insertTwoColumns,
  insertColumnBreak,
  insertInfobox2,
  openVectorizeModal,
  insertSetzkastenSnippet,
  insertVignetteName,
  openSetzkastenSettings,
  insertCookIntoDoc,
  insertEmptyRecipe,
  openStandaloneCook,
  newCookRecipe,
  blindtextStore,
  insertBlindtext,
  openHistcalc,
  openZeitstrahl,
  openOcrFraktur,
  openBuchApparat,
  openFachsatz,
  openWebSchaeler,
  openAbcjs,
  promptForName,
  renderMathSvg,
  getMathColor,
  notify,
}) {
  const tabBtns = [...document.querySelectorAll("[data-ws-tab]")];
  const panes = {
    diagrams: document.getElementById("ws-pane-diagrams"),
    tables: document.getElementById("ws-pane-tables"),
    formulas: document.getElementById("ws-pane-formulas"),
    images: document.getElementById("ws-pane-images"),
    setzkasten: document.getElementById("ws-pane-setzkasten"),
    recipes: document.getElementById("ws-pane-recipes"),
    blindtext: document.getElementById("ws-pane-blindtext"),
  };

  const formulaInput = document.getElementById("ws-formula-input");
  const formulaPreview = document.getElementById("ws-formula-preview");
  const formulaNumWrap = document.getElementById("ws-formula-num-wrap");
  const formulaNumbered = document.getElementById("ws-formula-numbered");
  const formulaLabel = document.getElementById("ws-formula-label");
  const formulaApplyBtn = document.getElementById("ws-btn-formula-apply");
  const symbolGroupsEl = document.getElementById("ws-symbol-groups");
  const symbolGridEl = document.getElementById("ws-symbol-grid");

  let activeSymbolGroup = SYMBOL_GROUPS[0].id;
  let editReplaceCallback = null;
  let previewTimer = null;

  function setTab(tabId) {
    for (const btn of tabBtns) {
      const isMatch = btn.dataset.wsTab === tabId;
      btn.classList.toggle("is-active", isMatch);
      btn.setAttribute("aria-selected", String(isMatch));
    }
    for (const [id, pane] of Object.entries(panes)) {
      if (pane) pane.hidden = id !== tabId;
    }
    if (tabId === "formulas") {
      scheduleFormulaPreview();
    }
  }

  function getFormulaDisplay() {
    const checked = document.querySelector('input[name="ws-formula-display"]:checked');
    return checked?.value === "block";
  }

  function setFormulaDisplay(isBlock) {
    const target = document.querySelector(
      `input[name="ws-formula-display"][value="${isBlock ? "block" : "inline"}"]`,
    );
    if (target) target.checked = true;
    formulaNumWrap.hidden = !isBlock;
  }

  function scheduleFormulaPreview() {
    if (previewTimer) clearTimeout(previewTimer);
    previewTimer = setTimeout(async () => {
      const raw = formulaInput.value.trim();
      if (!raw) {
        formulaPreview.innerHTML = '<span class="field-hint">Live-Vorschau erscheint hier…</span>';
        return;
      }
      if (typeof renderMathSvg !== "function") {
        formulaPreview.textContent = getFormulaDisplay() ? `$ ${raw} $` : `$${raw}$`;
        return;
      }
      try {
        const svg = await renderMathSvg(raw, getFormulaDisplay(), getMathColor?.() || null);
        formulaPreview.innerHTML = svg;
      } catch (err) {
        formulaPreview.innerHTML = "";
        const errDiv = document.createElement("div");
        errDiv.className = "cm-block-widget-error";
        errDiv.textContent = String(err?.message || err);
        formulaPreview.append(errDiv);
      }
    }, 180);
  }

  function insertIntoFormulaInput(snippet) {
    const start = formulaInput.selectionStart ?? formulaInput.value.length;
    const end = formulaInput.selectionEnd ?? start;
    const before = formulaInput.value.slice(0, start);
    const after = formulaInput.value.slice(end);
    formulaInput.value = `${before}${snippet}${after}`;
    formulaInput.focus();
    const pos = start + snippet.length;
    formulaInput.setSelectionRange(pos, pos);
    scheduleFormulaPreview();
  }

  function renderSymbolPalette() {
    symbolGroupsEl.innerHTML = "";
    symbolGridEl.innerHTML = "";

    for (const grp of SYMBOL_GROUPS) {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = `ws-sym-tab${grp.id === activeSymbolGroup ? " is-active" : ""}`;
      btn.textContent = grp.label;
      btn.addEventListener("click", () => {
        activeSymbolGroup = grp.id;
        renderSymbolPalette();
      });
      symbolGroupsEl.append(btn);
    }

    const active = SYMBOL_GROUPS.find((g) => g.id === activeSymbolGroup) || SYMBOL_GROUPS[0];
    for (const sym of active.symbols) {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "ws-sym-btn";
      btn.textContent = sym.label;
      btn.title = `${sym.title} (${sym.insert})`;
      btn.addEventListener("click", () => insertIntoFormulaInput(sym.insert));
      symbolGridEl.append(btn);
    }
  }

  function buildTypstFormula() {
    const raw = formulaInput.value.trim();
    if (!raw) return "";
    const isBlock = getFormulaDisplay();
    if (!isBlock) {
      return `$${raw}$`;
    }
    if (formulaNumbered.checked) {
      const cleanLabel = formulaLabel.value.trim().replace(/[^A-Za-z0-9_.:-]/g, "");
      const labelName = cleanLabel || `eq:g${Date.now().toString().slice(-4)}`;
      return `$ ${raw} $ <${labelName}>`;
    }
    return `$ ${raw} $`;
  }

  function openFormulaEditor(span = null, onReplace = null) {
    openDrawer?.("workshops");
    setTab("formulas");
    if (span) {
      editReplaceCallback = typeof onReplace === "function" ? onReplace : null;
      formulaInput.value = span.formula || "";
      setFormulaDisplay(Boolean(span.display));
      formulaNumbered.checked = Boolean(span.label);
      formulaLabel.value = span.label || "";
      formulaApplyBtn.textContent = "Aktualisieren";
    } else {
      editReplaceCallback = null;
      formulaApplyBtn.textContent = "Einfügen";
    }
    scheduleFormulaPreview();
    setTimeout(() => formulaInput.focus(), 40);
  }

  for (const btn of tabBtns) {
    btn.addEventListener("click", () => setTab(btn.dataset.wsTab));
  }

  // Diagramme
  document.getElementById("ws-btn-open-diagram-modal").addEventListener("click", () => {
    openDiagramModal?.({});
  });
  for (const tplBtn of document.querySelectorAll("[data-diagram-tpl]")) {
    tplBtn.addEventListener("click", () => {
      const tpl = DIAGRAM_TEMPLATES[tplBtn.dataset.diagramTpl];
      if (tpl) insertDiagramCode?.(tpl);
    });
  }

  // Tabellen
  document.getElementById("ws-btn-open-table-modal").addEventListener("click", () => {
    openTableModal?.({});
  });
  document.getElementById("ws-btn-table-clipboard").addEventListener("click", async () => {
    let html = "";
    let raw = "";
    try {
      if (navigator.clipboard?.read) {
        const items = await navigator.clipboard.read();
        for (const item of items) {
          if (!html && item.types.includes("text/html")) {
            html = await (await item.getType("text/html")).text();
          }
          if (!raw && item.types.includes("text/plain")) {
            raw = await (await item.getType("text/plain")).text();
          }
        }
      }
    } catch {
      // Fallback unten
    }
    if (html) {
      const parsedHtml = parseHtmlTable(html);
      if (parsedHtml) {
        openTableModal?.({ initialTableData: importedTableToModalData(parsedHtml) });
        return;
      }
    }
    if (!raw) {
      try {
        if (navigator.clipboard?.readText) raw = await navigator.clipboard.readText();
      } catch {
        raw = "";
      }
    }
    if (!raw || !raw.trim()) {
      raw = window.prompt("Tabellendaten (Excel/Calc/CSV/TSV) hier einfügen:") || "";
    }
    if (!raw.trim()) return;
    const { rows } = parseDelimitedText(raw);
    if (rows.length === 0) {
      notify?.("Keine Tabellendaten erkannt.", true);
      return;
    }
    openTableModal?.({ initialRows: rows });
  });
  document.getElementById("ws-btn-link-csv").addEventListener("click", () => {
    linkCsv?.();
  });

  // Formeln
  document.querySelectorAll('input[name="ws-formula-display"]').forEach((radio) => {
    radio.addEventListener("change", () => {
      formulaNumWrap.hidden = !getFormulaDisplay();
      scheduleFormulaPreview();
    });
  });
  formulaInput.addEventListener("input", scheduleFormulaPreview);
  formulaApplyBtn.addEventListener("click", () => {
    const typst = buildTypstFormula();
    if (!typst) {
      notify?.("Bitte zuerst eine Formel eingeben.", true);
      return;
    }
    if (editReplaceCallback) {
      editReplaceCallback(typst);
      editReplaceCallback = null;
      formulaApplyBtn.textContent = "Einfügen";
    } else {
      insertFormula?.(typst, getFormulaDisplay());
    }
  });
  document.getElementById("ws-btn-formula-clear").addEventListener("click", () => {
    editReplaceCallback = null;
    formulaApplyBtn.textContent = "Einfügen";
    formulaInput.value = "";
    formulaNumbered.checked = false;
    formulaLabel.value = "";
    scheduleFormulaPreview();
    formulaInput.focus();
  });

  // Bilder & Buch-Layout (Spec 016)
  document.getElementById("ws-btn-insert-image")?.addEventListener("click", () => insertImage?.());
  document.getElementById("ws-btn-insert-image-row")?.addEventListener("click", () => insertImageRow?.());
  document.getElementById("ws-btn-insert-ausbruch-aussen")?.addEventListener("click", () => insertAusbruch?.("aussen"));
  document.getElementById("ws-btn-insert-ausbruch-rand")?.addEventListener("click", () => insertAusbruch?.("rand"));
  document.getElementById("ws-btn-insert-vollbild")?.addEventListener("click", () => {
    insertVollbild?.({
      height: document.getElementById("ws-vb-height")?.value || "100%",
      position: document.getElementById("ws-vb-pos")?.value || "oben",
      side: document.getElementById("ws-vb-side")?.value || "auto",
      after: document.getElementById("ws-vb-after")?.value || "auto",
      boxPosition: document.getElementById("ws-vb-box-pos")?.value || "unten-links",
      boxStyle: document.getElementById("ws-vb-box-style")?.value || "hell",
      withOverlay: Boolean(document.getElementById("ws-vb-overlay")?.checked),
    });
  });
  document.getElementById("ws-btn-insert-vakat")?.addEventListener("click", () => insertVakat?.());
  document.getElementById("ws-btn-insert-twocol")?.addEventListener("click", () => {
    insertTwoColumns?.({
      withLine: Boolean(document.getElementById("ws-twocol-line")?.checked),
    });
  });
  document.getElementById("ws-btn-insert-colbreak")?.addEventListener("click", () => insertColumnBreak?.());
  document.getElementById("ws-btn-insert-infobox2")?.addEventListener("click", () => {
    insertInfobox2?.({
      variant: document.getElementById("ws-ib-variant")?.value || "hinweis",
      style: document.getElementById("ws-ib-style")?.value || "linie",
      radius: document.getElementById("ws-ib-radius")?.value || "3pt",
      sw: Boolean(document.getElementById("ws-ib-sw")?.checked),
      icon: document.getElementById("ws-ib-icon")?.checked ?? true,
    });
  });
  document.getElementById("ws-btn-open-vectorize-modal")?.addEventListener("click", () => openVectorizeModal?.());
  document.getElementById("ws-btn-insert-szene")?.addEventListener("click", () => insertSetzkastenSnippet?.("szene"));
  document.getElementById("ws-btn-insert-initiale")?.addEventListener("click", () => insertSetzkastenSnippet?.("initiale"));
  document.getElementById("ws-btn-insert-brief")?.addEventListener("click", () => insertSetzkastenSnippet?.("brief"));
  document.getElementById("ws-btn-insert-zierkasten")?.addEventListener("click", () => insertSetzkastenSnippet?.("zierkasten"));
  document.getElementById("ws-btn-insert-vignette")?.addEventListener("click", () => insertSetzkastenSnippet?.("vignette"));
  document.getElementById("ws-btn-open-sk-layout")?.addEventListener("click", () => openSetzkastenSettings?.());

  // Spec 030: Prozeduraler Zierrat (zierrat.wasm) Live-Vorschau im Setzkasten
  const zrKindEl = document.getElementById("ws-zr-kind");
  const zrStyleEl = document.getElementById("ws-zr-style");
  const zrLetterEl = document.getElementById("ws-zr-letter");
  const zrLinesEl = document.getElementById("ws-zr-lines");
  const zrSeedEl = document.getElementById("ws-zr-seed");
  const zrModeEl = document.getElementById("ws-zr-colormode");
  const zrAccentEl = document.getElementById("ws-zr-accent");
  const zrPreviewEl = document.getElementById("ws-zr-preview");
  let zrWasmPromise = null;

  async function renderZierratPreview() {
    if (!zrPreviewEl || !zrKindEl) return;
    try {
      if (!zrWasmPromise) {
        zrWasmPromise = loadWasmModule({ pluginId: "zierrat", file: "zierrat.wasm" }).catch((err) => {
          zrWasmPromise = null;
          throw err;
        });
      }
      const handle = await zrWasmPromise;
      const kind = zrKindEl.value || "initial_plate";
      const lines = parseInt(zrLinesEl?.value || "3", 10) || 3;
      const szMm = lines === 2 ? 12 : lines === 4 ? 22 : 17;
      const resp = handle.callJson("render_ornament", {
        kind,
        style: zrStyleEl?.value || "rahmen",
        width_mm: kind === "frame" ? 80 : kind === "divider" ? 90 : szMm,
        height_mm: kind === "frame" ? 28 : kind === "divider" ? 6 : szMm,
        seed: parseInt(zrSeedEl?.value || "42", 10) || 42,
        color_mode: zrModeEl?.value || "buchdruck-sw",
        primary: "currentColor",
        accent: zrAccentEl?.value || "#9e1b1b",
        letter: kind === "initial_plate" ? zrLetterEl?.value || "E" : "",
      });
      if (resp?.ok && resp.svg) {
        zrPreviewEl.innerHTML = resp.svg;
      } else {
        zrPreviewEl.textContent = resp?.error || "Vorschau nicht verfügbar.";
      }
    } catch {
      zrPreviewEl.innerHTML = '<span class="field-hint">zierrat.wasm wird geladen / nicht aktiv.</span>';
    }
  }

  [zrKindEl, zrStyleEl, zrLinesEl, zrModeEl].forEach((el) => el?.addEventListener("change", renderZierratPreview));
  [zrLetterEl, zrSeedEl, zrAccentEl].forEach((el) => el?.addEventListener("input", renderZierratPreview));
  document.getElementById("ws-tab-setzkasten")?.addEventListener("click", renderZierratPreview);
  document.getElementById("ws-btn-insert-zierrat")?.addEventListener("click", () => {
    const kind = zrKindEl?.value || "initial_plate";
    const stil = zrStyleEl?.value || "rahmen";
    const seed = parseInt(zrSeedEl?.value || "42", 10) || 42;
    const lines = parseInt(zrLinesEl?.value || "3", 10) || 3;
    const letter = (zrLetterEl?.value || "E").trim() || "E";
    if (kind === "initial_plate") {
      insertSetzkastenSnippet?.(`#initiale(stil: "${stil}", zeilen: ${lines}, seed: ${seed})[${letter}]`);
    } else if (kind === "frame") {
      insertSetzkastenSnippet?.(`#zierkasten(stil: "${stil}", hoehe: 5cm, seed: ${seed})[\n  Motto oder Zitat\n]`);
    } else {
      insertSetzkastenSnippet?.(`#szene`);
    }
  });

  const skStatusEl = document.getElementById("ws-sk-status");
  const skVignettesEl = document.getElementById("ws-sk-vignettes");

  function updateSetzkastenInfo({ packageName = "", vignettes = [] } = {}) {
    if (skStatusEl) {
      if (packageName) {
        const countText = vignettes.length > 0 ? ` · ${vignettes.length} Vignette${vignettes.length === 1 ? "" : "n"}` : "";
        skStatusEl.textContent = `Aktiv: ${packageName}${countText}`;
      } else {
        skStatusEl.textContent = "Kein Stilpaket aktiv (wählbar im Layout-Drawer).";
      }
    }
    if (skVignettesEl) {
      skVignettesEl.innerHTML = "";
      for (const name of vignettes) {
        const btn = document.createElement("button");
        btn.type = "button";
        btn.className = "btn sm-btn";
        btn.textContent = `◆ ${name}`;
        btn.title = `#vignette("${name}") einfügen`;
        btn.addEventListener("click", () => insertVignetteName?.(name));
        skVignettesEl.append(btn);
      }
    }
  }
  document.getElementById("ws-btn-insert-cook-into-doc")?.addEventListener("click", () => {
    insertCookIntoDoc?.();
  });
  document.getElementById("ws-btn-insert-empty-recipe")?.addEventListener("click", () => {
    insertEmptyRecipe?.();
  });
  document.getElementById("ws-btn-open-standalone-cook")?.addEventListener("click", () => openStandaloneCook?.());
  document.getElementById("ws-btn-new-cook-recipe")?.addEventListener("click", () => newCookRecipe?.());

  // Blindtext-Tab (editierbar, gespeichert in plugin_configs/blindtext.toml)
  const btSelect = document.getElementById("ws-bt-select");
  const btName = document.getElementById("ws-bt-name");
  const btRepeats = document.getElementById("ws-bt-repeats");
  const btText = document.getElementById("ws-bt-text");
  const btBtnNew = document.getElementById("ws-bt-btn-new");
  const btBtnDelete = document.getElementById("ws-bt-btn-delete");
  const btBtnSave = document.getElementById("ws-bt-btn-save");
  const btBtnReset = document.getElementById("ws-bt-btn-reset");
  const btBtnInsert = document.getElementById("ws-bt-btn-insert");

  let activeBtId = "";

  function syncBlindtextForm(id = activeBtId) {
    if (!blindtextStore || !btSelect) return;
    const items = blindtextStore.list();
    if (items.length === 0) return;
    const selected = items.find((p) => p.id === id) || items[0];
    activeBtId = selected.id;
    btSelect.innerHTML = "";
    for (const p of items) {
      const opt = document.createElement("option");
      opt.value = p.id;
      opt.textContent = p.builtin ? p.name : `${p.name} (Eigene)`;
      btSelect.append(opt);
    }
    btSelect.value = selected.id;
    if (btName) {
      btName.value = selected.name;
      btName.disabled = Boolean(selected.builtin);
    }
    if (btText) btText.value = selected.text;
    if (btBtnDelete) btBtnDelete.disabled = Boolean(selected.builtin);
    if (btBtnReset) btBtnReset.hidden = !selected.builtin;
  }

  btSelect?.addEventListener("change", () => syncBlindtextForm(btSelect.value));
  btBtnSave?.addEventListener("click", async () => {
    if (!blindtextStore || !activeBtId) return;
    try {
      await blindtextStore.savePreset({
        id: activeBtId,
        name: btName?.value || "",
        text: btText?.value || "",
      });
      syncBlindtextForm(activeBtId);
      notify?.("Blindtext-Vorlage gespeichert.");
    } catch (err) {
      notify?.(`Speichern fehlgeschlagen: ${err}`, true);
    }
  });
  btBtnReset?.addEventListener("click", async () => {
    if (!blindtextStore || !activeBtId) return;
    try {
      await blindtextStore.resetPreset(activeBtId);
      syncBlindtextForm(activeBtId);
      notify?.("Standardvorlage wiederhergestellt.");
    } catch (err) {
      notify?.(`Zurücksetzen fehlgeschlagen: ${err}`, true);
    }
  });
  btBtnNew?.addEventListener("click", async () => {
    if (!blindtextStore) return;
    const title = (await promptForName?.({
      title: "Neue Blindtext-Vorlage",
      label: "Name der Vorlage",
      initialValue: "",
      placeholder: "z. B. Dialogprobe",
      confirmLabel: "Anlegen",
    })) || "";
    if (!title.trim()) return;
    try {
      const created = await blindtextStore.createPreset(title.trim(), btText?.value || "");
      syncBlindtextForm(created.id);
      notify?.(`Vorlage angelegt: ${created.name}`);
    } catch (err) {
      notify?.(`Anlegen fehlgeschlagen: ${err}`, true);
    }
  });
  btBtnDelete?.addEventListener("click", async () => {
    if (!blindtextStore || !activeBtId) return;
    try {
      const ok = await blindtextStore.deletePreset(activeBtId);
      if (ok) {
        syncBlindtextForm("");
        notify?.("Eigene Blindtext-Vorlage gelöscht.");
      }
    } catch (err) {
      notify?.(`Löschen fehlgeschlagen: ${err}`, true);
    }
  });
  btBtnInsert?.addEventListener("click", () => {
    const raw = repeatBlindtext(btText?.value || "", btRepeats?.value || 1);
    if (!raw) {
      notify?.("Kein Blindtext zum Einfügen vorhanden.", true);
      return;
    }
    insertBlindtext?.(raw);
  });

  document.getElementById("ws-btn-open-histcalc")?.addEventListener("click", () => {
    openHistcalc?.();
  });
  document.getElementById("ws-btn-open-zeitstrahl")?.addEventListener("click", () => {
    openZeitstrahl?.();
  });
  document.getElementById("ws-btn-open-ocr-fraktur")?.addEventListener("click", () => {
    openOcrFraktur?.();
  });
  document.getElementById("ws-btn-open-buch-apparat")?.addEventListener("click", () => {
    openBuchApparat?.();
  });
  document.getElementById("ws-btn-open-fachsatz")?.addEventListener("click", () => {
    openFachsatz?.();
  });
  document.getElementById("ws-btn-open-web-schaeler")?.addEventListener("click", () => {
    openWebSchaeler?.();
  });
  document.getElementById("ws-btn-open-abcjs")?.addEventListener("click", () => {
    openAbcjs?.();
  });

  renderSymbolPalette();
  syncBlindtextForm("");
  formulaNumWrap.hidden = !getFormulaDisplay();

  return {
    setTab,
    openFormulaEditor,
    refreshFormulaPreview: scheduleFormulaPreview,
    refreshBlindtext: () => syncBlindtextForm(activeBtId),
    updateSetzkastenInfo,
  };
}
