// Reiner, DOM-freier Parser & Serializer für Prosa-Typst-Bausteine (Spec 003).

function findMatchingDelim(text, openIndex, openChar, closeChar) {
  let depth = 0;
  let inString = false;
  let escaped = false;

  for (let i = openIndex; i < text.length; i += 1) {
    const ch = text[i];
    if (inString) {
      if (escaped) {
        escaped = false;
      } else if (ch === "\\") {
        escaped = true;
      } else if (ch === '"') {
        inString = false;
      }
      continue;
    }

    if (ch === '"') {
      inString = true;
      continue;
    }
    if (ch === openChar) {
      depth += 1;
    } else if (ch === closeChar) {
      depth -= 1;
      if (depth === 0) return i;
    }
  }
  return -1;
}

function splitTopLevelArgs(inner) {
  const args = [];
  let start = 0;
  let parenDepth = 0;
  let bracketDepth = 0;
  let inString = false;
  let escaped = false;

  for (let i = 0; i < inner.length; i += 1) {
    const ch = inner[i];
    if (inString) {
      if (escaped) {
        escaped = false;
      } else if (ch === "\\") {
        escaped = true;
      } else if (ch === '"') {
        inString = false;
      }
      continue;
    }
    if (ch === '"') {
      inString = true;
    } else if (ch === "(") {
      parenDepth += 1;
    } else if (ch === ")") {
      parenDepth = Math.max(0, parenDepth - 1);
    } else if (ch === "[") {
      bracketDepth += 1;
    } else if (ch === "]") {
      bracketDepth = Math.max(0, bracketDepth - 1);
    } else if (ch === "," && parenDepth === 0 && bracketDepth === 0) {
      const piece = inner.slice(start, i).trim();
      if (piece) args.push(piece);
      start = i + 1;
    }
  }

  const tail = inner.slice(start).trim();
  if (tail) args.push(tail);
  return args;
}

function unquoteString(raw) {
  const t = String(raw || "").trim();
  if (t.startsWith('"') && t.endsWith('"') && t.length >= 2) {
    return t.slice(1, -1).replace(/\\"/g, '"').replace(/\\\\/g, "\\");
  }
  return t;
}

function unwrapBrackets(raw) {
  const t = String(raw || "").trim();
  if (t === "none") return "";
  if (t.startsWith("[") && t.endsWith("]") && t.length >= 2) {
    return t.slice(1, -1);
  }
  if (t.startsWith('"') && t.endsWith('"') && t.length >= 2) {
    return unquoteString(t);
  }
  return t;
}

function parseArgsMap(args) {
  const positional = [];
  const named = {};

  for (const arg of args) {
    const m = arg.match(/^([a-zA-Z_][a-zA-Z0-9_-]*)\s*:\s*([\s\S]+)$/);
    if (m) {
      named[m[1]] = m[2].trim();
    } else {
      positional.push(arg);
    }
  }
  return { positional, named };
}

function quoteTypst(str) {
  return `"${String(str ?? "").replace(/\\/g, "\\\\").replace(/"/g, '\\"')}"`;
}

function escapeBracketText(str) {
  return String(str ?? "").replace(/\]/g, "\\]");
}

const BS_SENTINEL = "\u0000BS\u0000";

function isWordChar(ch) {
  return /[\p{L}\p{N}_]/u.test(ch);
}

function findClosingDelim(chars, openIdx, delim) {
  let j = openIdx + 1;
  if (j >= chars.length || /\s/.test(chars[j])) return -1;
  while (j < chars.length) {
    const ch = chars[j];
    if (ch === "\\") {
      j += 2;
      continue;
    }
    if (ch === delim) {
      const prevIsWs = /\s/.test(chars[j - 1]);
      const nextIsSame = j + 1 < chars.length && chars[j + 1] === delim;
      const nextIsWord = j + 1 < chars.length && isWordChar(chars[j + 1]);
      const valid = delim === "_" ? !prevIsWs && !nextIsSame && !nextIsWord : !prevIsWs && !nextIsSame;
      if (valid) return j;
    }
    j += 1;
  }
  return -1;
}

function escapePlainTypstSegment(seg, atLineStart) {
  const chars = Array.from(seg);
  let out = "";
  let i = 0;
  while (i < chars.length) {
    const ch = chars[i];
    if (ch === "\\" && i + 1 < chars.length && chars[i + 1] === "\\") {
      out += "\\\\";
      i += 2;
      continue;
    }
    if (ch === "/" && i + 1 < chars.length && (chars[i + 1] === "/" || chars[i + 1] === "*")) {
      out += "\\/";
      i += 1;
      continue;
    }
    if ("#$@<>[]`*_".includes(ch)) {
      out += `\\${ch}`;
    } else {
      out += ch;
    }
    i += 1;
  }
  if (atLineStart && /^[-+=](?:\s|$)/.test(out)) {
    return `\\${out}`;
  }
  return out;
}

