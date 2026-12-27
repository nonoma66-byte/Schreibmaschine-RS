const SOURCE_TYPE_SCHEMAS = {
  book: {
    label: "Buch (@book)",
    fields: [
      ["author", "Autor(en)", "Nachname, Vorname and …"],
      ["title", "Titel", "Haupttitel des Werks"],
      ["shorttitle", "Kurztitel (shorttitle)", "Für Folgebelege (wie Anm. X)"],
      ["publisher", "Verlag", "Verlagsname"],
      ["year", "Jahr", "z. B. 1825"],
      ["address", "Erscheinungsort", "z. B. Dessau"],
      ["isbn", "ISBN", "978-…"],
    ],
  },
  article: {
    label: "Zeitschriftenaufsatz (@article)",
    fields: [
      ["author", "Autor(en)", "Nachname, Vorname and …"],
      ["title", "Titel", "Aufsatztitel"],
      ["shorttitle", "Kurztitel (shorttitle)", "Für Folgebelege (wie Anm. X)"],
      ["journal", "Zeitschrift", "Name der Zeitschrift"],
      ["volume", "Band / Jahrgang", "z. B. 42"],
      ["number", "Heft", "z. B. 3"],
      ["year", "Jahr", "z. B. 2024"],
      ["pages", "Seiten", "z. B. 12–45"],
      ["doi", "DOI", "10.xxxx/…"],
    ],
  },
  incollection: {
    label: "Sammelband / Jahrbuch (@incollection)",
    fields: [
      ["author", "Autor(en)", "Nachname, Vorname and …"],
      ["title", "Beitragstitel", "Titel des Aufsatzes"],
      ["shorttitle", "Kurztitel (shorttitle)", "Für Folgebelege (wie Anm. X)"],
      ["editor", "Herausgeber", "Nachname, Vorname"],
      ["booktitle", "Sammelband / Jahrbuch", "Titel des Bandes"],
      ["address", "Ort", "z. B. Dessau"],
      ["year", "Jahr", "z. B. 2024"],
      ["pages", "Seiten", "z. B. 88–112"],
    ],
  },
  online: {
    label: "Internetquelle (@online)",
    fields: [
      ["author", "Autor / Institution", "z. B. Stadtarchiv Dessau-Roßlau"],
      ["title", "Titel", "Seitentitel"],
      ["shorttitle", "Kurztitel (shorttitle)", "Für Folgebelege (wie Anm. X)"],
      ["year", "Jahr", "z. B. 2025"],
      ["url", "URL", "https://…"],
      ["urldate", "Abrufdatum (ISO)", "YYYY-MM-DD"],
    ],
  },
  manuscript: {
    label: "Archivalie / Handschrift (@misc / manuscript)",
    fields: [
      ["title", "Titel / Betreff", "z. B. Akte zur Stadtbrücke"],
      ["shorttitle", "Kurztitel (shorttitle)", "Für Folgebelege (wie Anm. X)"],
      ["archive", "Archiv", "z. B. Stadtarchiv Dessau-Roßlau"],
      ["archive_location", "Bestand", "z. B. Rep. 12"],
      ["call-number", "Signatur", "z. B. Nr. 471"],
      ["date", "Datum / Jahr", "z. B. 1848-05-12 oder 1848"],
      ["author", "Autor (optional)", "Optional"],
    ],
  },
};

function schemaKeyForEntry(entry) {
  if (!entry) return "book";
  const t = String(entry.entry_type || "book").toLowerCase();
  if (t === "manuscript" || t === "unpublished") return "manuscript";
  if (t === "misc") {
    const hasArch = (entry.fields || []).some(([k]) =>
      ["archive", "archive_location", "archive-location", "call-number", "call_number"].includes(
        k.toLowerCase(),
      ),
    );
    if (hasArch) return "manuscript";
  }
  return SOURCE_TYPE_SCHEMAS[t] ? t : "book";
}

