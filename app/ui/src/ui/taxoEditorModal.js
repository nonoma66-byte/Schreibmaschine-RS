/**
 * Dynamischer Profil-Zettel-Editor (Spec 014 §3).
 * Rendert Kernfelder + einklappbare Zusatzfelder + [+ Feld] dynamisch aus `.profile.toml`,
 * unterstützt Formular ↔ Rohtext-Umschalter, Splitter, Sigil-Hilfe, Maximieren und `TaxoDraft`.
 */
export function setupTaxoEditorModal({
  onSaveCard,
  onSaveRaw,
  onDeleteCard,
  notify,
}) {
  const backdrop = document.getElementById("taxo-editor-backdrop");
  const modal = document.getElementById("taxo-editor-modal");
  const titleEl = document.getElementById("taxo-editor-title");
  const draftBanner = document.getElementById("taxo-draft-banner");
  const modeFormBtn = document.getElementById("taxo-mode-form");
  const modeRawBtn = document.getElementById("taxo-mode-raw");
  const maxBtn = document.getElementById("taxo-btn-maximize");
  const closeBtn = document.getElementById("taxo-btn-close");
  const cancelBtn = document.getElementById("taxo-btn-cancel");
  const deleteBtn = document.getElementById("taxo-btn-delete");
  const saveBtn = document.getElementById("taxo-btn-save");
  const paneForm = document.getElementById("taxo-pane-form");
  const paneRaw = document.getElementById("taxo-pane-raw");
  const metaPane = document.getElementById("taxo-meta-pane");
  const splitter = document.getElementById("taxo-splitter");
  const bodyInput = document.getElementById("taxo-body-input");
  const rawInput = document.getElementById("taxo-raw-input");
  const sigilBar = document.getElementById("taxo-sigil-bar");

  let mode = "form"; // "form" | "raw"
  let maximized = false;
  let currentProfile = null;
  let allCards = [];
  let workingCard = null;
  let isNew = false;
  let isDraft = false;
  let customFields = {}; // Extra-Felder inkl. [+ Feld]

  function serializeClientDraft(card) {
    const q = (s) => `"${String(s || "").replace(/\\/g, "\\\\").replace(/"/g, '\\"')}"`;
    const lines = ["---"];
    lines.push(`title: ${q(card.title)}`);
    lines.push(`category: ${q(card.category || "notiz")}`);
    if (card.parent) lines.push(`parent: ${q(card.parent)}`);
    if (card.date) lines.push(`date: ${q(card.date)}`);
    if (card.synonyms?.length) lines.push(`synonyms: [${card.synonyms.map(q).join(", ")}]`);
    if (card.tags?.length) lines.push(`tags: [${card.tags.map(q).join(", ")}]`);
    const reserved = new Set(["title", "category", "parent", "parents", "date", "synonyms", "aliases", "tags"]);
    for (const [k, v] of Object.entries(card.fields || {})) {
      const ck = k.trim();
      const cv = String(v || "").trim();
      if (!ck || !cv || reserved.has(ck)) continue;
      lines.push(`${ck}: ${q(cv)}`);
    }
    lines.push("---");
    const body = String(card.body || "").trimEnd();
    return body ? `${lines.join("\n")}\n\n${body}\n` : `${lines.join("\n")}\n`;
  }

  function renderForm() {
    if (!metaPane || !workingCard) return;
    metaPane.innerHTML = "";

    const categories = currentProfile?.categories?.length
      ? currentProfile.categories
      : ["figur", "ort", "autor", "begriff", "ereignis", "zutat", "art", "notiz"];

    const mkField = (label, el) => {
      const wrap = document.createElement("label");
      wrap.className = "bb-field";
      const sp = document.createElement("span");
      sp.className = "field-label";
      sp.textContent = label;
      wrap.append(sp, el);
      return wrap;
    };

    const mkInput = (val, placeholder = "") => {
      const inp = document.createElement("input");
      inp.type = "text";
      inp.className = "field-control";
      inp.value = val || "";
      inp.placeholder = placeholder;
      return inp;
    };

    // Kernfelder
    const coreGrid = document.createElement("div");
    coreGrid.className = "bb-form-grid";

    const titleInp = mkInput(workingCard.title, "Titel des Zettels");
    titleInp.addEventListener("input", () => {
      workingCard.title = titleInp.value;
    });

    const catSel = document.createElement("select");
    catSel.className = "field-control";
    const catSet = new Set([...categories, workingCard.category || "notiz"]);
    for (const c of catSet) {
      const opt = document.createElement("option");
      opt.value = c;
      opt.textContent = c;
      catSel.append(opt);
    }
    catSel.value = workingCard.category || categories[0];
    catSel.addEventListener("change", () => {
      workingCard.category = catSel.value;
    });

    const parentListId = "taxo-parent-datalist";
    const parentInp = mkInput(workingCard.parent || "", "Übergeordneter Zettel (parent:)");
    parentInp.setAttribute("list", parentListId);
    const dl = document.createElement("datalist");
    dl.id = parentListId;
    for (const c of allCards) {
      if (c.id === workingCard.id) continue;
      const opt = document.createElement("option");
      opt.value = c.id;
      opt.label = c.title;
      dl.append(opt);
    }
    parentInp.addEventListener("input", () => {
      workingCard.parent = parentInp.value.trim() || null;
    });

    const dateInp = mkInput(workingCard.date || "", "z. B. 1819 oder 1819-05-12");
    dateInp.addEventListener("input", () => {
      workingCard.date = dateInp.value.trim() || null;
    });

    const synInp = mkInput((workingCard.synonyms || []).join(", "), "Komma-getrennte ~Synonyme");
    synInp.addEventListener("input", () => {
      workingCard.synonyms = synInp.value
        .split(",")
        .map((s) => s.trim())
        .filter(Boolean);
    });

    const tagInp = mkInput((workingCard.tags || []).join(", "), "z. B. glossar, hauptfigur");
    tagInp.addEventListener("input", () => {
      workingCard.tags = tagInp.value
        .split(",")
        .map((s) => s.trim())
        .filter(Boolean);
    });

    coreGrid.append(
      mkField("Titel *", titleInp),
      mkField("Kategorie *", catSel),
      mkField("Übergeordnet (parent)", parentInp),
      mkField("Datum / Jahr", dateInp),
      mkField("Synonyme (~)", synInp),
      mkField("Tags (#)", tagInp),
      dl,
    );
    metaPane.append(coreGrid);

    // Einklappbare Weitere Felder + [+ Feld]
    const details = document.createElement("details");
    details.className = "taxo-extra-details";
    const summary = document.createElement("summary");
    summary.textContent = "Weitere Felder";
    details.append(summary);

    const extraGrid = document.createElement("div");
    extraGrid.className = "bb-form-grid";
    extraGrid.style.marginTop = "6px";

    const knownNames = new Set(
      (currentProfile?.extra_fields || []).map((f) => f.name),
    );
    const reserved = new Set(["title", "category", "parent", "parents", "date", "synonyms", "aliases", "tags"]);
    for (const k of Object.keys(customFields)) {
      if (!reserved.has(k)) knownNames.add(k);
    }

    const renderExtraFields = () => {
      extraGrid.innerHTML = "";
      for (const fname of knownNames) {
        const val = customFields[fname] || "";
        const inp = mkInput(val, fname);
        inp.addEventListener("input", () => {
          customFields[fname] = inp.value;
          workingCard.fields = { ...workingCard.fields, [fname]: inp.value };
        });
        extraGrid.append(mkField(fname, inp));
      }
      if (knownNames.size === 0) {
        const hint = document.createElement("div");
        hint.className = "field-hint";
        hint.textContent = "Keine Zusatzfelder definiert.";
        extraGrid.append(hint);
      }
    };
    renderExtraFields();

    const addFieldBtn = document.createElement("button");
    addFieldBtn.type = "button";
    addFieldBtn.className = "sm-card-btn";
    addFieldBtn.style.marginTop = "8px";
    addFieldBtn.textContent = "+ Feld";
    addFieldBtn.addEventListener("click", () => {
      const name = window.prompt("Name des neuen Zusatzfeldes (z. B. saison, rolle, geburtsort):");
      const clean = (name || "").trim().replace(/\s+/g, "_");
      if (!clean || reserved.has(clean)) return;
      knownNames.add(clean);
      if (!(clean in customFields)) customFields[clean] = "";
      details.open = true;
      renderExtraFields();
    });

    details.append(extraGrid, addFieldBtn);
    metaPane.append(details);

    if (bodyInput) bodyInput.value = workingCard.body || "";
  }

  function setMode(next) {
    if (!workingCard) return;
    if (next === "raw" && mode === "form") {
      workingCard.body = bodyInput?.value || "";
      workingCard.fields = { ...workingCard.fields, ...customFields };
      if (rawInput) rawInput.value = serializeClientDraft(workingCard);
    } else if (next === "form" && mode === "raw") {
      // Übernehme Body-Teil zurück ins Formular
      const rawText = rawInput?.value || "";
      const fmMatch = rawText.match(/^---\r?\n[\s\S]*?\r?\n---\r?\n?([\s\S]*)$/);
      if (fmMatch) {
        workingCard.body = fmMatch[1].trimStart();
      } else {
        workingCard.body = rawText;
      }
      if (bodyInput) bodyInput.value = workingCard.body;
    }
    mode = next;
    modeFormBtn?.classList.toggle("is-active", mode === "form");
    modeRawBtn?.classList.toggle("is-active", mode === "raw");
    if (paneForm) paneForm.hidden = mode !== "form";
    if (paneRaw) paneRaw.hidden = mode !== "raw";
  }

  function open({ card, profile, cards, isNewCard = false, draftMode = false }) {
    currentProfile = profile || null;
    allCards = Array.isArray(cards) ? cards : [];
    workingCard = {
      id: card?.id || "",
      file_name: card?.file_name || "",
      title: card?.title || "",
      category: card?.category || currentProfile?.categories?.[0] || "notiz",
      parent: card?.parent || null,
      parents: Array.isArray(card?.parents) ? [...card.parents] : [],
      date: card?.date || null,
      synonyms: Array.isArray(card?.synonyms) ? [...card.synonyms] : [],
      tags: Array.isArray(card?.tags) ? [...card.tags] : [],
      fields: { ...(card?.fields || {}) },
      body: card?.body || "",
      raw: card?.raw || "",
    };
    customFields = { ...(workingCard.fields || {}) };
    isNew = Boolean(isNewCard);
    isDraft = Boolean(draftMode);
    mode = "form";

    if (titleEl) {
      titleEl.textContent = isDraft
        ? `Zettel-Entwurf prüfen: ${workingCard.title || "Neu"}`
        : isNew
          ? "Neuer TaxoLang-Zettel"
          : `Zettel bearbeiten: ${workingCard.title || workingCard.id}`;
    }
    if (draftBanner) draftBanner.hidden = !isDraft;
    if (deleteBtn) deleteBtn.hidden = isNew || isDraft;
    if (saveBtn) saveBtn.textContent = isDraft ? "Übernehmen" : "Speichern";
    if (cancelBtn) cancelBtn.textContent = isDraft ? "Verwerfen" : "Abbrechen";

    renderForm();
    if (rawInput) rawInput.value = workingCard.raw || serializeClientDraft(workingCard);
    if (paneForm) paneForm.hidden = false;
    if (paneRaw) paneRaw.hidden = true;
    modeFormBtn?.classList.add("is-active");
    modeRawBtn?.classList.remove("is-active");
    if (backdrop) backdrop.hidden = false;
  }

  function openDraft(draft, { profile, cards } = {}) {
    open({
      card: {
        id: draft?.suggested_id || "",
        title: draft?.title || "",
        category: draft?.category || "notiz",
        parent: draft?.parent || null,
        date: draft?.date || null,
        synonyms: draft?.synonyms || [],
        tags: draft?.tags || [],
        fields: draft?.fields || {},
        body: draft?.body || "",
      },
      profile,
      cards,
      isNewCard: true,
      draftMode: true,
    });
  }

  function close() {
    if (backdrop) backdrop.hidden = true;
    workingCard = null;
  }

  // Vertikaler Splitter zwischen Metadaten und Freitext
  let dragging = false;
  splitter?.addEventListener("mousedown", (e) => {
    e.preventDefault();
    dragging = true;
  });
  window.addEventListener("mousemove", (e) => {
    if (!dragging || !paneForm || !metaPane) return;
    const rect = paneForm.getBoundingClientRect();
    const h = Math.max(110, Math.min(rect.height - 110, e.clientY - rect.top));
    metaPane.style.height = `${h}px`;
    metaPane.style.flex = "none";
  });
  window.addEventListener("mouseup", () => {
    dragging = false;
  });

  // Sigil-Schnellhilfe
  sigilBar?.addEventListener("click", (e) => {
    const btn = e.target.closest("[data-sigil]");
    if (!btn) return;
    const snippet = btn.dataset.sigil;
    const target = mode === "raw" ? rawInput : bodyInput;
    if (!target) return;
    const start = target.selectionStart || 0;
    const end = target.selectionEnd || 0;
    target.value = target.value.slice(0, start) + snippet + target.value.slice(end);
    target.selectionStart = target.selectionEnd = start + snippet.length;
    target.focus();
  });

  modeFormBtn?.addEventListener("click", () => setMode("form"));
  modeRawBtn?.addEventListener("click", () => setMode("raw"));
  maxBtn?.addEventListener("click", () => {
    maximized = !maximized;
    modal?.classList.toggle("is-maximized", maximized);
    maxBtn.textContent = maximized ? "⤡" : "⤢";
  });
  closeBtn?.addEventListener("click", close);
  cancelBtn?.addEventListener("click", close);

  deleteBtn?.addEventListener("click", async () => {
    if (!workingCard?.id) return;
    if (!window.confirm(`Zettel „${workingCard.title || workingCard.id}“ wirklich löschen?`)) return;
    try {
      await onDeleteCard?.(workingCard.id);
      close();
    } catch (err) {
      notify?.(`Löschen fehlgeschlagen: ${err}`, true);
    }
  });

  saveBtn?.addEventListener("click", async () => {
    if (!workingCard) return;
    try {
      if (mode === "raw") {
        const id = workingCard.id || (workingCard.title || "zettel").replace(/\s+/g, "_");
        await onSaveRaw?.(id, rawInput?.value || "");
      } else {
        workingCard.body = bodyInput?.value || "";
        workingCard.fields = { ...workingCard.fields, ...customFields };
        if (!workingCard.title.trim()) {
          notify?.("Bitte einen Titel angeben.", true);
          return;
        }
        await onSaveCard?.(workingCard);
      }
      close();
    } catch (err) {
      notify?.(`Zettel nicht gespeichert: ${err}`, true);
    }
  });

  document.addEventListener("keydown", (e) => {
    if (backdrop && !backdrop.hidden && e.key === "Escape") {
      e.preventDefault();
      close();
    }
  });

  return { open, openDraft, close };
}
