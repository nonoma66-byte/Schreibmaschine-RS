import { StateEffect, StateField } from "@codemirror/state";
import { Decoration, EditorView, WidgetType } from "@codemirror/view";

export const refreshMathWidgetsEffect = StateEffect.define();

function selectionTouches(selection, from, to) {
  for (const r of selection.ranges) {
    if (r.to >= from && r.from <= to) return true;
  }
  return false;
}

/**
 * Findet Typst-Inline-Formeln (`$...$`) und Blockformeln (`$ ... $` + optional `<eq:label>`).
 * Überspringt ` ``` `-Codeblöcke, Zeilenkommentare `//`, Inline-Raw `` `...` `` und maskierte `\$`.
 */
export function scanMathSpans(docText) {
  const spans = [];
  const text = String(docText || "");
  const len = text.length;
  let i = 0;
  let atLineStart = true;
  let inFence = false;

  while (i < len) {
    const ch = text[i];

    if (atLineStart && text.startsWith("```", i)) {
      inFence = !inFence;
      const nl = text.indexOf("\n", i);
      if (nl === -1) break;
      i = nl + 1;
      atLineStart = true;
      continue;
    }

    if (inFence) {
      const nl = text.indexOf("\n", i);
      if (nl === -1) break;
      i = nl + 1;
      atLineStart = true;
      continue;
    }

    if (ch === "\n") {
      atLineStart = true;
      i += 1;
      continue;
    }

    if (ch === "\\" && i + 1 < len) {
      atLineStart = false;
      i += 2;
      continue;
    }

    if (ch === "/" && text[i + 1] === "/") {
      const nl = text.indexOf("\n", i);
      if (nl === -1) break;
      i = nl + 1;
      atLineStart = true;
      continue;
    }

    if (ch === "`") {
      let ticks = 0;
      while (i + ticks < len && text[i + ticks] === "`") ticks += 1;
      let j = i + ticks;
      while (j < len) {
        if (text[j] === "`") {
          let run = 0;
          while (j + run < len && text[j + run] === "`") run += 1;
          if (run >= ticks) {
            i = j + ticks;
            break;
          }
          j += run;
        } else {
          j += 1;
        }
      }
      if (j >= len) break;
      atLineStart = false;
      continue;
    }

    if (ch === "$") {
      const start = i;
      const openNext = text[i + 1];
      const isDisplayOpen = openNext === " " || openNext === "\t" || openNext === "\r" || openNext === "\n";
      let j = i + 1;
      let foundClose = -1;
      let hasNewline = false;

      while (j < len) {
        if (text[j] === "\\" && j + 1 < len) {
          j += 2;
          continue;
        }
        if (text[j] === "\n") {
          if (!isDisplayOpen) break;
          hasNewline = true;
        }
        if (text[j] === "$") {
          foundClose = j;
          break;
        }
        j += 1;
      }

      if (foundClose !== -1) {
        const innerRaw = text.slice(start + 1, foundClose);
        const formula = innerRaw.trim();
        const isBlock = isDisplayOpen || hasNewline;

        if (formula.length > 0 && (isBlock || !/^\s|\s$/.test(innerRaw))) {
          let end = foundClose + 1;
          let label = "";

          // Bei Blockformeln optionales Label `<eq:...>` in derselben Zeile mit erfassen
          if (isBlock) {
            const restOfLineEnd = text.indexOf("\n", end);
            const tail = restOfLineEnd === -1 ? text.slice(end) : text.slice(end, restOfLineEnd);
            const lm = tail.match(/^([ \t]*<([A-Za-z0-9_.:-]+)>)/);
            if (lm) {
              end += lm[1].length;
              label = lm[2];
            }
          }

          spans.push({
            from: start,
            to: end,
            formula,
            display: isBlock,
            label,
          });
          i = end;
          atLineStart = false;
          continue;
        }
      }
    }

    if (ch !== " " && ch !== "\t" && ch !== "\r") {
      atLineStart = false;
    }
    i += 1;
  }

  return spans;
}

