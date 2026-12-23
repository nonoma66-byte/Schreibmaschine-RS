import { jumpToEditorPos, setSearchHighlights } from "../editor/editor.js";

/**
 * Schwebende Suchen-&-Ersetzen-Leiste (Strg+F / Strg+H), ohne das Papierblatt zu verschieben.
 */
export function setupFindBar({ getView, notify }) {
  const bar = document.getElementById("find-bar");
  const findInput = document.getElementById("find-input");
  const replaceRow = document.getElementById("find-replace-row");
  const replaceInput = document.getElementById("replace-input");
  const caseBtn = document.getElementById("find-case-btn");
  const countEl = document.getElementById("find-count");
  const prevBtn = document.getElementById("find-prev-btn");
  const nextBtn = document.getElementById("find-next-btn");
  const closeBtn = document.getElementById("find-close-btn");
  const replaceBtn = document.getElementById("replace-one-btn");
  const replaceAllBtn = document.getElementById("replace-all-btn");

  let caseSensitive = false;
  let matches = [];
  let activeIndex = -1;

  function computeMatches(docText, query) {
    if (!query) return [];
    const haystack = caseSensitive ? docText : docText.toLowerCase();
    const needle = caseSensitive ? query : query.toLowerCase();
    const out = [];
    let pos = 0;
    while (pos <= haystack.length - needle.length) {
      const idx = haystack.indexOf(needle, pos);
      if (idx === -1) break;
      out.push({ from: idx, to: idx + needle.length });
      pos = idx + Math.max(1, needle.length);
    }
    return out;
  }

  function renderCount() {
    if (!findInput.value) {
      countEl.textContent = "—";
    } else if (matches.length === 0) {
      countEl.textContent = "0 / 0";
    } else {
      countEl.textContent = `${activeIndex + 1} / ${matches.length}`;
    }
  }

  function refresh(preserveIndex = false) {
    const view = getView();
    if (!view || bar.hidden) return;
    const query = findInput.value;
    matches = computeMatches(view.state.doc.toString(), query);
    if (matches.length === 0) {
      activeIndex = -1;
    } else if (preserveIndex && activeIndex >= 0) {
      activeIndex = Math.min(activeIndex, matches.length - 1);
    } else {
      const head = view.state.selection.main.head;
      const next = matches.findIndex((m) => m.from >= head);
      activeIndex = next >= 0 ? next : 0;
    }
    setSearchHighlights(view, matches, activeIndex);
    renderCount();
  }

  function move(step) {
    const view = getView();
    if (!view) return;
    if (matches.length === 0) {
      refresh(false);
      if (matches.length === 0) return;
    } else {
      activeIndex = (activeIndex + step + matches.length) % matches.length;
    }
    const target = matches[activeIndex];
    setSearchHighlights(view, matches, activeIndex);
    jumpToEditorPos(view, target.from, target.to, { focus: false });
    renderCount();
  }

  function replaceCurrent() {
    const view = getView();
    if (!view || matches.length === 0 || activeIndex < 0) return;
    const target = matches[activeIndex];
    const replacement = replaceInput.value;
    view.dispatch({
      changes: { from: target.from, to: target.to, insert: replacement },
      selection: { anchor: target.from, head: target.from + replacement.length },
    });
    refresh(true);
    if (matches.length > 0) {
      const next = matches[activeIndex];
      jumpToEditorPos(view, next.from, next.to, { focus: false });
    }
  }

  function replaceAll() {
    const view = getView();
    const query = findInput.value;
    if (!view || !query || matches.length === 0) return;
    const replacement = replaceInput.value;
    const count = matches.length;
    view.dispatch({
      changes: matches.map((m) => ({ from: m.from, to: m.to, insert: replacement })),
    });
    refresh(false);
    notify?.(`${count} Treffer ersetzt.`);
  }

  function open({ withReplace = false } = {}) {
    const view = getView();
    bar.hidden = false;
    replaceRow.hidden = !withReplace;
    if (view) {
      const sel = view.state.selection.main;
      if (sel.to > sel.from && sel.to - sel.from <= 120) {
        const selected = view.state.sliceDoc(sel.from, sel.to);
        if (!selected.includes("\n")) {
          findInput.value = selected;
        }
      }
    }
    refresh(false);
    requestAnimationFrame(() => {
      findInput.focus();
      findInput.select();
    });
  }

  function close() {
    const view = getView();
    bar.hidden = true;
    matches = [];
    activeIndex = -1;
    if (view) {
      setSearchHighlights(view, [], -1);
      view.focus();
    }
  }

  findInput?.addEventListener("input", () => refresh(false));
  findInput?.addEventListener("keydown", (e) => {
    if (e.key === "Enter") {
      e.preventDefault();
      move(e.shiftKey ? -1 : 1);
    } else if (e.key === "Escape") {
      e.preventDefault();
      close();
    }
  });
  replaceInput?.addEventListener("keydown", (e) => {
    if (e.key === "Enter") {
      e.preventDefault();
      replaceCurrent();
    } else if (e.key === "Escape") {
      e.preventDefault();
      close();
    }
  });
  caseBtn?.addEventListener("click", () => {
    caseSensitive = !caseSensitive;
    caseBtn.classList.toggle("is-active", caseSensitive);
    caseBtn.setAttribute("aria-pressed", String(caseSensitive));
    refresh(false);
  });
  prevBtn?.addEventListener("click", () => move(-1));
  nextBtn?.addEventListener("click", () => move(1));
  replaceBtn?.addEventListener("click", replaceCurrent);
  replaceAllBtn?.addEventListener("click", replaceAll);
  closeBtn?.addEventListener("click", close);

  return {
    open,
    close,
    isOpen: () => !bar.hidden,
    refresh: () => refresh(true),
  };
}