function escapeTypstLine(line, allowNestedStrong = true) {
  if (!line) return "";
  const chars = Array.from(line);
  let out = "";
  let plainBuf = "";
  let firstSegment = true;
  let i = 0;

  while (i < chars.length) {
    const ch = chars[i];
    const prev = i > 0 ? chars[i - 1] : "";
    const next = i + 1 < chars.length ? chars[i + 1] : "";

    const canOpenStrong =
      allowNestedStrong &&
      ch === "*" &&
      prev !== "\\" &&
      prev !== "*" &&
      next !== "" &&
      next !== "*" &&
      !/\s/.test(next);
    if (canOpenStrong) {
      const closeIdx = findClosingDelim(chars, i, "*");
      if (closeIdx !== -1) {
        if (plainBuf) {
          out += escapePlainTypstSegment(plainBuf, firstSegment);
          plainBuf = "";
        }
        const inner = chars.slice(i + 1, closeIdx).join("");
        out += `*${escapeTypstLine(inner, false)}*`;
        firstSegment = false;
        i = closeIdx + 1;
        continue;
      }
    }

    const canOpenEmph =
      ch === "_" &&
      prev !== "\\" &&
      !(prev && isWordChar(prev)) &&
      next !== "" &&
      next !== "_" &&
      !/\s/.test(next);
    if (canOpenEmph) {
      const closeIdx = findClosingDelim(chars, i, "_");
      if (closeIdx !== -1) {
        if (plainBuf) {
          out += escapePlainTypstSegment(plainBuf, firstSegment);
          plainBuf = "";
        }
        const inner = chars.slice(i + 1, closeIdx).join("");
        out += `_${escapePlainTypstSegment(inner, false)}_`;
        firstSegment = false;
        i = closeIdx + 1;
        continue;
      }
    }

    if (ch === "\\" && next === "\\") {
      plainBuf += "\\\\";
      i += 2;
      continue;
    }
    plainBuf += ch;
    i += 1;
  }

  if (plainBuf) {
    out += escapePlainTypstSegment(plainBuf, firstSegment);
  }
  return out;
}

function splitCellLines(raw) {
  const parts = [];
  let start = 0;
  let i = 0;
  while (i < raw.length) {
    const ch = raw[i];
    if (ch === "\n") {
      parts.push(raw.slice(start, i));
      i += 1;
      start = i;
      continue;
    }
    if (ch === "\\") {
      parts.push(raw.slice(start, i));
      i += 1;
      while (i < raw.length && (raw[i] === " " || raw[i] === "\t")) i += 1;
      start = i;
      continue;
    }
    i += 1;
  }
  parts.push(raw.slice(start));
  return parts;
}

/**
 * Escaped Typst-Sonderzeichen in Tabellenzellen defensiv (Parität zu `sm-core::tables::escape_typst_cell_text`).
 */
export function escapeTypstCellText(text) {
  const norm = String(text ?? "").replace(/\r\n/g, "\n").replace(/\r/g, "\n").trim();
  if (!norm) return "";
  const stashed = norm.replace(/\\\\/g, BS_SENTINEL);
  return splitCellLines(stashed)
    .map((part) => escapeTypstLine(part.trim().replaceAll(BS_SENTINEL, "\\\\"), true))
    .join("\\ ");
}

/**
 * Macht `escapeTypstCellText` für die Anzeige und Bearbeitung im Tabellen-Raster rückgängig.
 */
export function unescapeTypstCellText(inner) {
  const trimmed = String(inner ?? "").trim();
  if (!trimmed) return "";
  const chars = Array.from(trimmed.replace(/\\\\/g, BS_SENTINEL));
  let out = "";
  let i = 0;
  while (i < chars.length) {
    const ch = chars[i];
    if (ch === "\\") {
      let j = i + 1;
      while (j < chars.length && (chars[j] === " " || chars[j] === "\t")) j += 1;
      if (j < chars.length && chars[j] === "\n") {
        j += 1;
        while (j < chars.length && (chars[j] === " " || chars[j] === "\t")) j += 1;
        out += "\\ ";
        i = j;
        continue;
      }
      if (j > i + 1) {
        out += "\\ ";
        i = j;
        continue;
      }
      if (i + 1 < chars.length && "#$@<>[]/`*_-+=".includes(chars[i + 1])) {
        out += chars[i + 1];
        i += 2;
        continue;
      }
    }
    if (ch === "\n" || ch === "\r" || ch === "\t") {
      if (!out.endsWith(" ")) out += " ";
      i += 1;
      continue;
    }
    out += ch;
    i += 1;
  }
  return out.replaceAll(BS_SENTINEL, "\\\\").trim();
}

export function normalizeAlignmentToken(tok) {
  const raw = String(tok ?? "").trim().toLowerCase();
  if (raw === "left" || raw === "l" || raw === "links") return "left";
  if (raw === "center" || raw === "c" || raw === "mitte") return "center";
  if (raw === "right" || raw === "r" || raw === "rechts") return "right";
  return "default";
}

export function parseTableAlignments(rawAlign, colCount) {
  const n = Math.max(1, Number(colCount) || 1);
  const t = String(rawAlign ?? "").trim();
  if (!t) return Array(n).fill("default");
  if (t.startsWith("(") && t.endsWith(")")) {
    const items = splitTopLevelArgs(t.slice(1, -1)).map((it) => normalizeAlignmentToken(unquoteString(it)));
    while (items.length < n) items.push("default");
    return items.slice(0, n);
  }
  const unq = unquoteString(t);
  if (unq.length > 1 && /^[lcr]+$/i.test(unq)) {
    const chars = unq.split("");
    return Array.from({ length: n }, (_, idx) =>
      normalizeAlignmentToken(chars[Math.min(idx, chars.length - 1)]),
    );
  }
  const single = normalizeAlignmentToken(unq);
  return Array(n).fill(single);
}

