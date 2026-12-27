import { StateEffect, StateField } from "@codemirror/state";
import { EditorView, ViewPlugin, hoverTooltip } from "@codemirror/view";

const setBibEntriesEffect = StateEffect.define();

const bibEntriesField = StateField.define({
  create() {
    return [];
  },
  update(value, tr) {
    for (const eff of tr.effects) {
      if (eff.is(setBibEntriesEffect)) return Array.isArray(eff.value) ? eff.value : [];
    }
    return value;
  },
});

export function setEditorBibEntries(view, entries) {
  if (!view) return;
  view.dispatch({ effects: setBibEntriesEffect.of(entries || []) });
}

function getField(entry, ...names) {
  if (!entry?.fields) return "";
  for (const name of names) {
    const target = name.toLowerCase().replace(/_/g, "-");
    const found = entry.fields.find(([k]) => k.toLowerCase().replace(/_/g, "-") === target);
    if (found && String(found[1] || "").trim()) return String(found[1]).trim();
  }
  return "";
}

function extractCiteKeyAt(lineText, posInLine) {
  // 1. `#cite(<key>...)`
  const citeRe = /#cite\(\s*<([A-Za-z0-9][A-Za-z0-9_:\-./]*)>/g;
  let m;
  while ((m = citeRe.exec(lineText)) !== null) {
    if (posInLine >= m.index && posInLine <= m.index + m[0].length) {
      return { key: m[1], from: m.index, to: m.index + m[0].length };
    }
  }
  // 2. `@key`
  const atRe = /@([A-Za-z0-9][A-Za-z0-9_:\-./]*)/g;
  while ((m = atRe.exec(lineText)) !== null) {
    const cleanKey = m[1].replace(/[.,;:]+$/, "");
    const end = m.index + 1 + cleanKey.length;
    if (posInLine >= m.index && posInLine <= end) {
      return { key: cleanKey, from: m.index, to: end };
    }
  }
  return null;
}

