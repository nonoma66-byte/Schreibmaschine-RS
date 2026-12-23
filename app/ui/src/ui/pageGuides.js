/**
 * Zeichnet dezente, rein optische Seitentrennlinien ("Seite 2", "Seite 3", …)
 * auf dem wachsenden Papierblatt, ohne das Manuskript zu verändern.
 */
export function setupPageGuides(paperEl, guidesEl, pageHeightPx = 1040) {
  if (!paperEl || !guidesEl) return { update: () => {}, disconnect: () => {} };

  let lastCount = -1;

  function update() {
    const height = paperEl.scrollHeight || paperEl.offsetHeight || 0;
    const pageCount = Math.max(1, Math.floor((height - 80) / pageHeightPx) + 1);
    if (pageCount === lastCount) return;
    lastCount = pageCount;

    guidesEl.innerHTML = "";
    for (let i = 1; i < pageCount; i += 1) {
      const line = document.createElement("div");
      line.className = "page-guide-line";
      line.style.top = `${i * pageHeightPx}px`;

      const label = document.createElement("span");
      label.className = "page-guide-label";
      label.textContent = `Seite ${i + 1}`;
      line.append(label);
      guidesEl.append(line);
    }
  }

  const observer = new ResizeObserver(update);
  observer.observe(paperEl);
  update();

  return {
    update,
    disconnect: () => observer.disconnect(),
  };
}
