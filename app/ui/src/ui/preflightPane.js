/**
 * Einheitlicher Druck-Preflight & Übergabe-Paket „Verpacken“ (.zip)
 * als Sub-Tab im linken Import-&-Export-Drawer (Spec 017).
 */

export function setupPreflightPane({
  isTauriRuntime,
  getProject,
  getPresetId,
  getOverrides,
  getActiveFile,
  getActiveContent,
  getExportOptions,
  runPreflightFn,
  createPrintPackageFn,
  pickSaveZip,
  promptModal,
  onJumpToFinding,
  notify,
}) {
  const bannerEl = document.getElementById("pf-banner");
  const listEl = document.getElementById("pf-findings");
  const imagesEl = document.getElementById("pf-images");
  const runBtn = document.getElementById("pf-btn-run");
  const packBtn = document.getElementById("pf-btn-package");
  const filterBtns = [...document.querySelectorAll("[data-pf-filter]")];

  let lastReport = null;
  let activeFilter = "all";

  function render() {
    if (!bannerEl || !listEl || !imagesEl) return;
    if (!lastReport) {
      bannerEl.className = "pf-banner";
      bannerEl.textContent = "Noch keine Prüfung ausgeführt.";
      listEl.innerHTML = "";
      imagesEl.innerHTML = "";
      return;
    }

    const labels = {
      green: "Druckbereit (Grün)",
      yellow: "Hinweise / Warnungen (Gelb)",
      red: "Blocker vorhanden (Rot)",
    };
    bannerEl.className = `pf-banner is-${lastReport.status}`;
    bannerEl.textContent = `${labels[lastReport.status] || lastReport.status} — ${lastReport.blockers} Blocker · ${lastReport.warnings} Warn. · ${lastReport.infos} Hinw.`;

    listEl.innerHTML = "";
    const filtered = (lastReport.findings || []).filter((f) => {
      if (activeFilter === "all") return true;
      return f.severity === activeFilter;
    });

    if (filtered.length === 0) {
      const empty = document.createElement("div");
      empty.className = "field-hint";
      empty.textContent = "Keine Befunde in diesem Filter.";
      listEl.append(empty);
    } else {
      for (const f of filtered) {
        const li = document.createElement("li");
        li.className = `pf-item is-${f.severity}`;

        const head = document.createElement("div");
        head.className = "pf-item-head";
        const msg = document.createElement("span");
        msg.className = "pf-item-msg";
        msg.textContent = f.message;
        head.append(msg);

        if (f.file) {
          const jumpBtn = document.createElement("button");
          jumpBtn.type = "button";
          jumpBtn.className = "sm-card-btn";
          jumpBtn.textContent = "→ Springen";
          jumpBtn.addEventListener("click", () => onJumpToFinding?.(f));
          head.append(jumpBtn);
        }

        li.append(head);
        if (f.file || f.line || f.detail) {
          const sub = document.createElement("div");
          sub.className = "pf-item-sub";
          const parts = [];
          if (f.file) parts.push(f.line ? `${f.file}:${f.line}` : f.file);
          if (f.detail) parts.push(f.detail);
          sub.textContent = parts.join(" — ");
          li.append(sub);
        }
        listEl.append(li);
      }
    }

    imagesEl.innerHTML = "";
    const imgs = lastReport.images || [];
    if (imgs.length > 0) {
      const title = document.createElement("div");
      title.className = "section-label";
      title.style.marginTop = "8px";
      title.textContent = `Bild-Auflösungen (${imgs.length})`;
      imagesEl.append(title);
      for (const img of imgs) {
        const row = document.createElement("div");
        row.className = `pf-img-row is-${img.status}`;
        row.textContent = `${img.rel_path}: ${img.effective_dpi} DPI (${img.pixel_width}×${img.pixel_height} px, ${img.print_width_mm} mm)`;
        imagesEl.append(row);
      }
    }
  }

  async function run() {
    if (!isTauriRuntime()) {
      notify?.("Preflight ist nur in der Desktop-App verfügbar.", true);
      return null;
    }
    const project = getProject?.();
    if (!project?.manifest_path) {
      notify?.("Bitte zuerst ein Projekt öffnen, um den Preflight auszuführen.", true);
      return null;
    }
    if (runBtn) {
      runBtn.disabled = true;
      runBtn.textContent = "Prüfe…";
    }
    try {
      lastReport = await runPreflightFn(
        project.manifest_path,
        getPresetId?.() || "artikel_a4",
        getOverrides?.() || {},
        getActiveFile?.() || null,
        getActiveContent?.() ?? null,
      );
      render();
      return lastReport;
    } catch (err) {
      notify?.(`Preflight fehlgeschlagen: ${err}`, true);
      return null;
    } finally {
      if (runBtn) {
        runBtn.disabled = false;
        runBtn.textContent = "Preflight starten";
      }
    }
  }

  async function packageProject() {
    if (!isTauriRuntime()) {
      notify?.("Verpacken ist nur in der Desktop-App verfügbar.", true);
      return;
    }
    const project = getProject?.();
    if (!project?.manifest_path) {
      notify?.("Bitte zuerst ein Projekt öffnen.", true);
      return;
    }
    const report = lastReport || (await run());
    if (!report) return;

    if (report.blockers > 0 && promptModal?.confirmAction) {
      const proceed = await promptModal.confirmAction({
        title: "Blocker im Preflight",
        message: `Es gibt ${report.blockers} Blocker (z. B. niedrige DPI, fehlende Dateien oder offene rote Notizen). Trotzdem als Druckpaket (.zip) verpacken?`,
        confirmLabel: "Trotzdem verpacken",
        danger: true,
      });
      if (!proceed) return;
    }

    if (promptModal?.confirmAction) {
      const confirmed = await promptModal.confirmAction({
        title: "Schriftarten & Lizenzhinweis",
        message:
          "Schriftarten unterliegen dem Urheber- und Lizenzrecht und dürfen nur mit gültiger, passender Lizenz weitergegeben werden (inkl. PDF-Einbettung). Systemschriften werden nicht als Einzeldateien ins Druckpaket kopiert; bei projektlokalen Schriften unter fonts/ prüfe bitte die jeweiligen Lizenzbedingungen.",
        confirmLabel: "Verstanden & verpacken",
      });
      if (!confirmed) return;
    }

    const safeName = (project.meta?.title || "projekt").replace(/[^\p{L}\p{N}_-]+/gu, "_");
    const targetZip = await pickSaveZip(`${safeName}_Druckpaket.zip`);
    if (!targetZip) return;

    if (packBtn) {
      packBtn.disabled = true;
      packBtn.textContent = "Verpacke…";
    }
    try {
      const opts = getExportOptions?.() || {};
      const summary = await createPrintPackageFn({
        manifestPath: project.manifest_path,
        presetId: getPresetId?.() || "artikel_a4",
        overrides: getOverrides?.() || {},
        targetZip,
        includeFrontmatter: opts.includeFrontmatter !== false,
        gsProfile: opts.gsProfile || "standard",
        iccProfilePath: opts.iccProfilePath || null,
      });
      notify?.(`Druckpaket erstellt (${summary.file_count} Dateien inkl. PREFLIGHT_BERICHT.txt).`);
    } catch (err) {
      notify?.(`Verpacken fehlgeschlagen: ${err}`, true);
    } finally {
      if (packBtn) {
        packBtn.disabled = false;
        packBtn.textContent = "Verpacken (.zip)…";
      }
    }
  }

  for (const btn of filterBtns) {
    btn.addEventListener("click", () => {
      activeFilter = btn.dataset.pfFilter || "all";
      filterBtns.forEach((b) => b.classList.toggle("is-active", b === btn));
      render();
    });
  }
  runBtn?.addEventListener("click", run);
  packBtn?.addEventListener("click", packageProject);

  return {
    run,
    packageProject,
    getReport: () => lastReport,
    render,
  };
}
