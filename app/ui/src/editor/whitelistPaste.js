import { EditorView } from "@codemirror/view";

const BLOCKED_TAGS = new Set([
  "STYLE",
  "SCRIPT",
  "META",
  "LINK",
  "XML",
  "TITLE",
  "HEAD",
  "NOSCRIPT",
  "OBJECT",
  "EMBED",
  "IFRAME",
]);

function normalizeText(text) {
  return text.replace(/\u00a0/g, " ").replace(/[ \t\r\n]+/g, " ");
}

function escapeInline(text) {
  return text
    .replace(/\\/g, "\\\\")
    .replace(/</g, "\\<")
    .replace(/>/g, "\\>")
    .replace(/@/g, "\\@");
}

function cleanTypstCell(text) {
  return text.replace(/\s+/g, " ").trim().replace(/\]/g, "\\]");
}

function convertInlineChildren(nodes) {
  let out = "";
  for (const node of nodes) {
    out += convertInlineNode(node);
  }
  return out;
}

function convertInlineNode(node) {
  if (node.nodeType === 3) {
    return escapeInline(normalizeText(node.nodeValue || ""));
  }
  if (node.nodeType !== 1) {
    return "";
  }

  const tag = node.tagName.toUpperCase();
  if (BLOCKED_TAGS.has(tag)) return "";
  if (tag === "BR") return "\n";

  const inner = convertInlineChildren(node.childNodes || []);
  const trimmed = inner.trim();

  if (tag === "B" || tag === "STRONG") {
    return trimmed ? wrapPreservingEdgeSpace(inner, "*", "*") : "";
  }
  if (tag === "I" || tag === "EM") {
    return trimmed ? wrapPreservingEdgeSpace(inner, "_", "_") : "";
  }
  if (tag === "U") {
    return trimmed ? wrapPreservingEdgeSpace(inner, "#underline[", "]") : "";
  }

  return inner;
}

function wrapPreservingEdgeSpace(text, open, close) {
  const lead = text.match(/^\s*/)[0];
  const trail = text.match(/\s*$/)[0];
  const core = text.trim();
  if (!core) return text;
  return `${lead}${open}${core}${close}${trail}`;
}

function convertList(listNode, ordered, depth) {
  const lines = [];
  const indent = "  ".repeat(depth);
  const marker = ordered ? "+" : "-";

  for (const child of listNode.childNodes || []) {
    if (child.nodeType !== 1 || child.tagName.toUpperCase() !== "LI") continue;

    const inlineParts = [];
    const nestedLists = [];

    for (const sub of child.childNodes || []) {
      if (
        sub.nodeType === 1 &&
        (sub.tagName.toUpperCase() === "UL" || sub.tagName.toUpperCase() === "OL")
      ) {
        nestedLists.push(sub);
      } else {
        inlineParts.push(sub);
      }
    }

    const text = convertInlineChildren(inlineParts).replace(/\s*\n\s*/g, " ").trim();
    if (text) {
      lines.push(`${indent}${marker} ${text}`);
    }

    for (const nested of nestedLists) {
      const nestedText = convertList(nested, nested.tagName.toUpperCase() === "OL", depth + 1);
      if (nestedText) lines.push(nestedText);
    }
  }

  return lines.join("\n");
}

function collectTableRows(tableNode) {
  const rows = [];
  const walk = (node) => {
    for (const child of node.childNodes || []) {
      if (child.nodeType !== 1) continue;
      const tag = child.tagName.toUpperCase();
      if (tag === "TR") {
        const cells = [];
        for (const cell of child.childNodes || []) {
          if (cell.nodeType !== 1) continue;
          const ct = cell.tagName.toUpperCase();
          if (ct === "TD" || ct === "TH") {
            const raw = convertInlineChildren(cell.childNodes || []);
            const content = cleanTypstCell(raw);
            cells.push({
              isHeader: ct === "TH",
              text: content,
              typst: ct === "TH" && content ? `*${content.replace(/^\*|\*$/g, "")}*` : content,
            });
          }
        }
        if (cells.length > 0) rows.push(cells);
      } else if (tag === "THEAD" || tag === "TBODY" || tag === "TFOOT") {
        walk(child);
      }
    }
  };
  walk(tableNode);
  return rows;
}

function convertTable(tableNode) {
  const rows = collectTableRows(tableNode);
  if (rows.length === 0) return "";

  const colCount = Math.max(...rows.map((r) => r.length));
  const lines = [`#table(`, `  columns: ${colCount},`];
  for (const row of rows) {
    const padded = row.map((c) => c.typst);
    while (padded.length < colCount) padded.push("");
    lines.push(`  ${padded.map((c) => `[${c}]`).join(", ")},`);
  }
  lines.push(`)`);
  return lines.join("\n");
}