export function parseTableWidths(rawWidths, colCount) {
  const n = Math.max(1, Number(colCount) || 1);
  const t = String(rawWidths ?? "").trim();
  if (!t) return Array(n).fill("");
  const inner = t.startsWith("(") && t.endsWith(")") ? t.slice(1, -1).trim() : t;
  if (!inner) return Array(n).fill("");
  const parts = (inner.includes(",") ? splitTopLevelArgs(inner) : inner.split(/\s+/))
    .map((p) => unquoteString(p).trim())
    .filter(Boolean);
  const out = [];
  for (let i = 0; i < n; i += 1) {
    out.push(parts[i] === "1fr" ? "" : parts[i] || "");
  }
  return out;
}

export function gridSpansCrossHeader(grid, headerRows) {
  if (!Array.isArray(grid) || headerRows <= 0) return false;
  for (let r = 0; r < Math.min(headerRows, grid.length); r += 1) {
    const row = grid[r] || [];
    for (let c = 0; c < row.length; c += 1) {
      const cell = row[c];
      if (!cell || cell.coveredBy) continue;
      if (r + (cell.rowspan || 1) > headerRows) return true;
    }
  }
  return false;
}

export function inferSafeHeaderRows(headerRows, grid, maxHeader = 4) {
  if (!Array.isArray(grid) || grid.length === 0) return 0;
  let hr = Math.max(0, Math.min(Number(headerRows) || 0, grid.length));
  if (hr === 0) return 0;
  const cap = Math.min(maxHeader, grid.length);
  let changed = true;
  while (changed) {
    changed = false;
    for (let r = 0; r < hr; r += 1) {
      for (const cell of grid[r] || []) {
        if (!cell || cell.coveredBy) continue;
        const endR = r + (cell.rowspan || 1);
        if (endR > hr && endR <= cap) {
          hr = endR;
          changed = true;
        }
      }
    }
  }
  return hr;
}

export function hasTableStyleOverrides(tbl) {
  if (!tbl) return false;
  const stil = String(tbl.stil || "").trim().toLowerCase();
  return Boolean(
    (stil && stil !== "default") ||
      String(tbl.zebra || "").trim() ||
      String(tbl.kopf_farbe || "").trim() ||
      String(tbl.zebra_farbe || "").trim() ||
      String(tbl.dichte || "").trim() ||
      String(tbl.strichstaerke || "").trim() ||
      String(tbl.titel_pos || "").trim() ||
      typeof tbl.volle_breite === "boolean",
  );
}

function parseBild(argsText) {
  const { positional, named } = parseArgsMap(splitTopLevelArgs(argsText));
  if (positional.length === 0) return null;
  const rawCap = named.unterschrift || named.text;
  return {
    path: unquoteString(positional[0]),
    width: (named.breite || "60%").trim(),
    height: named.hoehe ? named.hoehe.trim() : "",
    align: unquoteString(named.ausrichtung || "mitte"),
    caption: rawCap ? unwrapBrackets(rawCap) : "",
    ausbruch: named.ausbruch ? unquoteString(named.ausbruch) : "",
    spalten: named.spalten ? unquoteString(named.spalten) : "",
    beschnitt: named.beschnitt ? named.beschnitt.trim() !== "false" : true,
  };
}

function parseBildreihe(argsText) {
  const args = splitTopLevelArgs(argsText);
  const items = [];
  for (const arg of args) {
    const t = arg.trim();
    if (t.startsWith("(") && t.endsWith(")")) {
      const inner = splitTopLevelArgs(t.slice(1, -1));
      if (inner.length >= 1) {
        items.push({
          path: unquoteString(inner[0]),
          caption: inner[1] ? unwrapBrackets(inner[1]) : "",
        });
      }
    } else if (t.startsWith('"')) {
      items.push({ path: unquoteString(t), caption: "" });
    }
  }
  return { items };
}

function parseUmflussHeader(argsText) {
  const { positional, named } = parseArgsMap(splitTopLevelArgs(argsText));
  if (positional.length === 0) return null;
  return {
    path: unquoteString(positional[0]),
    side: unquoteString(named.seite || "links"),
    width: (named.breite || "35%").trim(),
    caption: named.text ? unwrapBrackets(named.text) : "",
  };
}

/**
 * Parst CSV/TSV-Text (z. B. aus Excel/Calc-Zwischenablage) mit automatischer Trennzeichen-Erkennung.
 */
