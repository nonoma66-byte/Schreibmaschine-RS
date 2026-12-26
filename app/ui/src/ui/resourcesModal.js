import { listen } from "@tauri-apps/api/event";

import {
  downloadResource,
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
    if (activeCat === "ai") return item.category === "whisper" || item.category === "text_core";
    return item.category === activeCat;
  }

  function renderList() {
    if (!listEl) return;
    listEl.innerHTML = "";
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
          try {
            await removeResource(item.id);
            notify?.(`Ressource entfernt: ${item.name}`);
            await load();
            onChanged?.();
          } catch (err) {
            notify?.(`Entfernen fehlgeschlagen: ${err}`, true);
          }
        });
        actions.append(badge, rmBtn);
      } else {
        const dlBtn = document.createElement("button");
        dlBtn.type = "button";
        dlBtn.className = "btn sm-btn btn-primary";
        dlBtn.disabled = Boolean(prog) || !isTauriRuntime();
        dlBtn.textContent = prog ? (prog.stage === "verifying" ? "Prüfe…" : "Lädt…") : "Laden";
        dlBtn.addEventListener("click", async () => {
          try {
            await downloadResource(item.id);
            notify?.(`Ressource installiert: ${item.name}`);
            await load();
            onChanged?.();
          } catch (err) {
            progressMap.delete(item.id);
            renderList();
            notify?.(`${err}`, true);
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
    try {
      items = (await listResources()) || [];
      renderList();
    } catch (err) {
      notify?.(`Ressourcen-Liste nicht geladen: ${err}`, true);
    }
  }

  function open(category = null) {
    if (category) activeCat = category;
    if (!backdrop) return;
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
