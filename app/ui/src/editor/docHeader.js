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
  const pairRe = /([A-Za-z0-9_-]+)=("([^"]*)"|'([^']*)'|(\S+))/g;
  let m;
  while ((m = pairRe.exec(rest)) !== null) {
    out[m[1]] = m[3] ?? m[4] ?? m[5] ?? "";
  }
  return out;
}

export function formatDocHeader(obj) {
  const parts = [];
  for (const [key, val] of Object.entries(obj || {})) {
    const clean = String(val ?? "").trim().replace(/"/g, '\\"');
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
