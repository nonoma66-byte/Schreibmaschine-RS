// Konverter für HTML-Zwischenablage (Word, Writer, Excel, Calc, Browser) und Rust-ImportedTableDto (Spec 027).
import { inferSafeHeaderRows, normalizeAlignmentToken } from "./prosaBlocks.js";

function cssHasBold(styleVal) {
  const s = String(styleVal || "").toLowerCase().replace(/\s+/g, "");
  return s.includes("font-weight:bold") || /font-weight:[6-9]00/.test(s);
}

function cssHasItalic(styleVal) {
  const s = String(styleVal || "").toLowerCase().replace(/\s+/g, "");
  return s.includes("font-style:italic") || s.includes("font-style:oblique");
}

const BR_SENTINEL = "\u0002BR\u0002";

function extractHtmlCellInline(node, out) {
  if (!node) return;
  if (node.nodeType === 3) {
    const norm = String(node.nodeValue || "").replace(/\u00a0/g, " ").replace(/[\r\n\t]+/g, " ");
    out.push(norm);
    return;
  }
  if (node.nodeType !== 1) return;
  const tag = node.tagName.toLowerCase();
  if (tag === "style" || tag === "script") return;
  if (tag === "br") {
    out.push(BR_SENTINEL);
    return;
  }

  const styleVal = node.getAttribute("style") || "";
  const isBlock = tag === "p" || tag === "div" || tag === "li";
  const addBold = tag === "b" || tag === "strong" || cssHasBold(styleVal);
  const addItalic = tag === "i" || tag === "em" || cssHasItalic(styleVal);

  if (isBlock && out.length > 0 && out[out.length - 1] !== BR_SENTINEL) {
    out.push(BR_SENTINEL);
  }
  if (addBold) out.push("*");
  if (addItalic) out.push("_");

  for (const child of node.childNodes) {
    extractHtmlCellInline(child, out);
  }

  if (addItalic) out.push("_");
  if (addBold) out.push("*");
}

function extractHtmlCellText(cellEl) {
  const parts = [];
  const styleVal = cellEl.getAttribute("style") || "";
  const isTd = cellEl.tagName.toLowerCase() === "td";
  const addBold = isTd && cssHasBold(styleVal);
  const addItalic = cssHasItalic(styleVal);
  if (addBold) parts.push("*");
  if (addItalic) parts.push("_");
  for (const child of cellEl.childNodes) {
    extractHtmlCellInline(child, parts);
  }
  if (addItalic) parts.push("_");
  if (addBold) parts.push("*");

  let raw = parts.join("");
  raw = raw.replace(/\*\s*\*/g, "").replace(/_\s*_/g, "");
  const lines = raw
    .split(BR_SENTINEL)
    .map((ln) => ln.replace(/[ \t]+/g, " ").trim())
    .filter(Boolean);
  return lines.join("\\ ");
}

function extractCellAlign(cellEl) {
  const alignAttr = String(cellEl.getAttribute("align") || "").toLowerCase();
  const styleCompact = String(cellEl.getAttribute("style") || "").toLowerCase().replace(/\s+/g, "");
  if (alignAttr.includes("center") || styleCompact.includes("text-align:center")) return "center";
  if (alignAttr.includes("right") || styleCompact.includes("text-align:right")) return "right";
  if (alignAttr.includes("left") || styleCompact.includes("text-align:left")) return "left";
  return "default";
}

function majorityAlign(votes) {
  if (!votes || votes.length === 0) return "default";
  const counts = new Map();
  for (const v of votes) {
    counts.set(v, (counts.get(v) || 0) + 1);
  }
  let best = "default";
  let bestCount = 0;
  for (const [k, c] of counts.entries()) {
    if (c > bestCount) {
      best = k;
      bestCount = c;
    }
  }
  return best;
}

/**
 * Extrahiert die erste HTML-Tabelle aus der Zwischenablage (inkl. colspan/rowspan,
 * thead/tfoot, Ausrichtung, *fett* / _kursiv_ und <br>/<p>-Umbrüchen).
 */
