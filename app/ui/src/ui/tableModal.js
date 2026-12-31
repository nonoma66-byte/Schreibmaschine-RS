import {
  extractOfficeTables,
  isTauriRuntime,
  pickOfficeTableFile,
} from "../api/tauri.js";
import {
  gridSpansCrossHeader,
  hasTableStyleOverrides,
  normalizeAlignmentToken,
  parseDelimitedText,
  parseTableAlignments,
  parseTableWidths,
  rowsToGrid,
  serializeTable,
} from "../editor/prosaBlocks.js";
import {
  importedTableToModalData,
  parseHtmlTable,
} from "../editor/tableHtmlImport.js";

const ALIGN_SYMBOLS = {
  default: "",
  left: " ←",
  center: " ↔",
  right: " →",
};

function emptyCell() {
  return { text: "", colspan: 1, rowspan: 1, nested: null };
}

function colLabel(c) {
  let n = c;
  let s = "";
  while (n >= 0) {
    s = String.fromCharCode(65 + (n % 26)) + s;
    n = Math.floor(n / 26) - 1;
  }
  return s;
}

function cloneTableData(data) {
  if (!data) {
    return rowsToGrid([
      ["Spalte A", "Spalte B"],
      ["Wert 1", "Wert 2"],
    ]);
  }
  const base = data.grid
    ? {
        columns: Math.max(1, Number(data.columns) || data.grid[0]?.length || 2),
        grid: data.grid.map((row) =>
          row.map((cell) => {
            if (cell?.coveredBy) {
              return { coveredBy: { r: cell.coveredBy.r, c: cell.coveredBy.c } };
            }
            return {
              text: cell?.text || "",
              colspan: cell?.colspan || 1,
              rowspan: cell?.rowspan || 1,
              nested: cell?.nested ? cloneTableData(cell.nested) : null,
            };
          }),
        ),
      }
    : rowsToGrid(data.rows);

  const cols = base.columns;
  const rowCount = base.grid.length;

  const alignments = Array.isArray(data.alignments) && data.alignments.length > 0
    ? Array.from({ length: cols }, (_, i) => normalizeAlignmentToken(data.alignments[i]))
    : parseTableAlignments(data.ausrichtung || "", cols);
  const colWidths = Array.isArray(data.colWidths) && data.colWidths.length > 0
    ? Array.from({ length: cols }, (_, i) => String(data.colWidths[i] || "").trim())
    : parseTableWidths(data.breiten || "", cols);

  const rawHr = Number.isFinite(Number(data.headerRows)) ? Number(data.headerRows) : 1;
  const headerRows = Math.max(0, Math.min(4, Math.min(rowCount, rawHr)));

  let zebra = "";
  if (data.zebra === true) zebra = "rows";
  else if (typeof data.zebra === "string") {
    const z = data.zebra.trim().toLowerCase();
    if (z === "rows" || z === "cols" || z === "none") zebra = z;
  }

  let stil = String(data.stil || "").trim().toLowerCase();
  if (stil === "default" || stil === "auto") stil = "";
  else if (stil === "grid") stil = "gitter";

  return {
    columns: cols,
    grid: base.grid,
    alignments,
    colWidths,
    headerRows,
    hasFooter: Boolean(data.hasFooter),
    titel: String(data.titel || "").trim(),
    stil,
    zebra,
    kopf_farbe: String(data.kopf_farbe || "").trim(),
    zebra_farbe: String(data.zebra_farbe || "").trim(),
    dichte: String(data.dichte || "").trim().toLowerCase(),
    strichstaerke: String(data.strichstaerke || "").trim(),
    titel_pos: String(data.titel_pos || "").trim().toLowerCase(),
    volle_breite: typeof data.volle_breite === "boolean" ? data.volle_breite : null,
  };
}

function ensureColArrays(tbl) {
  const cols = tbl.columns;
  if (!Array.isArray(tbl.alignments)) tbl.alignments = [];
  if (!Array.isArray(tbl.colWidths)) tbl.colWidths = [];
  while (tbl.alignments.length < cols) tbl.alignments.push("default");
  while (tbl.colWidths.length < cols) tbl.colWidths.push("");
  tbl.alignments.length = cols;
  tbl.colWidths.length = cols;
}

function sanitizeColorInput(raw) {
  const t = String(raw || "").trim();
  const low = t.toLowerCase();
  if (!t || low === "standard" || low === "projekt-standard") return "";
  if (low === "keine" || low === "none") return "none";
  return t;
}

function formatOfficeTableLabel(dto, idx) {
  const rCnt = dto?.rows?.length || 0;
  const cCnt = dto?.rows?.[0]?.length || 0;
  const sample = (dto?.rows?.[0] || [])
    .map((c) => String(c || "").trim())
    .filter(Boolean)
    .join(" | ")
    .slice(0, 56);
  const spanCnt = dto?.spans?.length || 0;
  const spanHint = spanCnt > 0 ? `, ${spanCnt} verbunden` : "";
  return `Tabelle ${idx + 1} (${rCnt}×${cCnt}${spanHint}): ${sample || "…"}`;
}

/**
 * Tabellen-Werkstatt 3.0 (Spec 027):
 * - Einheitliches Prosa-Typst `#tabelle(...)` mit Projekt-Standard + Einzel-Override
 * - Spinboxen, Einfüge-Dropdowns, Kontextmenü (inkl. RS-Untertabellen)
 * - Spalten-Ausrichtung & -Breite pro aktiver Spalte
 * - Kopf-/Fußzeilen, HTML-Zwischenablage (`DOMParser`), `.docx`/`.odt`-Import
 * - `Tab`/Strg+Enter-Zeilenanhang & Live-Vorschau
 */