function findAtTrigger(state) {
  const sel = state.selection.main;
  if (!sel.empty) return null;
  const line = state.doc.lineAt(sel.head);
  const before = line.text.slice(0, sel.head - line.from);
  const m = before.match(/(?:^|[\s(\[„»«",;:])@([A-Za-z0-9_:\-]*)$/);
  if (!m) return null;
  const query = m[1];
  return {
    from: sel.head - query.length - 1,
    to: sel.head,
    query,
  };
}

/**
 * CodeMirror-6-Erweiterung für Quellen-Werkstatt (Spec 015):
 * - `@`-Autocomplete-Popup (Enter = `@key`, Shift+Enter = `#cite(<key>, supplement: [S. ])`)
 * - CSL-Hover-Tooltips über `@key` und `#cite(<key>...)`
 */
export function createBibCitationsExtension({ getPreviewFn = null } = {}) {
  const hoverExt = hoverTooltip((view, pos) => {
    const entries = view.state.field(bibEntriesField, false) || [];
    const line = view.state.doc.lineAt(pos);
    const hit = extractCiteKeyAt(line.text, pos - line.from);
    if (!hit) return null;

    const entry = entries.find((e) => e.key.toLowerCase() === hit.key.toLowerCase());
    if (!entry) {
      return {
        pos: line.from + hit.from,
        end: line.from + hit.to,
        above: true,
        create() {
          const dom = document.createElement("div");
          dom.className = "cm-bib-tooltip is-missing";
          dom.innerHTML = "";
          const strong = document.createElement("strong");
          strong.textContent = `@${hit.key}`;
          const info = document.createElement("div");
          info.textContent = "Schlüssel nicht in literatur.bib gefunden (oder Typst-Label).";
          dom.append(strong, info);
          return { dom };
        },
      };
    }

    return {
      pos: line.from + hit.from,
      end: line.from + hit.to,
      above: true,
      create() {
        const dom = document.createElement("div");
        dom.className = "cm-bib-tooltip";
        const head = document.createElement("div");
        head.className = "cm-bib-tooltip-head";
        head.textContent = `@${entry.key} (${entry.entry_type})`;
        const body = document.createElement("div");
        body.className = "cm-bib-tooltip-body";
        const author = getField(entry, "author", "editor");
        const title = getField(entry, "title");
        const year = getField(entry, "year", "date");
        const shorttitle = getField(entry, "shorttitle");
        body.textContent = [author, title, year].filter(Boolean).join(" — ") || entry.key;
        dom.append(head, body);
        if (shorttitle) {
          const st = document.createElement("div");
          st.className = "cm-bib-tooltip-sub";
          st.textContent = `Kurz: ${shorttitle}`;
          dom.append(st);
        }
        if (typeof getPreviewFn === "function") {
          Promise.resolve(getPreviewFn(entry))
            .then((res) => {
              if (!res || res.error) return;
              if (res.bib_entry_html) {
                body.innerHTML = res.bib_entry_html;
              } else if (res.bib_entry_text) {
                body.textContent = res.bib_entry_text;
              }
            })
            .catch(() => {});
        }
        return { dom };
      },
    };
  });

  const autocompletePlugin = ViewPlugin.fromClass(
    class {
      constructor(view) {
        this.view = view;
        this.popup = null;
        this.matches = [];
        this.activeIdx = 0;
        this.trigger = null;
        this.onKeyDownBound = (e) => this.handleKeyDown(e);
        this.onBlurBound = () => this.hide();
        view.dom.addEventListener("keydown", this.onKeyDownBound, true);
        view.dom.addEventListener("blur", this.onBlurBound);
      }

      destroy() {
        this.view.dom.removeEventListener("keydown", this.onKeyDownBound, true);
        this.view.dom.removeEventListener("blur", this.onBlurBound);
        this.hide();
      }

      update(update) {
        const entriesChanged = update.transactions.some((tr) =>
          tr.effects.some((eff) => eff.is(setBibEntriesEffect)),
        );
        if (update.docChanged || update.selectionSet || entriesChanged) {
          this.refresh();
        }
      }

      refresh() {
        const entries = this.view.state.field(bibEntriesField, false) || [];
        if (entries.length === 0) {
          this.hide();
          return;
        }
        const trig = findAtTrigger(this.view.state);
        if (!trig) {
          this.hide();
          return;
        }
        const q = trig.query.toLowerCase();
        const matches = entries
          .filter((e) => {
            if (!q) return true;
            const hay = [
              e.key,
              getField(e, "author", "editor"),
              getField(e, "title"),
              getField(e, "shorttitle"),
              getField(e, "year", "date"),
            ]
              .join(" ")
              .toLowerCase();
            return hay.includes(q);
          })
          .slice(0, 8);
        if (matches.length === 0) {
          this.hide();
          return;
        }
        this.trigger = trig;
        this.matches = matches;
        this.activeIdx = Math.min(this.activeIdx, matches.length - 1);
        this.render();
      }

      applySelection(entry, asCite = false) {
        if (!this.trigger || !entry) return;
        const insert = asCite ? `#cite(<${entry.key}>, supplement: [S. ])` : `@${entry.key}`;
        const cursorPos = asCite
          ? this.trigger.from + insert.length - 2
          : this.trigger.from + insert.length;
        this.view.dispatch({
          changes: { from: this.trigger.from, to: this.trigger.to, insert },
          selection: { anchor: cursorPos },
        });
        this.hide();
        this.view.focus();
      }

      handleKeyDown(event) {
        if (!this.popup || this.matches.length === 0) return;
        if (event.key === "ArrowDown") {
          event.preventDefault();
          event.stopPropagation();
          this.activeIdx = (this.activeIdx + 1) % this.matches.length;
          this.render();
        } else if (event.key === "ArrowUp") {
          event.preventDefault();
          event.stopPropagation();
          this.activeIdx = (this.activeIdx - 1 + this.matches.length) % this.matches.length;
          this.render();
        } else if (event.key === "Enter" || event.key === "Tab") {
          event.preventDefault();
          event.stopPropagation();
          this.applySelection(this.matches[this.activeIdx], event.shiftKey);
        } else if (event.key === "Escape") {
          event.preventDefault();
          event.stopPropagation();
          this.hide();
        }
      }

      render() {
        if (!this.popup) {
          this.popup = document.createElement("div");
          this.popup.className = "cm-bib-ac";
          this.popup.setAttribute("role", "listbox");
          document.body.appendChild(this.popup);
        }
        this.popup.innerHTML = "";
        this.matches.forEach((entry, idx) => {
          const item = document.createElement("button");
          item.type = "button";
          item.className = "cm-bib-ac-item";
          if (idx === this.activeIdx) item.classList.add("is-active");
          const top = document.createElement("div");
          top.className = "cm-bib-ac-key";
          top.textContent = `@${entry.key}`;
          const sub = document.createElement("div");
          sub.className = "cm-bib-ac-meta";
          const author = getField(entry, "author", "editor");
          const title = getField(entry, "shorttitle", "title");
          const year = getField(entry, "year", "date");
          sub.textContent = [author, year, title].filter(Boolean).join(" · ");
          item.append(top, sub);
          item.addEventListener("mousedown", (e) => {
            e.preventDefault();
            e.stopPropagation();
            this.applySelection(entry, e.shiftKey);
          });
          this.popup.append(item);
        });

        const coords = this.view.coordsAtPos(this.trigger.to);
        if (coords) {
          const left = Math.max(8, Math.min(window.innerWidth - 340, coords.left));
          const top = Math.min(window.innerHeight - 240, coords.bottom + 4);
          this.popup.style.left = `${left}px`;
          this.popup.style.top = `${top}px`;
        }
      }

      hide() {
        if (this.popup) {
          this.popup.remove();
          this.popup = null;
        }
        this.matches = [];
        this.trigger = null;
        this.activeIdx = 0;
      }
    },
  );

  return [bibEntriesField, hoverExt, autocompletePlugin];
}
