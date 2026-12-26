import { EditorSelection } from "@codemirror/state";
import { ViewPlugin } from "@codemirror/view";

const SIZE_OPTIONS = [
  "tiny",
  "scriptsize",
  "footnotesize",
  "small",
  "large",
  "Large",
  "LARGE",
  "huge",
  "Huge",
];

const SIZE_PATTERN = SIZE_OPTIONS.join("|");
const SIZE_WRAP_RE = new RegExp(`^#(${SIZE_PATTERN})\\[([\\s\\S]*)\\]$`);

function applyHeading(view, level) {
  const { state } = view;
  const main = state.selection.main;
  const startLine = state.doc.lineAt(main.from).number;
  const endLine = state.doc.lineAt(main.to).number;
  const changes = [];
  const prefix = level > 0 ? `${"=".repeat(level)} ` : "";

  for (let ln = startLine; ln <= endLine; ln += 1) {
    const line = state.doc.line(ln);
    const m = line.text.match(/^=+\s+/);
    if (m) {
      changes.push({ from: line.from, to: line.from + m[0].length, insert: prefix });
    } else if (prefix) {
      changes.push({ from: line.from, to: line.from, insert: prefix });
    }
  }

  if (changes.length > 0) {
    view.dispatch({ changes });
  }
  view.focus();
}

function toggleWrap(view, open, close) {
  const { state } = view;
  const tr = state.changeByRange((range) => {
    const selected = state.sliceDoc(range.from, range.to);
    if (
      selected.length >= open.length + close.length &&
      selected.startsWith(open) &&
      selected.endsWith(close)
    ) {
      const inner = selected.slice(open.length, selected.length - close.length);
      return {
        changes: { from: range.from, to: range.to, insert: inner },
        range: EditorSelection.range(range.from, range.from + inner.length),
      };
    }

    const before = state.sliceDoc(Math.max(0, range.from - open.length), range.from);
    const after = state.sliceDoc(range.to, Math.min(state.doc.length, range.to + close.length));
    if (before === open && after === close) {
      return {
        changes: [
          { from: range.from - open.length, to: range.from, insert: "" },
          { from: range.to, to: range.to + close.length, insert: "" },
        ],
        range: EditorSelection.range(range.from - open.length, range.to - open.length),
      };
    }

    const wrapped = `${open}${selected}${close}`;
    return {
      changes: { from: range.from, to: range.to, insert: wrapped },
      range: EditorSelection.range(range.from + open.length, range.from + open.length + selected.length),
    };
  });
  view.dispatch(tr);
  view.focus();
}

function applySize(view, sizeName) {
  const { state } = view;
  const tr = state.changeByRange((range) => {
    const selected = state.sliceDoc(range.from, range.to);
    const m = selected.match(SIZE_WRAP_RE);
    const inner = m ? m[2] : selected;

    if (!sizeName || sizeName === "normal") {
      return {
        changes: { from: range.from, to: range.to, insert: inner },
        range: EditorSelection.range(range.from, range.from + inner.length),
      };
    }

    const open = `#${sizeName}[`;
    const close = "]";
    const wrapped = `${open}${inner}${close}`;
    return {
      changes: { from: range.from, to: range.to, insert: wrapped },
      range: EditorSelection.range(range.from, range.from + wrapped.length),
    };
  });
  view.dispatch(tr);
  view.focus();
}

