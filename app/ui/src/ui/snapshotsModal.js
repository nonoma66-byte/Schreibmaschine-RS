import {
  createSnapshot,
  isTauriRuntime,
  listSnapshotFiles,
  listSnapshots,
  restoreSnapshot,
} from "../api/tauri.js";

function formatBytes(bytes) {
  const b = Number(bytes) || 0;
  if (b >= 1_000_000) return `${(b / 1_000_000).toFixed(1)} MB`;
  if (b >= 1_000) return `${Math.round(b / 1_000)} KB`;
  return `${b} B`;
}

/**
 * Dialog für rotierende Projekt-Snapshots (`.snapshots/`) inkl. Einzeldatei- und Komplett-Wiederherstellung.
 */
export function setupSnapshotsModal({ getProjectDir, promptModal, notify, onRestored } = {}) {
  const backdrop = document.getElementById("snapshots-modal-backdrop");
  const listEl = document.getElementById("snapshots-list");
  const filesEl = document.getElementById("snapshots-files");
  const createBtn = document.getElementById("snapshots-btn-create");
  const restoreAllBtn = document.getElementById("snapshots-btn-restore-all");
  const closeBtn = document.getElementById("snapshots-btn-close");

  let snapshots = [];
  let selectedId = null;

  function renderSnapshots() {
    if (!listEl) return;
    listEl.innerHTML = "";
    if (snapshots.length === 0) {
      const empty = document.createElement("div");
      empty.className = "field-hint";
      empty.textContent = "Noch keine Snapshots vorhanden.";
      listEl.appendChild(empty);
      if (restoreAllBtn) restoreAllBtn.disabled = true;
      return;
    }

    for (const s of snapshots) {
      const row = document.createElement("button");
      row.type = "button";
      row.className = "chapter-item";
      row.classList.toggle("is-active", s.id === selectedId);
      const top = document.createElement("span");
      top.textContent = `${s.created_at} (${s.reason})`;
      const sub = document.createElement("span");
      sub.className = "chapter-item-sub";
      sub.textContent = `${s.file_count} Dateien · ${formatBytes(s.size_bytes)}`;
      row.append(top, sub);
      row.addEventListener("click", () => selectSnapshot(s.id));
      listEl.appendChild(row);
    }
    if (restoreAllBtn) restoreAllBtn.disabled = !selectedId;
  }

  async function selectSnapshot(id) {
    selectedId = id;
    renderSnapshots();
    if (!filesEl) return;
    filesEl.innerHTML = "";
    const projectDir = getProjectDir?.();
    if (!projectDir || !id || !isTauriRuntime()) return;

    try {
      const files = (await listSnapshotFiles(projectDir, id)) || [];
      for (const rel of files) {
        const row = document.createElement("div");
        row.className = "snap-file-row";
        const name = document.createElement("span");
        name.className = "snap-file-name";
        name.textContent = rel;
        const btn = document.createElement("button");
        btn.type = "button";
        btn.className = "sm-card-btn";
        btn.textContent = "Wiederherstellen";
        btn.addEventListener("click", async () => {
          const ok = await promptModal?.confirmAction({
            title: "Datei wiederherstellen",
            message: `„${rel}“ aus Snapshot ${id} wiederherstellen? Es wird vorher automatisch ein Sicherheits-Snapshot angelegt.`,
            confirmLabel: "Wiederherstellen",
          });
          if (!ok) return;
          try {
            await restoreSnapshot(projectDir, id, rel);
            notify?.(`Datei wiederhergestellt: ${rel}`);
            await load();
            onRestored?.(rel);
          } catch (err) {
            notify?.(`Wiederherstellung fehlgeschlagen: ${err}`, true);
          }
        });
        row.append(name, btn);
        filesEl.appendChild(row);
      }
    } catch (err) {
      filesEl.textContent = `Fehler: ${err}`;
    }
  }

  async function load() {
    const projectDir = getProjectDir?.();
    if (!projectDir || !isTauriRuntime()) {
      snapshots = [];
      selectedId = null;
      renderSnapshots();
      if (filesEl) filesEl.innerHTML = "";
      return;
    }
    try {
      snapshots = (await listSnapshots(projectDir)) || [];
      if (snapshots.length > 0 && (!selectedId || !snapshots.some((s) => s.id === selectedId))) {
        selectedId = snapshots[0].id;
      }
      renderSnapshots();
      if (selectedId) await selectSnapshot(selectedId);
      else if (filesEl) filesEl.innerHTML = "";
    } catch (err) {
      notify?.(`Snapshots konnten nicht geladen werden: ${err}`, true);
    }
  }

  function open() {
    const projectDir = getProjectDir?.();
    if (!projectDir) {
      notify?.("Snapshots sind für Projektordner (mit projekt.toml) verfügbar.", true);
      return;
    }
    if (!backdrop) return;
    backdrop.hidden = false;
    load();
  }

  function close() {
    if (backdrop) backdrop.hidden = true;
  }

  createBtn?.addEventListener("click", async () => {
    const projectDir = getProjectDir?.();
    if (!projectDir || !isTauriRuntime()) return;
    try {
      const snap = await createSnapshot(projectDir, "manual");
      notify?.(`Snapshot erstellt: ${snap.created_at}`);
      selectedId = snap.id;
      await load();
    } catch (err) {
      notify?.(`Snapshot fehlgeschlagen: ${err}`, true);
    }
  });

  restoreAllBtn?.addEventListener("click", async () => {
    const projectDir = getProjectDir?.();
    if (!projectDir || !selectedId || !isTauriRuntime()) return;
    const ok = await promptModal?.confirmAction({
      title: "Gesamtes Projekt wiederherstellen",
      message: `Alle Dateien aus Snapshot ${selectedId} zurückspielen? Vorher wird automatisch ein Sicherheits-Snapshot angelegt.`,
      confirmLabel: "Wiederherstellen",
      danger: true,
    });
    if (!ok) return;
    try {
      await restoreSnapshot(projectDir, selectedId, null);
      notify?.("Projektstand wiederhergestellt.");
      await load();
      onRestored?.(null);
    } catch (err) {
      notify?.(`Wiederherstellung fehlgeschlagen: ${err}`, true);
    }
  });

  closeBtn?.addEventListener("click", close);
  backdrop?.addEventListener("mousedown", (e) => {
    if (e.target === backdrop) close();
  });
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && backdrop && !backdrop.hidden) {
      e.preventDefault();
      close();
    }
  });

  return { open, close, refresh: load };
}
