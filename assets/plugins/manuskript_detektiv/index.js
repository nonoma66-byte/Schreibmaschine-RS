const RULE_GROUPS = [
  { id: "all", label: "Alle Regeln" },
  { id: "drift.", label: "Schreibweisen-Drift" },
  { id: "links.", label: "Tote & verwaiste Links" },
  { id: "text.", label: "Absatz-Dubletten" },
  { id: "structure.", label: "Struktur & Korrekturen" },
  { id: "citations.", label: "Beleg-Hygiene (Ebd./Anm.)" },
];

const SEV_LABELS = {
  error: "Fehler",
  warn: "Warnung",
  info: "Hinweis",
};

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

  function ensureWasm() {
    if (!wasmPromise) {
      wasmPromise = ctx.wasm.load("buch_detektiv.wasm").catch((err) => {
        wasmPromise = null;
        throw err;
      });
    }
    return wasmPromise;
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

  async function openModal() {
    closeModal();

    let sevFilter = "all";
    let groupFilter = "all";
    let lastResp = null;

    const card = el("div", {
      className: "modal-card",
      style: {
        width: "min(840px, 94vw)",
        maxHeight: "88vh",
        display: "flex",
        flexDirection: "column",
        gap: "10px",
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

    const header = el(
      "div",
      { style: { display: "flex", justifyContent: "space-between", alignItems: "center", gap: "8px" } },
      el("div", {},
        el("strong", { textContent: "Manuskript-Detektiv — Buch-Schlussredaktion", style: { fontSize: "15px" } }),
        el("div", { className: "field-hint", textContent: "100 % offline & strikt lesend (buch_detektiv.wasm auf text_kern)." }),
      ),
      el("button", { className: "sm-card-btn", type: "button", textContent: "Schließen (Esc)", onClick: closeModal }),
    );

    const chkOrphans = el("input", { type: "checkbox", checked: true });
    const chkIgnoreQuotes = el("input", { type: "checkbox", checked: true });
    const groupSel = el("select", { className: "input-sm" }, ...RULE_GROUPS.map((g) => el("option", { value: g.id, textContent: g.label })));
    const summaryEl = el("div", { className: "pf-banner", textContent: "Prüfung läuft…" });
    const sevBar = el("div", { style: { display: "flex", gap: "6px", flexWrap: "wrap", alignItems: "center" } });
    const listHost = el("div", { style: { overflowY: "auto", flex: "1", minHeight: "0", display: "flex", flexDirection: "column", gap: "6px" } });

    const btnRun = el("button", {
      type: "button",
      className: "btn btn-primary sm-btn",
      textContent: "Neu prüfen",
      onClick: runInspection,
    });

    const controls = el(
      "div",
      { style: { display: "flex", gap: "10px", alignItems: "center", flexWrap: "wrap", justifyContent: "space-between" } },
      el("div", { style: { display: "flex", gap: "12px", flexWrap: "wrap", alignItems: "center" } },
        el("label", { className: "check-row" }, chkOrphans, el("span", { textContent: "Verwaiste Assets melden" })),
        el("label", { className: "check-row" }, chkIgnoreQuotes, el("span", { textContent: "Zitate bei Drift ignorieren" })),
      ),
      el("div", { style: { display: "flex", gap: "6px", alignItems: "center" } }, groupSel, btnRun),
    );

    card.append(header, controls, summaryEl, sevBar, listHost);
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

    function renderSevBar() {
      sevBar.innerHTML = "";
      const s = lastResp?.summary || { total: 0, errors: 0, warns: 0, infos: 0 };
      const pills = [
        { id: "all", label: `Alle (${s.total})` },
        { id: "error", label: `Fehler (${s.errors})` },
        { id: "warn", label: `Warnungen (${s.warns})` },
        { id: "info", label: `Hinweise (${s.infos})` },
      ];
      for (const p of pills) {
        sevBar.append(
          el("button", {
            type: "button",
            className: sevFilter === p.id ? "sm-card-btn is-active" : "sm-card-btn",
            textContent: p.label,
            onClick: () => {
              sevFilter = p.id;
              renderSevBar();
              renderFindings();
            },
          }),
        );
      }
    }

    function renderFindings() {
      listHost.innerHTML = "";
      if (!lastResp) return;
      const items = (lastResp.findings || []).filter((f) => {
        if (sevFilter !== "all" && f.severity !== sevFilter) return false;
        if (groupFilter !== "all" && !String(f.rule_id || "").startsWith(groupFilter)) return false;
        return true;
      });
      if (!items.length) {
        listHost.append(el("p", { className: "field-hint", textContent: "Keine Befunde für diesen Filter." }));
        return;
      }

      for (const f of items) {
        const borderCol = f.severity === "error"
          ? "rgba(180, 60, 50, 0.55)"
          : f.severity === "warn"
            ? "rgba(196, 130, 32, 0.5)"
            : "var(--border, rgba(0,0,0,0.14))";

        const actions = el("div", { style: { display: "flex", gap: "6px", flexShrink: "0" } });
        if (f.chapter_id) {
          actions.append(
            el("button", {
              type: "button",
              className: "sm-card-btn",
              textContent: "→ Springen",
              onClick: async () => {
                closeModal();
                await ctx.project.jumpToChapterSpan(f.chapter_id, f.start, f.end);
              },
            }),
          );
        }
        if (f.rule_id === "drift.spelling" && Array.isArray(f.variants) && f.variants.length >= 2) {
          const majority = f.variants[0]?.form || "";
          const minority = f.variants[f.variants.length - 1]?.form || "";
          actions.append(
            el("button", {
              type: "button",
              className: "sm-card-btn",
              textContent: "Suchen & Ersetzen…",
              onClick: () => {
                closeModal();
                ctx.project.openProjectSearch(minority, majority);
              },
            }),
          );
        }

        const metaParts = [SEV_LABELS[f.severity] || f.severity, f.rule_id];
        if (f.chapter_title) metaParts.push(f.line > 0 ? `${f.chapter_title}, Z. ${f.line}` : f.chapter_title);

        listHost.append(
          el(
            "div",
            {
              style: {
                padding: "8px 10px",
                border: `1px solid ${borderCol}`,
                borderRadius: "8px",
                display: "flex",
                justifyContent: "space-between",
                alignItems: "flex-start",
                gap: "10px",
                fontSize: "12.5px",
              },
            },
            el("div", { style: { display: "flex", flexDirection: "column", gap: "2px", minWidth: "0" } },
              el("strong", { textContent: f.message }),
              el("span", { className: "field-hint", textContent: metaParts.join(" · ") }),
            ),
            actions,
          ),
        );
      }
    }

    async function runInspection() {
      summaryEl.className = "pf-banner";
      summaryEl.textContent = "Lade Kapitel, Assets & buch_detektiv.wasm…";
      listHost.innerHTML = "";
      try {
        const [mod, chapters, assets] = await Promise.all([
          ensureWasm(),
          ctx.project.readChapters(),
          ctx.project.listAssets(),
        ]);
        const res = mod.callJson("inspect_book", {
          chapters,
          assets,
          options: {
            min_dup_chars: 120,
            check_orphans: chkOrphans.checked,
            ignore_quotes_for_drift: chkIgnoreQuotes.checked,
          },
        });
        if (!res.ok) {
          summaryEl.className = "pf-banner is-red";
          summaryEl.textContent = res.error || "Prüfung fehlgeschlagen.";
          return;
        }
        lastResp = res;
        const s = res.summary;
        const tone = s.errors > 0 ? "is-red" : s.warns > 0 ? "is-yellow" : "is-green";
        summaryEl.className = `pf-banner ${tone}`;
        summaryEl.textContent = `${s.chapters_checked} Kapitel geprüft — ${s.errors} Fehler · ${s.warns} Warnungen · ${s.infos} Hinweise`;
        renderSevBar();
        renderFindings();
      } catch (err) {
        summaryEl.className = "pf-banner is-red";
        summaryEl.textContent = `Fehler: ${err?.message || err}`;
      }
    }

    groupSel.addEventListener("change", () => {
      groupFilter = groupSel.value;
      renderFindings();
    });
    chkOrphans.addEventListener("change", runInspection);
    chkIgnoreQuotes.addEventListener("change", runInspection);

    renderSevBar();
    await runInspection();
  }

  ctx.commands.register({
    id: "manuskript_detektiv.open",
    title: "Manuskript-Detektiv starten",
    shortcut: "Mod-Alt-D",
    run() {
      openModal();
    },
  });

  return () => {
    document.removeEventListener("keydown", onKeyDown);
    closeModal();
  };
}
