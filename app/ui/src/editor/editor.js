import { defaultKeymap, history, historyKeymap, redo, undo } from "@codemirror/commands";
import { Compartment, EditorSelection, EditorState } from "@codemirror/state";
import { Decoration, EditorView, ViewPlugin, keymap } from "@codemirror/view";

import {
  createBibCitationsExtension,
  setEditorBibEntries,
} from "./bibCitations.js";
import {
  createBlockWidgetsExtension,
  refreshBlockWidgetsEffect,
} from "./blockWidgets.js";
import {
  createBookProsaExtension,
  setFootnoteOffsetEffect,
} from "./bookProsa.js";
import { createFloatingToolbarExtension } from "./floatingToolbar.js";
import { createGhostwriterExtension } from "./ghostwriter.js";
import {
  createInvisibleCharsExtension,
  setShowInvisibleChars,
} from "./invisibleChars.js";
import {
  createInteractiveCardsExtension,
  refreshInteractiveCardsEffect,
} from "./interactiveCards.js";
import {
  createMathWidgetsExtension,
  refreshMathWidgetsEffect,
} from "./mathWidgets.js";
import {
  createLektoratEditorExtension,
  setFillerHighlightsEffect,
  setSpellErrorsEffect,
} from "./lektoratMarks.js";
import {
  createQuoteAndCommaDecorationsExtension,
  createSmartQuotesExtension,
  setCommaHintsEffect,
  setQuoteHighlightsEffect,
  setUnclosedQuotesEffect,
} from "./smartQuotes.js";
import { livePreviewPlugin } from "./livePreview.js";
import { createWhitelistPasteExtension, pastePlainText } from "./whitelistPaste.js";

export { setEditorBibEntries, setShowInvisibleChars };

export function setSpellErrors(view, issues) {
  if (!view) return;
  view.dispatch({ effects: setSpellErrorsEffect.of(issues || []) });
}

export function setFillerHighlights(view, issues) {
  if (!view) return;
  view.dispatch({ effects: setFillerHighlightsEffect.of(issues || []) });
}

export function setCommaHints(view, hints) {
  if (!view) return;
  view.dispatch({ effects: setCommaHintsEffect.of(hints || []) });
}

export function setQuoteHighlights(view, quotes) {
  if (!view) return;
  view.dispatch({ effects: setQuoteHighlightsEffect.of(quotes || []) });
}

export function setUnclosedQuotes(view, unclosed) {
  if (!view) return;
  view.dispatch({ effects: setUnclosedQuotesEffect.of(unclosed || []) });
}

export function setFootnoteOffset(view, offset) {
  if (!view) return;
  view.dispatch({ effects: setFootnoteOffsetEffect.of(Math.max(0, Number(offset) || 0)) });
}

export function refreshMathWidgets(view) {
  if (!view) return;
  view.dispatch({ effects: refreshMathWidgetsEffect.of(null) });
}

const focusDimCompartment = new Compartment();
const searchHighlightCompartment = new Compartment();
const ghostwriterCompartment = new Compartment();
const dimLineDeco = Decoration.line({ class: "cm-focus-dim" });
const spotlightDimLineDeco = Decoration.line({ class: "cm-spotlight-dim" });
const searchMatchDeco = Decoration.mark({ class: "cm-search-match" });
const searchMatchActiveDeco = Decoration.mark({ class: "cm-search-match-active" });

function createFocusDimPlugin(lineDeco) {
  return ViewPlugin.fromClass(
    class {
      constructor(view) {
        this.lastActiveLineNo = view.state.doc.lineAt(view.state.selection.main.head).number;
        this.decorations = this.build(view);
      }

      update(update) {
        const activeLineNo = update.state.doc.lineAt(update.state.selection.main.head).number;
        if (
          update.docChanged ||
          update.viewportChanged ||
          (update.selectionSet && activeLineNo !== this.lastActiveLineNo)
        ) {
          this.lastActiveLineNo = activeLineNo;
          this.decorations = this.build(update.view);
        }
      }

      build(view) {
        const doc = view.state.doc;
        const activeLineNo = doc.lineAt(view.state.selection.main.head).number;

        // Aktiven Absatz anhand leerer Zeilen bestimmen
        let paraStart = activeLineNo;
        while (paraStart > 1 && doc.line(paraStart - 1).text.trim() !== "") {
          paraStart -= 1;
        }
        let paraEnd = activeLineNo;
        while (paraEnd < doc.lines && doc.line(paraEnd + 1).text.trim() !== "") {
          paraEnd += 1;
        }

        const ranges = [];
        for (const { from, to } of view.visibleRanges) {
          let pos = from;
          while (pos <= to) {
            const line = doc.lineAt(pos);
            if (line.number < paraStart || line.number > paraEnd) {
              ranges.push(lineDeco.range(line.from));
            }
            if (line.to >= to) break;
            pos = line.to + 1;
          }
        }
        return Decoration.set(ranges, true);
      }
    },
    { decorations: (p) => p.decorations },
  );
}

