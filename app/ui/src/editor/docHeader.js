function unescapeHeaderValue(raw) {
  return String(raw ?? "").replace(/\\([nrt\\"'])/g, (_, ch) => {
    if (ch === "n") return "\n";
    if (ch === "r") return "";
    if (ch === "t") return "\t";
    return ch;
  });
}

function escapeHeaderValue(raw) {
  return String(raw ?? "")
    .trim()
    .replace(/\\/g, "\\\\")
    .replace(/"/g, '\\"')
    .replace(/\r/g, "")
    .replace(/\n/g, "\\n")
    .replace(/\t/g, "\\t");
}

/**
 * Parst und formatiert den optionalen `// @sm ...`-Kopfkommentar in Zeile 1 einzelner `.typ`-Dateien.
 */
export function parseDocHeader(text) {
  const clean = String(text || "").replace(/^\uFEFF/, "");
  const firstLine = clean.split(/\r?\n/, 1)[0] || "";
  const match = firstLine.match(/^\s*\/\/\s*@sm(?:\s+(.*))?$/);
  if (!match) return null;

  const rest = (match[1] || "").trim();
  const out = {};
  const pairRe = /([A-Za-z0-9_-]+)=("(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*'|(\S+))/g;
  let m;
  while ((m = pairRe.exec(rest)) !== null) {
    const raw = m[2];
    if (raw.startsWith('"') && raw.endsWith('"')) {
      out[m[1]] = unescapeHeaderValue(raw.slice(1, -1));
    } else if (raw.startsWith("'") && raw.endsWith("'")) {
      out[m[1]] = unescapeHeaderValue(raw.slice(1, -1));
    } else {
      out[m[1]] = m[3] ?? "";
    }
  }
  return out;
}

export function formatDocHeader(obj) {
  const parts = [];
  for (const [key, val] of Object.entries(obj || {})) {
    const clean = escapeHeaderValue(val);
    if (clean) parts.push(`${key}="${clean}"`);
  }
  return parts.length > 0 ? `// @sm ${parts.join(" ")}` : "// @sm";
}

export function upsertDocHeader(text, obj) {
  const clean = String(text || "").replace(/^\uFEFF/, "");
  const eol = clean.includes("\r\n") ? "\r\n" : "\n";
  const line = formatDocHeader(obj);
  if (parseDocHeader(clean) !== null) {
    const nl = clean.indexOf("\n");
    return nl === -1 ? line : `${line}${eol}${clean.slice(nl + 1)}`;
  }
  return clean ? `${line}${eol}${clean}` : `${line}${eol}`;
}
