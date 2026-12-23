function formatShortcutLabel(shortcut) {
  if (!shortcut) return "";
  return shortcut
    .replace(/Mod/gi, "Strg")
    .replace(/Shift/gi, "Umschalt")
    .replace(/Alt/gi, "Alt")
    .replace(/-/g, "+");
}

/**
 * Schnelle Befehlspalette (`Strg+P`) für Kern- und Plugin-Befehle.
 */
export function setupCommandPalette({ getCommands, onCloseFocus }) {
  const backdrop = document.getElementById("cmd-palette-backdrop");
  const input = document.getElementById("cmd-palette-input");
  const list = document.getElementById("cmd-palette-list");

  let isOpen = false;
  let filtered = [];
  let activeIndex = 0;

  function render() {
    list.innerHTML = "";
    if (filtered.length === 0) {
      const empty = document.createElement("li");
      empty.className = "cmd-palette-empty";
      empty.textContent = "Kein passender Befehl gefunden.";
      list.appendChild(empty);
      return;
    }

    filtered.forEach((cmd, idx) => {
      const li = document.createElement("li");
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "cmd-palette-item";
      btn.classList.toggle("is-active", idx === activeIndex);

      const title = document.createElement("span");
      title.className = "cmd-palette-title";
      title.textContent = cmd.title;

      const meta = document.createElement("span");
      meta.className = "cmd-palette-meta";
      if (cmd.shortcut) {
        const kbd = document.createElement("kbd");
        kbd.textContent = formatShortcutLabel(cmd.shortcut);
        meta.appendChild(kbd);
      } else if (cmd.source) {
        meta.textContent = cmd.source;
      }

      btn.append(title, meta);
      btn.addEventListener("mouseenter", () => {
        activeIndex = idx;
        renderActiveOnly();
      });
      btn.addEventListener("click", () => executeIndex(idx));
      li.appendChild(btn);
      list.appendChild(li);
    });
  }

  function renderActiveOnly() {
    const items = list.querySelectorAll(".cmd-palette-item");
    items.forEach((el, idx) => el.classList.toggle("is-active", idx === activeIndex));
  }

  function filterCommands() {
    const query = input.value.trim().toLowerCase();
    const all = getCommands();
    filtered = query
      ? all.filter(
          (c) =>
            c.title.toLowerCase().includes(query) ||
            c.id.toLowerCase().includes(query) ||
            (c.source && c.source.toLowerCase().includes(query)),
        )
      : all;
    activeIndex = 0;
    render();
  }

  function open() {
    isOpen = true;
    input.value = "";
    backdrop.hidden = false;
    filterCommands();
    input.focus();
  }

  function close() {
    if (!isOpen) return;
    isOpen = false;
    backdrop.hidden = true;
    if (onCloseFocus) onCloseFocus();
  }

  function executeIndex(idx) {
    const cmd = filtered[idx];
    if (!cmd) return;
    close();
    Promise.resolve(cmd.run()).catch(() => {});
  }

  input.addEventListener("input", filterCommands);
  input.addEventListener("keydown", (event) => {
    if (event.key === "Escape") {
      event.preventDefault();
      close();
    } else if (event.key === "ArrowDown") {
      event.preventDefault();
      if (filtered.length > 0) {
        activeIndex = (activeIndex + 1) % filtered.length;
        renderActiveOnly();
      }
    } else if (event.key === "ArrowUp") {
      event.preventDefault();
      if (filtered.length > 0) {
        activeIndex = (activeIndex - 1 + filtered.length) % filtered.length;
        renderActiveOnly();
      }
    } else if (event.key === "Enter") {
      event.preventDefault();
      executeIndex(activeIndex);
    }
  });

  backdrop.addEventListener("mousedown", (event) => {
    if (event.target === backdrop) {
      close();
    }
  });

  return {
    open,
    close,
    toggle: () => (isOpen ? close() : open()),
    isOpen: () => isOpen,
  };
}
