const ABC_BLOCK_RE = /```abc[ \t]*\r?\n([\s\S]*?)\r?\n```/g;

const SAMPLE_TUNES = [
  {
    id: "cdur",
    label: "C-Dur-Incipit",
    code: `X:1\nT:C-Dur-Incipit\nM:4/4\nL:1/4\nK:C\nC D E F | G2 G2 | A A A A | G4 |]`,
  },
  {
    id: "volkslied",
    label: "Der Mond ist aufgegangen",
    code: `X:1\nT:Abendlied (Ausschnitt)\nM:4/4\nL:1/4\nK:G\nD | G G A A | B2 G z | B B c c | d2 B z |]`,
  },
  {
    id: "barock",
    label: "Barock-Kadenz (a-Moll)",
    code: `X:1\nT:Kadenz in a-Moll\nM:3/4\nL:1/4\nK:Am\nA c e | d B ^G | A3 |]`,
  },
];

function simpleHash(str) {
  let h = 2166136261;
  for (let i = 0; i < str.length; i += 1) {
    h ^= str.charCodeAt(i);
    h = Math.imul(h, 16777619);
  }
  return (h >>> 0).toString(16).padStart(8, "0");
}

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

function normalizeSvgForTypst(svgEl) {
  const clone = svgEl.cloneNode(true);
  clone.setAttribute("xmlns", "http://www.w3.org/2000/svg");
  const vb = clone.getAttribute("viewBox");
  if (!vb) {
    const w = parseFloat(clone.getAttribute("width") || "520") || 520;
    const h = parseFloat(clone.getAttribute("height") || "140") || 140;
    clone.setAttribute("viewBox", `0 0 ${w} ${h}`);
  }
  clone.removeAttribute("style");
  return new XMLSerializer().serializeToString(clone);
}

