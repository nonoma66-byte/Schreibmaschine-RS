const MAX_COLS = 80;
const SLOT_COUNT = 3;

function buildThemeAssetUrl(themeBaseUrl, themeId, relPath) {
  if (!relPath) return "";
  const trimmed = String(relPath).trim();
  if (/^(https?:|data:|sm-theme:)/i.test(trimmed)) return trimmed;
  if (!themeBaseUrl || !themeId) return "";
  const cleanRel = trimmed.replace(/^\.?\//, "");
  return `${themeBaseUrl.replace(/\/+$/, "")}/${encodeURIComponent(themeId)}/${cleanRel
    .split("/")
    .map((s) => encodeURIComponent(s))
    .join("/")}`;
}

function normalizeSlots(list) {
  const out = [];
  for (let i = 0; i < SLOT_COUNT; i += 1) {
    const raw = Array.isArray(list) ? list[i] : null;
    out.push({
      command: typeof raw?.command === "string" ? raw.command.trim() : "",
      label: typeof raw?.label === "string" ? raw.label.trim().slice(0, 4) : "",
    });
  }
  return out;
}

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
 * Ruhiges, themenfähiges Lineal mit 3+3 frei belegbaren Knopf-Slots (Theme-Rohling + Rechtsklick-Konfiguration).
 */
export function setupRuler(rulerEl, { onBell, getCommands, onSaveButtons, onUiClick } = {}) {
  if (!rulerEl) {
    return {
      setVisible: () => {},
      setStyle: () => {},
      setBellConfig: () => {},
      setButtons: () => {},
      setThemeRuler: () => {},
      updateCursor: () => {},
    };
  }

  const bellTracker = createBellTracker();
  let glowTimer = null;
  let bellCol = 72;
  let buttons = {
    left: normalizeSlots([
      { command: "format.heading1", label: "H1" },
      { command: "format.bold", label: "B" },
      { command: "format.italic", label: "I" },
    ]),
    right: normalizeSlots([
      { command: "glyphen.open", label: "Ↄ" },
      { command: "core.insertImage", label: "IMG" },
      { command: "core.exportPdf", label: "PDF" },
    ]),
  };
  let themeRuler = null;
  let activeMenu = null;

  const leftGroup = document.createElement("div");
  leftGroup.className = "ruler-btn-group ruler-btn-group-left";

  const rightGroup = document.createElement("div");
  rightGroup.className = "ruler-btn-group ruler-btn-group-right";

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
  rulerEl.append(leftGroup, track, readout, rightGroup);

  function closeSlotMenu() {
    if (activeMenu) {
      activeMenu.remove();
      activeMenu = null;
    }
  }

  function applyThemeBlankToStyle() {
    if (!themeRuler?.rulerConfig) {
      rulerEl.style.removeProperty("--ruler-btn-img");
      rulerEl.style.removeProperty("--ruler-btn-pressed-img");
      rulerEl.style.removeProperty("--ruler-btn-text");
      rulerEl.classList.remove("has-btn-image", "is-btn-engraved");
      return;
    }
    const { themeId, themeBaseUrl, rulerConfig } = themeRuler;
    const imgUrl = buildThemeAssetUrl(themeBaseUrl, themeId, rulerConfig.button_image);
    const pressedUrl = buildThemeAssetUrl(themeBaseUrl, themeId, rulerConfig.button_pressed_image);
    if (imgUrl) {
      rulerEl.style.setProperty("--ruler-btn-img", `url("${imgUrl}")`);
      rulerEl.classList.add("has-btn-image");
    } else {
      rulerEl.style.removeProperty("--ruler-btn-img");
      rulerEl.classList.remove("has-btn-image");
    }
    if (pressedUrl) {
      rulerEl.style.setProperty("--ruler-btn-pressed-img", `url("${pressedUrl}")`);
    } else {
      rulerEl.style.removeProperty("--ruler-btn-pressed-img");
    }
    if (rulerConfig.button_text_color) {
      rulerEl.style.setProperty("--ruler-btn-text", rulerConfig.button_text_color);
    } else {
      rulerEl.style.removeProperty("--ruler-btn-text");
    }
    rulerEl.classList.toggle("is-btn-engraved", rulerConfig.button_engraved !== false);
  }

  function openSlotMenu(side, index, anchorEl) {
    closeSlotMenu();
    const slot = buttons[side][index];
    const commands = (typeof getCommands === "function" ? getCommands() : []) || [];

    const menu = document.createElement("div");
    menu.id = "ruler-slot-menu";
    menu.className = "ruler-slot-menu sm-modal";
    menu.setAttribute("role", "dialog");
    menu.setAttribute("aria-label", "Lineal-Knopf belegen");

    const title = document.createElement("div");
    title.className = "section-label";
    title.textContent = `Slot ${side === "left" ? "Links" : "Rechts"} ${index + 1}`;

    const cmdSel = document.createElement("select");
    cmdSel.className = "field-control sm-input";
    const emptyOpt = document.createElement("option");
    emptyOpt.value = "";
    emptyOpt.textContent = "— Unbelegt —";
    cmdSel.appendChild(emptyOpt);

    for (const cmd of commands) {
      const opt = document.createElement("option");
      opt.value = cmd.id;
      opt.textContent = cmd.title;
      cmdSel.appendChild(opt);
    }
    cmdSel.value = slot.command || "";

    const labelInput = document.createElement("input");
    labelInput.type = "text";
    labelInput.className = "field-control sm-input";
    labelInput.maxLength = 4;
    labelInput.placeholder = "Label (1–3 Zeichen, z. B. H1)";
    labelInput.value = slot.label || "";

    const actions = document.createElement("div");
    actions.className = "ruler-slot-menu-actions";

    const clearBtn = document.createElement("button");
    clearBtn.type = "button";
    clearBtn.className = "btn sm-btn";
    clearBtn.textContent = "Leeren";
    clearBtn.addEventListener("click", () => {
      buttons[side][index] = { command: "", label: "" };
      renderButtons();
      onSaveButtons?.(buttons);
      closeSlotMenu();
    });

    const saveBtn = document.createElement("button");
    saveBtn.type = "button";
    saveBtn.className = "btn sm-btn btn-primary";
    saveBtn.textContent = "Speichern";
    saveBtn.addEventListener("click", () => {
      const cmdId = cmdSel.value;
      const lbl = labelInput.value.trim().slice(0, 4) || (cmdId ? cmdId.split(".").pop().slice(0, 3).toUpperCase() : "");
      buttons[side][index] = { command: cmdId, label: cmdId ? lbl : "" };
      renderButtons();
      onSaveButtons?.(buttons);
      closeSlotMenu();
    });

    actions.append(clearBtn, saveBtn);
    menu.append(title, cmdSel, labelInput, actions);
    document.body.appendChild(menu);

    const rect = anchorEl.getBoundingClientRect();
    const menuW = 240;
    const left = Math.max(8, Math.min(window.innerWidth - menuW - 8, rect.left));
    const top = Math.max(40, Math.min(window.innerHeight - 190, rect.bottom + 6));
    menu.style.left = `${Math.round(left)}px`;
    menu.style.top = `${Math.round(top)}px`;

    activeMenu = menu;
    cmdSel.focus();
  }

  function renderGroup(groupEl, side) {
    groupEl.innerHTML = "";
    const cmds = (typeof getCommands === "function" ? getCommands() : []) || [];
    buttons[side].forEach((slot, idx) => {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "ruler-btn";
      btn.dataset.side = side;
      btn.dataset.index = String(idx);
      const isEmpty = !slot.command;
      btn.classList.toggle("is-empty", isEmpty);

      if (isEmpty) {
        btn.textContent = "·";
        btn.title = "Unbelegter Slot (Rechtsklick zum Belegen)";
      } else {
        const meta = cmds.find((c) => c.id === slot.command);
        btn.textContent = slot.label || "?";
        btn.title = meta
          ? `${meta.title} (Rechtsklick zum Ändern)`
          : `${slot.command} (Rechtsklick zum Ändern)`;
      }

      btn.addEventListener("mousedown", (e) => {
        if (e.button === 0) e.preventDefault();
      });
      btn.addEventListener("click", (e) => {
        e.stopPropagation();
        if (!slot.command) {
          openSlotMenu(side, idx, btn);
          return;
        }
        const all = (typeof getCommands === "function" ? getCommands() : []) || [];
        const target = all.find((c) => c.id === slot.command);
        if (target && typeof target.run === "function") {
          onUiClick?.();
          Promise.resolve(target.run()).catch(() => {});
        }
      });
      btn.addEventListener("contextmenu", (e) => {
        e.preventDefault();
        e.stopPropagation();
        openSlotMenu(side, idx, btn);
      });

      groupEl.appendChild(btn);
    });
  }

  function renderButtons() {
    renderGroup(leftGroup, "left");
    renderGroup(rightGroup, "right");
  }

  document.addEventListener("mousedown", (event) => {
    if (activeMenu && !activeMenu.contains(event.target)) {
      closeSlotMenu();
    }
  });
  document.addEventListener("keydown", (event) => {
    if (event.key === "Escape" && activeMenu) {
      closeSlotMenu();
    }
  });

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
  renderButtons();

  return {
    setVisible(visible) {
      rulerEl.classList.toggle("is-hidden", !visible);
      if (!visible) closeSlotMenu();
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
    setButtons(nextButtons) {
      buttons = {
        left: normalizeSlots(nextButtons?.left),
        right: normalizeSlots(nextButtons?.right),
      };
      renderButtons();
    },
    setThemeRuler({ themeId, themeBaseUrl, rulerConfig }) {
      themeRuler = { themeId, themeBaseUrl, rulerConfig };
      applyThemeBlankToStyle();
      renderButtons();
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