export function setEditorFocusDimming(view, mode) {
  if (!view) return;
  const resolved =
    mode === true ? "focus" : mode === false || !mode ? "off" : String(mode);
  const ext =
    resolved === "focus"
      ? createFocusDimPlugin(dimLineDeco)
      : resolved === "spotlight"
        ? createFocusDimPlugin(spotlightDimLineDeco)
        : [];
  view.dispatch({
    effects: focusDimCompartment.reconfigure(ext),
  });
}

export function setGhostwriterConfig(view, config) {
  if (!view) return;
  if (!config || !config.enabled) {
    view.dispatch({ effects: ghostwriterCompartment.reconfigure([]) });
    return;
  }
  view.dispatch({
    effects: ghostwriterCompartment.reconfigure(createGhostwriterExtension(config)),
  });
}

export function setSearchHighlights(view, matches, activeIndex = -1) {
  if (!view) return;
  if (!matches || matches.length === 0) {
    view.dispatch({ effects: searchHighlightCompartment.reconfigure([]) });
    return;
  }
  const ranges = matches
    .filter((m) => m && m.to > m.from && m.to <= view.state.doc.length)
    .map((m, idx) =>
      (idx === activeIndex ? searchMatchActiveDeco : searchMatchDeco).range(m.from, m.to),
    );
  view.dispatch({
    effects: searchHighlightCompartment.reconfigure(
      EditorView.decorations.of(Decoration.set(ranges, true)),
    ),
  });
}

export function jumpToEditorPos(view, pos, selectTo = pos, { focus = false } = {}) {
  if (!view) return;
  const maxLen = view.state.doc.length;
  const anchor = Math.max(0, Math.min(maxLen, pos));
  const head = Math.max(0, Math.min(maxLen, selectTo));
  view.dispatch({
    selection: EditorSelection.range(anchor, head),
    effects: EditorView.scrollIntoView(anchor, { y: "center" }),
  });
  if (focus) view.focus();
}

function classifyKeyStroke(event) {
  if (event.ctrlKey || event.metaKey || event.altKey) return null;
  if (event.key === "Enter") return "enter";
  if (event.key === "Backspace" || event.key === "Delete") return "backspace";
  if (event.key === " ") return "space";
  if (event.key.length === 1) return "char";
  return null;
}

export function undoEditor(view) {
  if (!view) return false;
  const ok = undo(view);
  view.focus();
  return ok;
}

export function redoEditor(view) {
  if (!view) return false;
  const ok = redo(view);
  view.focus();
  return ok;
}

export function toggleInlineWrap(view, marker) {
  const { state } = view;
  const tr = state.changeByRange((range) => {
    const selected = state.sliceDoc(range.from, range.to);
    const len = marker.length;

    if (
      selected.length >= len * 2 &&
      selected.startsWith(marker) &&
      selected.endsWith(marker)
    ) {
      const inner = selected.slice(len, selected.length - len);
      return {
        changes: { from: range.from, to: range.to, insert: inner },
        range: EditorSelection.range(range.from, range.from + inner.length),
      };
    }

    const before = state.sliceDoc(Math.max(0, range.from - len), range.from);
    const after = state.sliceDoc(range.to, Math.min(state.doc.length, range.to + len));
    if (before === marker && after === marker) {
      return {
        changes: [
          { from: range.from - len, to: range.from, insert: "" },
          { from: range.to, to: range.to + len, insert: "" },
        ],
        range: EditorSelection.range(range.from - len, range.to - len),
      };
    }

    const wrapped = `${marker}${selected}${marker}`;
    if (range.empty) {
      return {
        changes: { from: range.from, to: range.to, insert: wrapped },
        range: EditorSelection.cursor(range.from + len),
      };
    }
    return {
      changes: { from: range.from, to: range.to, insert: wrapped },
      range: EditorSelection.range(range.from + len, range.from + len + selected.length),
    };
  });

  view.dispatch(tr);
  return true;
}

