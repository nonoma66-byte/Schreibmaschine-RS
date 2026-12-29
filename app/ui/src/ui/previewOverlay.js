/**
 * Einheitliches `F5`-Papier-Lesevorschau-Overlay & Buch-Leuchttisch (Spec 016).
 *
 * Alle 3 Ansichtsmodi (Einzelseite, Doppelseiten-Aufschlag, Leuchttisch-Raster)
 * nutzen dieselbe SVG-Render-Pipeline aus `crates/sm-typst/src/preview.rs`.
 */

const ZOOM_STEPS = [0.25, 0.35, 0.5, 0.65, 0.8, 1.0, 1.25, 1.5, 2.0];

function buildSpreads(pages) {
  const spreads = [];
  if (!pages || pages.length === 0) return spreads;
  // Seite 1 steht wie im Buch allein rechts (Schmutztitel / Titel / Umschlag)
  spreads.push({ left: null, right: pages[0] });
  for (let i = 1; i < pages.length; i += 2) {
    spreads.push({
      left: pages[i] || null,
      right: pages[i + 1] || null,
    });
  }
  return spreads;
}

function findSpreadIndexForPage(spreads, pageNum) {
  const idx = spreads.findIndex(
    (s) => s.left?.page_number === pageNum || s.right?.page_number === pageNum,
  );
  return idx >= 0 ? idx : 0;
}

function injectSvg(host, svgMarkup) {
  host.innerHTML = svgMarkup || "";
  const svg = host.querySelector("svg");
  if (svg) {
    svg.setAttribute("preserveAspectRatio", "xMidYMid meet");
    svg.style.display = "block";
    svg.style.width = "100%";
    svg.style.height = "100%";
  }
}

