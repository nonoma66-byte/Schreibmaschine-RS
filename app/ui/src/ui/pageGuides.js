/**
 * Zeichnet dezente, rein optische Seitentrennlinien ("Seite 2", "Normseite 2", "Brief S. 2")
 * auf dem wachsenden Papierblatt, ohne das Manuskript zu verändern (Spec 003 + Spec 022 Delta).
 */
export function setupPageGuides(paperEl, guidesEl, pageHeightPx = 1040) {
  if (!paperEl || !guidesEl) {
    return {
      update: () => {},
      setMode: () => {},
      getPageMetrics: () => ({ current: 1, total: 1 }),
      disconnect: () => {},
    };
  }

  let mode = "standard"; // "standard" | "normseite" | "brief"
  let normseiteChars = 1800;
  let lastKey = "";

  function effectivePageHeight() {
    if (mode === "brief") return 980;
    if (mode === "normseite") return 1120;
    return pageHeightPx;
  }

  function labelForPage(i) {
    if (mode === "normseite") return `Normseite ${i + 1}`;
    if (mode === "brief") return `Brief · Seite ${i + 1}`;
    return `Seite ${i + 1}`;
  }

  function update() {
    const height = paperEl.scrollHeight || paperEl.offsetHeight || 0;
    const step = effectivePageHeight();
    const pageCount = Math.max(1, Math.floor((height - 80) / step) + 1);
    const key = `${mode}:${step}:${pageCount}`;
    if (key === lastKey) return;
    lastKey = key;

    guidesEl.innerHTML = "";
    for (let i = 1; i < pageCount; i += 1) {
      const line = document.createElement("div");
      line.className = `page-guide-line is-mode-${mode}`;
      line.style.top = `${i * step}px`;

      const label = document.createElement("span");
      label.className = "page-guide-label";
      label.textContent = labelForPage(i);
      line.append(label);
      guidesEl.append(line);
    }
  }

  function setMode(nextMode, nextNormChars = normseiteChars) {
    const clean = ["standard", "normseite", "brief"].includes(nextMode) ? nextMode : "standard";
    mode = clean;
    normseiteChars = Math.max(1000, Math.min(4000, Number(nextNormChars) || 1800));
    lastKey = "";
    update();
  }

  function getPageMetrics(docText = "", cursorPos = 0) {
    if (mode === "normseite") {
      const totalChars = String(docText || "").length;
      const total = Math.max(1, Math.ceil(Math.max(1, totalChars) / normseiteChars));
      const cur = Math.max(1, Math.min(total, Math.floor(Math.max(0, cursorPos) / normseiteChars) + 1));
      return { current: cur, total, label: `NS ${cur} / ${total}` };
    }
    const totalChars = String(docText || "").length;
    const charsPerPage = mode === "brief" ? 2100 : 2400;
    const total = Math.max(1, Math.ceil(Math.max(1, totalChars) / charsPerPage));
    const cur = Math.max(1, Math.min(total, Math.floor(Math.max(0, cursorPos) / charsPerPage) + 1));
    return { current: cur, total, label: `Seite ${cur} / ${total}` };
  }

  const observer = new ResizeObserver(update);
  observer.observe(paperEl);
  update();

  return {
    update,
    setMode,
    getPageMetrics,
    getMode: () => mode,
    disconnect: () => observer.disconnect(),
  };
}