/**
 * Erstellt die CodeMirror-6-Instanz für ablenkungsfreies Prosa-Typst.
 */
export function createProsaEditor({
  parent,
  initialContent = "",
  blockWidgetRegistry = null,
  cardContext = null,
  mathConfig = null,
  showInvisibleChars = false,
  getTypographyChars = null,
  getSmartQuotesConfig = null,
  onOpenFootnoteApparatus = null,
  getTaxoTitleById = null,
  getBibPreviewFn = null,
  onChange,
  onSave,
  onOpen,
  onInsertImage,
  onLargeTablePaste,
  onKeyStroke,
  onCursorChange,
}) {
  const resolveChars = () =>
    getTypographyChars
      ? getTypographyChars()
      : { nbsp: "~", narrowNbsp: "\u202F", softHyphen: "-?" };

  const insertBlankLine = (view, amount) => {
    const main = view.state.selection.main;
    const line = view.state.doc.lineAt(main.from);
    const snippet =
      line.text.trim() === ""
        ? `#v(${amount})\n`
        : `\n\n#v(${amount})\n\n`;
    view.dispatch({
      changes: { from: main.from, to: main.to, insert: snippet },
      selection: { anchor: main.from + snippet.length },
      scrollIntoView: true,
    });
    return true;
  };

  const customKeys = keymap.of([
    {
      key: "Mod-s",
      preventDefault: true,
      run: () => {
        if (onSave) onSave();
        return true;
      },
    },
    {
      key: "Mod-o",
      preventDefault: true,
      run: () => {
        if (onOpen) onOpen();
        return true;
      },
    },
    {
      key: "Mod-Alt-b",
      preventDefault: true,
      run: () => {
        if (onInsertImage) onInsertImage();
        return true;
      },
    },
    {
      key: "Mod-b",
      preventDefault: true,
      run: (view) => toggleInlineWrap(view, "*"),
    },
    {
      key: "Mod-i",
      preventDefault: true,
      run: (view) => toggleInlineWrap(view, "_"),
    },
    {
      key: "Mod-Shift-Space",
      preventDefault: true,
      run: (view) => {
        insertAtCursor(view, resolveChars().nbsp);
        return true;
      },
    },
    {
      key: "Mod-Alt-Space",
      preventDefault: true,
      run: (view) => {
        insertAtCursor(view, resolveChars().narrowNbsp);
        return true;
      },
    },
    {
      key: "Mod--",
      preventDefault: true,
      run: (view) => {
        insertAtCursor(view, resolveChars().softHyphen);
        return true;
      },
    },
    {
      key: "Mod-Alt-Enter",
      preventDefault: true,
      run: (view) => insertBlankLine(view, "0.5em"),
    },
    {
      key: "Mod-Shift-Enter",
      preventDefault: true,
      run: (view) => insertBlankLine(view, "1em"),
    },
    {
      key: "Mod-Shift-v",
      preventDefault: true,
      run: (view) => {
        pastePlainText(view);
        return true;
      },
    },
  ]);

  const keyStrokeHandler = EditorView.domEventHandlers({
    keydown(event, view) {
      if (!onKeyStroke) return false;
      const kind = classifyKeyStroke(event);
      if (!kind) return false;
      let strikeX;
      try {
        const coords = view.coordsAtPos(view.state.selection.main.head);
        if (coords && Number.isFinite(coords.left)) {
          strikeX = coords.left;
        }
      } catch {
        strikeX = undefined;
      }
      onKeyStroke({ kind, strikeX });
      return false;
    },
  });

  const updateListener = EditorView.updateListener.of((update) => {
    if (update.docChanged && onChange) {
      onChange(update.state.doc.toString());
    }
    if ((update.selectionSet || update.docChanged) && onCursorChange) {
      const head = update.state.selection.main.head;
      const lineObj = update.state.doc.lineAt(head);
      onCursorChange({
        line: lineObj.number,
        column: head - lineObj.from + 1,
        docChanged: update.docChanged,
        head,
      });
    }
  });

  const extensions = [
    history(),
    customKeys,
    keymap.of([...defaultKeymap, ...historyKeymap]),
    EditorView.lineWrapping,
    livePreviewPlugin,
    createInvisibleCharsExtension(showInvisibleChars),
    createFloatingToolbarExtension(),
    focusDimCompartment.of([]),
    searchHighlightCompartment.of([]),
    createLektoratEditorExtension(),
    createQuoteAndCommaDecorationsExtension(),
    createSmartQuotesExtension({ getConfig: getSmartQuotesConfig }),
    createBookProsaExtension({ onOpenApparatus: onOpenFootnoteApparatus, getTaxoTitleById }),
    createBibCitationsExtension({ getPreviewFn: getBibPreviewFn }),
    createWhitelistPasteExtension({ onLargeTablePaste }),
    keyStrokeHandler,
    updateListener,
  ];

  if (blockWidgetRegistry) {
    extensions.push(createBlockWidgetsExtension(blockWidgetRegistry));
  }
  if (cardContext) {
    extensions.push(createInteractiveCardsExtension(cardContext));
  }
  if (mathConfig) {
    extensions.push(createMathWidgetsExtension(mathConfig));
  }
  extensions.push(ghostwriterCompartment.of([]));

  const state = EditorState.create({
    doc: initialContent,
    extensions,
  });

  return new EditorView({ state, parent });
}

