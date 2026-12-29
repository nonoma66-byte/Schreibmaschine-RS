import { listen } from "@tauri-apps/api/event";

import {
  downloadResource,
  getHardwareProfile,
  isTauriRuntime,
  listResources,
  removeResource,
} from "../api/tauri.js";

const CATEGORIES = [
  { id: "dictionary", label: "Wörterbücher" },
  { id: "thesaurus", label: "Thesaurus" },
  { id: "csl", label: "Zitierstile" },
  { id: "icc", label: "Farbprofile" },
  { id: "ai", label: "Diktat & KI" },
];

function formatSize(bytes) {
  const b = Number(bytes) || 0;
  if (b >= 1_000_000_000) return `${(b / 1_000_000_000).toFixed(2)} GB`;
  if (b >= 1_000_000) return `${(b / 1_000_000).toFixed(1)} MB`;
  if (b >= 1_000) return `${Math.round(b / 1_000)} KB`;
  return `${b} B`;
}

/**
 * Opt-in Ressourcen-Manager (SHA-256-geprüft, Zip-Slip-sicher, portable-kompatibel).
 */
export function setupResourcesModal({ notify, onChanged } = {}) {
  const backdrop = document.getElementById("resources-modal-backdrop");
  const tabsEl = document.getElementById("resources-tabs");
  const listEl = document.getElementById("resources-list");
  const closeBtn = document.getElementById("resources-btn-close");
  const refreshBtn = document.getElementById("resources-btn-refresh");

  let activeCat = "dictionary";
  let items = [];
  let hwReport = null;
  let lastError = null;
  const progressMap = new Map();
  let listenerReady = false;

  async function ensureProgressListener() {
    if (listenerReady || !isTauriRuntime()) return;
    listenerReady = true;
    try {
      await listen("sm://resource-progress", (event) => {
        const p = event.payload || {};
        if (!p.id) return;
        if (p.stage === "done") progressMap.delete(p.id);
        else progressMap.set(p.id, p);
        renderList();
      });
    } catch {
      listenerReady = false;
    }
  }

  function renderTabs() {
    if (!tabsEl) return;
    tabsEl.innerHTML = "";
    for (const cat of CATEGORIES) {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "ws-tab";
      btn.classList.toggle("is-active", cat.id === activeCat);
      btn.textContent = cat.label;
      btn.addEventListener("click", () => {
        activeCat = cat.id;
        renderTabs();
        renderList();
      });
      tabsEl.appendChild(btn);
    }
  }

  function matchesCategory(item) {
    if (activeCat === "ai") {
      return (
        item.category === "speech" ||
        item.category === "whisper" ||
        item.category === "text_core"
      );
    }
    return item.category === activeCat;
  }

  function renderList() {
    if (!listEl) return;
    listEl.innerHTML = "";

    if (lastError) {
      const errBanner = document.createElement("div");
      errBanner.className = "res-error-banner";
      errBanner.setAttribute("role", "alert");
      const errText = document.createElement("div");
      errText.textContent = lastError;
      const errClose = document.createElement("button");
      errClose.type = "button";
      errClose.className = "res-error-close";
      errClose.title = "Fehlermeldung schließen";
      errClose.setAttribute("aria-label", "Fehlermeldung schließen");
      errClose.textContent = "×";
      errClose.addEventListener("click", () => {
        lastError = null;
        renderList();
      });
      errBanner.append(errText, errClose);
      listEl.appendChild(errBanner);
    }

    if (activeCat === "ai" && hwReport?.profile) {
      const p = hwReport.profile;
      const r = hwReport.recommendations;
      const banner = document.createElement("div");
      banner.className = "res-hw-banner";
      const gpuText = p.gpu_name
        ? `${p.gpu_name} (${(p.vram_mb / 1024).toFixed(1)} GB VRAM)`
        : "Keine dedizierte GPU";
      const ramText = `${(p.ram_mb / 1024).toFixed(1)} GB RAM`;
      const flags = [
        p.has_cuda ? "CUDA" : null,
        p.has_vulkan ? "Vulkan" : null,
        p.has_avx2 ? "AVX2" : "kein AVX2",
      ]
        .filter(Boolean)
        .join(" · ");
      const line1 = document.createElement("div");
      line1.className = "res-hw-title";
      line1.textContent = `Erkannte Hardware: ${gpuText} · ${ramText} · ${flags}`;
      const line2 = document.createElement("div");
      line2.className = "field-hint";
      line2.textContent = r
        ? `${r.speech_note} text_core-Backend: ${r.recommended_text_core_backend}.`
        : "";
      banner.append(line1, line2);
      listEl.appendChild(banner);
    }

    const filtered = items.filter(matchesCategory);
    if (filtered.length === 0) {
      const empty = document.createElement("div");
      empty.className = "field-hint";
      empty.textContent = isTauriRuntime()
        ? "Keine Ressourcen in dieser Kategorie."
        : "Ressourcen-Manager ist nur in der Desktop-App verfügbar.";
      listEl.appendChild(empty);
      return;
    }

    for (const item of filtered) {
      const card = document.createElement("div");
      card.className = "res-card";

      const info = document.createElement("div");
      info.className = "res-info";
      const title = document.createElement("div");
      title.className = "res-title";
      title.textContent = item.name;
      if (item.recommended) {
        const star = document.createElement("span");
        star.className = "res-badge is-recommended";
        star.textContent = "✓ Hardwarekompatibel";
        if (item.recommendation_reason) star.title = item.recommendation_reason;
        title.append(" ", star);
      }
      const meta = document.createElement("div");
      meta.className = "field-hint";
      meta.textContent = `v${item.version || "1.0"} · ${item.license || "—"} · ${formatSize(item.size_bytes)}`;
      info.append(title, meta);

      const prog = progressMap.get(item.id);
      if (prog) {
        const bar = document.createElement("div");
        bar.className = "res-progress";
        const fill = document.createElement("div");
        fill.className = "res-progress-fill";
        fill.style.width = `${Math.round((prog.percent || 0) * 100)}%`;
        bar.appendChild(fill);
        info.appendChild(bar);
      }

      const actions = document.createElement("div");
      actions.className = "res-actions";

      if (item.installed) {
        const badge = document.createElement("span");
        badge.className = "res-badge is-installed";
        badge.textContent = "Installiert";
        const rmBtn = document.createElement("button");
        rmBtn.type = "button";
        rmBtn.className = "btn sm-btn btn-danger";
        rmBtn.textContent = "Entfernen";
        rmBtn.addEventListener("click", async () => {
          lastError = null;
          try {
            await removeResource(item.id);
            notify?.(`Ressource entfernt: ${item.name}`);
            await load();
            onChanged?.();
          } catch (err) {
            lastError = `Entfernen fehlgeschlagen: ${err}`;
            renderList();
            notify?.(lastError, true);
          }
        });
        actions.append(badge, rmBtn);
      } else {
        const dlBtn = document.createElement("button");
        dlBtn.type = "button";
        dlBtn.className = "btn sm-btn btn-primary";
        dlBtn.disabled = Boolean(prog) || !isTauriRuntime();
        dlBtn.textContent = prog
          ? prog.stage === "verifying"
            ? "Prüfe…"
            : prog.detail
              ? `Lädt… ${prog.detail}`
              : "Lädt…"
          : "Laden";
        dlBtn.addEventListener("click", async () => {
          lastError = null;
          renderList();
          try {
            await downloadResource(item.id);
            notify?.(`Ressource installiert: ${item.name}`);
            await load();
            onChanged?.();
          } catch (err) {
            progressMap.delete(item.id);
            lastError = String(err);
            renderList();
            notify?.(lastError, true);
          }
        });
        actions.appendChild(dlBtn);
      }

      card.append(info, actions);
      listEl.appendChild(card);
    }
  }

  async function load() {
    if (!isTauriRuntime()) {
      items = [];
      renderList();
      return;
    }
    lastError = null;
    try {
      const [resList, hw] = await Promise.all([
        listResources(),
        getHardwareProfile().catch(() => null),
      ]);
      items = resList || [];
      hwReport = hw;
      renderList();
    } catch (err) {
      lastError = `Ressourcen-Liste nicht geladen: ${err}`;
      renderList();
      notify?.(lastError, true);
    }
  }

  function open(category = null) {
    if (category) activeCat = category;
    if (!backdrop) return;
    lastError = null;
    backdrop.hidden = false;
    renderTabs();
    ensureProgressListener();
    load();
  }

  function close() {
    if (backdrop) backdrop.hidden = true;
  }

  closeBtn?.addEventListener("click", close);
  refreshBtn?.addEventListener("click", load);
  backdrop?.addEventListener("mousedown", (e) => {
    if (e.target === backdrop) close();
  });
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && backdrop && !backdrop.hidden) {
      e.preventDefault();
      close();
    }
  });

  return { open, close, refresh: load };
}