export function setupPreviewOverlay({
  fetchPreview,
  hasProject,
  onJumpToChapter,
  onRestoreEditorFocus,
  notify,
}) {
  const overlay = document.getElementById("preview-overlay");
  if (!overlay) {
    return {
      isOpen: () => false,
      open: async () => {},
      close: () => {},
      toggle: async () => {},
    };
  }

  const stageEl = document.getElementById("preview-stage");
  const statusEl = document.getElementById("preview-status");
  const errorEl = document.getElementById("preview-error");
  const pageInfoEl = document.getElementById("preview-page-info");
  const zoomInfoEl = document.getElementById("preview-zoom-info");
  const btnPrev = document.getElementById("preview-btn-prev");
  const btnNext = document.getElementById("preview-btn-next");
  const btnZoomOut = document.getElementById("preview-btn-zoom-out");
  const btnZoomIn = document.getElementById("preview-btn-zoom-in");
  const btnZoomFit = document.getElementById("preview-btn-zoom-fit");
  const btnZoom100 = document.getElementById("preview-btn-zoom-100");
  const btnProof = document.getElementById("preview-btn-proof");
  const btnScope = document.getElementById("preview-btn-scope");
  const btnRefresh = document.getElementById("preview-btn-refresh");
  const btnClose = document.getElementById("preview-btn-close");
  const modeBtns = [...overlay.querySelectorAll("[data-preview-mode]")];

  let isOpenState = false;
  let viewMode = "single"; // "single" | "spread" | "lighttable"
  let scope = "chapter"; // "chapter" | "book"
  let correctionMode = false;
  let zoomMode = "fit"; // "fit" | "fixed"
  let zoomFactor = 1.0;
  let lighttableZoom = 1.0;
  let currentPage = 1;
  let data = null;
  let requestToken = 0;
  let customFetch = null;
  let customTitle = null;

  function updateToolbar() {
    for (const btn of modeBtns) {
      const active = btn.dataset.previewMode === viewMode;
      btn.classList.toggle("is-active", active);
      btn.setAttribute("aria-pressed", String(active));
    }

    const total = data?.total_pages || 0;
    if (viewMode === "lighttable") {
      pageInfoEl.textContent = total > 0 ? `${total} Seiten` : "—";
      btnPrev.disabled = true;
      btnNext.disabled = true;
    } else if (viewMode === "spread") {
      const spreads = buildSpreads(data?.pages || []);
      const sIdx = findSpreadIndexForPage(spreads, currentPage);
      const sp = spreads[sIdx];
      if (sp) {
        const label = sp.left && sp.right
          ? `S. ${sp.left.page_number}–${sp.right.page_number} / ${total}`
          : `S. ${(sp.left || sp.right).page_number} / ${total}`;
        pageInfoEl.textContent = label;
      } else {
        pageInfoEl.textContent = "—";
      }
      btnPrev.disabled = sIdx <= 0;
      btnNext.disabled = sIdx >= spreads.length - 1;
    } else {
      pageInfoEl.textContent = total > 0 ? `S. ${currentPage} / ${total}` : "—";
      btnPrev.disabled = currentPage <= 1;
      btnNext.disabled = currentPage >= total;
    }

    const pct = viewMode === "lighttable"
      ? `${Math.round(lighttableZoom * 100)} %`
      : zoomMode === "fit"
        ? "Fit"
        : `${Math.round(zoomFactor * 100)} %`;
    zoomInfoEl.textContent = pct;
    btnZoomFit.classList.toggle("is-active", viewMode !== "lighttable" && zoomMode === "fit");
    btnZoom100.classList.toggle(
      "is-active",
      (viewMode === "lighttable" && Math.abs(lighttableZoom - 1.0) < 0.01) ||
        (viewMode !== "lighttable" && zoomMode === "fixed" && Math.abs(zoomFactor - 1.0) < 0.01),
    );

    btnProof.classList.toggle("is-active", correctionMode);
    btnProof.setAttribute("aria-pressed", String(correctionMode));
    btnProof.textContent = correctionMode ? "Korrekturfahne" : "Reinschrift";

    const projAvail = Boolean(hasProject?.());
    btnScope.disabled = !projAvail;
    if (!projAvail && scope === "book") scope = "chapter";
    btnScope.classList.toggle("is-active", scope === "book");
    btnScope.textContent = scope === "book" ? "Gesamtbuch" : "Kapitel";
  }

  function computeSinglePageWidthPx(page) {
    const aspect = page?.aspect_ratio || 0.707;
    const availW = Math.max(280, stageEl.clientWidth - 64);
    const availH = Math.max(280, stageEl.clientHeight - 56);
    if (zoomMode === "fit") {
      return Math.min(availW, availH * aspect);
    }
    const basePx = (page?.width_pt || 595) * (96 / 72);
    return Math.max(180, Math.round(basePx * zoomFactor));
  }

  function computeSpreadSingleWidthPx(refPage) {
    const aspect = refPage?.aspect_ratio || 0.707;
    const availW = Math.max(400, stageEl.clientWidth - 88);
    const availH = Math.max(260, stageEl.clientHeight - 56);
    if (zoomMode === "fit") {
      return Math.min(availW / 2, availH * aspect);
    }
    const basePx = (refPage?.width_pt || 595) * (96 / 72);
    return Math.max(140, Math.round(basePx * zoomFactor));
  }

  function makePageCard(page, { thumb = false } = {}) {
    const card = document.createElement("div");
    card.className = thumb ? "preview-thumb-page" : "preview-paper-page";
    if (!page) {
      card.classList.add("is-empty-slot");
      return card;
    }

    const aspect = page.aspect_ratio || 0.707;
    card.style.aspectRatio = String(aspect);

    const svgWrap = document.createElement("div");
    svgWrap.className = "preview-svg-wrap";
    injectSvg(svgWrap, page.svg);
    card.append(svgWrap);

    if (thumb) {
      if (page.is_vakat) {
        const vakatEl = document.createElement("div");
        vakatEl.className = "preview-vakat-overlay";
        vakatEl.innerHTML = "<span>Vakat</span>";
        card.append(vakatEl);
      }

      const badges = document.createElement("div");
      badges.className = "preview-thumb-badges";
      if (page.has_fullscreen) {
        const b = document.createElement("span");
        b.className = "preview-badge preview-badge-full";
        b.textContent = "Vollbild";
        badges.append(b);
      }
      if (page.chapter_start === "left") {
        const b = document.createElement("span");
        b.className = "preview-badge preview-badge-start";
        b.textContent = "← Links";
        badges.append(b);
      } else if (page.chapter_start === "right") {
        const b = document.createElement("span");
        b.className = "preview-badge preview-badge-start";
        b.textContent = "→ Rechts";
        badges.append(b);
      }
      if (badges.childElementCount > 0) {
        card.append(badges);
      }

      const pgNum = document.createElement("div");
      pgNum.className = "preview-thumb-num";
      pgNum.textContent = `S. ${page.page_number}`;
      card.append(pgNum);

      if (page.page_number === currentPage) {
        card.classList.add("is-current");
      }
      if (page.chapter_title) {
        card.title = `S. ${page.page_number} · ${page.chapter_title} (Doppelklick zum Öffnen)`;
      } else {
        card.title = `S. ${page.page_number} (Doppelklick zum Öffnen)`;
      }

      card.addEventListener("click", () => {
        currentPage = page.page_number;
        stageEl.querySelectorAll(".preview-thumb-page.is-current").forEach((el) => el.classList.remove("is-current"));
        card.classList.add("is-current");
      });

      card.addEventListener("dblclick", async (e) => {
        e.preventDefault();
        e.stopPropagation();
        const target = {
          chapterFile: page.chapter_file || null,
          chapterTitle: page.chapter_title || null,
          pageNumber: page.page_number,
          totalPages: data?.total_pages || 1,
        };
        close();
        if (typeof onJumpToChapter === "function") {
          await onJumpToChapter(target);
        }
      });
    }

    return card;
  }

  function render() {
    updateToolbar();
    stageEl.innerHTML = "";
    stageEl.dataset.mode = viewMode;

    if (!data || !data.pages || data.pages.length === 0) {
      const empty = document.createElement("div");
      empty.className = "preview-empty";
      empty.textContent = statusEl.hidden ? "Keine Seiten vorhanden." : "Vorschau wird gerendert…";
      stageEl.append(empty);
      return;
    }

    const pages = data.pages;
    currentPage = Math.max(1, Math.min(pages.length, currentPage));

    if (viewMode === "single") {
      const page = pages[currentPage - 1];
      const card = makePageCard(page, { thumb: false });
      card.style.width = `${computeSinglePageWidthPx(page)}px`;
      stageEl.append(card);
      return;
    }

    if (viewMode === "spread") {
      const spreads = buildSpreads(pages);
      const sIdx = findSpreadIndexForPage(spreads, currentPage);
      const sp = spreads[sIdx];
      const refPage = sp.left || sp.right;
      const singleW = computeSpreadSingleWidthPx(refPage);

      const spreadEl = document.createElement("div");
      spreadEl.className = "preview-spread";
      const leftCard = makePageCard(sp.left, { thumb: false });
      const rightCard = makePageCard(sp.right, { thumb: false });
      leftCard.style.width = `${singleW}px`;
      rightCard.style.width = `${singleW}px`;
      leftCard.classList.add("is-left-page");
      rightCard.classList.add("is-right-page");
      spreadEl.append(leftCard, rightCard);
      stageEl.append(spreadEl);
      return;
    }

    // Buch-Leuchttisch (Doppelseiten-Miniaturübersicht)
    const spreads = buildSpreads(pages);
    const grid = document.createElement("div");
    grid.className = "preview-lighttable-grid";
    const thumbW = Math.max(96, Math.round(165 * lighttableZoom));
    grid.style.setProperty("--lt-page-w", `${thumbW}px`);

    for (const sp of spreads) {
      const item = document.createElement("div");
      item.className = "preview-lighttable-spread";
      const leftCard = makePageCard(sp.left, { thumb: true });
      const rightCard = makePageCard(sp.right, { thumb: true });
      leftCard.style.width = `${thumbW}px`;
      rightCard.style.width = `${thumbW}px`;
      leftCard.classList.add("is-left-page");
      rightCard.classList.add("is-right-page");
      const pair = document.createElement("div");
      pair.className = "preview-lighttable-pair";
      pair.append(leftCard, rightCard);

      const cap = document.createElement("div");
      cap.className = "preview-lighttable-caption";
      cap.textContent = sp.left && sp.right
        ? `${sp.left.page_number} | ${sp.right.page_number}`
        : `${(sp.left || sp.right).page_number}`;
      item.append(pair, cap);
      grid.append(item);
    }

    stageEl.append(grid);
  }

  async function refresh({ keepPage = false } = {}) {
    const token = ++requestToken;
    errorEl.hidden = true;
    statusEl.hidden = false;
    const activeFetch = customFetch || fetchPreview;
    statusEl.textContent = customTitle
      ? `Rendere ${customTitle}…`
      : scope === "book"
        ? "Rendere Gesamtbuch…"
        : "Rendere Kapitel…";
    overlay.classList.add("is-loading");

    try {
      const res = await activeFetch({ scope, correctionMode });
      if (token !== requestToken) return;
      data = res;
      if (!keepPage) {
        currentPage = Math.max(1, Math.min(res.total_pages || 1, res.initial_page || 1));
      } else {
        currentPage = Math.max(1, Math.min(res.total_pages || 1, currentPage));
      }
      render();
      if (res.warnings && res.warnings.length > 0) {
        notify?.(`Vorschau: ${res.warnings.length} Hinweis(e)`);
      }
    } catch (err) {
      if (token !== requestToken) return;
      errorEl.hidden = false;
      errorEl.textContent = `Vorschau-Fehler: ${err}`;
      render();
    } finally {
      if (token === requestToken) {
        statusEl.hidden = true;
        overlay.classList.remove("is-loading");
      }
    }
  }

  function stepPage(delta) {
    if (!data || !data.pages || data.pages.length === 0) return;
    if (viewMode === "spread") {
      const spreads = buildSpreads(data.pages);
      const curIdx = findSpreadIndexForPage(spreads, currentPage);
      const nextIdx = Math.max(0, Math.min(spreads.length - 1, curIdx + delta));
      const sp = spreads[nextIdx];
      currentPage = (sp.left || sp.right).page_number;
      render();
      return;
    }
    if (viewMode === "single") {
      currentPage = Math.max(1, Math.min(data.total_pages, currentPage + delta));
      render();
    }
  }

  function stepZoom(dir) {
    if (viewMode === "lighttable") {
      lighttableZoom = Math.max(0.55, Math.min(2.4, +(lighttableZoom + dir * 0.2).toFixed(2)));
      render();
      return;
    }
    const base = zoomMode === "fit" ? 1.0 : zoomFactor;
    let idx = ZOOM_STEPS.findIndex((s) => s >= base - 0.001);
    if (idx === -1) idx = ZOOM_STEPS.length - 1;
    idx = Math.max(0, Math.min(ZOOM_STEPS.length - 1, idx + dir));
    zoomMode = "fixed";
    zoomFactor = ZOOM_STEPS[idx];
    render();
  }

  async function open(opts = {}) {
    if (opts.mode && ["single", "spread", "lighttable"].includes(opts.mode)) {
      viewMode = opts.mode;
    }
    if (opts.scope && ["chapter", "book"].includes(opts.scope)) {
      scope = opts.scope === "book" && !hasProject?.() ? "chapter" : opts.scope;
    }
    if (typeof opts.correctionMode === "boolean") {
      correctionMode = opts.correctionMode;
    }
    customFetch = typeof opts.customFetch === "function" ? opts.customFetch : null;
    customTitle = typeof opts.customTitle === "string" ? opts.customTitle : null;
    btnProof.disabled = Boolean(customFetch);
    btnScope.disabled = Boolean(customFetch) || !hasProject?.();

    isOpenState = true;
    overlay.hidden = false;
    overlay.setAttribute("aria-hidden", "false");
    updateToolbar();
    await refresh({ keepPage: false });
  }

  function close() {
    if (!isOpenState) return;
    isOpenState = false;
    requestToken += 1;
    customFetch = null;
    customTitle = null;
    btnProof.disabled = false;
    overlay.hidden = true;
    overlay.setAttribute("aria-hidden", "true");
    onRestoreEditorFocus?.();
  }

  async function toggle() {
    if (isOpenState) close();
    else await open();
  }

  // Events
  for (const btn of modeBtns) {
    btn.addEventListener("click", () => {
      viewMode = btn.dataset.previewMode;
      render();
    });
  }
  btnPrev.addEventListener("click", () => stepPage(-1));
  btnNext.addEventListener("click", () => stepPage(1));
  btnZoomOut.addEventListener("click", () => stepZoom(-1));
  btnZoomIn.addEventListener("click", () => stepZoom(1));
  btnZoomFit.addEventListener("click", () => {
    if (viewMode === "lighttable") lighttableZoom = 1.0;
    else zoomMode = "fit";
    render();
  });
  btnZoom100.addEventListener("click", () => {
    if (viewMode === "lighttable") lighttableZoom = 1.0;
    else {
      zoomMode = "fixed";
      zoomFactor = 1.0;
    }
    render();
  });
  btnProof.addEventListener("click", () => {
    correctionMode = !correctionMode;
    refresh({ keepPage: true });
  });
  btnScope.addEventListener("click", () => {
    if (!hasProject?.()) return;
    scope = scope === "book" ? "chapter" : "book";
    refresh({ keepPage: false });
  });
  btnRefresh.addEventListener("click", () => refresh({ keepPage: true }));
  btnClose.addEventListener("click", close);

  stageEl.addEventListener(
    "wheel",
    (e) => {
      if (!e.ctrlKey && !e.metaKey) return;
      e.preventDefault();
      stepZoom(e.deltaY < 0 ? 1 : -1);
    },
    { passive: false },
  );

  window.addEventListener("resize", () => {
    if (isOpenState && zoomMode === "fit" && viewMode !== "lighttable") {
      render();
    }
  });

  window.addEventListener(
    "keydown",
    (e) => {
      if (!isOpenState) return;
      if (e.key === "Escape") {
        e.preventDefault();
        e.stopPropagation();
        close();
      } else if (e.key === "ArrowLeft" || e.key === "PageUp") {
        if (viewMode !== "lighttable") {
          e.preventDefault();
          stepPage(-1);
        }
      } else if (e.key === "ArrowRight" || e.key === "PageDown") {
        if (viewMode !== "lighttable") {
          e.preventDefault();
          stepPage(1);
        }
      } else if (e.key === "Home" && viewMode !== "lighttable") {
        e.preventDefault();
        currentPage = 1;
        render();
      } else if (e.key === "End" && data?.total_pages && viewMode !== "lighttable") {
        e.preventDefault();
        currentPage = data.total_pages;
        render();
      } else if ((e.ctrlKey || e.metaKey) && (e.key === "+" || e.key === "=")) {
        e.preventDefault();
        stepZoom(1);
      } else if ((e.ctrlKey || e.metaKey) && e.key === "-") {
        e.preventDefault();
        stepZoom(-1);
      }
    },
    { capture: true },
  );

  return {
    isOpen: () => isOpenState,
    open,
    close,
    toggle,
    refresh,
  };
}