export function replaceEditorContent(view, content) {
  view.dispatch({
    changes: {
      from: 0,
      to: view.state.doc.length,
      insert: content,
    },
    selection: { anchor: 0 },
  });
}

export function insertAtCursor(view, text) {
  const main = view.state.selection.main;
  view.dispatch({
    changes: { from: main.from, to: main.to, insert: text },
    selection: { anchor: main.from + text.length },
    scrollIntoView: true,
  });
  view.focus();
}

export function refreshEditorBlockWidgets(view) {
  if (!view) return;
  view.dispatch({
    effects: refreshBlockWidgetsEffect.of(null),
  });
}

export function refreshInteractiveCards(view) {
  if (!view) return;
  view.dispatch({
    effects: refreshInteractiveCardsEffect.of(null),
  });
}

/**
 * Stabile Editor-Fassade für Plugins (API v3.0) — ohne direkten Zugriff auf interne CM6-Knoten.
 */
export function createEditorFacade(view, blockWidgetRegistry, trackCleanup) {
  return {
    getText() {
      return view.state.doc.toString();
    },
    setText(text) {
      const next = String(text ?? "");
      const prevSel = view.state.selection.main;
      const anchor = Math.min(prevSel.anchor, next.length);
      view.dispatch({
        changes: { from: 0, to: view.state.doc.length, insert: next },
        selection: { anchor },
      });
    },
    getSelection() {
      const main = view.state.selection.main;
      return view.state.sliceDoc(main.from, main.to);
    },
    insert(text) {
      insertAtCursor(view, String(text ?? ""));
    },
    replaceSelection(text) {
      const content = String(text ?? "");
      view.dispatch(view.state.replaceSelection(content));
      view.focus();
    },
    selectRange(from, to = from) {
      const maxLen = view.state.doc.length;
      const a = Math.max(0, Math.min(maxLen, Math.trunc(Number(from) || 0)));
      const b = Math.max(a, Math.min(maxLen, Math.trunc(Number(to) ?? a)));
      view.dispatch({
        selection: { anchor: a, head: b },
        effects: EditorView.scrollIntoView(EditorSelection.range(a, b), { y: "center" }),
      });
      view.focus();
    },
    applyChanges(changes) {
      if (!Array.isArray(changes) || !changes.length) return 0;
      const maxLen = view.state.doc.length;
      const normalized = changes
        .map((c) => ({
          from: Math.max(0, Math.min(maxLen, Math.trunc(Number(c.from) || 0))),
          to: Math.max(0, Math.min(maxLen, Math.trunc(Number(c.to) || 0))),
          insert: String(c.insert ?? ""),
        }))
        .filter((c) => c.to >= c.from)
        .sort((a, b) => a.from - b.from || a.to - b.to);

      const nonOverlapping = [];
      let lastEnd = -1;
      for (const c of normalized) {
        if (c.from >= lastEnd) {
          nonOverlapping.push(c);
          lastEnd = c.to;
        }
      }
      if (!nonOverlapping.length) return 0;
      view.dispatch({ changes: nonOverlapping });
      view.focus();
      return nonOverlapping.length;
    },
    registerBlockWidget(spec) {
      const dispose = blockWidgetRegistry.register(spec);
      if (trackCleanup) trackCleanup(dispose);
      return dispose;
    },
  };
}
