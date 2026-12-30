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
  let text = inner;

  const nestedMatch = inner.match(/^#(?:table|tabelle)\s*\(/);
  if (nestedMatch) {
    const openN = inner.indexOf("(");
    const closeN = findMatchingDelim(inner, openN, "(", ")");
    if (closeN !== -1 && inner.slice(closeN + 1).trim() === "") {
      nested = parseTable(inner.slice(openN + 1, closeN));
      text = "";
    }
  }

  return { text, colspan, rowspan, nested };
}

function expandTableItems(positional) {
  const items = [];
  for (const raw of positional) {
    const t = String(raw || "").trim();
    if (/^table\.header\s*\(/.test(t)) {
      const openH = t.indexOf("(");
      const closeH = findMatchingDelim(t, openH, "(", ")");
      if (closeH !== -1) {
        const headerArgs = splitTopLevelArgs(t.slice(openH + 1, closeH));
        for (const h of headerArgs) {
          items.push(parseTableItem(h));
        }
        continue;
      }
    }
    items.push(parseTableItem(t));
  }
  return items;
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

  const items = expandTableItems(positional);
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

  const stil = named.stil ? unquoteString(named.stil) : "default";
  const zebra = named.zebra ? named.zebra.trim() === "true" : false;
  const breiten = breitenInner;
  const ausrichtung = named.ausrichtung ? unquoteString(named.ausrichtung) : "";
  const titel = named.titel ? unwrapBrackets(named.titel) : "";

  return {
    columns,
    grid,
    rows: gridToPlainRows(grid),
    stil,
    zebra,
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
    sw: named.sw ? named.sw.trim() === "true" : false,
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
    : escapeBracketText(String(cell.text ?? "").trim());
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

export function serializeTable(tbl, indent = "") {
  const { columns, rows, grid, stil, zebra, breiten, ausrichtung, titel } = tbl || {};
  const hasEnhanced =
    (stil && stil !== "default") ||
    Boolean(zebra) ||
    (breiten && String(breiten).trim() !== "") ||
    (ausrichtung && String(ausrichtung).trim() !== "") ||
    (titel && String(titel).trim() !== "");
  const macro = hasEnhanced ? "#tabelle(" : "#table(";
  const headerOpts = [`  columns: ${Math.max(1, columns || (grid?.[0]?.length) || 2)},`];
  if (hasEnhanced) {
    if (stil && stil !== "default") headerOpts.push(`  stil: ${quoteTypst(stil)},`);
    if (zebra) headerOpts.push("  zebra: true,");
    const rawWidths = String(breiten ?? "").trim();
    if (rawWidths !== "") {
      const items = (rawWidths.includes(",") ? rawWidths.split(",") : rawWidths.split(/\s+/))
        .map((s) => s.trim())
        .filter(Boolean);
      if (items.length === 1) {
        headerOpts.push(`  breiten: (${items[0]},),`);
      } else if (items.length > 1) {
        headerOpts.push(`  breiten: (${items.join(", ")}),`);
      }
    }
    if (ausrichtung && String(ausrichtung).trim() !== "") headerOpts.push(`  ausrichtung: ${quoteTypst(String(ausrichtung).trim())},`);
    const cleanTitel = String(titel ?? "").trim();
    if (cleanTitel !== "") headerOpts.push(`  titel: [${escapeBracketText(cleanTitel)}],`);
  }

  if (grid && Array.isArray(grid) && grid.length > 0) {
    const colCount = Math.max(1, columns || grid[0].length || 1);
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

  const safeRows = rows && rows.length > 0 ? rows : [Array(Math.max(1, columns || 2)).fill("")];
  const colCount = Math.max(
    1,
    columns || Math.max(...safeRows.map((r) => r.length)),
  );
  const lines = [macro, ...headerOpts];
  for (const row of safeRows) {
    const padded = [];
    for (let i = 0; i < colCount; i += 1) {
      padded.push(`[${escapeBracketText(String(row[i] ?? "").trim())}]`);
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
  sw = false,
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
  if (ly && ly !== "randspalte-links") parts.push(`layout: ${quoteTypst(ly)}`);
  const ak = String(akzent ?? "").trim();
  if (/^#[0-9a-fA-F]{6}$/.test(ak)) parts.push(`akzent: ${quoteTypst(ak)}`);
  if (sw) parts.push("sw: true");
  const bp = String(bild_pos ?? "").trim();
  if (bp && bp !== "oben") parts.push(`bild_pos: ${quoteTypst(bp)}`);
  if (typeof zeiten === "boolean" && !zeiten) parts.push("zeiten: false");
  if (typeof geschirr === "boolean" && !geschirr) parts.push("geschirr: false");
  if (typeof tags === "boolean" && !tags) parts.push("tags: false");
  if (typeof hervorhebung === "boolean" && !hervorhebung) parts.push("hervorhebung: false");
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
