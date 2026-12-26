import { parseDelimitedText } from "../editor/prosaBlocks.js";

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
  if (cap) {
    parts.push(`caption="${cap.replace(/"/g, '\\"')}"`);
  }
  return `%% sm: ${parts.join(" ")}`;
}

function generateMermaidFromData({ type, title, rows }) {
  const safeRows = rows && rows.length > 0 ? rows : [["Kategorie", "Wert"], ["A", "10"]];
  const header = safeRows[0] || ["Kategorie", "Wert"];
  const body = safeRows.slice(1).filter((r) => r.some((c) => String(c || "").trim() !== ""));

  if (type === "pie") {
    const lines = ["pie showData"];
    if (title.trim()) lines.push(`    title ${title.trim()}`);
    for (const r of body) {
      const label = String(r[0] || "Eintrag").replace(/"/g, "'").trim();
      const val = parseFloat(String(r[1] || "0").replace(",", ".")) || 0;
      lines.push(`    "${label}" : ${Math.max(0, val)}`);
    }
    return lines.join("\n");
  }

  const labels = body.map((r) => `"${String(r[0] || "").replace(/"/g, "'").trim()}"`);
  const seriesCount = Math.max(1, header.length - 1);
  const allNums = [];
  const seriesLines = [];
  for (let c = 1; c <= seriesCount; c += 1) {
    const name = String(header[c] || `Reihe ${c}`).replace(/"/g, "'").trim();
    const vals = body.map((r) => {
      const n = parseFloat(String(r[c] || "0").replace(",", "."));
      const safe = Number.isFinite(n) ? n : 0;
      allNums.push(safe);
      return safe;
    });
    const kw = type === "line" ? "line" : "bar";
    seriesLines.push(`    ${kw} "${name}" [${vals.join(", ")}]`);
  }
  const minVal = allNums.length ? Math.min(0, ...allNums) : 0;
  const maxVal = allNums.length ? Math.max(10, Math.ceil(Math.max(...allNums) * 1.15)) : 100;

  const lines = ["xychart-beta"];
  if (title.trim()) lines.push(`    title "${title.trim().replace(/"/g, "'")}"`);
  lines.push(`    x-axis [${labels.join(", ")}]`);
  lines.push(`    y-axis "Wert" ${minVal} --> ${maxVal}`);
  lines.push(...seriesLines);
  return lines.join("\n");
}

function tryParseDataFromMermaid(body) {
  const trimmed = String(body || "").trim();
  if (/^pie\b/i.test(trimmed)) {
    const rows = [["Kategorie", "Wert"]];
    let title = "";
    for (const line of trimmed.split(/\r?\n/).slice(1)) {
      const t = line.trim();
      const tm = t.match(/^title\s+(.+)$/i);
      if (tm) {
        title = tm[1].trim();
        continue;
      }
      const dm = t.match(/^"([^"]+)"\s*:\s*([0-9.,-]+)/);
      if (dm) rows.push([dm[1], dm[2]]);
    }
    if (rows.length > 1) return { type: "pie", title, rows };
  }
  if (/^xychart-beta\b/i.test(trimmed)) {
    let title = "";
    let labels = [];
    const series = [];
    let type = "bar";
    for (const line of trimmed.split(/\r?\n/).slice(1)) {
      const t = line.trim();
      const tm = t.match(/^title\s+"([^"]*)"/i);
      if (tm) title = tm[1];
      const xm = t.match(/^x-axis\s*\[(.*)\]/i);
      if (xm) {
        labels = xm[1]
          .split(",")
          .map((s) => s.trim().replace(/^"|"$/g, ""));
      }
      const sm = t.match(/^(bar|line)(?:\s+"([^"]*)")?\s*\[(.*)\]/i);
      if (sm) {
        type = sm[1].toLowerCase() === "line" ? "line" : "bar";
        const name = sm[2] || `Reihe ${series.length + 1}`;
        const vals = sm[3].split(",").map((s) => s.trim());
        series.push({ name, vals });
      }
    }
    if (labels.length > 0 && series.length > 0) {
      const rows = [["Kategorie", ...series.map((s) => s.name)]];
      labels.forEach((lbl, idx) => {
        rows.push([lbl, ...series.map((s) => s.vals[idx] ?? "0")]);
      });
      return { type, title, rows };
    }
  }
  return null;
}

/**
 * Overlay-Dialog für die interaktive Mermaid- & Daten-Diagramm-Werkstatt.
 */