function serializeLocal(entryType, key, fields) {
  const realType = entryType === "manuscript" ? "misc" : entryType;
  const cleanFields = fields.filter(([k, v]) => k.trim() && String(v || "").trim());
  if (cleanFields.length === 0) return `@${realType}{${key},\n}\n`;
  const lines = cleanFields.map(
    ([k, v], idx) => `  ${k.trim().toLowerCase()} = {${String(v).trim()}}${idx + 1 < cleanFields.length ? "," : ""}`,
  );
  return `@${realType}{${key},\n${lines.join("\n")}\n}\n`;
}

/**
 * Maximierbarer BibTeX-Editor (Formular ↔ Rohtext, Opt-in-Abruf & Live-CSL-Vorschau, Spec 015).
 */
export function setupSourcesEditorModal({
  api,
  getProjectDir,
  getBibFile,
  getCslStyle,
  getProjectLang,
  onSaveEntry,
  onSaveRaw,
  onDeleteEntry,
  notify,
}) {
  const backdrop = document.getElementById("sources-editor-backdrop");
  const modal = document.getElementById("sources-editor-modal");
  const titleEl = document.getElementById("src-editor-title");
  const modeFormBtn = document.getElementById("src-mode-form");
  const modeRawBtn = document.getElementById("src-mode-raw");
  const btnMax = document.getElementById("src-btn-maximize");
  const btnClose = document.getElementById("src-btn-close");
  const btnDelete = document.getElementById("src-btn-delete");
  const btnCancel = document.getElementById("src-btn-cancel");
  const btnSave = document.getElementById("src-btn-save");
  const paneForm = document.getElementById("src-pane-form");
  const paneRaw = document.getElementById("src-pane-raw");
  const fieldsHost = document.getElementById("src-form-fields");
  const rawInput = document.getElementById("src-raw-input");
  const fetchInput = document.getElementById("src-fetch-input");
  const fetchKind = document.getElementById("src-fetch-kind");
  const btnFetch = document.getElementById("src-btn-fetch");
  const btnPasteBib = document.getElementById("src-btn-paste-bib");
  const fetchStatus = document.getElementById("src-fetch-status");
  const previewBox = document.getElementById("src-csl-preview");

  let mode = "form";
  let isNew = true;
  let originalKey = null;
  let existingKeys = [];
  let schemaKey = "book";
  let keyVal = "";
  let fieldMap = new Map();
  let extraFields = [];
  let previewTimer = null;

  function loadEntryIntoState(entry) {
    schemaKey = schemaKeyForEntry(entry);
    keyVal = entry?.key || "";
    fieldMap = new Map();
    extraFields = [];
    const schema = SOURCE_TYPE_SCHEMAS[schemaKey] || SOURCE_TYPE_SCHEMAS.book;
    const known = new Set(schema.fields.map(([k]) => k.toLowerCase()));
    for (const [k, v] of entry?.fields || []) {
      const lk = k.toLowerCase();
      if (known.has(lk)) {
        fieldMap.set(lk, v);
      } else {
        extraFields.push([k, v]);
      }
    }
  }

  function collectAllFields() {
    const out = [];
    const schema = SOURCE_TYPE_SCHEMAS[schemaKey] || SOURCE_TYPE_SCHEMAS.book;
    for (const [k] of schema.fields) {
      const val = (fieldMap.get(k.toLowerCase()) || "").trim();
      if (val) out.push([k, val]);
    }
    for (const [k, v] of extraFields) {
      const ck = (k || "").trim();
      const cv = (v || "").trim();
      if (ck && cv) out.push([ck, cv]);
    }
    return out;
  }

  function buildCurrentEntry() {
    const realType = schemaKey === "manuscript" ? "misc" : schemaKey;
    return {
      key: keyVal.trim(),
      entry_type: realType,
      fields: collectAllFields(),
      raw_block: "",
      line: 0,
    };
  }

  function schedulePreview() {
    clearTimeout(previewTimer);
    previewTimer = setTimeout(updatePreview, 250);
  }

  async function updatePreview() {
    if (!previewBox) return;
    const raw = mode === "raw"
      ? rawInput?.value || ""
      : serializeLocal(schemaKey, keyVal.trim() || "vorschau", collectAllFields());
    try {
      const res = await api.bibPreviewCsl({
        projectDir: getProjectDir?.() || null,
        cslName: getCslStyle?.() || "stadtarchiv.csl",
        lang: getProjectLang?.() || "de",
        rawBlock: raw,
      });
      if (!res || res.error) {
        previewBox.innerHTML = "";
        const err = document.createElement("div");
        err.className = "field-hint";
        err.textContent = res?.error || "Noch keine Vorschau verfügbar.";
        previewBox.append(err);
        return;
      }
      previewBox.innerHTML = "";
      const row = (label, value, isHtml = false) => {
        const div = document.createElement("div");
        div.className = "src-preview-row";
        const lbl = document.createElement("span");
        lbl.className = "src-preview-label";
        lbl.textContent = label;
        const val = document.createElement("span");
        if (isHtml) val.innerHTML = value || "—";
        else val.textContent = value || "—";
        div.append(lbl, val);
        return div;
      };
      previewBox.append(
        row("Literaturverz.", res.bib_entry_html || res.bib_entry_text, Boolean(res.bib_entry_html)),
        row("Erstbeleg", res.first_citation_text),
        row("Folgebeleg", res.subsequent_citation_text),
      );
    } catch (err) {
      previewBox.textContent = `Vorschau-Fehler: ${err}`;
    }
  }

  function renderForm() {
    if (!fieldsHost) return;
    fieldsHost.innerHTML = "";

    // Quellentyp + Zitierschlüssel
    const topRow = document.createElement("div");
    topRow.className = "src-top-row";

    const typeWrap = document.createElement("label");
    typeWrap.className = "field-label";
    typeWrap.textContent = "Quellentyp";
    const typeSel = document.createElement("select");
    typeSel.className = "field-control";
    for (const [k, def] of Object.entries(SOURCE_TYPE_SCHEMAS)) {
      const opt = document.createElement("option");
      opt.value = k;
      opt.textContent = def.label;
      if (k === schemaKey) opt.selected = true;
      typeSel.append(opt);
    }
    typeSel.addEventListener("change", () => {
      const all = collectAllFields();
      schemaKey = typeSel.value;
      const schema = SOURCE_TYPE_SCHEMAS[schemaKey] || SOURCE_TYPE_SCHEMAS.book;
      const known = new Set(schema.fields.map(([fk]) => fk.toLowerCase()));
      fieldMap = new Map();
      extraFields = [];
      for (const [fk, fv] of all) {
        if (known.has(fk.toLowerCase())) fieldMap.set(fk.toLowerCase(), fv);
        else extraFields.push([fk, fv]);
      }
      renderForm();
      schedulePreview();
    });
    typeWrap.append(typeSel);

    const keyWrap = document.createElement("label");
    keyWrap.className = "field-label";
    keyWrap.textContent = "Zitierschlüssel";
    const keyRow = document.createElement("div");
    keyRow.style.display = "flex";
    keyRow.style.gap = "4px";
    const keyInp = document.createElement("input");
    keyInp.type = "text";
    keyInp.className = "field-control";
    keyInp.placeholder = "z. B. mueller1825";
    keyInp.value = keyVal;
    keyInp.addEventListener("input", () => {
      keyVal = keyInp.value;
      schedulePreview();
    });
    const genBtn = document.createElement("button");
    genBtn.type = "button";
    genBtn.className = "sm-card-btn";
    genBtn.textContent = "Schlüssel";
    genBtn.title = "Kollisionsfreien Schlüssel automatisch erzeugen";
    genBtn.addEventListener("click", async () => {
      const generated = await api.bibGenerateKey({
        author: fieldMap.get("author") || "",
        year: fieldMap.get("year") || fieldMap.get("date") || "",
        title: fieldMap.get("title") || "",
        existingKeys: existingKeys.filter((k) => k !== originalKey),
      });
      keyVal = generated;
      keyInp.value = generated;
      schedulePreview();
    });
    keyRow.append(keyInp, genBtn);
    keyWrap.append(keyRow);

    topRow.append(typeWrap, keyWrap);
    fieldsHost.append(topRow);

    // Schema-Felder (mit prominentem shorttitle direkt unter title!)
    const schema = SOURCE_TYPE_SCHEMAS[schemaKey] || SOURCE_TYPE_SCHEMAS.book;
    for (const [fk, label, placeholder] of schema.fields) {
      const wrap = document.createElement("label");
      wrap.className = fk === "shorttitle" ? "field-label src-shorttitle-field" : "field-label";
      wrap.textContent = label;
      const inp = document.createElement("input");
      inp.type = "text";
      inp.className = "field-control";
      inp.placeholder = placeholder;
      inp.value = fieldMap.get(fk.toLowerCase()) || "";
      inp.addEventListener("input", () => {
        fieldMap.set(fk.toLowerCase(), inp.value);
        schedulePreview();
      });
      wrap.append(inp);
      fieldsHost.append(wrap);
    }

    // Verlustfreie Zusatz-/Sonderfelder
    const details = document.createElement("details");
    details.className = "src-extra-fields";
    if (extraFields.length > 0) details.open = true;
    const sum = document.createElement("summary");
    sum.textContent = `Weitere Felder (${extraFields.length})`;
    details.append(sum);

    extraFields.forEach((pair, idx) => {
      const row = document.createElement("div");
      row.className = "src-extra-row";
      const kInp = document.createElement("input");
      kInp.type = "text";
      kInp.className = "field-control";
      kInp.placeholder = "Feldname";
      kInp.value = pair[0];
      kInp.addEventListener("input", () => {
        extraFields[idx][0] = kInp.value;
        schedulePreview();
      });
      const vInp = document.createElement("input");
      vInp.type = "text";
      vInp.className = "field-control";
      vInp.placeholder = "Wert";
      vInp.value = pair[1];
      vInp.addEventListener("input", () => {
        extraFields[idx][1] = vInp.value;
        schedulePreview();
      });
      const del = document.createElement("button");
      del.type = "button";
      del.className = "sm-card-btn";
      del.textContent = "×";
      del.addEventListener("click", () => {
        extraFields.splice(idx, 1);
        renderForm();
        schedulePreview();
      });
      row.append(kInp, vInp, del);
      details.append(row);
    });

    const addBtn = document.createElement("button");
    addBtn.type = "button";
    addBtn.className = "sm-card-btn";
    addBtn.style.marginTop = "6px";
    addBtn.textContent = "+ Feld";
    addBtn.addEventListener("click", () => {
      extraFields.push(["", ""]);
      renderForm();
    });
    details.append(addBtn);
    fieldsHost.append(details);
  }

  function setMode(next) {
    if (next === mode) return;
    if (next === "raw") {
      rawInput.value = serializeLocal(schemaKey, keyVal.trim() || "neue_quelle", collectAllFields());
    } else if (rawInput?.value.trim()) {
      api.bibImportClipboard(getProjectDir?.() || ".", rawInput.value, getBibFile?.() || null)
        .then((cands) => {
          if (cands?.[0]) {
            loadEntryIntoState({
              key: cands[0].suggested_key,
              entry_type: cands[0].entry_type,
              fields: cands[0].fields,
            });
            renderForm();
          }
        })
        .catch(() => {});
    }
    mode = next;
    modeFormBtn?.classList.toggle("is-active", mode === "form");
    modeRawBtn?.classList.toggle("is-active", mode === "raw");
    if (paneForm) paneForm.hidden = mode !== "form";
    if (paneRaw) paneRaw.hidden = mode !== "raw";
    schedulePreview();
  }

  function close() {
    if (backdrop) backdrop.hidden = true;
    modal?.classList.remove("is-maximized");
  }

  function open({ entry = null, isNew: nextIsNew = true, focusFetch = false, existingKeys: keys = [] } = {}) {
    isNew = nextIsNew;
    originalKey = entry?.key || null;
    existingKeys = keys || [];
    mode = "form";
    modeFormBtn?.classList.add("is-active");
    modeRawBtn?.classList.remove("is-active");
    if (paneForm) paneForm.hidden = false;
    if (paneRaw) paneRaw.hidden = true;
    if (fetchStatus) {
      fetchStatus.hidden = true;
      fetchStatus.textContent = "";
    }
    if (titleEl) {
      titleEl.textContent = isNew ? "Neue Quelle" : `Quelle bearbeiten (@${entry.key})`;
    }
    if (btnDelete) btnDelete.hidden = isNew;
    loadEntryIntoState(entry);
    if (rawInput) {
      rawInput.value = entry?.raw_block || serializeLocal(schemaKey, keyVal || "neue_quelle", collectAllFields());
    }
    renderForm();
    if (backdrop) backdrop.hidden = false;
    updatePreview();
    if (focusFetch && fetchInput) {
      fetchInput.focus();
    }
  }

  btnFetch?.addEventListener("click", async () => {
    const query = (fetchInput?.value || "").trim();
    if (!query) {
      notify?.("Bitte URL, DOI oder ISBN eingeben.", true);
      return;
    }
    const dir = getProjectDir?.();
    if (!dir) return;
    if (fetchStatus) {
      fetchStatus.hidden = false;
      fetchStatus.textContent = "Rufe Metadaten SSRF-sicher ab…";
    }
    btnFetch.disabled = true;
    try {
      const res = await api.bibFetchSource(dir, fetchKind?.value || "auto", query, getBibFile?.() || null);
      loadEntryIntoState(res.entry);
      renderForm();
      if (rawInput) rawInput.value = res.entry.raw_block || "";
      const msgs = [`Übernommen aus ${res.source_label}`];
      if (res.duplicate_of) msgs.push(`Mögliche Dublette zu @${res.duplicate_of} (${res.duplicate_reason})`);
      if (res.warnings?.length) msgs.push(...res.warnings);
      if (fetchStatus) fetchStatus.textContent = msgs.join(" · ");
      updatePreview();
    } catch (err) {
      if (fetchStatus) fetchStatus.textContent = `${err}`;
    } finally {
      btnFetch.disabled = false;
    }
  });

  btnPasteBib?.addEventListener("click", async () => {
    const dir = getProjectDir?.();
    if (!dir) return;
    try {
      const text = await navigator.clipboard.readText();
      if (!text?.trim()) {
        notify?.("Zwischenablage ist leer.", true);
        return;
      }
      const cands = await api.bibImportClipboard(dir, text, getBibFile?.() || null);
      if (cands?.[0]) {
        const c = cands[0];
        loadEntryIntoState({ key: c.suggested_key, entry_type: c.entry_type, fields: c.fields });
        renderForm();
        if (fetchStatus) {
          fetchStatus.hidden = false;
          fetchStatus.textContent = c.duplicate_of
            ? `BibTeX übernommen · Mögliche Dublette zu @${c.duplicate_of}`
            : `BibTeX übernommen (@${c.suggested_key}).`;
        }
        updatePreview();
      }
    } catch (err) {
      notify?.(`BibTeX-Import fehlgeschlagen: ${err}`, true);
    }
  });

  modeFormBtn?.addEventListener("click", () => setMode("form"));
  modeRawBtn?.addEventListener("click", () => setMode("raw"));
  rawInput?.addEventListener("input", () => schedulePreview());
  btnMax?.addEventListener("click", () => modal?.classList.toggle("is-maximized"));
  btnClose?.addEventListener("click", close);
  btnCancel?.addEventListener("click", close);
  backdrop?.addEventListener("mousedown", (e) => {
    if (e.target === backdrop) close();
  });

  btnSave?.addEventListener("click", async () => {
    try {
      if (mode === "raw") {
        await onSaveRaw?.(isNew ? null : originalKey, rawInput?.value || "");
      } else {
        const entry = buildCurrentEntry();
        if (!entry.key) {
          entry.key = await api.bibGenerateKey({
            author: fieldMap.get("author") || "",
            year: fieldMap.get("year") || fieldMap.get("date") || "",
            title: fieldMap.get("title") || "",
            existingKeys: existingKeys.filter((k) => k !== originalKey),
          });
        }
        await onSaveEntry?.(isNew ? null : originalKey, entry);
      }
      close();
    } catch (err) {
      notify?.(`Speichern fehlgeschlagen: ${err}`, true);
    }
  });

  btnDelete?.addEventListener("click", async () => {
    if (!originalKey) return;
    await onDeleteEntry?.(originalKey);
    close();
  });

  return { open, close };
}
