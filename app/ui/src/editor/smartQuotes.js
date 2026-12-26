import { isolateHistory } from "@codemirror/commands";
import { StateEffect, StateField } from "@codemirror/state";
import { Decoration, EditorView, WidgetType } from "@codemirror/view";

import { parseDocHeader } from "./docHeader.js";

export const setCommaHintsEffect = StateEffect.define();
export const setQuoteHighlightsEffect = StateEffect.define();
export const setUnclosedQuotesEffect = StateEffect.define();

export const QUOTE_STYLES = {
  "de-standard": {
    id: "de-standard",
    label: "Deutsch („…“)",
    openDouble: "„",
    closeDouble: "“",
    openSingle: "‚",
    closeSingle: "‘",
  },
  "de-guillemets": {
    id: "de-guillemets",
    label: "Deutsch Guillemets (»…«)",
    openDouble: "»",
    closeDouble: "«",
    openSingle: "›",
    closeSingle: "‹",
  },
  "ch-guillemets": {
    id: "ch-guillemets",
    label: "Schweiz («…»)",
    openDouble: "«",
    closeDouble: "»",
    openSingle: "‹",
    closeSingle: "›",
  },
  en: {
    id: "en",
    label: "Englisch (“…”)",
    openDouble: "“",
    closeDouble: "”",
    openSingle: "‘",
    closeSingle: "’",
  },
  fr: {
    id: "fr",
    label: "Französisch (« … »)",
    openDouble: "«\u202f",
    closeDouble: "\u202f»",
    openSingle: "‹\u202f",
    closeSingle: "\u202f›",
  },
};

export function resolveQuotePair({ lang = "de", projectQuotes = null, docText = "" } = {}) {
  const header = parseDocHeader(docText);
  const hq = header?.quotes ? String(header.quotes).trim().toLowerCase() : "";
  if (hq && QUOTE_STYLES[hq]) return QUOTE_STYLES[hq];

  const pq = projectQuotes ? String(projectQuotes).trim().toLowerCase() : "";
  if (pq && QUOTE_STYLES[pq]) return QUOTE_STYLES[pq];

  const l = String(lang || "de").trim().toLowerCase().replace("_", "-");
  if (l.startsWith("de-ch")) return QUOTE_STYLES["ch-guillemets"];
  if (l.startsWith("en")) return QUOTE_STYLES.en;
  if (l.startsWith("fr")) return QUOTE_STYLES.fr;
  return QUOTE_STYLES["de-standard"];
}

/**
 * Prüft dokumentweit, ob `pos` in Prosa liegt (nicht in `#call(...)`-Parametern, Strings,
 * Kommentaren, Raw-Blöcken oder Mathe) und ermittelt den offenen Anführungszeichen-Zustand.
 */
