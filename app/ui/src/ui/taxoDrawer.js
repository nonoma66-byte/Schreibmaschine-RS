/**
 * Linker Drawer: TaxoLang-Notizkasten (Spec 014).
 * - 3 Sichten: Baum (`parent:`), Kategorie, Chronologie (`date`/`year`)
 * - Live-Filter nach Titel, `~`-Synonymen, `#`-Tags & Kategorie
 * - Vorschaukarte mit Porträt (`sm-asset://`) & Direkt-Aktionen (Bearbeiten, + Anker, + Infobox, + Register)
 * - Inkrementeller Kapitel-Radar inkl. „Gemeinsame Auftritte“ (Mehrfachauswahl)
 */
export function setupTaxoDrawer({
  isTauriRuntime,
  getProjectDir,
  getManifestPath,
  getActiveFile,
  getActiveContent,
  getAssetBaseUrl,
  api,
  openCardEditor,
  onInsertAnker,
  onInsertInfobox,
  onInsertRegister,
  onJumpToHit,
  onCardsChanged,
  pickTaxoFiles,
  pickLegacyYamlFile,
  notify,
}) {
  const modeTaxoBtn = document.getElementById("nk-mode-taxo");
  const modeNotesBtn = document.getElementById("nk-mode-notes");
  const paneTaxo = document.getElementById("nk-pane-taxo");
  const paneNotes = document.getElementById("nk-pane-notes");

  const viewTreeBtn = document.getElementById("taxo-view-tree");
  const viewCatBtn = document.getElementById("taxo-view-cat");
  const viewChronoBtn = document.getElementById("taxo-view-chrono");
  const searchInp = document.getElementById("taxo-search");
  const listEl = document.getElementById("taxo-list");
  const previewEl = document.getElementById("taxo-preview");
  const coOccEl = document.getElementById("taxo-coocc");
  const profileBadge = document.getElementById("taxo-profile-badge");
  const btnNew = document.getElementById("taxo-btn-new");
  const btnImport = document.getElementById("taxo-btn-import");
  const btnYaml = document.getElementById("taxo-btn-yaml");
  const btnTimeline = document.getElementById("taxo-btn-timeline");
  const btnProfile = document.getElementById("taxo-sel-profile");

  let drawerMode = "taxo"; // "taxo" | "notes"
  let viewMode = "cat"; // "tree" | "cat" | "chrono"
  let profile = null;
  let cards = [];
  let activeCardId = null;
  const selectedIds = new Set();
  let lastRadar = { hits: [], co_occurrences: [] };
  let radarTimer = null;

  function setDrawerMode(next) {
    drawerMode = next === "notes" ? "notes" : "taxo";
    modeTaxoBtn?.classList.toggle("is-active", drawerMode === "taxo");
    modeNotesBtn?.classList.toggle("is-active", drawerMode === "notes");
    if (paneTaxo) paneTaxo.hidden = drawerMode !== "taxo";
    if (paneNotes) paneNotes.hidden = drawerMode !== "notes";
  }

  function setViewMode(next) {
    viewMode = next;
    viewTreeBtn?.classList.toggle("is-active", viewMode === "tree");
    viewCatBtn?.classList.toggle("is-active", viewMode === "cat");
    viewChronoBtn?.classList.toggle("is-active", viewMode === "chrono");
    renderList();
  }

  function matchesQuery(card, q) {
    if (!q) return true;
    const hay = [
      card.title,
      card.id,
      card.category,
      ...(card.synonyms || []),
      ...(card.tags || []),
    ]
      .join(" ")
      .toLowerCase();
    return hay.includes(q);
  }

  function buildPortraitUrl(rel) {
    if (!rel) return "";
    const base = (getAssetBaseUrl?.() || "").replace(/\/+$/, "");
    if (!base) return "";
    return `${base}/${rel.split("/").map(encodeURIComponent).join("/")}`;
  }

  function makeCardRow(card, depth = 0) {
    const li = document.createElement("li");
    li.className = "taxo-row";
    if (card.id === activeCardId) li.classList.add("is-active");
    if (depth > 0) li.style.paddingLeft = `${Math.min(4, depth) * 12}px`;

    const chk = document.createElement("input");
    chk.type = "checkbox";
    chk.className = "taxo-co-chk";
    chk.checked = selectedIds.has(card.id);
    chk.title = "Für „Gemeinsame Auftritte“ auswählen";
    chk.addEventListener("click", (e) => e.stopPropagation());
    chk.addEventListener("change", () => {
      if (chk.checked) selectedIds.add(card.id);
      else selectedIds.delete(card.id);
      runRadar();
    });

    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "taxo-item-btn";
    const t = document.createElement("span");
    t.className = "taxo-item-title";
    t.textContent = card.title;
    const m = document.createElement("span");
    m.className = "taxo-item-meta";
    const hitCount = lastRadar.hits.filter((h) => h.card_id === card.id).length;
    const parts = [card.category];
    if (card.date) parts.push(card.date);
    if (hitCount > 0) parts.push(`${hitCount}×`);
    m.textContent = parts.join(" · ");
    btn.append(t, m);
    btn.addEventListener("click", () => {
      activeCardId = card.id;
      renderList();
      renderPreview();
    });

    li.append(chk, btn);
    return li;
  }

  function renderList() {
    if (!listEl) return;
    listEl.innerHTML = "";
    const q = (searchInp?.value || "").trim().toLowerCase();
    const filtered = cards.filter((c) => matchesQuery(c, q));

    if (filtered.length === 0) {
      const li = document.createElement("li");
      li.className = "field-hint";
      li.textContent = cards.length === 0
        ? "Noch keine .taxo-Zettel im Projekt (taxo/)."
        : "Keine Treffer für diesen Filter.";
      listEl.append(li);
      return;
    }

    if (viewMode === "tree") {
      const byId = new Map(filtered.map((c) => [c.id.toLowerCase(), c]));
      const kids = new Map();
      const roots = [];
      for (const c of filtered) {
        const p = (c.parent || "").trim().toLowerCase();
        if (p && byId.has(p)) {
          if (!kids.has(p)) kids.set(p, []);
          kids.get(p).push(c);
        } else {
          roots.push(c);
        }
      }
      const seen = new Set();
      const walk = (node, depth) => {
        if (seen.has(node.id)) return;
        seen.add(node.id);
        listEl.append(makeCardRow(node, depth));
        for (const k of kids.get(node.id.toLowerCase()) || []) walk(k, depth + 1);
      };
      for (const r of roots) walk(r, 0);
      for (const c of filtered) walk(c, 0);
    } else if (viewMode === "chrono") {
      const sorted = [...filtered].sort((a, b) =>
        String(a.date || "9999").localeCompare(String(b.date || "9999")) ||
        a.title.localeCompare(b.title, "de"),
      );
      for (const c of sorted) listEl.append(makeCardRow(c, 0));
    } else {
      const groups = new Map();
      for (const c of filtered) {
        const cat = c.category || "notiz";
        if (!groups.has(cat)) groups.set(cat, []);
        groups.get(cat).push(c);
      }
      for (const [cat, items] of [...groups.entries()].sort((a, b) => a[0].localeCompare(b[0], "de"))) {
        const hdr = document.createElement("li");
        hdr.className = "taxo-group-header";
        hdr.textContent = `${cat} (${items.length})`;
        listEl.append(hdr);
        for (const c of items) listEl.append(makeCardRow(c, 0));
      }
    }
  }

  function renderPreview() {
    if (!previewEl) return;
    previewEl.innerHTML = "";
    const card = cards.find((c) => c.id === activeCardId);
    if (!card) {
      previewEl.hidden = true;
      return;
    }
    previewEl.hidden = false;

    const head = document.createElement("div");
    head.className = "taxo-prev-head";
    if (card.portrait_rel) {
      const img = document.createElement("img");
      img.className = "taxo-prev-portrait";
      img.src = buildPortraitUrl(card.portrait_rel);
      img.alt = card.title;
      head.append(img);
    }
    const info = document.createElement("div");
    info.className = "taxo-prev-info";
    const title = document.createElement("strong");
    title.textContent = card.title;
    const sub = document.createElement("div");
    sub.className = "field-hint";
    sub.textContent = [card.category, card.date].filter(Boolean).join(" · ");
    info.append(title, sub);
    if (card.synonyms?.length) {
      const syn = document.createElement("div");
      syn.className = "field-hint";
      syn.textContent = `~ ${card.synonyms.join(", ")}`;
      info.append(syn);
    }
    head.append(info);
    previewEl.append(head);

    if (card.summary) {
      const sum = document.createElement("p");
      sum.className = "taxo-prev-summary";
      sum.textContent = card.summary;
      previewEl.append(sum);
    }

    const actions = document.createElement("div");
    actions.className = "taxo-prev-actions";
    const mkAct = (label, fn) => {
      const b = document.createElement("button");
      b.type = "button";
      b.className = "sm-card-btn";
      b.textContent = label;
      b.addEventListener("click", fn);
      return b;
    };
    actions.append(
      mkAct("Bearbeiten", () => openCardEditor?.({ card, profile, cards, isNewCard: false })),
      mkAct("+ Anker", () => onInsertAnker?.(card)),
      mkAct("+ Infobox", () => onInsertInfobox?.(card)),
      mkAct("+ Register", () => onInsertRegister?.(card)),
    );
    previewEl.append(actions);

    const cardHits = lastRadar.hits.filter((h) => h.card_id === card.id);
    if (cardHits.length > 0) {
      const hWrap = document.createElement("div");
      hWrap.className = "taxo-hits-list";
      const lbl = document.createElement("div");
      lbl.className = "section-label";
      lbl.textContent = `Kapitel-Radar (${cardHits.length})`;
      hWrap.append(lbl);
      for (const h of cardHits.slice(0, 12)) {
        const hb = document.createElement("button");
        hb.type = "button";
        hb.className = "taxo-hit-btn";
        hb.textContent = `Z.${h.line} · ${h.section || h.chapter_title || h.file} (${h.matched_term})`;
        hb.title = h.snippet;
        hb.addEventListener("click", () => onJumpToHit?.(h));
        hWrap.append(hb);
      }
      previewEl.append(hWrap);
    }
  }

  function renderCoOccurrences() {
    if (!coOccEl) return;
    coOccEl.innerHTML = "";
    if (selectedIds.size < 2) {
      coOccEl.hidden = true;
      return;
    }
    coOccEl.hidden = false;
    const hdr = document.createElement("div");
    hdr.className = "section-label";
    hdr.textContent = `Gemeinsame Auftritte (${selectedIds.size} gewählt)`;
    coOccEl.append(hdr);

    const groups = lastRadar.co_occurrences || [];
    if (groups.length === 0) {
      const empty = document.createElement("div");
      empty.className = "field-hint";
      empty.textContent = "Kein gemeinsamer Abschnitt gefunden.";
      coOccEl.append(empty);
      return;
    }
    for (const g of groups) {
      const b = document.createElement("button");
      b.type = "button";
      b.className = "taxo-hit-btn";
      b.textContent = `${g.chapter_title || g.file} › ${g.section} (${g.hits.length} Treffer)`;
      b.addEventListener("click", () => {
        if (g.hits[0]) onJumpToHit?.(g.hits[0]);
      });
      coOccEl.append(b);
    }
  }

  async function runRadar() {
    if (!isTauriRuntime() || !getProjectDir?.() || cards.length === 0) {
      lastRadar = { hits: [], co_occurrences: [] };
      renderList();
      renderPreview();
      renderCoOccurrences();
      return;
    }
    try {
      lastRadar = await api.taxoScanRadar({
        projectDir: getProjectDir(),
        manifestPath: getManifestPath?.() || null,
        activeFile: getActiveFile?.() || null,
        activeContent: getActiveContent?.() ?? null,
        selectedCardIds: [...selectedIds],
      });
      renderList();
      renderPreview();
      renderCoOccurrences();
    } catch {
      // Radar non-fatal
    }
  }

  function scheduleRadar() {
    if (radarTimer) clearTimeout(radarTimer);
    radarTimer = setTimeout(runRadar, 350);
  }

  async function refresh() {
    const projectDir = getProjectDir?.();
    if (!isTauriRuntime() || !projectDir) {
      profile = null;
      cards = [];
      activeCardId = null;
      selectedIds.clear();
      if (profileBadge) profileBadge.textContent = "Kein Projekt";
      renderList();
      renderPreview();
      renderCoOccurrences();
      return;
    }
    try {
      const res = await api.taxoList(projectDir);
      profile = res.profile;
      cards = res.cards || [];
      if (profileBadge) {
        profileBadge.textContent = `${profile.name} (${profile.engine})`;
      }
      if (activeCardId && !cards.some((c) => c.id === activeCardId)) {
        activeCardId = cards[0]?.id || null;
      }
      renderList();
      renderPreview();
      onCardsChanged?.(cards);
      await runRadar();
    } catch (err) {
      notify?.(`Notizkasten nicht geladen: ${err}`, true);
    }
  }

  modeTaxoBtn?.addEventListener("click", () => setDrawerMode("taxo"));
  modeNotesBtn?.addEventListener("click", () => setDrawerMode("notes"));
  viewTreeBtn?.addEventListener("click", () => setViewMode("tree"));
  viewCatBtn?.addEventListener("click", () => setViewMode("cat"));
  viewChronoBtn?.addEventListener("click", () => setViewMode("chrono"));
  searchInp?.addEventListener("input", renderList);

  btnTimeline?.addEventListener("click", () => {
    window.dispatchEvent(
      new CustomEvent("sm:open-zeitstrahl-workshop", { detail: { fromTaxo: true } }),
    );
  });

  btnNew?.addEventListener("click", () => {
    if (!getProjectDir?.()) {
      notify?.("Bitte zuerst ein Projekt öffnen oder speichern.", true);
      return;
    }
    openCardEditor?.({
      card: { category: profile?.categories?.[0] || "figur" },
      profile,
      cards,
      isNewCard: true,
    });
  });

  btnImport?.addEventListener("click", async () => {
    const projectDir = getProjectDir?.();
    if (!projectDir || !isTauriRuntime()) return;
    const files = await pickTaxoFiles?.();
    if (!files?.length) return;
    try {
      const imported = await api.taxoImportExternal(projectDir, files);
      notify?.(`${imported.length} Zettel inkl. Medien importiert.`);
      await refresh();
    } catch (err) {
      notify?.(`Taxo-Import fehlgeschlagen: ${err}`, true);
    }
  });

  btnYaml?.addEventListener("click", async () => {
    const projectDir = getProjectDir?.();
    if (!projectDir || !isTauriRuntime()) return;
    const yamlPath = await pickLegacyYamlFile?.();
    if (!yamlPath) return;
    try {
      const created = await api.taxoMigrateYaml(projectDir, yamlPath);
      notify?.(`${created.length} Einträge aus Alt-YAML übernommen.`);
      await refresh();
    } catch (err) {
      notify?.(`YAML-Migration fehlgeschlagen: ${err}`, true);
    }
  });

  btnProfile?.addEventListener("change", async () => {
    const preset = btnProfile.value;
    btnProfile.value = "";
    const projectDir = getProjectDir?.();
    if (!preset || !projectDir || !isTauriRuntime()) return;
    try {
      await api.taxoInitProfile(projectDir, preset);
      notify?.(`Profil „${preset}“ in taxo/.profile.toml geschrieben.`);
      await refresh();
    } catch (err) {
      notify?.(`Profil konnte nicht gesetzt werden: ${err}`, true);
    }
  });

  return {
    refresh,
    scheduleRadar,
    setDrawerMode,
    getCards: () => cards,
    getProfile: () => profile,
    getTitleById: (id) => {
      const needle = String(id || "").trim().toLowerCase();
      return cards.find((c) => c.id.toLowerCase() === needle)?.title || "";
    },
  };
}
