import { parseDelimitedText } from "../editor/prosaBlocks.js";

const DEFAULT_PATTERNS = [
  { id: "vollton", label: "Vollton Schwarz" },
  { id: "weiss", label: "Reines Weiß" },
  { id: "diag-rechts", label: "Diagonal rechts" },
  { id: "diag-links", label: "Diagonal links" },
  { id: "wellen", label: "Wellen (waag.)" },
  { id: "waagerecht", label: "Waagerecht" },
  { id: "senkrecht", label: "Senkrecht" },
  { id: "kreuz", label: "Kreuzschraffur" },
  { id: "punkte", label: "Punkt-Raster" },
  { id: "wellen-diag", label: "Wellen (diag.)" },
];

function parseSmHeaderFallback(code) {
  const lines = String(code || "").split(/\r?\n/);
  const first = (lines[0] || "").trim();
  const meta = { style: "neutral", width: "92%", caption: "", body: String(code || "") };
  const m = first.match(/^%%\s*sm\s*:\s*(.*)$/i);
  if (!m) return meta;
  const rest = m[1];
  const sm = rest.match(/\bstyle=([A-Za-z0-9_-]+)/i);
  if (sm) meta.style = sm[1].toLowerCase();
  const wm = rest.match(/\bwidth=([0-9]+(?:\.[0-9]+)?%)/i);
  if (wm) meta.width = wm[1];
  const cm = rest.match(/\bcaption="((?:\\"|[^"])*)"/i);
  if (cm) meta.caption = cm[1].replace(/\\"/g, '"');
  meta.body = lines.slice(1).join("\n");
  return meta;
}

function buildHeaderLine({ style, width, caption }) {
  const parts = [`style=${style || "neutral"}`, `width=${width || "92%"}`];
  const cap = String(caption || "").trim();
  if (cap) parts.push(`caption="${cap.replace(/"/g, '\\"')}"`);
  return `%% sm: ${parts.join(" ")}`;
}

function parseChartBlockFallback(code) {
  const lines = String(code || "").split(/\r?\n/);
  const cfg = {
    type: "bar",
    style: "buchdruck-sw",
    width: "85%",
    title: "",
    caption: "",
    source: "",
    patterns: [],
    clear_label_bg: true,
    center_label: "",
    rows: [],
  };
  let sep = -1;
  for (let i = 0; i < lines.length; i += 1) {
    const t = lines[i].trim();
    if (t === "---") {
      sep = i;
      break;
    }
    const m = t.match(/^([a-zA-ZäöüÄÖÜ_]+)\s*:\s*(.*)$/);
    if (!m) continue;
    const k = m[1].toLowerCase();
    const v = m[2].trim().replace(/^["']|["']$/g, "");
    if (k === "typ" || k === "type") cfg.type = v.toLowerCase();
    else if (k === "stil" || k === "style") cfg.style = v.toLowerCase();
    else if (k === "breite" || k === "width") cfg.width = v || "85%";
    else if (k === "titel" || k === "title") cfg.title = v;
    else if (k === "unterschrift" || k === "caption") cfg.caption = v;
    else if (k === "quelle" || k === "source") cfg.source = v;
    else if (k === "zentrum" || k === "center_label") cfg.center_label = v;
    else if (k === "labels_freistellen" || k === "clear_label_bg") cfg.clear_label_bg = !/^(false|nein|0|no)$/i.test(v);
    else if (k === "muster" || k === "patterns") {
      cfg.patterns = m[2].replace(/^\[|\]$/g, "").split(",").map((p) => p.trim()).filter(Boolean);
    }
  }
  if (sep !== -1) {
    cfg.rows = lines
      .slice(sep + 1)
      .map((l) => l.trim())
      .filter(Boolean)
      .map((l) => l.split(l.includes("\t") ? "\t" : l.includes(";") ? ";" : l.includes("|") ? "|" : ",").map((c) => c.trim()));
  }
  return cfg;
}

function serializeChartBlockFallback(cfg) {
  const q = (s) => `"${String(s || "").replace(/"/g, '\\"')}"`;
  const lines = [
    `typ: ${cfg.type || "bar"}`,
    `stil: ${cfg.style || "buchdruck-sw"}`,
    `breite: ${cfg.width || "85%"}`,
  ];
  if (cfg.title?.trim()) lines.push(`titel: ${q(cfg.title.trim())}`);
  if (cfg.caption?.trim()) lines.push(`unterschrift: ${q(cfg.caption.trim())}`);
  if (cfg.source?.trim()) lines.push(`quelle: ${cfg.source.trim()}`);
  if (cfg.patterns?.length) lines.push(`muster: [${cfg.patterns.join(", ")}]`);
  lines.push(`labels_freistellen: ${cfg.clear_label_bg === false ? "false" : "true"}`);
  if (cfg.center_label?.trim()) lines.push(`zentrum: ${q(cfg.center_label.trim())}`);
  if (!cfg.source?.trim() && cfg.rows?.length) {
    lines.push("---");
    for (const r of cfg.rows) lines.push(r.map((c) => String(c ?? "").trim()).join(" ; "));
  }
  return lines.join("\n");
}

/**
 * Vereinte Diagramm- & Daten-Werkstatt (Spec 029):
 * - Modus "data": Buchdruck-Datendiagramme (```chart via buchdiagramm.wasm)
 * - Modus "code": Strukturdiagramme (```mermaid via mermaid.min.js)
 */
export function setupDiagramModal({
  getProjectDir = null,
  listProjectDataFiles = null,
  readCsvFull = null,
  onInsertNew,
  notify,
}) {
  const backdrop = document.getElementById("diagram-modal-backdrop");
  const titleEl = document.getElementById("diagram-modal-title");
  const styleSel = document.getElementById("diagram-style");
  const widthSel = document.getElementById("diagram-width");
  const captionInput = document.getElementById("diagram-caption");
  const modeDataBtn = document.getElementById("diagram-mode-data");
  const modeCodeBtn = document.getElementById("diagram-mode-code");
  const paneData = document.getElementById("diagram-pane-data");
  const paneCode = document.getElementById("diagram-pane-code");
  const dataTypeSel = document.getElementById("diagram-data-type");
  const chartStyleSel = document.getElementById("diagram-chart-style");
  const dataTitleInput = document.getElementById("diagram-data-title");
  const centerWrap = document.getElementById("diagram-center-wrap");
  const centerInput = document.getElementById("diagram-chart-center");
  const clearBgCheck = document.getElementById("diagram-chart-clear-bg");
  const csvSourceSel = document.getElementById("diagram-csv-source");
  const patternBar = document.getElementById("diagram-pattern-bar");
  const gridHost = document.getElementById("diagram-data-grid-host");
  const codeInput = document.getElementById("diagram-code-input");
  const previewHost = document.getElementById("diagram-preview-host");

  let mode = "data";
  let editingLanguage = null;
  let onApplyCallback = null;
  let dataRows = [
    ["Bestand", "1820", "1830"],
    ["Urkunden", "42", "51"],
    ["Akten", "28", "32"],
    ["Karten", "18", "21"],
    ["Briefe", "12", "19"],
  ];
  let patterns = ["vollton", "weiss", "diag-rechts", "wellen", "punkte"];
  let previewTimer = null;

  function getPatternsList() {
    return window.__smMermaidWorkshop?.chartPatterns || DEFAULT_PATTERNS;
  }

  function isSegmentChart() {
    return dataTypeSel.value === "pie" || dataTypeSel.value === "doughnut";
  }

  function getPatternTargets() {
    if (isSegmentChart()) {
      return dataRows.slice(1).map((r, i) => String(r[0] || `Segment ${i + 1}`).trim());
    }
    const header = dataRows[0] || [];
    if (header.length <= 2) {
      return dataRows.slice(1).map((r, i) => String(r[0] || `Balken ${i + 1}`).trim());
    }
    return header.slice(1).map((h, i) => String(h || `Reihe ${i + 1}`).trim());
  }

  function renderPatternBar() {
    if (!patternBar) return;
    patternBar.innerHTML = "";
    const targets = getPatternTargets().slice(0, 10);
    const avail = getPatternsList();
    targets.forEach((lbl, idx) => {
      if (!patterns[idx]) patterns[idx] = avail[idx % avail.length].id;
      const chip = document.createElement("label");
      chip.className = "ws-pattern-chip";
      const sp = document.createElement("span");
      sp.textContent = lbl.length > 14 ? `${lbl.slice(0, 13)}…` : lbl;
      const sel = document.createElement("select");
      sel.className = "field-control";
      for (const p of avail) {
        const opt = document.createElement("option");
        opt.value = p.id;
        opt.textContent = p.label;
        if (p.id === patterns[idx]) opt.selected = true;
        sel.append(opt);
      }
      sel.addEventListener("change", () => {
        patterns[idx] = sel.value;
        schedulePreview();
      });
      chip.append(sp, sel);
      patternBar.append(chip);
    });
    if (centerWrap) centerWrap.hidden = dataTypeSel.value !== "doughnut";
  }

  function getChartConfig() {
    const targetCount = Math.min(10, getPatternTargets().length);
    return {
      type: dataTypeSel.value || "bar",
      style: chartStyleSel.value || "buchdruck-sw",
      width: widthSel.value || "85%",
      title: dataTitleInput.value || "",
      caption: captionInput.value || "",
      source: csvSourceSel.value || "",
      patterns: patterns.slice(0, Math.max(1, targetCount)),
      clear_label_bg: clearBgCheck.checked,
      center_label: centerInput.value || "",
      rows: dataRows,
    };
  }

  function getOutputPayload() {
    if (mode === "data") {
      const ser = window.__smMermaidWorkshop?.serializeChartBlock || serializeChartBlockFallback;
      return { language: "chart", code: ser(getChartConfig()) };
    }
    const body = parseSmHeaderFallback(codeInput.value).body;
    return {
      language: "mermaid",
      code: `${buildHeaderLine({
        style: styleSel.value,
        width: widthSel.value,
        caption: captionInput.value,
      })}\n${body.trim()}`,
    };
  }

  function schedulePreview() {
    if (previewTimer) clearTimeout(previewTimer);
    previewTimer = setTimeout(async () => {
      const api = window.__smMermaidWorkshop;
      if (!api) {
        previewHost.innerHTML =
          '<div class="field-hint">Diagramm-Plugin ist nicht aktiv (Plugins → Diagramm- &amp; Daten-Werkstatt aktivieren).</div>';
        return;
      }
      try {
        if (mode === "data") {
          const { svg, warnings } = await api.renderChartSvg(getChartConfig(), dataRows);
          previewHost.innerHTML = svg;
          if (warnings?.length) {
            const wEl = document.createElement("div");
            wEl.className = "field-hint";
            wEl.style.marginTop = "4px";
            wEl.textContent = `Hinweis: ${warnings.join(" · ")}`;
            previewHost.append(wEl);
          }
        } else {
          const svg = await api.renderPreviewSvg(getOutputPayload().code);
          previewHost.innerHTML = svg;
        }
      } catch (err) {
        previewHost.innerHTML = "";
        const errDiv = document.createElement("div");
        errDiv.className = "cm-block-widget-error";
        errDiv.textContent = `Vorschau-Fehler: ${err.message || err}`;
        previewHost.append(errDiv);
      }
    }, 120);
  }

  function setMode(nextMode) {
    mode = nextMode === "code" ? "code" : "data";
    modeDataBtn.classList.toggle("is-active", mode === "data");
    modeCodeBtn.classList.toggle("is-active", mode === "code");
    paneData.hidden = mode !== "data";
    paneCode.hidden = mode !== "code";
    schedulePreview();
  }

  function renderDataGrid() {
    gridHost.innerHTML = "";
    const table = document.createElement("table");
    table.className = "csv-edit-table";
    dataRows.forEach((row, rIdx) => {
      const tr = document.createElement("tr");
      row.forEach((cell, cIdx) => {
        const el = document.createElement(rIdx === 0 ? "th" : "td");
        const input = document.createElement("input");
        input.type = "text";
        input.className = "sm-table-cell-input";
        input.value = cell;
        input.addEventListener("input", () => {
          dataRows[rIdx][cIdx] = input.value;
          if (rIdx === 0 || cIdx === 0) renderPatternBar();
          schedulePreview();
        });
        el.append(input);
        tr.append(el);
      });
      table.append(tr);
    });
    gridHost.append(table);
    renderPatternBar();
  }

  async function refreshCsvSources(selected = "") {
    if (!csvSourceSel) return;
    csvSourceSel.innerHTML = '<option value="">Eingebettete Daten</option>';
    const dir = getProjectDir?.();
    if (!dir || typeof listProjectDataFiles !== "function") return;
    try {
      const files = (await listProjectDataFiles(dir)) || [];
      for (const rel of files) {
        const opt = document.createElement("option");
        opt.value = rel;
        opt.textContent = rel;
        if (rel === selected) opt.selected = true;
        csvSourceSel.append(opt);
      }
    } catch {
      // still
    }
  }

  async function loadSelectedCsv() {
    const dir = getProjectDir?.();
    const rel = csvSourceSel?.value;
    if (!dir || !rel || typeof readCsvFull !== "function") {
      notify?.("Bitte zuerst eine Projekt-CSV auswählen.", true);
      return;
    }
    try {
      const csv = await readCsvFull(dir, rel);
      if (!csv?.rows || csv.rows.length < 2) {
        notify?.("CSV enthält zu wenige Zeilen.", true);
        return;
      }
      dataRows = csv.rows.map((r) => [...r]);
      renderDataGrid();
      schedulePreview();
      notify?.(`CSV geladen: ${rel} (${dataRows.length} Zeilen).`);
    } catch (err) {
      notify?.(`CSV konnte nicht geladen werden: ${err}`, true);
    }
  }

  async function pasteCsvData() {
    let raw = "";
    try {
      if (navigator.clipboard?.readText) raw = await navigator.clipboard.readText();
    } catch {
      raw = "";
    }
    if (!raw?.trim()) raw = window.prompt("CSV/TSV-Daten hier einfügen:") || "";
    if (!raw.trim()) return;
    const { rows } = parseDelimitedText(raw);
    if (rows.length < 2) {
      notify?.("Keine verwertbaren Tabellenzeilen erkannt.", true);
      return;
    }
    csvSourceSel.value = "";
    dataRows = rows;
    renderDataGrid();
    schedulePreview();
    notify?.(`Daten übernommen (${rows.length} Zeilen).`);
  }

  function close() {
    backdrop.hidden = true;
    onApplyCallback = null;
    editingLanguage = null;
  }

  async function open({ language = null, code = null, onApply = null, initialMode = null } = {}) {
    onApplyCallback = typeof onApply === "function" ? onApply : null;
    editingLanguage = language;
    titleEl.textContent = onApplyCallback ? "Diagramm bearbeiten" : "Diagramm- & Daten-Werkstatt";

    let selectedCsv = "";
    if (language === "chart" && code) {
      const parseChart = window.__smMermaidWorkshop?.parseChartBlock || parseChartBlockFallback;
      const cfg = parseChart(code);
      dataTypeSel.value = cfg.type || "bar";
      chartStyleSel.value = cfg.style || "buchdruck-sw";
      widthSel.value = cfg.width || "85%";
      dataTitleInput.value = cfg.title || "";
      captionInput.value = cfg.caption || "";
      clearBgCheck.checked = cfg.clear_label_bg !== false;
      centerInput.value = cfg.center_label || "";
      patterns = cfg.patterns?.length ? [...cfg.patterns] : ["vollton", "weiss", "diag-rechts", "wellen"];
      selectedCsv = cfg.source || "";
      if (cfg.rows?.length >= 2) dataRows = cfg.rows.map((r) => [...r]);
      mode = "data";
    } else if (language === "mermaid" && code) {
      const meta = (window.__smMermaidWorkshop?.parseSmHeader || parseSmHeaderFallback)(code);
      styleSel.value = meta.style || "neutral";
      widthSel.value = meta.width || "92%";
      captionInput.value = meta.caption || "";
      codeInput.value = meta.body.trim();
      mode = "code";
    } else {
      dataTypeSel.value = "bar";
      chartStyleSel.value = "buchdruck-sw";
      widthSel.value = "85%";
      dataTitleInput.value = "Archivbestände";
      captionInput.value = "";
      clearBgCheck.checked = true;
      centerInput.value = "";
      dataRows = [
        ["Bestand", "1820", "1830"],
        ["Urkunden", "42", "51"],
        ["Akten", "28", "32"],
        ["Karten", "18", "21"],
        ["Briefe", "12", "19"],
      ];
      patterns = ["vollton", "weiss", "diag-rechts", "wellen", "punkte"];
      codeInput.value = "flowchart LR\n    A[Idee] --> B[Entwurf]\n    B --> C[Lektorat]\n    C --> D[Buch-PDF]";
      mode = initialMode || "data";
    }

    await refreshCsvSources(selectedCsv);
    if (selectedCsv && getProjectDir?.() && typeof readCsvFull === "function") {
      try {
        const csv = await readCsvFull(getProjectDir(), selectedCsv);
        if (csv?.rows?.length >= 2) dataRows = csv.rows.map((r) => [...r]);
      } catch {
        // Fallback auf vorhandene Zeilen
      }
    }

    renderDataGrid();
    modeDataBtn.classList.toggle("is-active", mode === "data");
    modeCodeBtn.classList.toggle("is-active", mode === "code");
    paneData.hidden = mode !== "data";
    paneCode.hidden = mode !== "code";
    backdrop.hidden = false;
    schedulePreview();
  }

  document.getElementById("diagram-btn-close").addEventListener("click", close);
  document.getElementById("diagram-btn-cancel").addEventListener("click", close);
  document.getElementById("diagram-btn-save").addEventListener("click", () => {
    const payload = getOutputPayload();
    if (onApplyCallback) {
      onApplyCallback(payload.code);
    } else if (onInsertNew) {
      onInsertNew(payload);
    }
    close();
  });

  modeDataBtn.addEventListener("click", () => {
    if (editingLanguage && editingLanguage !== "chart") {
      notify?.("Hinweis: Dieser Block ist ein Mermaid-Block. Für ```chart bitte einen neuen Block einfügen.");
    }
    setMode("data");
  });
  modeCodeBtn.addEventListener("click", () => {
    if (editingLanguage && editingLanguage !== "mermaid") {
      notify?.("Hinweis: Dieser Block ist ein Chart-Block. Für ```mermaid bitte einen neuen Block einfügen.");
    }
    setMode("code");
  });

  styleSel.addEventListener("change", schedulePreview);
  widthSel.addEventListener("change", schedulePreview);
  captionInput.addEventListener("input", schedulePreview);
  dataTypeSel.addEventListener("change", () => {
    renderPatternBar();
    schedulePreview();
  });
  chartStyleSel.addEventListener("change", schedulePreview);
  dataTitleInput.addEventListener("input", schedulePreview);
  centerInput.addEventListener("input", schedulePreview);
  clearBgCheck.addEventListener("change", schedulePreview);
  codeInput.addEventListener("input", schedulePreview);
  csvSourceSel.addEventListener("change", schedulePreview);
  document.getElementById("diagram-btn-load-csv").addEventListener("click", loadSelectedCsv);

  document.getElementById("diagram-btn-add-row").addEventListener("click", () => {
    const cols = Math.max(2, dataRows[0]?.length || 2);
    dataRows.push(["Neu", ...Array(cols - 1).fill("0")]);
    renderDataGrid();
    schedulePreview();
  });
  document.getElementById("diagram-btn-del-row").addEventListener("click", () => {
    if (dataRows.length > 2) {
      dataRows.pop();
      renderDataGrid();
      schedulePreview();
    }
  });
  document.getElementById("diagram-btn-add-col").addEventListener("click", () => {
    const idx = dataRows[0]?.length || 1;
    dataRows = dataRows.map((r, ri) => [...r, ri === 0 ? `Reihe ${idx}` : "0"]);
    renderDataGrid();
    schedulePreview();
  });
  document.getElementById("diagram-btn-del-col").addEventListener("click", () => {
    if ((dataRows[0]?.length || 0) > 2) {
      dataRows = dataRows.map((r) => r.slice(0, -1));
      renderDataGrid();
      schedulePreview();
    }
  });
  document.getElementById("diagram-btn-paste-csv").addEventListener("click", pasteCsvData);

  backdrop.addEventListener("mousedown", (e) => {
    if (e.target === backdrop) close();
  });
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && !backdrop.hidden) {
      e.stopPropagation();
      close();
    }
  });

  return { open, close };
}
