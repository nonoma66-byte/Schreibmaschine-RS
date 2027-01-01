import {
  jumpToEditorPos,
  setCommaHints,
  setFillerHighlights,
  setQuoteHighlights,
  setSpellErrors,
  setUnclosedQuotes,
} from "../editor/editor.js";
import {
  applyAllMarksResolution,
  applyMarkResolution,
  insertCorrectionMark,
  scanCorrectionMarks,
  updateMarkAttrs,
} from "../editor/lektoratMarks.js";
import { analyzeQuotesLocal, resolveQuotePair } from "../editor/smartQuotes.js";
import { loadWasmModule } from "../wasmLoader.js";
import { readPluginConfig, writePluginConfig } from "../api/tauri.js";

const DEFAULT_LOOKUP_SOURCES = [
  { name: "Duden", url: "https://www.duden.de/suchen/dudenonline/{wort}" },
  { name: "DWDS", url: "https://www.dwds.de/wb/{wort}" },
  { name: "Wiktionary", url: "https://de.wiktionary.org/wiki/{wort}" },
  { name: "Wikipedia", url: "https://de.wikipedia.org/wiki/Spezial:Suche?search={wort}" },
];

const KIND_LABELS = {
  ins: "Einfügen",
  del: "Streichen",
  sub: "Ersetzen",
  mark: "Markierung",
  notiz: "Notiz",
};

const PRIO_DOT = {
  hoch: "🔴",
  mittel: "🟡",
  info: "🔵",
};

function matchCase(source, target) {
  if (!source || !target) return target;
  if (source === source.toUpperCase() && source.length > 1) return target.toUpperCase();
  const f = source[0];
  if (f && f === f.toUpperCase() && f !== f.toLowerCase()) {
    return target[0].toUpperCase() + target.slice(1);
  }
  return target;
}

/**
 * Steuert den einheitlichen rechten Rand-Reiter „Lektorat“ (Spec 011):
 * 1. Rechtschreibung (spellbook + ProjectVocabulary)
 * 2. Korrektur (#ins, #del, #sub, #mark, #notiz)
 * 3. Stil & Synonyme (OpenThesaurus + Füllwörter/Wiederholungen/Lesbarkeit)
 * 4. Mikrotypografie (prosa_lexer, keine Anführungszeichen)
 */
