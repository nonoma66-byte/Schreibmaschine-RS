import { StateEffect, StateField } from "@codemirror/state";
import { Decoration, EditorView, ViewPlugin, WidgetType } from "@codemirror/view";

export const setFootnoteOffsetEffect = StateEffect.define();

export const footnoteOffsetField = StateField.define({
  create() {
    return 0;
  },
  update(value, tr) {
    for (const eff of tr.effects) {
      if (eff.is(setFootnoteOffsetEffect)) {
        return Math.max(0, Number(eff.value) || 0);
      }
    }
    return value;
  },
});

function buildFenceMask(text) {
  const ranges = [];
  const fenceRe = /^```/gm;
  let open = -1;
  let m;
  while ((m = fenceRe.exec(text)) !== null) {
    if (open === -1) open = m.index;
    else {
      ranges.push([open, m.index + 3]);
      open = -1;
    }
  }
  if (open !== -1) ranges.push([open, text.length]);
  return ranges;
}

function isInsideRanges(pos, ranges) {
  for (const [s, e] of ranges) {
    if (pos >= s && pos < e) return true;
  }
  return false;
}

function isInLineComment(text, pos) {
  const lineStart = text.lastIndexOf("\n", pos - 1) + 1;
  const prefix = text.slice(lineStart, pos);
  return prefix.includes("//");
}

function findMatchingBracket(text, openIndex) {
  let depth = 0;
  let escaped = false;
  for (let i = openIndex; i < text.length; i += 1) {
    const ch = text[i];
    if (escaped) {
      escaped = false;
      continue;
    }
    if (ch === "\\") {
      escaped = true;
      continue;
    }
    if (ch === "[") depth += 1;
    else if (ch === "]") {
      depth -= 1;
      if (depth === 0) return i;
    }
  }
  return -1;
}

function findMatchingParen(text, openIndex) {
  let depth = 0;
  let inString = false;
  let escaped = false;
  for (let i = openIndex; i < text.length; i += 1) {
    const ch = text[i];
    if (inString) {
      if (escaped) escaped = false;
      else if (ch === "\\") escaped = true;
      else if (ch === '"') inString = false;
      continue;
    }
    if (ch === '"') inString = true;
    else if (ch === "(") depth += 1;
    else if (ch === ")") {
      depth -= 1;
      if (depth === 0) return i;
    }
  }
  return -1;
}

/**
 * Scannt alle `#footnote[...]` im Dokument (unterstützt verschachtelte Klammern).
 */
export function scanFootnotes(text) {
  const out = [];
  if (!text || !text.includes("#footnote[")) return out;
  const fences = buildFenceMask(text);
  const re = /#footnote\[/g;
  let m;
  let idx = 1;
  while ((m = re.exec(text)) !== null) {
    const start = m.index;
    if (isInsideRanges(start, fences) || isInLineComment(text, start)) continue;
    const open = start + "#footnote".length;
    const close = findMatchingBracket(text, open);
    if (close === -1) continue;
    out.push({
      index: idx,
      from: start,
      to: close + 1,
      bodyFrom: open + 1,
      bodyTo: close,
      body: text.slice(open + 1, close),
    });
    idx += 1;
    re.lastIndex = close + 1;
  }
  return out;
}

/**
 * Scannt `#reg(...)`, `#reg[...]` und `#reg(...)[...]`.
 */
export function scanRegisterEntries(text) {
  const out = [];
  if (!text || !text.includes("#reg")) return out;
  const fences = buildFenceMask(text);
  const re = /#reg(?=[(\[])/g;
  let m;
  while ((m = re.exec(text)) !== null) {
    const start = m.index;
    if (isInsideRanges(start, fences) || isInLineComment(text, start)) continue;
    let cursor = start + 4;
    let term = "";
    let art = "stichwort";
    let unter = "";
    let hasTrailingBracket = false;
    let end = cursor;

    if (text[cursor] === "(") {
      const closeP = findMatchingParen(text, cursor);
      if (closeP === -1) continue;
      const args = text.slice(cursor + 1, closeP);
      const firstStr = args.match(/^\s*"((?:\\.|[^"\\])*)"/);
      if (firstStr) term = firstStr[1].replace(/\\"/g, '"');
      const artM = args.match(/\bart\s*:\s*"((?:\\.|[^"\\])*)"/);
      if (artM) art = artM[1];
      const unterM = args.match(/\bunter\s*:\s*"((?:\\.|[^"\\])*)"/);
      if (unterM) unter = unterM[1];
      end = closeP + 1;
      if (text[end] === "[") {
        const closeB = findMatchingBracket(text, end);
        if (closeB !== -1) {
          hasTrailingBracket = true;
          end = closeB + 1;
        }
      }
    } else if (text[cursor] === "[") {
      const closeB = findMatchingBracket(text, cursor);
      if (closeB === -1) continue;
      term = text.slice(cursor + 1, closeB);
      hasTrailingBracket = true;
      end = closeB + 1;
    } else {
      continue;
    }

    out.push({ from: start, to: end, term, art, unter, hasTrailingBracket });
    re.lastIndex = end;
  }
  return out;
}

