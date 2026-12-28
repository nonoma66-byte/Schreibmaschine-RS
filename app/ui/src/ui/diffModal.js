/**
 * Redaktions-Diff Overlay-Modal (Spec 017 §7).
 * Vergleicht das aktuelle Kapitel gegen einen Snapshot oder eine externe Datei
 * (.typ/.docx/.odt/.md) und wandelt Abweichungen per 1 Undo-Schritt in #ins/#del/#sub um.
 */

export function setupDiffModal({
  isTauriRuntime,
  getProject,
  getActiveFile,
  getDocumentText,
  applyDocumentText,
  listSnapshotsFn,
  computeDiffSnapshotFn,
  computeDiffFileFn,
  applyDiffMarksFn,
  pickDiffFile,
  notify,
}) {
  const backdrop = document.getElementById("diff-modal-backdrop");
  const snapSel = document.getElementById("diff-snapshot-select");
  const btnLoadSnap = document.getElementById("diff-btn-load-snap");
  const btnLoadFile = document.getElementById("diff-btn-load-file");
  const btnModeInline = document.getElementById("diff-mode-inline");
  const btnModeSide = document.getElementById("diff-mode-side");
  const statsEl = document.getElementById("diff-stats");
  const viewEl = document.getElementById("diff-view");
  const authorInp = document.getElementById("diff-author");
  const btnPrev = document.getElementById("diff-btn-prev");
  const btnNext = document.getElementById("diff-btn-next");
  const btnApplyAll = document.getElementById("diff-btn-apply-all");
  const btnClose = document.getElementById("diff-btn-close");
  const btnCancel = document.getElementById("diff-btn-cancel");

  let viewMode = "inline"; // "inline" | "side"
  let currentDiff = null;
  let baseTextSnapshot = "";
  let revisedTextSnapshot = "";
  let selectedHunkIds = new Set();
  let activeChangePos = 0;

  function close() {
    if (backdrop) backdrop.hidden = true;
  }

  function rebuildTextsFromHunks() {
    if (!currentDiff?.hunks) return;
    baseTextSnapshot = currentDiff.hunks.map((h) => h.old_text || "").join("");
    revisedTextSnapshot = currentDiff.hunks.map((h) => h.new_text || "").join("");
  }

  function render() {
    if (!viewEl || !statsEl) return;
    btnModeInline?.classList.toggle("is-active", viewMode === "inline");
    btnModeSide?.classList.toggle("is-active", viewMode === "side");
    viewEl.innerHTML = "";

    if (!currentDiff) {
      statsEl.textContent = "Quelle wählen, um den Vergleich zu starten.";
      if (btnApplyAll) btnApplyAll.disabled = true;
      return;
    }

    const { stats, hunks, source_label } = currentDiff;
    statsEl.textContent = `${source_label} — +${stats.inserted_words} / −${stats.deleted_words} Wörter (${stats.change_count} Änderung(en))`;
    const changes = hunks.filter((h) => h.kind !== "equal");
    if (btnApplyAll) btnApplyAll.disabled = selectedHunkIds.size === 0;

    if (changes.length === 0) {
      const same = document.createElement("div");
      same.className = "field-hint";
      same.textContent = "Keine Unterschiede gefunden.";
      viewEl.append(same);
      return;
    }

    if (viewMode === "side") {
      const grid = document.createElement("div");
      grid.className = "diff-side-grid";
      const left = document.createElement("div");
      left.className = "diff-side-col";
      const right = document.createElement("div");
      right.className = "diff-side-col";

      for (const h of hunks) {
        if (h.kind === "equal") {
          const spL = document.createElement("span");
          spL.textContent = h.old_text;
          const spR = document.createElement("span");
          spR.textContent = h.new_text;
          left.append(spL);
          right.append(spR);
        } else {
          const mark = document.createElement("span");
          mark.dataset.hunkId = String(h.id);
          mark.className = `diff-hunk diff-${h.kind}${selectedHunkIds.has(h.id) ? " is-selected" : ""}`;
          mark.title = "Klicken, um für die Übernahme aus-/abzuwählen";
          mark.addEventListener("click", () => toggleHunk(h.id));
          if (h.old_text) {
            const oldSp = mark.cloneNode(false);
            oldSp.textContent = h.old_text;
            oldSp.addEventListener("click", () => toggleHunk(h.id));
            left.append(oldSp);
          }
          if (h.new_text) {
            const newSp = mark.cloneNode(false);
            newSp.textContent = h.new_text;
            newSp.addEventListener("click", () => toggleHunk(h.id));
            right.append(newSp);
          }
        }
      }
      grid.append(left, right);
      viewEl.append(grid);
      return;
    }

    const wrap = document.createElement("div");
    wrap.className = "diff-inline-wrap";
    for (const h of hunks) {
      if (h.kind === "equal") {
        wrap.append(document.createTextNode(h.old_text));
        continue;
      }
      const box = document.createElement("span");
      box.dataset.hunkId = String(h.id);
      box.className = `diff-hunk diff-${h.kind}${selectedHunkIds.has(h.id) ? " is-selected" : ""}`;
      box.title = "Klicken zum Aus-/Abwählen für Korrekturmarkierungen";
      box.addEventListener("click", () => toggleHunk(h.id));

      if (h.kind === "delete") {
        box.textContent = h.old_text;
      } else if (h.kind === "insert") {
        box.textContent = h.new_text;
      } else {
        const del = document.createElement("span");
        del.className = "diff-del-part";
        del.textContent = h.old_text;
        const ins = document.createElement("span");
        ins.className = "diff-ins-part";
        ins.textContent = h.new_text;
        box.append(del, ins);
      }
      wrap.append(box);
    }
    viewEl.append(wrap);
  }

  function toggleHunk(id) {
    if (selectedHunkIds.has(id)) selectedHunkIds.delete(id);
    else selectedHunkIds.add(id);
    render();
  }

  function setDiff(diff) {
    currentDiff = diff;
    selectedHunkIds = new Set(
      (diff?.hunks || []).filter((h) => h.kind !== "equal").map((h) => h.id),
    );
    activeChangePos = 0;
    rebuildTextsFromHunks();
    render();
  }

  function jumpChange(delta) {
    if (!viewEl) return;
    const nodes = [...viewEl.querySelectorAll(".diff-hunk")];
    if (nodes.length === 0) return;
    activeChangePos = (activeChangePos + delta + nodes.length) % nodes.length;
    nodes[activeChangePos].scrollIntoView({ block: "center", behavior: "smooth" });
  }

  async function loadSnapshots() {
    if (!snapSel) return;
    snapSel.innerHTML = "";
    const projDir = getProject?.()?.root_dir;
    if (!projDir || !isTauriRuntime()) {
      const opt = document.createElement("option");
      opt.value = "";
      opt.textContent = "Kein Projekt geöffnet";
      snapSel.append(opt);
      if (btnLoadSnap) btnLoadSnap.disabled = true;
      return;
    }
    try {
      const snaps = await listSnapshotsFn(projDir);
      if (!snaps || snaps.length === 0) {
        const opt = document.createElement("option");
        opt.value = "";
        opt.textContent = "Keine Snapshots vorhanden";
        snapSel.append(opt);
        if (btnLoadSnap) btnLoadSnap.disabled = true;
        return;
      }
      for (const s of snaps) {
        const opt = document.createElement("option");
        opt.value = s.id;
        opt.textContent = `${s.created_at || s.id} (${s.reason || "auto"})`;
        snapSel.append(opt);
      }
      if (btnLoadSnap) btnLoadSnap.disabled = false;
    } catch {
      if (btnLoadSnap) btnLoadSnap.disabled = true;
    }
  }

  async function open() {
    if (!backdrop) return;
    backdrop.hidden = false;
    await loadSnapshots();
    render();
  }

  btnLoadSnap?.addEventListener("click", async () => {
    const project = getProject?.();
    const activeFile = getActiveFile?.();
    const snapId = snapSel?.value;
    if (!project?.root_dir || !activeFile || !snapId) {
      notify?.("Bitte Snapshot und offene Kapiteldatei wählen.", true);
      return;
    }
    const normRoot = project.root_dir.replace(/\\/g, "/").replace(/\/$/, "");
    const normFile = activeFile.replace(/\\/g, "/");
    const relFile = normFile.toLowerCase().startsWith(normRoot.toLowerCase())
      ? normFile.slice(normRoot.length + 1)
      : normFile;
    try {
      const diff = await computeDiffSnapshotFn(
        project.root_dir,
        snapId,
        relFile,
        getDocumentText?.() || "",
      );
      setDiff(diff);
    } catch (err) {
      notify?.(`Snapshot-Diff fehlgeschlagen: ${err}`, true);
    }
  });

  btnLoadFile?.addEventListener("click", async () => {
    if (!isTauriRuntime()) return;
    const extPath = await pickDiffFile();
    if (!extPath) return;
    try {
      const diff = await computeDiffFileFn(extPath, getDocumentText?.() || "");
      setDiff(diff);
    } catch (err) {
      notify?.(`Datei-Diff fehlgeschlagen: ${err}`, true);
    }
  });

  btnModeInline?.addEventListener("click", () => {
    viewMode = "inline";
    render();
  });
  btnModeSide?.addEventListener("click", () => {
    viewMode = "side";
    render();
  });
  btnPrev?.addEventListener("click", () => jumpChange(-1));
  btnNext?.addEventListener("click", () => jumpChange(1));
  btnApplyAll?.addEventListener("click", async () => {
    if (!currentDiff || selectedHunkIds.size === 0) return;
    try {
      const nextText = await applyDiffMarksFn(
        baseTextSnapshot,
        revisedTextSnapshot,
        [...selectedHunkIds],
        authorInp?.value?.trim() || null,
      );
      applyDocumentText?.(nextText);
      close();
      notify?.(`${selectedHunkIds.size} Änderung(en) als Korrekturmarkierungen übernommen (Strg+Z).`);
    } catch (err) {
      notify?.(`Übernahme fehlgeschlagen: ${err}`, true);
    }
  });
  btnClose?.addEventListener("click", close);
  btnCancel?.addEventListener("click", close);
  window.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && backdrop && !backdrop.hidden) {
      e.preventDefault();
      close();
    }
  });

  return { open, close };
}