export function setupTableModal({ onInsertNew, notify }) {
  const backdrop = document.getElementById("table-modal-backdrop");
  const titleEl = document.getElementById("table-modal-title");
  const breadcrumbsEl = document.getElementById("table-breadcrumbs");
  const gridHost = document.getElementById("table-modal-grid-host");
  const dropNestedBtn = document.getElementById("table-btn-drop-nested");
  const mergeBtn = document.getElementById("table-btn-merge");
  const splitBtn = document.getElementById("table-btn-split");

  const spinRows = document.getElementById("table-spin-rows");
  const spinCols = document.getElementById("table-spin-cols");
  const spinHeaderRows = document.getElementById("table-spin-header-rows");
  const footerCb = document.getElementById("table-footer-cb");
  const captionInput = document.getElementById("table-caption-input");

  const activeColLabel = document.getElementById("table-active-col-label");
  const colWidthInput = document.getElementById("table-col-width-input");
  const alignBtns = Array.from(document.querySelectorAll("[data-table-align]"));

  const styleToggleBtn = document.getElementById("table-btn-toggle-style");
  const stylePanel = document.getElementById("table-style-panel");
  const styleSelect = document.getElementById("table-style-select");
  const strokeInput = document.getElementById("table-stroke-input");
  const zebraSelect = document.getElementById("table-zebra-select");
  const densitySelect = document.getElementById("table-density-select");
  const headerBgInput = document.getElementById("table-header-bg-input");
  const headerBgPicker = document.getElementById("table-header-bg-picker");
  const zebraBgInput = document.getElementById("table-zebra-bg-input");
  const zebraBgPicker = document.getElementById("table-zebra-bg-picker");
  const captionPosSelect = document.getElementById("table-caption-pos-select");
  const fullWidthSelect = document.getElementById("table-full-width-select");
  const resetStyleBtn = document.getElementById("table-btn-reset-style");

  const previewToggleBtn = document.getElementById("table-btn-toggle-preview");
  const previewPanel = document.getElementById("table-preview-panel");
  const livePreviewEl = document.getElementById("table-live-preview");

  const rowMenu = document.getElementById("table-add-row-menu");
  const colMenu = document.getElementById("table-add-col-menu");
  const ctxMenu = document.getElementById("table-context-menu");

  const officePicker = document.getElementById("table-office-picker");
  const officeSelect = document.getElementById("table-office-select");
  const officeLabel = document.getElementById("table-office-label");

  let rootTable = null;
  let pathStack = []; // [{ r, c, label }]
  let selection = { r1: 0, c1: 0, r2: 0, c2: 0 };
  let onApplyCallback = null;
  let pendingOfficeTables = [];
  let focusTarget = null; // { r, c }

  function currentTable() {
    let cur = rootTable;
    for (const step of pathStack) {
      cur = cur.grid[step.r][step.c].nested;
    }
    return cur;
  }

  function closeMenus() {
    if (rowMenu) rowMenu.hidden = true;
    if (colMenu) colMenu.hidden = true;
    if (ctxMenu) ctxMenu.hidden = true;
  }

  function hideOfficePicker() {
    pendingOfficeTables = [];
    if (officePicker) officePicker.hidden = true;
  }

  function normSel(sel = selection) {
    return {
      rMin: Math.min(sel.r1, sel.r2),
      rMax: Math.max(sel.r1, sel.r2),
      cMin: Math.min(sel.c1, sel.c2),
      cMax: Math.max(sel.c1, sel.c2),
    };
  }

  function expandSelForMerges(tbl, sel) {
    let { rMin, rMax, cMin, cMax } = normSel(sel);
    let changed = true;
    while (changed) {
      changed = false;
      for (let r = rMin; r <= rMax; r += 1) {
        for (let c = cMin; c <= cMax; c += 1) {
          const cell = tbl.grid[r]?.[c];
          if (!cell) continue;
          const origR = cell.coveredBy ? cell.coveredBy.r : r;
          const origC = cell.coveredBy ? cell.coveredBy.c : c;
          const orig = tbl.grid[origR]?.[origC];
          if (!orig) continue;
          const rEnd = origR + (orig.rowspan || 1) - 1;
          const cEnd = origC + (orig.colspan || 1) - 1;
          if (origR < rMin) { rMin = origR; changed = true; }
          if (origC < cMin) { cMin = origC; changed = true; }
          if (rEnd > rMax) { rMax = rEnd; changed = true; }
          if (cEnd > cMax) { cMax = cEnd; changed = true; }
        }
      }
    }
    return { rMin, rMax, cMin, cMax };
  }

  function cellInSelection(r, c, rs, cs) {
    const { rMin, rMax, cMin, cMax } = normSel();
    return r <= rMax && r + rs - 1 >= rMin && c <= cMax && c + cs - 1 >= cMin;
  }

  function updatePreview() {
    if (!rootTable || !livePreviewEl) return;
    if (previewPanel?.hidden) return;
    livePreviewEl.value = serializeTable(rootTable);
  }

  function updateStyleToggleLabel() {
    if (!styleToggleBtn || !rootTable) return;
    const expanded = !stylePanel?.hidden;
    const arrow = expanded ? "▾" : "▸";
    const suffix = hasTableStyleOverrides(rootTable) ? " (angepasst)" : "";
    styleToggleBtn.textContent = `${arrow} Tabellenstil${suffix}`;
    styleToggleBtn.setAttribute("aria-expanded", String(expanded));
  }

  function syncStyleUiFromRoot() {
    if (!rootTable) return;
    if (styleSelect) styleSelect.value = rootTable.stil || "";
    if (strokeInput) strokeInput.value = rootTable.strichstaerke || "";
    if (zebraSelect) zebraSelect.value = rootTable.zebra || "";
    if (densitySelect) densitySelect.value = rootTable.dichte || "";
    if (headerBgInput) headerBgInput.value = rootTable.kopf_farbe || "";
    if (headerBgPicker && /^#[0-9a-fA-F]{6}$/.test(rootTable.kopf_farbe || "")) {
      headerBgPicker.value = rootTable.kopf_farbe;
    }
    if (zebraBgInput) zebraBgInput.value = rootTable.zebra_farbe || "";
    if (zebraBgPicker && /^#[0-9a-fA-F]{6}$/.test(rootTable.zebra_farbe || "")) {
      zebraBgPicker.value = rootTable.zebra_farbe;
    }
    if (captionPosSelect) captionPosSelect.value = rootTable.titel_pos || "";
    if (fullWidthSelect) {
      fullWidthSelect.value =
        typeof rootTable.volle_breite === "boolean"
          ? String(rootTable.volle_breite)
          : "";
    }
    if (captionInput) captionInput.value = rootTable.titel || "";
    updateStyleToggleLabel();
  }

  function syncActiveColControls() {
    const tbl = currentTable();
    if (!tbl) return;
    ensureColArrays(tbl);
    const col = Math.max(0, Math.min(tbl.columns - 1, selection.c2));
    if (activeColLabel) activeColLabel.textContent = `Spalte ${colLabel(col)}:`;
    const curAlign = tbl.alignments[col] || "default";
    for (const btn of alignBtns) {
      btn.classList.toggle("is-active", btn.dataset.tableAlign === curAlign);
    }
    if (colWidthInput && document.activeElement !== colWidthInput) {
      colWidthInput.value = tbl.colWidths[col] || "";
    }
  }

  function syncMetaControls() {
    const tbl = currentTable();
    if (!tbl) return;
    ensureColArrays(tbl);
    if (spinRows) spinRows.value = String(tbl.grid.length);
    if (spinCols) spinCols.value = String(tbl.columns);
    if (spinHeaderRows) {
      const maxHr = Math.min(4, tbl.grid.length);
      spinHeaderRows.max = String(maxHr);
      tbl.headerRows = Math.max(0, Math.min(maxHr, Number(tbl.headerRows) || 0));
      spinHeaderRows.value = String(tbl.headerRows);
    }
    if (footerCb) footerCb.checked = Boolean(tbl.hasFooter);
    syncActiveColControls();
  }

  function updateButtons() {
    const tbl = currentTable();
    if (!tbl) return;
    const n = expandSelForMerges(tbl, selection);
    const area = (n.rMax - n.rMin + 1) * (n.cMax - n.cMin + 1);
    mergeBtn.disabled = area < 2;
    const orig = tbl.grid[n.rMin]?.[n.cMin];
    splitBtn.disabled =
      !orig || orig.coveredBy || ((orig.colspan || 1) <= 1 && (orig.rowspan || 1) <= 1);
    dropNestedBtn.hidden = pathStack.length === 0;
  }

  function renderBreadcrumbs() {
    breadcrumbsEl.innerHTML = "";
    const mkCrumb = (label, depth) => {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = `ws-crumb${depth === pathStack.length ? " is-current" : ""}`;
      btn.textContent = label;
      btn.addEventListener("click", () => {
        pathStack = pathStack.slice(0, depth);
        selection = { r1: 0, c1: 0, r2: 0, c2: 0 };
        render();
      });
      return btn;
    };

    breadcrumbsEl.append(mkCrumb("Haupttabelle", 0));
    pathStack.forEach((step, idx) => {
      const sep = document.createElement("span");
      sep.className = "ws-crumb-sep";
      sep.textContent = " › ";
      breadcrumbsEl.append(sep, mkCrumb(step.label, idx + 1));
    });
  }

  function openNestedAt(r, c) {
    const tbl = currentTable();
    const cell = tbl.grid[r]?.[c];
    if (!cell || cell.coveredBy) return;
    if (!cell.nested) {
      cell.nested = rowsToGrid([
        ["Unter A", "Unter B"],
        ["", ""],
      ]);
      cell.text = "";
    }
    pathStack.push({ r, c, label: `Zelle ${colLabel(c)}${r + 1}` });
    selection = { r1: 0, c1: 0, r2: 0, c2: 0 };
    render();
  }

  function dropNestedAt(r, c) {
    const tbl = currentTable();
    const cell = tbl.grid[r]?.[c];
    if (!cell || cell.coveredBy || !cell.nested) return;
    cell.nested = null;
    render();
  }

  function showContextMenu(x, y, r, c) {
    if (!ctxMenu) return;
    const tbl = currentTable();
    const cell = tbl.grid[r]?.[c];
    const n = expandSelForMerges(tbl, selection);
    const area = (n.rMax - n.rMin + 1) * (n.cMax - n.cMin + 1);
    const orig = tbl.grid[n.rMin]?.[n.cMin];

    ctxMenu.querySelector('[data-ctx="row-del"]').disabled = tbl.grid.length <= 1;
    ctxMenu.querySelector('[data-ctx="col-del"]').disabled = tbl.columns <= 1;
    ctxMenu.querySelector('[data-ctx="merge"]').disabled = area < 2;
    ctxMenu.querySelector('[data-ctx="split"]').disabled =
      !orig || orig.coveredBy || ((orig.colspan || 1) <= 1 && (orig.rowspan || 1) <= 1);
    ctxMenu.querySelector('[data-ctx="drop-nested"]').disabled = !cell?.nested;

    closeMenus();
    ctxMenu.hidden = false;
    const vw = window.innerWidth;
    const vh = window.innerHeight;
    const mw = 200;
    const mh = 260;
    ctxMenu.style.left = `${Math.max(8, Math.min(x, vw - mw - 8))}px`;
    ctxMenu.style.top = `${Math.max(8, Math.min(y, vh - mh - 8))}px`;
  }

  function render() {
    if (!rootTable) return;
    renderBreadcrumbs();
    const tbl = currentTable();
    ensureColArrays(tbl);
    syncMetaControls();

    gridHost.innerHTML = "";
    const table = document.createElement("table");
    table.className = "csv-edit-table ws-table-editor";

    // Spaltenköpfe (A → [2.2cm])
    const thead = document.createElement("thead");
    const htr = document.createElement("tr");
    const corner = document.createElement("th");
    corner.className = "ws-cell-index";
    htr.append(corner);
    for (let c = 0; c < tbl.columns; c += 1) {
      const th = document.createElement("th");
      th.className = "ws-cell-index";
      const alSym = ALIGN_SYMBOLS[tbl.alignments[c]] || "";
      const wBadge = tbl.colWidths[c] ? ` [${tbl.colWidths[c]}]` : "";
      th.textContent = `${colLabel(c)}${alSym}${wBadge}`;
      htr.append(th);
    }
    thead.append(htr);
    table.append(thead);

    const rowCount = tbl.grid.length;
    const hdrRows = Math.min(tbl.headerRows || 0, rowCount);
    const hasFooter = Boolean(tbl.hasFooter) && rowCount >= hdrRows + 1;

    const tbody = document.createElement("tbody");
    tbl.grid.forEach((row, r) => {
      const tr = document.createElement("tr");
      const isHeader = r < hdrRows;
      const isFooter = hasFooter && r === rowCount - 1;
      if (isHeader) tr.classList.add("is-header-row");
      if (isFooter) tr.classList.add("is-footer-row");

      const rHead = document.createElement("th");
      rHead.className = "ws-cell-index";
      if (isHeader) rHead.textContent = hdrRows === 1 ? "Kopf" : `K${r + 1}`;
      else if (isFooter) rHead.textContent = "Fuß";
      else rHead.textContent = String(r + 1);
      tr.append(rHead);

      for (let c = 0; c < tbl.columns; c += 1) {
        const cell = row[c];
        if (!cell || cell.coveredBy) continue;
        const rs = cell.rowspan || 1;
        const cs = cell.colspan || 1;
        const td = document.createElement("td");
        td.rowSpan = rs;
        td.colSpan = cs;
        if (cellInSelection(r, c, rs, cs)) td.classList.add("is-selected");

        const selectCell = (shiftKey) => {
          if (shiftKey) {
            selection = { r1: selection.r1, c1: selection.c1, r2: r, c2: c };
          } else {
            selection = { r1: r, c1: c, r2: r, c2: c };
          }
          tbody.querySelectorAll("td").forEach((el) => {
            const er = Number(el.dataset.r);
            const ec = Number(el.dataset.c);
            const ers = Number(el.dataset.rs);
            const ecs = Number(el.dataset.cs);
            el.classList.toggle("is-selected", cellInSelection(er, ec, ers, ecs));
          });
          updateButtons();
          syncActiveColControls();
        };

        td.dataset.r = String(r);
        td.dataset.c = String(c);
        td.dataset.rs = String(rs);
        td.dataset.cs = String(cs);

        td.addEventListener("mousedown", (e) => {
          if (e.button === 0 && e.shiftKey) {
            e.preventDefault();
            selectCell(true);
          }
        });
        td.addEventListener("contextmenu", (e) => {
          e.preventDefault();
          if (!cellInSelection(r, c, rs, cs)) {
            selectCell(false);
          }
          showContextMenu(e.clientX, e.clientY, r, c);
        });

        if (cell.nested) {
          const badge = document.createElement("button");
          badge.type = "button";
          badge.className = "ws-nested-badge";
          badge.textContent = `↳ Untertabelle (${cell.nested.grid.length}×${cell.nested.columns})`;
          badge.addEventListener("click", (e) => {
            e.stopPropagation();
            selectCell(false);
            openNestedAt(r, c);
          });
          td.append(badge);
        } else {
          const input = document.createElement("input");
          input.type = "text";
          input.className = "sm-table-cell-input";
          input.value = cell.text || "";
          input.dataset.r = String(r);
          input.dataset.c = String(c);
          const colAl = tbl.alignments[c];
          if (colAl === "left" || colAl === "center" || colAl === "right") {
            input.style.textAlign = colAl;
          }
          input.addEventListener("focus", () => selectCell(false));
          input.addEventListener("input", () => {
            cell.text = input.value;
            updatePreview();
          });
          input.addEventListener("keydown", (e) => {
            if ((e.ctrlKey || e.metaKey) && e.key === "Enter") {
              e.preventDefault();
              const targetR = tbl.grid.length;
              insertRowAt(targetR, { focusRow: targetR, focusCol: 0 });
              return;
            }
            if (e.key === "Tab" && !e.shiftKey && !e.ctrlKey && !e.metaKey) {
              const endR = r + rs - 1;
              const endC = c + cs - 1;
              if (endR >= tbl.grid.length - 1 && endC >= tbl.columns - 1) {
                e.preventDefault();
                const targetR = tbl.grid.length;
                insertRowAt(targetR, { focusRow: targetR, focusCol: 0 });
              }
            }
          });
          td.append(input);
        }

        tr.append(td);
      }
      tbody.append(tr);
    });
    table.append(tbody);
    gridHost.append(table);
    updateButtons();
    updatePreview();

    if (focusTarget) {
      const sel = `input[data-r="${focusTarget.r}"][data-c="${focusTarget.c}"]`;
      focusTarget = null;
      const targetEl = tbody.querySelector(sel);
      targetEl?.focus();
    }
  }

  function shiftCoveredRefs(tbl, mapRef) {
    for (let r = 0; r < tbl.grid.length; r += 1) {
      for (let c = 0; c < tbl.columns; c += 1) {
        const cell = tbl.grid[r][c];
        if (cell?.coveredBy) {
          cell.coveredBy = mapRef(cell.coveredBy.r, cell.coveredBy.c);
        }
      }
    }
  }

  function insertRowAt(idx, { focusRow = null, focusCol = null } = {}) {
    const tbl = currentTable();
    if (!tbl || tbl.grid.length >= 200) return;
    const pos = Math.max(0, Math.min(tbl.grid.length, idx));

    const newRow = Array.from({ length: tbl.columns }, () => emptyCell());
    // Wenn die Einfügeposition mitten durch einen rowspan schneidet, Span vergrößern
    for (let r = 0; r < pos; r += 1) {
      for (let c = 0; c < tbl.columns; c += 1) {
        const cell = tbl.grid[r][c];
        if (!cell || cell.coveredBy) continue;
        const rs = cell.rowspan || 1;
        const cs = cell.colspan || 1;
        if (r + rs > pos) {
          cell.rowspan = rs + 1;
          for (let cc = c; cc < c + cs; cc += 1) {
            newRow[cc] = { coveredBy: { r, c } };
          }
        }
      }
    }
    tbl.grid.splice(pos, 0, newRow);
    shiftCoveredRefs(tbl, (rr, cc) => ({ r: rr >= pos ? rr + 1 : rr, c: cc }));
    if (pos < (tbl.headerRows || 0) && tbl.headerRows < 4) {
      tbl.headerRows += 1;
    }
    selection = { r1: pos, c1: selection.c2, r2: pos, c2: selection.c2 };
    if (focusRow !== null && focusCol !== null) {
      focusTarget = { r: focusRow, c: focusCol };
    }
    render();
  }

  function removeRowAt(rowIdx) {
    const tbl = currentTable();
    if (!tbl || tbl.grid.length <= 1) return;
    const pos = Math.max(0, Math.min(tbl.grid.length - 1, rowIdx));

    // Spans anpassen, die in pos starten oder pos schneiden
    for (let c = 0; c < tbl.columns; c += 1) {
      const cell = tbl.grid[pos][c];
      if (!cell) continue;
      if (cell.coveredBy) {
        const orig = tbl.grid[cell.coveredBy.r]?.[cell.coveredBy.c];
        if (orig && !orig.coveredBy && cell.coveredBy.r < pos) {
          orig.rowspan = Math.max(1, (orig.rowspan || 1) - 1);
          // Andere Spalten desselben Spans überspringen
          c += (orig.colspan || 1) - 1;
        }
        continue;
      }
      const rs = cell.rowspan || 1;
      const cs = cell.colspan || 1;
      if (rs > 1 && pos + 1 < tbl.grid.length) {
        // Ursprungszelle eine Zeile nach unten schieben
        tbl.grid[pos + 1][c] = {
          text: cell.text || "",
          colspan: cs,
          rowspan: rs - 1,
          nested: cell.nested || null,
        };
        for (let dr = 1; dr < rs - 1; dr += 1) {
          for (let dc = 0; dc < cs; dc += 1) {
            tbl.grid[pos + 1 + dr][c + dc] = { coveredBy: { r: pos + 1, c } };
          }
        }
        for (let dc = 1; dc < cs; dc += 1) {
          tbl.grid[pos + 1][c + dc] = { coveredBy: { r: pos + 1, c } };
        }
      }
    }

    tbl.grid.splice(pos, 1);
    shiftCoveredRefs(tbl, (rr, cc) => ({ r: rr > pos ? rr - 1 : rr, c: cc }));
    if (pos < (tbl.headerRows || 0)) {
      tbl.headerRows = Math.max(0, tbl.headerRows - 1);
    }
    const nextR = Math.min(pos, tbl.grid.length - 1);
    selection = { r1: nextR, c1: selection.c2, r2: nextR, c2: selection.c2 };
    render();
  }

  function insertColAt(idx) {
    const tbl = currentTable();
    if (!tbl || tbl.columns >= 30) return;
    ensureColArrays(tbl);
    const pos = Math.max(0, Math.min(tbl.columns, idx));

    for (let r = 0; r < tbl.grid.length; r += 1) {
      let inserted = emptyCell();
      for (let c = 0; c < pos; c += 1) {
        const cell = tbl.grid[r][c];
        if (!cell || cell.coveredBy) continue;
        const cs = cell.colspan || 1;
        const rs = cell.rowspan || 1;
        if (c + cs > pos) {
          cell.colspan = cs + 1;
          inserted = { coveredBy: { r, c } };
          for (let dr = 1; dr < rs; dr += 1) {
            // Nachfolgende Zeilen werden in ihrer eigenen Iteration abgedeckt
          }
        }
      }
      if (!inserted.coveredBy) {
        // Prüfen, ob eine covered-Zelle links auf einen aktiven Span zeigt, der pos überschreitet
        const left = pos > 0 ? tbl.grid[r][pos - 1] : null;
        if (left?.coveredBy) {
          const orig = tbl.grid[left.coveredBy.r]?.[left.coveredBy.c];
          if (orig && left.coveredBy.c + (orig.colspan || 1) > pos) {
            inserted = { coveredBy: { r: left.coveredBy.r, c: left.coveredBy.c } };
          }
        }
      }
      tbl.grid[r].splice(pos, 0, inserted);
    }
    tbl.columns += 1;
    tbl.alignments.splice(pos, 0, "default");
    tbl.colWidths.splice(pos, 0, "");
    shiftCoveredRefs(tbl, (rr, cc) => ({ r: rr, c: cc >= pos ? cc + 1 : cc }));
    selection = { r1: selection.r2, c1: pos, r2: selection.r2, c2: pos };
    render();
  }

  function removeColAt(colIdx) {
    const tbl = currentTable();
    if (!tbl || tbl.columns <= 1) return;
    ensureColArrays(tbl);
    const pos = Math.max(0, Math.min(tbl.columns - 1, colIdx));

    for (let r = 0; r < tbl.grid.length; r += 1) {
      const cell = tbl.grid[r][pos];
      if (!cell) continue;
      if (cell.coveredBy) {
        const orig = tbl.grid[cell.coveredBy.r]?.[cell.coveredBy.c];
        if (orig && !orig.coveredBy && cell.coveredBy.c < pos) {
          if (cell.coveredBy.r === r) {
            orig.colspan = Math.max(1, (orig.colspan || 1) - 1);
          }
        }
        continue;
      }
      const cs = cell.colspan || 1;
      const rs = cell.rowspan || 1;
      if (cs > 1 && pos + 1 < tbl.columns) {
        tbl.grid[r][pos + 1] = {
          text: cell.text || "",
          colspan: cs - 1,
          rowspan: rs,
          nested: cell.nested || null,
        };
        for (let dr = 0; dr < rs; dr += 1) {
          for (let dc = 0; dc < cs - 1; dc += 1) {
            if (dr === 0 && dc === 0) continue;
            tbl.grid[r + dr][pos + 1 + dc] = { coveredBy: { r, c: pos + 1 } };
          }
        }
      }
    }

    for (const row of tbl.grid) {
      row.splice(pos, 1);
    }
    tbl.columns -= 1;
    tbl.alignments.splice(pos, 1);
    tbl.colWidths.splice(pos, 1);
    shiftCoveredRefs(tbl, (rr, cc) => ({ r: rr, c: cc > pos ? cc - 1 : cc }));
    const nextC = Math.min(pos, tbl.columns - 1);
    selection = { r1: selection.r2, c1: nextC, r2: selection.r2, c2: nextC };
    render();
  }

  function resizeRows(targetRows) {
    const tbl = currentTable();
    const clamped = Math.max(1, Math.min(200, targetRows));
    while (tbl.grid.length < clamped) {
      insertRowAt(tbl.grid.length);
    }
    while (tbl.grid.length > clamped) {
      removeRowAt(tbl.grid.length - 1);
    }
  }

  function resizeCols(targetCols) {
    const tbl = currentTable();
    const clamped = Math.max(1, Math.min(30, targetCols));
    while (tbl.columns < clamped) {
      insertColAt(tbl.columns);
    }
    while (tbl.columns > clamped) {
      removeColAt(tbl.columns - 1);
    }
  }

  function mergeSelection() {
    const tbl = currentTable();
    const { rMin, rMax, cMin, cMax } = expandSelForMerges(tbl, selection);
    const rs = rMax - rMin + 1;
    const cs = cMax - cMin + 1;
    if (rs === 1 && cs === 1) return;

    // Typst-Kopfzeilen-Schutz: Kopf- und Datenzeilen dürfen nicht gemeinsam verbunden werden
    const hdr = tbl.headerRows || 0;
    if (hdr > 0 && rMin < hdr && rMax >= hdr) {
      if (rMax + 1 <= 4) {
        tbl.headerRows = rMax + 1;
        notify?.(`Kopfzeilen auf ${tbl.headerRows} erweitert, um die Zellverbindung in Typst zu schützen.`);
      } else {
        notify?.("Verbundene Zelle darf nicht gleichzeitig im Tabellenkopf und in den Datenzeilen liegen. Bitte Kopfzeilen anpassen.", true);
        return;
      }
    }

    const mergedParts = [];
    for (let r = rMin; r <= rMax; r += 1) {
      for (let c = cMin; c <= cMax; c += 1) {
        const cell = tbl.grid[r][c];
        if (!cell.coveredBy && cell.text && cell.text.trim()) {
          mergedParts.push(cell.text.trim());
        }
      }
    }
    tbl.grid[rMin][cMin] = {
      text: mergedParts.join(" "),
      colspan: cs,
      rowspan: rs,
      nested: tbl.grid[rMin][cMin].nested || null,
    };
    for (let r = rMin; r <= rMax; r += 1) {
      for (let c = cMin; c <= cMax; c += 1) {
        if (r === rMin && c === cMin) continue;
        tbl.grid[r][c] = { coveredBy: { r: rMin, c: cMin } };
      }
    }
    selection = { r1: rMin, c1: cMin, r2: rMin, c2: cMin };
    render();
  }

  function splitSelection() {
    const tbl = currentTable();
    const { rMin, cMin } = expandSelForMerges(tbl, selection);
    const cell = tbl.grid[rMin]?.[cMin];
    if (!cell || cell.coveredBy) return;
    const rs = cell.rowspan || 1;
    const cs = cell.colspan || 1;
    cell.rowspan = 1;
    cell.colspan = 1;
    for (let r = rMin; r < rMin + rs; r += 1) {
      for (let c = cMin; c < cMin + cs; c += 1) {
        if (r === rMin && c === cMin) continue;
        tbl.grid[r][c] = emptyCell();
      }
    }
    selection = { r1: rMin, c1: cMin, r2: rMin, c2: cMin };
    render();
  }

  function applyImportedTable(modalData, sourceLabel) {
    const cur = currentTable();
    const existingCaption = rootTable?.titel || "";
    cur.columns = modalData.columns;
    cur.grid = modalData.grid;
    cur.alignments = modalData.alignments;
    cur.colWidths = modalData.colWidths;
    cur.headerRows = modalData.headerRows;
    cur.hasFooter = modalData.hasFooter;
    if (pathStack.length === 0) {
      rootTable.titel = modalData.titel || existingCaption;
      if (captionInput) captionInput.value = rootTable.titel;
    }
    selection = { r1: 0, c1: 0, r2: 0, c2: 0 };
    render();
    notify?.(`${sourceLabel} übernommen (${modalData.grid.length}×${modalData.columns}).`);
  }

  async function pasteFromClipboard() {
    let html = "";
    let plain = "";
    try {
      if (navigator.clipboard?.read) {
        const items = await navigator.clipboard.read();
        for (const item of items) {
          if (!html && item.types.includes("text/html")) {
            const blob = await item.getType("text/html");
            html = await blob.text();
          }
          if (!plain && item.types.includes("text/plain")) {
            const blob = await item.getType("text/plain");
            plain = await blob.text();
          }
        }
      }
    } catch {
      // Fallback unten
    }
    if (!plain) {
      try {
        if (navigator.clipboard?.readText) plain = await navigator.clipboard.readText();
      } catch {
        plain = "";
      }
    }

    if (html) {
      const parsedHtml = parseHtmlTable(html);
      if (parsedHtml) {
        applyImportedTable(importedTableToModalData(parsedHtml, rootTable?.titel || ""), "HTML-Tabelle");
        return;
      }
    }
    if (!plain || !plain.trim()) {
      plain = window.prompt("Tabellendaten (Excel/Calc/CSV/TSV) hier einfügen:") || "";
    }
    if (!plain.trim()) return;
    const { rows } = parseDelimitedText(plain);
    if (rows.length === 0) {
      notify?.("Keine Tabellendaten erkannt.", true);
      return;
    }
    applyImportedTable(rowsToGrid(rows), "Tabelle aus Zwischenablage");
  }

  async function importFromOfficeFile() {
    if (!isTauriRuntime()) {
      notify?.("Der .docx/.odt-Import steht nur in der Desktop-App zur Verfügung.", true);
      return;
    }
    const path = await pickOfficeTableFile();
    if (!path) return;
    try {
      const tables = await extractOfficeTables(path);
      if (!tables || tables.length === 0) {
        notify?.("In dieser Datei wurden keine Tabellen gefunden.", true);
        return;
      }
      if (tables.length === 1) {
        hideOfficePicker();
        applyImportedTable(importedTableToModalData(tables[0], rootTable?.titel || ""), "Office-Tabelle");
        return;
      }
      pendingOfficeTables = tables;
      const fileName = path.split(/[\\/]/).pop() || path;
      if (officeLabel) officeLabel.textContent = `${tables.length} Tabellen in „${fileName}“:`;
      if (officeSelect) {
        officeSelect.innerHTML = "";
        tables.forEach((dto, idx) => {
          const opt = document.createElement("option");
          opt.value = String(idx);
          opt.textContent = formatOfficeTableLabel(dto, idx);
          officeSelect.append(opt);
        });
      }
      if (officePicker) officePicker.hidden = false;
    } catch (err) {
      notify?.(`Importfehler: ${err}`, true);
    }
  }

  function close() {
    closeMenus();
    hideOfficePicker();
    backdrop.hidden = true;
    onApplyCallback = null;
    rootTable = null;
    pathStack = [];
    focusTarget = null;
  }

  function open({ tableData = null, onApply = null, initialRows = null, initialTableData = null } = {}) {
    closeMenus();
    hideOfficePicker();
    onApplyCallback = typeof onApply === "function" ? onApply : null;
    titleEl.textContent = onApplyCallback
      ? "Tabelle bearbeiten (Werkstatt 3.0)"
      : "Neue Tabelle (Werkstatt 3.0)";
    if (initialTableData) {
      rootTable = cloneTableData(initialTableData);
    } else if (initialRows) {
      rootTable = cloneTableData(rowsToGrid(initialRows));
    } else {
      rootTable = cloneTableData(tableData);
    }
    pathStack = [];
    selection = { r1: 0, c1: 0, r2: 0, c2: 0 };

    const showStyle = hasTableStyleOverrides(rootTable);
    if (stylePanel) stylePanel.hidden = !showStyle;
    if (previewPanel) previewPanel.hidden = true;
    if (previewToggleBtn) {
      previewToggleBtn.textContent = "▸ Vorschau";
      previewToggleBtn.setAttribute("aria-expanded", "false");
    }

    syncStyleUiFromRoot();
    render();
    backdrop.hidden = false;
  }

  // --- Event-Wiring ---
  document.getElementById("table-btn-close").addEventListener("click", close);
  document.getElementById("table-btn-cancel").addEventListener("click", close);
  document.getElementById("table-btn-save").addEventListener("click", () => {
    if (!rootTable) return;
    if (captionInput) rootTable.titel = captionInput.value.trim();
    const typst = serializeTable(rootTable);
    if (onApplyCallback) {
      onApplyCallback(typst);
    } else if (onInsertNew) {
      onInsertNew(typst);
    }
    close();
  });

  spinRows?.addEventListener("change", () => {
    const val = parseInt(spinRows.value, 10);
    if (Number.isFinite(val)) resizeRows(val);
  });
  spinCols?.addEventListener("change", () => {
    const val = parseInt(spinCols.value, 10);
    if (Number.isFinite(val)) resizeCols(val);
  });

  spinHeaderRows?.addEventListener("change", () => {
    const tbl = currentTable();
    if (!tbl) return;
    const next = Math.max(0, Math.min(4, Math.min(tbl.grid.length, parseInt(spinHeaderRows.value, 10) || 0)));
    tbl.headerRows = next;
    if (gridSpansCrossHeader(tbl.grid, next)) {
      notify?.("Hinweis: Mindestens eine verbundene Zelle überschreitet die neue Kopfzeilen-Grenze und wird in Typst geschützt flach gesetzt.");
    }
    render();
  });

  footerCb?.addEventListener("change", () => {
    const tbl = currentTable();
    if (!tbl) return;
    tbl.hasFooter = Boolean(footerCb.checked);
    render();
  });

  captionInput?.addEventListener("input", () => {
    if (!rootTable) return;
    rootTable.titel = captionInput.value;
    updatePreview();
  });

  // Aktive Spalte: Ausrichtung & Breite
  for (const btn of alignBtns) {
    btn.addEventListener("click", () => {
      const tbl = currentTable();
      if (!tbl) return;
      ensureColArrays(tbl);
      const col = Math.max(0, Math.min(tbl.columns - 1, selection.c2));
      tbl.alignments[col] = btn.dataset.tableAlign || "default";
      render();
    });
  }

  colWidthInput?.addEventListener("input", () => {
    const tbl = currentTable();
    if (!tbl) return;
    ensureColArrays(tbl);
    const col = Math.max(0, Math.min(tbl.columns - 1, selection.c2));
    tbl.colWidths[col] = colWidthInput.value.trim();
    // Spaltenkopf live aktualisieren ohne Fokusverlust
    const ths = gridHost.querySelectorAll("thead th.ws-cell-index");
    const th = ths[col + 1];
    if (th) {
      const alSym = ALIGN_SYMBOLS[tbl.alignments[col]] || "";
      const wBadge = tbl.colWidths[col] ? ` [${tbl.colWidths[col]}]` : "";
      th.textContent = `${colLabel(col)}${alSym}${wBadge}`;
    }
    updatePreview();
  });

  // Stil-Overrides
  styleToggleBtn?.addEventListener("click", () => {
    if (!stylePanel) return;
    stylePanel.hidden = !stylePanel.hidden;
    updateStyleToggleLabel();
  });

  previewToggleBtn?.addEventListener("click", () => {
    if (!previewPanel) return;
    previewPanel.hidden = !previewPanel.hidden;
    const expanded = !previewPanel.hidden;
    previewToggleBtn.textContent = `${expanded ? "▾" : "▸"} Vorschau`;
    previewToggleBtn.setAttribute("aria-expanded", String(expanded));
    updatePreview();
  });

  const onStyleFieldChange = () => {
    if (!rootTable) return;
    rootTable.stil = styleSelect?.value || "";
    rootTable.strichstaerke = strokeInput?.value?.trim() || "";
    rootTable.zebra = zebraSelect?.value || "";
    rootTable.dichte = densitySelect?.value || "";
    rootTable.kopf_farbe = sanitizeColorInput(headerBgInput?.value);
    rootTable.zebra_farbe = sanitizeColorInput(zebraBgInput?.value);
    rootTable.titel_pos = captionPosSelect?.value || "";
    const fw = fullWidthSelect?.value;
    rootTable.volle_breite = fw === "true" ? true : fw === "false" ? false : null;
    if (headerBgPicker && /^#[0-9a-fA-F]{6}$/.test(rootTable.kopf_farbe)) {
      headerBgPicker.value = rootTable.kopf_farbe;
    }
    if (zebraBgPicker && /^#[0-9a-fA-F]{6}$/.test(rootTable.zebra_farbe)) {
      zebraBgPicker.value = rootTable.zebra_farbe;
    }
    updateStyleToggleLabel();
    updatePreview();
  };

  styleSelect?.addEventListener("change", onStyleFieldChange);
  strokeInput?.addEventListener("input", onStyleFieldChange);
  zebraSelect?.addEventListener("change", onStyleFieldChange);
  densitySelect?.addEventListener("change", onStyleFieldChange);
  headerBgInput?.addEventListener("input", onStyleFieldChange);
  zebraBgInput?.addEventListener("input", onStyleFieldChange);
  captionPosSelect?.addEventListener("change", onStyleFieldChange);
  fullWidthSelect?.addEventListener("change", onStyleFieldChange);

  headerBgPicker?.addEventListener("input", () => {
    if (headerBgInput) headerBgInput.value = headerBgPicker.value.toUpperCase();
    onStyleFieldChange();
  });
  zebraBgPicker?.addEventListener("input", () => {
    if (zebraBgInput) zebraBgInput.value = zebraBgPicker.value.toUpperCase();
    onStyleFieldChange();
  });

  resetStyleBtn?.addEventListener("click", () => {
    if (!rootTable) return;
    rootTable.stil = "";
    rootTable.strichstaerke = "";
    rootTable.zebra = "";
    rootTable.dichte = "";
    rootTable.kopf_farbe = "";
    rootTable.zebra_farbe = "";
    rootTable.titel_pos = "";
    rootTable.volle_breite = null;
    syncStyleUiFromRoot();
    updatePreview();
  });

  // Zeilen-/Spalten-Buttons + Dropdown-Menüs
  document.getElementById("table-btn-add-row").addEventListener("click", () => {
    const tbl = currentTable();
    const { rMax } = expandSelForMerges(tbl, selection);
    insertRowAt(rMax + 1);
  });
  document.getElementById("table-add-row-menu-btn")?.addEventListener("click", (e) => {
    e.stopPropagation();
    const wasHidden = rowMenu.hidden;
    closeMenus();
    rowMenu.hidden = !wasHidden;
  });
  rowMenu?.addEventListener("click", (e) => {
    const btn = e.target.closest("[data-row-insert]");
    if (!btn) return;
    closeMenus();
    const tbl = currentTable();
    const n = expandSelForMerges(tbl, selection);
    const mode = btn.dataset.rowInsert;
    if (mode === "above") insertRowAt(n.rMin);
    else if (mode === "below") insertRowAt(n.rMax + 1);
    else insertRowAt(tbl.grid.length);
  });

  document.getElementById("table-btn-del-row").addEventListener("click", () => {
    removeRowAt(normSel().rMin);
  });

  document.getElementById("table-btn-add-col").addEventListener("click", () => {
    const tbl = currentTable();
    const { cMax } = expandSelForMerges(tbl, selection);
    insertColAt(cMax + 1);
  });
  document.getElementById("table-add-col-menu-btn")?.addEventListener("click", (e) => {
    e.stopPropagation();
    const wasHidden = colMenu.hidden;
    closeMenus();
    colMenu.hidden = !wasHidden;
  });
  colMenu?.addEventListener("click", (e) => {
    const btn = e.target.closest("[data-col-insert]");
    if (!btn) return;
    closeMenus();
    const tbl = currentTable();
    const n = expandSelForMerges(tbl, selection);
    const mode = btn.dataset.colInsert;
    if (mode === "left") insertColAt(n.cMin);
    else if (mode === "right") insertColAt(n.cMax + 1);
    else insertColAt(tbl.columns);
  });

  document.getElementById("table-btn-del-col").addEventListener("click", () => {
    removeColAt(normSel().cMin);
  });

  // Kontextmenü-Aktionen
  ctxMenu?.addEventListener("click", (e) => {
    const btn = e.target.closest("[data-ctx]");
    if (!btn || btn.disabled) return;
    const action = btn.dataset.ctx;
    closeMenus();
    const tbl = currentTable();
    const n = expandSelForMerges(tbl, selection);
    switch (action) {
      case "row-above": insertRowAt(n.rMin); break;
      case "row-below": insertRowAt(n.rMax + 1); break;
      case "row-del": removeRowAt(n.rMin); break;
      case "col-left": insertColAt(n.cMin); break;
      case "col-right": insertColAt(n.cMax + 1); break;
      case "col-del": removeColAt(n.cMin); break;
      case "merge": mergeSelection(); break;
      case "split": splitSelection(); break;
      case "nested": openNestedAt(n.rMin, n.cMin); break;
      case "drop-nested": dropNestedAt(n.rMin, n.cMin); break;
      default: break;
    }
  });

  mergeBtn.addEventListener("click", mergeSelection);
  splitBtn.addEventListener("click", splitSelection);
  document.getElementById("table-btn-nested").addEventListener("click", () => {
    const n = normSel();
    openNestedAt(n.rMin, n.cMin);
  });
  dropNestedBtn.addEventListener("click", () => {
    if (pathStack.length === 0) return;
    const step = pathStack.pop();
    const parent = currentTable();
    parent.grid[step.r][step.c].nested = null;
    selection = { r1: step.r, c1: step.c, r2: step.r, c2: step.c };
    render();
  });

  document.getElementById("table-btn-paste").addEventListener("click", pasteFromClipboard);
  document.getElementById("table-btn-office")?.addEventListener("click", importFromOfficeFile);

  document.getElementById("table-office-load")?.addEventListener("click", () => {
    const idx = parseInt(officeSelect?.value || "0", 10) || 0;
    const chosen = pendingOfficeTables[idx];
    hideOfficePicker();
    if (chosen) {
      applyImportedTable(importedTableToModalData(chosen, rootTable?.titel || ""), "Office-Tabelle");
    }
  });
  document.getElementById("table-office-cancel")?.addEventListener("click", hideOfficePicker);

  // Direktes Strg+V mit HTML-/Tabellen-Daten im Modal abfangen (nur wenn keine einzelne Input-Zelle mit normalem Text)
  backdrop.addEventListener("paste", (e) => {
    if (backdrop.hidden) return;
    const html = e.clipboardData?.getData("text/html") || "";
    if (html && /<table\b/i.test(html)) {
      const parsed = parseHtmlTable(html);
      if (parsed) {
        e.preventDefault();
        applyImportedTable(importedTableToModalData(parsed, rootTable?.titel || ""), "HTML-Tabelle");
      }
    }
  });

  backdrop.addEventListener("mousedown", (e) => {
    if (!e.target.closest(".ws-table-dropdown, .ws-table-context-menu, .ws-table-split-arrow")) {
      closeMenus();
    }
    if (e.target === backdrop) close();
  });
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && !backdrop.hidden) {
      const anyMenuOpen =
        (rowMenu && !rowMenu.hidden) ||
        (colMenu && !colMenu.hidden) ||
        (ctxMenu && !ctxMenu.hidden);
      if (anyMenuOpen) {
        e.stopPropagation();
        closeMenus();
        return;
      }
      e.stopPropagation();
      close();
    }
  });

  return {
    open,
    close,
    isOpen: () => !backdrop.hidden,
    save: () => document.getElementById("table-btn-save")?.click(),
  };
}
