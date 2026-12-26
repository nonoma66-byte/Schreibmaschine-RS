import { getLockKeyStates, isTauriRuntime } from "../api/tauri.js";

const VALID_STYLES = new Set(["badge", "glow", "hud", "off"]);

function resolveStyle(configured) {
  const clean = String(configured || "auto").trim().toLowerCase();
  if (clean === "led") return "hud";
  if (VALID_STYLES.has(clean)) return clean;
  try {
    const fromTheme = getComputedStyle(document.documentElement)
      .getPropertyValue("--indicator-style")
      .trim()
      .replace(/^["']|["']$/g, "")
      .toLowerCase();
    if (fromTheme === "led") return "hud";
    if (VALID_STYLES.has(fromTheme)) return fromTheme;
  } catch {
    // fallback
  }
  return "badge";
}

/**
 * Event-gesteuerter CapsLock-/NumLock-Indikator (0 % Idle-Last, kein Polling).
 * Aktualisiert beim Tippen über `getModifierState` und beim Start/Fensterfokus über Rust `GetKeyState`.
 */
export function setupLockKeys() {
  const container = document.getElementById("lock-keys");
  const capsEl = document.getElementById("ind-caps");
  const numEl = document.getElementById("ind-num");
  const focusDot = document.getElementById("focus-caps-dot");

  let configuredStyle = "auto";
  let effectiveStyle = resolveStyle("auto");
  let focusMode = false;
  let capsInFocusMode = true;
  let capsActive = false;
  let numActive = false;

  function render() {
    effectiveStyle = resolveStyle(configuredStyle);
    const isOff = effectiveStyle === "off";

    if (container) {
      container.hidden = isOff;
      container.setAttribute("data-indicator-style", effectiveStyle);
    }
    if (capsEl) {
      capsEl.classList.toggle("is-on", capsActive);
      capsEl.setAttribute("aria-pressed", String(capsActive));
      capsEl.title = capsActive ? "Feststelltaste (CAPS) ist aktiv" : "Feststelltaste (CAPS) aus";
    }
    if (numEl) {
      numEl.hidden = focusMode;
      numEl.classList.toggle("is-on", numActive);
      numEl.setAttribute("aria-pressed", String(numActive));
      numEl.title = numActive ? "Nummernblock (NUM) ist aktiv" : "Nummernblock (NUM) aus";
    }
    if (focusDot) {
      focusDot.hidden = !(focusMode && capsInFocusMode && capsActive && !isOff);
      focusDot.setAttribute("data-indicator-style", effectiveStyle);
    }
  }

  function handleModifierEvent(event) {
    if (typeof event.getModifierState !== "function") return;
    const nextCaps = Boolean(event.getModifierState("CapsLock"));
    const nextNum = Boolean(event.getModifierState("NumLock"));
    if (nextCaps !== capsActive || nextNum !== numActive) {
      capsActive = nextCaps;
      numActive = nextNum;
      render();
    }
  }

  async function refreshFromBackend() {
    if (!isTauriRuntime()) return;
    try {
      const states = await getLockKeyStates();
      if (!states) return;
      capsActive = Boolean(states.caps_lock);
      numActive = Boolean(states.num_lock);
      render();
    } catch {
      // non-fatal
    }
  }

  function setConfig({ style, focusMode: nextFocus, capsInFocusMode: nextCapsFocus } = {}) {
    if (style !== undefined) configuredStyle = style;
    if (nextFocus !== undefined) focusMode = Boolean(nextFocus);
    if (nextCapsFocus !== undefined) capsInFocusMode = Boolean(nextCapsFocus);
    render();
  }

  function refreshThemeStyle() {
    render();
  }

  function onFocus() {
    refreshFromBackend();
  }

  window.addEventListener("keydown", handleModifierEvent, { passive: true, capture: true });
  window.addEventListener("keyup", handleModifierEvent, { passive: true, capture: true });
  window.addEventListener("focus", onFocus);

  render();

  return {
    refreshFromBackend,
    setConfig,
    refreshThemeStyle,
    destroy() {
      window.removeEventListener("keydown", handleModifierEvent, { capture: true });
      window.removeEventListener("keyup", handleModifierEvent, { capture: true });
      window.removeEventListener("focus", onFocus);
    },
  };
}