export function createMathWidgetsExtension({
  renderMathSvg,
  getTextColor,
  onEditFormula,
}) {
  const svgCache = new Map();
  const inflight = new Set();

  function cacheKey(formula, display, color) {
    return `${display ? "B" : "I"}|${color}|${formula}`;
  }

  function requestSvg(view, formula, display, color, targetEl) {
    const key = cacheKey(formula, display, color);
    if (svgCache.has(key)) {
      targetEl.innerHTML = svgCache.get(key);
      return;
    }
    if (typeof renderMathSvg !== "function") {
      targetEl.textContent = display ? `$ ${formula} $` : `$${formula}$`;
      return;
    }
    if (inflight.has(key)) return;
    inflight.add(key);

    renderMathSvg(formula, display, color)
      .then((svg) => {
        inflight.delete(key);
        svgCache.set(key, svg);
        if (svgCache.size > 300) {
          const oldest = svgCache.keys().next().value;
          svgCache.delete(oldest);
        }
        if (targetEl.isConnected) {
          targetEl.innerHTML = svg;
          view?.requestMeasure();
        }
      })
      .catch((err) => {
        inflight.delete(key);
        if (targetEl.isConnected) {
          targetEl.classList.add("sm-math-error");
          targetEl.textContent = `${formula} (${err?.message || err})`;
          view?.requestMeasure();
        }
      });
  }

  class MathInlineWidget extends WidgetType {
    constructor(span, color) {
      super();
      this.span = span;
      this.color = color;
    }

    eq(other) {
      return (
        other instanceof MathInlineWidget &&
        this.span.formula === other.span.formula &&
        this.color === other.color
      );
    }

    toDOM(view) {
      const el = document.createElement("span");
      el.className = "sm-math-inline";
      el.title = `Formel: $${this.span.formula}$ (Klick zum Bearbeiten, Doppelklick für Werkstatt)`;

      const key = cacheKey(this.span.formula, false, this.color);
      if (svgCache.has(key)) {
        el.innerHTML = svgCache.get(key);
      } else {
        el.textContent = this.span.formula;
        requestSvg(view, this.span.formula, false, this.color, el);
      }

      el.addEventListener("mousedown", (e) => {
        e.preventDefault();
        e.stopPropagation();
        view.dispatch({ selection: { anchor: Math.min(this.span.from + 1, view.state.doc.length) } });
        view.focus();
      });
      el.addEventListener("dblclick", (e) => {
        e.preventDefault();
        e.stopPropagation();
        onEditFormula?.(this.span, (nextTypst) => {
          view.dispatch({ changes: { from: this.span.from, to: this.span.to, insert: nextTypst } });
          view.focus();
        });
      });

      return el;
    }

    ignoreEvent() {
      return true;
    }
  }

  class MathBlockWidget extends WidgetType {
    constructor(span, color) {
      super();
      this.span = span;
      this.color = color;
    }

    eq(other) {
      return (
        other instanceof MathBlockWidget &&
        this.span.formula === other.span.formula &&
        this.span.label === other.span.label &&
        this.color === other.color
      );
    }

    toDOM(view) {
      const card = document.createElement("div");
      card.className = "sm-math-block";

      const bar = document.createElement("div");
      bar.className = "sm-math-block-bar";

      const badge = document.createElement("span");
      badge.className = "cm-block-widget-lang";
      badge.textContent = this.span.label ? `Formel · <${this.span.label}>` : "Formel";

      const actions = document.createElement("div");
      actions.className = "sm-card-actions";

      const editBtn = document.createElement("button");
      editBtn.type = "button";
      editBtn.className = "cm-block-widget-edit";
      editBtn.textContent = "Bearbeiten";
      editBtn.addEventListener("mousedown", (e) => {
        e.preventDefault();
        e.stopPropagation();
      });
      editBtn.addEventListener("click", (e) => {
        e.preventDefault();
        e.stopPropagation();
        onEditFormula?.(this.span, (nextTypst) => {
          view.dispatch({ changes: { from: this.span.from, to: this.span.to, insert: nextTypst } });
          view.focus();
        });
      });

      const codeBtn = document.createElement("button");
      codeBtn.type = "button";
      codeBtn.className = "cm-block-widget-edit";
      codeBtn.textContent = "</>";
      codeBtn.title = "Formel-Quelltext anzeigen";
      codeBtn.addEventListener("mousedown", (e) => {
        e.preventDefault();
        e.stopPropagation();
      });
      codeBtn.addEventListener("click", (e) => {
        e.preventDefault();
        e.stopPropagation();
        view.dispatch({ selection: { anchor: Math.min(this.span.from + 2, view.state.doc.length) } });
        view.focus();
      });

      actions.append(editBtn, codeBtn);
      bar.append(badge, actions);

      const body = document.createElement("div");
      body.className = "sm-math-block-body";
      const key = cacheKey(this.span.formula, true, this.color);
      if (svgCache.has(key)) {
        body.innerHTML = svgCache.get(key);
      } else {
        body.textContent = this.span.formula;
        requestSvg(view, this.span.formula, true, this.color, body);
      }

      card.addEventListener("dblclick", (e) => {
        if (e.target.closest("button")) return;
        e.preventDefault();
        onEditFormula?.(this.span, (nextTypst) => {
          view.dispatch({ changes: { from: this.span.from, to: this.span.to, insert: nextTypst } });
          view.focus();
        });
      });

      card.append(bar, body);
      const shell = document.createElement("div");
      shell.className = "sm-block-shell sm-block-shell-math";
      shell.append(card);
      return shell;
    }

    ignoreEvent() {
      return true;
    }
  }

  function buildMathDecorations(state) {
    const color = getTextColor ? getTextColor() : "#1c1917";
    const text = state.doc.toString();
    const spans = scanMathSpans(text);
    const ranges = [];

    for (const span of spans) {
      if (selectionTouches(state.selection, span.from, span.to)) continue;
      if (span.display) {
        // Block-Widget nur wenn auf eigener Zeile / vollständig umschlossen
        const startLine = state.doc.lineAt(span.from);
        const endLine = state.doc.lineAt(span.to);
        const isWholeLine =
          state.sliceDoc(startLine.from, span.from).trim() === "" &&
          state.sliceDoc(span.to, endLine.to).trim() === "";
        ranges.push(
          Decoration.replace({
            block: isWholeLine,
            widget: new MathBlockWidget(span, color),
          }).range(span.from, span.to),
        );
      } else {
        ranges.push(
          Decoration.replace({
            widget: new MathInlineWidget(span, color),
          }).range(span.from, span.to),
        );
      }
    }

    return Decoration.set(ranges, true);
  }

  return StateField.define({
    create(state) {
      return buildMathDecorations(state);
    },
    update(val, tr) {
      const refreshed = tr.effects.some((e) => e.is(refreshMathWidgetsEffect));
      if (tr.docChanged || tr.selection || refreshed) {
        return buildMathDecorations(tr.state);
      }
      return val;
    },
    provide: (f) => EditorView.decorations.from(f),
  });
}
