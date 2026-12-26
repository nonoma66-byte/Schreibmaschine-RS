/**
 * Extrahiert = / == / === / ==== Überschriften (ignoriert ```-Codeblöcke) für die Gliederung.
 */
export function extractHeadings(docText) {
  const lines = String(docText || "").split(/\r?\n/);
  const headings = [];
  let offset = 0;
  let inFence = false;

  for (let i = 0; i < lines.length; i += 1) {
    const line = lines[i];
    const trimmed = line.trim();
    if (trimmed.startsWith("```")) {
      inFence = !inFence;
    } else if (!inFence) {
      const m = line.match(/^(={1,4})\s+(.+?)\s*$/);
      if (m) {
        headings.push({
          level: m[1].length,
          text: m[2].replace(/[*_]/g, ""),
          line: i + 1,
          pos: offset,
        });
      }
    }
    offset += line.length + 1;
  }

  return headings;
}

export function renderOutline(listEl, headings, onJump) {
  if (!listEl) return;
  listEl.innerHTML = "";
  if (!headings || headings.length === 0) {
    const empty = document.createElement("li");
    empty.className = "field-hint";
    empty.textContent = "Noch keine Überschriften (= bis ====).";
    listEl.append(empty);
    return;
  }

  for (const h of headings) {
    const li = document.createElement("li");
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = `outline-item outline-level-${h.level}`;
    btn.textContent = h.text;
    btn.title = `Zeile ${h.line}`;
    btn.addEventListener("click", () => onJump(h.pos));
    li.append(btn);
    listEl.append(li);
  }
}

export function computeTextStats(docText) {
  const text = String(docText || "");
  const trimmed = text.trim();
  const words = trimmed ? trimmed.split(/\s+/).length : 0;
  const chars = text.length;
  const normPages = chars / 1500;
  const readingMinutes = words > 0 ? Math.max(1, Math.round(words / 220)) : 0;
  return { words, chars, normPages, readingMinutes };
}

export function renderStatsBar(barEl, stats) {
  if (!barEl) return;
  const numFmt = new Intl.NumberFormat("de-DE");
  const pageFmt = new Intl.NumberFormat("de-DE", {
    minimumFractionDigits: 1,
    maximumFractionDigits: 1,
  });
  const wordLabel = stats.words === 1 ? "Wort" : "Wörter";
  const pageLabel = stats.normPages < 1.05 ? "Normseite" : "Normseiten";
  barEl.textContent =
    `${numFmt.format(stats.words)} ${wordLabel} · ` +
    `${numFmt.format(stats.chars)} Zeichen · ` +
    `${pageFmt.format(stats.normPages)} ${pageLabel} · ` +
    `~${stats.readingMinutes} Min.`;
}