export function computeQuoteContextAt(src, pos) {
  const limit = Math.max(0, Math.min(src.length, pos));
  let i = 0;
  let doubleOpen = false;
  let singleOpen = false;
  const bracketStack = []; // true = wir sind in einem Typst-Content-Block `[...]`

  while (i < limit) {
    const ch = src[i];

    if (ch === "\\" && i + 1 < limit) {
      i += 2;
      continue;
    }

    // Zeilenkommentar //
    if (ch === "/" && src[i + 1] === "/") {
      const nl = src.indexOf("\n", i + 2);
      if (nl === -1 || nl >= limit) return { inProse: false, doubleOpen, singleOpen };
      i = nl + 1;
      continue;
    }
    // Blockkommentar /* ... */
    if (ch === "/" && src[i + 1] === "*") {
      const end = src.indexOf("*/", i + 2);
      if (end === -1 || end + 2 > limit) return { inProse: false, doubleOpen, singleOpen };
      i = end + 2;
      continue;
    }
    // Raw-Block / Inline-Raw (` / ```)
    if (ch === "`") {
      let ticks = 1;
      while (i + ticks < src.length && src[i + ticks] === "`") ticks += 1;
      const close = src.indexOf("`".repeat(ticks), i + ticks);
      if (close === -1 || close + ticks > limit) return { inProse: false, doubleOpen, singleOpen };
      i = close + ticks;
      continue;
    }
    // Mathe $...$
    if (ch === "$") {
      let j = i + 1;
      while (j < src.length && src[j] !== "$") {
        if (src[j] === "\\") j += 2;
        else j += 1;
      }
      if (j >= src.length || j + 1 > limit) return { inProse: false, doubleOpen, singleOpen };
      i = j + 1;
      continue;
    }
    // Typst-Aufruf #ident(...)
    if (ch === "#" && i + 1 < src.length && /[A-Za-z_]/.test(src[i + 1])) {
      i += 2;
      while (i < src.length && /[A-Za-z0-9_-]/.test(src[i])) i += 1;
      if (i > limit) return { inProse: false, doubleOpen, singleOpen };
      if (src[i] === "(") {
        let depth = 1;
        let inStr = false;
        i += 1;
        while (i < src.length && depth > 0) {
          if (i >= limit && i > 0) return { inProse: false, doubleOpen, singleOpen };
          const c = src[i];
          if (inStr) {
            if (c === "\\") i += 2;
            else if (c === '"') {
              inStr = false;
              i += 1;
            } else {
              i += 1;
            }
            continue;
          }
          if (c === '"') inStr = true;
          else if (c === "(") depth += 1;
          else if (c === ")") depth -= 1;
          i += 1;
        }
        if (depth > 0) return { inProse: false, doubleOpen, singleOpen };
      }
      while (i < limit && src[i] === "[") {
        bracketStack.push(true);
        i += 1;
      }
      continue;
    }

    if (ch === "]" && bracketStack.length > 0) {
      bracketStack.pop();
      i += 1;
      continue;
    }

    // Doppelte Anführungszeichen-Zustand verfolgen
    if (ch === "„") {
      doubleOpen = true;
    } else if (ch === "“") {
      doubleOpen = !doubleOpen && i + 1 < src.length && !/[\s.,;:!?)]/.test(src[i + 1] || "");
    } else if (ch === "”") {
      doubleOpen = false;
    } else if (ch === "»") {
      doubleOpen = !doubleOpen;
    } else if (ch === "«") {
      doubleOpen = !doubleOpen;
    } else if (ch === '"') {
      doubleOpen = !doubleOpen;
    } else if (ch === "‚" || ch === "‘" || ch === "›") {
      singleOpen = !singleOpen;
    } else if (ch === "’" || ch === "‹") {
      singleOpen = false;
    }

    i += 1;
  }

  return { inProse: true, doubleOpen, singleOpen };
}

/**
 * CodeMirror-6-InputHandler für kontextsensitives Tippen typografischer Anführungszeichen.
 * Verwendet zwei isolierte Transaktionen, sodass 1× Strg+Z das gerade `"` als bewusste Ausnahme stehen lässt.
 */
