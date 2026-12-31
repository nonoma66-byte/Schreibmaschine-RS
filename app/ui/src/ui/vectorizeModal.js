import { convertFileSrc } from "@tauri-apps/api/core";

function slugifyName(raw, fallback = "grafik") {
  const s = String(raw || "")
    .toLowerCase()
    .replace(/\.[a-z0-9]+$/i, "")
    .replace(/ä/g, "ae")
    .replace(/ö/g, "oe")
    .replace(/ü/g, "ue")
    .replace(/ß/g, "ss")
    .replace(/[^a-z0-9_-]+/g, "_")
    .replace(/^_+|_+$/g, "");
  return s || fallback;
}

function formatKb(bytes) {
  const n = Number(bytes) || 0;
  if (n < 1024) return `${n} B`;
  return `${(n / 1024).toFixed(1).replace(".", ",")} KB`;
}

function fileBasename(path) {
  return String(path || "").replace(/\\/g, "/").split("/").pop() || "";
}

function isSupportedRaster(path) {
  return /\.(png|jpe?g|webp)$/i.test(String(path || ""));
}

/**
 * Overlay-Modal für die eingebaute Rust-Vektor-Werkstatt (`vtracer`, Spec 023).
 */
export function createVectorizeModal({
  getProjectDir,
  getActiveSetzkastenId,
  vectorizePreview,
  vectorizeSave,
  pickRasterImage,
  insertAtCursor,
  onSaved,
  showToast,
}) {
  const backdrop = document.getElementById("vectorize-modal-backdrop");
  if (!backdrop) return null;

  const btnClose = document.getElementById("vec-btn-close");
  const btnPick = document.getElementById("vec-btn-pick");
  const dropzone = document.getElementById("vec-dropzone");
  const fileLabel = document.getElementById("vec-file-label");
  const photoHint = document.getElementById("vec-photo-hint");
  const sizeInfo = document.getElementById("vec-size-info");

  const modeEl = document.getElementById("vec-mode");
  const thresholdEl = document.getElementById("vec-threshold");
  const thresholdVal = document.getElementById("vec-threshold-val");
  const speckleEl = document.getElementById("vec-speckle");
  const speckleVal = document.getElementById("vec-speckle-val");
  const simplifyEl = document.getElementById("vec-simplify");
  const simplifyVal = document.getElementById("vec-simplify-val");
  const maxColorsEl = document.getElementById("vec-max-colors");
  const maxColorsVal = document.getElementById("vec-max-colors-val");
  const maxColorsRow = document.getElementById("vec-max-colors-row");
  const primaryEl = document.getElementById("vec-primary");
  const accentEl = document.getElementById("vec-accent");
  const accentRow = document.getElementById("vec-accent-row");
  const adaptiveEl = document.getElementById("vec-adaptive");
  const adaptiveRow = document.getElementById("vec-adaptive-row");
  const currentColorEl = document.getElementById("vec-current-color");
  const currentColorRow = document.getElementById("vec-current-color-row");
  const removeBgEl = document.getElementById("vec-remove-bg");
  const removeBgRow = document.getElementById("vec-remove-bg-row");
  const darkToggle = document.getElementById("vec-dark-toggle");

  const origBox = document.getElementById("vec-orig-box");
  const origImg = document.getElementById("vec-orig-img");
  const origEmpty = document.getElementById("vec-orig-empty");
  const svgPreview = document.getElementById("vec-svg-preview");

  const nameEl = document.getElementById("vec-name");
  const btnSaveImage = document.getElementById("vec-btn-save-image");
  const btnSaveScene = document.getElementById("vec-btn-save-scene");
  const btnSaveSignature = document.getElementById("vec-btn-save-signature");

  let sourcePath = "";
  let previewTimer = null;
  let previewSeq = 0;
  let lastSvg = "";
  let unlistenDrop = null;

  function isOpen() {
    return !backdrop.hidden;
  }

  function updateControlVisibility() {
    const mode = modeEl?.value || "bw";
    if (adaptiveRow) adaptiveRow.hidden = mode !== "bw";
    if (accentRow) accentRow.hidden = mode !== "duotone";
    if (maxColorsRow) maxColorsRow.hidden = mode !== "color";
    if (removeBgRow) removeBgRow.hidden = mode !== "color";
    if (currentColorRow) currentColorRow.hidden = mode === "color";
  }

  function readOptions() {
    return {
      mode: modeEl?.value || "bw",
      threshold: parseInt(thresholdEl?.value || "185", 10) || 185,
      adaptive: Boolean(adaptiveEl?.checked),
      filter_speckle: parseInt(speckleEl?.value || "4", 10) || 0,
      simplify: parseFloat(simplifyEl?.value || "1.2") || 0,
      max_colors: parseInt(maxColorsEl?.value || "6", 10) || 6,
      primary_color: primaryEl?.value || "#1f1f1f",
      accent_color: accentEl?.value || "#8b2626",
      use_current_color: Boolean(currentColorEl?.checked),
      remove_background: Boolean(removeBgEl?.checked),
    };
  }

  function setSaveEnabled(enabled) {
    if (btnSaveImage) btnSaveImage.disabled = !enabled;
    if (btnSaveScene) btnSaveScene.disabled = !enabled;
    if (btnSaveSignature) btnSaveSignature.disabled = !enabled;
  }

  function updateDarkModePreview() {
    const dark = Boolean(darkToggle?.checked);
    svgPreview?.classList.toggle("is-dark-preview", dark);
    origBox?.classList.toggle("is-dark-preview", dark);
  }

  function setSourcePath(path) {
    if (!path) return;
    if (!isSupportedRaster(path)) {
      showToast?.("Bitte eine PNG-, JPG- oder WebP-Datei wählen.", true);
      return;
    }
    sourcePath = path;
    const base = fileBasename(path);
    if (fileLabel) fileLabel.textContent = base;
    if (nameEl && !nameEl.value.trim()) {
      nameEl.value = slugifyName(base, "ornament");
    }
    if (origImg) {
      try {
        origImg.src = typeof convertFileSrc === "function" ? convertFileSrc(path) : path;
        origImg.hidden = false;
        if (origEmpty) origEmpty.hidden = true;
      } catch {
        origImg.hidden = true;
        if (origEmpty) origEmpty.hidden = false;
      }
    }
    schedulePreview(0);
  }

  function schedulePreview(delay = 220) {
    if (!sourcePath) return;
    if (previewTimer) clearTimeout(previewTimer);
    previewTimer = setTimeout(() => {
      previewTimer = null;
      runPreview();
    }, delay);
  }

  async function runPreview() {
    if (!sourcePath) return;
    const seq = ++previewSeq;
    if (sizeInfo) sizeInfo.textContent = "Vektorisiere…";
    try {
      const res = await vectorizePreview(sourcePath, readOptions());
      if (seq !== previewSeq) return;
      lastSvg = res?.svg || "";
      if (svgPreview) {
        if (lastSvg.trim().startsWith("<svg")) {
          svgPreview.innerHTML = lastSvg;
        } else {
          svgPreview.innerHTML = '<span class="field-hint">Keine Pfade erkannt.</span>';
        }
      }
      if (photoHint) photoHint.hidden = !res?.looks_like_photo;
      if (sizeInfo) {
        const orig = Number(res?.original_bytes || 0);
        const svg = Number(res?.svg_bytes || 0);
        const pct = orig > 0 ? Math.round(((svg - orig) / orig) * 100) : 0;
        const sign = pct > 0 ? `+${pct}%` : `${pct}%`;
        const scaled = res?.was_downscaled ? " · skaliert" : "";
        sizeInfo.textContent = `Original: ${formatKb(orig)} → SVG: ${formatKb(svg)} (${sign}) · ${res?.width || 0}×${res?.height || 0}px${scaled}`;
      }
      setSaveEnabled(Boolean(lastSvg.trim().startsWith("<svg")));
    } catch (err) {
      if (seq !== previewSeq) return;
      lastSvg = "";
      setSaveEnabled(false);
      if (svgPreview) svgPreview.innerHTML = '<span class="field-hint">Fehler bei der Vorschau.</span>';
      if (sizeInfo) sizeInfo.textContent = String(err);
      showToast?.(`Vektorisierung fehlgeschlagen: ${err}`, true);
    }
  }

  async function handleSave(kind) {
    if (!sourcePath || !lastSvg) return;
    const projectDir = getProjectDir?.();
    if (!projectDir) {
      showToast?.("Bitte zuerst ein Buchprojekt öffnen, um Vektor-SVGs zu speichern.", true);
      return;
    }
    const slug = slugifyName(nameEl?.value || fileBasename(sourcePath), kind === "signature" ? "unterschrift" : "ornament");
    let targetRel = `bilder/vektoren/${slug}.svg`;
    if (kind === "scene") {
      const activeId = slugifyName(getActiveSetzkastenId?.() || "eigenes-paket", "eigenes-paket").replace(/_/g, "-");
      targetRel = `setzkasten/${activeId}/szene.svg`;
    } else if (kind === "signature") {
      const sigName = slug.includes("unterschrift") ? slug : `${slug}_unterschrift`;
      targetRel = `bilder/vektoren/${sigName}.svg`;
    }

    try {
      const saved = await vectorizeSave(sourcePath, projectDir, targetRel, readOptions());
      if (kind === "image") {
        insertAtCursor?.(`#bild("${saved.relative_path}", breite: 65%)\n`);
        showToast?.(`SVG gespeichert (${formatKb(saved.svg_bytes)}) & eingefügt.`);
      } else if (kind === "signature") {
        insertAtCursor?.(`#bild("${saved.relative_path}", breite: 38%)\n`);
        showToast?.(`Unterschrift gespeichert (${formatKb(saved.svg_bytes)}) & eingefügt.`);
      } else if (kind === "scene") {
        showToast?.(`Szenentrenner gespeichert unter ${saved.relative_path}.`);
      }
      await onSaved?.(kind, saved);
    } catch (err) {
      showToast?.(`Speichern fehlgeschlagen: ${err}`, true);
    }
  }

  async function attachTauriDropListener() {
    if (unlistenDrop || !("__TAURI_INTERNALS__" in window)) return;
    try {
      const { getCurrentWebviewWindow } = await import("@tauri-apps/api/webviewWindow");
      const win = getCurrentWebviewWindow();
      if (!win?.onDragDropEvent) return;
      unlistenDrop = await win.onDragDropEvent((event) => {
        if (!isOpen()) return;
        const type = event?.payload?.type;
        if (type === "over" || type === "enter") {
          dropzone?.classList.add("is-drag-over");
        } else if (type === "leave" || type === "cancel") {
          dropzone?.classList.remove("is-drag-over");
        } else if (type === "drop") {
          dropzone?.classList.remove("is-drag-over");
          const first = event?.payload?.paths?.[0];
          if (first) setSourcePath(first);
        }
      });
    } catch {
      // Fallback: normaler Datei-Dialog-Button
    }
  }

  function detachTauriDropListener() {
    if (typeof unlistenDrop === "function") {
      try {
        unlistenDrop();
      } catch {
        // ignorieren
      }
      unlistenDrop = null;
    }
    dropzone?.classList.remove("is-drag-over");
  }

  function open() {
    backdrop.hidden = false;
    updateControlVisibility();
    updateDarkModePreview();
    attachTauriDropListener();
  }

  function close() {
    backdrop.hidden = true;
    detachTauriDropListener();
  }

  btnClose?.addEventListener("click", close);
  backdrop.addEventListener("mousedown", (e) => {
    if (e.target === backdrop) close();
  });
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && isOpen()) {
      e.preventDefault();
      close();
    }
  });

  btnPick?.addEventListener("click", async () => {
    const picked = await pickRasterImage?.();
    if (picked) setSourcePath(picked);
  });

  modeEl?.addEventListener("change", () => {
    updateControlVisibility();
    schedulePreview(60);
  });
  const bindRange = (el, labelEl, delay = 220) => {
    el?.addEventListener("input", () => {
      if (labelEl) labelEl.textContent = el.value;
      schedulePreview(delay);
    });
  };
  bindRange(thresholdEl, thresholdVal);
  bindRange(speckleEl, speckleVal);
  bindRange(simplifyEl, simplifyVal);
  bindRange(maxColorsEl, maxColorsVal);

  [primaryEl, accentEl, adaptiveEl, currentColorEl, removeBgEl].forEach((el) => {
    el?.addEventListener("change", () => schedulePreview(80));
  });
  darkToggle?.addEventListener("change", updateDarkModePreview);

  btnSaveImage?.addEventListener("click", () => handleSave("image"));
  btnSaveScene?.addEventListener("click", () => handleSave("scene"));
  btnSaveSignature?.addEventListener("click", () => handleSave("signature"));

  return { open, close, isOpen };
}
