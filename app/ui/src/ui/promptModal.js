/**
 * Schlanke, zuverlässige In-App-Modals (kein window.prompt/confirm in WebView2).
 */
export function setupPromptModal() {
  const backdrop = document.getElementById("app-modal-backdrop");
  const titleEl = document.getElementById("app-modal-title");
  const messageEl = document.getElementById("app-modal-message");
  const fieldsEl = document.getElementById("app-modal-fields");
  const actionsEl = document.getElementById("app-modal-actions");

  let activeResolve = null;

  function close(result) {
    if (!backdrop) return;
    backdrop.hidden = true;
    fieldsEl.innerHTML = "";
    actionsEl.innerHTML = "";
    const done = activeResolve;
    activeResolve = null;
    if (done) done(result);
  }

  function openBase({ title, message = "", buildBody, buttons, onCancelValue = null }) {
    if (!backdrop) return Promise.resolve(onCancelValue);
    if (activeResolve) close(null);

    titleEl.textContent = title;
    messageEl.textContent = message;
    messageEl.hidden = !message;
    fieldsEl.innerHTML = "";
    actionsEl.innerHTML = "";

    const getValues = buildBody ? buildBody(fieldsEl) : () => ({});

    for (const btnSpec of buttons) {
      const btn = document.createElement("button");
      btn.type = btnSpec.submit ? "submit" : "button";
      btn.className = `btn ${btnSpec.className || ""}`.trim();
      btn.textContent = btnSpec.label;
      btn.addEventListener("click", (e) => {
        e.preventDefault();
        if (btnSpec.onClick) {
          const val = btnSpec.onClick(getValues());
          if (val !== undefined) close(val);
        } else {
          close(btnSpec.value);
        }
      });
      actionsEl.append(btn);
    }

    backdrop.hidden = false;
    const firstInput = fieldsEl.querySelector("input, select, textarea");
    if (firstInput) {
      requestAnimationFrame(() => {
        firstInput.focus();
        if (firstInput.select) firstInput.select();
      });
    } else {
      const firstBtn = actionsEl.querySelector("button.btn-primary") || actionsEl.querySelector("button");
      if (firstBtn) requestAnimationFrame(() => firstBtn.focus());
    }

    return new Promise((resolve) => {
      activeResolve = resolve;
    });
  }

  backdrop?.addEventListener("mousedown", (event) => {
    if (event.target === backdrop) close(null);
  });

  document.addEventListener("keydown", (event) => {
    if (backdrop?.hidden) return;
    if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      close(null);
    } else if (event.key === "Enter" && event.target.closest("#app-modal-fields input")) {
      event.preventDefault();
      const primary = actionsEl.querySelector("button.btn-primary");
      primary?.click();
    }
  }, { capture: true });

  return {
    promptInput({ title, label, initialValue = "", placeholder = "", confirmLabel = "OK" }) {
      return openBase({
        title,
        buildBody(container) {
          const lbl = document.createElement("label");
          lbl.className = "field-label";
          lbl.textContent = label;
          const input = document.createElement("input");
          input.type = "text";
          input.className = "field-control";
          input.value = initialValue;
          input.placeholder = placeholder;
          container.append(lbl, input);
          return () => input.value.trim();
        },
        buttons: [
          { label: "Abbrechen", value: null },
          {
            label: confirmLabel,
            className: "btn-primary",
            onClick: (val) => (val ? val : undefined),
          },
        ],
      });
    },

    promptNewProject({ presets = [], defaultPresetId = "taschenbuch", cslStyles = [] }) {
      return openBase({
        title: "Neues Projekt anlegen",
        message: "Wähle zuerst Titel und Autor; danach wählst du den Zielordner.",
        buildBody(container) {
          const titleLbl = document.createElement("label");
          titleLbl.className = "field-label";
          titleLbl.textContent = "Projekttitel";
          const titleInput = document.createElement("input");
          titleInput.type = "text";
          titleInput.className = "field-control";
          titleInput.placeholder = "z. B. Mein Roman";

          const authorLbl = document.createElement("label");
          authorLbl.className = "field-label";
          authorLbl.textContent = "Autor/in (optional)";
          const authorInput = document.createElement("input");
          authorInput.type = "text";
          authorInput.className = "field-control";
          authorInput.placeholder = "z. B. Erika Beispiel";

          const tplLbl = document.createElement("label");
          tplLbl.className = "field-label";
          tplLbl.textContent = "Projekt-Vorlage";
          const tplSelect = document.createElement("select");
          tplSelect.className = "field-control";
          const templates = [
            { id: "roman", label: "Roman / Belletristik", preset: "taschenbuch", csl: "din-1505-2.csl" },
            { id: "sachbuch", label: "Sachbuch / Fachbuch", preset: "sachbuch", csl: "din-1505-2.csl" },
            { id: "jahrbuch", label: "Jahrbuch / Sammelband", preset: "jahrbuch", csl: "stadtarchiv.csl" },
            { id: "brief", label: "Brief / Einzelmappe (DIN 5008)", preset: "brief_din5008", csl: "din-1505-2.csl" },
            { id: "kochbuch", label: "Kochbuch (Cooklang)", preset: "kochbuch", csl: "din-1505-2.csl" },
          ];
          for (const t of templates) {
            const opt = document.createElement("option");
            opt.value = t.id;
            opt.textContent = t.label;
            tplSelect.append(opt);
          }

          const presetLbl = document.createElement("label");
          presetLbl.className = "field-label";
          presetLbl.textContent = "Standard-Layout-Preset";
          const presetSelect = document.createElement("select");
          presetSelect.className = "field-control";
          for (const p of presets) {
            const opt = document.createElement("option");
            opt.value = p.id;
            opt.textContent = p.name;
            presetSelect.append(opt);
          }
          if (presets.some((p) => p.id === defaultPresetId)) {
            presetSelect.value = defaultPresetId;
          }

          const fallbackCsl = [
            "stadtarchiv.csl",
            "stadtarchiv_lang.csl",
            "din-1505-2.csl",
            "apa.csl",
            "chicago-author-date.csl",
            "historische-zeitschrift.csl",
            "deutsche-sprache.csl",
            "ieee.csl",
          ];
          const styles = Array.isArray(cslStyles) && cslStyles.length > 0 ? cslStyles : fallbackCsl;
          const cslLbl = document.createElement("label");
          cslLbl.className = "field-label";
          cslLbl.textContent = "Zitierstil (.csl)";
          const cslSelect = document.createElement("select");
          cslSelect.className = "field-control";
          for (const s of styles) {
            const opt = document.createElement("option");
            opt.value = s;
            opt.textContent = s;
            cslSelect.append(opt);
          }
          const initialCsl = tplSelect.value === "jahrbuch" ? "stadtarchiv.csl" : "din-1505-2.csl";
          if ([...cslSelect.options].some((o) => o.value === initialCsl)) {
            cslSelect.value = initialCsl;
          }
          let cslTouched = false;
          cslSelect.addEventListener("change", () => {
            cslTouched = true;
          });

          tplSelect.addEventListener("change", () => {
            const found = templates.find((t) => t.id === tplSelect.value);
            if (found && presets.some((p) => p.id === found.preset)) {
              presetSelect.value = found.preset;
            }
            if (!cslTouched && found?.csl && [...cslSelect.options].some((o) => o.value === found.csl)) {
              cslSelect.value = found.csl;
            }
          });

          container.append(
            titleLbl,
            titleInput,
            authorLbl,
            authorInput,
            tplLbl,
            tplSelect,
            presetLbl,
            presetSelect,
            cslLbl,
            cslSelect,
          );
          return () => ({
            title: titleInput.value.trim(),
            author: authorInput.value.trim(),
            template: tplSelect.value || "roman",
            defaultPreset: presetSelect.value || "taschenbuch",
            csl: cslSelect.value || "",
          });
        },
        buttons: [
          { label: "Abbrechen", value: null },
          {
            label: "Ordner wählen…",
            className: "btn-primary",
            onClick: (vals) => (vals.title ? vals : undefined),
          },
        ],
      });
    },

    confirmAction({ title, message, confirmLabel = "OK", danger = false }) {
      return openBase({
        title,
        message,
        buttons: [
          { label: "Abbrechen", value: false },
          {
            label: confirmLabel,
            className: danger ? "btn-danger" : "btn-primary",
            value: true,
          },
        ],
      });
    },

    confirmUnsavedChanges(fileName) {
      return openBase({
        title: "Ungespeicherte Änderungen",
        message: `„${fileName}“ enthält ungespeicherte Änderungen. Möchtest du vor dem Fortfahren speichern?`,
        buttons: [
          { label: "Abbrechen", value: "cancel" },
          { label: "Verwerfen", value: "discard" },
          { label: "Speichern", className: "btn-primary", value: "save" },
        ],
        onCancelValue: "cancel",
      }).then((res) => res || "cancel");
    },
  };
}
