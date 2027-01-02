const CATEGORIES = [
  { id: "person", label: "Person" },
  { id: "ort", label: "Ort" },
  { id: "item", label: "Item / Artefakt" },
  { id: "begriff", label: "Begriff" },
  { id: "abkuerzung", label: "Abkürzung" },
];

function slugifyId(raw) {
  return String(raw || "")
    .toLowerCase()
    .replace(/ä/g, "a")
    .replace(/ö/g, "o")
    .replace(/ü/g, "u")
    .replace(/ß/g, "ss")
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-+|-+$/g, "") || "eintrag";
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
  let overlay = null;
  let activeTab = "register";

  function ensureWasm() {
    if (!wasmPromise) {
      wasmPromise = ctx.wasm.load("buch_apparat.wasm").catch((err) => {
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

  async function buildCombinedCatalog(apparatus) {
    const map = new Map();
    const add = (canonical, register, synonyms = []) => {
      const c = String(canonical || "").trim();
      if (!c) return;
      const key = c.toLowerCase();
      if (!map.has(key)) {
        map.set(key, { canonical: c, register: register || "stichwort", synonyms: new Set() });
      }
      const entry = map.get(key);
      for (const s of synonyms || []) {
        if (s && String(s).trim()) entry.synonyms.add(String(s).trim());
      }
    };

    for (const r of apparatus.register_terms || []) add(r.canonical, r.register, r.synonyms);
    for (const g of apparatus.glossary || []) {
      const reg = g.kategorie === "person" ? "personen" : g.kategorie === "ort" ? "orte" : "stichwort";
      add(g.begriff, reg, g.synonyme);
    }
    for (const en of apparatus.eigennamen || []) add(en, "personen", []);
    try {
      const taxo = await ctx.project.listTaxoCards();
      const cards = Array.isArray(taxo) ? taxo : taxo?.cards || [];
      for (const card of cards) {
        const reg = card.category === "ort" ? "orte" : (card.category === "figur" || card.category === "autor" || card.category === "person") ? "personen" : "stichwort";
        add(card.title, reg, card.synonyms || []);
      }
    } catch {
      // TaxoLang optional
    }

    return [...map.values()].map((x) => ({
      canonical: x.canonical,
      register: x.register,
      synonyms: [...x.synonyms],
    }));
  }

  async function openModal(initialTab = null) {
    if (initialTab) activeTab = initialTab;
    closeModal();

    const card = el("div", {
      className: "modal-card",
      style: {
        width: "min(900px, 95vw)",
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
    });

    const header = el(
      "div",
      { style: { display: "flex", justifyContent: "space-between", alignItems: "center", gap: "8px" } },
      el("div", {},
        el("strong", { textContent: "Buch-Apparat — Register & Glossar", style: { fontSize: "15px" } }),
        el("div", { className: "field-hint", textContent: "Spec 037 + 039 vereint (buch_apparat.wasm auf text_kern, TaxoLang-Spoiler-Schutz)." }),
      ),
      el("button", { className: "sm-card-btn", type: "button", textContent: "Schließen (Esc)", onClick: closeModal }),
    );

    const tabBar = el("div", { style: { display: "flex", gap: "6px", borderBottom: "1px solid var(--border, rgba(0,0,0,0.12))", paddingBottom: "8px" } });
    const body = el("div", { style: { overflowY: "auto", flex: "1", minHeight: "0", display: "flex", flexDirection: "column", gap: "10px" } });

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
      { id: "register", label: "Register-Spürhund" },
      { id: "glossary", label: "Glossar & Abkürzungen" },
    ];

    let mod;
    let apparatus;
    let chapters;
    try {
      body.textContent = "Lade buch_apparat.wasm und Projektdaten…";
      [mod, apparatus, chapters] = await Promise.all([
        ensureWasm(),
        ctx.project.readApparatus(),
        ctx.project.readChapters(),
      ]);
    } catch (err) {
      body.textContent = `Fehler beim Laden: ${err?.message || err}`;
      return;
    }

    const activeChapter = chapters[0] || { id: "", path: "" };

    function renderTabButtons() {
      tabBar.innerHTML = "";
      for (const t of tabs) {
        tabBar.append(
          el("button", {
            type: "button",
            className: activeTab === t.id ? "btn btn-primary sm-btn" : "btn sm-btn",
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

    async function addRegisterTerm(canonical, register) {
      const terms = [...(apparatus.register_terms || [])];
      if (!terms.some((t) => t.canonical.toLowerCase() === canonical.toLowerCase())) {
        terms.push({ canonical, register: register || "stichwort", synonyms: [] });
        await ctx.project.saveRegisterTerms(terms);
        apparatus.register_terms = terms;
      }
      ctx.notify(`In register_begriffe.toml aufgenommen: ${canonical}`);
    }

    async function addGlossaryStub(term, category) {
      const entries = [...(apparatus.glossary || [])];
      const id = slugifyId(term);
      if (!entries.some((e) => e.id === id)) {
        entries.push({
          id,
          begriff: term,
          kategorie: category || "begriff",
          synonyme: [],
          aussprache: "",
          kurz: "",
          lang: "",
          siehe_auch: [],
          randglossar: false,
          source: "glossar",
        });
        await ctx.project.saveGlossary(entries);
        apparatus.glossary = entries;
      }
      ctx.notify(`In glossar.toml angelegt: ${term}`);
    }

    async function renderRegisterTab() {
      body.innerHTML = "";
      const catalog = await buildCombinedCatalog(apparatus);
      const res = mod.callJson("scan_index", {
        chapters: chapters.map((c) => ({ id: c.id, title: c.title, text: c.text })),
        catalog,
        options: { discover_unknown: true, min_occurrences: 2, accent_insensitive: true },
      });
      if (!res.ok) {
        body.textContent = res.error || "Register-Scan fehlgeschlagen.";
        return;
      }

      const selectedHits = new Map();
      const applyBtn = el("button", {
        type: "button",
        className: "btn btn-primary sm-btn",
        textContent: "Im aktiven Kapitel auszeichnen (1 Undo)",
        disabled: true,
        onClick: async () => {
          const items = [...selectedHits.values()];
          if (!items.length) return;
          const activeId = items[0].chapter_id;
          const sameChapter = items.filter((h) => h.chapter_id === activeId);
          if (activeChapter.path && activeId !== activeChapter.id) {
            await ctx.project.jumpToChapterSpan(activeId, 0, 0);
          }
          const changes = sameChapter.map((h) => ({ from: h.start, to: h.end, insert: h.suggested_tag }));
          const count = typeof ctx.editor.applyChanges === "function" ? ctx.editor.applyChanges(changes) : 0;
          ctx.notify(`${count} Register-Markierung(en) eingefügt (Strg+Z zum Widerrufen).`);
          chapters = await ctx.project.readChapters();
          renderRegisterTab();
        },
      });

      function updateApply() {
        applyBtn.disabled = selectedHits.size === 0;
        applyBtn.textContent = selectedHits.size > 0
          ? `Markierungen einfügen (${selectedHits.size}, 1 Undo)`
          : "Im aktiven Kapitel auszeichnen (1 Undo)";
      }

      body.append(
        el("div", { style: { display: "flex", justifyContent: "space-between", alignItems: "center", gap: "8px", flexWrap: "wrap" } },
          el("span", { className: "field-hint", textContent: `${catalog.length} Katalogbegriffe · ${res.total_matches} unmarkierte Fundstelle(n) · ${res.discoveries.length} neue Kandidaten` }),
          el("div", { style: { display: "flex", gap: "6px" } },
            el("button", { type: "button", className: "btn sm-btn", textContent: "Neu scannen", onClick: renderRegisterTab }),
            applyBtn,
          ),
        ),
      );

      for (const grp of res.groups || []) {
        const grpBox = el("div", { style: { border: "1px solid var(--border, rgba(0,0,0,0.12))", borderRadius: "8px", padding: "8px 10px", display: "flex", flexDirection: "column", gap: "5px" } });
        grpBox.append(el("strong", { textContent: `${grp.canonical} (${grp.register}) — ${grp.total_hits}×` }));
        for (const h of grp.hits.slice(0, 40)) {
          const hKey = `${h.chapter_id}:${h.start}:${h.end}`;
          const cb = el("input", {
            type: "checkbox",
            onChange: (e) => {
              if (e.target.checked) selectedHits.set(hKey, h);
              else selectedHits.delete(hKey);
              updateApply();
            },
          });
          grpBox.append(
            el("div", { style: { display: "flex", justifyContent: "space-between", alignItems: "center", gap: "8px", fontSize: "12px", paddingLeft: "10px" } },
              el("label", { className: "check-row", style: { flex: "1", minWidth: "0" } },
                cb,
                el("span", { style: { overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" } },
                  el("span", { className: "field-hint", textContent: `${h.chapter_title}, Z.${h.line}: ` }),
                  h.context_snippet,
                ),
              ),
              el("button", {
                type: "button",
                className: "sm-card-btn",
                textContent: "→ Springen",
                onClick: async () => {
                  closeModal();
                  await ctx.project.jumpToChapterSpan(h.chapter_id, h.start, h.end);
                },
              }),
            ),
          );
        }
        body.append(grpBox);
      }

      if ((res.discoveries || []).length > 0) {
        body.append(el("strong", { textContent: "Neu entdeckte Mehrwort-Kandidaten (Entdecker-Modus)", style: { marginTop: "6px" } }));
        for (const d of res.discoveries.slice(0, 25)) {
          const catGuess = d.suggested_register === "personen" ? "person" : d.suggested_register === "orte" ? "ort" : "begriff";
          body.append(
            el("div", { style: { display: "flex", justifyContent: "space-between", alignItems: "center", gap: "8px", padding: "5px 8px", border: "1px solid var(--border, rgba(0,0,0,0.1))", borderRadius: "6px", fontSize: "12.5px" } },
              el("span", {}, el("strong", { textContent: d.phrase }), el("span", { className: "field-hint", textContent: ` · ${d.count}× · ${d.suggested_register}` })),
              el("div", { style: { display: "flex", gap: "5px" } },
                el("button", { type: "button", className: "sm-card-btn", textContent: "+ Register", onClick: async () => { await addRegisterTerm(d.phrase, d.suggested_register); renderRegisterTab(); } }),
                el("button", { type: "button", className: "sm-card-btn", textContent: "+ Glossar", onClick: async () => { await addGlossaryStub(d.phrase, catGuess); } }),
                el("button", { type: "button", className: "sm-card-btn", textContent: "+ Beide", onClick: async () => { await addRegisterTerm(d.phrase, d.suggested_register); await addGlossaryStub(d.phrase, catGuess); renderRegisterTab(); } }),
              ),
            ),
          );
        }
      }
    }

    function renderGlossaryTab() {
      body.innerHTML = "";
      let sortMode = "din5007";
      let selectedId = apparatus.glossary[0]?.id || null;

      const split = el("div", { style: { display: "grid", gridTemplateColumns: "minmax(250px, 38%) 1fr", gap: "12px", flex: "1", minHeight: "340px" } });
      const leftCol = el("div", { style: { display: "flex", flexDirection: "column", gap: "6px", overflowY: "auto", minHeight: "0", paddingRight: "4px" } });
      const rightCol = el("div", { style: { border: "1px solid var(--border, rgba(0,0,0,0.12))", borderRadius: "8px", padding: "12px", overflowY: "auto", display: "flex", flexDirection: "column", gap: "8px" } });

      const sortSel = el("select", { className: "input-sm" },
        el("option", { value: "din5007", textContent: "DIN 5007 (A–Z)" }),
        el("option", { value: "category", textContent: "Nach Kategorie" }),
      );

      const newBtn = el("button", {
        type: "button",
        className: "btn sm-btn btn-primary",
        textContent: "+ Begriff",
        onClick: () => {
          const id = `begriff-${Date.now().toString().slice(-4)}`;
          apparatus.glossary.push({
            id,
            begriff: "Neuer Begriff",
            kategorie: "begriff",
            synonyme: [],
            aussprache: "",
            kurz: "",
            lang: "",
            siehe_auch: [],
            randglossar: false,
            source: "glossar",
          });
          selectedId = id;
          refreshGlossary();
        },
      });

      const statusEl = el("span", { className: "field-hint" });

      function renderEditor(reportMap) {
        rightCol.innerHTML = "";
        const entry = apparatus.glossary.find((e) => e.id === selectedId);
        if (!entry) {
          rightCol.append(el("p", { className: "field-hint", textContent: "Links einen Eintrag wählen oder oben „+ Begriff“ anlegen." }));
          return;
        }
        const rep = reportMap.get(entry.id);
        const isTaxo = entry.source === "taxo";

        if (isTaxo) {
          rightCol.append(el("div", { className: "pf-banner is-green", textContent: "TaxoLang-Quelle (nur lesen) — Spoiler-Schutz aktiv: interne Zettel-Notizen werden niemals exportiert." }));
        }
        if (rep && (rep.broken_refs?.length || rep.cycle_refs?.length)) {
          const msgs = [];
          if (rep.broken_refs?.length) msgs.push(`Tote Verweise: ${rep.broken_refs.join(", ")}`);
          if (rep.cycle_refs?.length) msgs.push(`Zirkelbezug: ${rep.cycle_refs.join(", ")}`);
          rightCol.append(el("div", { className: "pf-banner is-yellow", textContent: msgs.join(" · ") }));
        }

        const fBegriff = el("input", { className: "field-control", value: entry.begriff || "", disabled: isTaxo });
        const fKat = el("select", { className: "field-control", disabled: isTaxo },
          ...CATEGORIES.map((c) => el("option", { value: c.id, textContent: c.label, selected: entry.kategorie === c.id })),
        );
        const fSyns = el("input", { className: "field-control", value: (entry.synonyme || []).join(", "), placeholder: "Kommagetrennte Synonyme", disabled: isTaxo });
        const fPron = el("input", { className: "field-control", value: entry.aussprache || "", placeholder: "z. B. KÄL-tass", disabled: isTaxo });
        const fKurz = el("textarea", { className: "field-control", rows: "2", placeholder: "1 Satz (für Randglossar / Kurzliste)", disabled: isTaxo }, entry.kurz || "");
        const fLang = el("textarea", { className: "field-control", rows: "4", placeholder: "Ausführliche Erklärung für das Buch-Ende-Glossar…", disabled: isTaxo }, entry.lang || "");
        const fRefs = el("input", { className: "field-control", value: (entry.siehe_auch || []).join(", "), placeholder: "IDs, z. B. nordmark, tharion", disabled: isTaxo });
        const fRand = el("input", { type: "checkbox", checked: Boolean(entry.randglossar), disabled: isTaxo });

        const btnRow = el("div", { style: { display: "flex", gap: "8px", flexWrap: "wrap", marginTop: "4px" } });
        if (rep?.first_chapter_id) {
          btnRow.append(
            el("button", {
              type: "button",
              className: "btn sm-btn",
              textContent: `→ Erstnennung (${rep.first_chapter_title}, Z.${rep.first_line})`,
              onClick: async () => {
                closeModal();
                await ctx.project.jumpToChapterSpan(rep.first_chapter_id, rep.first_start || 0, rep.first_end || 0);
              },
            }),
          );
        }
        if (!isTaxo) {
          btnRow.append(
            el("button", {
              type: "button",
              className: "btn btn-primary sm-btn",
              textContent: "In glossar.toml speichern",
              onClick: async () => {
                entry.begriff = fBegriff.value.trim() || entry.begriff;
                entry.kategorie = fKat.value;
                entry.synonyme = fSyns.value.split(",").map((s) => s.trim()).filter(Boolean);
                entry.aussprache = fPron.value.trim();
                entry.kurz = fKurz.value.trim();
                entry.lang = fLang.value.trim();
                entry.siehe_auch = fRefs.value.split(",").map((s) => s.trim()).filter(Boolean);
                entry.randglossar = fRand.checked;
                await ctx.project.saveGlossary(apparatus.glossary);
                ctx.notify(`Glossar gespeichert: ${entry.begriff}`);
                refreshGlossary();
              },
            }),
            el("button", {
              type: "button",
              className: "btn sm-btn btn-danger",
              textContent: "Löschen",
              onClick: async () => {
                apparatus.glossary = apparatus.glossary.filter((e) => e.id !== entry.id);
                await ctx.project.saveGlossary(apparatus.glossary);
                selectedId = apparatus.glossary[0]?.id || null;
                refreshGlossary();
              },
            }),
          );
        }

        rightCol.append(
          el("label", { className: "field-label", textContent: "Begriff" }), fBegriff,
          el("div", { style: { display: "grid", gridTemplateColumns: "1fr 1fr", gap: "8px" } },
            el("div", {}, el("label", { className: "field-label", textContent: "Kategorie" }), fKat),
            el("div", {}, el("label", { className: "field-label", textContent: "Aussprache" }), fPron),
          ),
          el("label", { className: "field-label", textContent: "Synonyme" }), fSyns,
          el("label", { className: "field-label", textContent: "Kurzdefinition (Randglossar)" }), fKurz,
          el("label", { className: "field-label", textContent: "Langdefinition (Buch-Ende)" }), fLang,
          el("label", { className: "field-label", textContent: "Querverweise (siehe_auch IDs)" }), fRefs,
          el("label", { className: "check-row" }, fRand, el("span", { textContent: "Bei Erstnennung als Randglossar ausgeben (Spec 024)" })),
          btnRow,
        );
      }

      function refreshGlossary() {
        const res = mod.callJson("analyze_glossary", {
          chapters: chapters.map((c) => ({ id: c.id, title: c.title, text: c.text })),
          entries: apparatus.glossary,
          vocab_words: apparatus.vocab_words || [],
          options: { first_per_chapter: false, discover_unknown: true, min_occurrences: 2, accent_insensitive: true, sort_mode: sortMode },
        });
        leftCol.innerHTML = "";
        if (!res.ok) {
          leftCol.textContent = res.error || "Analyse-Fehler";
          return;
        }
        statusEl.textContent = `${res.entries.length} Einträge · ${res.broken_ref_count} tote Verweise · ${res.cycle_count} Zyklen · ${res.candidates.length} Vorschläge`;
        const repMap = new Map(res.entries.map((r) => [r.id, r]));

        for (const r of res.entries) {
          const badges = [];
          badges.push(r.orphaned ? "Ungenutzt" : `${r.total_count}×`);
          if (r.broken_refs?.length) badges.push("⚠ Toter Verweis");
          if (r.cycle_refs?.length) badges.push("⚠ Zirkel");
          const isSel = r.id === selectedId;
          leftCol.append(
            el("button", {
              type: "button",
              className: isSel ? "btn btn-primary sm-btn" : "btn sm-btn",
              style: { textAlign: "left", display: "flex", justifyContent: "space-between", gap: "6px" },
              onClick: () => {
                selectedId = r.id;
                refreshGlossary();
              },
            },
              el("span", { textContent: r.begriff, style: { overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" } }),
              el("span", { textContent: badges.join(" · "), style: { fontSize: "10.5px", opacity: "0.85", flexShrink: "0" } }),
            ),
          );
        }

        if ((res.candidates || []).length > 0) {
          leftCol.append(el("div", { className: "section-label", textContent: "Weltenbau-Sieb (Vorschläge)", style: { marginTop: "8px" } }));
          for (const c of res.candidates.slice(0, 20)) {
            leftCol.append(
              el("div", { style: { display: "flex", justifyContent: "space-between", alignItems: "center", gap: "6px", padding: "4px 6px", border: "1px solid var(--border, rgba(0,0,0,0.1))", borderRadius: "6px", fontSize: "12px" } },
                el("span", { textContent: `${c.term} (${c.count}×, ${c.suggested_category})`, style: { overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" } }),
                el("button", {
                  type: "button",
                  className: "sm-card-btn",
                  textContent: "+",
                  onClick: async () => {
                    await addGlossaryStub(c.term, c.suggested_category);
                    selectedId = slugifyId(c.term);
                    refreshGlossary();
                  },
                }),
              ),
            );
          }
        }

        renderEditor(repMap);
      }

      sortSel.addEventListener("change", () => {
        sortMode = sortSel.value;
        refreshGlossary();
      });

      split.append(leftCol, rightCol);
      body.append(
        el("div", { style: { display: "flex", justifyContent: "space-between", alignItems: "center", gap: "8px", flexWrap: "wrap" } },
          statusEl,
          el("div", { style: { display: "flex", gap: "6px", alignItems: "center" } }, sortSel, newBtn),
        ),
        split,
      );
      refreshGlossary();
    }

    function renderActiveTab() {
      if (activeTab === "register") renderRegisterTab();
      else renderGlossaryTab();
    }

    renderTabButtons();
    renderActiveTab();
  }

  ctx.commands.register({
    id: "buch_apparat.open",
    title: "Buch-Apparat (Register & Glossar) öffnen",
    shortcut: "Mod-Alt-G",
    run() {
      openModal();
    },
  });

  return () => {
    document.removeEventListener("keydown", onKeyDown);
    closeModal();
  };
}
