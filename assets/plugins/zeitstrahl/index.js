const TIMELINE_BLOCK_RE = /```zeitstrahl[ \t]*\r?\n([\s\S]*?)\r?\n```/g;

const EPOCH_PATTERNS = [
  { id: "", label: "Kein Band" },
  { id: "diag-rechts", label: "Diagonal rechts" },
  { id: "diag-links", label: "Diagonal links" },
  { id: "wellen", label: "Wellen (waag.)" },
  { id: "waagerecht", label: "Waagerecht" },
  { id: "senkrecht", label: "Senkrecht" },
  { id: "kreuz", label: "Kreuzschraffur" },
  { id: "punkte", label: "Punkt-Raster" },
  { id: "wellen-diag", label: "Wellen (diag.)" },
  { id: "vollton", label: "Vollton Schwarz" },
];

const SAMPLE_BLOCK = `layout: synchronopse
skala: proportional
stil: buchdruck-sw
spur_links: "Europa & Reich"
spur_rechts: "Anhalt-Dessau"
breite: 100%
unterschrift: "Fürst Franz im europäischen Kontext (1758–1817)"
---
1758 | rechts | Regierungsantritt | Leopold III. Friedrich Franz
1763–1768 | rechts | Grand Tour | Italien, Frankreich & England [epoche: diag-rechts]
1789 | links | Französische Revolution | Sturm auf die Bastille
1806 | links | Schlacht bei Jena | Napoleon in Dessau`;

function unquoteVal(raw) {
  const s = String(raw || "").trim();
  if ((s.startsWith('"') && s.endsWith('"')) || (s.startsWith("'") && s.endsWith("'"))) {
    return s.slice(1, -1).replace(/\\"/g, '"');
  }
  return s;
}

function escapeTypstBrackets(str) {
  return String(str || "").replace(/\]/g, "\\]");
}

/**
 * Parst einen ```zeitstrahl-Block nach Spec 033 §4.
 */
export function parseTimelineBlock(code) {
  const lines = String(code || "").split(/\r?\n/);
  const cfg = {
    layout: "vertikal",
    scale: "proportional",
    style: "buchdruck-sw",
    width: "100%",
    title: "",
    caption: "",
    source: "",
    track_left: "Spur links",
    track_right: "Spur rechts",
    events: [],
  };

  let sepIdx = -1;
  for (let i = 0; i < lines.length; i += 1) {
    const t = lines[i].trim();
    if (t === "---") {
      sepIdx = i;
      break;
    }
    if (!t || t.startsWith("#") || t.startsWith("//")) continue;
    const m = t.match(/^([a-zA-ZäöüÄÖÜ_]+)\s*:\s*(.*)$/);
    if (!m) continue;
    const key = m[1].toLowerCase();
    const val = unquoteVal(m[2]);
    if (key === "layout") cfg.layout = val.toLowerCase();
    else if (key === "skala" || key === "scale") cfg.scale = val.toLowerCase();
    else if (key === "stil" || key === "style") cfg.style = val.toLowerCase();
    else if (key === "breite" || key === "width") cfg.width = val || "100%";
    else if (key === "titel" || key === "title") cfg.title = val;
    else if (key === "unterschrift" || key === "caption") cfg.caption = val;
    else if (key === "quelle" || key === "source") cfg.source = val;
    else if (key === "spur_links" || key === "track_left") cfg.track_left = val || "Spur links";
    else if (key === "spur_rechts" || key === "track_right") cfg.track_right = val || "Spur rechts";
  }

  if (sepIdx !== -1) {
    for (const rawLine of lines.slice(sepIdx + 1)) {
      const t = rawLine.trim();
      if (!t || t.startsWith("#") || t.startsWith("//")) continue;
      let epoch_pattern = "";
      let cleaned = t;
      const em = t.match(/\[epoche\s*:\s*([a-zA-Z0-9_-]+)\]\s*$/i);
      if (em) {
        epoch_pattern = em[1].toLowerCase();
        cleaned = t.slice(0, em.index).trim();
      }
      const parts = cleaned.split("|").map((p) => p.trim());
      if (parts.length === 1) {
        cfg.events.push({ date: parts[0], track: "rechts", title: "", detail: "", epoch_pattern });
      } else if (parts.length === 2) {
        cfg.events.push({ date: parts[0], track: "rechts", title: parts[1], detail: "", epoch_pattern });
      } else if (parts.length === 3) {
        const isTrack = /^(links|rechts|left|right|a|b)$/i.test(parts[1]);
        if (isTrack) {
          cfg.events.push({
            date: parts[0],
            track: /^(links|left|a)$/i.test(parts[1]) ? "links" : "rechts",
            title: parts[2],
            detail: "",
            epoch_pattern,
          });
        } else {
          cfg.events.push({
            date: parts[0],
            track: "rechts",
            title: parts[1],
            detail: parts[2],
            epoch_pattern,
          });
        }
      } else {
        cfg.events.push({
          date: parts[0],
          track: /^(links|left|a)$/i.test(parts[1]) ? "links" : "rechts",
          title: parts[2],
          detail: parts.slice(3).join(" | "),
          epoch_pattern,
        });
      }
    }
  }
  return cfg;
}

