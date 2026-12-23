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
  return {
    path: unquoteString(positional[0]),
    width: (named.breite || "60%").trim(),
    align: unquoteString(named.ausrichtung || "mitte"),
    caption: named.text ? unwrapBrackets(named.text) : "",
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

function parseTable(argsText) {
  const { positional, named } = parseArgsMap(splitTopLevelArgs(argsText));
  let columns = parseInt(named.columns || "0", 10);
  if (!Number.isFinite(columns) || columns <= 0) {
    columns = 2;
  }

  const cells = positional.map((item) => unwrapBrackets(item).trim());
  const rows = [];
  for (let i = 0; i < cells.length; i += columns) {
    const row = cells.slice(i, i + columns);
    while (row.length < columns) row.push("");
    rows.push(row);
  }
  if (rows.length === 0) {
    rows.push(Array(columns).fill(""));
  }
  return { columns, rows };
}

function parseCsvTabelle(argsText) {
  const { positional, named } = parseArgsMap(splitTopLevelArgs(argsText));
  if (positional.length === 0) return null;
  return {
    path: unquoteString(positional[0]),
    title: named.titel ? unwrapBrackets(named.titel) : "",
    delimiter: unquoteString(named.trenner || ";"),
  };
}

/**
 * Findet alle Prosa-Typst-Blöcke (`#bild`, `#bildreihe`, `#umfluss`, `#table`, `#csv-tabelle`).
 * Bei `#umfluss` werden Kopf und schließende `]` separat zurückgegeben, damit der Fließtext editierbar bleibt.
 */
export function scanProsaBlocks(text) {
  const blocks = [];
  const callRe = /#(bildreihe|csv-tabelle|umfluss|bild|table)\(/g;
  let match;

  while ((match = callRe.exec(text)) !== null) {
    const kind = match[1];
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

export function serializeBild({ path, width = "60%", align = "mitte", caption = "" }) {
  const parts = [quoteTypst(path), `breite: ${width || "60%"}`, `ausrichtung: ${quoteTypst(align || "mitte")}`];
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

export function serializeTable({ columns, rows }) {
  const safeRows = rows && rows.length > 0 ? rows : [Array(Math.max(1, columns || 2)).fill("")];
  const colCount = Math.max(
    1,
    columns || Math.max(...safeRows.map((r) => r.length)),
  );
  const lines = ["#table(", `  columns: ${colCount},`];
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

export function serializeCsvTabelle({ path, title = "", delimiter = ";" }) {
  const parts = [quoteTypst(path)];
  const t = String(title ?? "").trim();
  if (t) {
    parts.push(`titel: [${escapeBracketText(t)}]`);
  }
  parts.push(`trenner: ${quoteTypst(delimiter || ";")}`);
  return `#csv-tabelle(${parts.join(", ")})`;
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
