const MAX_COLS = 80;

/**
 * Reiner Zustands-Tracker für die Wagenrücklauf-Klingel (1× pro Zeile beim Überschreiten der Grenze).
 */
export function createBellTracker({ column = 72, enabled = true } = {}) {
  let bellCol = Math.max(40, Math.min(80, Number(column) || 72));
  let isEnabled = Boolean(enabled);
  let lastLine = -1;
  let rangOnLine = false;

  return {
    setConfig({ column: nextCol, enabled: nextEnabled }) {
      if (nextCol !== undefined) {
        bellCol = Math.max(40, Math.min(80, Number(nextCol) || 72));
      }
      if (nextEnabled !== undefined) {
        isEnabled = Boolean(nextEnabled);
      }
    },
    check({ line, column: curCol, typed = false }) {
      if (line !== lastLine) {
        lastLine = line;
        rangOnLine = false;
      } else if (curCol < bellCol - 4) {
        rangOnLine = false;
      }
      if (typed && isEnabled && !rangOnLine && curCol >= bellCol) {
        rangOnLine = true;
        return true;
      }
      return false;
    },
  };
}

/**
 * Ruhiges, themenfähiges Lineal am oberen Rand des Papierblatts (verschiebt den Textfluss nicht).
 */
export function setupRuler(rulerEl, { onBell } = {}) {
  if (!rulerEl) {
    return {
      setVisible: () => {},
      setStyle: () => {},
      setBellConfig: () => {},
      updateCursor: () => {},
    };
  }

  const bellTracker = createBellTracker();
  let glowTimer = null;
  let bellCol = 72;

  const track = document.createElement("div");
  track.className = "ruler-track";

  const warnZone = document.createElement("div");
  warnZone.className = "ruler-warn-zone";

  const ticksWrap = document.createElement("div");
  ticksWrap.className = "ruler-ticks";

  for (let c = 0; c <= MAX_COLS; c += 2) {
    const tick = document.createElement("span");
    tick.className = "ruler-tick";
    if (c % 10 === 0) tick.classList.add("is-major");
    else if (c % 5 === 0) tick.classList.add("is-mid");
    tick.style.left = `${(c / MAX_COLS) * 100}%`;
    ticksWrap.append(tick);

    if (c > 0 && c % 10 === 0 && c < MAX_COLS) {
      const num = document.createElement("span");
      num.className = "ruler-num";
      num.style.left = `${(c / MAX_COLS) * 100}%`;
      num.textContent = String(c);
      ticksWrap.append(num);
    }
  }

  const cursorNotch = document.createElement("div");
  cursorNotch.className = "ruler-cursor";

  const readout = document.createElement("div");
  readout.className = "ruler-readout";
  readout.textContent = "Sp. 1";

  track.append(warnZone, ticksWrap, cursorNotch);
  rulerEl.innerHTML = "";
  rulerEl.append(track, readout);

  function updateWarnZone() {
    const clamped = Math.max(40, Math.min(MAX_COLS, bellCol));
    warnZone.style.left = `${(clamped / MAX_COLS) * 100}%`;
    warnZone.style.right = "0%";
  }

  function flashBell() {
    rulerEl.classList.remove("is-bell-glow");
    void rulerEl.offsetWidth;
    rulerEl.classList.add("is-bell-glow");
    if (glowTimer) clearTimeout(glowTimer);
    glowTimer = setTimeout(() => {
      rulerEl.classList.remove("is-bell-glow");
    }, 520);
  }

  updateWarnZone();

  return {
    setVisible(visible) {
      rulerEl.classList.toggle("is-hidden", !visible);
    },
    setStyle(style) {
      const valid = style === "steel" || style === "minimal" ? style : "brass";
      rulerEl.setAttribute("data-ruler-style", valid);
    },
    setBellConfig({ enabled, column }) {
      if (column !== undefined) {
        bellCol = Math.max(40, Math.min(80, Number(column) || 72));
        updateWarnZone();
      }
      bellTracker.setConfig({ enabled, column: bellCol });
    },
    updateCursor({ line, column, typed = false }) {
      const displayCol = Math.max(1, column);
      const ratio = Math.min(1, Math.max(0, (displayCol - 1) / MAX_COLS));
      cursorNotch.style.left = `${ratio * 100}%`;
      readout.textContent = `Sp. ${displayCol}`;

      if (bellTracker.check({ line, column: displayCol, typed })) {
        flashBell();
        if (onBell) onBell();
      }
    },
  };
}
