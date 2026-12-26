import { StateEffect, StateField } from "@codemirror/state";
import { Decoration, EditorView, WidgetType } from "@codemirror/view";

import {
  attachOrEditCardNotiz,
  createCardNotizBadge,
  findAttachedNotizBefore,
  openNotizPopover,
} from "./lektoratMarks.js";

export const refreshBlockWidgetsEffect = StateEffect.define();

function notizSig(n) {
  return n ? `${n.from}:${n.to}:${n.prio}:${n.erledigt}:${n.body1}` : "";
}

class BlockPluginWidget extends WidgetType {
  constructor({ language, code, render, version, editPos, codeFrom, codeTo, blockFrom, blockTo, attachedNotiz = null }) {
    super();
    this.language = language;
    this.code = code;
    this.render = render;
    this.version = version;
    this.editPos = editPos;
    this.codeFrom = codeFrom;
    this.codeTo = codeTo;
    this.blockFrom = blockFrom;
    this.blockTo = blockTo;
    this.attachedNotiz = attachedNotiz;
  }

  eq(other) {
    return (
      other instanceof BlockPluginWidget &&
      other.language === this.language &&
      other.code === this.code &&
      other.version === this.version &&
      other.blockFrom === this.blockFrom &&
      other.blockTo === this.blockTo &&
      notizSig(other.attachedNotiz) === notizSig(this.attachedNotiz)
    );
  }

  toDOM(view) {
    const shell = document.createElement("div");
    shell.className = "sm-block-shell";

    const wrapper = document.createElement("div");
    wrapper.className = "cm-block-widget";
    wrapper.setAttribute("data-lang", this.language);

    const header = document.createElement("div");
    header.className = "cm-block-widget-bar";

    const badge = document.createElement("span");
    badge.className = "cm-block-widget-lang";
    badge.textContent = this.language;

    const focusCode = () => {
      const target = Math.min(this.editPos, view.state.doc.length);
      view.dispatch({
        selection: { anchor: target },
        scrollIntoView: true,
      });
      view.focus();
    };

    const replaceCode = (nextCode) => {
      const from = Math.max(0, Math.min(this.codeFrom, view.state.doc.length));
      const to = Math.max(from, Math.min(this.codeTo, view.state.doc.length));
      view.dispatch({
        changes: { from, to, insert: String(nextCode ?? "") },
      });
    };

    const editBtn = document.createElement("button");
    editBtn.type = "button";
    editBtn.className = "cm-block-widget-edit";
    editBtn.textContent = "Bearbeiten";
    editBtn.addEventListener("mousedown", (event) => {
      event.preventDefault();
      event.stopPropagation();
      focusCode();
    });

    const notizBtn = document.createElement("button");
    notizBtn.type = "button";
    notizBtn.className = "sm-card-btn sm-card-notiz-btn";
    if (this.attachedNotiz) notizBtn.classList.add("is-active");
    notizBtn.textContent = "💬";
    notizBtn.title = this.attachedNotiz ? "Karten-Notiz bearbeiten" : "Notiz an diese Karte heften";
    notizBtn.addEventListener("mousedown", (event) => {
      event.preventDefault();
      event.stopPropagation();
    });
    notizBtn.addEventListener("click", (event) => {
      event.preventDefault();
      event.stopPropagation();
      attachOrEditCardNotiz(view, this.blockFrom, notizBtn, openNotizPopover);
    });

    header.append(badge, notizBtn, editBtn);

    const content = document.createElement("div");
    content.className = "cm-block-widget-body";
    if (this.attachedNotiz) {
      const postit = createCardNotizBadge(this.attachedNotiz, view, openNotizPopover);
      if (postit) wrapper.append(postit);
    }
    wrapper.append(header, content);

    wrapper.addEventListener("dblclick", (event) => {
      if (event.target.closest("button, select, input")) return;
      event.preventDefault();
      focusCode();
    });

    try {
      this.render(this.code, content, {
        headerEl: header,
        codeFrom: this.codeFrom,
        codeTo: this.codeTo,
        blockFrom: this.blockFrom,
        blockTo: this.blockTo,
        focusCode,
        replaceCode,
        requestMeasure: () => view.requestMeasure(),
      });
    } catch (err) {
      content.innerHTML = "";
      const errEl = document.createElement("div");
      errEl.className = "cm-block-widget-error";
      errEl.textContent = `Widget-Fehler (${this.language}): ${err.message || err}`;
      content.appendChild(errEl);
    }

    shell.append(wrapper);

    if (typeof ResizeObserver !== "undefined") {
      let lastHeight = null;
      const observer = new ResizeObserver((entries) => {
        const entry = entries[entries.length - 1];
        const nextHeight = entry?.contentRect?.height ?? shell.getBoundingClientRect().height;
        if (lastHeight === null) {
          lastHeight = nextHeight;
          return;
        }
        if (Math.abs(nextHeight - lastHeight) > 0.5) {
          lastHeight = nextHeight;
          view.requestMeasure();
        }
      });
      observer.observe(shell);
      shell.__smResizeObserver = observer;
    }

    return shell;
  }