export async function register(ctx) {
  let abcjsPromise = null;
  let overlay = null;

  function loadAbcjs() {
    if (window.ABCJS && typeof window.ABCJS.renderAbc === "function") {
      return Promise.resolve(window.ABCJS);
    }
    if (!abcjsPromise) {
      abcjsPromise = new Promise((resolve, reject) => {
        const script = document.createElement("script");
        script.src = new URL("./abcjs-basic-min.js", import.meta.url).href;
        script.async = true;
        script.onload = () => {
          if (window.ABCJS && typeof window.ABCJS.renderAbc === "function") {
            resolve(window.ABCJS);
          } else {
            abcjsPromise = null;
            reject(new Error("abcjs wurde geladen, aber window.ABCJS.renderAbc fehlt."));
          }
        };
        script.onerror = () => {
          abcjsPromise = null;
          reject(new Error("abcjs-basic-min.js konnte nicht offline geladen werden."));
        };
        document.head.append(script);
      });
    }
    return abcjsPromise;
  }

  async function renderAbcToSvgString(code, { width = 540 } = {}) {
    const ABCJS = await loadAbcjs();
    const host = document.createElement("div");
    host.style.position = "fixed";
    host.style.left = "-9999px";
    host.style.top = "-9999px";
    host.style.visibility = "hidden";
    document.body.append(host);
    try {
      ABCJS.renderAbc(host, String(code || "").trim(), {
        responsive: "resize",
        staffwidth: width,
        paddingtop: 6,
        paddingbottom: 6,
        paddingleft: 6,
        paddingright: 6,
      });
      const svgEl = host.querySelector("svg");
      if (!svgEl) {
        throw new Error("Keine Noten-Grafik erzeugt (bitte ABC-Syntax prüfen).");
      }
      return normalizeSvgForTypst(svgEl);
    } finally {
      host.remove();
    }
  }

  const disposeWidget = ctx.editor.registerBlockWidget({
    language: "abc",
    label: "Notensatz-Incipit (abcjs)",
    async render(code, container) {
      const svg = await renderAbcToSvgString(code, { width: 520 });
      container.innerHTML = svg;
      const svgNode = container.querySelector("svg");
      if (svgNode) {
        svgNode.style.width = "100%";
        svgNode.style.height = "auto";
        svgNode.style.maxHeight = "280px";
      }
    },
  });

  const disposeExport = ctx.export.beforeCompile(async (job) => {
    const chapters = job?.chapters || [];
    if (!chapters.some((ch) => /```abc\b/.test(ch.content || ""))) {
      return job;
    }
    try {
      await loadAbcjs();
    } catch {
      return job;
    }
    const assets = job.assets || {};
    const nextChapters = [];
    for (const ch of chapters) {
      const content = ch.content || "";
      if (!/```abc\b/.test(content)) {
        nextChapters.push(ch);
        continue;
      }
      let out = "";
      let last = 0;
      ABC_BLOCK_RE.lastIndex = 0;
      let m;
      while ((m = ABC_BLOCK_RE.exec(content)) !== null) {
        out += content.slice(last, m.index);
        const abcCode = m[1] || "";
        try {
          const svg = await renderAbcToSvgString(abcCode, { width: 540 });
          const rel = `_sm_gen/abc_${simpleHash(abcCode)}.svg`;
          assets[rel] = svg;
          out += `#figure(image("/${rel}", width: 92%), supplement: none, numbering: none)`;
        } catch {
          out += m[0];
        }
        last = m.index + m[0].length;
      }
      out += content.slice(last);
      nextChapters.push({ ...ch, content: out });
    }
    return { ...job, assets, chapters: nextChapters };
  });

  function closeModal() {
    if (overlay) {
      overlay.remove();
      overlay = null;
    }
  }

  function openModal() {
    closeModal();
    const textarea = el("textarea", {
      className: "field-control",
      rows: "7",
      value: SAMPLE_TUNES[0].code,
      style: { width: "100%", fontFamily: "ui-monospace, Consolas, monospace", fontSize: "12px", resize: "vertical" },
    });
    textarea.value = SAMPLE_TUNES[0].code;

    const preview = el("div", {
      style: {
        padding: "12px",
        borderRadius: "6px",
        border: "1px solid var(--drawer-border)",
        background: "#ffffff",
        color: "#000000",
        minHeight: "100px",
        display: "flex",
        alignItems: "center",
        justifyContent: "center",
      },
    });
    const statusEl = el("div", { className: "field-hint", textContent: "abcjs 6.7.3 (MIT, 100 % offline)" });

    let timer = null;
    async function refresh() {
      try {
        const svg = await renderAbcToSvgString(textarea.value, { width: 540 });
        preview.innerHTML = svg;
        const s = preview.querySelector("svg");
        if (s) {
          s.style.width = "100%";
          s.style.height = "auto";
        }
        statusEl.textContent = "Live-Vorschau aktuell · wird beim Export als Vektor-SVG eingebunden.";
      } catch (err) {
        preview.innerHTML = "";
        statusEl.textContent = `Syntaxhinweis: ${err?.message || err}`;
      }
    }
    textarea.addEventListener("input", () => {
      if (timer) clearTimeout(timer);
      timer = setTimeout(refresh, 180);
    });

    const presetRow = el("div", { style: { display: "flex", gap: "6px", flexWrap: "wrap" } });
    for (const sample of SAMPLE_TUNES) {
      presetRow.append(
        el("button", {
          type: "button",
          className: "btn sm-btn",
          textContent: sample.label,
          onClick: () => {
            textarea.value = sample.code;
            refresh();
          },
        }),
      );
    }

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
        el("strong", { textContent: "Notensatz-Incipits (ABC / abcjs)", style: { fontSize: "15px" } }),
        el("div", { className: "field-hint", textContent: "Komplett offline · Live-Vorschau & PDF-/EPUB-Vektor-SVG (Strg+Alt+N)" }),
      ),
      el("button", { type: "button", className: "btn sm-btn", textContent: "Schließen", onClick: closeModal }),
    );

    const body = el(
      "div",
      { style: { padding: "14px 16px", overflowY: "auto", display: "flex", flexDirection: "column", gap: "10px" } },
      presetRow,
      textarea,
      preview,
      statusEl,
      el("div", { style: { display: "flex", justifyContent: "flex-end", gap: "8px" } },
        el("button", {
          type: "button",
          className: "btn btn-primary sm-btn",
          textContent: "Als ```abc einfügen",
          onClick: () => {
            const snippet = `\n\`\`\`abc\n${textarea.value.trim()}\n\`\`\`\n`;
            if (typeof ctx.editor.insertText === "function") {
              ctx.editor.insertText(snippet);
            } else if (typeof ctx.editor.applyChanges === "function") {
              const sel = ctx.editor.getSelection?.() || { from: 0, to: 0 };
              ctx.editor.applyChanges([{ from: sel.from, to: sel.to, insert: snippet }]);
            }
            ctx.notify("ABC-Notenblock eingefügt.");
            closeModal();
          },
        }),
      ),
    );

    const dialog = el(
      "div",
      {
        role: "dialog",
        "aria-label": "Notensatz-Incipits (ABC)",
        style: {
          width: "min(720px, 94vw)",
          maxHeight: "88vh",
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
    refresh();
  }

  const disposeCmd = ctx.commands.register({
    id: "abcjs.open",
    title: "Notensatz-Incipit (ABC / abcjs) öffnen",
    shortcut: "Ctrl-Alt-N",
    run: openModal,
  });

  return () => {
    closeModal();
    if (typeof disposeCmd === "function") disposeCmd();
    if (typeof disposeWidget === "function") disposeWidget();
    if (typeof disposeExport === "function") disposeExport();
  };
}
