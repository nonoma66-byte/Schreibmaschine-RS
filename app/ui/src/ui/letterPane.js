import {
  deleteWordLetterTemplate,
  extractWordLetterTemplate,
  isTauriRuntime,
  listLetterProfiles,
  listWordLetterTemplates,
  pickWordTemplateFile,
  renderLetterBlindtextPreview,
} from "../api/tauri.js";

const GERMAN_MONTHS = [
  "Januar", "Februar", "März", "April", "Mai", "Juni",
  "Juli", "August", "September", "Oktober", "November", "Dezember",
];

function formatGermanToday() {
  const now = new Date();
  return `${now.getDate()}. ${GERMAN_MONTHS[now.getMonth()]} ${now.getFullYear()}`;
}

/**
 * Briefkopf-Editor (im linken Import-&-Export-Drawer) & Word-Briefvorlagen-Extraktor (Spec 018).
 */
export function setupLetterPane({
  getSelectedPresetId,
  selectPresetById,
  reloadPresets,
  onPersistLetter,
  onOpenProfileModal,
  onOpenBlindtextPreview,
  promptForName,
  notify,
}) {
  const profileSelect = document.getElementById("letter-profile-select");
  const btnManageProfiles = document.getElementById("btn-letter-manage-profiles");
  const fRecipient = document.getElementById("letter-recipient");
  const fDate = document.getElementById("letter-date");
  const btnToday = document.getElementById("btn-letter-today");
  const fSubject = document.getElementById("letter-subject");
  const fYourRef = document.getElementById("letter-your-ref");
  const fOurRef = document.getElementById("letter-our-ref");
  const fAttachments = document.getElementById("letter-attachments");
  const fWindowGuide = document.getElementById("letter-window-guide");
  const btnSaveHead = document.getElementById("btn-letter-save");
  const btnQuickPreview = document.getElementById("btn-letter-blindtext-preview");
  const btnQuickExtract = document.getElementById("btn-letter-extract-quick");

  const btnExtractWord = document.getElementById("btn-extract-word-template");
  const extractResultEl = document.getElementById("word-extract-result");
  const tplListEl = document.getElementById("word-templates-list");

  let profiles = [];
  let pendingProfileId = "";

  function populateProfiles(list, keepId = "") {
    profiles = Array.isArray(list) ? list : [];
    if (!profileSelect) return;
    const prev = keepId || pendingProfileId || profileSelect.value || "";
    profileSelect.innerHTML = "";
    const emptyOpt = document.createElement("option");
    emptyOpt.value = "";
    emptyOpt.textContent = "(Kein Absender-Profil)";
    profileSelect.appendChild(emptyOpt);

    for (const p of profiles) {
      const opt = document.createElement("option");
      opt.value = p.id;
      opt.textContent = p.label || p.name || p.id;
      profileSelect.appendChild(opt);
    }

    if (prev && profiles.some((p) => p.id === prev)) {
      profileSelect.value = prev;
      pendingProfileId = "";
    } else if (prev) {
      pendingProfileId = prev;
      profileSelect.value = "";
    } else {
      profileSelect.value = "";
    }
  }

  async function refreshProfiles(keepId = "") {
    if (!isTauriRuntime()) {
      populateProfiles([], keepId);
      return;
    }
    try {
      const list = await listLetterProfiles();
      populateProfiles(list, keepId);
    } catch (err) {
      notify?.(`Absender-Profile konnten nicht geladen werden: ${err}`, true);
    }
  }

  function collectLetterMeta() {
    return {
      profile_id: profileSelect?.value || "",
      recipient: fRecipient?.value || "",
      date: fDate?.value || "",
      subject: fSubject?.value || "",
      your_ref: fYourRef?.value || "",
      our_ref: fOurRef?.value || "",
      attachments: fAttachments?.value || "",
      show_window_guide: Boolean(fWindowGuide?.checked),
    };
  }

  function applyLetterMeta(meta) {
    const m = meta || {};
    if (profileSelect) {
      const id = m.profile_id || "";
      if (!id || profiles.some((p) => p.id === id)) {
        profileSelect.value = id;
        pendingProfileId = "";
      } else {
        pendingProfileId = id;
        profileSelect.value = "";
      }
    }
    if (fRecipient) fRecipient.value = m.recipient || "";
    if (fDate) fDate.value = m.date || "";
    if (fSubject) fSubject.value = m.subject || "";
    if (fYourRef) fYourRef.value = m.your_ref || "";
    if (fOurRef) fOurRef.value = m.our_ref || "";
    if (fAttachments) fAttachments.value = m.attachments || "";
    if (fWindowGuide) fWindowGuide.checked = Boolean(m.show_window_guide);
  }

  function resetLetterMeta() {
    applyLetterMeta(null);
  }

  async function openBlindtextForPreset(presetId) {
    if (!isTauriRuntime()) {
      notify?.("Die Blindtext-Sichtprobe ist nur in der Desktop-App verfügbar.", true);
      return;
    }
    const targetPreset = presetId || getSelectedPresetId?.() || "brief_din5008";
    const profileId = profileSelect?.value || null;
    const dinForm = document.getElementById("opt-din-form")?.value || "B";
    const foldMarks = document.getElementById("opt-din-fold-marks")?.checked !== false;
    await onOpenBlindtextPreview?.({
      presetId: targetPreset,
      customTitle: "Brief-Sichtprobe (Blindtext)",
      customFetch: () =>
        renderLetterBlindtextPreview({
          preset_id: targetPreset,
          profile_id: profileId,
          din5008_form: dinForm,
          din5008_fold_marks: foldMarks,
          show_window_guide: true,
        }),
    });
  }

  async function refreshWordTemplates() {
    if (!tplListEl) return;
    if (!isTauriRuntime()) {
      tplListEl.innerHTML = "";
      return;
    }
    try {
      const list = await listWordLetterTemplates();
      tplListEl.innerHTML = "";
      if (!list.length) {
        const empty = document.createElement("div");
        empty.className = "field-hint";
        empty.textContent = "Noch keine eigenen Word-Briefvorlagen extrahiert.";
        tplListEl.appendChild(empty);
        return;
      }

      for (const tpl of list) {
        const row = document.createElement("div");
        row.className = "word-tpl-row";

        const meta = document.createElement("div");
        meta.className = "word-tpl-meta";
        const title = document.createElement("div");
        title.className = "word-tpl-title";
        title.textContent = tpl.name;
        const sub = document.createElement("div");
        sub.className = "word-tpl-sub";
        sub.textContent = `${tpl.media_count} Grafik(en) · ${tpl.slug}`;
        meta.append(title, sub);

        const actions = document.createElement("div");
        actions.className = "word-tpl-actions";

        const btnUse = document.createElement("button");
        btnUse.type = "button";
        btnUse.className = "sm-card-btn";
        btnUse.textContent = "Nutzen";
        btnUse.title = "Dieses Preset im Export-Tab auswählen";
        btnUse.addEventListener("click", () => {
          selectPresetById?.(tpl.preset_id);
          notify?.(`Briefvorlage „${tpl.name}“ ausgewählt.`);
        });

        const btnPrev = document.createElement("button");
        btnPrev.type = "button";
        btnPrev.className = "sm-card-btn";
        btnPrev.textContent = "F5";
        btnPrev.title = "Blindtext-Sichtprobe in F5 öffnen";
        btnPrev.addEventListener("click", () => openBlindtextForPreset(tpl.preset_id));

        const btnDel = document.createElement("button");
        btnDel.type = "button";
        btnDel.className = "sm-card-btn";
        btnDel.textContent = "×";
        btnDel.title = "Vorlage löschen";
        btnDel.addEventListener("click", async () => {
          try {
            await deleteWordLetterTemplate(tpl.slug);
            await reloadPresets?.();
            await refreshWordTemplates();
            notify?.(`Briefvorlage „${tpl.name}“ gelöscht.`);
          } catch (err) {
            notify?.(`Löschen fehlgeschlagen: ${err}`, true);
          }
        });

        actions.append(btnUse, btnPrev, btnDel);
        row.append(meta, actions);
        tplListEl.appendChild(row);
      }
    } catch (err) {
      notify?.(`Word-Vorlagen konnten nicht geladen werden: ${err}`, true);
    }
  }

  async function runWordExtract() {
    if (!isTauriRuntime()) {
      notify?.("Der Word-Briefvorlagen-Extraktor ist nur in der Desktop-App verfügbar.", true);
      return;
    }
    const filePath = await pickWordTemplateFile();
    if (!filePath) return;

    const baseName = filePath.split(/[\\/]/).pop().replace(/\.(dotx|docx)$/i, "");
    let chosenName = baseName;
    if (promptForName) {
      const entered = await promptForName(baseName);
      if (entered === null) return;
      chosenName = entered.trim() || baseName;
    }

    try {
      const info = await extractWordLetterTemplate(filePath, chosenName);
      await reloadPresets?.(info.preset_id);
      await refreshWordTemplates();

      if (extractResultEl) {
        extractResultEl.hidden = false;
        extractResultEl.innerHTML = "";
        const summary = document.createElement("div");
        summary.className = "field-hint";
        summary.textContent =
          `Extrahiert: ${info.name} · Form ${info.din5008_form} · ` +
          `${info.font_name || "Sans"} ${info.font_size_pt} pt · ` +
          `${info.media_files.length} Grafik(en)`;
        extractResultEl.appendChild(summary);

        if (info.warnings?.length) {
          const warnEl = document.createElement("div");
          warnEl.className = "word-extract-warn";
          warnEl.textContent = info.warnings.join(" ");
          extractResultEl.appendChild(warnEl);
        }

        const btnSample = document.createElement("button");
        btnSample.type = "button";
        btnSample.className = "btn btn-primary sm-btn btn-full";
        btnSample.style.marginTop = "6px";
        btnSample.textContent = "Blindtext-Sichtprobe in F5 öffnen";
        btnSample.addEventListener("click", () => openBlindtextForPreset(info.preset_id));
        extractResultEl.appendChild(btnSample);
      }

      notify?.(`Word-Briefvorlage „${info.name}“ extrahiert.`);
    } catch (err) {
      notify?.(`Extraktion fehlgeschlagen: ${err}`, true);
    }
  }

  btnToday?.addEventListener("click", () => {
    if (fDate) fDate.value = formatGermanToday();
  });
  btnManageProfiles?.addEventListener("click", () => {
    onOpenProfileModal?.(profileSelect?.value || "");
  });
  btnSaveHead?.addEventListener("click", () => onPersistLetter?.());
  btnQuickPreview?.addEventListener("click", () => openBlindtextForPreset());
  btnQuickExtract?.addEventListener("click", runWordExtract);
  btnExtractWord?.addEventListener("click", runWordExtract);

  return {
    refreshProfiles,
    populateProfiles,
    refreshWordTemplates,
    collectLetterMeta,
    applyLetterMeta,
    resetLetterMeta,
    openBlindtextForPreset,
    runWordExtract,
  };
}