export function parseDelimitedText(raw) {
  const text = String(raw || "").replace(/\r\n/g, "\n").replace(/\r/g, "\n").trim();
  if (!text) return { delimiter: ";", rows: [] };

  const firstLine = text.split("\n")[0] || "";
  const counts = {
    "\t": (firstLine.match(/\t/g) || []).length,
    ";": (firstLine.match(/;/g) || []).length,
    ",": (firstLine.match(/,/g) || []).length,
  };
  let delimiter = "\t";
  if (counts["\t"] === 0) {
    delimiter = counts[";"] >= counts[","] && counts[";"] > 0 ? ";" : ",";
  }

  const rows = [];
  let row = [];
  let field = "";
  let inQuotes = false;

  for (let i = 0; i < text.length; i += 1) {
    const ch = text[i];
    if (inQuotes) {
      if (ch === '"' && text[i + 1] === '"') {
        field += '"';
        i += 1;
      } else if (ch === '"') {
        inQuotes = false;
      } else {
        field += ch;
      }
      continue;
    }
    if (ch === '"') {
      inQuotes = true;
    } else if (ch === delimiter) {
      row.push(field.trim());
      field = "";
    } else if (ch === "\n") {
      row.push(field.trim());
      rows.push(row);
      row = [];
      field = "";
    } else {
      field += ch;
    }
  }
  row.push(field.trim());
  if (row.some((c) => c !== "") || rows.length > 0) {
    rows.push(row);
  }

  const maxCols = Math.max(1, ...rows.map((r) => r.length));
  const normalized = rows.map((r) => {
    const copy = [...r];
    while (copy.length < maxCols) copy.push("");
    return copy;
  });

  return { delimiter, rows: normalized };
}

function makeEmptyCell(text = "") {
  return { text, colspan: 1, rowspan: 1, nested: null };
}

export function rowsToGrid(rows) {
  const safe = rows && rows.length > 0 ? rows : [["", ""]];
  const cols = Math.max(1, ...safe.map((r) => r.length));
  return {
    columns: cols,
    alignments: Array(cols).fill("default"),
    colWidths: Array(cols).fill(""),
    headerRows: 1,
    hasFooter: false,
    titel: "",
    stil: "",
    zebra: "",
    kopf_farbe: "",
    zebra_farbe: "",
    dichte: "",
    strichstaerke: "",
    titel_pos: "",
    volle_breite: null,
    grid: safe.map((r) => {
      const row = [];
      for (let c = 0; c < cols; c += 1) {
        row.push(makeEmptyCell(String(r[c] ?? "")));
      }
      return row;
    }),
  };
}

export function gridToPlainRows(grid) {
  return (grid || []).map((row) =>
    row.map((cell) => {
      if (!cell || cell.coveredBy) return "";
      if (cell.nested) return "[Untertabelle]";
      return String(cell.text || "");
    }),
  );
}

