const PIN_STORAGE_PREFIX = "sm-rs-pin-";

function readPinned(id) {
  try {
    return localStorage.getItem(PIN_STORAGE_PREFIX + id) === "1";
  } catch {
    return false;
  }
}

function savePinned(id, pinned) {
  try {
    localStorage.setItem(PIN_STORAGE_PREFIX + id, pinned ? "1" : "0");
  } catch {
    // localStorage optional
  }
}

/**
 * Steuert statische und dynamische (Plugin-)Overlay-Drawer mit vertikalen Rand-Reiter-Gruppen.
 * Öffnen verschiebt niemals das zentrierte Papierblatt.
 */
export function setupDrawers({ onCloseFocus, onDrawerToggle } = {}) {
  const stacks = {
    left: document.getElementById("tabs-left"),
    right: document.getElementById("tabs-right"),
  };

  const registry = new Map();

  function renderPanel(panel) {
    panel.drawer.classList.toggle("is-open", panel.open);
    panel.drawer.setAttribute("aria-hidden", String(!panel.open));
    panel.tab.setAttribute("aria-expanded", String(panel.open));
    panel.tab.classList.toggle("is-active", panel.open);
    panel.pin.classList.toggle("is-pinned", panel.pinned);
    panel.pin.setAttribute("aria-pressed", String(panel.pinned));
    panel.pin.textContent = panel.pinned ? "Angepinnt" : "Pin";
  }

  function setOpen(id, open) {
    const panel = registry.get(id);
    if (!panel) return;

    if (open) {
      // Auf derselben Seite jeweils nur einen un-angepinnten (oder offenen) Drawer anzeigen
      for (const other of registry.values()) {
        if (other.id !== id && other.side === panel.side && other.open) {
          other.open = false;
          renderPanel(other);
        }
      }
    }

    panel.open = open;
    renderPanel(panel);
    onDrawerToggle?.(id, open);
  }

  function togglePin(id) {
    const panel = registry.get(id);
    if (!panel) return;
    panel.pinned = !panel.pinned;
    savePinned(id, panel.pinned);
    renderPanel(panel);
  }

  function closeUnpinned() {
    let closedAny = false;
    for (const panel of registry.values()) {
      if (panel.open && !panel.pinned) {
        panel.open = false;
        renderPanel(panel);
        closedAny = true;
      }
    }
    if (closedAny && onCloseFocus) {
      onCloseFocus();
    }
  }

  function bindPanel({ id, side, tab, drawer, pin, dynamic = false }) {
    const panel = {
      id,
      side,
      tab,
      drawer,
      pin,
      open: false,
      pinned: readPinned(id),
      dynamic,
    };
    registry.set(id, panel);

    if (panel.pinned) {
      setOpen(id, true);
    } else {
      renderPanel(panel);
    }

    tab.addEventListener("click", (event) => {
      event.stopPropagation();
      setOpen(id, !panel.open);
    });

    pin.addEventListener("click", (event) => {
      event.stopPropagation();
      togglePin(id);
    });

    return panel;
  }

  function registerDrawer({ id, side = "right", label, title, mount }) {
    const safeSide = side === "left" ? "left" : "right";
    const key = `plugin-${id}`;
    if (registry.has(key)) {
      removeDrawer(key);
    }

    const tab = document.createElement("button");
    tab.type = "button";
    tab.className = `edge-tab sm-tab edge-tab-${safeSide}`;
    tab.textContent = label || title || id;
    tab.setAttribute("aria-controls", `drawer-${key}`);
    tab.setAttribute("aria-expanded", "false");
    stacks[safeSide].appendChild(tab);

    const drawer = document.createElement("aside");
    drawer.id = `drawer-${key}`;
    drawer.className = `drawer sm-drawer drawer-${safeSide}`;
    drawer.setAttribute("aria-label", title || label || id);
    drawer.setAttribute("aria-hidden", "true");

    const header = document.createElement("div");
    header.className = "drawer-header";

    const heading = document.createElement("h2");
    heading.className = "drawer-title";
    heading.textContent = title || label || id;

    const pin = document.createElement("button");
    pin.type = "button";
    pin.className = "pin-btn";
    pin.setAttribute("aria-pressed", "false");
    pin.title = "Panel anpinnen";
    pin.textContent = "Pin";

    header.append(heading, pin);

    const body = document.createElement("div");
    body.className = "drawer-section drawer-grow";
    drawer.append(header, body);
    document.body.appendChild(drawer);

    bindPanel({ id: key, side: safeSide, tab, drawer, pin, dynamic: true });

    if (typeof mount === "function") {
      mount(body);
    }

    return () => removeDrawer(key);
  }

  function removeDrawer(id) {
    const panel = registry.get(id);
    if (!panel || !panel.dynamic) return;
    panel.tab.remove();
    panel.drawer.remove();
    registry.delete(id);
  }

  // Eingebaute Drawer registrieren (Links = Das Buch, Rechts = Die Werkbank)
  bindPanel({
    id: "left",
    side: "left",
    tab: document.getElementById("tab-left"),
    drawer: document.getElementById("drawer-left"),
    pin: document.getElementById("pin-left"),
  });
  bindPanel({
    id: "notes",
    side: "left",
    tab: document.getElementById("tab-notes"),
    drawer: document.getElementById("drawer-notes"),
    pin: document.getElementById("pin-notes"),
  });
  bindPanel({
    id: "sources",
    side: "left",
    tab: document.getElementById("tab-sources"),
    drawer: document.getElementById("drawer-sources"),
    pin: document.getElementById("pin-sources"),
  });
  bindPanel({
    id: "export",
    side: "left",
    tab: document.getElementById("tab-export"),
    drawer: document.getElementById("drawer-export"),
    pin: document.getElementById("pin-export"),
  });
  bindPanel({
    id: "workshops",
    side: "right",
    tab: document.getElementById("tab-workshops"),
    drawer: document.getElementById("drawer-workshops"),
    pin: document.getElementById("pin-workshops"),
  });
  bindPanel({
    id: "lektorat",
    side: "right",
    tab: document.getElementById("tab-lektorat"),
    drawer: document.getElementById("drawer-lektorat"),
    pin: document.getElementById("pin-lektorat"),
  });
  bindPanel({
    id: "atmosphere",
    side: "right",
    tab: document.getElementById("tab-atmosphere"),
    drawer: document.getElementById("drawer-atmosphere"),
    pin: document.getElementById("pin-atmosphere"),
  });
  bindPanel({
    id: "plugins",
    side: "right",
    tab: document.getElementById("tab-plugins"),
    drawer: document.getElementById("drawer-plugins"),
    pin: document.getElementById("pin-plugins"),
  });
  if (document.getElementById("tab-dictation") && document.getElementById("drawer-dictation")) {
    bindPanel({
      id: "dictation",
      side: "right",
      tab: document.getElementById("tab-dictation"),
      drawer: document.getElementById("drawer-dictation"),
      pin: document.getElementById("pin-dictation"),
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

  function resolveAlias(id) {
    return id === "right" ? "export" : id;
  }

  return {
    open: (id) => setOpen(resolveAlias(id), true),
    close: (id) => setOpen(resolveAlias(id), false),
    toggle: (id) => {
      const key = resolveAlias(id);
      const p = registry.get(key);
      if (p) setOpen(key, !p.open);
    },
    registerDrawer,
    closeUnpinned,
  };
}