/**
 * Serialisiert eine Zeitstrahl-Konfiguration in Plaintext-First-Syntax (Spec 033 §4).
 */
export function serializeTimelineBlock(cfg) {
  const q = (s) => `"${String(s || "").replace(/"/g, '\\"')}"`;
  const lines = [
    `layout: ${cfg.layout || "vertikal"}`,
    `skala: ${cfg.scale || "proportional"}`,
    `stil: ${cfg.style || "buchdruck-sw"}`,
  ];
  if (cfg.layout === "synchronopse" || cfg.track_left || cfg.track_right) {
    lines.push(`spur_links: ${q(cfg.track_left || "Spur links")}`);
    lines.push(`spur_rechts: ${q(cfg.track_right || "Spur rechts")}`);
  }
  lines.push(`breite: ${cfg.width || "100%"}`);
  if (cfg.title?.trim()) lines.push(`titel: ${q(cfg.title.trim())}`);
  if (cfg.caption?.trim()) lines.push(`unterschrift: ${q(cfg.caption.trim())}`);
  if (cfg.source?.trim()) lines.push(`quelle: ${cfg.source.trim()}`);

  if (!cfg.source?.trim() && Array.isArray(cfg.events) && cfg.events.length > 0) {
    lines.push("---");
    for (const ev of cfg.events) {
      const parts = [
        String(ev.date || "").trim(),
        ev.track === "links" ? "links" : "rechts",
        String(ev.title || "").trim(),
      ];
      if (ev.detail && ev.detail.trim()) parts.push(ev.detail.trim());
      let row = parts.join(" | ");
      if (ev.epoch_pattern && ev.epoch_pattern.trim()) {
        row += ` [epoche: ${ev.epoch_pattern.trim()}]`;
      }
      lines.push(row);
    }
  }
  return lines.join("\n");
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

function extractTaxoDate(card) {
  if (card?.date && String(card.date).trim()) return String(card.date).trim();
  const fields = card?.fields || {};
  for (const key of ["datum", "date", "jahr", "year", "zeitraum", "geboren"]) {
    const found = Object.entries(fields).find(([k]) => k.toLowerCase() === key);
    if (found && String(found[1] || "").trim()) return String(found[1]).trim();
  }
  return "";
}

export async function register(ctx) {
  let wasmPromise = null;
  let overlay = null;

  async function getWasm() {
    if (!wasmPromise) {
      wasmPromise = ctx.wasm.load("zeitstrahl.wasm").catch((err) => {
        wasmPromise = null;
        throw err;
      });
    }
    return wasmPromise;
  }

  async function resolveEvents(cfg) {
    if (cfg.source && cfg.source.trim() && ctx.project?.readCsv) {
      const csv = await ctx.project.readCsv(cfg.source.trim());
      if (csv?.rows?.length >= 2) {
        const body = csv.rows.slice(1).filter((r) => r.some((c) => String(c || "").trim()));
        return body.map((r) => ({
          date: String(r[0] || "").trim(),
          track: /^(links|left|a)$/i.test(String(r[1] || "")) ? "links" : "rechts",
          title: String(r[2] || r[1] || "").trim(),
          detail: String(r[3] || "").trim(),
          epoch_pattern: String(r[4] || "").trim(),
        }));
      }
    }
    return cfg.events || [];
  }

  async function renderTimelineFromConfig(cfg, eventsOverride = null) {
    const handle = await getWasm();
    const events = eventsOverride || (await resolveEvents(cfg));
    const resp = handle.callJson("render_timeline", {
      layout: cfg.layout || "vertikal",
      scale: cfg.scale || "proportional",
      style: cfg.style || "buchdruck-sw",
      title: cfg.title || undefined,
      track_left: cfg.track_left || "Spur links",
      track_right: cfg.track_right || "Spur rechts",
      width: cfg.layout === "horizontal" ? 680 : 620,
      events: events.map((ev) => ({
        date: String(ev.date || ""),
        track: ev.track === "links" ? "links" : "rechts",
        title: String(ev.title || ""),
        detail: ev.detail ? String(ev.detail) : undefined,
        epoch_pattern: ev.epoch_pattern ? String(ev.epoch_pattern) : undefined,
      })),
    });
    if (!resp?.ok) {
      throw new Error(resp?.error || "Unbekannter Fehler in zeitstrahl.wasm");
    }
    return resp;
  }

  function buildCardHeader(headerEl, code, widgetCtx) {
    if (!headerEl || !widgetCtx) return;
    const cfg = parseTimelineBlock(code);
    headerEl.innerHTML = "";
    const left = el("span", {
      className: "cm-block-widget-lang",
      textContent: cfg.caption ? `zeitstrahl · ${cfg.caption}` : `zeitstrahl · ${cfg.layout}`,
    });
    const right = el("div", { className: "cm-mermaid-head-actions" });
    const editBtn = el("button", {
      type: "button",
      className: "cm-block-widget-edit",
      textContent: "Bearbeiten",
      title: "In der Zeitstrahl-Werkstatt bearbeiten",
    });
    editBtn.addEventListener("mousedown", (e) => { e.preventDefault(); e.stopPropagation(); });
    editBtn.addEventListener("click", (e) => {
      e.preventDefault();
      e.stopPropagation();
      openWorkshop({ code, onApply: widgetCtx.replaceCode });
    });

    const codeBtn = el("button", {
      type: "button",
      className: "cm-block-widget-edit",
      textContent: "</> Code",
      title: "Zeitstrahl-Quelltext anzeigen",
    });
    codeBtn.addEventListener("mousedown", (e) => { e.preventDefault(); e.stopPropagation(); });
    codeBtn.addEventListener("click", (e) => {
      e.preventDefault();
      e.stopPropagation();
      widgetCtx.focusCode();
    });

    right.append(editBtn, codeBtn);
    headerEl.append(left, right);
  }

  async function openWorkshop({ code = null, onApply = null, fromTaxo = false } = {}) {
    if (overlay) {
      overlay.remove();
      overlay = null;
    }

    const cfg = code ? parseTimelineBlock(code) : parseTimelineBlock(SAMPLE_BLOCK);
    if (!code && fromTaxo) cfg.source = "";
    let events = Array.isArray(cfg.events) && cfg.events.length ? cfg.events.map((e) => ({ ...e })) : [];
    let taxoCards = [];
    let previewTimer = null;

    const previewHost = el("div", { className: "ws-diagram-preview" });
    const warnEl = el("div", { className: "field-hint", style: { color: "#b45309", marginTop: "4px" } });
    const eventsHost = el("div", { className: "csv-modal-table-host", style: { maxHeight: "230px" } });

    const layoutSel = el("select", { className: "field-control" },
      el("option", { value: "vertikal", textContent: "Vertikal (Standard)" }),
      el("option", { value: "synchronopse", textContent: "2-Spur-Synchronopse" }),
      el("option", { value: "horizontal", textContent: "Horizontal (Quer)" }),
    );
    layoutSel.value = cfg.layout || "vertikal";

    const scaleSel = el("select", { className: "field-control" },
      el("option", { value: "proportional", textContent: "Proportional (mit // Bruch)" }),
      el("option", { value: "kompakt", textContent: "Kompakt (gleichmäßig)" }),
    );
    scaleSel.value = cfg.scale || "proportional";

    const styleSel = el("select", { className: "field-control" },
      el("option", { value: "buchdruck-sw", textContent: "Buchdruck S/W" }),
      el("option", { value: "buchdruck-akzent", textContent: "Buchdruck + Akzent" }),
      el("option", { value: "farbe-schraffur", textContent: "Farbe + Schraffur" }),
    );
    styleSel.value = cfg.style || "buchdruck-sw";

    const widthSel = el("select", { className: "field-control" },
      ...["75%", "85%", "92%", "100%"].map((w) => el("option", { value: w, textContent: w })),
    );
    widthSel.value = cfg.width || "100%";

    const titleInp = el("input", { className: "field-control", type: "text", value: cfg.title || "", placeholder: "Optionaler Titel" });
    const captionInp = el("input", { className: "field-control", type: "text", value: cfg.caption || "", placeholder: "Bildunterschrift" });
    const leftTrackInp = el("input", { className: "field-control", type: "text", value: cfg.track_left || "Europa & Reich" });
    const rightTrackInp = el("input", { className: "field-control", type: "text", value: cfg.track_right || "Anhalt-Dessau" });
    const csvSel = el("select", { className: "field-control" }, el("option", { value: "", textContent: "Direkte Ereignisliste" }));
    const taxoFilterInp = el("input", { className: "field-control", type: "text", placeholder: "Kategorie / #Tag (optional)" });

    function currentCfg() {
      return {
        layout: layoutSel.value,
        scale: scaleSel.value,
        style: styleSel.value,
        width: widthSel.value,
        title: titleInp.value,
        caption: captionInp.value,
        source: csvSel.value,
        track_left: leftTrackInp.value,
        track_right: rightTrackInp.value,
        events,
      };
    }

    function schedulePreview() {
      if (previewTimer) clearTimeout(previewTimer);
      previewTimer = setTimeout(async () => {
        try {
          const resp = await renderTimelineFromConfig(currentCfg(), csvSel.value ? null : events);
          previewHost.innerHTML = resp.svg;
          warnEl.textContent = resp.warnings?.length ? `⚠ ${resp.warnings.join(" · ")}` : "";
        } catch (err) {
          previewHost.innerHTML = "";
          previewHost.append(el("div", { className: "cm-block-widget-error", textContent: `Zeitstrahl-Fehler: ${err.message || err}` }));
          warnEl.textContent = "";
        }
      }, 120);
    }

    function renderEventsTable() {
      eventsHost.innerHTML = "";
      const table = el("table", { className: "csv-edit-table" });
      const head = el("tr", {},
        el("th", { textContent: "Datum" }),
        el("th", { textContent: "Spur" }),
        el("th", { textContent: "Titel" }),
        el("th", { textContent: "Beschreibung" }),
        el("th", { textContent: "Epoche" }),
        el("th", { textContent: "" }),
      );
      table.append(head);
      events.forEach((ev, idx) => {
        const dInp = el("input", { className: "sm-table-cell-input", type: "text", value: ev.date || "" });
        dInp.addEventListener("input", () => { ev.date = dInp.value; schedulePreview(); });
        const trSel = el("select", { className: "sm-table-cell-input" },
          el("option", { value: "links", textContent: "links" }),
          el("option", { value: "rechts", textContent: "rechts" }),
        );
        trSel.value = ev.track === "links" ? "links" : "rechts";
        trSel.addEventListener("change", () => { ev.track = trSel.value; schedulePreview(); });
        const tInp = el("input", { className: "sm-table-cell-input", type: "text", value: ev.title || "" });
        tInp.addEventListener("input", () => { ev.title = tInp.value; schedulePreview(); });
        const detInp = el("input", { className: "sm-table-cell-input", type: "text", value: ev.detail || "" });
        detInp.addEventListener("input", () => { ev.detail = detInp.value; schedulePreview(); });
        const epSel = el("select", { className: "sm-table-cell-input" },
          ...EPOCH_PATTERNS.map((p) => el("option", { value: p.id, textContent: p.label })),
        );
        epSel.value = ev.epoch_pattern || "";
        epSel.addEventListener("change", () => { ev.epoch_pattern = epSel.value; schedulePreview(); });
        const delBtn = el("button", { type: "button", className: "btn sm-btn", textContent: "×", title: "Entfernen" });
        delBtn.addEventListener("click", () => {
          events.splice(idx, 1);
          renderEventsTable();
          schedulePreview();
        });
        table.append(el("tr", {},
          el("td", {}, dInp),
          el("td", {}, trSel),
          el("td", {}, tInp),
          el("td", {}, detInp),
          el("td", {}, epSel),
          el("td", {}, delBtn),
        ));
      });
      eventsHost.append(table);
    }

    async function importFromTaxo() {
      if (!ctx.project?.listTaxoCards) {
        ctx.notify("TaxoLang-Quelle ist nicht verfügbar.", true);
        return;
      }
      taxoCards = (await ctx.project.listTaxoCards()) || [];
      const q = taxoFilterInp.value.trim().toLowerCase().replace(/^#/, "");
      const filtered = taxoCards.filter((c) => {
        const d = extractTaxoDate(c);
        if (!d) return false;
        if (!q) return true;
        const hay = [c.category || "", c.title || "", ...(c.tags || [])].join(" ").toLowerCase();
        return hay.includes(q);
      });
      if (!filtered.length) {
        ctx.notify("Keine TaxoLang-Zettel mit Datumsfeld gefunden.", true);
        return;
      }
      csvSel.value = "";
      events = filtered.map((c, idx) => ({
        date: extractTaxoDate(c),
        track: idx % 2 === 0 ? "rechts" : "links",
        title: c.title || c.id,
        detail: (c.summary || "").slice(0, 90),
        epoch_pattern: "",
      }));
      renderEventsTable();
      schedulePreview();
      ctx.notify(`${events.length} Ereignis(se) aus TaxoLang übernommen.`);
    }

    function close() {
      overlay?.remove();
      overlay = null;
      document.removeEventListener("keydown", onEsc);
    }

    function onEsc(e) {
      if (e.key === "Escape") {
        e.stopPropagation();
        close();
      }
    }
    document.addEventListener("keydown", onEsc);

    const modal = el("div", { className: "csv-modal sm-modal ws-modal-wide", role: "dialog", "aria-modal": "true" },
      el("div", { className: "csv-modal-header" },
        el("div", {},
          el("h2", { className: "drawer-title", textContent: onApply ? "Zeitstrahl bearbeiten" : "Zeitstrahl- & Synchronopse-Werkstatt" }),
          el("div", { className: "field-hint", textContent: "Deterministischer Buchsatz via zeitstrahl.wasm (svg_kern, reine <path>-Schraffuren)." }),
        ),
        el("button", { type: "button", className: "pin-btn", textContent: "×", onClick: close }),
      ),
      el("div", { className: "ws-modal-meta-row" },
        el("label", { className: "ws-inline-field" }, el("span", { textContent: "Layout" }), layoutSel),
        el("label", { className: "ws-inline-field" }, el("span", { textContent: "Skala" }), scaleSel),
        el("label", { className: "ws-inline-field" }, el("span", { textContent: "Stil" }), styleSel),
        el("label", { className: "ws-inline-field" }, el("span", { textContent: "Breite" }), widthSel),
      ),
      el("div", { className: "ws-modal-meta-row" },
        el("label", { className: "ws-inline-field ws-inline-grow" }, el("span", { textContent: "Titel" }), titleInp),
        el("label", { className: "ws-inline-field ws-inline-grow" }, el("span", { textContent: "Unterschrift" }), captionInp),
      ),
      el("div", { className: "ws-modal-meta-row" },
        el("label", { className: "ws-inline-field ws-inline-grow" }, el("span", { textContent: "Spur links" }), leftTrackInp),
        el("label", { className: "ws-inline-field ws-inline-grow" }, el("span", { textContent: "Spur rechts" }), rightTrackInp),
      ),
      el("div", { className: "ws-diagram-split" },
        el("div", { className: "ws-diagram-left" },
          el("div", { className: "ws-modal-meta-row" },
            el("label", { className: "ws-inline-field ws-inline-grow" }, el("span", { textContent: "CSV" }), csvSel),
            el("button", {
              type: "button",
              className: "btn sm-btn",
              textContent: "+ Ereignis",
              onClick: () => {
                events.push({ date: "1800", track: "rechts", title: "Neues Ereignis", detail: "", epoch_pattern: "" });
                renderEventsTable();
                schedulePreview();
              },
            }),
          ),
          el("div", { className: "ws-modal-meta-row" },
            el("label", { className: "ws-inline-field ws-inline-grow" }, el("span", { textContent: "TaxoLang" }), taxoFilterInp),
            el("button", { type: "button", className: "btn sm-btn", textContent: "Aus TaxoLang laden", onClick: importFromTaxo }),
          ),
          eventsHost,
        ),
        el("div", { className: "ws-diagram-preview-wrap" },
          el("div", { className: "section-label", textContent: "Live-Vorschau" }),
          previewHost,
          warnEl,
        ),
      ),
      el("div", { className: "csv-modal-footer" },
        el("button", { type: "button", className: "btn", textContent: "Abbrechen", onClick: close }),
        el("button", {
          type: "button",
          className: "btn btn-primary",
          textContent: "Übernehmen",
          onClick: () => {
            const text = serializeTimelineBlock(currentCfg());
            if (onApply) onApply(text);
            else ctx.editor.insert(`\n\`\`\`zeitstrahl\n${text}\n\`\`\`\n`);
            close();
          },
        }),
      ),
    );

    overlay = el("div", { className: "csv-modal-backdrop" }, modal);
    overlay.addEventListener("mousedown", (e) => { if (e.target === overlay) close(); });
    document.body.append(overlay);

    [layoutSel, scaleSel, styleSel, widthSel, csvSel].forEach((s) => s.addEventListener("change", schedulePreview));
    [titleInp, captionInp, leftTrackInp, rightTrackInp].forEach((inp) => inp.addEventListener("input", schedulePreview));

    if (ctx.project?.listDataFiles) {
      try {
        const files = (await ctx.project.listDataFiles()) || [];
        for (const f of files) {
          const opt = el("option", { value: f, textContent: f });
          if (f === cfg.source) opt.selected = true;
          csvSel.append(opt);
        }
      } catch {
        // still
      }
    }

    renderEventsTable();
    if (fromTaxo && !code) await importFromTaxo();
    schedulePreview();
  }

  const onEventOpen = (event) => {
    const d = event.detail || {};
    openWorkshop({ code: d.code || null, onApply: d.onApply || null, fromTaxo: Boolean(d.fromTaxo) });
  };
  window.addEventListener("sm:open-zeitstrahl-workshop", onEventOpen);

  const disposeWidget = ctx.editor.registerBlockWidget({
    language: "zeitstrahl",
    render(code, container, widgetCtx) {
      buildCardHeader(widgetCtx?.headerEl, code, widgetCtx);
      container.innerHTML = '<div class="cm-block-widget-status">Zeitstrahl wird gerendert…</div>';
      const cfg = parseTimelineBlock(code);
      return renderTimelineFromConfig(cfg)
        .then((resp) => {
          container.innerHTML = resp.svg;
        })
        .catch((err) => {
          container.innerHTML = "";
          container.append(el("div", { className: "cm-block-widget-error", textContent: `Zeitstrahl-Fehler: ${err.message || err}` }));
        })
        .finally(() => widgetCtx?.requestMeasure?.());
    },
  });

  ctx.commands.register({
    id: "zeitstrahl.openWorkshop",
    title: "Zeitstrahl- & Synchronopse-Werkstatt öffnen",
    run() {
      openWorkshop({});
    },
  });

  const disposeExport = ctx.export.beforeCompile(async (job) => {
    let idx = 0;
    for (const chapter of job.chapters) {
      TIMELINE_BLOCK_RE.lastIndex = 0;
      const matches = [...chapter.content.matchAll(TIMELINE_BLOCK_RE)];
      if (matches.length === 0) continue;
      let updated = "";
      let cursor = 0;
      for (const m of matches) {
        updated += chapter.content.slice(cursor, m.index);
        idx += 1;
        const assetRel = `_sm_gen/zeitstrahl_${idx}.svg`;
        try {
          const cfg = parseTimelineBlock(m[1]);
          const resp = await renderTimelineFromConfig(cfg);
          job.assets[assetRel] = resp.svg;
          const width = cfg.width || "100%";
          updated += cfg.caption?.trim()
            ? `#figure(image("/${assetRel}", width: ${width}), caption: [${escapeTypstBrackets(cfg.caption.trim())}])`
            : `#figure(image("/${assetRel}", width: ${width}))`;
        } catch (err) {
          ctx.notify(`Zeitstrahl-Export-Hinweis (${chapter.file}): ${err.message || err}`, true);
          updated += m[0];
        }
        cursor = m.index + m[0].length;
      }
      updated += chapter.content.slice(cursor);
      chapter.content = updated;
    }
    return job;
  });

  return () => {
    window.removeEventListener("sm:open-zeitstrahl-workshop", onEventOpen);
    disposeWidget();
    disposeExport();
    overlay?.remove();
  };
}