function parseTableItem(rawItem) {
  const trimmed = String(rawItem || "").trim();
  let colspan = 1;
  let rowspan = 1;
  let body = trimmed;

  const cellMatch = trimmed.match(/^table\.cell\s*\(/);
  if (cellMatch) {
    const openP = trimmed.indexOf("(");
    const closeP = findMatchingDelim(trimmed, openP, "(", ")");
    if (closeP !== -1) {
      const argMap = parseArgsMap(splitTopLevelArgs(trimmed.slice(openP + 1, closeP)));
      const cs = parseInt(argMap.named.colspan || "1", 10);
      const rs = parseInt(argMap.named.rowspan || "1", 10);
      if (Number.isFinite(cs) && cs > 1) colspan = cs;
      if (Number.isFinite(rs) && rs > 1) rowspan = rs;
      body = trimmed.slice(closeP + 1).trim();
    }
  }

  const inner = unwrapBrackets(body).trim();
  let nested = null;
  let text = "";

  const nestedMatch = inner.match(/^#(?:table|tabelle)\s*\(/);
  if (nestedMatch) {
    const openN = inner.indexOf("(");
    const closeN = findMatchingDelim(inner, openN, "(", ")");
    if (closeN !== -1 && inner.slice(closeN + 1).trim() === "") {
      nested = parseTable(inner.slice(openN + 1, closeN));
      text = "";
    } else {
      text = unescapeTypstCellText(inner);
    }
  } else {
    text = unescapeTypstCellText(inner);
  }

  return { text, colspan, rowspan, nested };
}

function expandTableItems(positional) {
  const items = [];
  let explicitHeaderItems = 0;
  for (const raw of positional) {
    const t = String(raw || "").trim();
    if (/^table\.header\s*\(/.test(t)) {
      const openH = t.indexOf("(");
      const closeH = findMatchingDelim(t, openH, "(", ")");
      if (closeH !== -1) {
        const headerArgs = splitTopLevelArgs(t.slice(openH + 1, closeH));
        for (const h of headerArgs) {
          items.push(parseTableItem(h));
          explicitHeaderItems += 1;
        }
        continue;
      }
    }
    items.push(parseTableItem(t));
  }
  return { items, explicitHeaderItems };
}

function parseTable(argsText) {
  const { positional, named } = parseArgsMap(splitTopLevelArgs(argsText));
  let columns = 0;
  if (named.columns) {
    const rawCols = named.columns.trim();
    if (rawCols.startsWith("(") && rawCols.endsWith(")")) {
      columns = splitTopLevelArgs(rawCols.slice(1, -1)).length;
    } else {
      columns = parseInt(rawCols, 10) || 0;
    }
  }
  const breitenRaw = named.breiten ? named.breiten.trim() : "";
  const breitenInner =
    breitenRaw.startsWith("(") && breitenRaw.endsWith(")")
      ? breitenRaw.slice(1, -1).trim()
      : breitenRaw;
  if ((!Number.isFinite(columns) || columns <= 0) && breitenInner) {
    columns = splitTopLevelArgs(breitenInner).length;
  }
  if (!Number.isFinite(columns) || columns <= 0) {
    columns = 2;
  }

  const { items, explicitHeaderItems } = expandTableItems(positional);
  const grid = [];

  const ensureRow = (r) => {
    while (grid.length <= r) {
      grid.push(Array(columns).fill(null));
    }
  };

  let curR = 0;
  let curC = 0;
  for (const item of items) {
    ensureRow(curR);
    while (curC < columns && grid[curR][curC] !== null) {
      curC += 1;
    }
    if (curC >= columns) {
      curR += 1;
      curC = 0;
      ensureRow(curR);
      while (curC < columns && grid[curR][curC] !== null) {
        curC += 1;
      }
    }

    const cs = Math.max(1, Math.min(item.colspan || 1, columns - curC));
    const rs = Math.max(1, item.rowspan || 1);

    grid[curR][curC] = {
      text: item.text || "",
      colspan: cs,
      rowspan: rs,
      nested: item.nested || null,
    };

    for (let dr = 0; dr < rs; dr += 1) {
      ensureRow(curR + dr);
      for (let dc = 0; dc < cs; dc += 1) {
        if (dr === 0 && dc === 0) continue;
        grid[curR + dr][curC + dc] = { coveredBy: { r: curR, c: curC } };
      }
    }

    curC += cs;
    if (curC >= columns) {
      curR += 1;
      curC = 0;
    }
  }

  if (grid.length === 0) {
    grid.push(Array.from({ length: columns }, () => makeEmptyCell("")));
  } else {
    for (let r = 0; r < grid.length; r += 1) {
      for (let c = 0; c < columns; c += 1) {
        if (grid[r][c] === null) grid[r][c] = makeEmptyCell("");
      }
    }
  }

  let stil = "";
  if (named.stil) {
    const rawStil = unquoteString(named.stil).trim().toLowerCase();
    if (rawStil && rawStil !== "default" && rawStil !== "auto") {
      stil = rawStil === "grid" ? "gitter" : rawStil;
    }
  }

  let zebra = "";
  if (named.zebra) {
    const rawZ = unquoteString(named.zebra).trim().toLowerCase();
    if (rawZ === "true" || rawZ === "rows") zebra = "rows";
    else if (rawZ === "cols") zebra = "cols";
    else if (rawZ === "none") zebra = "none";
  }

  let headerRows = 1;
  if (named.kopfzeilen !== undefined) {
    const parsedHr = parseInt(named.kopfzeilen.trim(), 10);
    if (Number.isFinite(parsedHr)) {
      headerRows = Math.max(0, Math.min(4, parsedHr));
    }
  } else if (explicitHeaderItems > 0) {
    headerRows = Math.max(1, Math.min(4, Math.round(explicitHeaderItems / columns)));
  }
  headerRows = Math.min(headerRows, grid.length);

  const hasFooter =
    named.fusszeile !== undefined
      ? named.fusszeile.trim() === "true"
      : named.fuss_hervorheben !== undefined
        ? named.fuss_hervorheben.trim() === "true"
        : false;

  const kopf_farbe = named.kopf_farbe && named.kopf_farbe.trim() !== "auto" ? unquoteString(named.kopf_farbe).trim() : "";
  const zebra_farbe = named.zebra_farbe && named.zebra_farbe.trim() !== "auto" ? unquoteString(named.zebra_farbe).trim() : "";
  const dichte = named.dichte && named.dichte.trim() !== "auto" ? unquoteString(named.dichte).trim().toLowerCase() : "";
  const strichstaerke = named.strichstaerke && named.strichstaerke.trim() !== "auto" ? unquoteString(named.strichstaerke).trim() : "";
  const titel_pos = named.titel_pos && named.titel_pos.trim() !== "auto" ? unquoteString(named.titel_pos).trim().toLowerCase() : "";
  let volle_breite = null;
  if (named.volle_breite !== undefined && named.volle_breite.trim() !== "auto") {
    const vb = named.volle_breite.trim().toLowerCase();
    if (vb === "true") volle_breite = true;
    else if (vb === "false") volle_breite = false;
  }

  const colWidths = parseTableWidths(breitenRaw, columns);
  const alignments = parseTableAlignments(named.ausrichtung || "", columns);
  const breiten = breitenInner;
  const ausrichtung = named.ausrichtung ? unquoteString(named.ausrichtung) : "";
  const titel = named.titel ? unescapeTypstCellText(unwrapBrackets(named.titel)) : "";

  return {
    columns,
    grid,
    rows: gridToPlainRows(grid),
    alignments,
    colWidths,
    headerRows,
    hasFooter,
    stil,
    zebra,
    kopf_farbe,
    zebra_farbe,
    dichte,
    strichstaerke,
    titel_pos,
    volle_breite,
    breiten,
    ausrichtung,
    titel,
  };
}

function parseCsvTabelle(argsText) {
  const { positional, named } = parseArgsMap(splitTopLevelArgs(argsText));
  if (positional.length === 0) return null;
  return {
    path: unquoteString(positional[0]),
    title: named.titel ? unwrapBrackets(named.titel) : "",
    delimiter: unquoteString(named.trenner || ";"),
    spalten: named.spalten ? unquoteString(named.spalten) : "",
  };
}

function parseRezept(argsText) {
  const { positional, named } = parseArgsMap(splitTopLevelArgs(argsText));
  if (positional.length === 0) return null;
  const rawServ = named.portionen || named.servings;
  const parsedServ = rawServ ? parseInt(rawServ.trim(), 10) : NaN;
  const parseOptBool = (raw) => {
    if (raw === undefined || raw === null) return null;
    const t = raw.trim();
    if (t === "true") return true;
    if (t === "false") return false;
    return null;
  };
  return {
    path: unquoteString(positional[0]),
    portionen: Number.isFinite(parsedServ) && parsedServ > 0 ? parsedServ : null,
    bild: named.bild && named.bild.trim() !== "none" ? unquoteString(named.bild) : "",
    titel: named.titel && named.titel.trim() !== "none" ? unquoteString(named.titel) : "",
    spalte: named.spalte ? named.spalte.trim() : "",
    layout: named.layout ? unquoteString(named.layout) : "",
    akzent: named.akzent ? unquoteString(named.akzent) : "",
    sw: parseOptBool(named.sw),
    bild_pos: named.bild_pos ? unquoteString(named.bild_pos) : "",
    zeiten: parseOptBool(named.zeiten),
    geschirr: parseOptBool(named.geschirr),
    tags: parseOptBool(named.tags),
    hervorhebung: parseOptBool(named.hervorhebung),
  };
}

/**
 * Findet alle Prosa-Typst-Blöcke (`#bild`, `#bildreihe`, `#umfluss`, `#table`, `#csv-tabelle`, `#rezept`).
 * Bei `#umfluss` werden Kopf und schließende `]` separat zurückgegeben, damit der Fließtext editierbar bleibt.
 */
export function scanProsaBlocks(text) {
  const blocks = [];
  const callRe = /#(bildreihe|csv-tabelle|umfluss|tabelle|rezept|bild|table)\(/g;
  let match;

  while ((match = callRe.exec(text)) !== null) {
    const rawKind = match[1];
    const kind = rawKind === "tabelle" ? "table" : rawKind;
    const start = match.index;
    const openParen = start + match[0].length - 1;
    const closeParen = findMatchingDelim(text, openParen, "(", ")");
    if (closeParen === -1) continue;

    // Nicht innerhalb eines eingezäunten Codeblocks parsen
    const prefix = text.slice(0, start);
    const fenceCount = (prefix.match(/^```/gm) || []).length;
    if (fenceCount % 2 === 1) continue;

    const argsText = text.slice(openParen + 1, closeParen);

    if (kind === "umfluss") {
      const data = parseUmflussHeader(argsText);
      if (!data) continue;
      let bodyOpen = closeParen + 1;
      while (bodyOpen < text.length && /[ \t]/.test(text[bodyOpen])) {
        bodyOpen += 1;
      }
      if (text[bodyOpen] !== "[") continue;
      const bodyClose = findMatchingDelim(text, bodyOpen, "[", "]");
      if (bodyClose === -1) continue;

      blocks.push({
        kind: "umfluss",
        from: start,
        to: bodyClose + 1,
        headerFrom: start,
        headerTo: bodyOpen + 1,
        bodyFrom: bodyOpen + 1,
        bodyTo: bodyClose,
        closeFrom: bodyClose,
        closeTo: bodyClose + 1,
        data,
      });
      // Nicht hinter `bodyClose` springen, sondern nur hinter den Kopf,
      // falls inside später Blöcke stehen — für verschachtelte Sicherheit hier bis bodyClose+1 OK.
      callRe.lastIndex = bodyClose + 1;
      continue;
    }

    let data = null;
    if (kind === "bild") data = parseBild(argsText);
    else if (kind === "bildreihe") data = parseBildreihe(argsText);
    else if (kind === "table") data = parseTable(argsText);
    else if (kind === "csv-tabelle") data = parseCsvTabelle(argsText);
    else if (kind === "rezept") data = parseRezept(argsText);

    if (!data) continue;

    blocks.push({
      kind,
      from: start,
      to: closeParen + 1,
      data,
    });
    callRe.lastIndex = closeParen + 1;
  }

  return blocks;
}

export function serializeBild({
  path,
  width = "60%",
  height = "",
  align = "mitte",
  caption = "",
  ausbruch = "",
  spalten = "",
  beschnitt = true,
}) {
  const parts = [quoteTypst(path)];
  if (!ausbruch) {
    parts.push(`breite: ${width || "60%"}`);
    parts.push(`ausrichtung: ${quoteTypst(align || "mitte")}`);
  } else {
    parts.push(`ausbruch: ${quoteTypst(ausbruch)}`);
  }
  if (height) {
    parts.push(`hoehe: ${height}`);
  }
  if (spalten === "alle") {
    parts.push(`spalten: "alle"`);
  }
  if (beschnitt === false) {
    parts.push("beschnitt: false");
  }
  const cap = String(caption ?? "").trim();
  if (cap) {
    parts.push(`text: [${escapeBracketText(cap)}]`);
  }
  return `#bild(${parts.join(", ")})`;
}

export function serializeBildreihe(items) {
  const valid = (items || []).filter((it) => it && it.path);
  if (valid.length === 0) return "";
  const lines = valid.map((it) => {
    const cap = escapeBracketText(String(it.caption ?? "").trim());
    return `  (${quoteTypst(it.path)}, [${cap}]),`;
  });
  return `#bildreihe(\n${lines.join("\n")}\n)`;
}

export function serializeUmflussHeader({ path, side = "links", width = "35%", caption = "" }) {
  const parts = [quoteTypst(path), `seite: ${quoteTypst(side === "rechts" ? "rechts" : "links")}`, `breite: ${width || "35%"}`];
  const cap = String(caption ?? "").trim();
  if (cap) {
    parts.push(`text: [${escapeBracketText(cap)}]`);
  }
  return `#umfluss(${parts.join(", ")})[`;
}

function serializeTableCell(cell, indent) {
  const inner = cell.nested
    ? `\n${indent}  ${serializeTable(cell.nested, `${indent}  `).replace(/\n/g, `\n${indent}  `)}\n${indent}`
    : escapeTypstCellText(String(cell.text ?? ""));
  const content = `[${inner}]`;
  const cs = Math.max(1, Number(cell.colspan) || 1);
  const rs = Math.max(1, Number(cell.rowspan) || 1);
  if (cs > 1 || rs > 1) {
    const opts = [];
    if (cs > 1) opts.push(`colspan: ${cs}`);
    if (rs > 1) opts.push(`rowspan: ${rs}`);
    return `table.cell(${opts.join(", ")})${content}`;
  }
  return content;
}

function serializeAlignments(alignments, fallbackStr, colCount) {
  if (Array.isArray(alignments) && alignments.length > 0) {
    const norm = Array.from({ length: colCount }, (_, i) => normalizeAlignmentToken(alignments[i]));
    if (norm.every((a) => a === "default")) return null;
    if (norm.every((a) => a === "left" || a === "center" || a === "right")) {
      const compact = norm.map((a) => a[0]).join("");
      return quoteTypst(compact);
    }
    const tuple = norm.map((a) => quoteTypst(a === "default" ? "left" : a)).join(", ");
    return colCount === 1 ? `(${tuple},)` : `(${tuple})`;
  }
  const fb = String(fallbackStr ?? "").trim();
  return fb ? quoteTypst(fb) : null;
}

function serializeWidths(colWidths, fallbackStr, colCount) {
  if (Array.isArray(colWidths) && colWidths.some((w) => String(w || "").trim() !== "")) {
    const items = Array.from({ length: colCount }, (_, i) => {
      const w = String(colWidths[i] || "").trim();
      return w || "1fr";
    });
    return items.length === 1 ? `(${items[0]},)` : `(${items.join(", ")})`;
  }
  const rawWidths = String(fallbackStr ?? "").trim();
  if (rawWidths !== "") {
    const items = (rawWidths.includes(",") ? rawWidths.split(",") : rawWidths.split(/\s+/))
      .map((s) => s.trim())
      .filter(Boolean);
    if (items.length === 1) return `(${items[0]},)`;
    if (items.length > 1) return `(${items.join(", ")})`;
  }
  return null;
}

/**
 * Serialisiert eine Tabelle einheitlich als Prosa-Typst `#tabelle(...)` (Spec 027).
 * Stil-Parameter werden nur bei explizitem Override geschrieben, sodass sonst der Projekt-Standard greift.
 */
export function serializeTable(tbl, indent = "") {
  const {
    columns,
    rows,
    grid,
    alignments,
    colWidths,
    headerRows,
    hasFooter,
    stil,
    zebra,
    kopf_farbe,
    zebra_farbe,
    dichte,
    strichstaerke,
    titel_pos,
    volle_breite,
    breiten,
    ausrichtung,
    titel,
  } = tbl || {};

  const colCount = Math.max(
    1,
    Number(columns) || (grid?.[0]?.length) || (rows?.[0]?.length) || 2,
  );
  const macro = "#tabelle(";
  const headerOpts = [`  columns: ${colCount},`];

  if (Number.isFinite(Number(headerRows)) && Number(headerRows) !== 1) {
    headerOpts.push(`  kopfzeilen: ${Math.max(0, Math.min(4, Number(headerRows)))},`);
  }
  if (Boolean(hasFooter)) {
    headerOpts.push("  fusszeile: true,");
  }

  const widthsExpr = serializeWidths(colWidths, breiten, colCount);
  if (widthsExpr) {
    headerOpts.push(`  breiten: ${widthsExpr},`);
  }
  const alignExpr = serializeAlignments(alignments, ausrichtung, colCount);
  if (alignExpr) {
    headerOpts.push(`  ausrichtung: ${alignExpr},`);
  }

  const cleanStil = String(stil || "").trim().toLowerCase();
  if (cleanStil && cleanStil !== "default" && cleanStil !== "auto") {
    headerOpts.push(`  stil: ${quoteTypst(cleanStil === "grid" ? "gitter" : cleanStil)},`);
  }
  if (zebra === true) {
    headerOpts.push(`  zebra: "rows",`);
  } else {
    const cleanZebra = String(zebra || "").trim().toLowerCase();
    if (cleanZebra && cleanZebra !== "auto") {
      headerOpts.push(`  zebra: ${quoteTypst(cleanZebra)},`);
    }
  }
  const cleanKopf = String(kopf_farbe || "").trim();
  if (cleanKopf && cleanKopf !== "auto") {
    headerOpts.push(`  kopf_farbe: ${quoteTypst(cleanKopf)},`);
  }
  const cleanZebraBg = String(zebra_farbe || "").trim();
  if (cleanZebraBg && cleanZebraBg !== "auto") {
    headerOpts.push(`  zebra_farbe: ${quoteTypst(cleanZebraBg)},`);
  }
  const cleanDichte = String(dichte || "").trim().toLowerCase();
  if (cleanDichte && cleanDichte !== "auto") {
    headerOpts.push(`  dichte: ${quoteTypst(cleanDichte)},`);
  }
  const cleanSw = String(strichstaerke || "").trim();
  if (cleanSw && cleanSw !== "auto") {
    headerOpts.push(`  strichstaerke: ${quoteTypst(cleanSw)},`);
  }
  const cleanTitelPos = String(titel_pos || "").trim().toLowerCase();
  if (cleanTitelPos && cleanTitelPos !== "auto") {
    headerOpts.push(`  titel_pos: ${quoteTypst(cleanTitelPos)},`);
  }
  if (typeof volle_breite === "boolean") {
    headerOpts.push(`  volle_breite: ${volle_breite ? "true" : "false"},`);
  }

  const cleanTitel = String(titel ?? "").trim();
  if (cleanTitel !== "") {
    headerOpts.push(`  titel: [${escapeTypstCellText(cleanTitel)}],`);
  }

  if (grid && Array.isArray(grid) && grid.length > 0) {
    const lines = [macro, ...headerOpts];
    for (let r = 0; r < grid.length; r += 1) {
      const rowParts = [];
      for (let c = 0; c < colCount; c += 1) {
        const cell = grid[r]?.[c];
        if (!cell) {
          rowParts.push("[]");
          continue;
        }
        if (cell.coveredBy) continue;
        rowParts.push(serializeTableCell(cell, `${indent}  `));
      }
      if (rowParts.length > 0) {
        lines.push(`  ${rowParts.join(", ")},`);
      }
    }
    lines.push(")");
    return lines.join("\n");
  }

  const safeRows = rows && rows.length > 0 ? rows : [Array(colCount).fill("")];
  const lines = [macro, ...headerOpts];
  for (const row of safeRows) {
    const padded = [];
    for (let i = 0; i < colCount; i += 1) {
      padded.push(`[${escapeTypstCellText(String(row[i] ?? ""))}]`);
    }
    lines.push(`  ${padded.join(", ")},`);
  }
  lines.push(")");
  return lines.join("\n");
}

export function serializeCsvTabelle({ path, title = "", delimiter = ";", spalten = "" }) {
  const parts = [quoteTypst(path)];
  const t = String(title ?? "").trim();
  if (t) {
    parts.push(`titel: [${escapeBracketText(t)}]`);
  }
  parts.push(`trenner: ${quoteTypst(delimiter || ";")}`);
  if (spalten === "alle") {
    parts.push(`spalten: "alle"`);
  }
  return `#csv-tabelle(${parts.join(", ")})`;
}

export function serializeRezept({
  path,
  portionen = null,
  bild = "",
  titel = "",
  spalte = "",
  layout = "",
  akzent = "",
  sw = null,
  bild_pos = "",
  zeiten = null,
  geschirr = null,
  tags = null,
  hervorhebung = null,
}) {
  const parts = [quoteTypst(path)];
  if (Number.isFinite(portionen) && portionen > 0) {
    parts.push(`portionen: ${Math.round(portionen)}`);
  }
  const b = String(bild ?? "").trim();
  if (b) parts.push(`bild: ${quoteTypst(b)}`);
  const t = String(titel ?? "").trim();
  if (t) parts.push(`titel: ${quoteTypst(t)}`);
  const sp = String(spalte ?? "").trim();
  if (sp) parts.push(`spalte: ${sp}`);
  const ly = String(layout ?? "").trim();
  if (ly && ly !== "auto") parts.push(`layout: ${quoteTypst(ly)}`);
  const ak = String(akzent ?? "").trim();
  if (/^#(?:[0-9a-fA-F]{3}|[0-9a-fA-F]{6})$/.test(ak)) parts.push(`akzent: ${quoteTypst(ak)}`);
  if (typeof sw === "boolean") parts.push(`sw: ${sw ? "true" : "false"}`);
  const bp = String(bild_pos ?? "").trim();
  if (bp && bp !== "auto") parts.push(`bild_pos: ${quoteTypst(bp)}`);
  if (typeof zeiten === "boolean") parts.push(`zeiten: ${zeiten ? "true" : "false"}`);
  if (typeof geschirr === "boolean") parts.push(`geschirr: ${geschirr ? "true" : "false"}`);
  if (typeof tags === "boolean") parts.push(`tags: ${tags ? "true" : "false"}`);
  if (typeof hervorhebung === "boolean") parts.push(`hervorhebung: ${hervorhebung ? "true" : "false"}`);
  return `#rezept(${parts.join(", ")})`;
}

export function bildToUmfluss(data, body = "Hier steht der Fließtext, der das Bild umfließt.") {
  const header = serializeUmflussHeader({
    path: data.path,
    side: data.align === "rechts" ? "rechts" : "links",
    width: "35%",
    caption: data.caption || "",
  });
  return `${header}\n${body}\n]`;
}

export function umflussToBild(data, bodyText = "") {
  const img = serializeBild({
    path: data.path,
    width: "60%",
    align: data.side === "rechts" ? "rechts" : "links",
    caption: data.caption || "",
  });
  const body = String(bodyText || "").trim();
  return body ? `${img}\n\n${body}` : img;
}
