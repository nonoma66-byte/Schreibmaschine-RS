/**
 * Schlanker, XSS-sicherer Offline-Markdown-Renderer für das Handbuch (F1)
 * und die Lizenz-/Info-Ansicht im „Über Schreibmaschine RS“-Dialog.
 */

function escapeHtml(raw) {
  return String(raw ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

function renderInline(escaped) {
  // Inline-Code zuerst schützen, damit darin kein * / _ / URL ersetzt wird
  const codeTokens = [];
  let s = escaped.replace(/`([^`\n]+)`/g, (_, code) => {
    const idx = codeTokens.length;
    codeTokens.push(`<code>${code}</code>`);
    return `\u0000CODE${idx}\u0000`;
  });

  // Fett & Kursiv (wortgrenzensicher für snake_case)
  s = s.replace(/\*\*([^*]+?)\*\*/g, "<strong>$1</strong>");
  s = s.replace(/(^|[\s(„»«"'>\[])\*([^*\s][^*]*?)\*(?=[\s).,;:!?"""'\]<]|$)/g, "$1<em>$2</em>");
  s = s.replace(/(^|[\s(„»«"'>\[])_([^_\s][^_]*?)_(?=[\s).,;:!?"""'\]<]|$)/g, "$1<em>$2</em>");

  // Reine URL-Hervorhebung (offline, ohne erzwungenes Navigieren)
  s = s.replace(/(https?:\/\/[^\s<)]+)/g, '<span class="md-url">$1</span>');

  // Inline-Code zurücksetzen
  s = s.replace(/\u0000CODE(\d+)\u0000/g, (_, idx) => codeTokens[Number(idx)] || "");
  return s;
}

function splitTableRow(line) {
  const trimmed = line.trim().replace(/^\|/, "").replace(/\|$/, "");
  return trimmed.split("|").map((c) => c.trim());
}

function isTableSeparator(line) {
  const trimmed = line.trim();
  if (!trimmed.includes("|")) return false;
  const cells = splitTableRow(trimmed);
  return cells.length > 0 && cells.every((c) => /^:?-{2,}:?$/.test(c));
}

function isHorizontalRule(line) {
  return /^(?:-{3,}|={4,}|\*{3,}|_{3,})\s*$/.test(line.trim());
}

export function renderMarkdown(md) {
  const src = String(md ?? "").replace(/\r\n/g, "\n").replace(/\r/g, "\n");
  if (!src.trim()) return "";

  const lines = src.split("\n");
  const out = [];
  let i = 0;

  while (i < lines.length) {
    const line = lines[i];
    const trimmed = line.trim();

    if (!trimmed) {
      i += 1;
      continue;
    }

    // Eingezäunte Codeblöcke ```...```
    if (trimmed.startsWith("```")) {
      const codeLines = [];
      i += 1;
      while (i < lines.length && !lines[i].trim().startsWith("```")) {
        codeLines.push(escapeHtml(lines[i]));
        i += 1;
      }
      if (i < lines.length) i += 1;
      out.push(`<pre><code>${codeLines.join("\n")}</code></pre>`);
      continue;
    }

    // ATX-Überschriften (# .. ####)
    const atx = trimmed.match(/^(#{1,4})\s+(.+?)\s*#*$/);
    if (atx) {
      const level = atx[1].length;
      out.push(`<h${level}>${renderInline(escapeHtml(atx[2]))}</h${level}>`);
      i += 1;
      continue;
    }

    // Setext-Überschriften (Titelzeile gefolgt von === oder ---)
    if (
      i + 1 < lines.length &&
      !trimmed.startsWith("-") &&
      !trimmed.startsWith("*") &&
      !trimmed.startsWith(">") &&
      /^(={3,}|-{3,})\s*$/.test(lines[i + 1].trim())
    ) {
      const level = lines[i + 1].trim().startsWith("=") ? 1 : 2;
      out.push(`<h${level}>${renderInline(escapeHtml(trimmed))}</h${level}>`);
      i += 2;
      continue;
    }

    // Trennlinie
    if (isHorizontalRule(trimmed)) {
      out.push("<hr />");
      i += 1;
      continue;
    }

    // Pipe-Tabelle
    if (
      trimmed.includes("|") &&
      i + 1 < lines.length &&
      isTableSeparator(lines[i + 1])
    ) {
      const headCells = splitTableRow(line);
      i += 2;
      const bodyRows = [];
      while (i < lines.length && lines[i].trim().includes("|") && lines[i].trim() !== "") {
        bodyRows.push(splitTableRow(lines[i]));
        i += 1;
      }
      const thead = `<thead><tr>${headCells.map((c) => `<th>${renderInline(escapeHtml(c))}</th>`).join("")}</tr></thead>`;
      const tbody = bodyRows.length
        ? `<tbody>${bodyRows.map((r) => `<tr>${r.map((c) => `<td>${renderInline(escapeHtml(c))}</td>`).join("")}</tr>`).join("")}</tbody>`
        : "";
      out.push(`<table>${thead}${tbody}</table>`);
      continue;
    }

    // Zitatblock (> ...)
    if (trimmed.startsWith(">")) {
      const quoteLines = [];
      while (i < lines.length && lines[i].trim().startsWith(">")) {
        quoteLines.push(lines[i].trim().replace(/^>\s?/, ""));
        i += 1;
      }
      out.push(`<blockquote>${renderInline(escapeHtml(quoteLines.join(" ")))}</blockquote>`);
      continue;
    }

    // Ungeordnete Liste (- / *)
    if (/^[-*]\s+/.test(trimmed)) {
      const items = [];
      while (i < lines.length && /^\s*[-*]\s+/.test(lines[i])) {
        items.push(lines[i].trim().replace(/^[-*]\s+/, ""));
        i += 1;
      }
      out.push(`<ul>${items.map((it) => `<li>${renderInline(escapeHtml(it))}</li>`).join("")}</ul>`);
      continue;
    }

    // Geordnete Liste (1. ...)
    if (/^\d+\.\s+/.test(trimmed)) {
      const items = [];
      while (i < lines.length && /^\s*\d+\.\s+/.test(lines[i])) {
        items.push(lines[i].trim().replace(/^\d+\.\s+/, ""));
        i += 1;
      }
      out.push(`<ol>${items.map((it) => `<li>${renderInline(escapeHtml(it))}</li>`).join("")}</ol>`);
      continue;
    }

    // Normaler Absatz (bis Leerzeile oder Block-Start)
    const paraLines = [trimmed];
    i += 1;
    while (i < lines.length) {
      const next = lines[i].trim();
      if (
        !next ||
        next.startsWith("```") ||
        /^#{1,4}\s+/.test(next) ||
        isHorizontalRule(next) ||
        next.startsWith(">") ||
        /^[-*]\s+/.test(next) ||
        /^\d+\.\s+/.test(next) ||
        (next.includes("|") && i + 1 < lines.length && isTableSeparator(lines[i + 1]))
      ) {
        break;
      }
      if (i + 1 < lines.length && /^(={3,}|-{3,})\s*$/.test(lines[i + 1].trim())) {
        break;
      }
      paraLines.push(next);
      i += 1;
    }
    out.push(`<p>${paraLines.map((ln) => renderInline(escapeHtml(ln))).join("<br />")}</p>`);
  }

  return out.join("\n");
}