function createToolbarDom(view) {
  const bar = document.createElement("div");
  bar.className = "floating-toolbar";
  bar.setAttribute("role", "toolbar");
  bar.setAttribute("aria-label", "Auswahl formatieren");
  bar.hidden = true;

  const mkBtn = (label, title, onClick, className = "") => {
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = `ft-btn ${className}`.trim();
    btn.textContent = label;
    btn.title = title;
    btn.addEventListener("mousedown", (e) => {
      e.preventDefault();
    });
    btn.addEventListener("click", (e) => {
      e.preventDefault();
      e.stopPropagation();
      onClick();
    });
    return btn;
  };

  const sep = () => {
    const s = document.createElement("span");
    s.className = "ft-sep";
    return s;
  };

  bar.append(
    mkBtn("H1", "Überschrift 1 (= )", () => applyHeading(view, 1)),
    mkBtn("H2", "Überschrift 2 (== )", () => applyHeading(view, 2)),
    mkBtn("H3", "Überschrift 3 (=== )", () => applyHeading(view, 3)),
    mkBtn("H4", "Überschrift 4 (==== )", () => applyHeading(view, 4)),
    mkBtn("¶", "Überschrift entfernen", () => applyHeading(view, 0)),
    sep(),
    mkBtn("B", "Fett (*…*)", () => toggleWrap(view, "*", "*"), "ft-bold"),
    mkBtn("I", "Kursiv (_…_)", () => toggleWrap(view, "_", "_"), "ft-italic"),
    mkBtn("U", "Unterstrichen (#underline[…])", () => toggleWrap(view, "#underline[", "]"), "ft-underline"),
    mkBtn("S", "Durchgestrichen (#strike[…])", () => toggleWrap(view, "#strike[", "]"), "ft-strike"),
    mkBtn("Kap", "Kapitälchen (#smallcaps[…])", () => toggleWrap(view, "#smallcaps[", "]")),
    mkBtn("Gesp", "Gesperrt (#gesperrt[…])", () => toggleWrap(view, "#gesperrt[", "]")),
    sep(),
  );

  const select = document.createElement("select");
  select.className = "ft-select";
  select.title = "Relative Schriftgröße";
  const placeholder = document.createElement("option");
  placeholder.value = "";
  placeholder.textContent = "Größe";
  select.append(placeholder);
  const normalOpt = document.createElement("option");
  normalOpt.value = "normal";
  normalOpt.textContent = "Normal";
  select.append(normalOpt);
  for (const name of SIZE_OPTIONS) {
    const opt = document.createElement("option");
    opt.value = name;
    opt.textContent = name;
    select.append(opt);
  }
  select.addEventListener("change", () => {
    const val = select.value;
    select.value = "";
    if (val) applySize(view, val);
  });
  bar.append(select);

  return { bar, select };
}

/**
 * Schwebende Auswahl-Leiste (nur bei aktiver Textmarkierung im fokussierten Editor).
 */
export function createFloatingToolbarExtension() {
  return ViewPlugin.fromClass(
    class {
      constructor(view) {
        this.view = view;
        this.dismissed = false;
        const { bar, select } = createToolbarDom(view);
        this.bar = bar;
        this.select = select;
        document.body.appendChild(this.bar);

        this.onKeyDown = (e) => {
          if (e.key === "Escape" && !this.bar.hidden) {
            this.dismissed = true;
            this.hide();
          }
        };
        this.onPointerDown = (e) => {
          if (!this.bar.hidden && !this.bar.contains(e.target) && !this.view.dom.contains(e.target)) {
            this.hide();
          }
        };
        this.onScroll = () => {
          if (!this.bar.hidden) this.position();
        };

        document.addEventListener("keydown", this.onKeyDown);
        document.addEventListener("mousedown", this.onPointerDown);
        document.addEventListener("scroll", this.onScroll, true);
        window.addEventListener("resize", this.onScroll);
      }

      update(update) {
        if (update.docChanged) {
          this.dismissed = false;
        }
        if (update.selectionSet) {
          this.dismissed = false;
        }
        if (!update.view.hasFocus && document.activeElement !== this.select) {
          this.hide();
          return;
        }
        const main = update.state.selection.main;
        if (main.empty || this.dismissed) {
          this.hide();
          return;
        }
        if (update.selectionSet || update.docChanged || update.geometryChanged || update.focusChanged) {
          this.position();
        }
      }

      position() {
        const main = this.view.state.selection.main;
        if (main.empty) {
          this.hide();
          return;
        }
        let startCoords;
        let endCoords;
        try {
          startCoords = this.view.coordsAtPos(main.from);
          endCoords = this.view.coordsAtPos(main.to);
        } catch {
          this.hide();
          return;
        }
        if (!startCoords || !endCoords) {
          this.hide();
          return;
        }

        this.bar.hidden = false;
        const rect = this.bar.getBoundingClientRect();
        const midX = (startCoords.left + endCoords.right) / 2;
        const clampedLeft = Math.max(8, Math.min(window.innerWidth - rect.width - 8, midX - rect.width / 2));
        let top = startCoords.top - rect.height - 10;
        if (top < 8) {
          top = endCoords.bottom + 10;
        }
        top = Math.max(8, Math.min(window.innerHeight - rect.height - 8, top));

        this.bar.style.left = `${Math.round(clampedLeft)}px`;
        this.bar.style.top = `${Math.round(top)}px`;
      }

      hide() {
        this.bar.hidden = true;
      }

      destroy() {
        document.removeEventListener("keydown", this.onKeyDown);
        document.removeEventListener("mousedown", this.onPointerDown);
        document.removeEventListener("scroll", this.onScroll, true);
        window.removeEventListener("resize", this.onScroll);
        this.bar.remove();
      }
    },
  );
}
