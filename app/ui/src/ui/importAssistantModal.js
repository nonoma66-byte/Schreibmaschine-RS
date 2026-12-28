/**
 * Schlanker Import-Struktur-Assistent (Spec 017 §5.2).
 * Repariert ausgewählte Import-Altlasten in einem einzigen Strg+Z-Schritt
 * und verweist für Literatur-Fußnoten direkt auf den 3-Schritt-Assistenten (Spec 015).
 */

export function setupImportAssistantModal({
  getDocumentText,
  applyDocumentText,
  analyzeImportTextFn,
  fixImportTextFn,
  openBibAssistant,
  notify,
}) {
  const backdrop = document.getElementById("import-assistant-backdrop");
  const listEl = document.getElementById("imp-ass-list");
  const bibHintEl = document.getElementById("imp-ass-bib-hint");
  const btnFix = document.getElementById("imp-ass-btn-fix");
  const btnBib = document.getElementById("imp-ass-btn-bib");
  const btnClose = document.getElementById("imp-ass-btn-close");
  const btnCancel = document.getElementById("imp-ass-btn-cancel");

  let issues = [];

  function close() {
    if (backdrop) backdrop.hidden = true;
  }

  async function refresh() {
    if (!listEl) return;
    listEl.innerHTML = "";
    const text = getDocumentText?.() || "";
    try {
      const analysis = await analyzeImportTextFn(text, "de-standard");
      issues = analysis?.issues || [];
      if (bibHintEl) {
        bibHintEl.hidden = !analysis?.has_manual_bib;
      }
      if (issues.length === 0) {
        const ok = document.createElement("div");
        ok.className = "field-hint";
        ok.textContent = "Keine Struktur-Altlasten erkannt — Dokument sieht sauber aus.";
        listEl.append(ok);
        if (btnFix) btnFix.disabled = true;
        return;
      }
      if (btnFix) btnFix.disabled = false;
      for (const issue of issues) {
        const label = document.createElement("label");
        label.className = "check-row imp-ass-row";
        const chk = document.createElement("input");
        chk.type = "checkbox";
        chk.checked = true;
        chk.dataset.issueKind = issue.kind;
        const txt = document.createElement("span");
        txt.textContent = issue.sample_line
          ? `${issue.description} (z. B. Zeile ${issue.sample_line})`
          : issue.description;
        label.append(chk, txt);
        listEl.append(label);
      }
    } catch (err) {
      notify?.(`Import-Analyse fehlgeschlagen: ${err}`, true);
    }
  }

  async function open() {
    if (!backdrop) return;
    backdrop.hidden = false;
    await refresh();
  }

  async function applyFixes() {
    const selected = [...(listEl?.querySelectorAll("input[data-issue-kind]:checked") || [])].map(
      (el) => el.dataset.issueKind,
    );
    if (selected.length === 0) {
      notify?.("Bitte mindestens einen Punkt auswählen.");
      return;
    }
    const text = getDocumentText?.() || "";
    try {
      const fixed = await fixImportTextFn(text, selected, "de-standard");
      applyDocumentText?.(fixed);
      notify?.("Import-Struktur bereinigt (Strg+Z zum Rückgängigmachen).");
      await refresh();
    } catch (err) {
      notify?.(`Bereinigung fehlgeschlagen: ${err}`, true);
    }
  }

  btnClose?.addEventListener("click", close);
  btnCancel?.addEventListener("click", close);
  btnFix?.addEventListener("click", applyFixes);
  btnBib?.addEventListener("click", () => {
    close();
    openBibAssistant?.();
  });

  window.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && backdrop && !backdrop.hidden) {
      e.preventDefault();
      close();
    }
  });

  return { open, close, refresh };
}