function selectionTouches(selection, from, to) {
  for (const r of selection.ranges) {
    if (r.to >= from && r.from <= to) return true;
  }
  return false;
}

let activePopoverEl = null;

function closeFootnotePopover() {
  if (activePopoverEl) {
    activePopoverEl.remove();
    activePopoverEl = null;
  }
}

function openFootnotePopover(view, fnEntry, displayNum, onOpenApparatus) {
  closeFootnotePopover();
  const pop = document.createElement("div");
  pop.className = "sm-fn-popover";
  pop.setAttribute("role", "dialog");
  pop.setAttribute("aria-label", `Fußnote ${displayNum} bearbeiten`);

  const head = document.createElement("div");
  head.className = "sm-fn-popover-head";
  const title = document.createElement("strong");
  title.textContent = `Fußnote ${displayNum}`;
  const btnRaw = document.createElement("button");
  btnRaw.type = "button";
  btnRaw.className = "sm-card-btn";
  btnRaw.textContent = "</>";
  btnRaw.title = "Rohtext im Editor anzeigen";
  btnRaw.addEventListener("click", () => {
    closeFootnotePopover();
    view.dispatch({
      selection: { anchor: fnEntry.bodyFrom, head: fnEntry.bodyTo },
      effects: EditorView.scrollIntoView(fnEntry.bodyFrom, { y: "center" }),
    });
    view.focus();
  });
  const btnApp = document.createElement("button");
  btnApp.type = "button";
  btnApp.className = "sm-card-btn";
  btnApp.textContent = "Apparat";
  btnApp.title = "Fußnoten-Apparat öffnen (Strg+Alt+F)";
  btnApp.addEventListener("click", () => {
    closeFootnotePopover();
    onOpenApparatus?.(fnEntry.index);
  });
  const headActions = document.createElement("div");
  headActions.className = "sm-fn-popover-head-actions";
  headActions.append(btnRaw, btnApp);
  head.append(title, headActions);

  const textarea = document.createElement("textarea");
  textarea.className = "field-control sm-fn-popover-text";
  textarea.rows = 3;
  textarea.value = fnEntry.body;

  const actions = document.createElement("div");
  actions.className = "sm-fn-popover-actions";
  const btnDel = document.createElement("button");
  btnDel.type = "button";
  btnDel.className = "btn btn-danger sm-btn";
  btnDel.textContent = "Löschen";
  btnDel.addEventListener("click", () => {
    closeFootnotePopover();
    view.dispatch({ changes: { from: fnEntry.from, to: fnEntry.to, insert: "" } });
    view.focus();
  });

  const btnCancel = document.createElement("button");
  btnCancel.type = "button";
  btnCancel.className = "btn sm-btn";
  btnCancel.textContent = "Abbrechen";
  btnCancel.addEventListener("click", () => {
    closeFootnotePopover();
    view.focus();
  });

  const btnSave = document.createElement("button");
  btnSave.type = "button";
  btnSave.className = "btn btn-primary sm-btn";
  btnSave.textContent = "Übernehmen";
  btnSave.addEventListener("click", () => {
    const next = textarea.value;
    closeFootnotePopover();
    view.dispatch({
      changes: { from: fnEntry.bodyFrom, to: fnEntry.bodyTo, insert: next },
    });
    view.focus();
  });

  actions.append(btnDel, btnCancel, btnSave);
  pop.append(head, textarea, actions);
  document.body.append(pop);
  activePopoverEl = pop;

  try {
    const coords = view.coordsAtPos(fnEntry.from);
    if (coords) {
      const left = Math.max(12, Math.min(window.innerWidth - 360, coords.left));
      const top = Math.max(12, Math.min(window.innerHeight - 220, coords.bottom + 6));
      pop.style.left = `${left}px`;
      pop.style.top = `${top}px`;
    }
  } catch {
    pop.style.left = "50%";
    pop.style.top = "30%";
  }

  textarea.focus();
  textarea.addEventListener("keydown", (e) => {
    if (e.key === "Escape") {
      e.preventDefault();
      closeFootnotePopover();
      view.focus();
    } else if ((e.ctrlKey || e.metaKey) && e.key === "Enter") {
      e.preventDefault();
      btnSave.click();
    }
  });
}