export function setupLektoratDrawer({
  getEditorView,
  getProjectDir,
  getProjectLang,
  getProjectTypography,
  saveQuoteStylePreference,
  getManifestPath,
  isTauriRuntime,
  drawers,
  api,
  openResourcesModal,
  notify,
}) {
  let settings = {
    spell_lang: "de_DE",
    spell_squiggles: true,
    repeat_window_words: 25,
    max_sentence_words: 35,
    smart_quotes_typing: true,
    quote_ratio_warn_percent: 30,
    quote_min_words: 3,
    lookup: [...DEFAULT_LOOKUP_SOURCES],
  };
  let activeTab = "spell";
  let focusModeActive = false;
  let lastSpellIssues = [];
  let lastStyleIssues = [];
  let lastMicroMatches = [];
  let lastCommaHints = [];
  let ignoredMicroIds = new Set();
  let ignoredCommaIds = new Set();
  let lastQuoteReport = null;
  let ignoredQuoteIds = new Set();
  let selectedQuoteIds = new Set();
  let prioFilter = new Set(["hoch", "mittel", "info"]);
  let hideDoneMarks = false;
  let spellDebounceTimer = null;
  let styleDebounceTimer = null;
  let activeCursorWord = "";
  let activeCursorRange = null;
  let loadedDicts = [];
  let currentVocab = { project_words: [], personal_words: [] };

  const tabBtns = [...document.querySelectorAll(".lek-tab")];
  const panes = {
    spell: document.getElementById("lek-pane-spell"),
    correction: document.getElementById("lek-pane-correction"),
    style: document.getElementById("lek-pane-style"),
    microtypo: document.getElementById("lek-pane-microtypo"),
    quotes: document.getElementById("lek-pane-quotes"),
  };

  function setTab(tabId) {
    if (!panes[tabId]) return;
    activeTab = tabId;
    for (const btn of tabBtns) {
      const isActive = btn.dataset.lekTab === tabId;
      btn.classList.toggle("is-active", isActive);
      btn.setAttribute("aria-selected", String(isActive));
    }
    for (const [id, el] of Object.entries(panes)) {
      if (el) el.hidden = id !== tabId;
    }
    if (tabId === "correction") renderCorrectionList();
    if (tabId === "microtypo") {
      runMicrotypoScan();
      runCommaScan();
    }
    if (tabId === "quotes") runQuoteScan();
    if (tabId === "style") {
      syncSynonymFromCursor();
      runStyleScan();
    }
    if (tabId === "spell") runSpellcheck();
  }

  for (const btn of tabBtns) {
    btn.addEventListener("click", () => setTab(btn.dataset.lekTab));
  }

  async function persistSettings() {
    if (!isTauriRuntime()) return;
    try {
      await api.saveLektoratSettings(settings);
    } catch {
      // still
    }
  }

  function applySpellSquiggles() {
    const view = getEditorView?.();
    if (!view) return;
    if (!settings.spell_squiggles || focusModeActive) {
      setSpellErrors(view, []);
    } else {
      setSpellErrors(view, lastSpellIssues);
    }
  }

  async function refreshDictionaries() {
    if (!isTauriRuntime()) return;
    try {
      loadedDicts = await api.listDictionaries(getProjectDir?.() || null);
    } catch {
      loadedDicts = [];
    }
    const sel = document.getElementById("lek-spell-lang");
    if (!sel) return;
    const desired = settings.spell_lang || "de_DE";
    sel.innerHTML = "";
    if (loadedDicts.length === 0) {
      for (const fallback of ["de_DE", "de_AT", "de_CH", "en_GB", "en_US", "fr_FR"]) {
        const opt = document.createElement("option");
        opt.value = fallback;
        opt.textContent = `${fallback} (fehlt)`;
        sel.append(opt);
      }
    } else {
      for (const d of loadedDicts) {
        const opt = document.createElement("option");
        opt.value = d.id;
        opt.textContent = d.name;
        sel.append(opt);
      }
      if (!loadedDicts.some((d) => d.id === desired)) {
        settings.spell_lang = loadedDicts[0].id;
      }
    }
    sel.value = settings.spell_lang || "de_DE";
  }

  async function refreshVocabulary() {
    if (!isTauriRuntime()) return;
    try {
      currentVocab = await api.getVocabulary(getProjectDir?.() || null);
    } catch {
      currentVocab = { project_words: [], personal_words: [] };
    }
    renderVocabularyList();
  }

  function renderVocabularyList() {
    const host = document.getElementById("lek-vocab-list");
    if (!host) return;
    host.innerHTML = "";
    const appendGroup = (scope, label, words) => {
      for (const w of words || []) {
        const chip = document.createElement("span");
        chip.className = "lek-vocab-chip";
        const txt = document.createElement("span");
        txt.textContent = `${w}`;
        chip.title = label;
        const rm = document.createElement("button");
        rm.type = "button";
        rm.className = "lek-chip-rm";
        rm.textContent = "×";
        rm.title = `Aus ${label} entfernen`;
        rm.addEventListener("click", async () => {
          try {
            currentVocab = await api.removeVocabularyWord(scope, w, getProjectDir?.() || null);
            renderVocabularyList();
            runSpellcheck();
          } catch (err) {
            notify?.(`Fehler: ${err}`, true);
          }
        });
        chip.append(txt, rm);
        host.append(chip);
      }
    };
    appendGroup("project", "Projektwörterbuch", currentVocab.project_words);
    appendGroup("personal", "Persönliches Wörterbuch", currentVocab.personal_words);
    if (!host.children.length) {
      const hint = document.createElement("span");
      hint.className = "field-hint";
      hint.textContent = "Noch keine eigenen Wörter hinterlegt.";
      host.append(hint);
    }
  }

  function renderSpellIssues(dictFound) {
    const missingBanner = document.getElementById("lek-dict-missing");
    const list = document.getElementById("lek-spell-list");
    const countEl = document.getElementById("lek-spell-count");
    if (missingBanner) missingBanner.hidden = dictFound;
    if (!list) return;
    list.innerHTML = "";
    if (countEl) {
      countEl.textContent = !dictFound
        ? "Kein Wörterbuch"
        : lastSpellIssues.length === 0
          ? "Keine Fehler gefunden"
          : `${lastSpellIssues.length} Fundstelle(n)`;
    }
    if (!dictFound) return;

    const view = getEditorView?.();
    for (const issue of lastSpellIssues) {
      const li = document.createElement("li");
      li.className = "lek-item";

      const head = document.createElement("div");
      head.className = "lek-item-head";
      const wordBtn = document.createElement("button");
      wordBtn.type = "button";
      wordBtn.className = "lek-jump-btn";
      wordBtn.textContent = `${issue.word}`;
      wordBtn.addEventListener("click", () => {
        if (view) jumpToEditorPos(view, issue.from_utf16, issue.to_utf16, { focus: true });
      });
      const loc = document.createElement("span");
      loc.className = "field-hint";
      loc.textContent = `Z. ${issue.line}`;
      head.append(wordBtn, loc);

      const sugRow = document.createElement("div");
      sugRow.className = "lek-chip-row";
      for (const s of (issue.suggestions || []).slice(0, 4)) {
        const sBtn = document.createElement("button");
        sBtn.type = "button";
        sBtn.className = "sm-card-btn";
        sBtn.textContent = s;
        sBtn.addEventListener("click", () => {
          if (!view) return;
          const repl = matchCase(issue.word, s);
          view.dispatch({
            changes: { from: issue.from_utf16, to: issue.to_utf16, insert: repl },
            selection: { anchor: issue.from_utf16 + repl.length },
          });
          view.focus();
          scheduleSpellcheck(150);
        });
        sugRow.append(sBtn);
      }

      const actions = document.createElement("div");
      actions.className = "lek-item-actions";
      const projBtn = document.createElement("button");
      projBtn.type = "button";
      projBtn.className = "sm-card-btn";
      projBtn.textContent = "+ Projekt";
      projBtn.disabled = !getProjectDir?.();
      projBtn.addEventListener("click", () => addVocabWord("project", issue.word));

      const globBtn = document.createElement("button");
      globBtn.type = "button";
      globBtn.className = "sm-card-btn";
      globBtn.textContent = "+ Global";
      globBtn.addEventListener("click", () => addVocabWord("personal", issue.word));

      actions.append(projBtn, globBtn);
      li.append(head, sugRow, actions);
      list.append(li);
    }
  }

  async function runSpellcheck() {
    if (!isTauriRuntime()) return;
    const view = getEditorView?.();
    if (!view) return;
    try {
      const res = await api.spellcheckDocument(
        view.state.doc.toString(),
        settings.spell_lang || "de_DE",
        getProjectDir?.() || null,
      );
      lastSpellIssues = res?.issues || [];
      applySpellSquiggles();
      renderSpellIssues(Boolean(res?.dict_found));
    } catch (err) {
      notify?.(`Rechtschreibung fehlgeschlagen: ${err}`, true);
    }
  }

  function scheduleSpellcheck(delay = 650) {
    if (spellDebounceTimer) clearTimeout(spellDebounceTimer);
    spellDebounceTimer = setTimeout(() => {
      if (settings.spell_squiggles || activeTab === "spell") {
        runSpellcheck();
      }
    }, delay);
  }

  async function addVocabWord(scope, word) {
    const clean = String(word || "").trim();
    if (!clean) return;
    try {
      currentVocab = await api.addVocabularyWord(scope, clean, getProjectDir?.() || null);
      renderVocabularyList();
      notify?.(`„${clean}“ ins ${scope === "project" ? "Projekt" : "persönliche "}Wörterbuch aufgenommen.`);
      await runSpellcheck();
    } catch (err) {
      notify?.(`Wörterbuch-Fehler: ${err}`, true);
    }
  }

  // --- Sub-Tab 2: Korrektur ---
  function getFilteredCorrectionMarks() {
    const view = getEditorView?.();
    if (!view) return [];
    const all = scanCorrectionMarks(view.state.doc.toString());
    return all.filter((m) => prioFilter.has(m.prio) && (!hideDoneMarks || !m.erledigt));
  }

  function renderCorrectionList() {
    const view = getEditorView?.();
    const list = document.getElementById("lek-corr-list");
    const countEl = document.getElementById("lek-corr-count");
    if (!list || !view) return;

    const marks = getFilteredCorrectionMarks();
    if (countEl) {
      countEl.textContent = marks.length === 0 ? "Keine Markierungen" : `${marks.length} Markierung(en)`;
    }
    list.innerHTML = "";

    for (const m of marks) {
      const li = document.createElement("li");
      li.className = `lek-item lek-corr-item prio-${m.prio}${m.erledigt ? " is-done" : ""}`;

      const head = document.createElement("div");
      head.className = "lek-item-head";
      const jump = document.createElement("button");
      jump.type = "button";
      jump.className = "lek-jump-btn";
      jump.textContent = `${PRIO_DOT[m.prio] || "🟡"} ${KIND_LABELS[m.kind] || m.kind}`;
      jump.addEventListener("click", () => {
        jumpToEditorPos(view, m.from, m.to, { focus: true });
      });
      const loc = document.createElement("span");
      loc.className = "field-hint";
      loc.textContent = `Z. ${m.line}`;
      head.append(jump, loc);

      const preview = document.createElement("div");
      preview.className = "lek-preview";
      preview.textContent =
        m.kind === "sub"
          ? `${m.body1} → ${m.body2}`
          : m.body1 || "(leer)";

      const actions = document.createElement("div");
      actions.className = "lek-item-actions";
      if (m.kind !== "notiz") {
        const acc = document.createElement("button");
        acc.type = "button";
        acc.className = "sm-card-btn";
        acc.textContent = "Annehmen";
        acc.addEventListener("click", () => {
          applyMarkResolution(view, m, "accept");
          renderCorrectionList();
        });
        const rej = document.createElement("button");
        rej.type = "button";
        rej.className = "sm-card-btn";
        rej.textContent = "Ablehnen";
        rej.addEventListener("click", () => {
          applyMarkResolution(view, m, "reject");
          renderCorrectionList();
        });
        actions.append(acc, rej);
      }
      const doneBtn = document.createElement("button");
      doneBtn.type = "button";
      doneBtn.className = "sm-card-btn";
      doneBtn.textContent = m.erledigt ? "Öffnen" : "Erledigt";
      doneBtn.addEventListener("click", () => {
        updateMarkAttrs(view, m, { erledigt: !m.erledigt });
        renderCorrectionList();
      });
      actions.append(doneBtn);

      li.append(head, preview, actions);
      if (m.notiz) {
        const noteEl = document.createElement("div");
        noteEl.className = "field-hint";
        noteEl.textContent = `Hinweis: ${m.notiz}`;
        li.append(noteEl);
      }
      list.append(li);
    }
  }

  // --- Sub-Tab 3: Stil & Synonyme ---
  async function runSynonymSearch(word) {
    const host = document.getElementById("lek-syn-results");
    if (!host || !isTauriRuntime()) return;
    const clean = String(word || "").trim();
    if (!clean) {
      host.innerHTML = `<span class="field-hint">Wort eingeben oder im Text anklicken.</span>`;
      return;
    }
    try {
      const res = await api.lookupSynonyms(clean, getProjectDir?.() || null);
      host.innerHTML = "";
      if (!res?.thesaurus_found) {
        const hint = document.createElement("p");
        hint.className = "field-hint";
        hint.textContent = "OpenThesaurus ist noch nicht installiert.";
        const btn = document.createElement("button");
        btn.type = "button";
        btn.className = "btn sm-btn";
        btn.textContent = "Ressourcen-Manager öffnen…";
        btn.addEventListener("click", () => openResourcesModal?.());
        host.append(hint, btn);
        return;
      }
      if (!res.groups || res.groups.length === 0) {
        host.innerHTML = `<span class="field-hint">Keine Synonyme für „${clean}“ gefunden.</span>`;
        return;
      }
      const view = getEditorView?.();
      res.groups.forEach((group, idx) => {
        const wrap = document.createElement("div");
        wrap.className = "lek-syn-group";
        const lbl = document.createElement("div");
        lbl.className = "section-label";
        lbl.textContent = `Bedeutung ${idx + 1}`;
        const row = document.createElement("div");
        row.className = "lek-chip-row";
        for (const entry of group.entries || []) {
          const btn = document.createElement("button");
          btn.type = "button";
          btn.className = "sm-card-btn";
          btn.textContent = entry.display || entry.term;
          btn.addEventListener("click", () => {
            if (view && activeCursorRange && activeCursorWord.toLowerCase() === clean.toLowerCase()) {
              const repl = matchCase(activeCursorWord, entry.term);
              view.dispatch({
                changes: { from: activeCursorRange.from, to: activeCursorRange.to, insert: repl },
                selection: { anchor: activeCursorRange.from + repl.length },
              });
              view.focus();
            } else {
              navigator.clipboard?.writeText(entry.term).catch(() => {});
              notify?.(`Synonym kopiert: ${entry.term}`);
            }
          });
          row.append(btn);
        }
        wrap.append(lbl, row);
        host.append(wrap);
      });
    } catch (err) {
      host.innerHTML = `<span class="field-hint">Fehler: ${err}</span>`;
    }
  }

  function syncSynonymFromCursor() {
    const view = getEditorView?.();
    if (!view) return;
    const head = view.state.selection.main.head;
    const line = view.state.doc.lineAt(head);
    const rel = head - line.from;
    const text = line.text;
    const isWord = (ch) => /[\p{L}]/u.test(ch);
    let lo = rel;
    let hi = rel;
    while (lo > 0 && isWord(text[lo - 1])) lo -= 1;
    while (hi < text.length && isWord(text[hi])) hi += 1;
    const word = text.slice(lo, hi);
    if (word.length >= 2) {
      activeCursorWord = word;
      activeCursorRange = { from: line.from + lo, to: line.from + hi };
      const inp = document.getElementById("lek-syn-input");
      if (inp && document.activeElement !== inp) {
        inp.value = word;
        if (activeTab === "style") runSynonymSearch(word);
      }
    }
  }

  function getStyleOpts() {
    return {
      check_fillers: document.getElementById("lek-style-fillers")?.checked ?? true,
      check_repetitions: document.getElementById("lek-style-repeats")?.checked ?? true,
      check_long_sentences: document.getElementById("lek-style-long")?.checked ?? true,
      check_sentence_starts: document.getElementById("lek-style-starts")?.checked ?? true,
      repeat_window_words: parseInt(document.getElementById("lek-style-window")?.value || "25", 10) || 25,
      max_sentence_words: parseInt(document.getElementById("lek-style-maxlen")?.value || "35", 10) || 35,
    };
  }

  function renderStyleIssues() {
    const list = document.getElementById("lek-style-list");
    const countEl = document.getElementById("lek-style-count");
    const view = getEditorView?.();
    if (!list || !view) return;
    const hlFillers = document.getElementById("lek-style-hl")?.checked ?? false;
    setFillerHighlights(
      view,
      hlFillers && !focusModeActive ? lastStyleIssues.filter((i) => i.kind === "filler") : [],
    );
    if (countEl) {
      countEl.textContent =
        lastStyleIssues.length === 0 ? "Keine Stil-Hinweise" : `${lastStyleIssues.length} Hinweis(e)`;
    }
    list.innerHTML = "";
    for (const issue of lastStyleIssues.slice(0, 120)) {
      const li = document.createElement("li");
      li.className = "lek-item";
      const head = document.createElement("div");
      head.className = "lek-item-head";
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "lek-jump-btn";
      btn.textContent = issue.message;
      btn.addEventListener("click", () => {
        jumpToEditorPos(view, issue.from_utf16, issue.to_utf16, { focus: true });
      });
      const loc = document.createElement("span");
      loc.className = "field-hint";
      loc.textContent = `Z. ${issue.line}`;
      head.append(btn, loc);

      const snip = document.createElement("div");
      snip.className = "lek-preview";
      snip.textContent = issue.snippet;
      li.append(head, snip);
      list.append(li);
    }
  }

  async function runStyleScan() {
    if (!isTauriRuntime()) return;
    const view = getEditorView?.();
    if (!view) return;
    try {
      lastStyleIssues = await api.analyzeStyle(
        view.state.doc.toString(),
        getProjectDir?.() || null,
        getStyleOpts(),
      );
      renderStyleIssues();
    } catch (err) {
      notify?.(`Stilprüfung fehlgeschlagen: ${err}`, true);
    }
  }

  // --- Sub-Tab 4: Mikrotypografie v2 (WASM, Spec 028) ---
  const MICRO_GROUP_IDS = [
    "date",
    "name_addr",
    "num_unit",
    "dash_range",
    "punct",
    "abbr_ref",
    "typst",
    "nerd",
  ];

  let microConfigLoaded = false;

  async function loadMicroConfigIntoUi() {
    if (microConfigLoaded || !isTauriRuntime()) return;
    microConfigLoaded = true;
    try {
      const cfg = (await readPluginConfig("mikrotypografie")) || {};
      const m = cfg.mikrotypografie || cfg;
      const profileSel = document.getElementById("lek-micro-profile");
      if (profileSel && (m.profile === "buchsatz" || m.profile === "feinsatz")) {
        profileSel.value = m.profile;
      }
      for (const g of MICRO_GROUP_IDS) {
        const cb = document.getElementById(`lek-micro-g-${g}`);
        if (!cb) continue;
        if (typeof m.groups?.[g] === "boolean") {
          cb.checked = m.groups[g];
        } else if (g === "nerd" && m.profile === "feinsatz") {
          cb.checked = true;
        }
      }
    } catch {
      // Defaults beibehalten
    }
  }

  function getMicroOpts() {
    const profile = document.getElementById("lek-micro-profile")?.value || "buchsatz";
    const groups = {};
    for (const g of MICRO_GROUP_IDS) {
      const cb = document.getElementById(`lek-micro-g-${g}`);
      groups[g] = cb ? cb.checked : g !== "nerd";
    }
    return {
      profile,
      date_space: "nbsp",
      numeric_date: "preserve",
      dim_space: "nnbsp",
      austrian_months: true,
      tight_year_ranges: true,
      archive_signature_guard: true,
      proper_nouns_mode: "review",
      groups,
    };
  }

  async function persistMicroConfig(opts) {
    if (!isTauriRuntime()) return;
    try {
      const prev = (await readPluginConfig("mikrotypografie")) || {};
      const prevInner = prev.mikrotypografie || {};
      await writePluginConfig("mikrotypografie", {
        ...prev,
        mikrotypografie: {
          ...prevInner,
          profile: opts.profile,
          groups: opts.groups,
        },
      });
    } catch {
      // Nicht blockierend
    }
  }

  function microFindingId(f) {
    return `${f.rule_id}:${f.start}:${f.end}`;
  }

  function renderMicroMatches() {
    const list = document.getElementById("lek-micro-list");
    const countEl = document.getElementById("lek-micro-count");
    const view = getEditorView?.();
    if (!list || !view) return;
    const visible = lastMicroMatches.filter((m) => !ignoredMicroIds.has(m.id));
    const safeCount = visible.filter((m) => m.safe).length;
    const reviewCount = visible.length - safeCount;
    if (countEl) {
      countEl.textContent =
        visible.length === 0
          ? "Alles sauber"
          : `${safeCount} sicher · ${reviewCount} prüfen`;
    }
    list.innerHTML = "";
    const docLen = view.state.doc.length;
    for (const m of visible) {
      const li = document.createElement("li");
      li.className = m.safe ? "lek-item" : "lek-item lek-item-review";
      const head = document.createElement("div");
      head.className = "lek-item-head";
      const jump = document.createElement("button");
      jump.type = "button";
      jump.className = "lek-jump-btn";
      jump.textContent = m.rule_label;
      jump.addEventListener("click", () => {
        jumpToEditorPos(view, m.from_utf16, m.to_utf16, { focus: true });
      });
      const badge = document.createElement("span");
      badge.className = "field-hint";
      const lineNum = view.state.doc.lineAt(Math.min(m.from_utf16, docLen)).number;
      badge.textContent = `${m.safe ? "Sicher" : "Prüfen"} · Z. ${lineNum}`;
      head.append(jump, badge);

      const diff = document.createElement("div");
      diff.className = "lek-preview lek-micro-diff";
      const fmtVis = (s) =>
        String(s)
          .replace(/\u202f/g, "⍽")
          .replace(/\u00a0/g, "·")
          .replace(/\u2011/g, "‑")
          .replace(/\u200c/g, "¦")
          .replace(/ /g, "␣");
      diff.textContent = `${fmtVis(m.before)}  →  ${fmtVis(m.after || "∅")}`;

      const actions = document.createElement("div");
      actions.className = "lek-item-actions";
      const applyBtn = document.createElement("button");
      applyBtn.type = "button";
      applyBtn.className = "sm-card-btn";
      applyBtn.textContent = "Übernehmen";
      applyBtn.addEventListener("click", () => {
        view.dispatch({
          changes: { from: m.from_utf16, to: m.to_utf16, insert: m.after },
          selection: { anchor: m.from_utf16 + m.after.length },
        });
        view.focus();
        runMicrotypoScan();
      });
      const ignBtn = document.createElement("button");
      ignBtn.type = "button";
      ignBtn.className = "sm-card-btn";
      ignBtn.textContent = "Ignorieren";
      ignBtn.addEventListener("click", () => {
        ignoredMicroIds.add(m.id);
        renderMicroMatches();
      });
      actions.append(applyBtn, ignBtn);

      li.append(head, diff, actions);
      list.append(li);
    }
  }

  async function runMicrotypoScan() {
    const view = getEditorView?.();
    if (!view) return;
    await loadMicroConfigIntoUi();
    const opts = getMicroOpts();
    try {
      const mod = await loadWasmModule({
        pluginId: "mikrotypografie",
        file: "mikrotypo.wasm",
      });
      const res = mod.callJson("analyze", {
        text: view.state.doc.toString(),
        options: opts,
      });
      if (res?.error) {
        notify?.(`Mikrotypografie-Fehler: ${res.error}`, true);
        return;
      }
      lastMicroMatches = (res?.findings || []).map((f) => ({
        id: microFindingId(f),
        rule: f.rule_id,
        rule_label: f.reason || f.rule_id,
        before: f.original,
        after: f.replacement,
        from_utf16: f.start,
        to_utf16: f.end,
        safe: f.confidence === "safe",
      }));
      renderMicroMatches();
    } catch (err) {
      notify?.(`Mikrotypografie-WASM konnte nicht geladen werden: ${err?.message || err}`, true);
    }
  }

  function applyAllSafeMicrotypo() {
    const view = getEditorView?.();
    if (!view) return;
    const safe = lastMicroMatches
      .filter((m) => m.safe && !ignoredMicroIds.has(m.id))
      .sort((a, b) => b.from_utf16 - a.from_utf16);
    if (safe.length === 0) {
      notify?.("Keine offenen sicheren Korrekturen.");
      return;
    }
    const changes = safe.map((m) => ({
      from: m.from_utf16,
      to: m.to_utf16,
      insert: m.after,
    }));
    // Einzelner Strg+Z-Schritt
    view.dispatch({ changes });
    view.focus();
    notify?.(`Mikrotypografie: ${safe.length} sichere Stelle(n) angewendet (1 Undo-Schritt).`);
    runMicrotypoScan();
  }

  // --- Spec 012: 80/20-Kommavorschläge ---
  function renderCommaHints() {
    const view = getEditorView?.();
    const list = document.getElementById("lek-comma-list");
    const countEl = document.getElementById("lek-comma-count");
    if (!list || !view) return;
    const visible = lastCommaHints.filter((h) => !ignoredCommaIds.has(h.id));
    const showDots = document.getElementById("lek-comma-dots")?.checked ?? true;
    setCommaHints(view, showDots && !focusModeActive ? visible : []);
    if (countEl) {
      countEl.textContent = visible.length === 0 ? "Keine Vorschläge" : `${visible.length} Vorschlag`;
    }
    list.innerHTML = "";
    for (const h of visible) {
      const li = document.createElement("li");
      li.className = "lek-item lek-comma-item";
      const head = document.createElement("div");
      head.className = "lek-item-head";
      const jump = document.createElement("button");
      jump.type = "button";
      jump.className = "lek-jump-btn";
      jump.textContent = h.message;
      jump.addEventListener("click", () => jumpToEditorPos(view, h.start, h.end, { focus: true }));
      const headRight = document.createElement("span");
      headRight.style.display = "inline-flex";
      headRight.style.gap = "4px";
      headRight.style.alignItems = "center";
      if (h.source === "Ai") {
        const aiBadge = document.createElement("span");
        aiBadge.className = "tc-badge-ai";
        aiBadge.textContent = "KI";
        headRight.append(aiBadge);
      }
      const loc = document.createElement("span");
      loc.className = "field-hint";
      loc.textContent = `Z. ${h.line}`;
      headRight.append(loc);
      head.append(jump, headRight);

      const ctx = document.createElement("div");
      ctx.className = "lek-preview";
      ctx.textContent = `${h.context_before}[,]${h.context_after}`;

      const actions = document.createElement("div");
      actions.className = "lek-item-actions";
      const applyBtn = document.createElement("button");
      applyBtn.type = "button";
      applyBtn.className = "sm-card-btn";
      applyBtn.textContent = "Komma setzen";
      applyBtn.addEventListener("click", () => {
        view.dispatch({
          changes: { from: h.start, to: h.end, insert: h.suggestion || "," },
          selection: { anchor: h.start + 1 },
        });
        view.focus();
        runCommaScan();
      });
      const ignBtn = document.createElement("button");
      ignBtn.type = "button";
      ignBtn.className = "sm-card-btn";
      ignBtn.textContent = "Ignorieren";
      ignBtn.addEventListener("click", () => {
        ignoredCommaIds.add(h.id);
        renderCommaHints();
      });
      actions.append(applyBtn, ignBtn);

      li.append(head, ctx, actions);
      list.append(li);
    }
  }

  async function runCommaScan() {
    const view = getEditorView?.();
    if (!view || !isTauriRuntime()) {
      renderCommaHints();
      return;
    }
    try {
      const useAi = Boolean(document.getElementById("lek-comma-ai")?.checked);
      if (useAi && api.textCoreCheckCommas) {
        lastCommaHints = await api.textCoreCheckCommas(view.state.doc.toString(), true);
      } else {
        lastCommaHints = await api.analyzeCommas(view.state.doc.toString());
      }
      renderCommaHints();
    } catch (err) {
      notify?.(`Komma-Prüfung fehlgeschlagen: ${err}`, true);
    }
  }

  // --- Spec 012: Zitate & Belege ---
  function getEffectiveQuoteStyleChoice() {
    const val = document.getElementById("lek-quote-style")?.value || "auto";
    return val === "auto" ? null : val;
  }

  function italicizeQuotesChangeList(docText, quotes, italicizeMarks) {
    const sorted = [...quotes].sort((a, b) => b.from_utf16 - a.from_utf16);
    const changes = [];
    for (const q of sorted) {
      if (q.is_italic) continue;
      if (q.is_multiline) {
        if (italicizeMarks) {
          changes.push({
            from: q.from_utf16,
            to: q.to_utf16,
            insert: `#emph[${docText.slice(q.from_utf16, q.to_utf16)}]`,
          });
        } else {
          changes.push({
            from: q.inner_from_utf16,
            to: q.inner_to_utf16,
            insert: `#emph[${docText.slice(q.inner_from_utf16, q.inner_to_utf16)}]`,
          });
        }
      } else if (italicizeMarks) {
        changes.push({
          from: q.from_utf16,
          to: q.to_utf16,
          insert: `_${docText.slice(q.from_utf16, q.to_utf16)}_`,
        });
      } else {
        changes.push({
          from: q.inner_from_utf16,
          to: q.inner_to_utf16,
          insert: `_${docText.slice(q.inner_from_utf16, q.inner_to_utf16)}_`,
        });
      }
    }
    return changes;
  }

  function renderQuoteReport() {
    const view = getEditorView?.();
    const list = document.getElementById("lek-quote-list");
    const summaryEl = document.getElementById("lek-quote-summary");
    const fillEl = document.getElementById("lek-quote-bar-fill");
    const unclosedBox = document.getElementById("lek-quote-unclosed");
    if (!view || !list) return;

    const report = lastQuoteReport;
    if (!report) {
      list.innerHTML = "";
      return;
    }

    const ratio = Number(report.quote_ratio_percent) || 0;
    const warnThreshold = Number(settings.quote_ratio_warn_percent) || 30;
    if (summaryEl) {
      summaryEl.textContent = `${report.quotes.length} Zitate · ${report.quoted_words} von ${report.total_words} Wörtern (${ratio.toFixed(1).replace(".", ",")} %)`;
    }
    if (fillEl) {
      fillEl.style.width = `${Math.min(100, ratio)}%`;
      fillEl.classList.toggle("is-warn", ratio >= warnThreshold);
    }

    // Offene Anführungszeichen (mehrzeilenfester Zustandsautomat)
    if (unclosedBox) {
      const unclosed = report.unclosed || [];
      setUnclosedQuotes(view, unclosed);
      if (unclosed.length === 0) {
        unclosedBox.hidden = true;
        unclosedBox.innerHTML = "";
      } else {
        unclosedBox.hidden = false;
        unclosedBox.innerHTML = "";
        for (const u of unclosed) {
          const row = document.createElement("div");
          row.className = "lek-item-head";
          const txt = document.createElement("span");
          txt.className = "field-hint";
          txt.textContent = `⚠ Fehlendes schließendes Zeichen (geöffnet Z. ${u.line}: ${u.open_char})`;
          const btn = document.createElement("button");
          btn.type = "button";
          btn.className = "sm-card-btn";
          btn.textContent = "→ Öffnung";
          btn.addEventListener("click", () => jumpToEditorPos(view, u.from_utf16, u.to_utf16, { focus: true }));
          row.append(txt, btn);
          unclosedBox.append(row);
        }
      }
    }

    const hlActive = document.getElementById("lek-quote-hl")?.checked ?? false;
    setQuoteHighlights(view, hlActive && !focusModeActive ? report.quotes : []);

    const minWords = Math.max(1, parseInt(document.getElementById("lek-quote-min-words")?.value || "3", 10) || 1);
    const filter = document.getElementById("lek-quote-filter")?.value || "all";

    const visible = (report.quotes || []).filter((q) => {
      if (ignoredQuoteIds.has(q.id)) return false;
      if (q.word_count < minWords) return false;
      if (filter === "not-italic" && q.is_italic) return false;
      if (filter === "no-cite" && q.has_citation) return false;
      return true;
    });

    list.innerHTML = "";
    if (visible.length === 0) {
      const empty = document.createElement("li");
      empty.className = "field-hint";
      empty.textContent = "Keine passenden Zitate gefunden.";
      list.append(empty);
      return;
    }

    const italicizeMarks = document.getElementById("lek-italicize-qmarks")?.checked ?? false;
    for (const q of visible) {
      const li = document.createElement("li");
      li.className = "lek-item lek-quote-item";

      const head = document.createElement("div");
      head.className = "lek-item-head";
      const left = document.createElement("label");
      left.className = "check-row";
      left.style.margin = "0";
      const cb = document.createElement("input");
      cb.type = "checkbox";
      cb.checked = selectedQuoteIds.has(q.id);
      cb.disabled = q.is_italic;
      cb.addEventListener("change", () => {
        if (cb.checked) selectedQuoteIds.add(q.id);
        else selectedQuoteIds.delete(q.id);
      });
      const lbl = document.createElement("span");
      lbl.textContent = `Z. ${q.line}${q.is_multiline ? `–${q.end_line}` : ""} · ${q.word_count} W.`;
      left.append(cb, lbl);

      const badges = document.createElement("div");
      badges.className = "lek-chip-row";
      if (!q.is_italic) {
        const b = document.createElement("span");
        b.className = "lek-badge";
        b.textContent = "Nicht kursiv";
        badges.append(b);
      }
      if (!q.has_citation) {
        const b = document.createElement("span");
        b.className = "lek-badge is-warn";
        b.textContent = "⚠ Kein Beleg";
        badges.append(b);
      }
      head.append(left, badges);

      const prev = document.createElement("div");
      prev.className = "lek-preview";
      prev.textContent = `${q.open_char}${q.preview}${q.close_char}`;

      const actions = document.createElement("div");
      actions.className = "lek-item-actions";
      const jumpBtn = document.createElement("button");
      jumpBtn.type = "button";
      jumpBtn.className = "sm-card-btn";
      jumpBtn.textContent = "→ Springen";
      jumpBtn.addEventListener("click", () => jumpToEditorPos(view, q.from_utf16, q.to_utf16, { focus: true }));
      actions.append(jumpBtn);

      if (!q.is_italic) {
        const itBtn = document.createElement("button");
        itBtn.type = "button";
        itBtn.className = "sm-card-btn";
        itBtn.textContent = "Kursiv";
        itBtn.addEventListener("click", () => {
          const changes = italicizeQuotesChangeList(view.state.doc.toString(), [q], italicizeMarks);
          if (changes.length > 0) view.dispatch({ changes });
          view.focus();
          runQuoteScan();
        });
        actions.append(itBtn);
      }

      if (!q.has_citation) {
        const reqBtn = document.createElement("button");
        reqBtn.type = "button";
        reqBtn.className = "sm-card-btn";
        reqBtn.textContent = "💬 Beleg anfordern";
        reqBtn.addEventListener("click", () => {
          const note = `#notiz(prio: "hoch")[Quellenbeleg fehlt]`;
          view.dispatch({
            changes: { from: q.to_utf16, to: q.to_utf16, insert: note },
            selection: { anchor: q.to_utf16 + note.length },
          });
          view.focus();
          runQuoteScan();
        });
        const fnBtn = document.createElement("button");
        fnBtn.type = "button";
        fnBtn.className = "sm-card-btn";
        fnBtn.textContent = "+ Fußnote";
        fnBtn.addEventListener("click", () => {
          const snippet = "#footnote[]";
          view.dispatch({
            changes: { from: q.to_utf16, to: q.to_utf16, insert: snippet },
            selection: { anchor: q.to_utf16 + "#footnote[".length },
          });
          view.focus();
        });
        actions.append(reqBtn, fnBtn);
      }

      const ignBtn = document.createElement("button");
      ignBtn.type = "button";
      ignBtn.className = "sm-card-btn";
      ignBtn.textContent = "Ignorieren";
      ignBtn.addEventListener("click", () => {
        ignoredQuoteIds.add(q.id);
        selectedQuoteIds.delete(q.id);
        renderQuoteReport();
      });
      actions.append(ignBtn);

      li.append(head, prev, actions);
      list.append(li);
    }
  }

  async function runQuoteScan() {
    const view = getEditorView?.();
    if (!view) return;
    const text = view.state.doc.toString();
    const lang = getProjectLang?.() || "de";
    const choice = getEffectiveQuoteStyleChoice() || getProjectTypography?.()?.quotes || null;
    if (!isTauriRuntime()) {
      const pair = resolveQuotePair({ lang, projectQuotes: choice, docText: text });
      lastQuoteReport = analyzeQuotesLocal(text, pair);
      renderQuoteReport();
      return;
    }
    try {
      lastQuoteReport = await api.analyzeQuotes(text, lang, choice);
      renderQuoteReport();
    } catch (err) {
      notify?.(`Zitate-Prüfung fehlgeschlagen: ${err}`, true);
    }
  }

  function convertDocumentQuotes() {
    const view = getEditorView?.();
    if (!view || !lastQuoteReport) return;
    const convs = [...(lastQuoteReport.conversions || [])].sort((a, b) => b.from_utf16 - a.from_utf16);
    if (convs.length === 0) {
      notify?.("Alle Anführungszeichen entsprechen bereits dem gewählten Stil.");
      return;
    }
    const changes = convs.map((c) => ({ from: c.from_utf16, to: c.to_utf16, insert: c.after }));
    // 1 Undo-Schritt
    view.dispatch({ changes });
    view.focus();
    notify?.(`${Math.round(convs.length / 2)} Zitat(e) auf ${lastQuoteReport.target_style?.label || "Stil"} umgestellt.`);
    runQuoteScan();
  }

  // Controls binden
  document.getElementById("lek-spell-lang")?.addEventListener("change", (e) => {
    settings.spell_lang = e.target.value;
    persistSettings();
    runSpellcheck();
  });
  document.getElementById("lek-spell-squiggles")?.addEventListener("change", (e) => {
    settings.spell_squiggles = e.target.checked;
    persistSettings();
    applySpellSquiggles();
  });
  document.getElementById("lek-btn-spell-check")?.addEventListener("click", runSpellcheck);
  document.getElementById("lek-btn-open-resources")?.addEventListener("click", () => openResourcesModal?.());
  document.getElementById("lek-btn-open-dicts")?.addEventListener("click", async () => {
    try {
      await api.openDictsFolder();
    } catch (err) {
      notify?.(`Ordner konnte nicht geöffnet werden: ${err}`, true);
    }
  });

  // Korrektur-Buttons & Filter
  document.querySelectorAll("[data-corr-insert]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const view = getEditorView?.();
      const prio = document.getElementById("lek-corr-prio")?.value || "mittel";
      insertCorrectionMark(view, btn.dataset.corrInsert, { prio });
      renderCorrectionList();
    });
  });
  document.querySelectorAll("[data-prio-filter]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const p = btn.dataset.prioFilter;
      if (prioFilter.has(p)) prioFilter.delete(p);
      else prioFilter.add(p);
      btn.classList.toggle("is-active", prioFilter.has(p));
      renderCorrectionList();
    });
  });
  document.getElementById("lek-corr-hide-done")?.addEventListener("change", (e) => {
    hideDoneMarks = e.target.checked;
    renderCorrectionList();
  });
  document.getElementById("lek-corr-accept-all")?.addEventListener("click", () => {
    const view = getEditorView?.();
    const marks = getFilteredCorrectionMarks().filter((m) => m.kind !== "notiz");
    applyAllMarksResolution(view, marks, "accept");
    renderCorrectionList();
  });
  document.getElementById("lek-corr-reject-all")?.addEventListener("click", () => {
    const view = getEditorView?.();
    const marks = getFilteredCorrectionMarks();
    applyAllMarksResolution(view, marks, "reject");
    renderCorrectionList();
  });

  // Synonyme & Stil
  document.getElementById("lek-syn-search")?.addEventListener("click", () => {
    const q = document.getElementById("lek-syn-input")?.value || "";
    runSynonymSearch(q);
  });
  document.getElementById("lek-syn-input")?.addEventListener("keydown", (e) => {
    if (e.key === "Enter") {
      e.preventDefault();
      runSynonymSearch(e.target.value);
    }
  });
  document.getElementById("lek-btn-style-scan")?.addEventListener("click", runStyleScan);
  ["lek-style-fillers", "lek-style-repeats", "lek-style-long", "lek-style-starts", "lek-style-window", "lek-style-maxlen"].forEach((id) => {
    document.getElementById(id)?.addEventListener("change", () => {
      settings.repeat_window_words = getStyleOpts().repeat_window_words;
      settings.max_sentence_words = getStyleOpts().max_sentence_words;
      persistSettings();
      runStyleScan();
    });
  });
  document.getElementById("lek-style-hl")?.addEventListener("change", renderStyleIssues);

  // Mikrotypografie v2 (WASM)
  document.getElementById("lek-micro-profile")?.addEventListener("change", (e) => {
    const nerdCb = document.getElementById("lek-micro-g-nerd");
    if (nerdCb) nerdCb.checked = e.target.value === "feinsatz";
    ignoredMicroIds.clear();
    persistMicroConfig(getMicroOpts());
    runMicrotypoScan();
  });
  MICRO_GROUP_IDS.forEach((g) => {
    document.getElementById(`lek-micro-g-${g}`)?.addEventListener("change", () => {
      ignoredMicroIds.clear();
      persistMicroConfig(getMicroOpts());
      runMicrotypoScan();
    });
  });
  document.getElementById("lek-btn-micro-scan")?.addEventListener("click", () => {
    ignoredMicroIds.clear();
    runMicrotypoScan();
  });
  document.getElementById("lek-btn-micro-apply-all")?.addEventListener("click", applyAllSafeMicrotypo);
  document.getElementById("lek-btn-comma-scan")?.addEventListener("click", () => {
    ignoredCommaIds.clear();
    runCommaScan();
  });
  document.getElementById("lek-comma-dots")?.addEventListener("change", renderCommaHints);

  // Zitate & Belege (Spec 012)
  document.getElementById("lek-quote-style")?.addEventListener("change", () => runQuoteScan());
  document.getElementById("lek-smart-quotes")?.addEventListener("change", (e) => {
    settings.smart_quotes_typing = e.target.checked;
    persistSettings();
  });
  document.getElementById("lek-italicize-qmarks")?.addEventListener("change", () => {
    // Im Projekt bei „Stil sichern“ dauerhaft geschrieben
  });
  document.getElementById("lek-btn-quote-save-style")?.addEventListener("click", async () => {
    const style = getEffectiveQuoteStyleChoice() || "";
    const italicize = document.getElementById("lek-italicize-qmarks")?.checked ?? false;
    await saveQuoteStylePreference?.({ quotes: style || null, italicize_quote_marks: italicize });
    runQuoteScan();
  });
  document.getElementById("lek-btn-quote-convert-doc")?.addEventListener("click", convertDocumentQuotes);
  document.getElementById("lek-btn-quote-convert-proj")?.addEventListener("click", async () => {
    const manifestPath = getManifestPath?.();
    const previewBox = document.getElementById("lek-quote-conv-preview");
    if (!manifestPath || !isTauriRuntime()) {
      notify?.("Bitte zuerst ein Projekt öffnen, um projektweit umzustellen.", true);
      return;
    }
    const target = getEffectiveQuoteStyleChoice() || lastQuoteReport?.target_style?.id || "de-standard";
    try {
      const files = await api.previewProjectQuotes(manifestPath, target);
      if (!previewBox) return;
      if (!files || files.length === 0) {
        previewBox.hidden = false;
        previewBox.textContent = "Alle Kapitel nutzen bereits diesen Stil.";
        return;
      }
      previewBox.hidden = false;
      previewBox.innerHTML = "";
      const info = document.createElement("div");
      info.className = "field-hint";
      info.textContent = `${files.length} Datei(en) würden auf „${target}“ umgestellt (vorher Auto-Snapshot):`;
      const ul = document.createElement("ul");
      ul.className = "lek-list";
      for (const f of files) {
        const li = document.createElement("li");
        li.className = "field-hint";
        li.textContent = `${f.file}: ${f.changes} Zitat(e)`;
        ul.append(li);
      }
      const goBtn = document.createElement("button");
      goBtn.type = "button";
      goBtn.className = "btn btn-primary sm-btn";
      goBtn.textContent = "Jetzt umstellen";
      goBtn.addEventListener("click", async () => {
        try {
          const res = await api.convertProjectQuotes(manifestPath, target);
          previewBox.hidden = true;
          notify?.(`Projekt umgestellt: ${res.replacements} Zitat(e) in ${res.files_changed} Datei(en) (Snapshot ${res.snapshot_id}).`);
          runQuoteScan();
        } catch (err) {
          notify?.(`Umstellung fehlgeschlagen: ${err}`, true);
        }
      });
      previewBox.append(info, ul, goBtn);
    } catch (err) {
      notify?.(`Vorschau fehlgeschlagen: ${err}`, true);
    }
  });
  document.getElementById("lek-btn-quote-scan")?.addEventListener("click", () => {
    ignoredQuoteIds.clear();
    runQuoteScan();
  });
  document.getElementById("lek-quote-min-words")?.addEventListener("change", (e) => {
    settings.quote_min_words = Math.max(1, parseInt(e.target.value, 10) || 3);
    persistSettings();
    renderQuoteReport();
  });
  document.getElementById("lek-quote-filter")?.addEventListener("change", renderQuoteReport);
  document.getElementById("lek-quote-hl")?.addEventListener("change", renderQuoteReport);
  document.getElementById("lek-btn-quote-italic-selected")?.addEventListener("click", () => {
    const view = getEditorView?.();
    if (!view || !lastQuoteReport) return;
    const chosen = (lastQuoteReport.quotes || []).filter((q) => selectedQuoteIds.has(q.id) && !q.is_italic);
    if (chosen.length === 0) {
      notify?.("Bitte zuerst mindestens ein Zitat auswählen.");
      return;
    }
    const italicizeMarks = document.getElementById("lek-italicize-qmarks")?.checked ?? false;
    const changes = italicizeQuotesChangeList(view.state.doc.toString(), chosen, italicizeMarks);
    if (changes.length > 0) {
      // Einzelne Transaktion -> 1× Strg+Z macht alles rückgängig
      view.dispatch({ changes });
      view.focus();
      selectedQuoteIds.clear();
      notify?.(`${chosen.length} Zitat(e) kursiv gesetzt.`);
      runQuoteScan();
    }
  });

  async function init() {
    if (isTauriRuntime()) {
      try {
        const loaded = await api.getLektoratSettings();
        if (loaded) settings = { ...settings, ...loaded };
      } catch {
        // default settings
      }
      const sq = document.getElementById("lek-spell-squiggles");
      if (sq) sq.checked = settings.spell_squiggles !== false;
      const win = document.getElementById("lek-style-window");
      if (win) win.value = String(settings.repeat_window_words || 25);
      const maxLen = document.getElementById("lek-style-maxlen");
      if (maxLen) maxLen.value = String(settings.max_sentence_words || 35);
      const sqTyping = document.getElementById("lek-smart-quotes");
      if (sqTyping) sqTyping.checked = settings.smart_quotes_typing !== false;
      const minW = document.getElementById("lek-quote-min-words");
      if (minW) minW.value = String(settings.quote_min_words || 3);
      await refreshDictionaries();
      await refreshVocabulary();
    }
    setTab(activeTab);
  }

  return {
    init,
    openTab(tabId = "spell") {
      drawers.open("lektorat");
      setTab(tabId);
    },
    refreshDocument() {
      ignoredMicroIds.clear();
      ignoredCommaIds.clear();
      ignoredQuoteIds.clear();
      selectedQuoteIds.clear();
      const projTypo = getProjectTypography?.();
      const qsEl = document.getElementById("lek-quote-style");
      if (qsEl) qsEl.value = projTypo?.quotes || "auto";
      const iqEl = document.getElementById("lek-italicize-qmarks");
      if (iqEl) iqEl.checked = Boolean(projTypo?.italicize_quote_marks);
      refreshVocabulary();
      if (activeTab === "correction") renderCorrectionList();
      if (activeTab === "microtypo") {
        runMicrotypoScan();
        runCommaScan();
      }
      if (activeTab === "quotes") runQuoteScan();
      if (activeTab === "style") runStyleScan();
      scheduleSpellcheck(350);
    },
    onDocChanged() {
      scheduleSpellcheck(800);
      if (activeTab === "correction") renderCorrectionList();
      if (styleDebounceTimer) clearTimeout(styleDebounceTimer);
      if (activeTab === "style") {
        styleDebounceTimer = setTimeout(runStyleScan, 900);
      }
    },
    onCursorChanged() {
      if (activeTab === "style") syncSynonymFromCursor();
    },
    async onResourcesChanged() {
      await refreshDictionaries();
      await runSpellcheck();
    },
    setFocusMode(active) {
      focusModeActive = Boolean(active);
      applySpellSquiggles();
      renderStyleIssues();
      renderCommaHints();
      renderQuoteReport();
    },
    getSmartQuotesConfig() {
      return {
        enabled: settings.smart_quotes_typing !== false,
        lang: getProjectLang?.() || "de",
        projectQuotes: getEffectiveQuoteStyleChoice() || getProjectTypography?.()?.quotes || null,
      };
    },
    addVocabWord,
    getSpellErrors: () => lastSpellIssues,
    getLookupSources: () => settings.lookup || DEFAULT_LOOKUP_SOURCES,
    runSpellcheck,
    runMicrotypoScan,
    runCommaScan,
    runQuoteScan,
  };
}
