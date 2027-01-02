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

function parseNumberList(raw) {
  const s = String(raw || "").trim();
  if (!s) return [];
  const parts = s.split(/[;\s]+|,(?=\s*-?\d|\s*$)/g);
  const out = [];
  for (const p of parts) {
    const cleaned = p.trim().replace(",", ".");
    if (!cleaned) continue;
    const n = Number(cleaned);
    if (Number.isFinite(n)) out.push(n);
  }
  return out;
}

function parseMacroArgs(argStr) {
  const res = { firstStr: null, firstNums: null, named: {} };
  const s = String(argStr || "").trim();
  if (!s) return res;

  // Führende String-Konstante "..." oder Array (...)
  if (s.startsWith('"')) {
    const m = s.match(/^"((?:\\.|[^"\\])*)"/);
    if (m) res.firstStr = m[1].replace(/\\"/g, '"').replace(/\\\\/g, "\\");
  } else if (s.startsWith("(")) {
    const end = s.indexOf(")");
    if (end !== -1) {
      res.firstNums = parseNumberList(s.slice(1, end));
    }
  }

  const kvRe = /\b([a-zA-Z_äöüÄÖÜ0-9-]+)\s*:\s*(?:"((?:\\.|[^"\\])*)"|\(([^)]*)\)|([+-]?[0-9.,]+\s*(?:mm|cm|pt)?|true|false|[a-zA-Z0-9_-]+))/g;
  let m;
  while ((m = kvRe.exec(s)) !== null) {
    const key = m[1].toLowerCase();
    if (m[2] !== undefined) res.named[key] = m[2];
    else if (m[3] !== undefined) res.named[key] = m[3];
    else if (m[4] !== undefined) res.named[key] = m[4];
  }
  return res;
}

function parseKvBlock(code) {
  const out = {};
  for (const rawLine of String(code || "").split(/\r?\n/)) {
    const line = rawLine.trim();
    if (!line || line.startsWith("//") || line.startsWith("#")) continue;
    const idx = line.indexOf(":");
    if (idx === -1) continue;
    const k = line.slice(0, idx).trim().toLowerCase();
    const v = line.slice(idx + 1).trim();
    out[k] = v;
  }
  return out;
}

function parseCsvColumnValues(csv, colSpec) {
  if (!csv || !Array.isArray(csv.rows) || csv.rows.length === 0) return [];
  const header = Array.isArray(csv.headers) && csv.headers.length > 0 ? csv.headers : csv.rows[0];
  const startRow = Array.isArray(csv.headers) && csv.headers.length > 0 ? 0 : 1;
  let colIdx = 0;
  if (typeof colSpec === "number" && Number.isFinite(colSpec)) {
    colIdx = Math.max(0, Math.floor(colSpec));
  } else if (typeof colSpec === "string" && colSpec.trim()) {
    const cs = colSpec.trim();
    if (/^\d+$/.test(cs)) {
      colIdx = parseInt(cs, 10);
    } else {
      const found = header.findIndex((h) => String(h).trim().toLowerCase() === cs.toLowerCase());
      if (found !== -1) colIdx = found;
    }
  } else if (header.length >= 2) {
    colIdx = 1;
  }
  const vals = [];
  for (let i = startRow; i < csv.rows.length; i += 1) {
    const row = csv.rows[i];
    if (!row || colIdx >= row.length) continue;
    const raw = String(row[colIdx] ?? "").trim().replace(/\s+/g, "").replace(",", ".");
    const num = Number(raw);
    if (Number.isFinite(num)) vals.push(num);
  }
  return vals;
}

function parseNormRange(raw) {
  if (!raw) return { norm_min: undefined, norm_max: undefined };
  const nums = parseNumberList(String(raw).replace(/[–—]/g, " ").replace(/-(?=\s)/g, " "));
  if (nums.length >= 2) return { norm_min: nums[0], norm_max: nums[1] };
  return { norm_min: undefined, norm_max: undefined };
}

function parseSimpleLengthMm(raw, fallback) {
  const m = String(raw || "").trim().match(/^([0-9.,]+)\s*(mm|cm|pt|px)?$/i);
  if (!m) return fallback;
  const n = parseFloat(m[1].replace(",", "."));
  if (!Number.isFinite(n) || n <= 0) return fallback;
  const unit = (m[2] || "px").toLowerCase();
  if (unit === "cm") return n * 28.3465;
  if (unit === "mm") return n * 2.83465;
  return n;
}