document.addEventListener("mousedown", (e) => {
  if (activePopoverEl && !activePopoverEl.contains(e.target) && !e.target.closest(".cm-fn-badge")) {
    closeFootnotePopover();
  }
});

class FootnoteBadgeWidget extends WidgetType {
  constructor(entry, displayNum, onOpenApparatus) {
    super();
    this.entry = entry;
    this.displayNum = displayNum;
    this.onOpenApparatus = onOpenApparatus;
  }

  eq(other) {
    return (
      other instanceof FootnoteBadgeWidget &&
      other.displayNum === this.displayNum &&
      other.entry.from === this.entry.from &&
      other.entry.body === this.entry.body
    );
  }

  toDOM(view) {
    const sup = document.createElement("button");
    sup.type = "button";
    sup.className = "cm-fn-badge";
    sup.textContent = String(this.displayNum);
    const preview = this.entry.body.replace(/\s+/g, " ").trim().slice(0, 90);
    sup.title = `Fußnote ${this.displayNum}: ${preview || "(leer)"} — Klick zum Bearbeiten`;
    sup.addEventListener("mousedown", (e) => {
      e.preventDefault();
      e.stopPropagation();
    });
    sup.addEventListener("click", (e) => {
      e.preventDefault();
      e.stopPropagation();
      openFootnotePopover(view, this.entry, this.displayNum, this.onOpenApparatus);
    });
    return sup;
  }

  ignoreEvent() {
    return true;
  }
}

class RegisterBadgeWidget extends WidgetType {
  constructor(entry) {
    super();
    this.entry = entry;
  }

  eq(other) {
    return (
      other instanceof RegisterBadgeWidget &&
      other.entry.from === this.entry.from &&
      other.entry.term === this.entry.term &&
      other.entry.art === this.entry.art &&
      other.entry.unter === this.entry.unter
    );
  }

  toDOM(view) {
    const chip = document.createElement("span");
    chip.className = "cm-reg-badge";
    const sub = this.entry.unter ? ` › ${this.entry.unter}` : "";
    chip.textContent = this.entry.hasTrailingBracket
      ? `§ ${this.entry.art}`
      : `§ ${this.entry.term}${sub}`;
    chip.title = `Register (${this.entry.art}): ${this.entry.term}${sub} — Klick zum Bearbeiten`;
    chip.addEventListener("mousedown", (e) => {
      e.preventDefault();
      e.stopPropagation();
      view.dispatch({ selection: { anchor: this.entry.from + 5 } });
      view.focus();
    });
    return chip;
  }

  ignoreEvent() {
    return true;
  }
}

class BlockPillWidget extends WidgetType {
  constructor(label, jumpPos) {
    super();
    this.label = label;
    this.jumpPos = jumpPos;
  }

  eq(other) {
    return other instanceof BlockPillWidget && other.label === this.label && other.jumpPos === this.jumpPos;
  }

  toDOM(view) {
    const el = document.createElement("span");
    el.className = "cm-block-pill";
    el.textContent = this.label;
    el.addEventListener("mousedown", (e) => {
      e.preventDefault();
      e.stopPropagation();
      view.dispatch({ selection: { anchor: this.jumpPos } });
      view.focus();
    });
    return el;
  }

