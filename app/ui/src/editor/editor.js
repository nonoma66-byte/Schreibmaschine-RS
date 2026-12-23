import { defaultKeymap, history, historyKeymap } from "@codemirror/commands";
import { EditorSelection, EditorState } from "@codemirror/state";
import { EditorView, keymap } from "@codemirror/view";

import { livePreviewPlugin } from "./livePreview.js";
import { createWhitelistPasteExtension, pastePlainText } from "./whitelistPaste.js";

function toggleInlineWrap(view, marker) {
  const { state } = view;
  const tr = state.changeByRange((range) => {
    const selected = state.sliceDoc(range.from, range.to);
    const len = marker.length;

    // Auswahl ist bereits umschlossen -> Marker entfernen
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

    // Marker liegen direkt außerhalb der Auswahl -> entfernen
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

    // Neu umschließen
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
export function createProsaEditor({ parent, initialContent = "", onChange, onSave, onOpen }) {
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

  const state = EditorState.create({
    doc: initialContent,
    extensions: [
      history(),
      customKeys,
      keymap.of([...defaultKeymap, ...historyKeymap]),
      EditorView.lineWrapping,
      livePreviewPlugin,
      createWhitelistPasteExtension(),
      updateListener,
    ],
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