function splitProtectedSegments(input) {
  const tokenRegex = /(```[\s\S]*?```|`[^`\n]*`|\/\/[^\n]*)/g;
  const parts = [];
  let lastIndex = 0;
  let m;
  while ((m = tokenRegex.exec(input)) !== null) {
    if (m.index > lastIndex) {
      parts.push({ raw: false, text: input.slice(lastIndex, m.index) });
    }
    parts.push({ raw: true, text: m[0] });
    lastIndex = m.index + m[0].length;
  }
  if (lastIndex < input.length) {
    parts.push({ raw: false, text: input.slice(lastIndex) });
  }
  return parts;
}

const CAT_LABELS = {
  chem: "Chemie",
  si: "SI",
  key: "Bestimmungsschlüssel",
  harris: "Harris-Matrix",
  leiden: "Leidener Klammern",
};

export async function register(ctx) {
  let wasmPromise = null;
  let overlay = null;
  let activeTab = "chem";

  function ensureWasm() {
    if (!wasmPromise) {
      wasmPromise = ctx.wasm.load("fachsatz.wasm").catch((err) => {
        wasmPromise = null;
        throw err;
      });
    }
    return wasmPromise;
  }

  async function runOp(payload) {
    const handle = await ensureWasm();
    return handle.callJson("run_fachsatz", payload);
  }

  async function resolveSparklineValues(cfg) {
    if (cfg.source && ctx.project?.readCsv) {
      try {
        const csv = await ctx.project.readCsv(cfg.source);
        const vals = parseCsvColumnValues(csv, cfg.col);
        if (vals.length > 0) return vals;
      } catch {
        // Fallback auf Inline-Werte
      }
    }
    return cfg.values || [];
  }

  // =========================================================================
  // Export-Staging (beforeCompile) — Codeblöcke & Inline-Code bleiben intakt
  // =========================================================================
  async function stageChapterText(text, handle, assets) {
    if (!text || (!text.includes("#chem(") && !text.includes("#si(") && !text.includes("#sparkline(") && !text.includes("#massstab("))) {
      return text;
    }
    const segs = splitProtectedSegments(text);
    const out = [];

    for (const seg of segs) {
      if (seg.raw) {
        out.push(seg.text);
        continue;
      }
      let s = seg.text;

      // 1. #chem("...") -> natives aufrechtes Prosa-Typst
      s = s.replace(/#chem\(\s*"((?:\\.|[^"\\])*)"\s*\)/g, (full, rawFormula) => {
        const unesc = rawFormula.replace(/\\"/g, '"').replace(/\\\\/g, "\\");
        const resp = handle.callJson("run_fachsatz", { op: "chem", input: unesc });
        return resp?.ok && resp.typst ? resp.typst : full;
      });

      // 2. #si("...") -> normgerechtes deutsches Prosa-Typst
      s = s.replace(/#si\(\s*"((?:\\.|[^"\\])*)"\s*(?:,\s*[^)]*)?\)/g, (full, rawExpr) => {
        const unesc = rawExpr.replace(/\\"/g, '"').replace(/\\\\/g, "\\");
        const args = parseMacroArgs(full.slice(4, -1));
        const resp = handle.callJson("run_fachsatz", {
          op: "si",
          input: unesc,
          uncertainty_style: args.named.unsicherheit || "paren",
          unit_style: args.named.stil || "slash",
        });
        return resp?.ok && resp.typst ? resp.typst : full;
      });

      // 3. #sparkline(...) -> _sm_gen/fachsatz_spark_<hash>.svg
      const sparkMatches = [...s.matchAll(/#sparkline\(([^)]*)\)/g)];
      if (sparkMatches.length > 0) {
        let rebuilt = "";
        let last = 0;
        for (const m of sparkMatches) {
          rebuilt += s.slice(last, m.index);
          const full = m[0];
          const inner = m[1];
          if (/\bsvg\s*:/i.test(inner)) {
            rebuilt += full;
          } else {
            const parsed = parseMacroArgs(inner);
            const cfg = {
              source: parsed.firstStr && /\.csv$/i.test(parsed.firstStr) ? parsed.firstStr : null,
              values: parsed.firstNums || parseNumberList(parsed.firstStr || ""),
              col: parsed.named.spalte || parsed.named.col || "",
            };
            const vals = await resolveSparklineValues(cfg);
            if (vals.length > 0) {
              const norm = parseNormRange(parsed.named.norm);
              const req = {
                op: "sparkline",
                values: vals,
                width: parseSimpleLengthMm(parsed.named.breite, 88),
                height: parseSimpleLengthMm(parsed.named.hoehe, 18),
                norm_min: norm.norm_min,
                norm_max: norm.norm_max,
                show_minmax: parsed.named.minmax !== "false",
                show_end: parsed.named.ende !== "false",
                hatch_pattern: parsed.named.muster || "diag-rechts",
                ink: parsed.named.farbe || "currentColor",
              };
              const key = simpleHash(JSON.stringify(req));
              const rel = `_sm_gen/fachsatz_spark_${key}.svg`;
              if (!assets[rel]) {
                const resp = handle.callJson("run_fachsatz", req);
                if (resp?.ok && resp.svg) assets[rel] = resp.svg;
              }
              if (assets[rel]) {
                const cleanInner = inner.trim();
                rebuilt += cleanInner
                  ? `#sparkline(${cleanInner}, svg: "/${rel}")`
                  : `#sparkline((), svg: "/${rel}")`;
              } else {
                rebuilt += full;
              }
            } else {
              rebuilt += full;
            }
          }
          last = m.index + full.length;
        }
        rebuilt += s.slice(last);
        s = rebuilt;
      }

      // 4. #massstab(...) -> _sm_gen/fachsatz_scale_<hash>.svg (100 % K)
      s = s.replace(/#massstab\(([^)]*)\)/g, (full, inner) => {
        if (/\bsvg\s*:/i.test(inner)) return full;
        const parsed = parseMacroArgs(inner);
        const lenNum = parseFloat(String(parsed.named.laenge || parsed.named.length || "5").replace(",", "."));
        const segNum = parseInt(String(parsed.named.segmente || parsed.named.segments || "5"), 10);
        const req = {
          op: "massstab",
          length: Number.isFinite(lenNum) && lenNum > 0 ? lenNum : 5,
          unit: parsed.named.einheit || parsed.named.unit || "cm",
          segments: Number.isFinite(segNum) && segNum >= 1 ? segNum : 5,
          scale_label: parsed.named.massstab || parsed.named.scale || "",
          subdivide_first: parsed.named.unterteilung !== "false",
          ink: "#000000",
        };
        const key = simpleHash(JSON.stringify(req));
        const rel = `_sm_gen/fachsatz_scale_${key}.svg`;
        if (!assets[rel]) {
          const resp = handle.callJson("run_fachsatz", req);
          if (resp?.ok && resp.svg) assets[rel] = resp.svg;
        }
        if (!assets[rel]) return full;
        const cleanInner = inner.trim();
        return cleanInner
          ? `#massstab(${cleanInner}, svg: "/${rel}")`
          : `#massstab(svg: "/${rel}")`;
      });

      out.push(s);
    }

    return out.join("");
  }

  const disposeExport = ctx.export.beforeCompile(async (job) => {
    let handle = null;
    try {
      handle = await ensureWasm();
    } catch {
      return job;
    }
    const assets = job.assets || {};
    const chapters = [];
    for (const ch of job?.chapters || []) {
      const next = await stageChapterText(ch.content || "", handle, assets);
      chapters.push(next === ch.content ? ch : { ...ch, content: next });
    }
    return { ...job, assets, chapters };
  });

  // =========================================================================
  // Live-Block-Widgets für ```sparkline und ```massstab
  // =========================================================================
  const disposeSparkWidget = ctx.editor.registerBlockWidget({
    language: "sparkline",
    label: "Tufte-Sparkline (fachsatz.wasm)",
    async render(code, container) {
      const kv = parseKvBlock(code);
      const vals = await resolveSparklineValues({
        source: kv.datei || kv.source || null,
        col: kv.spalte || kv.col || "",
        values: parseNumberList(kv.werte || kv.values || code),
      });
      const norm = parseNormRange(kv.norm);
      const resp = await runOp({
        op: "sparkline",
        values: vals,
        width: parseFloat(kv.breite || "180") || 180,
        height: parseFloat(kv.hoehe || "32") || 32,
        norm_min: norm.norm_min,
        norm_max: norm.norm_max,
        show_minmax: kv.minmax !== "false",
        show_end: kv.ende !== "false",
        hatch_pattern: kv.muster || "diag-rechts",
        ink: "currentColor",
      });
      container.innerHTML = resp?.ok && resp.svg ? resp.svg : "<span>Keine Sparkline-Daten.</span>";
    },
  });

  const disposeScaleWidget = ctx.editor.registerBlockWidget({
    language: "massstab",
    label: "Maßstabsbalken 100 % K (fachsatz.wasm)",
    async render(code, container) {
      const kv = parseKvBlock(code);
      const resp = await runOp({
        op: "massstab",
        length: parseFloat(String(kv.laenge || kv.length || "5").replace(",", ".")) || 5,
        unit: kv.einheit || kv.unit || "cm",
        segments: parseInt(kv.segmente || kv.segments || "5", 10) || 5,
        scale_label: kv.massstab || kv.scale || "",
        subdivide_first: kv.unterteilung !== "false",
        ink: "currentColor",
      });
      container.innerHTML = resp?.ok && resp.svg ? resp.svg : "<span>Maßstab konnte nicht gerendert werden.</span>";
    },
  });

  // =========================================================================
  // Werkstatt-Modal (3 Tabs: Chemie & SI | Sparkline & Maßstab | Prüf-Panel)
  // =========================================================================
  function closeModal() {
    if (overlay) {
      overlay.remove();
      overlay = null;
    }
  }

  function insertText(snippet) {
    if (!snippet) return;
    if (typeof ctx.editor.insertText === "function") {
      ctx.editor.insertText(snippet);
      ctx.notify("In den Editor eingefügt.");
    } else if (typeof ctx.editor.applyChanges === "function") {
      const sel = ctx.editor.getSelection?.() || { from: 0, to: 0 };
      ctx.editor.applyChanges([{ from: sel.from, to: sel.to, insert: snippet }]);
      ctx.notify("In den Editor eingefügt.");
    }
  }

  function openModal(initialTab = activeTab) {
    activeTab = initialTab;
    closeModal();

    const bodyArea = el("div", {
      style: { padding: "14px 16px", overflowY: "auto", flex: "1 1 auto", display: "flex", flexDirection: "column", gap: "12px" },
    });

    const tabButtons = {};
    const tabBar = el("div", {
      style: { display: "flex", gap: "6px", padding: "10px 16px 0", borderBottom: "1px solid var(--drawer-border)" },
    });

    function switchTab(id) {
      activeTab = id;
      for (const [tid, btn] of Object.entries(tabButtons)) {
        btn.classList.toggle("is-active", tid === id);
        btn.setAttribute("aria-selected", String(tid === id));
      }
      bodyArea.innerHTML = "";
      if (id === "chem") renderChemSiTab(bodyArea);
      else if (id === "svg") renderSvgTab(bodyArea);
      else renderValidateTab(bodyArea);
    }

    for (const [id, label] of [
      ["chem", "Chemie & SI"],
      ["svg", "Sparkline & Maßstab"],
      ["validate", "Prüf-Panel (Logik)"],
    ]) {
      const btn = el("button", {
        type: "button",
        className: "ws-tab",
        role: "tab",
        textContent: label,
        onClick: () => switchTab(id),
      });
      tabButtons[id] = btn;
      tabBar.append(btn);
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
        el("strong", { textContent: "MINT- & Fachsatz-Werkstatt", style: { fontSize: "15px" } }),
        el("div", {
          className: "field-hint",
          textContent: "fachsatz.wasm · Chemie, SI, Sparklines, 100-%-K-Maßstab & Struktur-Validatoren (Strg+Alt+F)",
        }),
      ),
      el("button", { type: "button", className: "btn sm-btn", textContent: "Schließen", onClick: closeModal }),
    );

    const dialog = el(
      "div",
      {
        role: "dialog",
        "aria-label": "MINT- & Fachsatz-Werkstatt",
        style: {
          width: "min(760px, 94vw)",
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
      tabBar,
      bodyArea,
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
    switchTab(initialTab);
  }

  // --- Tab 1: Chemie & SI ---
  function renderChemSiTab(container) {
    // Chemie-Box
    const chemInput = el("input", {
      type: "text",
      className: "field-control",
      value: "2 H2(g) + O2(g) -> 2 H2O(l)",
      placeholder: "z. B. CuSO4 * 5 H2O oder Fe^3+ + 3 OH^- <=> Fe(OH)3",
      style: { width: "100%" },
    });
    const chemOut = el("div", {
      style: { padding: "10px", borderRadius: "6px", border: "1px solid var(--drawer-border)", background: "rgba(0,0,0,0.025)", fontSize: "13px" },
    });

    async function evalChem() {
      try {
        const r = await runOp({ op: "chem", input: chemInput.value });
        chemOut.innerHTML = "";
        if (!r?.ok) {
          chemOut.textContent = r?.error || "Fehler beim Parsen.";
          return;
        }
        const badge = el("span", {
          textContent: r.is_equation ? (r.balanced ? "✓ Bilanz ausgeglichen" : "⚠ Bilanz unausgeglichen") : "Formel",
          style: {
            fontSize: "11px",
            fontWeight: "600",
            padding: "2px 6px",
            borderRadius: "4px",
            background: !r.is_equation || r.balanced ? "rgba(22,101,52,0.12)" : "rgba(185,28,28,0.12)",
            color: !r.is_equation || r.balanced ? "#166534" : "#b91c1c",
          },
        });
        chemOut.append(
          el("div", { style: { display: "flex", justifyContent: "space-between", alignItems: "center", gap: "8px" } },
            el("span", { textContent: r.plain || "—", style: { fontSize: "16px", fontFamily: "Georgia, serif" } }),
            badge,
          ),
          el("div", {
            className: "field-hint",
            style: { marginTop: "6px" },
            textContent: `Molare Masse${r.is_equation ? " (Eduktseite)" : ""}: ${String(r.molar_mass_g_mol).replace(".", ",")} g/mol · Ladung: ${r.left_charge}${r.is_equation ? ` → ${r.right_charge}` : ""}`,
          }),
        );
        if (Array.isArray(r.elements) && r.elements.length > 0) {
          const tbl = el("table", { style: { width: "100%", marginTop: "8px", borderCollapse: "collapse", fontSize: "11.5px" } });
          const head = el("tr", {}, el("th", { textContent: "Element", style: { textAlign: "left" } }), el("th", { textContent: "Links" }), ...(r.is_equation ? [el("th", { textContent: "Rechts" }), el("th", { textContent: "Diff" })] : []));
          tbl.append(head);
          for (const e of r.elements) {
            tbl.append(el("tr", {},
              el("td", { textContent: e.symbol }),
              el("td", { textContent: String(e.left), style: { textAlign: "center" } }),
              ...(r.is_equation ? [
                el("td", { textContent: String(e.right), style: { textAlign: "center" } }),
                el("td", { textContent: e.diff === 0 ? "0" : (e.diff > 0 ? `+${e.diff}` : String(e.diff)), style: { textAlign: "center", color: e.diff === 0 ? "#166534" : "#b91c1c", fontWeight: e.diff === 0 ? "400" : "700" } }),
              ] : []),
            ));
          }
          chemOut.append(tbl);
        }
        if (r.warnings?.length) {
          chemOut.append(el("div", { className: "field-hint", style: { color: "#b45309", marginTop: "6px" }, textContent: r.warnings.join(" · ") }));
        }
      } catch (err) {
        chemOut.textContent = String(err?.message || err);
      }
    }

    chemInput.addEventListener("input", evalChem);
    const chemSection = el(
      "div",
      { style: { display: "flex", flexDirection: "column", gap: "6px" } },
      el("div", { className: "section-label", textContent: "Chemie-Parser & Stöchiometrie (#chem)" }),
      el("div", { style: { display: "flex", gap: "6px" } },
        chemInput,
        el("button", {
          type: "button",
          className: "btn btn-primary sm-btn",
          textContent: "Einfügen",
          onClick: () => insertText(`#chem("${chemInput.value.trim().replace(/"/g, '\\"')}")`),
        }),
      ),
      chemOut,
    );

    // SI-Box
    const siInput = el("input", {
      type: "text",
      className: "field-control",
      value: "9.81(2) m/s^2",
      placeholder: "z. B. 1.2e-5 kg*m/s^2 oder -18.5 °C",
      style: { width: "100%" },
    });
    const siUncSel = el("select", { className: "field-control sm-select-compact" },
      el("option", { value: "paren", textContent: "Klammer: 9,81(2)" }),
      el("option", { value: "pm", textContent: "Plus/Minus: 9,81 ± 0,02" }),
    );
    const siUnitSel = el("select", { className: "field-control sm-select-compact" },
      el("option", { value: "slash", textContent: "Bruchstrich: m/s²" }),
      el("option", { value: "exp", textContent: "Hochzahl: m s⁻²" }),
    );
    const siOut = el("div", {
      style: { padding: "10px", borderRadius: "6px", border: "1px solid var(--drawer-border)", background: "rgba(0,0,0,0.025)", fontSize: "15px", fontFamily: "Georgia, serif" },
    });

    async function evalSi() {
      try {
        const r = await runOp({
          op: "si",
          input: siInput.value,
          uncertainty_style: siUncSel.value,
          unit_style: siUnitSel.value,
        });
        siOut.textContent = r?.ok ? (r.plain || "—") : (r?.error || "Fehler");
      } catch (err) {
        siOut.textContent = String(err?.message || err);
      }
    }

    siInput.addEventListener("input", evalSi);
    siUncSel.addEventListener("change", evalSi);
    siUnitSel.addEventListener("change", evalSi);

    const siSection = el(
      "div",
      { style: { display: "flex", flexDirection: "column", gap: "6px", borderTop: "1px solid var(--drawer-border)", paddingTop: "10px" } },
      el("div", { className: "section-label", textContent: "SI-Einheiten & Messunsicherheit (#si)" }),
      el("div", { style: { display: "flex", gap: "6px" } },
        siInput,
        el("button", {
          type: "button",
          className: "btn btn-primary sm-btn",
          textContent: "Einfügen",
          onClick: () => {
            const extra = [];
            if (siUncSel.value === "pm") extra.push('unsicherheit: "pm"');
            if (siUnitSel.value === "exp") extra.push('stil: "exp"');
            const tail = extra.length ? `, ${extra.join(", ")}` : "";
            insertText(`#si("${siInput.value.trim().replace(/"/g, '\\"')}"${tail})`);
          },
        }),
      ),
      el("div", { style: { display: "flex", gap: "8px", flexWrap: "wrap" } }, siUncSel, siUnitSel),
      siOut,
    );

    container.append(chemSection, siSection);
    evalChem();
    evalSi();
  }

  // --- Tab 2: Sparkline & Maßstab ---
  function renderSvgTab(container) {
    // Sparkline
    const spVals = el("input", {
      type: "text",
      className: "field-control",
      value: "12; 15; 11; 18; 16; 22; 19; 20",
      style: { width: "100%" },
    });
    const spNorm = el("input", {
      type: "text",
      className: "field-control",
      value: "14-18",
      placeholder: "z. B. 14-18 (leer = aus)",
      style: { width: "120px" },
    });
    const spCsvSel = el("select", { className: "field-control sm-select-compact" },
      el("option", { value: "", textContent: "Inline-Werte nutzen" }),
    );
    const spColInput = el("input", {
      type: "text",
      className: "field-control",
      placeholder: "CSV-Spalte (Name/Index)",
      style: { width: "150px" },
    });
    const spPreview = el("div", {
      style: { padding: "12px", borderRadius: "6px", border: "1px solid var(--drawer-border)", background: "var(--paper-bg)", display: "flex", alignItems: "center", justifyContent: "center", minHeight: "52px" },
    });

    if (ctx.project?.listDataFiles) {
      ctx.project.listDataFiles().then((files) => {
        for (const f of files || []) {
          if (/\.csv$/i.test(f)) {
            spCsvSel.append(el("option", { value: f, textContent: f }));
          }
        }
      }).catch(() => {});
    }

    async function evalSpark() {
      const vals = await resolveSparklineValues({
        source: spCsvSel.value || null,
        col: spColInput.value.trim(),
        values: parseNumberList(spVals.value),
      });
      const norm = parseNormRange(spNorm.value);
      const r = await runOp({
        op: "sparkline",
        values: vals,
        width: 160,
        height: 28,
        norm_min: norm.norm_min,
        norm_max: norm.norm_max,
        show_minmax: true,
        show_end: true,
        hatch_pattern: "diag-rechts",
        ink: "currentColor",
      });
      spPreview.innerHTML = r?.ok && r.svg ? r.svg : "<span>Keine gültigen Werte.</span>";
    }

    spVals.addEventListener("input", evalSpark);
    spNorm.addEventListener("input", evalSpark);
    spCsvSel.addEventListener("change", evalSpark);
    spColInput.addEventListener("input", evalSpark);

    const sparkBox = el(
      "div",
      { style: { display: "flex", flexDirection: "column", gap: "6px" } },
      el("div", { className: "section-label", textContent: "Tufte-Sparkline (#sparkline)" }),
      el("div", { style: { display: "flex", gap: "6px", flexWrap: "wrap", alignItems: "center" } },
        spCsvSel,
        spColInput,
        el("span", { className: "field-hint", textContent: "Norm:" }),
        spNorm,
      ),
      el("div", { style: { display: "flex", gap: "6px" } },
        spVals,
        el("button", {
          type: "button",
          className: "btn btn-primary sm-btn",
          textContent: "Einfügen",
          onClick: () => {
            const parts = [];
            if (spCsvSel.value) {
              parts.push(`"${spCsvSel.value}"`);
              if (spColInput.value.trim()) parts.push(`spalte: "${spColInput.value.trim()}"`);
            } else {
              const nums = parseNumberList(spVals.value);
              parts.push(`(${nums.join(", ")})`);
            }
            if (spNorm.value.trim()) parts.push(`norm: "${spNorm.value.trim()}"`);
            insertText(`#sparkline(${parts.join(", ")})`);
          },
        }),
      ),
      spPreview,
    );

    // Maßstabsbalken
    const msLen = el("input", { type: "number", className: "field-control field-number", value: "5", min: "0.1", step: "0.5" });
    const msUnit = el("input", { type: "text", className: "field-control", value: "cm", style: { width: "68px" } });
    const msSegs = el("input", { type: "number", className: "field-control field-number", value: "5", min: "1", max: "10" });
    const msLabel = el("input", { type: "text", className: "field-control", value: "M 1:2", style: { width: "100px" } });
    const msSub = el("input", { type: "checkbox", checked: true });
    const msPreview = el("div", {
      style: { padding: "12px", borderRadius: "6px", border: "1px solid var(--drawer-border)", background: "#ffffff", color: "#000000", display: "flex", alignItems: "center", justifyContent: "center", minHeight: "54px" },
    });

    async function evalScale() {
      const r = await runOp({
        op: "massstab",
        length: parseFloat(msLen.value) || 5,
        unit: msUnit.value.trim() || "cm",
        segments: parseInt(msSegs.value, 10) || 5,
        scale_label: msLabel.value.trim(),
        subdivide_first: msSub.checked,
        ink: "#000000",
      });
      msPreview.innerHTML = r?.ok && r.svg ? r.svg : "<span>Fehler.</span>";
    }

    for (const inp of [msLen, msUnit, msSegs, msLabel, msSub]) {
      inp.addEventListener("input", evalScale);
      inp.addEventListener("change", evalScale);
    }

    const scaleBox = el(
      "div",
      { style: { display: "flex", flexDirection: "column", gap: "6px", borderTop: "1px solid var(--drawer-border)", paddingTop: "10px" } },
      el("div", { className: "section-label", textContent: "Maßstabsbalken 100 % K (#massstab)" }),
      el("div", { style: { display: "flex", gap: "8px", flexWrap: "wrap", alignItems: "center" } },
        el("label", { className: "field-row" }, el("span", { textContent: "Länge" }), msLen),
        el("label", { className: "field-row" }, el("span", { textContent: "Einheit" }), msUnit),
        el("label", { className: "field-row" }, el("span", { textContent: "Segm." }), msSegs),
        el("label", { className: "field-row" }, el("span", { textContent: "Label" }), msLabel),
        el("label", { className: "check-row" }, msSub, el("span", { textContent: "1. Block fein" })),
        el("button", {
          type: "button",
          className: "btn btn-primary sm-btn",
          textContent: "Einfügen",
          onClick: () => {
            const parts = [
              `laenge: ${parseFloat(msLen.value) || 5}`,
              `einheit: "${msUnit.value.trim() || "cm"}"`,
              `segmente: ${parseInt(msSegs.value, 10) || 5}`,
            ];
            if (msLabel.value.trim()) parts.push(`massstab: "${msLabel.value.trim()}"`);
            if (!msSub.checked) parts.push("unterteilung: false");
            insertText(`#massstab(${parts.join(", ")})`);
          },
        }),
      ),
      msPreview,
    );

    container.append(sparkBox, scaleBox);
    evalSpark();
    evalScale();
  }

  // --- Tab 3: Struktur- & Logik-Prüf-Panel ---
  function renderValidateTab(container) {
    const fullLeidenCb = el("input", { type: "checkbox" });
    const statusEl = el("div", { className: "field-hint", textContent: "Prüft #chem, #si, Bestimmungsschlüssel, Harris-Matrix & Leidener Klammern im aktiven Dokument." });
    const filterBar = el("div", { style: { display: "flex", gap: "4px", flexWrap: "wrap" } });
    const listEl = el("div", { style: { display: "flex", flexDirection: "column", gap: "6px" } });
    const harrisBox = el("div", { hidden: true, style: { padding: "8px 10px", borderRadius: "6px", border: "1px solid var(--drawer-border)", background: "rgba(0,0,0,0.02)" } });

    let lastResp = null;
    let activeCat = "all";

    function renderList() {
      listEl.innerHTML = "";
      filterBar.innerHTML = "";
      if (!lastResp) return;

      const all = lastResp.findings || [];
      const cats = ["all", "chem", "si", "key", "harris", "leiden"];
      for (const c of cats) {
        const count = c === "all" ? all.length : all.filter((f) => f.category === c).length;
        const btn = el("button", {
          type: "button",
          className: `stil-chip${activeCat === c ? " is-active" : ""}`,
          textContent: `${c === "all" ? "Alle" : CAT_LABELS[c]} (${count})`,
          onClick: () => {
            activeCat = c;
            renderList();
          },
        });
        filterBar.append(btn);
      }

      const shown = activeCat === "all" ? all : all.filter((f) => f.category === activeCat);
      if (shown.length === 0) {
        listEl.append(el("div", { className: "field-hint", textContent: "Keine Befunde in dieser Kategorie. ✓" }));
      } else {
        for (const f of shown) {
          const item = el(
            "button",
            {
              type: "button",
              style: {
                textAlign: "left",
                width: "100%",
                padding: "8px 10px",
                borderRadius: "6px",
                border: `1px solid ${f.severity === "error" ? "rgba(185,28,28,0.4)" : "rgba(180,83,9,0.4)"}`,
                background: f.severity === "error" ? "rgba(185,28,28,0.05)" : "rgba(180,83,9,0.05)",
                color: "inherit",
                cursor: "pointer",
              },
              onClick: () => {
                if (typeof ctx.editor.selectRange === "function") {
                  ctx.editor.selectRange(f.start_u16, f.end_u16);
                  closeModal();
                }
              },
            },
            el("div", { style: { display: "flex", justifyContent: "space-between", fontSize: "11px", fontWeight: "600" } },
              el("span", { textContent: `${CAT_LABELS[f.category] || f.category} · Zeile ${f.line}:${f.col}` }),
              el("span", { textContent: f.severity === "error" ? "Fehler" : "Hinweis", style: { color: f.severity === "error" ? "#b91c1c" : "#b45309" } }),
            ),
            el("div", { textContent: f.message, style: { fontSize: "12.5px", marginTop: "3px" } }),
          );
          listEl.append(item);
        }
      }

      const hs = lastResp.harris_summary;
      if (hs && hs.node_count > 0 && hs.cycle_count === 0 && Array.isArray(hs.reduced_edges)) {
        harrisBox.hidden = false;
        harrisBox.innerHTML = "";
        const txt = hs.reduced_edges.map((e) => `${e.above} → ${e.below}`).join("\n");
        harrisBox.append(
          el("div", { className: "section-label", textContent: `Transitiv reduzierte Harris-Matrix (${hs.node_count} Befunde, ${hs.reduced_edges.length} Kanten)` }),
          el("div", { className: "field-hint", style: { margin: "4px 0" }, textContent: `Abfolge (jung → alt): ${(hs.topo_order || []).join(" → ")}` }),
          el("pre", { textContent: txt, style: { margin: "4px 0 0", fontSize: "11.5px", whiteSpace: "pre-wrap" } }),
        );
      } else {
        harrisBox.hidden = true;
      }
    }

    async function runScan() {
      const text = ctx.editor.getText?.() || "";
      statusEl.textContent = "Prüfe Dokument…";
      try {
        const r = await runOp({ op: "validate", text, leiden_full_text: fullLeidenCb.checked });
        lastResp = r;
        if (!r?.ok) {
          statusEl.textContent = r?.error || "Prüfung fehlgeschlagen.";
          return;
        }
        statusEl.textContent = `Fertig: ${r.findings.length} Befunde · ${r.chem_items.length}× #chem · ${r.si_items.length}× #si · ${r.key_summary.step_count} Schlüssel-Schritte · ${r.harris_summary.node_count} Harris-Knoten · ${r.leiden_summary.block_count} Inschrift-Blöcke.`;
        renderList();
      } catch (err) {
        statusEl.textContent = `Fehler: ${err?.message || err}`;
      }
    }

    container.append(
      el("div", { style: { display: "flex", gap: "10px", alignItems: "center", flexWrap: "wrap" } },
        el("button", { type: "button", className: "btn btn-primary sm-btn", textContent: "Dokument prüfen", onClick: runScan }),
        el("label", { className: "check-row" }, fullLeidenCb, el("span", { textContent: "Leidener Klammern im gesamten Text prüfen" })),
      ),
      statusEl,
      filterBar,
      listEl,
      harrisBox,
    );
    runScan();
  }

  const disposeCmd = ctx.commands.register({
    id: "fachsatz.open",
    title: "MINT- & Fachsatz-Werkstatt öffnen",
    shortcut: "Ctrl-Alt-F",
    run: () => openModal("chem"),
  });

  const disposeValCmd = ctx.commands.register({
    id: "fachsatz.validate",
    title: "Fachsatz prüfen (Chemie, SI, Schlüssel, Harris, Leiden)",
    run: () => openModal("validate"),
  });

  return () => {
    closeModal();
    if (typeof disposeCmd === "function") disposeCmd();
    if (typeof disposeValCmd === "function") disposeValCmd();
    if (typeof disposeExport === "function") disposeExport();
    if (typeof disposeSparkWidget === "function") disposeSparkWidget();
    if (typeof disposeScaleWidget === "function") disposeScaleWidget();
  };
}