export function parseHtmlTable(htmlText) {
  if (!htmlText || !/<table\b/i.test(String(htmlText))) return null;
  if (typeof DOMParser === "undefined") return null;

  const doc = new DOMParser().parseFromString(String(htmlText), "text/html");
  const tableEl = doc.querySelector("table");
  if (!tableEl) return null;

  // Caption nur für die äußerste Tabelle lesen
  let caption = "";
  for (const child of tableEl.children) {
    if (child.tagName.toLowerCase() === "caption") {
      caption = String(child.textContent || "").replace(/\s+/g, " ").trim();
      break;
    }
  }

  const allTrs = Array.from(tableEl.querySelectorAll("tr")).filter(
    (tr) => tr.closest("table") === tableEl,
  );
  if (allTrs.length === 0) return null;

  const bodyTrs = [];
  const footTrs = [];
  for (const tr of allTrs) {
    const parentTag = tr.parentElement?.tagName.toLowerCase() || "";
    const inThead = parentTag === "thead";
    const inTfoot = parentTag === "tfoot";
    const cellEls = Array.from(tr.children).filter((el) => {
      const t = el.tagName.toLowerCase();
      return t === "td" || t === "th";
    });
    if (cellEls.length === 0) continue;
    const entry = { inThead, inTfoot, cellEls };
    if (inTfoot) footTrs.push(entry);
    else bodyTrs.push(entry);
  }

  const orderedRows = [...bodyTrs, ...footTrs];
  if (orderedRows.length === 0) return null;

  const hasFooter = footTrs.length > 0;
  const grid = [];
  const occupied = new Set();
  const spans = [];
  const colAlignVotes = new Map();
  let maxCols = 0;
  let headerRows = 0;
  let inLeadingHeader = true;

  const ensureSize = (rEnd, cEnd) => {
    if (cEnd > maxCols) {
      for (const row of grid) {
        while (row.length < cEnd) row.push("");
      }
      maxCols = cEnd;
    }
    while (grid.length < rEnd) {
      grid.push(Array(maxCols).fill(""));
    }
  };

  orderedRows.forEach(({ inThead, cellEls }, rIdx) => {
    const allTh = cellEls.every((el) => el.tagName.toLowerCase() === "th");
    if (inLeadingHeader && (inThead || allTh)) {
      headerRows = rIdx + 1;
    } else {
      inLeadingHeader = false;
    }

    let cIdx = 0;
    for (const el of cellEls) {
      while (occupied.has(`${rIdx},${cIdx}`)) {
        cIdx += 1;
      }
      const rs = Math.max(1, parseInt(el.getAttribute("rowspan") || "1", 10) || 1);
      const cs = Math.max(1, parseInt(el.getAttribute("colspan") || "1", 10) || 1);
      ensureSize(rIdx + rs, cIdx + cs);
      for (let rr = rIdx; rr < rIdx + rs; rr += 1) {
        for (let cc = cIdx; cc < cIdx + cs; cc += 1) {
          occupied.add(`${rr},${cc}`);
        }
      }
      grid[rIdx][cIdx] = extractHtmlCellText(el);
      if (rs > 1 || cs > 1) {
        spans.push({ row: rIdx, col: cIdx, rowspan: rs, colspan: cs });
      }
      const al = extractCellAlign(el);
      if (al !== "default" && cs === 1) {
        if (!colAlignVotes.has(cIdx)) colAlignVotes.set(cIdx, []);
        colAlignVotes.get(cIdx).push(al);
      }
      cIdx += cs;
    }
  });

  if (grid.length === 0 || maxCols === 0) return null;

  // Für inferSafeHeaderRows ein temporäres Zell-Raster mit Spans aufbauen
  const spanGrid = grid.map((row) =>
    row.map((txt) => ({ text: txt, colspan: 1, rowspan: 1, nested: null })),
  );
  for (const sp of spans) {
    if (spanGrid[sp.row]?.[sp.col]) {
      spanGrid[sp.row][sp.col].rowspan = Math.min(sp.rowspan, grid.length - sp.row);
      spanGrid[sp.row][sp.col].colspan = Math.min(sp.colspan, maxCols - sp.col);
    }
  }
  const safeHeaderRows = inferSafeHeaderRows(headerRows === 0 ? 1 : headerRows, spanGrid, 4);

  const alignments = [];
  for (let c = 0; c < maxCols; c += 1) {
    alignments.push(majorityAlign(colAlignVotes.get(c)));
  }

  return {
    rows: grid,
    alignments,
    col_widths: Array(maxCols).fill(""),
    header_rows: Math.min(safeHeaderRows, grid.length),
    has_footer: hasFooter,
    caption,
    spans,
  };
}

/**
 * Konvertiert ein HTML- oder Rust-`ImportedTableDto` in das interne Datenmodell von `tableModal.js`.
 */
export function importedTableToModalData(dto, existingCaption = "") {
  const rows = Array.isArray(dto?.rows) && dto.rows.length > 0 ? dto.rows : [["", ""]];
  const rowCount = rows.length;
  const colCount = Math.max(1, ...rows.map((r) => (Array.isArray(r) ? r.length : 0)));

  const grid = [];
  for (let r = 0; r < rowCount; r += 1) {
    const outRow = [];
    for (let c = 0; c < colCount; c += 1) {
      outRow.push({
        text: String(rows[r]?.[c] ?? ""),
        colspan: 1,
        rowspan: 1,
        nested: null,
      });
    }
    grid.push(outRow);
  }

  const spans = Array.isArray(dto?.spans) ? dto.spans : [];
  for (const sp of spans) {
    const r = Number(sp?.row);
    const c = Number(sp?.col);
    const rs = Math.max(1, Math.min(Number(sp?.rowspan) || 1, rowCount - r));
    const cs = Math.max(1, Math.min(Number(sp?.colspan) || 1, colCount - c));
    if (r < 0 || c < 0 || r >= rowCount || c >= colCount) continue;
    if (rs === 1 && cs === 1) continue;
    if (grid[r][c]?.coveredBy) continue;
    grid[r][c].rowspan = rs;
    grid[r][c].colspan = cs;
    for (let rr = r; rr < r + rs; rr += 1) {
      for (let cc = c; cc < c + cs; cc += 1) {
        if (rr === r && cc === c) continue;
        grid[rr][cc] = { coveredBy: { r, c } };
      }
    }
  }

  const alignments = [];
  const colWidths = [];
  for (let c = 0; c < colCount; c += 1) {
    alignments.push(normalizeAlignmentToken(dto?.alignments?.[c]));
    colWidths.push(String(dto?.col_widths?.[c] || "").trim());
  }

  const rawHdr = Number.isFinite(Number(dto?.header_rows)) ? Number(dto.header_rows) : 1;
  const headerRows = Math.max(0, Math.min(4, Math.min(rowCount, rawHdr)));
  const titel = String(dto?.caption || existingCaption || "").trim();

  return {
    columns: colCount,
    grid,
    alignments,
    colWidths,
    headerRows,
    hasFooter: Boolean(dto?.has_footer),
    titel,
    stil: "",
    zebra: "",
    kopf_farbe: "",
    zebra_farbe: "",
    dichte: "",
    strichstaerke: "",
    titel_pos: "",
    volle_breite: null,
  };
}