  destroy(dom) {
    dom?.__smResizeObserver?.disconnect();
  }

  ignoreEvent() {
    return true;
  }
}

function selectionTouchesBlock(selection, from, to) {
  for (const range of selection.ranges) {
    if (range.to >= from && range.from <= to) {
      return true;
    }
  }
  return false;
}

function buildBlockDecorations(state, registry) {
  if (!registry || registry.size === 0) {
    return Decoration.none;
  }

  const doc = state.doc;
  const docText = doc.toString();
  const decorations = [];
  let lineNo = 1;

  while (lineNo <= doc.lines) {
    const startLine = doc.line(lineNo);
    const openMatch = startLine.text.match(/^```([A-Za-z0-9_-]+)[ \t]*$/);
    if (!openMatch) {
      lineNo += 1;
      continue;
    }

    const lang = openMatch[1].toLowerCase();
    const entry = registry.get(lang);

    let endLineNo = lineNo + 1;
    let foundClose = false;
    while (endLineNo <= doc.lines) {
      if (/^```[ \t]*$/.test(doc.line(endLineNo).text)) {
        foundClose = true;
        break;
      }
      endLineNo += 1;
    }

    if (!foundClose) {
      break;
    }

    const blockFrom = startLine.from;
    const blockTo = doc.line(endLineNo).to;

    if (entry && !selectionTouchesBlock(state.selection, blockFrom, blockTo)) {
      const codeLines = [];
      for (let i = lineNo + 1; i < endLineNo; i += 1) {
        codeLines.push(doc.line(i).text);
      }
      const code = codeLines.join("\n");
      const editPos = startLine.to < blockTo ? startLine.to + 1 : blockFrom;

      const codeFrom = startLine.to < blockTo ? startLine.to + 1 : blockFrom;
      const closeLine = doc.line(endLineNo);
      const codeTo = closeLine.from > codeFrom ? closeLine.from - 1 : codeFrom;

      const rawNotiz = findAttachedNotizBefore(docText, blockFrom);
      const notizActive = rawNotiz && selectionTouchesBlock(state.selection, rawNotiz.from, rawNotiz.to);
      const replaceStart = rawNotiz && !notizActive ? rawNotiz.from : blockFrom;
      const widgetNotiz = rawNotiz && !notizActive ? rawNotiz : null;

      decorations.push(
        Decoration.replace({
          block: true,
          widget: new BlockPluginWidget({
            language: lang,
            code,
            render: entry.render,
            version: entry.version,
            editPos,
            codeFrom,
            codeTo,
            blockFrom,
            blockTo,
            attachedNotiz: widgetNotiz,
          }),
        }).range(replaceStart, blockTo),
      );
    }

    lineNo = endLineNo + 1;
  }

  return Decoration.set(decorations, true);
}

/**
 * Erstellt ein CodeMirror-6-StateField für mehrzeilige Plugin-Block-Widgets (z. B. ```mermaid).
 */
export function createBlockWidgetsExtension(registry) {
  return StateField.define({
    create(state) {
      return buildBlockDecorations(state, registry);
    },
    update(value, tr) {
      const refreshed = tr.effects.some((e) => e.is(refreshBlockWidgetsEffect));
      if (tr.docChanged || tr.selection || refreshed) {
        return buildBlockDecorations(tr.state, registry);
      }
      return value;
    },
    provide: (field) => EditorView.decorations.from(field),
  });
}

/**
 * Registry für Sprach-Widgets (`language` -> `{ render, version }`).
 */
export function createBlockWidgetRegistry(onChange) {
  const map = new Map();
  let versionCounter = 0;

  return {
    get size() {
      return map.size;
    },
    get(language) {
      return map.get(String(language || "").toLowerCase()) || null;
    },
    register({ language, render }) {
      const key = String(language || "").trim().toLowerCase();
      if (!key || typeof render !== "function") {
        throw new Error("registerBlockWidget benötigt 'language' und 'render(code, container)'.");
      }
      versionCounter += 1;
      const entry = { render, version: versionCounter };
      map.set(key, entry);
      if (onChange) onChange();

      return () => {
        if (map.get(key) === entry) {
          map.delete(key);
          if (onChange) onChange();
        }
      };
    },
  };
}
