import { EditorSelection, StateEffect, StateField } from "@codemirror/state";
import { Decoration, EditorView, WidgetType } from "@codemirror/view";

export const setSpellErrorsEffect = StateEffect.define();
export const setFillerHighlightsEffect = StateEffect.define();
export const refreshLektoratMarksEffect = StateEffect.define();

const MARK_KINDS = new Set(["ins", "del", "sub", "mark", "notiz"]);

const PRIO_LABELS = {
  hoch: "Hoch",
  mittel: "Mittel",
  info: "Info",
};

function findMatchingDelim(text, openIdx, openCh, closeCh) {
  let depth = 0;
  let inString = false;
  let escaped = false;
  for (let i = openIdx; i < text.length; i += 1) {
    const ch = text[i];
    if (inString) {
      if (escaped) {
        escaped = false;
      } else if (ch === "\\") {
        escaped = true;
      } else if (ch === '"') {
        inString = false;
      }
      continue;
    }
    if (ch === '"') {
      inString = true;
      continue;
    }
    if (ch === openCh) depth += 1;
    else if (ch === closeCh) {
      depth -= 1;
      if (depth === 0) return i;
    }
  }
  return -1;
}

function unquote(raw) {
  const t = String(raw || "").trim();
  if (t.startsWith('"') && t.endsWith('"') && t.length >= 2) {
    return t.slice(1, -1).replace(/\\"/g, '"').replace(/\\\\/g, "\\");
  }
  return t;
}

function quoteTypst(str) {
  return `"${String(str ?? "").replace(/\\/g, "\\\\").replace(/"/g, '\\"')}"`;
}

function parseMarkAttrs(rawAttrs) {
  const attrs = { prio: "mittel", notiz: "", erledigt: false, autor: "" };
  if (!rawAttrs) return attrs;
  const re = /([a-zA-Z_][a-zA-Z0-9_-]*)\s*:\s*("(?:\\.|[^"\\])*"|true|false|[A-Za-z0-9_-]+)/g;
  let m;
  while ((m = re.exec(rawAttrs)) !== null) {
    const key = m[1];
    const val = m[2];
    if (key === "prio") {
      const p = unquote(val);
      if (p === "hoch" || p === "mittel" || p === "info") attrs.prio = p;
    } else if (key === "notiz") {
      attrs.notiz = unquote(val);
    } else if (key === "erledigt") {
      attrs.erledigt = val === "true";
    } else if (key === "autor") {
      attrs.autor = unquote(val);
    }
  }
  return attrs;
}

function formatMarkAttrs(attrs, includeNotiz = true) {
  const parts = [];
  if (attrs.prio && attrs.prio !== "mittel") {
    parts.push(`prio: ${quoteTypst(attrs.prio)}`);
  }
  if (includeNotiz && attrs.notiz) {
    parts.push(`notiz: ${quoteTypst(attrs.notiz)}`);
  }
  if (attrs.erledigt) {
    parts.push("erledigt: true");
  }
  if (attrs.autor) {
    parts.push(`autor: ${quoteTypst(attrs.autor)}`);
  }
  return parts.length > 0 ? `(${parts.join(", ")})` : "";
}

function lineNumberAt(text, pos) {
  let line = 1;
  for (let i = 0; i < pos && i < text.length; i += 1) {
    if (text.charCodeAt(i) === 10) line += 1;
  }
  return line;
}

/**
 * Scannt alle Prosa-Typst-Korrekturmarkierungen (#ins, #del, #sub, #mark, #notiz).
 * Überspringt Codeblöcke und Zeilenkommentare.
 */
