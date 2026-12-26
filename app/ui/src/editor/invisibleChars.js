import { Compartment } from "@codemirror/state";
import { Decoration, ViewPlugin, WidgetType } from "@codemirror/view";

class InvisGlyphWidget extends WidgetType {
  constructor(symbol, title) {
    super();
    this.symbol = symbol;
    this.title = title;
  }

  eq(other) {
    return other.symbol === this.symbol && other.title === this.title;
  }

  toDOM() {
    const span = document.createElement("span");
    span.className = "cm-tp-invis";
    span.textContent = this.symbol;
    span.title = this.title;
    return span;
  }

  ignoreEvent() {
    return false;
  }
}

const nbspWidget = Decoration.replace({
  widget: new InvisGlyphWidget("°", "Festes Leerzeichen"),
});
const narrowNbspWidget = Decoration.replace({
  widget: new InvisGlyphWidget("·", "Schmales festes Leerzeichen (U+202F)"),
});
const softHyphenWidget = Decoration.replace({
  widget: new InvisGlyphWidget("¬", "Bedingter Trenner"),
});

function cursorInside(selection, from, to) {
  for (const range of selection.ranges) {
    if (range.to >= from && range.from <= to) return true;
  }
  return false;
}

function isUrlCharPos(lineText, idx) {
  const before = lineText.slice(0, idx);
  return /https?:\/\/\S*$/.test(before);
}

function buildInvisibleDecos(view) {
  const { doc, selection } = view.state;
  const ranges = [];
  let inFence = false;

  for (let ln = 1; ln <= doc.lines; ln += 1) {
    const line = doc.line(ln);
    const trimmed = line.text.trim();
    if (trimmed.startsWith("```")) {
      inFence = !inFence;
      continue;
    }
    if (inFence) continue;
    if (line.to < view.viewport.from) continue;
    if (line.from > view.viewport.to) break;

    const text = line.text;
    for (let i = 0; i < text.length; i += 1) {
      const ch = text[i];
      const abs = line.from + i;
      if (ch === "\u00A0") {
        ranges.push(nbspWidget.range(abs, abs + 1));
      } else if (ch === "\u202F") {
        ranges.push(narrowNbspWidget.range(abs, abs + 1));
      } else if (ch === "\u00AD") {
        ranges.push(softHyphenWidget.range(abs, abs + 1));
      } else if (ch === "~" && !isUrlCharPos(text, i) && !cursorInside(selection, abs, abs + 1)) {
        ranges.push(nbspWidget.range(abs, abs + 1));
      } else if (
        ch === "-" &&
        text[i + 1] === "?" &&
        !cursorInside(selection, abs, abs + 2)
      ) {
        ranges.push(softHyphenWidget.range(abs, abs + 2));
        i += 1;
      }
    }
  }

  return Decoration.set(ranges, true);
}

function createInvisibleCharsPlugin() {
  return ViewPlugin.fromClass(
    class {
      constructor(view) {
        this.decorations = buildInvisibleDecos(view);
      }

      update(update) {
        if (update.docChanged || update.viewportChanged || update.selectionSet) {
          this.decorations = buildInvisibleDecos(update.view);
        }
      }
    },
    { decorations: (p) => p.decorations },
  );
}

export const invisibleCharsCompartment = new Compartment();

export function createInvisibleCharsExtension(enabled = false) {
  return invisibleCharsCompartment.of(enabled ? createInvisibleCharsPlugin() : []);
}

export function setShowInvisibleChars(view, enabled) {
  if (!view) return;
  view.dispatch({
    effects: invisibleCharsCompartment.reconfigure(enabled ? createInvisibleCharsPlugin() : []),
  });
}
