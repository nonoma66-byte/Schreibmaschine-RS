const UNIT_FILES = [
  "anhalt_dessau.toml",
  "kursachsen.toml",
  "preussen.toml",
  "frankreich.toml",
  "hrr.toml",
  "antike_rom.toml",
];

const CATEGORIES = [
  { id: "alle", label: "Alle Kategorien" },
  { id: "volume_liquid", label: "Hohlmaße (flüssig)" },
  { id: "volume_dry", label: "Hohlmaße (trocken)" },
  { id: "length", label: "Längen" },
  { id: "area", label: "Flächen" },
  { id: "weight", label: "Gewichte" },
  { id: "count", label: "Zählmaße" },
  { id: "currency", label: "Währungen" },
];

const TERRITORIES = [
  { id: "protestant_1700", label: "Protestantisch / Anhalt / Preußen / Sachsen (1700)" },
  { id: "catholic_1582", label: "Katholische Territorien (1582)" },
  { id: "england_1752", label: "England (1752)" },
  { id: "russia_1918", label: "Russland (1918)" },
];

function parseTomlArrayTables(raw, tableName) {
  const items = [];
  const header = `[[${tableName}]]`;
  let current = null;
  for (const rawLine of String(raw || "").split(/\r?\n/)) {
    const line = rawLine.trim();
    if (!line || line.startsWith("#")) continue;
    if (line === header) {
      if (current) items.push(current);
      current = {};
      continue;
    }
    if (line.startsWith("[")) {
      if (current) items.push(current);
      current = null;
      continue;
    }
    if (!current) continue;
    const eq = line.indexOf("=");
    if (eq === -1) continue;
    const key = line.slice(0, eq).trim();
    let val = line.slice(eq + 1).trim();
    if (val.startsWith('"') && val.endsWith('"')) {
      val = val.slice(1, -1).replace(/\\"/g, '"');
    } else if (val === "true") {
      val = true;
    } else if (val === "false") {
      val = false;
    } else if (/^-?\d+(\.\d+)?$/.test(val)) {
      val = Number(val);
    }
    current[key] = val;
  }
  if (current) items.push(current);
  return items;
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

export async function register(ctx) {
  let wasmPromise = null;
  let dataPromise = null;
  let overlay = null;
  let activeTab = "units";

  function ensureWasm() {
    if (!wasmPromise) {
      wasmPromise = ctx.wasm.load("histcalc.wasm").catch((err) => {
        wasmPromise = null;
        throw err;
      });
    }
    return wasmPromise;
  }

  function ensureData() {
    if (!dataPromise) {
      dataPromise = (async () => {
        const units = [];
        for (const f of UNIT_FILES) {
          try {
            const url = new URL(`./data/einheiten/${f}`, import.meta.url).href;
            const res = await fetch(url, { cache: "no-store" });
            if (res.ok) {
              const txt = await res.text();
              for (const u of parseTomlArrayTables(txt, "unit")) {
                if (u.id && u.name && Number.isFinite(u.si_factor)) {
                  units.push({
                    id: String(u.id),
                    name: String(u.name),
                    category: String(u.category || ""),
                    region: String(u.region || ""),
                    valid_from: Number.isFinite(u.valid_from) ? Math.trunc(u.valid_from) : -5000,
                    valid_to: Number.isFinite(u.valid_to) ? Math.trunc(u.valid_to) : 9999,
                    si_unit: String(u.si_unit || ""),
                    si_factor: Number(u.si_factor),
                    subdivisions: String(u.subdivisions || ""),
                    note: String(u.note || ""),
                  });
                }
              }
            }
          } catch {
            // Einzelne Datei darf den Rest nicht blockieren
          }
        }
        // Optionale Nutzer-Ergänzungen aus plugin_configs/histcalc.toml
        try {
          const cfg = (await ctx.config.read()) || {};
          if (Array.isArray(cfg.unit)) {
            for (const u of cfg.unit) {
              if (u?.id && u?.name && Number.isFinite(Number(u.si_factor))) {
                units.push({
                  id: String(u.id),
                  name: String(u.name),
                  category: String(u.category || ""),
                  region: String(u.region || "Eigene"),
                  valid_from: Number.isFinite(Number(u.valid_from)) ? Math.trunc(Number(u.valid_from)) : -5000,
                  valid_to: Number.isFinite(Number(u.valid_to)) ? Math.trunc(Number(u.valid_to)) : 9999,
                  si_unit: String(u.si_unit || ""),
                  si_factor: Number(u.si_factor),
                  subdivisions: String(u.subdivisions || ""),
                  note: String(u.note || ""),
                });
              }
            }
          }
        } catch {
          // Optional
        }

        const fixedFeasts = [];
        try {
          const url = new URL("./data/feste_kirchenjahr.toml", import.meta.url).href;
          const res = await fetch(url, { cache: "no-store" });
          if (res.ok) {
            const txt = await res.text();
            for (const fx of parseTomlArrayTables(txt, "feast")) {
              if (fx.id && fx.name && Number.isFinite(fx.month) && Number.isFinite(fx.day)) {
                fixedFeasts.push({
                  id: String(fx.id),
                  name: String(fx.name),
                  month: Math.trunc(fx.month),
                  day: Math.trunc(fx.day),
                  leap_shift: Boolean(fx.leap_shift),
                });
              }
            }
          }
        } catch {
          // Optional
        }

        return { units, fixedFeasts };
      })().catch((err) => {
        dataPromise = null;
        throw err;
      });
    }
    return dataPromise;
  }

  function insertAtCursor(text, close = true) {
    ctx.editor.insert(text);
    if (close) closeModal();
  }

  function closeModal() {
    if (overlay) {
      overlay.remove();
      overlay = null;
    }
  }

  function onKeyDown(ev) {
    if (ev.key === "Escape" && overlay) {
      ev.preventDefault();
      closeModal();
    }
  }

  document.addEventListener("keydown", onKeyDown);

  async function openModal(initialTab = null, prefill = null) {
    if (initialTab) activeTab = initialTab;
    closeModal();

    const styleBox = {
      position: "fixed",
      inset: "0",
      background: "rgba(0, 0, 0, 0.42)",
      backdropFilter: "blur(3px)",
      display: "flex",
      alignItems: "center",
      justifyContent: "center",
      zIndex: "9200",
    };

    const card = el("div", {
      className: "modal-card",
      style: {
        width: "min(760px, 94vw)",
        maxHeight: "86vh",
        display: "flex",
        flexDirection: "column",
        gap: "12px",
        padding: "18px 20px",
        background: "var(--surface, #f8f5ee)",
        color: "var(--ink, #1e1c18)",
        border: "1px solid var(--border, rgba(0,0,0,0.18))",
        borderRadius: "10px",
        boxShadow: "0 18px 48px rgba(0,0,0,0.28)",
        overflow: "hidden",
      },
      onClick: (e) => e.stopPropagation(),
    });

    const tabBar = el("div", { style: { display: "flex", gap: "6px", borderBottom: "1px solid var(--border, rgba(0,0,0,0.12))", paddingBottom: "8px" } });
    const body = el("div", { style: { overflowY: "auto", flex: "1", display: "flex", flexDirection: "column", gap: "10px" } });

    const header = el(
      "div",
      { style: { display: "flex", justifyContent: "space-between", alignItems: "center" } },
      el("strong", { textContent: "Historischer Quellenrechner", style: { fontSize: "15px" } }),
      el("button", { className: "sm-card-btn", type: "button", textContent: "Schließen (Esc)", onClick: closeModal }),
    );

    card.append(header, tabBar, body);
    overlay = el("div", { style: styleBox, onClick: closeModal }, card);
    document.body.append(overlay);

    const tabs = [
      { id: "units", label: "Einheiten & Währungen" },
      { id: "roman", label: "Römisch & Chronogramm" },
      { id: "calendar", label: "Kalender & Feste" },
    ];

    function renderTabButtons() {
      tabBar.innerHTML = "";
      for (const t of tabs) {
        const isAct = t.id === activeTab;
        tabBar.append(
          el("button", {
            type: "button",
            className: isAct ? "btn btn-primary sm-btn" : "btn sm-btn",
            textContent: t.label,
            onClick: () => {
              activeTab = t.id;
              renderTabButtons();
              renderActiveTab();
            },
          }),
        );
      }
    }

    let mod;
    let data;
    try {
      body.textContent = "Lade histcalc.wasm und Datentabellen…";
      [mod, data] = await Promise.all([ensureWasm(), ensureData()]);
    } catch (err) {
      body.textContent = `Fehler beim Laden: ${err?.message || err}`;
      return;
    }

    function renderUnitsTab() {
      body.innerHTML = "";
      const regions = ["alle", ...new Set(data.units.map((u) => u.region))];
      const initAmt = prefill?.amount != null && String(prefill.amount).trim() !== "" ? String(prefill.amount) : "2";
      const initUnit = prefill?.unitQuery ? String(prefill.unitQuery) : "Quart";
      const amtInput = el("input", { className: "field-control", type: "number", value: initAmt, step: "any", style: { width: "90px" } });
      const qInput = el("input", { className: "field-control", type: "text", placeholder: "Einheit (z. B. Quart, Elle, Taler)…", value: initUnit });
      const yearInput = el("input", { className: "field-control", type: "number", placeholder: "Jahr (z. B. 1795)", value: "1795", style: { width: "110px" } });
      const catSel = el("select", { className: "input-sm" }, ...CATEGORIES.map((c) => el("option", { value: c.id, textContent: c.label })));
      const regSel = el("select", { className: "input-sm" }, ...regions.map((r) => el("option", { value: r, textContent: r === "alle" ? "Alle Regionen" : r })));
      const out = el("div", { style: { display: "flex", flexDirection: "column", gap: "8px" } });

      function update() {
        const yr = yearInput.value.trim() ? Number(yearInput.value) : null;
        const res = mod.callJson("query", {
          action: "units_convert",
          amount: Number(amtInput.value) || 1,
          unit_query: qInput.value,
          year: Number.isFinite(yr) ? Math.trunc(yr) : null,
          region: regSel.value,
          category: catSel.value,
          units: data.units,
        });
        out.innerHTML = "";
        if (!res.ok) {
          out.textContent = res.error || "Fehler";
          return;
        }
        if (!res.results.length) {
          out.append(el("p", { className: "field-hint", textContent: "Keine passenden historischen Einheiten für diese Filter gefunden." }));
          return;
        }
        for (const u of res.results) {
          out.append(
            el(
              "div",
              { style: { padding: "8px 10px", border: "1px solid var(--border, rgba(0,0,0,0.12))", borderRadius: "6px", display: "flex", flexDirection: "column", gap: "4px" } },
              el("div", { style: { display: "flex", justifyContent: "space-between", gap: "8px" } },
                el("strong", { textContent: `${u.name} → ${u.si_formatted}` }),
                el("span", { className: "field-hint", textContent: `${u.region} · ${u.valid_from}–${u.valid_to}` }),
              ),
              el("div", { className: "field-hint", textContent: `${u.subdivisions}${u.note ? ` — ${u.note}` : ""}` }),
              el("div", { style: { display: "flex", gap: "6px", marginTop: "4px" } },
                el("button", { type: "button", className: "sm-card-btn", textContent: "Als Text", onClick: () => insertAtCursor(u.text_insert) }),
                el("button", { type: "button", className: "sm-card-btn", textContent: "Als Fußnote", onClick: () => insertAtCursor(u.footnote_insert) }),
              ),
            ),
          );
        }
      }

      for (const inp of [amtInput, qInput, yearInput, catSel, regSel]) {
        inp.addEventListener("input", update);
        inp.addEventListener("change", update);
      }

      body.append(
        el("div", { style: { display: "flex", gap: "6px", flexWrap: "wrap", alignItems: "center" } }, amtInput, qInput, yearInput, catSel, regSel),
        out,
      );
      update();
    }

    function renderRomanTab() {
      body.innerHTML = "";
      const numIn = el("input", { className: "field-control", type: "number", value: "1795", min: "1", max: "100000", style: { width: "130px" } });
      const encOut = el("div", { style: { display: "flex", flexDirection: "column", gap: "6px" } });

      function updateEnc() {
        const res = mod.callJson("query", { action: "roman_encode", number: Math.max(1, Math.trunc(Number(numIn.value) || 0)), lowercase_j: true });
        encOut.innerHTML = "";
        if (!res.ok) {
          encOut.textContent = res.error || "Ungültige Zahl";
          return;
        }
        const rows = [
          ["Klassisch", res.classic],
          ["Titeldruck (18. Jh.)", res.titled],
          ["Apostrophus (Ↄ)", res.apostrophus],
          ["Kleinbuchstaben (Urkunde)", res.lowercase],
        ];
        for (const [label, val] of rows) {
          encOut.append(
            el("div", { style: { display: "flex", justifyContent: "space-between", alignItems: "center", gap: "8px", padding: "5px 8px", border: "1px solid var(--border, rgba(0,0,0,0.1))", borderRadius: "6px" } },
              el("span", {}, el("span", { className: "field-hint", textContent: `${label}: ` }), el("strong", { textContent: val })),
              el("button", { type: "button", className: "sm-card-btn", textContent: "Einfügen", onClick: () => insertAtCursor(val) }),
            ),
          );
        }
      }
      numIn.addEventListener("input", updateEnc);

      const romIn = el("input", { className: "field-control", type: "text", placeholder: "z. B. MDCCLXXXXV, IIX, CIↃIↃCCXCV…", value: "MDCCLXXXXV" });
      const decOut = el("span", { className: "field-hint" });
      function updateDec() {
        const res = mod.callJson("query", { action: "roman_decode", text: romIn.value });
        decOut.textContent = res.ok ? `= ${res.value} (klassisch: ${res.classic})` : res.error || "Ungültig";
      }
      romIn.addEventListener("input", updateDec);

      const cgIn = el("input", { className: "field-control", type: "text", placeholder: "Lateinische/barocke Inschrift…", value: "MDCCLXXXXV" });
      const cgU = el("input", { type: "checkbox" });
      const cgW = el("input", { type: "checkbox" });
      const cgOut = el("div", { className: "field-hint" });
      function updateCg() {
        const res = mod.callJson("query", { action: "chronogram", text: cgIn.value, include_u: cgU.checked, include_w: cgW.checked });
        cgOut.textContent = res.ok ? `Summe: ${res.value}${res.breakdown ? ` (${res.breakdown})` : ""}` : res.error || "Fehler";
      }
      cgIn.addEventListener("input", updateCg);
      cgU.addEventListener("change", updateCg);
      cgW.addEventListener("change", updateCg);

      body.append(
        el("strong", { textContent: "Arabisch → Römisch (1–100 000)" }),
        numIn,
        encOut,
        el("strong", { textContent: "Römisch → Arabisch (inkl. additiv & Apostrophus)", style: { marginTop: "8px" } }),
        el("div", { style: { display: "flex", gap: "8px", alignItems: "center" } }, romIn, decOut),
        el("strong", { textContent: "Chronogramm-Auswerter", style: { marginTop: "8px" } }),
        cgIn,
        el("div", { style: { display: "flex", gap: "12px" } },
          el("label", { className: "check-row" }, cgU, el("span", { textContent: "U = V (5)" })),
          el("label", { className: "check-row" }, cgW, el("span", { textContent: "W = VV (10)" })),
        ),
        cgOut,
      );
      updateEnc();
      updateDec();
      updateCg();
    }

    function renderCalendarTab() {
      body.innerHTML = "";
      const terrSel = el("select", { className: "input-sm" }, ...TERRITORIES.map((t) => el("option", { value: t.id, textContent: t.label })));

      // 1. Datum -> Steckbrief
      const yIn = el("input", { className: "field-control", type: "number", value: "1795", style: { width: "80px" } });
      const mIn = el("input", { className: "field-control", type: "number", value: "5", min: "1", max: "12", style: { width: "60px" } });
      const dIn = el("input", { className: "field-control", type: "number", value: "12", min: "1", max: "31", style: { width: "60px" } });
      const profOut = el("div", { style: { padding: "8px 10px", border: "1px solid var(--border, rgba(0,0,0,0.12))", borderRadius: "6px" } });

      function updateProfile() {
        const res = mod.callJson("query", {
          action: "calendar_profile",
          year: Math.trunc(Number(yIn.value) || 1795),
          month: Math.trunc(Number(mIn.value) || 1),
          day: Math.trunc(Number(dIn.value) || 1),
          calendar: "auto",
          territory: terrSel.value,
        });
        profOut.innerHTML = "";
        if (!res.ok) {
          profOut.textContent = res.error || "Ungültiges Datum";
          return;
        }
        profOut.append(
          el("div", {}, el("strong", { textContent: `${res.weekday} (${res.feria}) · ` }), el("span", { textContent: `${res.gregorian.formatted} / ${res.julian.formatted}` })),
          el("div", { className: "field-hint", textContent: `Kirchenjahr: ${res.church_note}${res.revolutionary ? ` · Revolutionskalender: ${res.revolutionary.formatted}` : ""}` }),
          el("div", { style: { display: "flex", gap: "6px", marginTop: "6px" } },
            el("button", { type: "button", className: "sm-card-btn", textContent: "Datum einfügen", onClick: () => insertAtCursor(res.active_calendar === "gregorian" ? res.gregorian.formatted : res.julian.formatted) }),
            res.revolutionary && el("button", { type: "button", className: "sm-card-btn", textContent: "Rev.-Datum einfügen", onClick: () => insertAtCursor(res.revolutionary.formatted) }),
            el("button", {
              type: "button",
              className: "sm-card-btn",
              textContent: "Als Fußnote",
              onClick: () => insertAtCursor(`#footnote[${res.weekday}, ${res.gregorian.formatted} (${res.julian.formatted}${res.revolutionary ? `; ${res.revolutionary.formatted}` : ""}).]`),
            }),
          ),
        );
      }

      // 2. Urkunden-Resolver
      const exprIn = el("input", { className: "field-control", type: "text", value: "Dienstag nach Quasimodogeniti 1524", placeholder: "z. B. Feria IV post Laetare 1612…" });
      const exprOut = el("div", { className: "field-hint" });
      function updateResolve() {
        const res = mod.callJson("query", { action: "calendar_resolve", expression: exprIn.value, calendar: "auto", territory: terrSel.value });
        exprOut.innerHTML = "";
        if (!res.ok) {
          exprOut.textContent = res.error || "Nicht erkannt";
          return;
        }
        exprOut.append(
          el("span", { textContent: `${res.resolved_str} (${res.feria}; Anker: ${res.feast_anchor}) ` }),
          el("button", { type: "button", className: "sm-card-btn", textContent: "Einfügen", onClick: () => insertAtCursor(res.resolved_str) }),
          el("button", { type: "button", className: "sm-card-btn", textContent: "Fußnote", onClick: () => insertAtCursor(`#footnote[„${exprIn.value.trim()}“ entspricht dem ${res.resolved_str}.]`) }),
        );
      }

      // 3. Jahres-Festtafel & Manuskript-Check
      const feastOut = el("div", { style: { maxHeight: "190px", overflowY: "auto", border: "1px solid var(--border, rgba(0,0,0,0.1))", borderRadius: "6px", padding: "6px 8px", fontSize: "12.5px" } });
      function updateFeasts() {
        const res = mod.callJson("query", {
          action: "calendar_feasts",
          year: Math.trunc(Number(yIn.value) || 1795),
          calendar: "auto",
          territory: terrSel.value,
          fixed_feasts: data.fixedFeasts,
        });
        feastOut.innerHTML = "";
        if (!res.ok) {
          feastOut.textContent = res.error || "Fehler";
          return;
        }
        feastOut.append(el("div", { className: "field-hint", textContent: `Ostern ${res.year}: ${res.easter_str} (${res.calendar})${res.is_leap ? " · Schaltjahr" : ""}` }));
        for (const f of res.feasts) {
          feastOut.append(el("div", { textContent: `${f.date_str} — ${f.name} (${f.weekday})${f.note ? ` [${f.note}]` : ""}` }));
        }
      }

      const chkOut = el("div", { className: "field-hint" });
      const chkBtn = el("button", {
        type: "button",
        className: "sm-card-btn",
        textContent: "Manuskript-Daten prüfen (nur Hinweise)",
        onClick: () => {
          const text = ctx.editor.getText ? ctx.editor.getText() : ctx.editor.getSelection() || "";
          const res = mod.callJson("query", { action: "calendar_check_text", text, territory: terrSel.value });
          chkOut.innerHTML = "";
          if (!res.ok) {
            chkOut.textContent = res.error || "Fehler";
            return;
          }
          if (!res.findings.length) {
            chkOut.textContent = "Keine Wochentags- oder Schaltjahr-Abweichungen gefunden.";
            return;
          }
          for (const f of res.findings) {
            chkOut.append(el("div", { textContent: `⚠ „${f.original}“: ${f.message}` }));
          }
        },
      });

      for (const inp of [yIn, mIn, dIn, terrSel]) {
        inp.addEventListener("input", () => { updateProfile(); updateFeasts(); updateResolve(); });
        inp.addEventListener("change", () => { updateProfile(); updateFeasts(); updateResolve(); });
      }
      exprIn.addEventListener("input", updateResolve);

      body.append(
        el("div", { style: { display: "flex", gap: "8px", alignItems: "center", flexWrap: "wrap" } }, el("span", { className: "field-hint", textContent: "Territorium:" }), terrSel),
        el("strong", { textContent: "Datum → Steckbrief" }),
        el("div", { style: { display: "flex", gap: "6px", alignItems: "center" } }, dIn, ".", mIn, ".", yIn),
        profOut,
        el("strong", { textContent: "Urkunden-Resolver (DE & Latein/Feria)", style: { marginTop: "6px" } }),
        exprIn,
        exprOut,
        el("strong", { textContent: "Jahres-Festtafel", style: { marginTop: "6px" } }),
        feastOut,
        el("div", { style: { display: "flex", gap: "8px", alignItems: "center", marginTop: "4px" } }, chkBtn, chkOut),
      );
      updateProfile();
      updateResolve();
      updateFeasts();
    }

    function renderActiveTab() {
      if (activeTab === "units") renderUnitsTab();
      else if (activeTab === "roman") renderRomanTab();
      else renderCalendarTab();
    }

    renderTabButtons();
    renderActiveTab();
  }

  const onOpenEvent = (ev) => {
    const d = ev?.detail || {};
    openModal(d.tab || "units", d);
  };
  window.addEventListener("sm:open-histcalc", onOpenEvent);

  ctx.commands.register({
    id: "histcalc.open",
    title: "Historischer Quellenrechner öffnen",
    shortcut: "Mod-Alt-H",
    run() {
      openModal();
    },
  });

  return () => {
    window.removeEventListener("sm:open-histcalc", onOpenEvent);
    document.removeEventListener("keydown", onKeyDown);
    closeModal();
  };
}
