import {
  exportThemeBundle,
  importThemeBundle,
  isTauriRuntime,
  pickThemeExportFile,
  pickThemeImportFile,
  saveUserTheme,
} from "../api/tauri.js";

function hexToRgb(hex) {
  const clean = String(hex || "").trim().replace(/^#/, "");
  if (clean.length === 3) {
    return {
      r: parseInt(clean[0] + clean[0], 16),
      g: parseInt(clean[1] + clean[1], 16),
      b: parseInt(clean[2] + clean[2], 16),
    };
  }
  if (clean.length >= 6) {
    return {
      r: parseInt(clean.slice(0, 2), 16),
      g: parseInt(clean.slice(2, 4), 16),
      b: parseInt(clean.slice(4, 6), 16),
    };
  }
  return { r: 128, g: 128, b: 128 };
}

function luminance({ r, g, b }) {
  const chan = (c) => {
    const s = c / 255;
    return s <= 0.03928 ? s / 12.92 : Math.pow((s + 0.055) / 1.055, 2.4);
  };
  return 0.2126 * chan(r) + 0.7152 * chan(g) + 0.0722 * chan(b);
}

export function wcagContrast(hexA, hexB) {
  const la = luminance(hexToRgb(hexA));
  const lb = luminance(hexToRgb(hexB));
  const hi = Math.max(la, lb);
  const lo = Math.min(la, lb);
  return Math.round(((hi + 0.05) / (lo + 0.05)) * 100) / 100;
}

function formatWcagBadge(ratio) {
  if (ratio >= 7.0) return { label: `${ratio.toFixed(2)}:1 · AAA`, cls: "is-aaa" };
  if (ratio >= 4.5) return { label: `${ratio.toFixed(2)}:1 · AA`, cls: "is-aa" };
  return { label: `${ratio.toFixed(2)}:1 · Warnung`, cls: "is-warn" };
}

/**
 * Grafisches Theme-Studio mit Live-Reglern, WCAG-Kontrast-Ampel, Sound-Kopplung & Import/Export (Spec 022 §1).
 */
export function setupThemeStudioModal({
  getActiveTheme,
  getSoundProfiles,
  getAmbiencePresets,
  onPreviewSound,
  onPreviewAmbience,
  onThemeSaved,
  onLinkProjectTheme,
  hasProject,
  notify,
}) {
  const backdrop = document.getElementById("theme-studio-backdrop");
  if (!backdrop) {
    return { open: () => {}, close: () => {}, isOpen: () => false, save: async () => {} };
  }

  const f = (id) => document.getElementById(id);
  const inId = f("ts-id");
  const inName = f("ts-name");
  const inMode = f("ts-mode");
  const inDesk = f("ts-desk");
  const inPaper = f("ts-paper");
  const inText = f("ts-text");
  const inAccent = f("ts-accent");
  const inMat = f("ts-material");
  const inRadius = f("ts-radius");
  const valRadius = f("ts-radius-val");
  const inShadow = f("ts-shadow");
  const inBlur = f("ts-blur");
  const valBlur = f("ts-blur-val");
  const inFontUi = f("ts-font-ui");
  const inFontEd = f("ts-font-editor");
  const inMotion = f("ts-motion");
  const valMotion = f("ts-motion-val");
  const inInd = f("ts-indicator");
  const inSound = f("ts-sound");
  const inAmb = f("ts-ambience");
  const inRuler = f("ts-ruler");

  const wcagPaper = f("ts-wcag-paper");
  const wcagUi = f("ts-wcag-ui");
  const previewBox = f("ts-preview");
  const previewSheet = f("ts-preview-sheet");
  const previewBar = f("ts-preview-bar");
  const btnLinkProj = f("ts-btn-link-project");

  function currentPayload() {
    const rawId = (inId?.value || "mein-theme")
      .toLowerCase()
      .replace(/[^a-z0-9_-]+/g, "-")
      .replace(/^-+|-+$/g, "");
    return {
      id: rawId || "mein-theme",
      name: (inName?.value || "Mein Theme").trim(),
      description: "Eigenes Theme aus dem Theme-Studio.",
      mode: inMode?.value === "dark" ? "dark" : "light",
      tags: ["Eigenes", inMode?.value === "dark" ? "Dunkel" : "Hell"],
      desk_color: inDesk?.value || "#2f2b27",
      paper_color: inPaper?.value || "#fbf8f1",
      text_color: inText?.value || "#23201c",
      accent_color: inAccent?.value || "#8a5a2b",
      material_bg: inMat?.value || "#f4efe6",
      radius: parseInt(inRadius?.value || "6", 10) || 6,
      shadow: inShadow?.value || "medium",
      backdrop_blur: parseInt(inBlur?.value || "10", 10) || 10,
      font_ui: inFontUi?.value || '"Segoe UI", system-ui, sans-serif',
      font_editor: inFontEd?.value || '"Courier Prime", "Courier New", monospace',
      motion_duration: parseInt(inMotion?.value || "180", 10) || 180,
      indicator_style: inInd?.value || "led",
      sound_profile: inSound?.value || null,
      ambience_preset: inAmb?.value || null,
      ruler_style: inRuler?.value || null,
      splash_image: null,
    };
  }

  function updatePreview() {
    const p = currentPayload();
    if (valRadius) valRadius.textContent = `${p.radius} px`;
    if (valBlur) valBlur.textContent = `${p.backdrop_blur} px`;
    if (valMotion) valMotion.textContent = `${p.motion_duration} ms`;

    const uiText = p.mode === "dark" ? "#ece6db" : "#23201c";
    const cPaper = wcagContrast(p.text_color, p.paper_color);
    const cUi = wcagContrast(uiText, p.material_bg);

    if (wcagPaper) {
      const b = formatWcagBadge(cPaper);
      wcagPaper.textContent = `Text / Papier: ${b.label}`;
      wcagPaper.className = `ts-wcag-badge ${b.cls}`;
    }
    if (wcagUi) {
      const b = formatWcagBadge(cUi);
      wcagUi.textContent = `UI / Material: ${b.label}`;
      wcagUi.className = `ts-wcag-badge ${b.cls}`;
    }
    if (previewBox) {
      previewBox.style.background = p.desk_color;
    }
    if (previewSheet) {
      previewSheet.style.background = p.paper_color;
      previewSheet.style.color = p.text_color;
      previewSheet.style.borderRadius = `${p.radius}px`;
      previewSheet.style.fontFamily = p.font_editor;
    }
    if (previewBar) {
      previewBar.style.background = p.material_bg;
      previewBar.style.color = uiText;
      previewBar.style.borderColor = p.accent_color;
      previewBar.style.borderRadius = `${p.radius}px`;
      previewBar.style.fontFamily = p.font_ui;
    }
  }

  function populateSelects() {
    if (inSound) {
      const cur = inSound.value;
      inSound.innerHTML = "";
      for (const prof of getSoundProfiles?.() || []) {
        const opt = document.createElement("option");
        opt.value = prof.id;
        opt.textContent = prof.name || prof.id;
        inSound.append(opt);
      }
      if (cur) inSound.value = cur;
    }
    if (inAmb) {
      const cur = inAmb.value;
      inAmb.innerHTML = "";
      for (const amb of getAmbiencePresets?.() || []) {
        const opt = document.createElement("option");
        opt.value = amb.id;
        opt.textContent = amb.name || amb.id;
        inAmb.append(opt);
      }
      if (cur) inAmb.value = cur;
    }
  }

  function open() {
    populateSelects();
    const active = getActiveTheme?.();
    if (active) {
      const pv = active.preview || {};
      const isDark = active.mode === "dark";
      if (inId) inId.value = active.source === "user" ? active.id : `${active.id}-eigen`;
      if (inName) inName.value = active.source === "user" ? active.name : `${active.name} (Eigen)`;
      if (inMode) inMode.value = isDark ? "dark" : "light";
      if (inDesk) inDesk.value = pv.desk_color || (isDark ? "#111317" : "#2f2b27");
      if (inPaper) inPaper.value = pv.paper_color || (isDark ? "#1c1f26" : "#fbf8f1");
      if (inText) inText.value = pv.text_color || (isDark ? "#ddd8ce" : "#23201c");
      if (inAccent) inAccent.value = pv.accent_color || (isDark ? "#c99b5c" : "#8a5a2b");
      if (inMat) inMat.value = isDark ? "#232730" : "#f4efe6";
      if (inSound && active.atmosphere?.sound_profile) inSound.value = active.atmosphere.sound_profile;
      if (inAmb && active.atmosphere?.ambience_preset) inAmb.value = active.atmosphere.ambience_preset;
      if (inRuler && active.atmosphere?.ruler_style) inRuler.value = active.atmosphere.ruler_style;
    }
    if (btnLinkProj) btnLinkProj.disabled = !hasProject?.();
    updatePreview();
    backdrop.hidden = false;
    requestAnimationFrame(() => inName?.focus());
  }

  function close() {
    backdrop.hidden = true;
  }

  async function save() {
    if (!isTauriRuntime()) {
      notify?.("Theme-Studio Speichern ist nur in der Desktop-App verfügbar.", true);
      return;
    }
    const payload = currentPayload();
    try {
      const saved = await saveUserTheme(payload);
      notify?.(`Theme gespeichert: ${saved.name}`);
      await onThemeSaved?.(saved);
    } catch (err) {
      notify?.(`Theme konnte nicht gespeichert werden: ${err}`, true);
    }
  }

  for (const el of [
    inId, inName, inMode, inDesk, inPaper, inText, inAccent, inMat,
    inRadius, inShadow, inBlur, inFontUi, inFontEd, inMotion, inInd,
    inSound, inAmb, inRuler,
  ]) {
    el?.addEventListener("input", updatePreview);
    el?.addEventListener("change", updatePreview);
  }

  f("ts-btn-close")?.addEventListener("click", close);
  f("ts-btn-cancel")?.addEventListener("click", close);
  f("ts-btn-save")?.addEventListener("click", save);
  f("ts-btn-test-sound")?.addEventListener("click", () => {
    onPreviewSound?.(inSound?.value || "");
  });
  f("ts-btn-test-amb")?.addEventListener("click", () => {
    onPreviewAmbience?.(inAmb?.value || "");
  });
  btnLinkProj?.addEventListener("click", async () => {
    const payload = currentPayload();
    try {
      const saved = await saveUserTheme(payload);
      await onThemeSaved?.(saved);
      await onLinkProjectTheme?.(saved.id);
    } catch (err) {
      notify?.(`Projekt-Theme konnte nicht gesetzt werden: ${err}`, true);
    }
  });
  f("ts-btn-export")?.addEventListener("click", async () => {
    if (!isTauriRuntime()) return;
    const p = currentPayload();
    const dest = await pickThemeExportFile(`${p.id}.zip`);
    if (!dest) return;
    try {
      await saveUserTheme(p);
      await exportThemeBundle(p.id, dest);
      notify?.(`Theme exportiert: ${dest}`);
    } catch (err) {
      notify?.(`Export fehlgeschlagen: ${err}`, true);
    }
  });
  f("ts-btn-import")?.addEventListener("click", async () => {
    if (!isTauriRuntime()) return;
    const src = await pickThemeImportFile();
    if (!src) return;
    try {
      const imported = await importThemeBundle(src);
      notify?.(`Theme importiert: ${imported.name}`);
      await onThemeSaved?.(imported);
    } catch (err) {
      notify?.(`Import fehlgeschlagen: ${err}`, true);
    }
  });

  backdrop.addEventListener("mousedown", (e) => {
    if (e.target === backdrop) close();
  });
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && !backdrop.hidden) {
      e.preventDefault();
      close();
    }
  });

  return {
    open,
    close,
    save,
    isOpen: () => !backdrop.hidden,
  };
}
