function buildThemeAssetUrl(themeBaseUrl, themeId, relPath) {
  if (!relPath) return "";
  const trimmed = String(relPath).trim();
  if (/^(https?:|data:|sm-theme:)/i.test(trimmed)) return trimmed;
  if (!themeBaseUrl || !themeId) return "";
  const cleanRel = trimmed.replace(/^\.?\//, "");
  return `${themeBaseUrl.replace(/\/+$/, "")}/${encodeURIComponent(themeId)}/${cleanRel
    .split("/")
    .map((s) => encodeURIComponent(s))
    .join("/")}`;
}

/**
 * Dekorative 4-Ecken-Rahmen (aus 1 oder 2 Grafiken) und optionale Schreibtisch-Requisiten.
 * Arbeitet vollständig mit `pointer-events: none` und 0 % Idle-CPU-Last.
 */
export function setupDeskDecor(deskEl) {
  if (!deskEl) {
    return {
      setThemeDesk: () => {},
      setEnabled: () => {},
      setFocusMode: () => {},
      setReducedEffects: () => {},
      destroy: () => {},
    };
  }

  const layer = document.createElement("div");
  layer.id = "desk-decor-layer";
  layer.className = "desk-decor-layer";
  layer.setAttribute("aria-hidden", "true");
  deskEl.appendChild(layer);

  let enabled = true;
  let focusMode = false;
  let reducedEffects = false;
  let currentSpec = null;

  function render() {
    layer.innerHTML = "";
    const showLayer = enabled && !reducedEffects && currentSpec;
    layer.hidden = !showLayer;
    if (!showLayer) return;

    const { themeId, themeBaseUrl, deskConfig } = currentSpec;
    if (!deskConfig) return;

    // 4-Ecken-Rahmen aus 1 Grafik (image) oder 2 Grafiken (image_top / image_bottom)
    const corners = deskConfig.corners;
    if (corners) {
      const topUrl = buildThemeAssetUrl(themeBaseUrl, themeId, corners.image_top || corners.image);
      const botUrl = buildThemeAssetUrl(themeBaseUrl, themeId, corners.image_bottom || corners.image);
      const mode = corners.mode === "rotate" ? "rotate" : "mirror";
      const size = corners.size || "140px";
      const opacity = Number.isFinite(Number(corners.opacity)) ? Number(corners.opacity) : 0.85;

      const positions = [
        { pos: "tl", url: topUrl },
        { pos: "tr", url: topUrl },
        { pos: "br", url: botUrl },
        { pos: "bl", url: botUrl },
      ];

      for (const { pos, url } of positions) {
        if (!url) continue;
        const img = document.createElement("img");
        img.src = url;
        img.alt = "";
        img.className = `desk-corner desk-corner-${pos} mode-${mode}`;
        img.style.width = size;
        img.style.height = size;
        img.style.opacity = String(Math.max(0, Math.min(1, opacity)));
        img.draggable = false;
        layer.appendChild(img);
      }
    }

    // Optionale Requisiten (werden im Fokus-Modus F8 ausgeblendet)
    if (!focusMode && Array.isArray(deskConfig.props)) {
      for (const prop of deskConfig.props) {
        const url = buildThemeAssetUrl(themeBaseUrl, themeId, prop?.image);
        if (!url) continue;
        const img = document.createElement("img");
        img.src = url;
        img.alt = "";
        img.className = "desk-prop";
        img.style.left = prop.x || "0";
        img.style.top = prop.y || "0";
        img.style.width = prop.width || "120px";
        img.style.opacity = String(
          Number.isFinite(Number(prop.opacity)) ? Math.max(0, Math.min(1, Number(prop.opacity))) : 0.9,
        );
        img.draggable = false;
        layer.appendChild(img);
      }
    }
  }

  return {
    setThemeDesk({ themeId, themeBaseUrl, deskConfig }) {
      currentSpec = { themeId, themeBaseUrl, deskConfig };
      render();
    },
    setEnabled(next) {
      enabled = Boolean(next);
      render();
    },
    setFocusMode(next) {
      focusMode = Boolean(next);
      render();
    },
    setReducedEffects(next) {
      reducedEffects = Boolean(next);
      render();
    },
    destroy() {
      layer.remove();
    },
  };
}