function convertBlocks(nodes) {
  const blocks = [];
  let inlineBuffer = "";

  const flushInline = () => {
    const cleaned = inlineBuffer
      .split("\n")
      .map((l) => l.trim())
      .join("\n")
      .trim();
    if (cleaned) blocks.push(cleaned);
    inlineBuffer = "";
  };

  for (const node of nodes) {
    if (node.nodeType === 3) {
      inlineBuffer += convertInlineNode(node);
      continue;
    }
    if (node.nodeType !== 1) continue;

    const tag = node.tagName.toUpperCase();
    if (BLOCKED_TAGS.has(tag)) continue;

    if (/^H[1-6]$/.test(tag)) {
      flushInline();
      const level = Number(tag[1]);
      const heading = convertInlineChildren(node.childNodes || []).replace(/\s+/g, " ").trim();
      if (heading) {
        blocks.push(`${"=".repeat(level)} ${heading}`);
      }
      continue;
    }

    if (tag === "UL" || tag === "OL") {
      flushInline();
      const list = convertList(node, tag === "OL", 0);
      if (list) blocks.push(list);
      continue;
    }

    if (tag === "TABLE") {
      flushInline();
      const tbl = convertTable(node);
      if (tbl) blocks.push(tbl);
      continue;
    }

    if (tag === "P" || tag === "DIV" || tag === "BLOCKQUOTE" || tag === "SECTION" || tag === "ARTICLE") {
      flushInline();
      const innerHasBlock = Array.from(node.childNodes || []).some(
        (c) =>
          c.nodeType === 1 &&
          /^(H[1-6]|UL|OL|TABLE|P|DIV|BLOCKQUOTE|SECTION|ARTICLE)$/.test(c.tagName.toUpperCase()),
      );
      if (innerHasBlock) {
        const nested = convertBlocks(node.childNodes || []);
        if (nested) blocks.push(nested);
      } else {
        const para = convertInlineChildren(node.childNodes || [])
          .split("\n")
          .map((l) => l.trim())
          .join("\n")
          .trim();
        if (para) blocks.push(para);
      }
      continue;
    }

    inlineBuffer += convertInlineNode(node);
  }

  flushInline();
  return blocks.join("\n\n");
}

/**
 * Konvertiert einen HTML-DOM-Knoten (z. B. `document.body`) nach der Whitelist in Prosa-Typst.
 */
export function domToProsaTypst(rootNode) {
  if (!rootNode) return "";
  return convertBlocks(rootNode.childNodes || []).replace(/\n{3,}/g, "\n\n").trim();
}

/**
 * Prüft einen DOM-Knoten auf eine große Tabelle (Standard: > 8 Zeilen) für optionales CSV-Auslagern.
 */
export function extractLargeTableFromDom(rootNode, minRows = 9) {
  if (!rootNode) return null;

  let bestTable = null;
  const findTables = (node) => {
    for (const child of node.childNodes || []) {
      if (child.nodeType !== 1) continue;
      if (child.tagName.toUpperCase() === "TABLE") {
        const rows = collectTableRows(child);
        if (rows.length >= minRows && (!bestTable || rows.length > bestTable.rows.length)) {
          const colCount = Math.max(...rows.map((r) => r.length));
          bestTable = {
            colCount,
            rows: rows.map((r) => {
              const plain = r.map((c) => c.text.replace(/^\*|\*$/g, ""));
              while (plain.length < colCount) plain.push("");
              return plain;
            }),
          };
        }
      } else {
        findTables(child);
      }
    }
  };
  findTables(rootNode);
  return bestTable;
}

/**
 * Prüft HTML-Text auf eine große Tabelle (> 8 Zeilen).
 */
export function extractLargeHtmlTable(html, minRows = 9, parser = null) {
  if (!html || typeof html !== "string") return null;
  const domParser = parser || (typeof DOMParser !== "undefined" ? new DOMParser() : null);
  if (!domParser) return null;
  const doc = domParser.parseFromString(html, "text/html");
  return extractLargeTableFromDom(doc.body, minRows);
}

/**
 * Konvertiert HTML aus der Zwischenablage in sauberes Prosa-Typst.
 */
export function htmlToProsaTypst(html, parser = null) {
  if (!html || typeof html !== "string") return "";
  const domParser = parser || (typeof DOMParser !== "undefined" ? new DOMParser() : null);
  if (!domParser) return "";
  const doc = domParser.parseFromString(html, "text/html");
  return domToProsaTypst(doc.body);
}

/**
 * CodeMirror-6-Erweiterung für Whitelist-Paste (`Strg+V`).
 * Bei großen HTML-Tabellen (> 8 Zeilen) kann `onLargeTablePaste` eine dezente Rückfrage einblenden.
 */
export function createWhitelistPasteExtension({ onLargeTablePaste } = {}) {
  return EditorView.domEventHandlers({
    paste(event, view) {
      const clipboard = event.clipboardData;
      if (!clipboard) return false;

      const html = clipboard.getData("text/html");
      const plain = clipboard.getData("text/plain");
      if (!html) return false;

      const converted = htmlToProsaTypst(html);
      const textToInsert = converted || plain;
      if (!textToInsert) return false;

      event.preventDefault();

      if (onLargeTablePaste) {
        const largeTable = extractLargeHtmlTable(html, 9);
        if (largeTable) {
          onLargeTablePaste({
            rows: largeTable.rows,
            colCount: largeTable.colCount,
            inlineTypst: textToInsert,
            view,
          });
          return true;
        }
      }

      view.dispatch(view.state.replaceSelection(textToInsert));
      return true;
    },
  });
}

/**
 * Liest reinen Klartext aus der Zwischenablage und fügt ihn unformatiert ein (`Strg+Umschalt+V`).
 */
export async function pastePlainText(view) {
  try {
    const text = await navigator.clipboard.readText();
    if (text) {
      view.dispatch(view.state.replaceSelection(text));
    }
    return true;
  } catch {
    return false;
  }
}
