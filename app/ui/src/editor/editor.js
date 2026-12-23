import { defaultKeymap, history, historyKeymap } from "@codemirror/commands";
import { EditorSelection, EditorState } from "@codemirror/state";
import { EditorView, keymap } from "@codemirror/view";

import {
  createBlockWidgetsExtension,
  refreshBlockWidgetsEffect,
} from "./blockWidgets.js";
import {
  createInteractiveCardsExtension,
  refreshInteractiveCardsEffect,
} from "./interactiveCards.js";
import { livePreviewPlugin } from "./livePreview.js";
import { createWhitelistPasteExtension, pastePlainText } from "./whitelistPaste.js";

function toggleInlineWrap(view, marker) {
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
  onChange,
  onSave,
  onOpen,
  onInsertImage,
  onLargeTablePaste,
}) {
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
      key: "Mod-Shift-v",
      preventDefault: true,
      run: (view) => {
        pastePlainText(view);
        return true;
      },
    },
  ]);

  const updateListener = EditorView.updateListener.of((update) => {
    if (update.docChanged && onChange) {
      onChange(update.state.doc.toString());
    }
  });

  const extensions = [
    history(),
    customKeys,
    keymap.of([...defaultKeymap, ...historyKeymap]),
    EditorView.lineWrapping,
    livePreviewPlugin,
    createWhitelistPasteExtension({ onLargeTablePaste }),
    updateListener,
  ];

  if (blockWidgetRegistry) {
    extensions.push(createBlockWidgetsExtension(blockWidgetRegistry));
  }
  if (cardContext) {
    extensions.push(createInteractiveCardsExtension(cardContext));
  }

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
    registerBlockWidget(spec) {
      const dispose = blockWidgetRegistry.register(spec);
      if (trackCleanup) trackCleanup(dispose);
      return dispose;
    },
  };
}
