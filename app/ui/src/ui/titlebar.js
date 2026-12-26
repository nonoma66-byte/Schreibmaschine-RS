import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";

import { isTauriRuntime } from "../api/tauri.js";

/**
 * Steuert die eigene, theme-fähige HTML-Titelleiste (34 px) inkl.
 * Fenstersteuerung, Fokus-Modus-Auto-Hide, Speicher-Lämpchen und Tagesziel-Faden.
 */
export function setupTitlebar({ onOpenPalette } = {}) {
  const bar = document.getElementById("titlebar");
  const titleEl = document.getElementById("tb-doc-title");
  const dirtyEl = document.getElementById("tb-dirty");
  const lampEl = document.getElementById("tb-save-lamp");
  const cmdBtn = document.getElementById("tb-cmd-btn");
  const minBtn = document.getElementById("tb-min");
  const maxBtn = document.getElementById("tb-max");
  const closeBtn = document.getElementById("tb-close");
  const goalBar = document.getElementById("daily-goal-bar");
  const goalFill = document.getElementById("daily-goal-fill");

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

  if (cmdBtn) {
    cmdBtn.addEventListener("click", (event) => {
      event.stopPropagation();
      onOpenPalette?.();
    });
  }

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
    if (focusMode === next) return;
    focusMode = next;
    bindFocusListeners(focusMode && visible);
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
    setTitle,
    flashSaveLamp,
    updateDailyGoal,
    destroy,
  };
}
