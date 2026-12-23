/**
 * Rechter Overlay-Drawer für reine UTF-8-Klartext-Notizen (`<projekt>/notizen/` oder `<data_dir>/notizen/`).
 */
export function setupNotesDrawer({
  isTauriRuntime,
  getProjectDir,
  listNotes,
  readNote,
  writeNote,
  renameNote,
  deleteNote,
  promptModal,
  notify,
}) {
  const scopeEl = document.getElementById("notes-scope");
  const listEl = document.getElementById("notes-list");
  const titleEl = document.getElementById("notes-active-name");
  const statusEl = document.getElementById("notes-save-status");
  const textarea = document.getElementById("notes-editor");
  const addBtn = document.getElementById("btn-note-add");
  const renameBtn = document.getElementById("btn-note-rename");
  const deleteBtn = document.getElementById("btn-note-delete");

  let notes = [];
  let activeName = null;
  let saveTimer = null;
  let dirty = false;

  function setStatus(text) {
    if (statusEl) statusEl.textContent = text;
  }

  function updateEditorState() {
    const hasActive = Boolean(activeName);
    titleEl.textContent = activeName || "Keine Notiz ausgewählt";
    textarea.disabled = !hasActive;
    renameBtn.disabled = !hasActive;
    deleteBtn.disabled = !hasActive;
    if (!hasActive) {
      textarea.value = "";
      setStatus("");
    }
  }

  function renderList() {
    listEl.innerHTML = "";
    if (notes.length === 0) {
      const empty = document.createElement("li");
      empty.className = "field-hint";
      empty.textContent = "Noch keine Notizen vorhanden.";
      listEl.append(empty);
      return;
    }
    for (const n of notes) {
      const li = document.createElement("li");
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "note-item";
      btn.classList.toggle("is-active", n.name === activeName);
      btn.textContent = n.name;
      btn.addEventListener("click", () => selectNote(n.name));
      li.append(btn);
      listEl.append(li);
    }
  }

  async function flushSave() {
    if (!dirty || !activeName || !isTauriRuntime()) return;
    if (saveTimer) {
      clearTimeout(saveTimer);
      saveTimer = null;
    }
    const name = activeName;
    const content = textarea.value;
    dirty = false;
    setStatus("Speichere…");
    try {
      await writeNote(getProjectDir(), name, content);
      setStatus("Gespeichert");
    } catch (err) {
      dirty = true;
      setStatus("Fehler");
      notify?.(`Notiz nicht gespeichert: ${err}`, true);
    }
  }

  async function selectNote(name) {
    if (activeName && dirty) {
      await flushSave();
    }
    activeName = name;
    renderList();
    updateEditorState();
    if (!name || !isTauriRuntime()) return;
    try {
      const content = await readNote(getProjectDir(), name);
      if (activeName === name) {
        textarea.value = content;
        dirty = false;
        setStatus("Gespeichert");
      }
    } catch (err) {
      notify?.(`Notiz konnte nicht gelesen werden: ${err}`, true);
    }
  }

  async function refresh() {
    if (activeName && dirty) {
      await flushSave();
    }
    if (!isTauriRuntime()) {
      scopeEl.textContent = "Browser-Vorschau (ohne Dateizugriff)";
      notes = [];
      activeName = null;
      renderList();
      updateEditorState();
      return;
    }
    try {
      const data = await listNotes(getProjectDir());
      scopeEl.textContent =
        data.scope === "project" ? "Projekt-Notizen (notizen/)" : "Globale Notizen";
      notes = data.notes || [];
      if (activeName && !notes.some((n) => n.name === activeName)) {
        activeName = notes[0]?.name || null;
      } else if (!activeName && notes.length > 0) {
        activeName = notes[0].name;
      }
      renderList();
      if (activeName) {
        await selectNote(activeName);
      } else {
        updateEditorState();
      }
    } catch (err) {
      notify?.(`Notizen konnten nicht geladen werden: ${err}`, true);
    }
  }

  textarea?.addEventListener("input", () => {
    if (!activeName) return;
    dirty = true;
    setStatus("Ungespeichert…");
    if (saveTimer) clearTimeout(saveTimer);
    saveTimer = setTimeout(flushSave, 600);
  });

  addBtn?.addEventListener("click", async () => {
    if (!isTauriRuntime()) return;
    const raw = await promptModal.promptInput({
      title: "Neue Notiz",
      label: "Dateiname (.txt, .md oder .typ)",
      placeholder: "z. B. figuren.txt",
      confirmLabel: "Anlegen",
    });
    if (!raw) return;
    try {
      const created = await writeNote(getProjectDir(), raw, "");
      await refresh();
      await selectNote(created.name);
      textarea.focus();
    } catch (err) {
      notify?.(`Notiz konnte nicht angelegt werden: ${err}`, true);
    }
  });

  renameBtn?.addEventListener("click", async () => {
    if (!activeName || !isTauriRuntime()) return;
    const next = await promptModal.promptInput({
      title: "Notiz umbenennen",
      label: "Neuer Dateiname",
      initialValue: activeName,
      confirmLabel: "Umbenennen",
    });
    if (!next || next === activeName) return;
    try {
      await flushSave();
      const updated = await renameNote(getProjectDir(), activeName, next);
      activeName = updated.name;
      await refresh();
    } catch (err) {
      notify?.(`Notiz konnte nicht umbenannt werden: ${err}`, true);
    }
  });

  deleteBtn?.addEventListener("click", async () => {
    if (!activeName || !isTauriRuntime()) return;
    const ok = await promptModal.confirmAction({
      title: "Notiz löschen",
      message: `Möchtest du die Notiz „${activeName}“ wirklich dauerhaft löschen?`,
      confirmLabel: "Löschen",
      danger: true,
    });
    if (!ok) return;
    try {
      const target = activeName;
      activeName = null;
      dirty = false;
      await deleteNote(getProjectDir(), target);
      await refresh();
    } catch (err) {
      notify?.(`Notiz konnte nicht gelöscht werden: ${err}`, true);
    }
  });

  return { refresh, flushSave };
}