export function setupDiagramModal({ onInsertNew, notify }) {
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
  const dataTitleInput = document.getElementById("diagram-data-title");
  const gridHost = document.getElementById("diagram-data-grid-host");
  const codeInput = document.getElementById("diagram-code-input");
  const previewHost = document.getElementById("diagram-preview-host");

  let mode = "data";
  let onApplyCallback = null;
  let dataRows = [
    ["Monat", "2025", "2026"],
    ["Jan", "12", "18"],
    ["Feb", "19", "24"],
    ["Mär", "15", "27"],
  ];
  let previewTimer = null;

  function getFullCode() {
    const body =
      mode === "data"
        ? generateMermaidFromData({
            type: dataTypeSel.value,
            title: dataTitleInput.value,
            rows: dataRows,
          })
        : parseSmHeaderFallback(codeInput.value).body;
    return `${buildHeaderLine({
      style: styleSel.value,
      width: widthSel.value,
      caption: captionInput.value,
    })}\n${body.trim()}`;
  }

  function schedulePreview() {
    if (previewTimer) clearTimeout(previewTimer);
    previewTimer = setTimeout(async () => {
      const api = window.__smMermaidWorkshop;
      if (!api || typeof api.renderPreviewSvg !== "function") {
        previewHost.innerHTML =
          '<div class="field-hint">Mermaid-Plugin ist nicht aktiv (Plugins → Mermaid aktivieren).</div>';
        return;
      }
      try {
        const svg = await api.renderPreviewSvg(getFullCode());
        previewHost.innerHTML = svg;
      } catch (err) {
        previewHost.innerHTML = "";
        const errDiv = document.createElement("div");
        errDiv.className = "cm-block-widget-error";
        errDiv.textContent = `Vorschau-Fehler: ${err.message || err}`;
        previewHost.append(errDiv);
      }
    }, 180);
  }

  function setMode(nextMode) {
    if (nextMode === "code" && mode === "data") {
      codeInput.value = generateMermaidFromData({
        type: dataTypeSel.value,
        title: dataTitleInput.value,
        rows: dataRows,
      });
    } else if (nextMode === "data" && mode === "code") {
      const parsed = tryParseDataFromMermaid(parseSmHeaderFallback(codeInput.value).body);
      if (parsed) {
        dataTypeSel.value = parsed.type;
        dataTitleInput.value = parsed.title;
        dataRows = parsed.rows;
        renderDataGrid();
      }
    }
    mode = nextMode;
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
          schedulePreview();
        });
        el.append(input);
        tr.append(el);
      });
      table.append(tr);
    });
    gridHost.append(table);
  }

  async function pasteCsvData() {
    let raw = "";
    try {
      if (navigator.clipboard?.readText) {
        raw = await navigator.clipboard.readText();
      }
    } catch {
      raw = "";
    }
    if (!raw || !raw.trim()) {
      raw = window.prompt("CSV/TSV-Daten hier einfügen:") || "";
    }
    if (!raw.trim()) return;
    const { rows } = parseDelimitedText(raw);
    if (rows.length < 2) {
      notify?.("Keine verwertbaren Tabellenzeilen erkannt.", true);
      return;
    }
    dataRows = rows;
    renderDataGrid();
    schedulePreview();
    notify?.(`Daten übernommen (${rows.length} Zeilen).`);
  }

  function close() {
    backdrop.hidden = true;
    onApplyCallback = null;
  }

  function open({ code = null, onApply = null, initialMode = null } = {}) {
    onApplyCallback = typeof onApply === "function" ? onApply : null;
    titleEl.textContent = onApplyCallback ? "Diagramm bearbeiten" : "Neues Diagramm (Werkstatt)";

    if (code) {
      const meta = (window.__smMermaidWorkshop?.parseSmHeader || parseSmHeaderFallback)(code);
      styleSel.value = meta.style || "neutral";
      widthSel.value = meta.width || "92%";
      captionInput.value = meta.caption || "";
      codeInput.value = meta.body.trim();
      const parsed = tryParseDataFromMermaid(meta.body);
      if (parsed && initialMode !== "code") {
        dataTypeSel.value = parsed.type;
        dataTitleInput.value = parsed.title;
        dataRows = parsed.rows;
        mode = "data";
      } else {
        mode = "code";
      }
    } else {
      styleSel.value = "neutral";
      widthSel.value = "85%";
      captionInput.value = "";
      dataTypeSel.value = "bar";
      dataTitleInput.value = "Umsatzentwicklung";
      dataRows = [
        ["Monat", "2025", "2026"],
        ["Jan", "12", "18"],
        ["Feb", "19", "24"],
        ["Mär", "15", "27"],
      ];
      codeInput.value = generateMermaidFromData({
        type: dataTypeSel.value,
        title: dataTitleInput.value,
        rows: dataRows,
      });
      mode = initialMode || "data";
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
    const full = getFullCode();
    if (onApplyCallback) {
      onApplyCallback(full);
    } else if (onInsertNew) {
      onInsertNew(full);
    }
    close();
  });

  modeDataBtn.addEventListener("click", () => setMode("data"));
  modeCodeBtn.addEventListener("click", () => setMode("code"));
  styleSel.addEventListener("change", schedulePreview);
  widthSel.addEventListener("change", schedulePreview);
  captionInput.addEventListener("input", schedulePreview);
  dataTypeSel.addEventListener("change", schedulePreview);
  dataTitleInput.addEventListener("input", schedulePreview);
  codeInput.addEventListener("input", schedulePreview);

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
