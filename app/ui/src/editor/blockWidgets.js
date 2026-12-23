import { StateEffect, StateField } from "@codemirror/state";
import { Decoration, EditorView, WidgetType } from "@codemirror/view";

export const refreshBlockWidgetsEffect = StateEffect.define();

class BlockPluginWidget extends WidgetType {
  constructor({ language, code, render, version, editPos }) {
    super();
    this.language = language;
    this.code = code;
    this.render = render;
    this.version = version;
    this.editPos = editPos;
  }

  eq(other) {
    return (
      other instanceof BlockPluginWidget &&
      other.language === this.language &&
      other.code === this.code &&
      other.version === this.version
    );
  }

  toDOM(view) {
    const wrapper = document.createElement("div");
    wrapper.className = "cm-block-widget";
    wrapper.setAttribute("data-lang", this.language);

    const header = document.createElement("div");
    header.className = "cm-block-widget-bar";

    const badge = document.createElement("span");
    badge.className = "cm-block-widget-lang";
    badge.textContent = this.language;

    const editBtn = document.createElement("button");
    editBtn.type = "button";
    editBtn.className = "cm-block-widget-edit";
    editBtn.textContent = "Bearbeiten";
    editBtn.addEventListener("mousedown", (event) => {
      event.preventDefault();
      event.stopPropagation();
      const target = Math.min(this.editPos, view.state.doc.length);
      view.dispatch({
        selection: { anchor: target },
        scrollIntoView: true,
      });
      view.focus();
    });

    header.append(badge, editBtn);

    const content = document.createElement("div");
    content.className = "cm-block-widget-body";
    wrapper.append(header, content);

    wrapper.addEventListener("dblclick", (event) => {
      event.preventDefault();
      const target = Math.min(this.editPos, view.state.doc.length);
      view.dispatch({ selection: { anchor: target } });
      view.focus();
    });

    try {
      this.render(this.code, content);
    } catch (err) {
      content.innerHTML = "";
      const errEl = document.createElement("div");
      errEl.className = "cm-block-widget-error";
      errEl.textContent = `Widget-Fehler (${this.language}): ${err.message || err}`;
      content.appendChild(errEl);
    }

    return wrapper;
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

      decorations.push(
        Decoration.replace({
          block: true,
          widget: new BlockPluginWidget({
            language: lang,
            code,
            render: entry.render,
            version: entry.version,
            editPos,
          }),
        }).range(blockFrom, blockTo),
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
