import { footnoteOffsetField, scanFootnotes } from "../editor/bookProsa.js";

/**
 * 2-Modi-Fußnoten-Apparat (Spec 013, `Strg+Alt+F`):
 * - Modus 1: „Alle im Kapitel“
 * - Modus 2: „Aktuelle Seite / Sichtbereich“
 * - Live-Sync zurück ins zugehörige `#footnote[...]` im Editor (ohne Fokusverlust)
 * - Hunspell-Korrektur-Chips pro Fußnote
 */
export function setupFootnoteApparatus({
  getEditorView,
  getSpellErrors,
  onRunSpellcheck,
  notify,
}) {
  const panel = document.getElementById("footnote-apparatus");
  const listEl = document.getElementById("fn-app-list");
  const countEl = document.getElementById("fn-app-count");
  const modeAllBtn = document.getElementById("fn-app-mode-all");
  const modeVisBtn = document.getElementById("fn-app-mode-visible");
  const spellBtn = document.getElementById("fn-app-btn-spell");
  const closeBtn = document.getElementById("fn-app-btn-close");

  let isOpen = false;
  let mode = "all"; // "all" | "visible"
  let activeFnIndex = -1;
  let currentEntries = [];
  let isSyncingFromPanel = false;

  function setMode(next) {
    mode = next === "visible" ? "visible" : "all";
    modeAllBtn?.classList.toggle("is-active", mode === "all");
    modeVisBtn?.classList.toggle("is-active", mode === "visible");
    modeAllBtn?.setAttribute("aria-pressed", String(mode === "all"));
    modeVisBtn?.setAttribute("aria-pressed", String(mode === "visible"));
    render();
  }

  function render() {
    if (!panel || !listEl || !isOpen) return;
    const view = getEditorView?.();
    if (!view) return;

    const text = view.state.doc.toString();
    const offset = view.state.field(footnoteOffsetField, false) || 0;
    const all = scanFootnotes(text);
    currentEntries = all;

    let visible = all;
    if (mode === "visible") {
      const ranges = view.visibleRanges || [];
      visible = all.filter((fn) => ranges.some((r) => fn.to >= r.from && fn.from <= r.to));
    }

    if (countEl) {
      countEl.textContent =
        mode === "visible" ? `${visible.length} / ${all.length}` : `${all.length}`;
    }

    // Aktives Textarea erhalten, falls gerade darin getippt wird
    const activeTextarea = document.activeElement?.closest(".fn-app-textarea");
    const activeIdxAttr = activeTextarea ? parseInt(activeTextarea.dataset.fnIndex, 10) : -1;
    if (isSyncingFromPanel && activeIdxAttr > 0) {
      return;
    }

    listEl.innerHTML = "";
    if (visible.length === 0) {
      const empty = document.createElement("div");
      empty.className = "field-hint";
      empty.textContent =
        all.length === 0
          ? "Keine Fußnoten (#footnote[...]) in diesem Dokument."
          : "Keine Fußnoten im aktuellen Sichtbereich.";
      listEl.append(empty);
      return;
    }

    const spellErrors = getSpellErrors?.() || [];

    for (const fn of visible) {
      const displayNum = fn.index + offset;
      const row = document.createElement("div");
      row.className = "fn-app-row";
      row.dataset.fnIndex = String(fn.index);
      if (fn.index === activeFnIndex) row.classList.add("is-active");

      const numBtn = document.createElement("button");
      numBtn.type = "button";
      numBtn.className = "fn-app-num";
      numBtn.textContent = String(displayNum);
      numBtn.title = "Zur Textstelle springen";
      numBtn.addEventListener("click", () => {
        activeFnIndex = fn.index;
        view.dispatch({
          selection: { anchor: fn.from },
          effects: view.constructor.scrollIntoView(fn.from, { y: "center" }),
        });
        view.focus();
        highlightActiveRow();
      });

      const bodyWrap = document.createElement("div");
      bodyWrap.className = "fn-app-body";

      const ta = document.createElement("textarea");
      ta.className = "field-control fn-app-textarea";
      ta.rows = Math.min(4, Math.max(1, fn.body.split("\n").length));
      ta.dataset.fnIndex = String(fn.index);
      ta.value = fn.body;

      ta.addEventListener("focus", () => {
        activeFnIndex = fn.index;
        highlightActiveRow();
      });

      ta.addEventListener("input", () => {
        const liveView = getEditorView?.();
        if (!liveView) return;
        const fresh = scanFootnotes(liveView.state.doc.toString()).find(
          (f) => f.index === fn.index,
        );
        if (!fresh) return;
        isSyncingFromPanel = true;
        try {
          liveView.dispatch({
            changes: { from: fresh.bodyFrom, to: fresh.bodyTo, insert: ta.value },
          });
        } finally {
          isSyncingFromPanel = false;
        }
      });

      bodyWrap.append(ta);

      // Hunspell-Fehler innerhalb dieser Fußnote als klickbare Chips anzeigen
      const fnSpell = spellErrors.filter((s) => {
        const sFrom = s.from_utf16 ?? s.from;
        const sTo = s.to_utf16 ?? s.to;
        return sFrom >= fn.bodyFrom && sTo <= fn.bodyTo;
      });
      if (fnSpell.length > 0) {
        const chipRow = document.createElement("div");
        chipRow.className = "fn-app-spell-row";
        for (const err of fnSpell.slice(0, 6)) {
          const word = err.word || "";
          const firstSug = Array.isArray(err.suggestions) ? err.suggestions[0] : null;
          const chip = document.createElement("button");
          chip.type = "button";
          chip.className = "fn-app-spell-chip";
          chip.textContent = firstSug ? `${word} → ${firstSug}` : word;
          chip.title = firstSug
            ? `Rechtschreibung: „${word}“ durch „${firstSug}“ ersetzen`
            : `Unbekanntes Wort: „${word}“`;
          chip.addEventListener("click", () => {
            if (!firstSug) return;
            const liveView = getEditorView?.();
            if (!liveView) return;
            const sFrom = err.from_utf16 ?? err.from;
            const sTo = err.to_utf16 ?? err.to;
            liveView.dispatch({ changes: { from: sFrom, to: sTo, insert: firstSug } });
            render();
          });
          chipRow.append(chip);
        }
        bodyWrap.append(chipRow);
      }

      row.append(numBtn, bodyWrap);
      listEl.append(row);
    }
  }

  function highlightActiveRow() {
    if (!listEl) return;
    for (const el of listEl.querySelectorAll(".fn-app-row")) {
      el.classList.toggle("is-active", parseInt(el.dataset.fnIndex, 10) === activeFnIndex);
    }
  }

  function open(focusIndex = null) {
    if (!panel) return;
    isOpen = true;
    panel.hidden = false;
    document.body.classList.add("has-footnote-apparatus");
    if (focusIndex !== null) activeFnIndex = focusIndex;
    render();
    if (focusIndex !== null) {
      const targetTa = listEl?.querySelector(`.fn-app-textarea[data-fn-index="${focusIndex}"]`);
      if (targetTa) {
        targetTa.scrollIntoView({ block: "nearest" });
        targetTa.focus();
      }
    }
  }

  function close() {
    if (!panel) return;
    isOpen = false;
    panel.hidden = true;
    document.body.classList.remove("has-footnote-apparatus");
  }

  function toggle() {
    if (isOpen) close();
    else open();
  }

  function onCursorChanged() {
    if (!isOpen) return;
    const view = getEditorView?.();
    if (!view) return;
    const head = view.state.selection.main.head;
    const hit = currentEntries.find((f) => head >= f.from && head <= f.to);
    if (hit && hit.index !== activeFnIndex) {
      activeFnIndex = hit.index;
      highlightActiveRow();
    } else if (mode === "visible" && !isSyncingFromPanel) {
      render();
    }
  }

  function onDocChanged() {
    if (isOpen && !isSyncingFromPanel) render();
  }

  modeAllBtn?.addEventListener("click", () => setMode("all"));
  modeVisBtn?.addEventListener("click", () => setMode("visible"));
  closeBtn?.addEventListener("click", close);
  spellBtn?.addEventListener("click", async () => {
    try {
      await onRunSpellcheck?.();
      render();
      notify?.("Fußnoten-Rechtschreibung aktualisiert.");
    } catch (err) {
      notify?.(`Prüfung fehlgeschlagen: ${err}`, true);
    }
  });

  document.addEventListener("keydown", (e) => {
    if (isOpen && e.key === "Escape" && panel.contains(document.activeElement)) {
      e.preventDefault();
      close();
      getEditorView?.()?.focus();
    }
  });

  return {
    open,
    close,
    toggle,
    render,
    onDocChanged,
    onCursorChanged,
    isOpen: () => isOpen,
  };
}
