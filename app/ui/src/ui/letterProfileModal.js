import {
  deleteLetterProfile,
  duplicateLetterProfile,
  isTauriRuntime,
  listLetterProfiles,
  pickLetterAssetFile,
  saveLetterProfile,
} from "../api/tauri.js";

function emptyProfile() {
  return {
    id: "",
    label: "",
    name: "",
    return_address: "",
    sender_block: "",
    phone: "",
    email: "",
    bank: "",
    logo: "",
    signature: "",
    footer_columns: ["", "", ""],
  };
}

/**
 * Dialog zur Verwaltung wiederverwendbarer Absender-/Fußzeilen-Profile (`brief_profile.toml`, Spec 018).
 */
export function setupLetterProfileModal({ onProfilesChanged, notify }) {
  const backdrop = document.getElementById("letter-profile-modal-backdrop");
  if (!backdrop) {
    return {
      isOpen: () => false,
      open: async () => {},
      close: () => {},
    };
  }

  const listEl = document.getElementById("lp-list");
  const btnClose = document.getElementById("lp-btn-close");
  const btnCancel = document.getElementById("lp-btn-cancel");
  const btnNew = document.getElementById("lp-btn-new");
  const btnDup = document.getElementById("lp-btn-dup");
  const btnDel = document.getElementById("lp-btn-del");
  const btnSave = document.getElementById("lp-btn-save");
  const btnPickLogo = document.getElementById("lp-btn-pick-logo");
  const btnPickSig = document.getElementById("lp-btn-pick-sig");

  const fId = document.getElementById("lp-id");
  const fLabel = document.getElementById("lp-label");
  const fName = document.getElementById("lp-name");
  const fReturn = document.getElementById("lp-return");
  const fSender = document.getElementById("lp-sender");
  const fPhone = document.getElementById("lp-phone");
  const fEmail = document.getElementById("lp-email");
  const fBank = document.getElementById("lp-bank");
  const fLogo = document.getElementById("lp-logo");
  const fSig = document.getElementById("lp-signature");
  const fFoot1 = document.getElementById("lp-footer-1");
  const fFoot2 = document.getElementById("lp-footer-2");
  const fFoot3 = document.getElementById("lp-footer-3");

  let profiles = [];
  let selectedId = "";

  function fillForm(p) {
    const prof = p || emptyProfile();
    const cols = Array.isArray(prof.footer_columns) ? prof.footer_columns : [];
    fId.value = prof.id || "";
    fLabel.value = prof.label || "";
    fName.value = prof.name || "";
    fReturn.value = prof.return_address || "";
    fSender.value = prof.sender_block || "";
    fPhone.value = prof.phone || "";
    fEmail.value = prof.email || "";
    fBank.value = prof.bank || "";
    fLogo.value = prof.logo || "";
    fSig.value = prof.signature || "";
    fFoot1.value = cols[0] || "";
    fFoot2.value = cols[1] || "";
    fFoot3.value = cols[2] || "";
    const hasExisting = Boolean(prof.id && profiles.some((x) => x.id === prof.id));
    btnDup.disabled = !hasExisting;
    btnDel.disabled = !hasExisting;
  }

  function readForm() {
    const cols = [fFoot1.value, fFoot2.value, fFoot3.value];
    while (cols.length > 0 && !cols[cols.length - 1].trim()) {
      cols.pop();
    }
    return {
      id: fId.value.trim(),
      label: fLabel.value.trim(),
      name: fName.value.trim(),
      return_address: fReturn.value.trim(),
      sender_block: fSender.value,
      phone: fPhone.value.trim(),
      email: fEmail.value.trim(),
      bank: fBank.value.trim(),
      logo: fLogo.value.trim(),
      signature: fSig.value.trim(),
      footer_columns: cols,
    };
  }

  function renderList() {
    listEl.innerHTML = "";
    if (!profiles.length) {
      const empty = document.createElement("div");
      empty.className = "field-hint";
      empty.textContent = "Noch keine Profile angelegt. Rechts ausfüllen und speichern.";
      listEl.appendChild(empty);
      return;
    }
    for (const p of profiles) {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = `lp-item${p.id === selectedId ? " is-active" : ""}`;
      btn.textContent = p.label || p.name || p.id;
      btn.title = p.id;
      btn.addEventListener("click", () => {
        selectedId = p.id;
        fillForm(p);
        renderList();
      });
      listEl.appendChild(btn);
    }
  }

  async function refresh(preferId = "") {
    if (!isTauriRuntime()) {
      profiles = [];
      selectedId = "";
      fillForm(emptyProfile());
      renderList();
      return;
    }
    try {
      profiles = await listLetterProfiles();
    } catch (err) {
      notify?.(`Absender-Profile konnten nicht geladen werden: ${err}`, true);
      profiles = [];
    }
    if (preferId && profiles.some((p) => p.id === preferId)) {
      selectedId = preferId;
    } else if (!profiles.some((p) => p.id === selectedId)) {
      selectedId = profiles[0]?.id || "";
    }
    fillForm(profiles.find((p) => p.id === selectedId) || emptyProfile());
    renderList();
  }

  async function open(initialProfileId = "") {
    backdrop.hidden = false;
    await refresh(initialProfileId);
    fLabel.focus();
  }

  function close() {
    backdrop.hidden = true;
  }

  btnClose?.addEventListener("click", close);
  btnCancel?.addEventListener("click", close);
  backdrop.addEventListener("click", (e) => {
    if (e.target === backdrop) close();
  });

  btnNew?.addEventListener("click", () => {
    selectedId = "";
    fillForm(emptyProfile());
    renderList();
    fLabel.focus();
  });

  btnSave?.addEventListener("click", async () => {
    if (!isTauriRuntime()) return;
    const payload = readForm();
    if (!payload.label && !payload.name) {
      notify?.("Bitte mindestens eine Bezeichnung oder einen Namen eingeben.", true);
      fLabel.focus();
      return;
    }
    try {
      const updated = await saveLetterProfile(payload);
      profiles = updated;
      const saved =
        updated.find((p) => payload.id && p.id === payload.id) ||
        updated.find((p) => p.label === (payload.label || payload.name)) ||
        updated[updated.length - 1];
      selectedId = saved?.id || "";
      fillForm(saved || emptyProfile());
      renderList();
      onProfilesChanged?.(profiles, selectedId);
      notify?.("Absender-Profil in brief_profile.toml gespeichert.");
    } catch (err) {
      notify?.(`Speichern fehlgeschlagen: ${err}`, true);
    }
  });

  btnDup?.addEventListener("click", async () => {
    if (!isTauriRuntime() || !selectedId) return;
    try {
      const res = await duplicateLetterProfile(selectedId);
      profiles = res.profiles || [];
      selectedId = res.profile?.id || "";
      fillForm(res.profile || emptyProfile());
      renderList();
      onProfilesChanged?.(profiles, selectedId);
      notify?.("Absender-Profil dupliziert.");
    } catch (err) {
      notify?.(`Duplizieren fehlgeschlagen: ${err}`, true);
    }
  });

  btnDel?.addEventListener("click", async () => {
    if (!isTauriRuntime() || !selectedId) return;
    try {
      profiles = await deleteLetterProfile(selectedId);
      selectedId = profiles[0]?.id || "";
      fillForm(profiles.find((p) => p.id === selectedId) || emptyProfile());
      renderList();
      onProfilesChanged?.(profiles, selectedId);
      notify?.("Absender-Profil gelöscht.");
    } catch (err) {
      notify?.(`Löschen fehlgeschlagen: ${err}`, true);
    }
  });

  btnPickLogo?.addEventListener("click", async () => {
    const picked = await pickLetterAssetFile("Logo wählen");
    if (picked) fLogo.value = picked;
  });
  btnPickSig?.addEventListener("click", async () => {
    const picked = await pickLetterAssetFile("Unterschriftsbild wählen");
    if (picked) fSig.value = picked;
  });

  window.addEventListener("keydown", (e) => {
    if (!backdrop.hidden && e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      close();
    }
  }, { capture: true });

  return {
    isOpen: () => !backdrop.hidden,
    open,
    close,
  };
}
