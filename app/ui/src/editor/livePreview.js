import { Decoration, ViewPlugin } from "@codemirror/view";

const hideMark = Decoration.replace({});
const syntaxMark = Decoration.mark({ class: "cm-tp-syntax" });

const headingLineMarks = {
  1: Decoration.line({ class: "cm-tp-h1" }),
  2: Decoration.line({ class: "cm-tp-h2" }),
  3: Decoration.line({ class: "cm-tp-h3" }),
};

const boldMark = Decoration.mark({ class: "cm-tp-bold" });
const italicMark = Decoration.mark({ class: "cm-tp-italic" });
const underlineMark = Decoration.mark({ class: "cm-tp-underline" });

function selectionTouchesRange(selection, from, to) {
  for (const range of selection.ranges) {
    if (range.to >= from && range.from <= to) {
      return true;
    }
  }
  return false;
}

function addInlineMatches(text, lineFrom, selection, regex, openLen, closeLen, styleDeco, decos, blocked) {
  regex.lastIndex = 0;
  let match;
  while ((match = regex.exec(text)) !== null) {
    const start = lineFrom + match.index;
    const end = start + match[0].length;

    if (blocked.some((b) => start < b.to && end > b.from)) {
      continue;
    }

    const contentStart = start + openLen;
    const contentEnd = end - closeLen;
    if (contentEnd <= contentStart) continue;

    const active = selectionTouchesRange(selection, start, end);
    const markerDeco = active ? syntaxMark : hideMark;

    decos.push({ from: start, to: contentStart, deco: markerDeco });
    decos.push({ from: contentStart, to: contentEnd, deco: styleDeco });
    decos.push({ from: contentEnd, to: end, deco: markerDeco });
    blocked.push({ from: start, to: end });
  }
}

function buildDecorations(view) {
  const { doc, selection } = view.state;
  const lineDecos = [];
  const markDecos = [];

  for (const { from, to } of view.visibleRanges) {
    let pos = from;
    while (pos <= to) {
      const line = doc.lineAt(pos);
      const text = line.text;
      const lineActive = selectionTouchesRange(selection, line.from, line.to);
      const blocked = [];

      // Überschriften (= , == , === )
      const headingMatch = text.match(/^(={1,3})(\s+)/);
      if (headingMatch) {
        const level = headingMatch[1].length;
        const markerEnd = line.from + headingMatch[0].length;
        lineDecos.push(headingLineMarks[level].range(line.from));
        markDecos.push({
          from: line.from,
          to: markerEnd,
          deco: lineActive ? syntaxMark : hideMark,
        });
      }

      // Unterstrichen: #underline[Text]
      addInlineMatches(
        text,
        line.from,
        selection,
        /#underline\[([^\[\]\n]+)\]/g,
        "#underline[".length,
        1,
        underlineMark,
        markDecos,
        blocked,
      );

      // Fett: *Text*
      addInlineMatches(
        text,
        line.from,
        selection,
        /(?<!\*)\*([^\s*](?:[^*\n]*[^\s*])?)\*(?!\*)/g,
        1,
        1,
        boldMark,
        markDecos,
        blocked,
      );

      // Kursiv: _Text_
      addInlineMatches(
        text,
        line.from,
        selection,
        /(?<![A-Za-z0-9_])_([^\s_](?:[^_\n]*[^\s_])?)_(?![A-Za-z0-9_])/g,
        1,
        1,
        italicMark,
        markDecos,
        blocked,
      );

      if (line.to >= to) break;
      pos = line.to + 1;
    }
  }

  markDecos.sort((a, b) => a.from - b.from || a.to - b.to);

  const ranges = [...lineDecos];
  for (const item of markDecos) {
    if (item.to > item.from) {
      ranges.push(item.deco.range(item.from, item.to));
    }
  }

  return Decoration.set(ranges, true);
}

/**
 * CodeMirror-6-Plugin für dezente Prosa-Typst-Live-Preview.
 * Blendet Typst-Syntaxzeichen aus, sobald der Cursor die Zeile bzw. Markierung verlässt.
 */
export const livePreviewPlugin = ViewPlugin.fromClass(
  class {
    constructor(view) {
      this.decorations = buildDecorations(view);
    }

    update(update) {
      if (update.docChanged || update.viewportChanged || update.selectionSet) {
        this.decorations = buildDecorations(update.view);
      }
    }
  },
  {
    decorations: (plugin) => plugin.decorations,
  },
);