export function createSmartQuotesExtension({ getConfig }) {
  return EditorView.inputHandler.of((view, from, to, text) => {
    if (text !== '"' && text !== "'") return false;
    const cfg = getConfig ? getConfig() : null;
    if (!cfg || !cfg.enabled) return false;

    const docText = view.state.doc.toString();
    const ctx = computeQuoteContextAt(docText, from);
    if (!ctx.inProse) return false;

    // Apostroph mitten im Wort (z. B. geht's, don't) niemals als öffnendes Zitat umwandeln
    if (text === "'") {
      const prevChar = from > 0 ? docText[from - 1] : "";
      if (prevChar && /[\p{L}\p{N}]/u.test(prevChar) && !ctx.singleOpen) {
        return false;
      }
    }

    const pair = resolveQuotePair({
      lang: cfg.lang,
      projectQuotes: cfg.projectQuotes,
      docText,
    });

    const prevChar = from > 0 ? docText[from - 1] : "";
    const afterWhitespace = !prevChar || /[\s([{\-–—]/.test(prevChar);
    let replacement = text;
    if (text === '"') {
      const shouldOpen = !ctx.doubleOpen || afterWhitespace;
      replacement = shouldOpen ? pair.openDouble : pair.closeDouble;
    } else {
      const shouldOpen = !ctx.singleOpen && afterWhitespace;
      replacement = shouldOpen ? pair.openSingle : pair.closeSingle;
    }

    // Schritt 1: Gerades Zeichen einfügen (eigener Undo-Schritt)
    view.dispatch({
      changes: { from, to, insert: text },
      selection: { anchor: from + text.length },
      annotations: isolateHistory.of("full"),
      userEvent: "input.type",
    });

    // Schritt 2: In typografisches Zeichen umwandeln (isoliert -> 1× Strg+Z lässt gerades Zeichen stehen)
    view.dispatch({
      changes: { from, to: from + text.length, insert: replacement },
      selection: { anchor: from + replacement.length },
      annotations: isolateHistory.of("full"),
      userEvent: "input.smartquote",
    });
    return true;
  });
}

class CommaDotWidget extends WidgetType {
  constructor(message) {
    super();
    this.message = message || "Komma prüfen";
  }

  eq(other) {
    return other instanceof CommaDotWidget && other.message === this.message;
  }

  toDOM() {
    const dot = document.createElement("span");
    dot.className = "cm-comma-hint";
    dot.title = this.message;
    dot.setAttribute("aria-label", this.message);
    return dot;
  }

  ignoreEvent() {
    return true;
  }
}

const quoteHighlightMark = Decoration.mark({ class: "cm-quote-highlight" });
const unclosedQuoteMark = Decoration.mark({ class: "cm-quote-unclosed" });

function buildCommaDecos(state, hints) {
  if (!hints || hints.length === 0) return Decoration.none;
  const maxLen = state.doc.length;
  const decos = [];
  for (const h of hints) {
    const pos = Math.max(0, Math.min(maxLen, h.start ?? 0));
    decos.push(
      Decoration.widget({
        widget: new CommaDotWidget(h.message),
        side: 1,
      }).range(pos),
    );
  }
  return Decoration.set(decos, true);
}

function buildRangeDecos(state, items, markDeco) {
  if (!items || items.length === 0) return Decoration.none;
  const maxLen = state.doc.length;
  const ranges = [];
  for (const it of items) {
    const from = Math.max(0, Math.min(maxLen, it.from_utf16 ?? it.start ?? 0));
    const to = Math.max(from, Math.min(maxLen, it.to_utf16 ?? it.end ?? 0));
    if (to > from) ranges.push(markDeco.range(from, to));
  }
  return Decoration.set(ranges, true);
}

export function createQuoteAndCommaDecorationsExtension() {
  const commaField = StateField.define({
    create: () => Decoration.none,
    update(val, tr) {
      for (const eff of tr.effects) {
        if (eff.is(setCommaHintsEffect)) {
          return buildCommaDecos(tr.state, eff.value);
        }
      }
      return tr.docChanged ? val.map(tr.changes) : val;
    },
    provide: (f) => EditorView.decorations.from(f),
  });

  const quoteHlField = StateField.define({
    create: () => Decoration.none,
    update(val, tr) {
      for (const eff of tr.effects) {
        if (eff.is(setQuoteHighlightsEffect)) {
          return buildRangeDecos(tr.state, eff.value, quoteHighlightMark);
        }
      }
      return tr.docChanged ? val.map(tr.changes) : val;
    },
    provide: (f) => EditorView.decorations.from(f),
  });

  const unclosedField = StateField.define({
    create: () => Decoration.none,
    update(val, tr) {
      for (const eff of tr.effects) {
        if (eff.is(setUnclosedQuotesEffect)) {
          return buildRangeDecos(tr.state, eff.value, unclosedQuoteMark);
        }
      }
      return tr.docChanged ? val.map(tr.changes) : val;
    },
    provide: (f) => EditorView.decorations.from(f),
  });

  return [commaField, quoteHlField, unclosedField];
}

/**
 * Kompakter Browser-Fallback (z. B. für Headless-Edge-Tests ohne Tauri-Backend).
 */
export function analyzeQuotesLocal(text, pair = QUOTE_STYLES["de-standard"]) {
  const src = String(text || "");
  const quotes = [];
  const unclosed = [];
  let totalWords = (src.match(/[\p{L}\p{N}]+/gu) || []).length;
  let open = null;

  const lineAt = (idx) => {
    let l = 1;
    for (let i = 0; i < idx; i += 1) if (src.charCodeAt(i) === 10) l += 1;
    return l;
  };

  for (let i = 0; i < src.length; i += 1) {
    const ch = src[i];
    if (ch === "#" && /[A-Za-z_]/.test(src[i + 1] || "")) {
      while (i < src.length && src[i] !== "\n" && src[i] !== "[" && src[i] !== " ") {
        if (src[i] === "(") {
          let d = 1;
          i += 1;
          while (i < src.length && d > 0) {
            if (src[i] === "(") d += 1;
            else if (src[i] === ")") d -= 1;
            i += 1;
          }
          break;
        }
        i += 1;
      }
      continue;
    }
    if (!open) {
      if (ch === "„" || ch === "»" || ch === "«" || ch === "“" || ch === '"') {
        open = { ch, start: i, innerStart: i + 1 };
      }
    } else if (
      (open.ch === "„" && (ch === "“" || ch === "”")) ||
      (open.ch === "»" && ch === "«") ||
      (open.ch === "«" && ch === "»") ||
      (open.ch === "“" && ch === "”") ||
      (open.ch === '"' && ch === '"')
    ) {
      const inner = src.slice(open.innerStart, i);
      const wc = (inner.match(/[\p{L}\p{N}]+/gu) || []).length;
      const tail = src.slice(i + 1, i + 120);
      const hasCitation = /#footnote\[|@[A-Za-z0-9_-]+/.test(tail.split(/\n\s*\n/)[0] || "");
      const before = src.slice(Math.max(0, open.start - 6), open.start);
      const after = src.slice(i + 1, i + 3);
      const isItalic = (before.endsWith("_") && after.startsWith("_")) || (inner.startsWith("_") && inner.endsWith("_"));
      const line = lineAt(open.start);
      const endLine = lineAt(i);
      quotes.push({
        id: `q:${open.start}:${i + 1}`,
        from_utf16: open.start,
        to_utf16: i + 1,
        inner_from_utf16: open.innerStart,
        inner_to_utf16: i,
        open_char: open.ch,
        close_char: ch,
        line,
        end_line: endLine,
        word_count: wc,
        preview: inner.replace(/\s+/g, " ").trim().slice(0, 64),
        is_italic: isItalic,
        has_citation: hasCitation,
        matches_target_style: open.ch === pair.openDouble && ch === pair.closeDouble,
        is_multiline: endLine > line,
      });
      open = null;
    }
  }
  if (open) {
    unclosed.push({
      from_utf16: open.start,
      to_utf16: open.start + 1,
      line: lineAt(open.start),
      open_char: open.ch,
      snippet: src.slice(Math.max(0, open.start - 6), open.start + 40).replace(/\s+/g, " "),
    });
  }
  const quotedWords = quotes.reduce((acc, q) => acc + q.word_count, 0);
  return {
    target_style: {
      id: pair.id,
      label: pair.label,
      open_double: pair.openDouble,
      close_double: pair.closeDouble,
      open_single: pair.openSingle,
      close_single: pair.closeSingle,
    },
    total_words: totalWords,
    quoted_words: quotedWords,
    quote_ratio_percent: totalWords > 0 ? Math.round((quotedWords / totalWords) * 1000) / 10 : 0,
    quotes,
    unclosed,
    conversions: [],
  };
}
