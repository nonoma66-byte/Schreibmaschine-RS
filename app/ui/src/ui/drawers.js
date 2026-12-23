const PIN_STORAGE_PREFIX = "sm-rs-pin-";

function readPinned(side) {
  try {
    return localStorage.getItem(PIN_STORAGE_PREFIX + side) === "1";
  } catch {
    return false;
  }
}

function savePinned(side, pinned) {
  try {
    localStorage.setItem(PIN_STORAGE_PREFIX + side, pinned ? "1" : "0");
  } catch {
    // localStorage optional
  }
}

/**
 * Steuert den linken und rechten Overlay-Drawer (ohne das Papierblatt zu verschieben).
 */
export function setupDrawers({ onCloseFocus } = {}) {
  const panels = {
    left: {
      tab: document.getElementById("tab-left"),
      drawer: document.getElementById("drawer-left"),
      pin: document.getElementById("pin-left"),
      open: false,
      pinned: readPinned("left"),
    },
    right: {
      tab: document.getElementById("tab-right"),
      drawer: document.getElementById("drawer-right"),
      pin: document.getElementById("pin-right"),
      open: false,
      pinned: readPinned("right"),
    },
  };

  function render(side) {
    const p = panels[side];
    p.drawer.classList.toggle("is-open", p.open);
    p.drawer.setAttribute("aria-hidden", String(!p.open));
    p.tab.setAttribute("aria-expanded", String(p.open));
    p.tab.classList.toggle("is-hidden", p.open);
    p.pin.classList.toggle("is-pinned", p.pinned);
    p.pin.setAttribute("aria-pressed", String(p.pinned));
    p.pin.textContent = p.pinned ? "Angepinnt" : "Pin";
  }

  function setOpen(side, open) {
    panels[side].open = open;
    render(side);
  }

  function togglePin(side) {
    const p = panels[side];
    p.pinned = !p.pinned;
    savePinned(side, p.pinned);
    render(side);
  }

  function closeUnpinned() {
    let closedAny = false;
    for (const side of ["left", "right"]) {
      const p = panels[side];
      if (p.open && !p.pinned) {
        p.open = false;
        render(side);
        closedAny = true;
      }
    }
    if (closedAny && onCloseFocus) {
      onCloseFocus();
    }
  }

  for (const side of ["left", "right"]) {
    const p = panels[side];
    if (p.pinned) p.open = true;
    render(side);

    p.tab.addEventListener("click", (event) => {
      event.stopPropagation();
      setOpen(side, !p.open);
    });

    p.pin.addEventListener("click", (event) => {
      event.stopPropagation();
      togglePin(side);
    });
  }

  const desk = document.getElementById("desk");
  desk.addEventListener("mousedown", (event) => {
    if (event.target.closest(".drawer") || event.target.closest(".edge-tab")) {
      return;
    }
    closeUnpinned();
  });

  document.addEventListener("keydown", (event) => {
    if (event.key === "Escape") {
      closeUnpinned();
    }
  });

  return {
    open: (side) => setOpen(side, true),
    close: (side) => setOpen(side, false),
    closeUnpinned,
  };
}