  ignoreEvent() {
    return true;
  }
}

/**
 * Scannt `#anker("ID")` (Spec 014).
 */
export function scanAnkers(text) {
  const out = [];
  if (!text || !text.includes("#anker(")) return out;
  const fences = buildFenceMask(text);
  const re = /#anker\(\s*"([^"]+)"\s*\)/g;
  let m;
  while ((m = re.exec(text)) !== null) {
    const start = m.index;
    if (isInsideRanges(start, fences) || isInLineComment(text, start)) continue;
    out.push({ from: start, to: start + m[0].length, id: m[1].trim() });
  }
  return out;
}

class AnkerPinWidget extends WidgetType {
  constructor(id, title, jumpPos) {
    super();
    this.id = id;
    this.title = title;
    this.jumpPos = jumpPos;
  }

  eq(other) {
    return (
      other instanceof AnkerPinWidget &&
      other.id === this.id &&
      other.title === this.title &&
      other.jumpPos === this.jumpPos
    );
  }

  toDOM(view) {
    const pin = document.createElement("span");
    pin.className = "cm-anker-badge";
    pin.textContent = "📌";
    pin.title = this.title ? `Anker: ${this.title} (${this.id})` : `Anker: ${this.id}`;
    pin.addEventListener("mousedown", (e) => {
      e.preventDefault();
      e.stopPropagation();
      view.dispatch({ selection: { anchor: this.jumpPos } });
      view.focus();
    });
    return pin;
  }

  ignoreEvent() {
    return true;
  }
}

function buildBookProsaDecorations(view, onOpenApparatus, getTaxoTitleById) {
  const doc = view.state.doc;
  const sel = view.state.selection;
  const text = doc.toString();
  const offset = view.state.field(footnoteOffsetField, false) || 0;
  const items = [];

  // 1. Fußnoten als kompakte Live-Zahlen
  const footnotes = scanFootnotes(text);
  for (const fn of footnotes) {
    if (!selectionTouches(sel, fn.from, fn.to)) {
      items.push({
        from: fn.from,
        to: fn.to,
        deco: Decoration.replace({
          widget: new FootnoteBadgeWidget(fn, fn.index + offset, onOpenApparatus),
        }),
      });
    }
  }

  // 2. Register-Badges (#reg(...) / #reg[...])
  const regs = scanRegisterEntries(text);
  for (const r of regs) {
    if (!selectionTouches(sel, r.from, r.to)) {
      if (r.hasTrailingBracket) {
        // Kompakter Tag direkt nach dem sichtbaren Inhalt oder statt Syntax
        items.push({
          from: r.from,
          to: r.to,
          deco: Decoration.replace({
            widget: new RegisterBadgeWidget(r),
          }),
        });
      } else {
        items.push({
          from: r.from,
          to: r.to,
          deco: Decoration.replace({
            widget: new RegisterBadgeWidget(r),
          }),
        });
      }
    }
  }

  // 2b. Unsichtbare TaxoLang-Anker (#anker("ID")) als winzige Stecknadel
  const ankers = scanAnkers(text);
  for (const a of ankers) {
    if (!selectionTouches(sel, a.from, a.to)) {
      const label = getTaxoTitleById ? getTaxoTitleById(a.id) : "";
      items.push({
        from: a.from,
        to: a.to,
        deco: Decoration.replace({
          widget: new AnkerPinWidget(a.id, label || "", a.from + 7),
        }),
      });
    }
  }

  // 3. #ohne-einzug[...] & #einzug(stufe: N)[...]
  for (const { from, to } of view.visibleRanges) {
    let pos = from;
    while (pos <= to) {
      const line = doc.lineAt(pos);
      const t = line.text;
      const lineActive = selectionTouches(sel, line.from, line.to);

      const infoboxMatch = t.match(/^\s*#infobox(?:\(([^)]*)\))?\[\s*$/);
      if (infoboxMatch && !lineActive) {
        const rawArgs = infoboxMatch[1] || "";
        const titelMatch = rawArgs.match(/titel\s*:\s*"([^"]*)"/);
        const varMatch = rawArgs.match(/variante\s*:\s*"([^"]*)"/);
        const label = titelMatch?.[1]
          ? `Infobox: ${titelMatch[1]}`
          : varMatch?.[1]
            ? `Infobox (${varMatch[1]})`
            : "Infobox";
        items.push({
          from: line.from,
          to: line.to,
          deco: Decoration.replace({
            widget: new BlockPillWidget(label, line.from),
          }),
        });
      }

      const indentMatch = t.match(/^\s*#einzug(?:\(\s*stufe\s*:\s*(\d+)\s*\))?\[(.*)\]?\s*$/);
      if (indentMatch) {
        const level = Math.max(1, Math.min(4, parseInt(indentMatch[1] || "1", 10)));
        items.push({
          from: line.from,
          to: line.from,
          deco: Decoration.line({ class: `cm-einzug-line cm-einzug-lvl-${level}` }),
        });
        if (!lineActive) {
          const openIdx = t.indexOf("[");
          const closeIdx = t.lastIndexOf("]");
          if (openIdx !== -1 && closeIdx > openIdx) {
            items.push({
              from: line.from,
              to: line.from + openIdx + 1,
              deco: Decoration.replace({}),
            });
            items.push({
              from: line.from + closeIdx,
              to: line.from + closeIdx + 1,
              deco: Decoration.replace({}),
            });
          }
        }
      } else if (/^\s*#ohne-einzug\[\s*$/.test(t) && !lineActive) {
        items.push({
          from: line.from,
          to: line.to,
          deco: Decoration.replace({
            widget: new BlockPillWidget("Ohne Einzug", line.from),
          }),
        });
      }

      if (line.to >= to) break;
      pos = line.to + 1;
    }
  }

  items.sort((a, b) => a.from - b.from || a.to - b.to);
  const ranges = items.map((it) =>
    it.from === it.to ? it.deco.range(it.from) : it.deco.range(it.from, it.to),
  );
  return Decoration.set(ranges, true);
}

