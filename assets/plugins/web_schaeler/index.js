function el(tag, attrs = {}, ...children) {
  const node = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs)) {
    if (v === undefined || v === null || v === false) continue;
    if (k === "className") node.className = v;
    else if (k === "textContent") node.textContent = v;
    else if (k === "style" && typeof v === "object") Object.assign(node.style, v);
    else if (k.startsWith("on") && typeof v === "function") {
      node.addEventListener(k.slice(2).toLowerCase(), v);
    } else {
      node.setAttribute(k, v === true ? "" : String(v));
    }
  }
  for (const c of children) {
    if (c === null || c === undefined || c === false) continue;
    node.append(typeof c === "string" ? document.createTextNode(c) : c);
  }
  return node;
}

export async function register(ctx) {
  let wasmPromise = null;
  let overlay = null;
  let activeMode = "article";

  function ensureWasm() {
    if (!wasmPromise) {
      wasmPromise = ctx.wasm.load("web_schaeler.wasm").catch((err) => {
        wasmPromise = null;
        throw err;
      });
    }
    return wasmPromise;
  }

  async function peelHtml({ html, base_url = "", mode = "article" }) {
    const handle = await ensureWasm();
    return handle.callJson("peel_html", {
      html: String(html || ""),
      base_url: String(base_url || ""),
      mode,
    });
  }

  window.__smWebSchaeler = { peelHtml };

  function closeModal() {
    if (overlay) {
      overlay.remove();
      overlay = null;
    }
  }

  function insertIntoEditor(text) {
    if (!text) return;
    if (typeof ctx.editor.insertText === "function") {
      ctx.editor.insertText(text);
    } else if (typeof ctx.editor.applyChanges === "function") {
      const sel = ctx.editor.getSelection?.() || { from: 0, to: 0 };
      ctx.editor.applyChanges([{ from: sel.from, to: sel.to, insert: text }]);
    }
    ctx.notify("Ausgabe in den Editor eingefügt.");
  }

  function openModal(initialMode = activeMode) {
    activeMode = initialMode;
    closeModal();

    const urlInput = el("input", {
      type: "url",
      className: "field-control",
      placeholder: "https://beispiel.de/artikel (optional — SSRF-geschützt über Rust)",
      style: { flex: "1 1 auto" },
    });
    const fileInput = el("input", {
      type: "file",
      accept: ".html,.htm,.xhtml,text/html",
      style: { display: "none" },
    });
    const htmlArea = el("textarea", {
      className: "field-control",
      rows: "5",
      placeholder: "Oder HTML-Quelltext hier einfügen (100 % offline, kein Netzwerk im WASM)…",
      style: { width: "100%", fontFamily: "ui-monospace, Consolas, monospace", fontSize: "11.5px", resize: "vertical" },
    });
    const statusEl = el("div", {
      className: "field-hint",
      textContent: "caps: [] · web_schaeler.wasm arbeitet rein lokal ohne Netzwerk- oder Dateizugriff.",
    });
    const outputArea = el("textarea", {
      className: "field-control",
      rows: "11",
      readonly: true,
      placeholder: "Hier erscheint das geschälte Ergebnis (Prosa-Typst, BibTeX oder Cooklang)…",
      style: { width: "100%", fontFamily: "ui-monospace, Consolas, monospace", fontSize: "12px", resize: "vertical" },
    });
    const metaBox = el("div", {
      className: "field-hint",
      style: { whiteSpace: "pre-wrap" },
    });

    const modeButtons = {};
    const modeBar = el("div", { style: { display: "flex", gap: "6px" } });
    for (const [id, label] of [
      ["article", "Artikel → Prosa-Typst"],
      ["bib", "Quelle → BibTeX"],
      ["recipe", "Rezept → Cooklang"],
    ]) {
      const btn = el("button", {
        type: "button",
        className: `ws-tab${id === activeMode ? " is-active" : ""}`,
        textContent: label,
        onClick: () => {
          activeMode = id;
          for (const [mid, mb] of Object.entries(modeButtons)) {
            mb.classList.toggle("is-active", mid === id);
          }
          if (htmlArea.value.trim()) runPeel();
        },
      });
      modeButtons[id] = btn;
      modeBar.append(btn);
    }

    async function runPeel() {
      const rawHtml = htmlArea.value;
      if (!rawHtml.trim()) {
        statusEl.textContent = "Bitte zuerst eine URL abrufen, eine HTML-Datei wählen oder HTML einfügen.";
        return;
      }
      statusEl.textContent = "Schäle HTML lokal in web_schaeler.wasm…";
      try {
        const res = await peelHtml({
          html: rawHtml,
          base_url: urlInput.value.trim(),
          mode: activeMode,
        });
        if (!res?.ok) {
          statusEl.textContent = `Fehler: ${res?.error || "Unbekannter Fehler"}`;
          return;
        }
        if (activeMode === "bib") {
          outputArea.value = res.bibtex || "";
          const parts = [];
          if (res.title) parts.push(`Titel: ${res.title}`);
          if (res.authors?.length) parts.push(`Autoren: ${res.authors.join(", ")}`);
          if (res.date) parts.push(`Datum: ${res.date}`);
          if (res.doi) parts.push(`DOI: ${res.doi}`);
          if (res.isbn) parts.push(`ISBN: ${res.isbn}`);
          metaBox.textContent = parts.join(" · ") || "Keine zusätzlichen Metadaten gefunden.";
          statusEl.textContent = `BibTeX erzeugt (${outputArea.value.length} Zeichen).`;
        } else if (activeMode === "recipe") {
          outputArea.value = res.cooklang || "";
          const parts = [];
          if (res.title) parts.push(res.title);
          if (res.servings) parts.push(res.servings);
          if (res.prep_time) parts.push(`Vorbereitung: ${res.prep_time}`);
          if (res.cook_time) parts.push(`Kochzeit: ${res.cook_time}`);
          parts.push(`${res.ingredients?.length || 0} Zutaten · ${res.steps?.length || 0} Schritte`);
          metaBox.textContent = parts.join(" · ");
          statusEl.textContent = `Cooklang-Entwurf erzeugt (${res.ingredients?.length || 0} Zutaten, ${res.steps?.length || 0} Schritte).`;
        } else {
          outputArea.value = res.text_typst || res.text_plain || "";
          const parts = [];
          if (res.title) parts.push(`Titel: ${res.title}`);
          if (res.byline) parts.push(`Von: ${res.byline}`);
          if (res.date) parts.push(`Datum: ${res.date}`);
          if (res.tables?.length) parts.push(`${res.tables.length} Tabellen`);
          if (res.links?.length) parts.push(`${res.links.length} Links`);
          metaBox.textContent = parts.join(" · ");
          statusEl.textContent = `Artikel geschält (${outputArea.value.length} Zeichen).`;
        }
      } catch (err) {
        statusEl.textContent = `Fehler: ${err?.message || err}`;
      }
    }

    async function handleFetchUrl() {
      const target = urlInput.value.trim();
      if (!target) {
        statusEl.textContent = "Bitte eine http(s)-URL eingeben.";
        return;
      }
      statusEl.textContent = "Lade Seite SSRF-geschützt über Rust-Backend…";
      try {
        const fetched = await ctx.project.fetchSafeHtml(target);
        if (fetched?.final_url) urlInput.value = fetched.final_url;
        htmlArea.value = fetched?.html || "";
        statusEl.textContent = `HTML geladen (${htmlArea.value.length} Zeichen) — wird lokal geschält…`;
        await runPeel();
      } catch (err) {
        statusEl.textContent = `Abruf fehlgeschlagen: ${err?.message || err}`;
      }
    }

    fileInput.addEventListener("change", async () => {
      const file = fileInput.files?.[0];
      if (!file) return;
      htmlArea.value = await file.text();
      statusEl.textContent = `Lokale Datei geladen: ${file.name} (${htmlArea.value.length} Zeichen).`;
      await runPeel();
    });

    const header = el(
      "div",
      {
        style: {
          display: "flex",
          justifyContent: "space-between",
          alignItems: "center",
          padding: "12px 16px",
          borderBottom: "1px solid var(--drawer-border)",
        },
      },
      el(
        "div",
        {},
        el("strong", { textContent: "Web-Schäler", style: { fontSize: "15px" } }),
        el("div", {
          className: "field-hint",
          textContent: "web_schaeler.wasm (caps: [], setaccio_html) · Artikel, BibTeX & Rezept (Strg+Alt+W)",
        }),
      ),
      el("button", { type: "button", className: "btn sm-btn", textContent: "Schließen", onClick: closeModal }),
    );

    const body = el(
      "div",
      { style: { padding: "14px 16px", overflowY: "auto", display: "flex", flexDirection: "column", gap: "10px" } },
      modeBar,
      el("div", { style: { display: "flex", gap: "6px", flexWrap: "wrap" } },
        urlInput,
        el("button", { type: "button", className: "btn btn-primary sm-btn", textContent: "URL laden", onClick: handleFetchUrl }),
        el("button", { type: "button", className: "btn sm-btn", textContent: "HTML-Datei…", onClick: () => fileInput.click() }),
        fileInput,
      ),
      htmlArea,
      el("div", { style: { display: "flex", gap: "8px", alignItems: "center", justifyContent: "space-between", flexWrap: "wrap" } },
        el("button", { type: "button", className: "btn btn-primary sm-btn", textContent: "Schälen", onClick: runPeel }),
        statusEl,
      ),
      metaBox,
      outputArea,
      el("div", { style: { display: "flex", gap: "8px", justifyContent: "flex-end" } },
        el("button", {
          type: "button",
          className: "btn sm-btn",
          textContent: "Kopieren",
          onClick: async () => {
            if (!outputArea.value) return;
            await navigator.clipboard?.writeText(outputArea.value);
            ctx.notify("In die Zwischenablage kopiert.");
          },
        }),
        el("button", {
          type: "button",
          className: "btn btn-primary sm-btn",
          textContent: "In Editor einfügen",
          onClick: () => {
            if (!outputArea.value) return;
            insertIntoEditor(outputArea.value);
            closeModal();
          },
        }),
      ),
    );

    const dialog = el(
      "div",
      {
        role: "dialog",
        "aria-label": "Web-Schäler",
        style: {
          width: "min(780px, 94vw)",
          maxHeight: "89vh",
          display: "flex",
          flexDirection: "column",
          background: "var(--paper-bg, #fcfaf5)",
          color: "var(--paper-text, #1f1b16)",
          border: "1px solid var(--drawer-border, #c8bfae)",
          borderRadius: "10px",
          boxShadow: "0 18px 48px rgba(0,0,0,0.28)",
          overflow: "hidden",
        },
        onClick: (ev) => ev.stopPropagation(),
      },
      header,
      body,
    );

    overlay = el(
      "div",
      {
        style: {
          position: "fixed",
          inset: "0",
          background: "rgba(18, 15, 11, 0.42)",
          display: "flex",
          alignItems: "center",
          justifyContent: "center",
          zIndex: "9000",
        },
        onClick: closeModal,
      },
      dialog,
    );

    const onKey = (ev) => {
      if (ev.key === "Escape" && overlay) {
        closeModal();
        document.removeEventListener("keydown", onKey);
      }
    };
    document.addEventListener("keydown", onKey);
    document.body.append(overlay);
  }

  const disposeCmd = ctx.commands.register({
    id: "web_schaeler.open",
    title: "Web-Schäler öffnen (Artikel, BibTeX & Rezept)",
    shortcut: "Ctrl-Alt-W",
    run: () => openModal(activeMode),
  });

  return () => {
    closeModal();
    if (typeof disposeCmd === "function") disposeCmd();
    if (window.__smWebSchaeler) delete window.__smWebSchaeler;
  };
}
