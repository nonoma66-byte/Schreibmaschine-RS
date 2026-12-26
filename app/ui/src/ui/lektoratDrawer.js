import { jumpToEditorPos, setFillerHighlights, setSpellErrors } from "../editor/editor.js";
import {
  applyAllMarksResolution,
  applyMarkResolution,
  insertCorrectionMark,
  scanCorrectionMarks,
  updateMarkAttrs,
} from "../editor/lektoratMarks.js";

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
    lookup: [...DEFAULT_LOOKUP_SOURCES],
  };
  let activeTab = "spell";
  let focusModeActive = false;
  let lastSpellIssues = [];
  let lastStyleIssues = [];
  let lastMicroMatches = [];
  let ignoredMicroIds = new Set();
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
    if (tabId === "microtypo") runMicrotypoScan();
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

  // --- Sub-Tab 4: Mikrotypografie ---
  function getMicroOpts() {
    return {
      narrow_nbsp: document.getElementById("lek-micro-nbsp")?.checked ?? true,
      dashes: document.getElementById("lek-micro-dashes")?.checked ?? true,
      ellipsis: document.getElementById("lek-micro-ellipsis")?.checked ?? true,
      double_spaces: document.getElementById("lek-micro-spaces")?.checked ?? true,
    };
  }

  function renderMicroMatches() {
    const list = document.getElementById("lek-micro-list");
    const countEl = document.getElementById("lek-micro-count");
    const view = getEditorView?.();
    if (!list || !view) return;
    const visible = lastMicroMatches.filter((m) => !ignoredMicroIds.has(m.id));
    if (countEl) {
      countEl.textContent =
        visible.length === 0 ? "Alles sauber" : `${visible.length} Fundstelle(n)`;
    }
    list.innerHTML = "";
    for (const m of visible) {
      const li = document.createElement("li");
      li.className = "lek-item";
      const head = document.createElement("div");
      head.className = "lek-item-head";
      const jump = document.createElement("button");
      jump.type = "button";
      jump.className = "lek-jump-btn";
      jump.textContent = m.rule_label;
      jump.addEventListener("click", () => {
        jumpToEditorPos(view, m.from_utf16, m.to_utf16, { focus: true });
      });
      const loc = document.createElement("span");
      loc.className = "field-hint";
      loc.textContent = `Z. ${m.line}`;
      head.append(jump, loc);

      const diff = document.createElement("div");
      diff.className = "lek-preview lek-micro-diff";
      const fmtVis = (s) => s.replace(/\u202f/g, "⍽").replace(/ /g, "·");
      diff.textContent = `${fmtVis(m.before)}  →  ${fmtVis(m.after)}`;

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
    if (!isTauriRuntime()) return;
    const view = getEditorView?.();
    if (!view) return;
    try {
      lastMicroMatches = await api.analyzeMicrotypography(
        view.state.doc.toString(),
        getMicroOpts(),
      );
      renderMicroMatches();
    } catch (err) {
      notify?.(`Mikrotypografie-Fehler: ${err}`, true);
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
    notify?.(`Mikrotypografie: ${safe.length} Stelle(n) angewendet.`);
    runMicrotypoScan();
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

  // Mikrotypografie
  ["lek-micro-nbsp", "lek-micro-dashes", "lek-micro-ellipsis", "lek-micro-spaces"].forEach((id) => {
    document.getElementById(id)?.addEventListener("change", () => {
      ignoredMicroIds.clear();
      runMicrotypoScan();
    });
  });
  document.getElementById("lek-btn-micro-scan")?.addEventListener("click", () => {
    ignoredMicroIds.clear();
    runMicrotypoScan();
  });
  document.getElementById("lek-btn-micro-apply-all")?.addEventListener("click", applyAllSafeMicrotypo);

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
      refreshVocabulary();
      if (activeTab === "correction") renderCorrectionList();
      if (activeTab === "microtypo") runMicrotypoScan();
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
    },
    addVocabWord,
    getSpellErrors: () => lastSpellIssues,
    getLookupSources: () => settings.lookup || DEFAULT_LOOKUP_SOURCES,
    runSpellcheck,
    runMicrotypoScan,
  };
}
