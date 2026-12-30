import { StateEffect, StateField } from "@codemirror/state";
import { Decoration, EditorView, ViewPlugin, WidgetType, keymap } from "@codemirror/view";

const setGhostSuggestionEffect = StateEffect.define();

class InlineGhostWidget extends WidgetType {
  constructor(text) {
    super();
    this.text = text;
  }

  eq(other) {
    return other.text === this.text;
  }

  toDOM() {
    const span = document.createElement("span");
    span.className = "cm-ghost-inline";
    span.setAttribute("aria-hidden", "true");
    span.textContent = this.text;
    return span;
  }
}

const ghostStateField = StateField.define({
  create: () => null, // { pos, suffix, inline }
  update(value, tr) {
    for (const e of tr.effects) {
      if (e.is(setGhostSuggestionEffect)) {
        return e.value;
      }
    }
    if (tr.docChanged || tr.selection) {
      return null;
    }
    return value;
  },
  provide: (field) =>
    EditorView.decorations.from(field, (val) => {
      if (!val || !val.suffix || !val.inline) return Decoration.none;
      return Decoration.set([
        Decoration.widget({
          widget: new InlineGhostWidget(val.suffix),
          side: 1,
        }).range(val.pos),
      ]);
    }),
});

function extractWordPrefixAtCursor(state) {
  const sel = state.selection.main;
  if (!sel.empty) return null;
  const pos = sel.head;
  const line = state.doc.lineAt(pos);
  const rel = pos - line.from;
  const text = line.text;

  // Strikte Wortende-Regel: direkt hinter dem Cursor muss Leerzeichen, Satzzeichen oder Zeilenende stehen!
  const afterChar = rel < text.length ? text[rel] : "";
  if (afterChar && /[\p{L}\p{N}_]/u.test(afterChar)) {
    return null;
  }

  let lo = rel;
  while (lo > 0 && /[\p{L}\-']/u.test(text[lo - 1])) {
    lo -= 1;
  }
  const prefix = text.slice(lo, rel).replace(/^[-']+/, "");
  if (!prefix || /[\s]/.test(prefix)) return null;

  const restOfLine = text.slice(rel).trim();
  const isAtLineEnd = restOfLine.length === 0;
  return { pos, prefix, isAtLineEnd };
}

/**
 * Hybrider Offline-Ghostwriter für CodeMirror 6 (Spec 022 §2.2):
 * - Fall A (Zeilen-/Absatzende): blasser Inline-Geistertext (`Decoration.widget`).
 * - Fall B (mitten im Text): winzige halbtransparente Vorschlags-Kapsel unter dem Cursor.
 * - Übernahme per `Tab`, keine Überlappung, kein Zeilen-Zucken.
 */
export function createGhostwriterExtension({
  isEnabled,
  getMinChars,
  getDebounceMs,
  suggestFn,
}) {
  let capsuleEl = null;

  function ensureCapsule() {
    if (!capsuleEl) {
      capsuleEl = document.createElement("div");
      capsuleEl.className = "cm-ghost-capsule";
      capsuleEl.setAttribute("aria-hidden", "true");
      capsuleEl.hidden = true;
      document.body.appendChild(capsuleEl);
    }
    return capsuleEl;
  }

  function hideCapsule() {
    if (capsuleEl) capsuleEl.hidden = true;
  }

  function showCapsuleAt(view, pos, suffix) {
    const coords = view.coordsAtPos(pos);
    if (!coords) {
      hideCapsule();
      return;
    }
    const el = ensureCapsule();
    el.innerHTML = "";
    const txt = document.createElement("span");
    txt.textContent = suffix;
    const hint = document.createElement("kbd");
    hint.textContent = "⇥";
    el.append(txt, hint);
    el.style.left = `${Math.max(8, Math.min(window.innerWidth - 180, coords.left))}px`;
    el.style.top = `${Math.min(window.innerHeight - 36, coords.bottom + 3)}px`;
    el.hidden = false;
  }

  const acceptKeymap = keymap.of([
    {
      key: "Tab",
      run(view) {
        const active = view.state.field(ghostStateField, false);
        if (!active || !active.suffix || active.pos !== view.state.selection.main.head) {
          return false;
        }
        hideCapsule();
        view.dispatch({
          changes: { from: active.pos, to: active.pos, insert: active.suffix },
          selection: { anchor: active.pos + active.suffix.length },
          effects: setGhostSuggestionEffect.of(null),
          userEvent: "input.ghostwriter",
        });
        return true;
      },
    },
  ]);

  const plugin = ViewPlugin.fromClass(
    class {
      constructor(view) {
        this.view = view;
        this.timer = null;
        this.reqToken = 0;
      }

      update(update) {
        if (update.docChanged || update.selectionSet) {
          hideCapsule();
          this.cancelPending();
          if (update.docChanged && isEnabled?.()) {
            this.schedule();
          }
        }
      }

      cancelPending() {
        this.reqToken += 1;
        if (this.timer) {
          clearTimeout(this.timer);
          this.timer = null;
        }
      }

      schedule() {
        const delay = Math.max(80, Number(getDebounceMs?.()) || 150);
        const token = ++this.reqToken;
        this.timer = setTimeout(async () => {
          if (token !== this.reqToken || !isEnabled?.()) return;
          const info = extractWordPrefixAtCursor(this.view.state);
          const minChars = Math.max(3, Number(getMinChars?.()) || 4);
          if (!info || info.prefix.length < minChars) {
            hideCapsule();
            return;
          }
          try {
            const suffix = await suggestFn?.(
              info.prefix,
              this.view.state.doc.toString(),
              minChars,
            );
            if (token !== this.reqToken || !suffix) return;
            const cur = extractWordPrefixAtCursor(this.view.state);
            if (!cur || cur.pos !== info.pos || cur.prefix !== info.prefix) return;

            this.view.dispatch({
              effects: setGhostSuggestionEffect.of({
                pos: info.pos,
                suffix,
                inline: info.isAtLineEnd,
              }),
            });
            if (!info.isAtLineEnd) {
              showCapsuleAt(this.view, info.pos, suffix);
            } else {
              hideCapsule();
            }
          } catch {
            hideCapsule();
          }
        }, delay);
      }

      destroy() {
        this.cancelPending();
        hideCapsule();
      }
    },
  );

  return [ghostStateField, acceptKeymap, plugin];
}
