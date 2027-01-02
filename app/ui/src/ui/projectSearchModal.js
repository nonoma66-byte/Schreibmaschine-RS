import {
  isTauriRuntime,
  loadSearchStore,
  pushSearchHistory,
  replaceInProject,
  searchProject,
} from "../api/tauri.js";

/**
 * Projektweites Suchen & Ersetzen (`Strg+Umschalt+H`) mit automatischem Sicherheits-Snapshot.
 */
export function setupProjectSearchModal({ getManifestPath, onJumpToMatch, onReplaced, promptModal, notify } = {}) {
  const backdrop = document.getElementById("project-search-modal-backdrop");
  const queryInput = document.getElementById("proj-search-query");
  const replaceInput = document.getElementById("proj-search-replace");
  const caseCb = document.getElementById("proj-search-case");
  const regexCb = document.getElementById("proj-search-regex");
  const notesCb = document.getElementById("proj-search-notes");
  const runBtn = document.getElementById("proj-search-btn-run");
  const replaceBtn = document.getElementById("proj-search-btn-replace");
  const resultsEl = document.getElementById("proj-search-results");
  const statusEl = document.getElementById("proj-search-status");
  const closeBtn = document.getElementById("proj-search-btn-close");

  function getOpts() {
    return {
      query: queryInput?.value || "",
      case_sensitive: Boolean(caseCb?.checked),
      use_regex: Boolean(regexCb?.checked),
      include_notes: Boolean(notesCb?.checked),
    };
  }

  function renderResults(groups) {
    if (!resultsEl) return;
    resultsEl.innerHTML = "";
    const total = groups.reduce((acc, g) => acc + (g.matches?.length || 0), 0);
    if (statusEl) {
      statusEl.textContent = `${total} Treffer in ${groups.length} Datei(en)`;
    }
    if (groups.length === 0) {
      const empty = document.createElement("div");
      empty.className = "field-hint";
      empty.textContent = "Keine Treffer gefunden.";
      resultsEl.appendChild(empty);
      return;
    }

    for (const group of groups) {
      const section = document.createElement("div");
      section.className = "psearch-group";

      const head = document.createElement("div");
      head.className = "psearch-group-head";
      head.textContent = `${group.title} (${group.file}) — ${group.matches.length}`;
      section.appendChild(head);

      for (const m of group.matches) {
        const btn = document.createElement("button");
        btn.type = "button";
        btn.className = "psearch-hit";
        const lineNo = document.createElement("span");
        lineNo.className = "psearch-lineno";
        lineNo.textContent = `Z.${m.line_number}`;
        const snippet = document.createElement("span");
        snippet.className = "psearch-snippet";
        snippet.textContent = m.line_text;
        btn.append(lineNo, snippet);
        btn.addEventListener("click", () => {
          close();
          onJumpToMatch?.(m);
        });
        section.appendChild(btn);
      }

      resultsEl.appendChild(section);
    }
  }

  async function runSearch() {
    const manifestPath = getManifestPath?.();
    const opts = getOpts();
    if (!opts.query) {
      if (statusEl) statusEl.textContent = "Bitte Suchbegriff eingeben.";
      return;
    }
    if (!manifestPath || !isTauriRuntime()) {
      notify?.("Projektweite Suche erfordert ein geöffnetes Projekt.", true);
      return;
    }
    try {
      pushSearchHistory(opts.query).catch(() => {});
      const groups = (await searchProject(manifestPath, opts)) || [];
      renderResults(groups);
    } catch (err) {
      notify?.(`Suche fehlgeschlagen: ${err}`, true);
    }
  }

  async function runReplaceAll() {
    const manifestPath = getManifestPath?.();
    const opts = getOpts();
    if (!manifestPath || !opts.query || !isTauriRuntime()) return;
    const replacement = replaceInput?.value ?? "";
    const ok = await promptModal?.confirmAction({
      title: "Projektweit ersetzen",
      message: `Alle Vorkommen von „${opts.query}“ durch „${replacement}“ ersetzen? Vorher wird automatisch ein Sicherheits-Snapshot angelegt.`,
      confirmLabel: "Alle ersetzen",
      danger: true,
    });
    if (!ok) return;
    try {
      const res = await replaceInProject(manifestPath, opts, replacement);
      notify?.(
        res.replacements > 0
          ? `${res.replacements} Treffer in ${res.files_changed} Datei(en) ersetzt (Snapshot: ${res.snapshot_id}).`
          : "Keine Treffer zum Ersetzen.",
      );
      await onReplaced?.(res);
      await runSearch();
    } catch (err) {
      notify?.(`Ersetzen fehlgeschlagen: ${err}`, true);
    }
  }

  function open(prefill = null) {
    if (!getManifestPath?.()) {
      notify?.("Projektweite Suche erfordert ein geöffnetes Projekt (mit projekt.toml).", true);
      return;
    }
    if (!backdrop) return;
    backdrop.hidden = false;
    if (prefill && typeof prefill === "object") {
      if (queryInput && prefill.query !== undefined) queryInput.value = String(prefill.query);
      if (replaceInput && prefill.replacement !== undefined) replaceInput.value = String(prefill.replacement);
    }
    if (isTauriRuntime()) {
      loadSearchStore()
        .then((store) => {
          const dl = document.getElementById("find-history-datalist");
          if (dl && store?.history) {
            dl.innerHTML = "";
            for (const h of store.history) {
              const opt = document.createElement("option");
              opt.value = h;
              dl.append(opt);
            }
          }
        })
        .catch(() => {});
    }
    if (prefill && typeof prefill === "object" && prefill.query) {
      runSearch();
    }
    requestAnimationFrame(() => queryInput?.focus());
  }

  function close() {
    if (backdrop) backdrop.hidden = true;
  }

  runBtn?.addEventListener("click", runSearch);
  replaceBtn?.addEventListener("click", runReplaceAll);
  closeBtn?.addEventListener("click", close);
  queryInput?.addEventListener("keydown", (e) => {
    if (e.key === "Enter") {
      e.preventDefault();
      runSearch();
    }
  });
  backdrop?.addEventListener("mousedown", (e) => {
    if (e.target === backdrop) close();
  });
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && backdrop && !backdrop.hidden) {
      e.preventDefault();
      close();
    }
  });

  return { open, close };
}
