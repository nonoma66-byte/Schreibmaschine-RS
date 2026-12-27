/**
 * Interaktiver 3-Schritt-Assistent: Fließtext-Literaturverzeichnis & Fußnoten → BibTeX (Spec 015).
 * 1. Markierung oder automatisch erkannten `== Literatur`-Abschnitt einlesen
 * 2. Heuristisch zerlegte Einträge prüfen & in `literatur.bib` übernehmen (inkl. Dubletten-Check)
 * 3. Rückwärts-Abgleich `#footnote[...]` → `#cite(<key>, supplement: [S. …])` (1 Undo-Schritt)
 */
export function setupBibAssistantModal({
  api,
  getProjectDir,
  getBibFile,
  getEditorView,
  onSaveEntry,
  onEntriesUpdated,
  notify,
}) {
  const backdrop = document.getElementById("bib-assistant-backdrop");
  const btnClose = document.getElementById("bib-ass-btn-close");
  const btnCancel = document.getElementById("bib-ass-btn-cancel");
  const stepTabs = Array.from(document.querySelectorAll("[data-bib-ass-step]"));
  const panes = [
    document.getElementById("bib-ass-pane-1"),
    document.getElementById("bib-ass-pane-2"),
    document.getElementById("bib-ass-pane-3"),
  ];
  const rawInput = document.getElementById("bib-ass-raw");
  const btnDetect = document.getElementById("bib-ass-btn-detect");
  const btnParse = document.getElementById("bib-ass-btn-parse");
  const candList = document.getElementById("bib-ass-candidates");
  const btnImport = document.getElementById("bib-ass-btn-import");
  const btnScanFn = document.getElementById("bib-ass-btn-scan-fn");
  const fnList = document.getElementById("bib-ass-fn-list");
  const btnApplyFn = document.getElementById("bib-ass-btn-apply-fn");
  const btnRemoveManual = document.getElementById("bib-ass-btn-remove-manual");

  let step = 1;
  let detectedSection = null;
  let candidates = [];
  let fnMatches = [];

  function setStep(next) {
    step = next;
    for (const tab of stepTabs) {
      tab.classList.toggle("is-active", Number(tab.dataset.bibAssStep) === step);
    }
    panes.forEach((p, idx) => {
      if (p) p.hidden = idx + 1 !== step;
    });
  }

  function candField(c, key) {
    const f = (c.fields || []).find(([k]) => k.toLowerCase() === key.toLowerCase());
    return f ? f[1] : "";
  }

  function setCandField(c, key, val) {
    const f = (c.fields || []).find(([k]) => k.toLowerCase() === key.toLowerCase());
    if (f) f[1] = val;
    else c.fields.push([key, val]);
  }

  function renderCandidates() {
    if (!candList) return;
    candList.innerHTML = "";
    if (candidates.length === 0) {
      const p = document.createElement("p");
      p.className = "field-hint";
      p.textContent = "Keine Literatur-Einträge erkannt.";
      candList.append(p);
      return;
    }

    candidates.forEach((c) => {
      const row = document.createElement("div");
      row.className = "bib-ass-row";
      if (c.duplicate_of) row.classList.add("is-dup");

      const top = document.createElement("div");
      top.className = "bib-ass-row-head";
      const chk = document.createElement("input");
      chk.type = "checkbox";
      chk.checked = c._selected;
      chk.addEventListener("change", () => {
        c._selected = chk.checked;
      });
      const keyInp = document.createElement("input");
      keyInp.type = "text";
      keyInp.className = "field-control";
      keyInp.style.maxWidth = "170px";
      keyInp.value = c.suggested_key;
      keyInp.addEventListener("input", () => {
        c.suggested_key = keyInp.value;
      });
      const badge = document.createElement("span");
      badge.className = "field-hint";
      badge.textContent = c.duplicate_of
        ? `⚠ Dublette zu @${c.duplicate_of} (${c.duplicate_reason})`
        : `${c.entry_type} · Vertrauen: ${c.confidence}`;
      top.append(chk, keyInp, badge);

      const grid = document.createElement("div");
      grid.className = "bib-ass-grid";
      for (const [fk, ph] of [["author", "Autor"], ["year", "Jahr"], ["title", "Titel"], ["address", "Ort"]]) {
        const inp = document.createElement("input");
        inp.type = "text";
        inp.className = "field-control";
        inp.placeholder = ph;
        inp.value = candField(c, fk);
        inp.addEventListener("input", () => setCandField(c, fk, inp.value));
        grid.append(inp);
      }

      row.append(top, grid);
      candList.append(row);
    });
  }

  function renderFnMatches() {
    if (!fnList) return;
    fnList.innerHTML = "";
    if (fnMatches.length === 0) {
      const p = document.createElement("p");
      p.className = "field-hint";
      p.textContent = "Keine offenen Text-Fußnoten mit eindeutiger Zuordnung gefunden.";
      fnList.append(p);
      return;
    }

    fnMatches.forEach((m) => {
      const card = document.createElement("div");
      card.className = "bib-ass-fn-card";
      if (m._action === "replace") card.classList.add("is-replace");
      if (m._action === "skip") card.classList.add("is-skip");

      const head = document.createElement("div");
      head.className = "bib-ass-row-head";
      const strong = document.createElement("strong");
      strong.textContent = `Anm. ${m.footnote_index} · Z. ${m.line}`;
      const reason = document.createElement("span");
      reason.className = "field-hint";
      reason.textContent = m.reason;
      head.append(strong, reason);

      const orig = document.createElement("div");
      orig.className = "bib-ass-diff-old";
      orig.textContent = m.original_text;
      const next = document.createElement("div");
      next.className = "bib-ass-diff-new";
      next.textContent = m.replacement_text;

      const btns = document.createElement("div");
      btns.style.display = "flex";
      btns.style.gap = "6px";
      btns.style.marginTop = "6px";
      const bRep = document.createElement("button");
      bRep.type = "button";
      bRep.className = m._action === "replace" ? "btn btn-primary sm-btn" : "sm-card-btn";
      bRep.textContent = "Ersetzen";
      bRep.addEventListener("click", () => {
        m._action = "replace";
        renderFnMatches();
      });
      const bSkip = document.createElement("button");
      bSkip.type = "button";
      bSkip.className = m._action === "skip" ? "btn sm-btn" : "sm-card-btn";
      bSkip.textContent = "Überspringen";
      bSkip.addEventListener("click", () => {
        m._action = "skip";
        renderFnMatches();
      });
      btns.append(bRep, bSkip);

      card.append(head, orig, next, btns);
      fnList.append(card);
    });
  }

  async function scanFootnotes() {
    const view = getEditorView?.();
    const dir = getProjectDir?.();
    if (!view || !dir) return;
    const found = await api.bibScanFootnoteMatches(dir, view.state.doc.toString(), getBibFile?.() || null);
    fnMatches = (found || []).map((m) => ({ ...m, _action: "pending" }));
    renderFnMatches();
  }

  async function open() {
    if (backdrop) backdrop.hidden = false;
    setStep(1);
    detectedSection = null;
    if (btnRemoveManual) btnRemoveManual.hidden = true;

    const view = getEditorView?.();
    if (view && rawInput) {
      const sel = view.state.selection.main;
      if (!sel.empty) {
        rawInput.value = view.state.sliceDoc(sel.from, sel.to);
      } else {
        const sec = await api.bibDetectManualSection(view.state.doc.toString());
        if (sec) {
          detectedSection = sec;
          rawInput.value = sec.text;
          if (btnRemoveManual) btnRemoveManual.hidden = false;
        }
      }
    }
  }

  function close() {
    if (backdrop) backdrop.hidden = true;
  }

  stepTabs.forEach((tab) => {
    tab.addEventListener("click", () => setStep(Number(tab.dataset.bibAssStep)));
  });

  btnDetect?.addEventListener("click", async () => {
    const view = getEditorView?.();
    if (!view || !rawInput) return;
    const sec = await api.bibDetectManualSection(view.state.doc.toString());
    if (!sec) {
      notify?.("Kein Abschnitt '== Literatur' / '== Quellen' gefunden.", true);
      return;
    }
    detectedSection = sec;
    rawInput.value = sec.text;
    if (btnRemoveManual) btnRemoveManual.hidden = false;
    notify?.(`Abschnitt erkannt: ${sec.heading}`);
  });

  btnParse?.addEventListener("click", async () => {
    const dir = getProjectDir?.();
    const text = (rawInput?.value || "").trim();
    if (!dir || !text) {
      notify?.("Bitte zuerst eine Literaturliste eingeben oder erkennen.", true);
      return;
    }
    const parsed = await api.bibParseManualList(dir, text, getBibFile?.() || null);
    candidates = (parsed || []).map((c) => ({ ...c, _selected: !c.duplicate_of }));
    renderCandidates();
    setStep(2);
  });

  btnImport?.addEventListener("click", async () => {
    const selected = candidates.filter((c) => c._selected && c.suggested_key.trim());
    if (selected.length === 0) {
      notify?.("Keine Einträge ausgewählt.", true);
      return;
    }
    for (const c of selected) {
      await onSaveEntry?.(null, {
        key: c.suggested_key.trim(),
        entry_type: c.entry_type,
        fields: c.fields.filter(([k, v]) => k.trim() && String(v || "").trim()),
        raw_block: "",
        line: 0,
      });
    }
    await onEntriesUpdated?.();
    notify?.(`${selected.length} Quellen in literatur.bib übernommen.`);
    await scanFootnotes();
    setStep(3);
  });

  btnScanFn?.addEventListener("click", () => scanFootnotes());

  btnApplyFn?.addEventListener("click", () => {
    const view = getEditorView?.();
    if (!view) return;
    const approved = fnMatches.filter((m) => m._action === "replace");
    if (approved.length === 0) {
      notify?.("Bitte zuerst mindestens einen Treffer mit 'Ersetzen' bestätigen.", true);
      return;
    }
    // Alle bestätigten Fußnoten-Ersetzungen in EINER Transaktion (= 1× Strg+Z)
    const changes = [...approved]
      .sort((a, b) => b.from_utf16 - a.from_utf16)
      .map((m) => ({ from: m.from_utf16, to: m.to_utf16, insert: m.replacement_text }));
    view.dispatch({ changes });
    notify?.(`${approved.length} Fußnoten in @cite umgewandelt (1 Undo-Schritt).`);
    fnMatches = fnMatches.filter((m) => m._action !== "replace");
    renderFnMatches();
  });

  btnRemoveManual?.addEventListener("click", () => {
    const view = getEditorView?.();
    if (!view || !detectedSection) return;
    view.dispatch({
      changes: { from: detectedSection.from_utf16, to: detectedSection.to_utf16, insert: "" },
    });
    detectedSection = null;
    btnRemoveManual.hidden = true;
    notify?.("Alte manuelle Literaturliste entfernt (mit Strg+Z wiederherstellbar).");
  });

  btnClose?.addEventListener("click", close);
  btnCancel?.addEventListener("click", close);
  backdrop?.addEventListener("mousedown", (e) => {
    if (e.target === backdrop) close();
  });

  return { open, close };
}
