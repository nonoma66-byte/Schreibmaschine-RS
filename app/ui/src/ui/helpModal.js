import { getHandbookMarkdown, isTauriRuntime } from "../api/tauri.js";
import { renderMarkdown } from "./markdownRender.js";

const CHEATSHEET_ITEMS = [
  { group: "Gliederung & Text", syntax: "= Überschrift", desc: "Kapitel- / Ebenen-Überschrift (==, ===)" },
  { group: "Gliederung & Text", syntax: "*fett*  _kursiv_", desc: "Hervorhebung im Fließtext" },
  { group: "Gliederung & Text", syntax: "- Punkt", desc: "Aufzählungsliste (+ für nummeriert)" },
  { group: "Gliederung & Text", syntax: "#gesperrt[Text]", desc: "Gesperrter Satz (Spezialauszeichnung)" },
  { group: "Relative Schriftgrößen", syntax: "#tiny[…] … #small[…]", desc: "Kleiner: #tiny, #scriptsize, #footnotesize, #small" },
  { group: "Relative Schriftgrößen", syntax: "#large[…] … #Huge[…]", desc: "Größer: #large, #Large, #LARGE, #huge, #Huge" },
  { group: "Medien & Tabellen", syntax: '#bild("bilder/x.png", breite: 70%)', desc: "Bild mit optionaler Unterschrift & Ausbruch" },
  { group: "Medien & Tabellen", syntax: '#vollbild("bilder/x.jpg")', desc: "Ganzseitige Abbildung (mit Vakat-Option)" },
  { group: "Medien & Tabellen", syntax: '#csv-tabelle("daten/x.csv", stil: "booktabs")', desc: "Externe CSV-Tabelle (Booktabs/Gitter/Zebra)" },
  { group: "Medien & Tabellen", syntax: '#tabelle(columns: 3, stil: "booktabs", zebra: true, …)', desc: "Inline-Tabelle mit Spaltenbreiten & Ausrichtung" },
  { group: "Hinweisblöcke 2.0", syntax: '#infobox(titel: "Tipp", variante: "tipp", stil: "linie")[…]', desc: "Varianten: hinweis, tipp, achtung, exkurs, zitat" },
  { group: "Rezepte (Cooklang)", syntax: '#rezept("rezepte/x.cook", layout: "randspalte-links")', desc: "Layouts: randspalte-links/rechts, klassisch, kompakt" },
  { group: "Wissenschaft & Verweise", syntax: "#footnote[Erklärung]", desc: "Fußnote (oder im Fußnoten-Apparat Alt+Strg+F)" },
  { group: "Wissenschaft & Verweise", syntax: "@schluessel2024", desc: "Literaturverweis aus literatur.bib" },
  { group: "Wissenschaft & Verweise", syntax: '#reg("Begriff")', desc: "Registereintrag (Strg+Alt+R)" },
  { group: "Wissenschaft & Verweise", syntax: '#anker("id")', desc: "TaxoLang-Anker auf Zettel" },
  { group: "Lektorat & Korrektur", syntax: "#ins[neu]  #del[alt]  #sub[alt][neu]", desc: "Korrekturfahnen-Markierungen" },
  { group: "Lektorat & Korrektur", syntax: '#notiz(prio: "info")[Kommentar]', desc: "Lektorats-Blase (hoch / mittel / info)" },
  { group: "Lektorat & Korrektur", syntax: '#lang("la")[Si vis pacem]', desc: "Fremdsprachiges Zitat (T6)" },
];

/**
 * Einheitliches 3-Reiter-F1-Hilfe-Overlay (100 % offline, Spec 022 §3):
 * 1. Tastenkürzel (live aus ctx.commands)
 * 2. Prosa-Typst-Spickzettel (Klick-zum-Kopieren)
 * 3. Handbuch (docs/ANLEITUNG.md)
 */
