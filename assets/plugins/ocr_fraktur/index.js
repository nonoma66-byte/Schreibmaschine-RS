const GROUP_LABELS = {
  running_header: "Fuzzy-Kolumnentitel",
  noise_line: "Scan-Rauschen / Müll-Score",
  margin_artifact: "Buchfalz- & Rand-Artefakte",
  catchword_sig: "Kustoden & Bogensignaturen",
  page_hyphen: "Silbentrennung (Seitenumbruch)",
  fraktur_ocr: "Fraktur-Verleser (f/ſ, rn/m, c/e …)",
};

const EDITION_LABELS = {
  folio_gap: "Folio-Lücke",
  folio_duplicate: "Folio-Dublette",
  folio_backwards: "Folio-Rücksprung",
  bracket: "Editionsklammer",
  line_counter: "Zeilenzähler",
};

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
    if ((val.startsWith('"') && val.endsWith('"')) || (val.startsWith("'") && val.endsWith("'"))) {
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

function formatSnippet(raw) {
  const s = String(raw || "").replace(/\r?\n/g, " ↵ ");
  return s.length > 72 ? `${s.slice(0, 71)}…` : s;
}

export async function register(ctx) {
  let wasmPromise = null;
  let listsPromise = null;
  let overlay = null;
  let activeTab = "cleanup";

  function ensureWasm() {
    if (!wasmPromise) {
      wasmPromise = ctx.wasm.load("ocr_fraktur.wasm").catch((err) => {
        wasmPromise = null;
        throw err;
      });
    }
    return wasmPromise;
  }

  function ensureLists() {
    if (!listsPromise) {
      listsPromise = (async () => {
        const wortfugen = [];
        const extraPrefixes = [];
        const verleserRules = [];

        try {
          const url = new URL("./lists/wortfugen_langes_s.toml", import.meta.url).href;
          const res = await fetch(url, { cache: "no-store" });
          if (res.ok) {
            const txt = await res.text();
            for (const o of parseTomlArrayTables(txt, "override")) {
              if (o.word && o.fraktur) wortfugen.push({ word: String(o.word), fraktur: String(o.fraktur) });
            }
            for (const p of parseTomlArrayTables(txt, "prefix")) {
              if (p.text) extraPrefixes.push(String(p.text));
            }
          }
        } catch {
          // Fallback auf eingebaute Regeln im WASM
        }

        try {
          const url = new URL("./lists/fraktur_verleser.toml", import.meta.url).href;
          const res = await fetch(url, { cache: "no-store" });
          if (res.ok) {
            const txt = await res.text();
            for (const r of parseTomlArrayTables(txt, "rule")) {
              if (r.wrong && r.right) {
                verleserRules.push({
                  wrong: String(r.wrong),
                  right: String(r.right),
                  note: r.note ? String(r.note) : null,
                });
              }
            }
          }
        } catch {
          // Fallback auf eingebaute Regeln im WASM
        }

        // Optionale 2-Ebenen-Nutzerergänzung: plugin_configs/ocr_fraktur.toml
        try {
          const cfg = (await ctx.config.read()) || {};
          if (Array.isArray(cfg.override)) {
            for (const o of cfg.override) {
              if (o?.word && o?.fraktur) wortfugen.unshift({ word: String(o.word), fraktur: String(o.fraktur) });
            }
          }
          if (Array.isArray(cfg.prefix)) {
            for (const p of cfg.prefix) {
              if (p?.text) extraPrefixes.push(String(p.text));
            }
          }
          if (Array.isArray(cfg.rule)) {
            for (const r of cfg.rule) {
              if (r?.wrong && r?.right) {
                verleserRules.unshift({
                  wrong: String(r.wrong),
                  right: String(r.right),
                  note: r.note ? String(r.note) : null,
                });
              }
            }
          }
        } catch {
          // Optional
        }

        return { wortfugen, extraPrefixes, verleserRules };
      })().catch((err) => {
        listsPromise = null;
        throw err;
      });
    }
    return listsPromise;
  }

  function jumpTo(start, end) {
    if (typeof ctx.editor.selectRange === "function") {
      ctx.editor.selectRange(start, end);
    }
  }

  function applyBatchChanges(items) {
    const changes = items.map((f) => ({ from: f.start, to: f.end, insert: f.replacement }));
    if (typeof ctx.editor.applyChanges === "function") {
      return ctx.editor.applyChanges(changes);
    }
    // Fallback, falls ein älterer Editor-Host aktiv ist
    let text = ctx.editor.getText();
    const sorted = [...changes].sort((a, b) => b.from - a.from);
    for (const c of sorted) {
      text = text.slice(0, c.from) + c.insert + text.slice(c.to);
    }
    ctx.editor.setText(text);
    return sorted.length;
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

  async function openModal(initialTab = null) {
    if (initialTab) activeTab = initialTab;
    closeModal();

    const card = el(
      "div",
      {
        className: "modal-card",
        style: {
          width: "min(820px, 94vw)",
          maxHeight: "88vh",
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
      },
    );

    const header = el(
      "div",
      { style: { display: "flex", justifyContent: "space-between", alignItems: "center", gap: "8px" } },
      el("div", {},
        el("strong", { textContent: "Historische OCR-, Langes-s- & Editions-Werkstatt", style: { fontSize: "15px" } }),
        el("div", { className: "field-hint", textContent: "Deterministisch via ocr_fraktur.wasm (text_kern) — #antiqua[...], #bild(...) & Codeblöcke bleiben geschützt." }),
      ),
      el("button", { className: "sm-card-btn", type: "button", textContent: "Schließen (Esc)", onClick: closeModal }),
    );

    const tabBar = el("div", { style: { display: "flex", gap: "6px", borderBottom: "1px solid var(--border, rgba(0,0,0,0.12))", paddingBottom: "8px" } });
    const body = el("div", { style: { overflowY: "auto", flex: "1", display: "flex", flexDirection: "column", gap: "10px", minHeight: "0" } });

    card.append(header, tabBar, body);
    overlay = el(
      "div",
      {
        style: {
          position: "fixed",
          inset: "0",
          background: "rgba(0, 0, 0, 0.42)",
          backdropFilter: "blur(3px)",
          display: "flex",
          alignItems: "center",
          justifyContent: "center",
          zIndex: "9200",
        },
        onClick: closeModal,
      },
      card,
    );
    document.body.append(overlay);

    const tabs = [
      { id: "cleanup", label: "OCR-Bereinigung" },
      { id: "long_s", label: "Langes s (ſ ↔ s)" },
      { id: "edition", label: "Editions-Prüfer & Maße" },
    ];

    let mod;
    let lists;
    try {
      body.textContent = "Lade ocr_fraktur.wasm und Wortlisten…";
      [mod, lists] = await Promise.all([ensureWasm(), ensureLists()]);
    } catch (err) {
      body.textContent = `Fehler beim Laden: ${err?.message || err}`;
      return;
    }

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

    function renderCleanupTab() {
      body.innerHTML = "";
      const hygieneStatus = el("span", { className: "field-hint", textContent: "Entfernt Steuerzeichen, SHY/ZWSP, Ersatzzeichen, PUA-Glyphen & doppelte Leerzeichen." });
      const reviewHost = el("div", { style: { display: "flex", flexDirection: "column", gap: "10px" } });
      const selectedIds = new Set();
      let lastFindings = [];

      const btnHygiene = el("button", {
        type: "button",
        className: "btn btn-primary sm-btn",
        textContent: "Stufe 1: Technische Hygiene ausführen",
        onClick: () => {
          const text = ctx.editor.getText();
          const res = mod.callJson("process_ocr", { action: "hygiene_auto", text });
          if (!res.ok) {
            ctx.notify(res.error || "Hygiene-Fehler", true);
            return;
          }
          if (res.changes_count === 0) {
            hygieneStatus.textContent = "Bereits sauber — 0 technische Artefakte gefunden.";
            return;
          }
          ctx.editor.setText(res.text);
          hygieneStatus.textContent = `${res.changes_count} bereinigt (Steuer: ${res.removed_control}, unsichtbar: ${res.removed_invisible}, Leerzeichen: ${res.normalized_spaces}).`;
          runReviewScan();
        },
      });

      const btnApplySelected = el("button", {
        type: "button",
        className: "btn btn-primary sm-btn",
        textContent: "Ausgewählte anwenden (1 Undo)",
        disabled: true,
        onClick: () => {
          const chosen = lastFindings.filter((f) => selectedIds.has(f.id));
          if (!chosen.length) return;
          const applied = applyBatchChanges(chosen);
          ctx.notify(`${applied} OCR-Vorschläge in einem Schritt angewandt (Strg+Z zum Widerrufen).`);
          runReviewScan();
        },
      });

      function updateApplyBtn() {
        const count = selectedIds.size;
        btnApplySelected.disabled = count === 0;
        btnApplySelected.textContent = count > 0
          ? `Ausgewählte anwenden (${count}, 1 Undo)`
          : "Ausgewählte anwenden (1 Undo)";
      }

      function renderFindings() {
        reviewHost.innerHTML = "";
        if (!lastFindings.length) {
          reviewHost.append(el("p", { className: "field-hint", textContent: "Keine Stufe-2-Treffer (Strukturmüll oder Fraktur-Verleser) gefunden." }));
          updateApplyBtn();
          return;
        }
        const byGroup = new Map();
        for (const f of lastFindings) {
          if (!byGroup.has(f.group)) byGroup.set(f.group, []);
          byGroup.get(f.group).push(f);
        }

        for (const [grp, items] of byGroup.entries()) {
          const grpCheck = el("input", {
            type: "checkbox",
            checked: items.every((f) => selectedIds.has(f.id)),
            onChange: (e) => {
              for (const f of items) {
                if (e.target.checked) selectedIds.add(f.id);
                else selectedIds.delete(f.id);
              }
              renderFindings();
            },
          });

          const box = el("div", {
            style: {
              border: "1px solid var(--border, rgba(0,0,0,0.12))",
              borderRadius: "8px",
              padding: "8px 10px",
              display: "flex",
              flexDirection: "column",
              gap: "6px",
            },
          },
            el("label", { className: "check-row", style: { fontWeight: "600" } },
              grpCheck,
              el("span", { textContent: `${GROUP_LABELS[grp] || grp} (${items.length})` }),
            ),
          );

          for (const f of items) {
            const cb = el("input", {
              type: "checkbox",
              checked: selectedIds.has(f.id),
              onChange: (e) => {
                if (e.target.checked) selectedIds.add(f.id);
                else selectedIds.delete(f.id);
                grpCheck.checked = items.every((it) => selectedIds.has(it.id));
                updateApplyBtn();
              },
            });
            const replTxt = f.replacement === "" ? "⟨entfernen⟩" : f.replacement;
            box.append(
              el("div", { style: { display: "flex", justifyContent: "space-between", alignItems: "center", gap: "8px", paddingLeft: "18px", fontSize: "12.5px" } },
                el("label", { className: "check-row", style: { flex: "1", minWidth: "0" } },
                  cb,
                  el("span", { style: { overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" } },
                    el("span", { className: "field-hint", textContent: `Z. ${f.line}: ` }),
                    el("code", { textContent: formatSnippet(f.original) }),
                    " → ",
                    el("strong", { textContent: replTxt }),
                  ),
                ),
                el("button", {
                  type: "button",
                  className: "sm-card-btn",
                  textContent: "→ Springen",
                  onClick: () => jumpTo(f.start, f.end),
                }),
              ),
            );
          }
          reviewHost.append(box);
        }
        updateApplyBtn();
      }

      function runReviewScan() {
        const text = ctx.editor.getText();
        const res = mod.callJson("process_ocr", {
          action: "analyze_review",
          text,
          verleser_rules: lists.verleserRules,
        });
        if (!res.ok) {
          reviewHost.textContent = res.error || "Analyse-Fehler";
          return;
        }
        lastFindings = res.findings || [];
        selectedIds.clear();
        renderFindings();
      }

      const btnRescan = el("button", {
        type: "button",
        className: "btn sm-btn",
        textContent: "Neu prüfen",
        onClick: runReviewScan,
      });

      body.append(
        el("div", { style: { padding: "8px 10px", border: "1px solid var(--border, rgba(0,0,0,0.12))", borderRadius: "8px", display: "flex", flexDirection: "column", gap: "6px" } },
          el("div", { style: { display: "flex", gap: "8px", alignItems: "center", flexWrap: "wrap" } }, btnHygiene, hygieneStatus),
        ),
        el("div", { style: { display: "flex", justifyContent: "space-between", alignItems: "center", gap: "8px", flexWrap: "wrap" } },
          el("strong", { textContent: "Stufe 2: Strukturmüll & Fraktur-Verleser (nur review)" }),
          el("div", { style: { display: "flex", gap: "6px" } }, btnRescan, btnApplySelected),
        ),
        reviewHost,
      );
      runReviewScan();
    }

    function renderLongSTab() {
      body.innerHTML = "";
      let mode = "modernize";
      const keepSsChk = el("input", { type: "checkbox" });
      const keepSsWrap = el("label", { className: "check-row" }, keepSsChk, el("span", { textContent: "Auslaut-‚ſs/ſz‘ als ‚ss‘ statt ‚ß‘" }));
      const statusEl = el("div", { className: "field-hint" });
      const listHost = el("div", { style: { display: "flex", flexDirection: "column", gap: "5px" } });
      let lastRes = null;

      const radMod = el("input", { type: "radio", name: "ocr-longs-mode", value: "modernize", checked: true });
      const radFrk = el("input", { type: "radio", name: "ocr-longs-mode", value: "fraktur" });

      const btnApply = el("button", {
        type: "button",
        className: "btn btn-primary sm-btn",
        textContent: "Umwandlung anwenden (1 Undo)",
        disabled: true,
        onClick: () => {
          if (!lastRes || !lastRes.changes_count) return;
          ctx.editor.setText(lastRes.text);
          ctx.notify(`${lastRes.changes_count} Langes-s-Änderungen übernommen (Strg+Z zum Widerrufen).`);
          runPreview();
        },
      });

      function runPreview() {
        mode = radFrk.checked ? "fraktur" : "modernize";
        keepSsWrap.style.display = mode === "modernize" ? "flex" : "none";
        const text = ctx.editor.getText();
        const payload = mode === "modernize"
          ? { action: "long_s_modernize", text, keep_ss: keepSsChk.checked }
          : { action: "long_s_fraktur", text, wortfugen: lists.wortfugen, extra_prefixes: lists.extraPrefixes };
        const res = mod.callJson("process_ocr", payload);
        listHost.innerHTML = "";
        if (!res.ok) {
          statusEl.textContent = res.error || "Fehler";
          btnApply.disabled = true;
          return;
        }
        lastRes = res;
        btnApply.disabled = res.changes_count === 0;
        statusEl.textContent = res.changes_count === 0
          ? "Keine Änderungen erforderlich (geschützte #antiqua[...]-Bereiche bleiben unangetastet)."
          : `${res.changes_count} Stelle(n) erkannt. Vorschau zeigt bis zu 80 Einträge:`;

        const preview = (res.findings || []).slice(0, 80);
        for (const f of preview) {
          listHost.append(
            el("div", { style: { display: "flex", justifyContent: "space-between", alignItems: "center", gap: "8px", padding: "4px 8px", border: "1px solid var(--border, rgba(0,0,0,0.08))", borderRadius: "6px", fontSize: "12.5px" } },
              el("span", {},
                el("span", { className: "field-hint", textContent: `Z. ${f.line}: ` }),
                el("code", { textContent: f.original }),
                " → ",
                el("strong", { textContent: f.replacement }),
              ),
              el("button", { type: "button", className: "sm-card-btn", textContent: "→ Springen", onClick: () => jumpTo(f.start, f.end) }),
            ),
          );
        }
      }

      radMod.addEventListener("change", runPreview);
      radFrk.addEventListener("change", runPreview);
      keepSsChk.addEventListener("change", runPreview);

      body.append(
        el("div", { style: { display: "flex", gap: "14px", flexWrap: "wrap", alignItems: "center" } },
          el("label", { className: "check-row" }, radMod, el("span", { textContent: "Modus A: Modernisieren (ſ → s / ss / ß)" })),
          el("label", { className: "check-row" }, radFrk, el("span", { textContent: "Modus B: Fraktur-Satz (s → ſ)" })),
        ),
        el("div", { style: { display: "flex", justifyContent: "space-between", alignItems: "center", gap: "8px", flexWrap: "wrap" } },
          keepSsWrap,
          el("div", { style: { display: "flex", gap: "6px" } },
            el("button", { type: "button", className: "btn sm-btn", textContent: "Vorschau aktualisieren", onClick: runPreview }),
            btnApply,
          ),
        ),
        statusEl,
        listHost,
      );
      runPreview();
    }

    function renderEditionTab() {
      body.innerHTML = "";
      const findingsHost = el("div", { style: { display: "flex", flexDirection: "column", gap: "6px" } });
      const measuresHost = el("div", { style: { display: "flex", flexDirection: "column", gap: "6px" } });

      function runCheck() {
        const text = ctx.editor.getText();
        const res = mod.callJson("process_ocr", { action: "edition_check", text });
        findingsHost.innerHTML = "";
        measuresHost.innerHTML = "";
        if (!res.ok) {
          findingsHost.textContent = res.error || "Fehler";
          return;
        }

        const fs = res.findings || [];
        if (!fs.length) {
          findingsHost.append(el("p", { className: "field-hint", textContent: "Keine Folio-, Klammer- oder Zeilenzähler-Abweichungen gefunden." }));
        } else {
          for (const f of fs) {
            findingsHost.append(
              el("div", { style: { display: "flex", justifyContent: "space-between", alignItems: "center", gap: "8px", padding: "6px 8px", border: "1px solid var(--border, rgba(0,0,0,0.12))", borderRadius: "6px", fontSize: "12.5px" } },
                el("div", {},
                  el("strong", { textContent: `${EDITION_LABELS[f.kind] || f.kind} (Z. ${f.line}:${f.col})` }),
                  el("div", { className: "field-hint", textContent: f.message }),
                ),
                el("button", { type: "button", className: "sm-card-btn", textContent: "→ Springen", onClick: () => jumpTo(f.start, f.end) }),
              ),
            );
          }
        }

        const ms = res.measures || [];
        if (!ms.length) {
          measuresHost.append(el("p", { className: "field-hint", textContent: "Keine historischen Maßangaben (Quart, Lot, Pfund, Elle …) erkannt." }));
        } else {
          for (const m of ms) {
            measuresHost.append(
              el("div", { style: { display: "flex", justifyContent: "space-between", alignItems: "center", gap: "8px", padding: "5px 8px", border: "1px solid var(--border, rgba(0,0,0,0.1))", borderRadius: "6px", fontSize: "12.5px" } },
                el("span", {},
                  el("span", { className: "field-hint", textContent: `Z. ${m.line}: ` }),
                  el("strong", { textContent: m.original }),
                  el("span", { className: "field-hint", textContent: ` → ${m.amount_str} ${m.unit_query}` }),
                ),
                el("div", { style: { display: "flex", gap: "6px" } },
                  el("button", { type: "button", className: "sm-card-btn", textContent: "→ Springen", onClick: () => jumpTo(m.start, m.end) }),
                  el("button", {
                    type: "button",
                    className: "sm-card-btn",
                    textContent: "In Quellenrechner…",
                    onClick: () => {
                      closeModal();
                      window.dispatchEvent(
                        new CustomEvent("sm:open-histcalc", {
                          detail: { tab: "units", amount: m.amount_str, unitQuery: m.unit_query },
                        }),
                      );
                    },
                  }),
                ),
              ),
            );
          }
        }
      }

      body.append(
        el("div", { style: { display: "flex", justifyContent: "space-between", alignItems: "center" } },
          el("strong", { textContent: "Diplomatischer Editions-Prüfer (Folio, Klammern, Zeilenzähler)" }),
          el("button", { type: "button", className: "btn sm-btn", textContent: "Neu prüfen", onClick: runCheck }),
        ),
        findingsHost,
        el("strong", { textContent: "Historische Maße (Brücke zu Quellenrechner / Spec 031)", style: { marginTop: "6px" } }),
        measuresHost,
      );
      runCheck();
    }

    function renderActiveTab() {
      if (activeTab === "cleanup") renderCleanupTab();
      else if (activeTab === "long_s") renderLongSTab();
      else renderEditionTab();
    }

    renderTabButtons();
    renderActiveTab();
  }

  ctx.commands.register({
    id: "ocr_fraktur.open",
    title: "Historische OCR- & Editions-Werkstatt öffnen",
    shortcut: "Mod-Alt-O",
    run() {
      openModal();
    },
  });

  return () => {
    document.removeEventListener("keydown", onKeyDown);
    closeModal();
  };
}
