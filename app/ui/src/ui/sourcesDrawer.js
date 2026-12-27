/**
 * Linker Drawer: Quellen-Werkstatt (`literatur.bib`, Spec 015).
 * - Filter: Alle | Im Text zitiert | Ungenutzt | Unvollständig
 * - Hygiene-Warnleiste (`bib_hygiene`)
 * - CSL-Stil-Auswahl (gespeichert in `projekt.toml`)
 * - Vorschaukarte mit Live-CSL-Ausgabe via `hayagriva`, Direkt-Zitieren & Verwendungs-Radar
 */
export function setupSourcesDrawer({
  isTauriRuntime,
  getProjectDir,
  getBibFile,
  getManifestPath,
  getCslStyle,
  getProjectLang,
  getActiveFile,
  getActiveContent,
  api,
  openEditor,
  openAssistant,
  onSaveCslStyle,
  onInsertAtCite,
  onInsertFullCite,
  onJumpToHit,
  onEntriesChanged,
  notify,
}) {
  const drawerEl = document.getElementById("drawer-sources");
  const btnMax = document.getElementById("sources-btn-max");
  const btnNew = document.getElementById("sources-btn-new");
  const btnFetch = document.getElementById("sources-btn-fetch");
  const btnAssistant = document.getElementById("sources-btn-assistant");
  const cslSelect = document.getElementById("sources-csl-select");
  const searchInp = document.getElementById("sources-search");
  const filterBtns = Array.from(document.querySelectorAll("[data-sources-filter]"));
  const hygieneEl = document.getElementById("sources-hygiene");
  const listEl = document.getElementById("sources-list");
  const previewEl = document.getElementById("sources-preview");

  let entries = [];
  let cslStyles = ["stadtarchiv.csl", "stadtarchiv_lang.csl"];
  let radar = {
    hits: [],
    hygiene: { findings: [], cited_keys: [], unused_keys: [], incomplete_keys: [], dead_keys: [] },
  };
  let activeKey = null;
  let activeFilter = "all";
  let radarTimer = null;
  let previewCache = new Map();

  function fieldOf(entry, ...names) {
    if (!entry?.fields) return "";
    for (const name of names) {
      const target = name.toLowerCase().replace(/_/g, "-");
      const f = entry.fields.find(([k]) => k.toLowerCase().replace(/_/g, "-") === target);
      if (f && String(f[1] || "").trim()) return String(f[1]).trim();
    }
    return "";
  }

  function clearPreviewCache() {
    previewCache.clear();
  }

  function setFilter(next) {
    activeFilter = next;
    for (const btn of filterBtns) {
      btn.classList.toggle("is-active", btn.dataset.sourcesFilter === activeFilter);
    }
    renderList();
  }

  function renderCslOptions() {
    if (!cslSelect) return;
    const current = getCslStyle?.() || "stadtarchiv.csl";
    cslSelect.innerHTML = "";
    const all = [...cslStyles];
    if (current && !all.some((s) => s.toLowerCase() === current.toLowerCase())) {
      all.unshift(current);
    }
    for (const style of all) {
      const opt = document.createElement("option");
      opt.value = style;
      opt.textContent = style;
      if (style.toLowerCase() === current.toLowerCase()) opt.selected = true;
      cslSelect.append(opt);
    }
  }

  function renderHygiene() {
    if (!hygieneEl) return;
    const h = radar.hygiene || {};
    const dead = h.findings?.filter((f) => f.kind === "dead_citation") || [];
    const dups = h.findings?.filter((f) =>
      f.kind === "duplicate_key" || f.kind === "duplicate_doi" || f.kind === "duplicate_isbn",
    ) || [];
    const inc = h.incomplete_keys || [];

    if (dead.length === 0 && dups.length === 0 && inc.length === 0) {
      hygieneEl.hidden = true;
      hygieneEl.innerHTML = "";
      return;
    }
    hygieneEl.hidden = false;
    hygieneEl.innerHTML = "";
    const parts = [];
    if (dead.length > 0) parts.push(`${dead.length} tote @-Verweise`);
    if (dups.length > 0) parts.push(`${dups.length} Dubletten`);
    if (inc.length > 0) parts.push(`${inc.length} unvollständig`);

    const summary = document.createElement("div");
    summary.className = "sources-hygiene-summary";
    summary.textContent = `Prüfung: ${parts.join(" · ")}`;
    hygieneEl.append(summary);

    if (dead.length > 0) {
      const firstDead = dead[0];
      const jump = document.createElement("button");
      jump.type = "button";
      jump.className = "sm-card-btn";
      jump.textContent = `@${firstDead.key} zeigen`;
      jump.title = firstDead.message;
      jump.addEventListener("click", () => {
        onJumpToHit?.({
          file: firstDead.file,
          char_start: firstDead.char_start || 0,
          char_end: firstDead.char_end || 0,
        });
      });
      hygieneEl.append(jump);
    }
  }

  function filteredEntries() {
    const q = (searchInp?.value || "").trim().toLowerCase();
    const citedSet = new Set((radar.hygiene?.cited_keys || []).map((k) => k.toLowerCase()));
    const unusedSet = new Set((radar.hygiene?.unused_keys || []).map((k) => k.toLowerCase()));
    const incSet = new Set((radar.hygiene?.incomplete_keys || []).map((k) => k.toLowerCase()));

    return entries.filter((entry) => {
      const kLow = entry.key.toLowerCase();
      if (activeFilter === "cited" && !citedSet.has(kLow)) return false;
      if (activeFilter === "unused" && !unusedSet.has(kLow)) return false;
      if (activeFilter === "incomplete" && !incSet.has(kLow)) return false;
      if (!q) return true;
      const hay = [
        entry.key,
        entry.entry_type,
        fieldOf(entry, "author", "editor"),
        fieldOf(entry, "title"),
        fieldOf(entry, "shorttitle"),
        fieldOf(entry, "year", "date"),
        fieldOf(entry, "archive"),
        fieldOf(entry, "call-number"),
      ]
        .join(" ")
        .toLowerCase();
      return hay.includes(q);
    });
  }

  function renderList() {
    if (!listEl) return;
    listEl.innerHTML = "";
    const items = filteredEntries();
    if (items.length === 0) {
      const li = document.createElement("li");
      li.className = "field-hint";
      li.textContent = entries.length === 0
        ? "Noch keine Quellen in literatur.bib."
        : "Keine Treffer für diesen Filter.";
      listEl.append(li);
      return;
    }

    const incSet = new Set((radar.hygiene?.incomplete_keys || []).map((k) => k.toLowerCase()));
    for (const entry of items) {
      const li = document.createElement("li");
      li.className = "taxo-row sources-row";
      if (entry.key === activeKey) li.classList.add("is-active");

      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "taxo-item-btn";
      const t = document.createElement("span");
      t.className = "taxo-item-title";
      const title = fieldOf(entry, "shorttitle", "title") || entry.key;
      t.textContent = incSet.has(entry.key.toLowerCase()) ? `⚠ ${title}` : title;

      const m = document.createElement("span");
      m.className = "taxo-item-meta";
      const hitCount = radar.hits.filter((h) => h.key.toLowerCase() === entry.key.toLowerCase()).length;
      const parts = [`@${entry.key}`, entry.entry_type];
      const yr = fieldOf(entry, "year", "date");
      if (yr) parts.push(yr);
      if (hitCount > 0) parts.push(`${hitCount}×`);
      m.textContent = parts.join(" · ");

      btn.append(t, m);
      btn.addEventListener("click", () => {
        activeKey = entry.key;
        renderList();
        renderPreview();
      });
      li.append(btn);
      listEl.append(li);
    }
  }

  function renderPreview() {
    if (!previewEl) return;
    previewEl.innerHTML = "";
    const entry = entries.find((e) => e.key === activeKey);
    if (!entry) {
      previewEl.hidden = true;
      return;
    }
    previewEl.hidden = false;

    const head = document.createElement("div");
    head.className = "taxo-prev-info";
    const strong = document.createElement("strong");
    strong.textContent = fieldOf(entry, "title") || entry.key;
    const sub = document.createElement("div");
    sub.className = "field-hint";
    sub.textContent = [
      `@${entry.key}`,
      entry.entry_type,
      fieldOf(entry, "author", "editor"),
      fieldOf(entry, "year", "date"),
    ]
      .filter(Boolean)
      .join(" · ");
    head.append(strong, sub);
    previewEl.append(head);

    const cslBox = document.createElement("div");
    cslBox.className = "sources-csl-box";
    cslBox.textContent = "CSL-Vorschau wird berechnet…";
    previewEl.append(cslBox);
    getEntryPreview(entry).then((res) => {
      if (!res || res.error) {
        cslBox.textContent = res?.error || "Keine Vorschau verfügbar.";
      } else if (res.bib_entry_html) {
        cslBox.innerHTML = res.bib_entry_html;
      } else {
        cslBox.textContent = res.bib_entry_text || "—";
      }
    });

    const actions = document.createElement("div");
    actions.className = "taxo-prev-actions";
    const mk = (label, fn) => {
      const b = document.createElement("button");
      b.type = "button";
      b.className = "sm-card-btn";
      b.textContent = label;
      b.addEventListener("click", fn);
      return b;
    };
    actions.append(
      mk("Bearbeiten", () => openEditor?.({ entry, isNew: false, existingKeys: entries.map((e) => e.key) })),
      mk(`@${entry.key}`, () => onInsertAtCite?.(entry)),
      mk("#cite S. …", () => onInsertFullCite?.(entry)),
    );
    previewEl.append(actions);

    const hits = radar.hits.filter((h) => h.key.toLowerCase() === entry.key.toLowerCase());
    if (hits.length > 0) {
      const hWrap = document.createElement("div");
      hWrap.className = "taxo-hits-list";
      const lbl = document.createElement("div");
      lbl.className = "section-label";
      lbl.textContent = `Verwendungs-Radar (${hits.length})`;
      hWrap.append(lbl);
      for (const hit of hits.slice(0, 12)) {
        const hb = document.createElement("button");
        hb.type = "button";
        hb.className = "taxo-hit-btn";
        hb.textContent = `${hit.chapter_title || "Kapitel"} · Z. ${hit.line} (${hit.syntax})`;
        hb.title = hit.snippet || "";
        hb.addEventListener("click", () => onJumpToHit?.(hit));
        hWrap.append(hb);
      }
      previewEl.append(hWrap);
    }
  }

  async function getEntryPreview(entry) {
    const csl = getCslStyle?.() || "stadtarchiv.csl";
    const cacheKey = `${csl}|${entry.key}|${entry.raw_block || JSON.stringify(entry.fields)}`;
    if (previewCache.has(cacheKey)) return previewCache.get(cacheKey);
    if (!isTauriRuntime()) return null;
    try {
      const res = await api.bibPreviewCsl({
        projectDir: getProjectDir?.() || null,
        cslName: csl,
        lang: getProjectLang?.() || "de",
        rawBlock: entry.raw_block || null,
        entry,
      });
      previewCache.set(cacheKey, res);
      return res;
    } catch (err) {
      return { error: String(err) };
    }
  }

  async function runRadar() {
    if (!isTauriRuntime()) return;
    const dir = getProjectDir?.();
    if (!dir) return;
    try {
      radar = await api.bibScanRadar({
        projectDir: dir,
        bibFile: getBibFile?.() || null,
        manifestPath: getManifestPath?.() || null,
        activeFile: getActiveFile?.() || null,
        activeContent: getActiveContent?.() || "",
      });
      renderHygiene();
      renderList();
      renderPreview();
    } catch {
      // Radar bleibt still bei fehlender Datei
    }
  }

  function scheduleRadar() {
    clearTimeout(radarTimer);
    radarTimer = setTimeout(() => runRadar(), 450);
  }

  async function refresh() {
    if (!isTauriRuntime()) return;
    const dir = getProjectDir?.();
    try {
      cslStyles = await api.listCslStyles(dir || null);
      renderCslOptions();
    } catch {
      renderCslOptions();
    }
    if (!dir) {
      entries = [];
      radar = { hits: [], hygiene: { findings: [], cited_keys: [], unused_keys: [], incomplete_keys: [], dead_keys: [] } };
      onEntriesChanged?.(entries);
      renderHygiene();
      renderList();
      renderPreview();
      return;
    }
    try {
      entries = await api.bibList(dir, getBibFile?.() || null);
      clearPreviewCache();
      onEntriesChanged?.(entries);
      renderList();
      renderPreview();
      await runRadar();
    } catch (err) {
      notify?.(`Quellen konnten nicht geladen werden: ${err}`, true);
    }
  }

  btnMax?.addEventListener("click", (e) => {
    e.stopPropagation();
    const maxed = drawerEl?.classList.toggle("is-maximized");
    btnMax.title = maxed ? "Normale Breite" : "Maximieren";
  });

  btnNew?.addEventListener("click", () => {
    if (!getProjectDir?.()) {
      notify?.("Bitte zuerst ein Projekt öffnen oder anlegen.", true);
      return;
    }
    openEditor?.({ entry: null, isNew: true, existingKeys: entries.map((e) => e.key) });
  });

  btnFetch?.addEventListener("click", () => {
    if (!getProjectDir?.()) {
      notify?.("Bitte zuerst ein Projekt öffnen oder anlegen.", true);
      return;
    }
    openEditor?.({ entry: null, isNew: true, focusFetch: true, existingKeys: entries.map((e) => e.key) });
  });

  btnAssistant?.addEventListener("click", () => {
    if (!getProjectDir?.()) {
      notify?.("Bitte zuerst ein Projekt öffnen oder anlegen.", true);
      return;
    }
    openAssistant?.({ existingEntries: entries });
  });

  cslSelect?.addEventListener("change", async () => {
    const next = cslSelect.value;
    clearPreviewCache();
    await onSaveCslStyle?.(next);
    renderPreview();
  });

  searchInp?.addEventListener("input", () => renderList());
  for (const btn of filterBtns) {
    btn.addEventListener("click", () => setFilter(btn.dataset.sourcesFilter));
  }

  return {
    refresh,
    scheduleRadar,
    getEntries: () => entries,
    getEntryPreview,
    selectKey: (key) => {
      activeKey = key;
      renderList();
      renderPreview();
    },
  };
}
