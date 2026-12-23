/**
 * Overlay-Modal zum Bearbeiten externer UTF-8-CSV/TSV-Tabellen (Spec 003).
 */
export function setupCsvModal({ readCsvFullFn, writeCsvFullFn, notify, onSaved }) {
  const backdrop = document.getElementById("csv-modal-backdrop");
  const titleEl = document.getElementById("csv-modal-title");
  const metaEl = document.getElementById("csv-modal-meta");
  const tableHost = document.getElementById("csv-modal-table-host");
  const btnAddRow = document.getElementById("csv-btn-add-row");
  const btnAddCol = document.getElementById("csv-btn-add-col");
  const btnSave = document.getElementById("csv-btn-save");
  const btnClose = document.getElementById("csv-btn-close");
  const btnCancel = document.getElementById("csv-btn-cancel");

  let activeProjectDir = null;
  let activeRelPath = null;
  let delimiter = ";";
  let rows = [];

  function normalizeRows() {
    const colCount = Math.max(1, ...rows.map((r) => r.length));
    for (const r of rows) {
      while (r.length < colCount) r.push("");
    }
    return colCount;
  }

  function renderGrid() {
    tableHost.innerHTML = "";
    if (rows.length === 0) rows = [[""]];
    const colCount = normalizeRows();

    const table = document.createElement("table");
    table.className = "csv-edit-table";

    const colHeaderRow = document.createElement("tr");
    const corner = document.createElement("th");
    corner.className = "csv-row-ctl";
    colHeaderRow.append(corner);

    for (let c = 0; c < colCount; c += 1) {
      const th = document.createElement("th");
      const wrap = document.createElement("div");
      wrap.className = "csv-col-head";
      const lbl = document.createElement("span");
      lbl.textContent = `Sp. ${c + 1}`;
      const del = document.createElement("button");
      del.type = "button";
      del.className = "csv-mini-btn";
      del.textContent = "×";
      del.title = "Spalte löschen";
      del.disabled = colCount <= 1;
      del.addEventListener("click", () => {
        if (colCount <= 1) return;
        rows = rows.map((r) => r.filter((_, idx) => idx !== c));
        renderGrid();
      });
      wrap.append(lbl, del);
      th.append(wrap);
      colHeaderRow.append(th);
    }

    const thead = document.createElement("thead");
    thead.append(colHeaderRow);
    table.append(thead);

    const tbody = document.createElement("tbody");
    rows.forEach((row, rIdx) => {
      const tr = document.createElement("tr");
      const rowCtl = document.createElement("td");
      rowCtl.className = "csv-row-ctl";
      const delRow = document.createElement("button");
      delRow.type = "button";
      delRow.className = "csv-mini-btn";
      delRow.textContent = "×";
      delRow.title = "Zeile löschen";
      delRow.disabled = rows.length <= 1;
      delRow.addEventListener("click", () => {
        if (rows.length <= 1) return;
        rows.splice(rIdx, 1);
        renderGrid();
      });
      rowCtl.append(delRow);
      tr.append(rowCtl);

      row.forEach((cell, cIdx) => {
        const td = document.createElement("td");
        const input = document.createElement("input");
        input.type = "text";
        input.className = "csv-cell-input";
        if (rIdx === 0) input.classList.add("is-header");
        input.value = cell;
        input.addEventListener("input", () => {
          rows[rIdx][cIdx] = input.value;
        });
        td.append(input);
        tr.append(td);
      });
      tbody.append(tr);
    });
    table.append(tbody);
    tableHost.append(table);
  }

  function close() {
    backdrop.hidden = true;
    activeRelPath = null;
  }

  async function open(projectDir, relPath) {
    if (!projectDir) {
      notify("Bitte speichere das Dokument zuerst, um CSV-Dateien zu bearbeiten.", true);
      return;
    }
    try {
      const data = await readCsvFullFn(projectDir, relPath);
      activeProjectDir = projectDir;
      activeRelPath = relPath;
      delimiter = data.delimiter || ";";
      rows = data.rows && data.rows.length > 0 ? data.rows.map((r) => [...r]) : [[""]];
      titleEl.textContent = relPath;
      const delimLabel = delimiter === "\t" ? "Tabulator" : `"${delimiter}"`;
      metaEl.textContent = `${rows.length} Zeilen · Trennzeichen: ${delimLabel} · UTF-8`;
      renderGrid();
      backdrop.hidden = false;
    } catch (err) {
      notify(`CSV konnte nicht geladen werden: ${err}`, true);
    }
  }

  btnAddRow.addEventListener("click", () => {
    const colCount = normalizeRows();
    rows.push(Array(colCount).fill(""));
    renderGrid();
  });

  btnAddCol.addEventListener("click", () => {
    normalizeRows();
    for (const r of rows) r.push("");
    renderGrid();
  });

  btnSave.addEventListener("click", async () => {
    if (!activeProjectDir || !activeRelPath) return;
    try {
      await writeCsvFullFn(activeProjectDir, activeRelPath, rows, delimiter);
      const savedPath = activeRelPath;
      close();
      if (onSaved) onSaved(savedPath);
      notify(`CSV gespeichert: ${savedPath}`);
    } catch (err) {
      notify(`CSV konnte nicht gespeichert werden: ${err}`, true);
    }
  });

  btnClose.addEventListener("click", close);
  btnCancel.addEventListener("click", close);
  backdrop.addEventListener("mousedown", (event) => {
    if (event.target === backdrop) close();
  });
  document.addEventListener("keydown", (event) => {
    if (event.key === "Escape" && !backdrop.hidden) {
      close();
    }
  });

  return { open, close, isOpen: () => !backdrop.hidden };
}