export function scanCorrectionMarks(text) {
  const src = String(text || "");
  const marks = [];
  const len = src.length;
  let i = 0;

  while (i < len) {
    // Raw-Block / Inline-Raw überspringen
    if (src[i] === "`") {
      let ticks = 1;
      while (i + ticks < len && src[i + ticks] === "`") ticks += 1;
      const closeIdx = src.indexOf("`".repeat(ticks), i + ticks);
      i = closeIdx === -1 ? len : closeIdx + ticks;
      continue;
    }
    // Zeilenkommentar überspringen
    if (src[i] === "/" && src[i + 1] === "/") {
      const nl = src.indexOf("\n", i + 2);
      i = nl === -1 ? len : nl + 1;
      continue;
    }
    if (src[i] !== "#") {
      i += 1;
      continue;
    }
    const m = src.slice(i, i + 12).match(/^#(ins|del|sub|mark|notiz)(?![A-Za-z0-9_-])/);
    if (!m) {
      i += 1;
      continue;
    }
    const kind = m[1];
    if (!MARK_KINDS.has(kind)) {
      i += 1;
      continue;
    }
    let cur = i + 1 + kind.length;
    let attrsRaw = "";
    let hasParens = false;
    if (src[cur] === "(") {
      const closeParen = findMatchingDelim(src, cur, "(", ")");
      if (closeParen === -1) {
        i += 1;
        continue;
      }
      hasParens = true;
      attrsRaw = src.slice(cur + 1, closeParen);
      cur = closeParen + 1;
    }
    if (src[cur] !== "[") {
      i += 1;
      continue;
    }
    const close1 = findMatchingDelim(src, cur, "[", "]");
    if (close1 === -1) {
      i += 1;
      continue;
    }
    const body1From = cur + 1;
    const body1To = close1;
    const body1 = src.slice(body1From, body1To);
    cur = close1 + 1;

    let body2 = "";
    let body2From = cur;
    let body2To = cur;
    if (kind === "sub") {
      if (src[cur] !== "[") {
        i += 1;
        continue;
      }
      const close2 = findMatchingDelim(src, cur, "[", "]");
      if (close2 === -1) {
        i += 1;
        continue;
      }
      body2From = cur + 1;
      body2To = close2;
      body2 = src.slice(body2From, body2To);
      cur = close2 + 1;
    }

    const attrs = parseMarkAttrs(attrsRaw);
    marks.push({
      id: `${kind}:${i}:${cur}`,
      kind,
      from: i,
      to: cur,
      hasParens,
      prefixEnd: body1From - 1,
      body1From,
      body1To,
      body1,
      body2From,
      body2To,
      body2,
      line: lineNumberAt(src, i),
      ...attrs,
    });
    i = cur;
  }

  return marks;
}

/**
 * Prüft, ob direkt über einem Block (`blockFrom`) eine eigenständige `#notiz(...)[...]`-Zeile steht.
 * Falls ja, wird das zugehörige Mark-Objekt inklusive `lineStart` und `replaceTo` zurückgegeben.
 */
export function findAttachedNotizBefore(text, blockFrom) {
  if (!text || blockFrom <= 0) return null;
  // Zeilenende unmittelbar vor blockFrom (muss direkt die vorige Zeile sein, ohne Leerzeile dazwischen)
  let prevEnd = blockFrom;
  if (text[prevEnd - 1] === "\n") prevEnd -= 1;
  else return null;
  if (prevEnd > 0 && text[prevEnd - 1] === "\r") prevEnd -= 1;
  if (prevEnd <= 0) return null;

  const lineStart = text.lastIndexOf("\n", prevEnd - 1) + 1;
  const lineRaw = text.slice(lineStart, prevEnd);
  const trimmed = lineRaw.trim();
  if (!trimmed.startsWith("#notiz")) return null;

  const leadingWs = lineRaw.length - lineRaw.trimStart().length;
  const marks = scanCorrectionMarks(trimmed);
  if (marks.length !== 1 || marks[0].kind !== "notiz") return null;
  if (marks[0].from !== 0 || marks[0].to !== trimmed.length) return null;

  const mark = marks[0];
  const absFrom = lineStart + leadingWs;
  const absTo = absFrom + mark.to;
  return {
    ...mark,
    id: `notiz:${absFrom}:${absTo}`,
    from: absFrom,
    to: absTo,
    lineStart,
    prefixEnd: absFrom + (mark.prefixEnd - mark.from),
    body1From: absFrom + (mark.body1From - mark.from),
    body1To: absFrom + (mark.body1To - mark.from),
    line: lineNumberAt(text, absFrom),
  };
}

export function serializeCorrectionMark(mark, patch = {}) {
  const next = { ...mark, ...patch };
  const attrsStr = formatMarkAttrs(next, next.kind !== "notiz");
  if (next.kind === "sub") {
    return `#sub${attrsStr}[${next.body1 ?? ""}][${next.body2 ?? ""}]`;
  }
  return `#${next.kind}${attrsStr}[${next.body1 ?? ""}]`;
}

export function insertCorrectionMark(view, kind, { prio = "mittel" } = {}) {
  if (!view || !MARK_KINDS.has(kind)) return;
  const main = view.state.selection.main;
  const selected = view.state.sliceDoc(main.from, main.to);
  const attrs = prio && prio !== "mittel" ? `(prio: ${quoteTypst(prio)})` : "";

  let insert = "";
  let cursorPos = main.from;
  if (kind === "ins") {
    insert = `#ins${attrs}[${selected}]`;
    cursorPos = selected ? main.from + insert.length : main.from + `#ins${attrs}[`.length;
  } else if (kind === "del") {
    insert = `#del${attrs}[${selected}]`;
    cursorPos = selected ? main.from + insert.length : main.from + `#del${attrs}[`.length;
  } else if (kind === "sub") {
    insert = `#sub${attrs}[${selected}][]`;
    cursorPos = main.from + `#sub${attrs}[${selected}][`.length;
  } else if (kind === "mark") {
    insert = `#mark${attrs}[${selected}]`;
    cursorPos = selected ? main.from + insert.length : main.from + `#mark${attrs}[`.length;
  } else if (kind === "notiz") {
    insert = `#notiz${attrs}[${selected}]`;
    cursorPos = selected ? main.from + insert.length : main.from + `#notiz${attrs}[`.length;
  }

  view.dispatch({
    changes: { from: main.from, to: main.to, insert },
    selection: EditorSelection.cursor(cursorPos),
    scrollIntoView: true,
  });
  view.focus();
}

export function acceptReplacementForMark(mark) {
  if (mark.kind === "ins" || mark.kind === "mark") return mark.body1;
  if (mark.kind === "del" || mark.kind === "notiz") return "";
  if (mark.kind === "sub") return mark.body2;
  return mark.body1;
}

export function rejectReplacementForMark(mark) {
  if (mark.kind === "ins" || mark.kind === "notiz") return "";
  if (mark.kind === "del" || mark.kind === "mark" || mark.kind === "sub") return mark.body1;
  return mark.body1;
}

export function applyMarkResolution(view, mark, mode) {
  if (!view || !mark) return;
  const insert = mode === "accept" ? acceptReplacementForMark(mark) : rejectReplacementForMark(mark);
  let from = mark.from;
  let to = mark.to;
  // Entfernt bei einer eigenständigen #notiz-Zeile auch das zugehörige Zeilenende
  if (insert === "" && mark.kind === "notiz") {
    const doc = view.state.doc;
    const line = doc.lineAt(Math.min(mark.from, doc.length));
    if (line.text.trim() === doc.sliceString(mark.from, mark.to).trim() && line.to < doc.length) {
      from = line.from;
      to = line.to + 1;
    }
  }
  view.dispatch({
    changes: { from, to, insert },
  });
  view.focus();
}

export function applyAllMarksResolution(view, marks, mode) {
  if (!view || !marks || marks.length === 0) return;
  const doc = view.state.doc;
  const sorted = [...marks].sort((a, b) => b.from - a.from);
  const changes = [];
  for (const mark of sorted) {
    const insert =
      mode === "accept" ? acceptReplacementForMark(mark) : rejectReplacementForMark(mark);
    let from = mark.from;
    let to = mark.to;
    if (insert === "" && mark.kind === "notiz") {
      const line = doc.lineAt(Math.min(mark.from, doc.length));
      if (line.text.trim() === doc.sliceString(mark.from, mark.to).trim() && line.to < doc.length) {
        from = line.from;
        to = line.to + 1;
      }
    }
    changes.push({ from, to, insert });
  }
  // Einzelne Transaktion -> ein Strg+Z macht alles rückgängig
  view.dispatch({ changes });
  view.focus();
}

export function updateMarkAttrs(view, mark, patch) {
  if (!view || !mark) return;
  const next = serializeCorrectionMark(mark, patch);
  view.dispatch({
    changes: { from: mark.from, to: mark.to, insert: next },
  });
}

export function removeMark(view, mark) {
  if (!view || !mark) return;
  const doc = view.state.doc;
  let from = mark.from;
  let to = mark.to;
  if (mark.kind === "notiz") {
    const line = doc.lineAt(Math.min(mark.from, doc.length));
    if (line.text.trim() === doc.sliceString(mark.from, mark.to).trim()) {
      from = line.from;
      to = line.to < doc.length ? line.to + 1 : line.to;
    }
  }
  view.dispatch({ changes: { from, to, insert: "" } });
  view.focus();
}

/**
 * Hängt eine `#notiz`-Zeile direkt über einer Karte an oder öffnet die bestehende Notiz im Popover.
 */
export function attachOrEditCardNotiz(view, blockFrom, anchorEl, openPopoverFn, prio = "mittel") {
  if (!view) return;
  const text = view.state.doc.toString();
  const existing = findAttachedNotizBefore(text, blockFrom);
  if (existing) {
    openPopoverFn?.(anchorEl, view, existing);
    return;
  }
  const attrs = prio && prio !== "mittel" ? `(prio: ${quoteTypst(prio)})` : "";
  const insert = `#notiz${attrs}[]\n`;
  view.dispatch({
    changes: { from: blockFrom, to: blockFrom, insert },
    selection: EditorSelection.cursor(blockFrom + `#notiz${attrs}[`.length),
  });
  // Sofort als schwebende Blase öffnen, damit der Nutzer direkt tippen kann
  const updated = findAttachedNotizBefore(view.state.doc.toString(), blockFrom + insert.length);
  if (updated && openPopoverFn) {
    setTimeout(() => openPopoverFn(anchorEl, view, updated), 10);
  }
}

let activePopoverEl = null;

export function closeNotizPopover() {
  if (activePopoverEl) {
    activePopoverEl.remove();
    activePopoverEl = null;
  }
}

/**
 * Öffnet die schwebende Sprechblase (Popover) zum Bearbeiten einer `#notiz`-Markierung.
 */
export function openNotizPopover(anchorEl, view, mark) {
  closeNotizPopover();
  if (!view || !mark) return;

  const pop = document.createElement("div");
  pop.className = "sm-notiz-popover";
  pop.setAttribute("data-prio", mark.prio || "mittel");
  pop.setAttribute("role", "dialog");
  pop.setAttribute("aria-label", "Lektorats-Notiz");

  let curPrio = mark.prio || "mittel";
  let curDone = Boolean(mark.erledigt);

  const head = document.createElement("div");
  head.className = "sm-notiz-pop-head";

  const prioGroup = document.createElement("div");
  prioGroup.className = "sm-notiz-prio-group";
  for (const p of ["hoch", "mittel", "info"]) {
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = `sm-prio-dot is-${p}`;
    btn.title = `Dringlichkeit: ${PRIO_LABELS[p]}`;
    btn.classList.toggle("is-active", curPrio === p);
    btn.addEventListener("click", () => {
      curPrio = p;
      pop.setAttribute("data-prio", curPrio);
      prioGroup.querySelectorAll(".sm-prio-dot").forEach((el) => {
        el.classList.toggle("is-active", el.classList.contains(`is-${curPrio}`));
      });
    });
    prioGroup.append(btn);
  }

  const closeBtn = document.createElement("button");
  closeBtn.type = "button";
  closeBtn.className = "sm-card-btn";
  closeBtn.textContent = "×";
  closeBtn.title = "Schließen";
  closeBtn.addEventListener("click", closeNotizPopover);
  head.append(prioGroup, closeBtn);

  const area = document.createElement("textarea");
  area.className = "field-control sm-notiz-textarea";
  area.rows = 3;
  area.placeholder = "Lektorats-Hinweis…";
  area.value = mark.body1 || "";
  area.addEventListener("keydown", (e) => {
    if (e.key === "Escape") {
      e.preventDefault();
      closeNotizPopover();
    } else if (e.key === "Enter" && (e.ctrlKey || e.metaKey)) {
      e.preventDefault();
      save();
    }
  });

  const doneLabel = document.createElement("label");
  doneLabel.className = "check-row sm-notiz-done";
  const doneCb = document.createElement("input");
  doneCb.type = "checkbox";
  doneCb.checked = curDone;
  doneCb.addEventListener("change", () => {
    curDone = doneCb.checked;
  });
  const doneSpan = document.createElement("span");
  doneSpan.textContent = "Erledigt";
  doneLabel.append(doneCb, doneSpan);

  const footer = document.createElement("div");
  footer.className = "sm-notiz-pop-actions";

  const delBtn = document.createElement("button");
  delBtn.type = "button";
  delBtn.className = "btn btn-danger sm-btn";
  delBtn.textContent = "Löschen";
  delBtn.addEventListener("click", () => {
    removeMark(view, mark);
    closeNotizPopover();
  });

  const saveBtn = document.createElement("button");
  saveBtn.type = "button";
  saveBtn.className = "btn btn-primary sm-btn";
  saveBtn.textContent = "Übernehmen";
  const save = () => {
    updateMarkAttrs(view, mark, {
      body1: area.value,
      prio: curPrio,
      erledigt: curDone,
    });
    closeNotizPopover();
    view.focus();
  };
  saveBtn.addEventListener("click", save);
  footer.append(delBtn, doneLabel, saveBtn);

  pop.append(head, area, footer);
  document.body.appendChild(pop);
  activePopoverEl = pop;

  // Positionieren am Anker
  const rect = anchorEl?.getBoundingClientRect?.() || {
    left: window.innerWidth / 2 - 140,
    bottom: window.innerHeight / 2 - 60,
    top: window.innerHeight / 2 - 60,
  };
  const popW = 290;
  const left = Math.max(12, Math.min(window.innerWidth - popW - 12, rect.left));
  const top =
    rect.bottom + 185 > window.innerHeight ? Math.max(12, rect.top - 175) : rect.bottom + 6;
  pop.style.left = `${left}px`;
  pop.style.top = `${top}px`;

  setTimeout(() => area.focus(), 0);

  const onOutside = (event) => {
    if (activePopoverEl && !activePopoverEl.contains(event.target) && event.target !== anchorEl) {
      closeNotizPopover();
      document.removeEventListener("mousedown", onOutside, true);
    }
  };
  setTimeout(() => document.addEventListener("mousedown", onOutside, true), 0);
}

class NotizBubbleWidget extends WidgetType {
  constructor(mark, onOpenPopover) {
    super();
    this.mark = mark;
    this.onOpenPopover = onOpenPopover;
  }

  eq(other) {
    return (
      other instanceof NotizBubbleWidget &&
      other.mark.from === this.mark.from &&
      other.mark.to === this.mark.to &&
      other.mark.prio === this.mark.prio &&
      other.mark.erledigt === this.mark.erledigt &&
      other.mark.body1 === this.mark.body1
    );
  }

  toDOM(view) {
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = `cm-notiz-pill prio-${this.mark.prio}${this.mark.erledigt ? " is-done" : ""}`;
    btn.textContent = "💬";
    const preview = (this.mark.body1 || "Notiz").trim();
    btn.title = `${PRIO_LABELS[this.mark.prio] || "Mittel"}: ${preview}`;
    btn.addEventListener("mousedown", (e) => {
      e.preventDefault();
      e.stopPropagation();
    });
    btn.addEventListener("click", (e) => {
      e.preventDefault();
      e.stopPropagation();
      this.onOpenPopover?.(btn, view, this.mark);
    });
    return btn;
  }

  ignoreEvent() {
    return true;
  }
}

function selectionTouches(selection, from, to) {
  for (const r of selection.ranges) {
    if (r.to >= from && r.from <= to) return true;
  }
  return false;
}

const hideSyntax = Decoration.replace({});
const dimSyntax = Decoration.mark({ class: "cm-tp-syntax" });

function buildCorrectionDecos(state, onOpenPopover) {
  const text = state.doc.toString();
  const marks = scanCorrectionMarks(text);
  const decos = [];

  for (const m of marks) {
    const active = selectionTouches(state.selection, m.from, m.to);
    if (m.kind === "notiz") {
      // Prüfe, ob eine Karte direkt unter dieser Zeile hängt — falls ja, rendert die Karte die Blase.
      const line = state.doc.lineAt(Math.min(m.from, state.doc.length));
      const isOwnLine = line.text.trim() === text.slice(m.from, m.to).trim();
      const nextLineStart = line.to + 1;
      const nextText = isOwnLine && nextLineStart < text.length ? text.slice(nextLineStart, nextLineStart + 24) : "";
      const attachesToCard =
        isOwnLine &&
        /^(#bild\(|#bildreihe\(|#umfluss\(|#csv-tabelle\(|#table\(|```mermaid\b)/.test(nextText);
      if (attachesToCard) {
        if (active) {
          decos.push(dimSyntax.range(m.from, m.to));
        }
        continue;
      }
      if (!active) {
        decos.push(
          Decoration.replace({
            widget: new NotizBubbleWidget(m, onOpenPopover),
          }).range(m.from, m.to),
        );
      } else {
        decos.push(Decoration.mark({ class: `cm-notiz-raw prio-${m.prio}` }).range(m.from, m.to));
      }
      continue;
    }

    const doneCls = m.erledigt ? " is-done" : "";
    const marker = active ? dimSyntax : hideSyntax;
    if (m.kind === "ins") {
      if (m.prefixEnd + 1 > m.from) decos.push(marker.range(m.from, m.body1From));
      if (m.body1To > m.body1From) {
        decos.push(Decoration.mark({ class: `cm-mark-ins prio-${m.prio}${doneCls}` }).range(m.body1From, m.body1To));
      }
      if (m.to > m.body1To) decos.push(marker.range(m.body1To, m.to));
    } else if (m.kind === "del") {
      if (m.body1From > m.from) decos.push(marker.range(m.from, m.body1From));
      if (m.body1To > m.body1From) {
        decos.push(Decoration.mark({ class: `cm-mark-del prio-${m.prio}${doneCls}` }).range(m.body1From, m.body1To));
      }
      if (m.to > m.body1To) decos.push(marker.range(m.body1To, m.to));
    } else if (m.kind === "mark") {
      if (m.body1From > m.from) decos.push(marker.range(m.from, m.body1From));
      if (m.body1To > m.body1From) {
        decos.push(Decoration.mark({ class: `cm-mark-hl prio-${m.prio}${doneCls}` }).range(m.body1From, m.body1To));
      }
      if (m.to > m.body1To) decos.push(marker.range(m.body1To, m.to));
    } else if (m.kind === "sub") {
      if (m.body1From > m.from) decos.push(marker.range(m.from, m.body1From));
      if (m.body1To > m.body1From) {
        decos.push(Decoration.mark({ class: `cm-mark-del prio-${m.prio}${doneCls}` }).range(m.body1From, m.body1To));
      }
      if (m.body2From > m.body1To) decos.push(marker.range(m.body1To, m.body2From));
      if (m.body2To > m.body2From) {
        decos.push(Decoration.mark({ class: `cm-mark-ins prio-${m.prio}${doneCls}` }).range(m.body2From, m.body2To));
      }
      if (m.to > m.body2To) decos.push(marker.range(m.body2To, m.to));
    }
  }

  return Decoration.set(decos, true);
}

const spellErrMark = Decoration.mark({ class: "cm-spell-error" });
const fillerMark = Decoration.mark({ class: "cm-style-filler" });

function buildRangeDecos(state, items, markDeco) {
  if (!items || items.length === 0) return Decoration.none;
  const maxLen = state.doc.length;
  const ranges = [];
  for (const item of items) {
    const from = Math.max(0, Math.min(maxLen, item.from_utf16 ?? item.from ?? 0));
    const to = Math.max(from, Math.min(maxLen, item.to_utf16 ?? item.to ?? 0));
    if (to > from) ranges.push(markDeco.range(from, to));
  }
  return Decoration.set(ranges, true);
}

/**
 * CodeMirror-6-Erweiterung für Spec 011: Korrekturmarkierungen, Rechtschreib-Wellenlinien
 * und dezente Füllwort-Hervorhebung.
 */
export function createLektoratEditorExtension({ onOpenNotizPopover = openNotizPopover } = {}) {
  const spellField = StateField.define({
    create: () => Decoration.none,
    update(val, tr) {
      for (const eff of tr.effects) {
        if (eff.is(setSpellErrorsEffect)) {
          return buildRangeDecos(tr.state, eff.value, spellErrMark);
        }
      }
      return tr.docChanged ? val.map(tr.changes) : val;
    },
    provide: (f) => EditorView.decorations.from(f),
  });

  const fillerField = StateField.define({
    create: () => Decoration.none,
    update(val, tr) {
      for (const eff of tr.effects) {
        if (eff.is(setFillerHighlightsEffect)) {
          return buildRangeDecos(tr.state, eff.value, fillerMark);
        }
      }
      return tr.docChanged ? val.map(tr.changes) : val;
    },
    provide: (f) => EditorView.decorations.from(f),
  });

  const marksField = StateField.define({
    create: (state) => buildCorrectionDecos(state, onOpenNotizPopover),
    update(val, tr) {
      const refreshed = tr.effects.some((e) => e.is(refreshLektoratMarksEffect));
      if (tr.docChanged || tr.selection || refreshed) {
        return buildCorrectionDecos(tr.state, onOpenNotizPopover);
      }
      return val;
    },
    provide: (f) => EditorView.decorations.from(f),
  });

  return [spellField, fillerField, marksField];
}

export function createCardNotizBadge(attachedNotiz, view, onOpenPopover = openNotizPopover) {
  if (!attachedNotiz) return null;
  const badge = document.createElement("button");
  badge.type = "button";
  badge.className = `sm-card-postit prio-${attachedNotiz.prio || "mittel"}${attachedNotiz.erledigt ? " is-done" : ""}`;
  const summary = (attachedNotiz.body1 || "Notiz").trim();
  const short = summary.length > 34 ? `${summary.slice(0, 33)}…` : summary;
  badge.textContent = `💬 ${short}`;
  badge.title = `${PRIO_LABELS[attachedNotiz.prio] || "Mittel"}: ${summary}`;
  badge.addEventListener("mousedown", (e) => {
    e.preventDefault();
    e.stopPropagation();
  });
  badge.addEventListener("click", (e) => {
    e.preventDefault();
    e.stopPropagation();
    onOpenPopover?.(badge, view, attachedNotiz);
  });
  return badge;
}
