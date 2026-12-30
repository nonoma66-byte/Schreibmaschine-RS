import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";

import { isTauriRuntime } from "../api/tauri.js";

/**
 * Steuert die eigene, theme-fähige HTML-Titelleiste (34 px) inkl.
 * Schnellaktionen, Fenstersteuerung, Fokus-Modus-Auto-Hide, Speicher-Lämpchen und Tagesziel-Faden.
 */
export function setupTitlebar({
  onNewFile,
  onOpenFile,
  onSaveFile,
  onUndo,
  onRedo,
  onFind,
  onTogglePreview,
  onOpenPalette,
  onToggleGhostwriter,
  onToggleFocus,
  onToggleAtmosphere,
  onOpenHelp,
  onOpenAbout,
} = {}) {
  const bar = document.getElementById("titlebar");
  const titleEl = document.getElementById("tb-doc-title");
  const dirtyEl = document.getElementById("tb-dirty");
  const lampEl = document.getElementById("tb-save-lamp");
  const minBtn = document.getElementById("tb-min");
  const maxBtn = document.getElementById("tb-max");
  const closeBtn = document.getElementById("tb-close");
  const goalBar = document.getElementById("daily-goal-bar");
  const goalFill = document.getElementById("daily-goal-fill");

  const gwBtn = document.getElementById("tb-ghostwriter-btn");
  const focusBtn = document.getElementById("tb-focus-btn");
  const atmoBtn = document.getElementById("tb-atmo-btn");

  let visible = true;
  let focusMode = false;
  let peeking = false;
  let lampTimer = null;
  let appWin = null;
  let unlistenResize = null;

  function renderMaximizeGlyph(isMax) {
    if (!maxBtn) return;
    maxBtn.title = isMax ? "Wiederherstellen" : "Maximieren";
    maxBtn.setAttribute("aria-label", maxBtn.title);
    maxBtn.textContent = isMax ? "❐" : "□";
  }

  async function syncMaximizedState() {
    if (!appWin) return;
    try {
      const isMax = await appWin.isMaximized();
      renderMaximizeGlyph(Boolean(isMax));
      bar?.classList.toggle("is-maximized", Boolean(isMax));
    } catch {
      // non-fatal
    }
  }

  function setPeek(next) {
    if (peeking === next) return;
    peeking = next;
    bar?.classList.toggle("is-peek", peeking);
  }

  function onFocusMouseMove(event) {
    if (!focusMode || !visible) return;
    if (event.clientY <= 6) {
      setPeek(true);
    } else if (peeking && event.clientY > 44) {
      setPeek(false);
    }
  }

  function onFocusMouseLeave() {
    if (focusMode && peeking) {
      setPeek(false);
    }
  }

  function bindFocusListeners(active) {
    if (active) {
      document.addEventListener("mousemove", onFocusMouseMove, { passive: true });
      document.addEventListener("mouseleave", onFocusMouseLeave, { passive: true });
    } else {
      document.removeEventListener("mousemove", onFocusMouseMove);
      document.removeEventListener("mouseleave", onFocusMouseLeave);
      setPeek(false);
    }
  }

  function bindAction(id, handler) {
    const el = document.getElementById(id);
    if (!el || typeof handler !== "function") return;
    el.addEventListener("click", (event) => {
      event.stopPropagation();
      handler();
    });
  }

  bindAction("tb-brand-btn", onOpenAbout);
  bindAction("tb-new-btn", onNewFile);
  bindAction("tb-open-btn", onOpenFile);
  bindAction("tb-save-btn", onSaveFile);
  bindAction("tb-undo-btn", onUndo);
  bindAction("tb-redo-btn", onRedo);
  bindAction("tb-find-btn", onFind);
  bindAction("tb-preview-btn", onTogglePreview);
  bindAction("tb-cmd-btn", onOpenPalette);
  bindAction("tb-ghostwriter-btn", onToggleGhostwriter);
  bindAction("tb-focus-btn", onToggleFocus);
  bindAction("tb-atmo-btn", onToggleAtmosphere);
  bindAction("tb-help-btn", onOpenHelp);
  bindAction("tb-about-btn", onOpenAbout);

  if (isTauriRuntime()) {
    try {
      appWin = getCurrentWebviewWindow();
      syncMaximizedState();
      appWin
        .onResized(() => {
          syncMaximizedState();
        })
        .then((fn) => {
          unlistenResize = fn;
        })
        .catch(() => {});
    } catch {
      appWin = null;
    }
  }

  if (minBtn) {
    minBtn.addEventListener("click", (event) => {
      event.stopPropagation();
      appWin?.minimize().catch(() => {});
    });
  }

  if (maxBtn) {
    maxBtn.addEventListener("click", (event) => {
      event.stopPropagation();
      appWin?.toggleMaximize().then(syncMaximizedState).catch(() => {});
    });
  }

  if (closeBtn) {
    closeBtn.addEventListener("click", (event) => {
      event.stopPropagation();
      appWin?.close().catch(() => {});
    });
  }

  if (bar) {
    bar.addEventListener("dblclick", (event) => {
      if (event.target.closest("button, input, select")) return;
      appWin?.toggleMaximize().then(syncMaximizedState).catch(() => {});
    });
  }

  function setVisible(nextVisible) {
    visible = Boolean(nextVisible);
    if (bar) bar.hidden = !visible;
    document.body.classList.toggle("has-custom-titlebar", visible);
    if (!visible) {
      bindFocusListeners(false);
    } else if (focusMode) {
      bindFocusListeners(true);
    }
  }

  function setFocusMode(nextFocus) {
    const next = Boolean(nextFocus);
    if (focusMode !== next) {
      focusMode = next;
      bindFocusListeners(focusMode && visible);
    }
    if (focusBtn) {
      focusBtn.classList.toggle("is-active", focusMode);
      focusBtn.setAttribute("aria-pressed", String(focusMode));
    }
  }

  function setButtonStates({ ghostwriterEnabled, focusMode: fm, atmosphereEnabled } = {}) {
    if (gwBtn && ghostwriterEnabled !== undefined) {
      const on = Boolean(ghostwriterEnabled);
      gwBtn.classList.toggle("is-active", on);
      gwBtn.setAttribute("aria-pressed", String(on));
    }
    if (focusBtn && fm !== undefined) {
      const on = Boolean(fm);
      focusBtn.classList.toggle("is-active", on);
      focusBtn.setAttribute("aria-pressed", String(on));
    }
    if (atmoBtn && atmosphereEnabled !== undefined) {
      const on = Boolean(atmosphereEnabled);
      atmoBtn.classList.toggle("is-muted", !on);
      atmoBtn.setAttribute("aria-pressed", String(on));
      atmoBtn.title = on
        ? "Ton & Atmosphäre stummschalten (Strg+Alt+A)"
        : "Ton & Atmosphäre aktivieren (Strg+Alt+A)";
    }
  }

  function setTitle({ projectTitle, fileName, dirty } = {}) {
    if (titleEl) {
      const name = fileName || "Unbenannt.typ";
      titleEl.textContent = projectTitle ? `${projectTitle} — ${name}` : name;
      titleEl.title = titleEl.textContent;
    }
    if (dirtyEl) {
      dirtyEl.hidden = !dirty;
    }
  }

  function flashSaveLamp() {
    if (!lampEl) return;
    lampEl.classList.remove("is-lit");
    void lampEl.offsetWidth;
    lampEl.classList.add("is-lit");
    if (lampTimer) clearTimeout(lampTimer);
    lampTimer = setTimeout(() => {
      lampEl.classList.remove("is-lit");
    }, 950);
  }

  function updateDailyGoal(words, goal) {
    if (!goalBar || !goalFill) return;
    const target = Number(goal) || 0;
    if (target <= 0) {
      goalBar.hidden = true;
      goalFill.style.width = "0%";
      return;
    }
    const pct = Math.max(0, Math.min(100, (Math.max(0, Number(words) || 0) / target) * 100));
    goalBar.hidden = false;
    goalFill.style.width = `${pct.toFixed(1)}%`;
    goalBar.classList.toggle("is-complete", pct >= 100);
    goalBar.title = `Tagesziel: ${words} / ${target} Wörter (${Math.round(pct)} %)`;
  }

  function destroy() {
    bindFocusListeners(false);
    if (lampTimer) clearTimeout(lampTimer);
    if (typeof unlistenResize === "function") unlistenResize();
  }

  setVisible(true);

  return {
    setVisible,
    setFocusMode,
    setButtonStates,
    setTitle,
    flashSaveLamp,
    updateDailyGoal,
    destroy,
  };
}