/**
 * Komfort-Eingabe: `> ` am Zeilenanfang wird zu `#einzug[]`, `>> ` zu `#einzug(stufe: 2)[]`.
 * Ein zusätzliches `>` direkt vor `#einzug[` erhöht die Stufe.
 */
function createIndentInputHandler() {
  return EditorView.inputHandler.of((view, from, to, text) => {
    if (from !== to) return false;
    const line = view.state.doc.lineAt(from);
    const before = line.text.slice(0, from - line.from);

    if (text === " " && /^(>+)$/.test(before)) {
      const level = Math.min(4, before.length);
      const insert = level === 1 ? "#einzug[]" : `#einzug(stufe: ${level})[]`;
      view.dispatch({
        changes: { from: line.from, to: from, insert },
        selection: { anchor: line.from + insert.length - 1 },
      });
      return true;
    }

    if (text === ">" && from === line.from) {
      const existing = line.text.match(/^#einzug(?:\(\s*stufe\s*:\s*(\d+)\s*\))?\[/);
      if (existing) {
        const nextLvl = Math.min(4, (parseInt(existing[1] || "1", 10) || 1) + 1);
        const replacement = `#einzug(stufe: ${nextLvl})[`;
        view.dispatch({
          changes: { from: line.from, to: line.from + existing[0].length, insert: replacement },
          selection: { anchor: line.from + replacement.length },
        });
        return true;
      }
    }

    return false;
  });
}

export function createBookProsaExtension({
  onOpenApparatus = null,
  getTaxoTitleById = null,
} = {}) {
  const plugin = ViewPlugin.fromClass(
    class {
      constructor(view) {
        this.decorations = buildBookProsaDecorations(view, onOpenApparatus, getTaxoTitleById);
      }

      update(update) {
        const offsetChanged = update.transactions.some((tr) =>
          tr.effects.some((e) => e.is(setFootnoteOffsetEffect)),
        );
        if (update.docChanged || update.viewportChanged || update.selectionSet || offsetChanged) {
          this.decorations = buildBookProsaDecorations(
            update.view,
            onOpenApparatus,
            getTaxoTitleById,
          );
        }
      }
    },
    {
      decorations: (p) => p.decorations,
    },
  );

  return [footnoteOffsetField, createIndentInputHandler(), plugin];
}
