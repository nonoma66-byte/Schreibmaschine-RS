import { parseDelimitedText, rowsToGrid, serializeTable } from "../editor/prosaBlocks.js";

function cloneTableData(data) {
  if (!data) {
    return rowsToGrid([
      ["*Spalte A*", "*Spalte B*"],
      ["Wert 1", "Wert 2"],
    ]);
  }
  if (data.grid) {
    return {
      columns: data.columns,
      stil: data.stil || "default",
      zebra: Boolean(data.zebra),
      breiten: data.breiten || "",
      ausrichtung: data.ausrichtung || "",
      grid: data.grid.map((row) =>
        row.map((cell) => {
          if (cell.coveredBy) {
            return { coveredBy: { r: cell.coveredBy.r, c: cell.coveredBy.c } };
          }
          return {
            text: cell.text || "",
            colspan: cell.colspan || 1,
            rowspan: cell.rowspan || 1,
            nested: cell.nested ? cloneTableData(cell.nested) : null,
          };
        }),
      ),
    };
  }
  return {
    ...rowsToGrid(data.rows),
    stil: data.stil || "default",
    zebra: Boolean(data.zebra),
    breiten: data.breiten || "",
    ausrichtung: data.ausrichtung || "",
  };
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

function emptyCell() {
  return { text: "", colspan: 1, rowspan: 1, nested: null };
}

/**
 * Overlay-Dialog für die Tabellen-Werkstatt 2.0:
 * - Zwischenablage-Import (Excel/Calc/CSV/TSV)
 * - Verbundene Zellen (`colspan` / `rowspan`)
 * - Verschachtelte Untertabellen mit Breadcrumb-Navigation
 * - In-Place-Bearbeitung bestehender `#table(...)`-Karten
 */
export function setupTableModal({ onInsertNew, notify }) {
  const backdrop = document.getElementById("table-modal-backdrop");
  const titleEl = document.getElementById("table-modal-title");
  const breadcrumbsEl = document.getElementById("table-breadcrumbs");
  const gridHost = document.getElementById("table-modal-grid-host");
  const dropNestedBtn = document.getElementById("table-btn-drop-nested");
  const mergeBtn = document.getElementById("table-btn-merge");
  const splitBtn = document.getElementById("table-btn-split");

  let rootTable = null;
  let pathStack = []; // [{ r, c, label }]
  let selection = { r1: 0, c1: 0, r2: 0, c2: 0 };
  let onApplyCallback = null;

  function currentTable() {
    let cur = rootTable;
    for (const step of pathStack) {
      cur = cur.grid[step.r][step.c].nested;
    }
    return cur;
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
    const rEnd = r + rs - 1;
    const cEnd = c + cs - 1;
    return r <= rMax && rEnd >= rMin && c <= cMax && cEnd >= cMin;
  }

  function updateButtons() {
    const tbl = currentTable();
    const n = expandSelForMerges(tbl, selection);
    const area = (n.rMax - n.rMin + 1) * (n.cMax - n.cMin + 1);
    mergeBtn.disabled = area < 2;
    const orig = tbl.grid[n.rMin]?.[n.cMin];
    splitBtn.disabled = !orig || orig.coveredBy || ((orig.colspan || 1) <= 1 && (orig.rowspan || 1) <= 1);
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

  function render() {
    renderBreadcrumbs();
    const tbl = currentTable();
    gridHost.innerHTML = "";

    const table = document.createElement("table");
    table.className = "csv-edit-table ws-table-editor";

    // Spaltenköpfe (A, B, C...)
    const thead = document.createElement("thead");
    const htr = document.createElement("tr");
    const corner = document.createElement("th");
    corner.className = "ws-cell-index";
    htr.append(corner);
    for (let c = 0; c < tbl.columns; c += 1) {
      const th = document.createElement("th");
      th.className = "ws-cell-index";
      th.textContent = colLabel(c);
      htr.append(th);
    }
    thead.append(htr);
    table.append(thead);

    const tbody = document.createElement("tbody");
    tbl.grid.forEach((row, r) => {
      const tr = document.createElement("tr");
      const rHead = document.createElement("th");
      rHead.className = "ws-cell-index";
      rHead.textContent = String(r + 1);
      tr.append(rHead);

      for (let c = 0; c < tbl.columns; c += 1) {
        const cell = row[c];
        if (!cell || cell.coveredBy) continue;
        const rs = cell.rowspan || 1;
        const cs = cell.colspan || 1;
        const td = document.createElement("td");
        td.rowSpan = rs;
        td.colSpan = cs;
        if (cellInSelection(r, c, rs, cs)) {
          td.classList.add("is-selected");
        }

        const selectCell = (shiftKey) => {
          if (shiftKey) {
            selection = { r1: selection.r1, c1: selection.c1, r2: r, c2: c };
          } else {
            selection = { r1: r, c1: c, r2: r, c2: c };
          }
          // Auswahl visuell aktualisieren ohne Fokusverlust auf Inputs
          tbody.querySelectorAll("td").forEach((el) => {
            const er = Number(el.dataset.r);
            const ec = Number(el.dataset.c);
            const ers = Number(el.dataset.rs);
            const ecs = Number(el.dataset.cs);
            el.classList.toggle("is-selected", cellInSelection(er, ec, ers, ecs));
          });
          updateButtons();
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
          selection = { r1: r, c1: c, r2: r, c2: c };
          openNestedAt(r, c);
        });

        if (cell.nested) {
          const badge = document.createElement("button");
          badge.type = "button";
          badge.className = "ws-nested-badge";
          badge.textContent = `↳ Untertabelle (${cell.nested.grid.length}×${cell.nested.columns})`;
          badge.addEventListener("click", (e) => {
            e.stopPropagation();
            openNestedAt(r, c);
          });
          td.append(badge);
        } else {
          const input = document.createElement("input");
          input.type = "text";
          input.className = "sm-table-cell-input";
          input.value = cell.text || "";
          input.addEventListener("focus", () => selectCell(false));
          input.addEventListener("input", () => {
            cell.text = input.value;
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
  }

  function mergeSelection() {
    const tbl = currentTable();
    const { rMin, rMax, cMin, cMax } = expandSelForMerges(tbl, selection);
    const rs = rMax - rMin + 1;
    const cs = cMax - cMin + 1;
    if (rs === 1 && cs === 1) return;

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

  async function pasteFromClipboard() {
    let raw = "";
    try {
      if (navigator.clipboard?.readText) {
        raw = await navigator.clipboard.readText();
      }
    } catch {
      raw = "";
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
    const next = rowsToGrid(rows);
    const tbl = currentTable();
    tbl.columns = next.columns;
    tbl.grid = next.grid;
    selection = { r1: 0, c1: 0, r2: 0, c2: 0 };
    render();
    notify?.(`Tabelle aus Zwischenablage geladen (${rows.length}×${next.columns}).`);
  }

  function close() {
    backdrop.hidden = true;
    onApplyCallback = null;
    rootTable = null;
    pathStack = [];
  }

  function open({ tableData = null, onApply = null, initialRows = null } = {}) {
    onApplyCallback = typeof onApply === "function" ? onApply : null;
    titleEl.textContent = onApplyCallback ? "Tabelle bearbeiten (Werkstatt)" : "Neue Tabelle (Werkstatt)";
    rootTable = initialRows ? rowsToGrid(initialRows) : cloneTableData(tableData);
    const styleEl = document.getElementById("table-style-select");
    const zebraEl = document.getElementById("table-zebra-cb");
    const widthsEl = document.getElementById("table-widths-input");
    const alignEl = document.getElementById("table-align-select");
    if (styleEl) styleEl.value = rootTable.stil || "default";
    if (zebraEl) zebraEl.checked = Boolean(rootTable.zebra);
    if (widthsEl) widthsEl.value = rootTable.breiten || "";
    if (alignEl) alignEl.value = rootTable.ausrichtung || "";
    pathStack = [];
    selection = { r1: 0, c1: 0, r2: 0, c2: 0 };
    render();
    backdrop.hidden = false;
  }

  document.getElementById("table-btn-close").addEventListener("click", close);
  document.getElementById("table-btn-cancel").addEventListener("click", close);
  document.getElementById("table-btn-save").addEventListener("click", () => {
    if (!rootTable) return;
    const styleEl = document.getElementById("table-style-select");
    const zebraEl = document.getElementById("table-zebra-cb");
    const widthsEl = document.getElementById("table-widths-input");
    const alignEl = document.getElementById("table-align-select");
    rootTable.stil = styleEl?.value || "default";
    rootTable.zebra = Boolean(zebraEl?.checked);
    rootTable.breiten = widthsEl?.value?.trim() || "";
    rootTable.ausrichtung = alignEl?.value || "";
    const typst = serializeTable(rootTable);
    if (onApplyCallback) {
      onApplyCallback(typst);
    } else if (onInsertNew) {
      onInsertNew(typst);
    }
    close();
  });

  document.getElementById("table-btn-add-row").addEventListener("click", () => {
    const tbl = currentTable();
    tbl.grid.push(Array.from({ length: tbl.columns }, () => emptyCell()));
    render();
  });
  document.getElementById("table-btn-del-row").addEventListener("click", () => {
    const tbl = currentTable();
    if (tbl.grid.length <= 1) return;
    const lastIdx = tbl.grid.length - 1;
    // Gekappte rowspan-Zellen oben anpassen
    for (let r = 0; r < lastIdx; r += 1) {
      for (let c = 0; c < tbl.columns; c += 1) {
        const cell = tbl.grid[r][c];
        if (!cell.coveredBy && r + (cell.rowspan || 1) > lastIdx) {
          cell.rowspan = Math.max(1, lastIdx - r);
        }
      }
    }
    tbl.grid.pop();
    selection = { r1: 0, c1: 0, r2: 0, c2: 0 };
    render();
  });
  document.getElementById("table-btn-add-col").addEventListener("click", () => {
    const tbl = currentTable();
    tbl.columns += 1;
    for (const row of tbl.grid) {
      row.push(emptyCell());
    }
    render();
  });
  document.getElementById("table-btn-del-col").addEventListener("click", () => {
    const tbl = currentTable();
    if (tbl.columns <= 1) return;
    const lastIdx = tbl.columns - 1;
    for (let r = 0; r < tbl.grid.length; r += 1) {
      for (let c = 0; c < lastIdx; c += 1) {
        const cell = tbl.grid[r][c];
        if (!cell.coveredBy && c + (cell.colspan || 1) > lastIdx) {
          cell.colspan = Math.max(1, lastIdx - c);
        }
      }
      tbl.grid[r].pop();
    }
    tbl.columns -= 1;
    selection = { r1: 0, c1: 0, r2: 0, c2: 0 };
    render();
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
    save: () => document.getElementById("table-btn-save")?.click(),
  };
}