export function setupHelpModal({ getCommands, notify }) {
  const backdrop = document.getElementById("help-modal-backdrop");
  if (!backdrop) {
    return { open: () => {}, close: () => {}, toggle: () => {}, isOpen: () => false };
  }

  const tabs = [...backdrop.querySelectorAll("[data-help-tab]")];
  const panes = {
    shortcuts: document.getElementById("help-pane-shortcuts"),
    cheatsheet: document.getElementById("help-pane-cheatsheet"),
    handbook: document.getElementById("help-pane-handbook"),
  };
  const searchInput = document.getElementById("help-search-input");
  const shortcutsList = document.getElementById("help-shortcuts-list");
  const cheatList = document.getElementById("help-cheat-list");
  const handbookContent = document.getElementById("help-handbook-content");
  const btnClose = document.getElementById("help-btn-close");

  let activeTab = "shortcuts";
  let handbookRaw = "";

  function setTab(tabId) {
    activeTab = tabId;
    for (const btn of tabs) {
      btn.classList.toggle("is-active", btn.dataset.helpTab === tabId);
    }
    for (const [id, el] of Object.entries(panes)) {
      if (el) el.hidden = id !== tabId;
    }
    renderActiveTab();
  }

  function formatShortcut(sc) {
    return String(sc || "")
      .replace(/Mod-/g, "Strg+")
      .replace(/Shift-/g, "Umschalt+")
      .replace(/Alt-/g, "Alt+");
  }

  function renderShortcuts(q) {
    if (!shortcutsList) return;
    shortcutsList.innerHTML = "";
    const cmds = (getCommands?.() || []).filter((c) => {
      if (!q) return true;
      return (
        String(c.title || "").toLowerCase().includes(q) ||
        String(c.shortcut || "").toLowerCase().includes(q)
      );
    });
    for (const c of cmds) {
      const row = document.createElement("div");
      row.className = "help-row";
      const label = document.createElement("span");
      label.textContent = c.title || c.id;
      const key = document.createElement("kbd");
      key.textContent = c.shortcut ? formatShortcut(c.shortcut) : "—";
      row.append(label, key);
      shortcutsList.append(row);
    }
  }

  function renderCheatsheet(q) {
    if (!cheatList) return;
    cheatList.innerHTML = "";
    const items = CHEATSHEET_ITEMS.filter((it) => {
      if (!q) return true;
      return (
        it.group.toLowerCase().includes(q) ||
        it.syntax.toLowerCase().includes(q) ||
        it.desc.toLowerCase().includes(q)
      );
    });
    for (const it of items) {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "help-cheat-row";
      btn.title = "Klicken zum Kopieren";
      const left = document.createElement("code");
      left.textContent = it.syntax;
      const right = document.createElement("span");
      right.className = "field-hint";
      right.textContent = it.desc;
      btn.append(left, right);
      btn.addEventListener("click", async () => {
        try {
          await navigator.clipboard.writeText(it.syntax);
          notify?.(`Kopiert: ${it.syntax}`);
        } catch {
          notify?.("Kopieren nicht möglich.", true);
        }
      });
      cheatList.append(btn);
    }
  }

  function renderHandbook(q) {
    if (!handbookContent) return;
    if (!handbookRaw) {
      handbookContent.innerHTML = `<p class="field-hint">${
        isTauriRuntime()
          ? "Lade Handbuch…"
          : "Das Offline-Handbuch (docs/ANLEITUNG.md) ist in der Desktop-App verfügbar."
      }</p>`;
      return;
    }
    if (!q) {
      handbookContent.innerHTML = renderMarkdown(handbookRaw);
      return;
    }
    const blocks = handbookRaw
      .split(/\r?\n\s*\r?\n/)
      .filter((blk) => blk.toLowerCase().includes(q));
    handbookContent.innerHTML = blocks.length
      ? renderMarkdown(blocks.join("\n\n"))
      : '<p class="field-hint">Keine Treffer im Handbuch.</p>';
  }

  function renderActiveTab() {
    const q = (searchInput?.value || "").trim().toLowerCase();
    if (activeTab === "shortcuts") renderShortcuts(q);
    else if (activeTab === "cheatsheet") renderCheatsheet(q);
    else if (activeTab === "handbook") renderHandbook(q);
  }

  async function ensureHandbookLoaded() {
    if (handbookRaw || !isTauriRuntime()) return;
    try {
      handbookRaw = (await getHandbookMarkdown()) || "";
    } catch {
      handbookRaw = "Handbuch konnte nicht geladen werden.";
    }
    if (activeTab === "handbook") renderHandbook((searchInput?.value || "").trim().toLowerCase());
  }

  function open(tabId = "shortcuts") {
    backdrop.hidden = false;
    setTab(tabId);
    ensureHandbookLoaded();
    requestAnimationFrame(() => searchInput?.focus());
  }

  function close() {
    backdrop.hidden = true;
  }

  function toggle() {
    if (backdrop.hidden) open(activeTab);
    else close();
  }

  for (const btn of tabs) {
    btn.addEventListener("click", () => setTab(btn.dataset.helpTab));
  }
  searchInput?.addEventListener("input", renderActiveTab);
  btnClose?.addEventListener("click", close);
  backdrop.addEventListener("mousedown", (e) => {
    if (e.target === backdrop) close();
  });
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && !backdrop.hidden) {
      e.preventDefault();
      close();
    }
  });

  return { open, close, toggle, isOpen: () => !backdrop.hidden };
}
