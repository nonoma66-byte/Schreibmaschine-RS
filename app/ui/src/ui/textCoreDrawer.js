import { listen } from "@tauri-apps/api/event";

import {
  getTextCoreSettings,
  isTauriRuntime,
  saveTextCoreSettings,
  textCoreBuildTaxoDraft,
  textCoreCancel,
  textCoreCheckCommas,
  textCoreCheckConfusables,
  textCoreConsistencyCheck,
  textCoreDetectLanguages,
  textCoreExtractEntities,
  textCoreExtractTimes,
  textCoreFindDuplicates,
  textCoreListByomModels,
  textCoreNoteEchoes,
  textCoreOpenLlmFolder,
  textCoreRunWorkshopTask,
  textCoreStatus,
  textCoreUnload,
} from "../api/tauri.js";
import { jumpToEditorPos } from "../editor/editor.js";

/**
 * Rechtes Werkbank-Panel „KI-Werkstatt“ (`text_core` T0–T6, ProjektGedächtnis & BYOM, Spec 021).
 * Leitprinzip: Der Autor schreibt, die Technik prüft und ordnet. Kein stilles Überschreiben.
 */
export function setupTextCoreDrawer({
  getEditorView,
  getProjectDir,
  getChapterPath,
  getProjectLang,
  openResourcesAi,
  openTaxoDraft,
  addVocabWord,
  onJumpToFileLine,
  openDrawerAiTab,
  notify,
}) {
  const mainTabSpeech = document.getElementById("dik-main-tab-speech");
  const mainTabAi = document.getElementById("dik-main-tab-ai");
  const paneSpeech = document.getElementById("dik-pane-speech");
  const paneAi = document.getElementById("dik-pane-ai");

  const statusEl = document.getElementById("tc-status");
  const btnUnload = document.getElementById("tc-btn-unload");
  const btnModels = document.getElementById("tc-btn-models");
  const chkPolishDictation = document.getElementById("tc-polish-dictation");

  const subtabBtns = [...document.querySelectorAll(".tc-subtab")];
  const subpanes = {
    check: document.getElementById("tc-pane-check"),
    order: document.getElementById("tc-pane-order"),
    memory: document.getElementById("tc-pane-memory"),
    workshop: document.getElementById("tc-pane-workshop"),
  };

  const checkMeta = document.getElementById("tc-check-meta");
  const checkList = document.getElementById("tc-check-list");
  const orderMeta = document.getElementById("tc-order-meta");
  const orderList = document.getElementById("tc-order-list");
  const memoryMeta = document.getElementById("tc-memory-meta");
  const memoryList = document.getElementById("tc-memory-list");

  const selTask = document.getElementById("tc-task-select");
  const questionInput = document.getElementById("tc-question-input");
  const btnRunTask = document.getElementById("tc-btn-run-task");
  const btnStopTask = document.getElementById("tc-btn-stop-task");
  const streamBox = document.getElementById("tc-stream-box");
  const streamOutput = document.getElementById("tc-stream-output");
  const btnApplySub = document.getElementById("tc-btn-apply-sub");
  const btnApplyNotiz = document.getElementById("tc-btn-apply-notiz");
  const btnCopy = document.getElementById("tc-btn-copy");

  const byomDetails = document.getElementById("tc-byom-details");
  const btnOpenLlmDir = document.getElementById("tc-btn-open-llm-dir");
  const btnRefreshLlm = document.getElementById("tc-btn-refresh-llm");
  const byomList = document.getElementById("tc-byom-list");

  let settings = {
    t6_enabled: true,
    t1_enabled: true,
    t4_enabled: true,
    t2_enabled: true,
    t3_enabled: true,
    t5_enabled: true,
    t1_polish_dictation: false,
    t1_min_confidence: 0.78,
    t4_min_confidence: 0.82,
    t4_min_margin: 0.45,
    t2_labels: ["Person", "Ort", "Fachterminus", "Institution", "Historisches Ereignis"],
    t2_threshold: 0.45,
    t5_use_onnx: true,
    auto_unload_secs: 600,
    coordinate_with_dictation: true,
    byom_selected_model: "",
    byom_temperature: 0.05,
  };
  let listenersReady = false;
  let activeRequestId = null;
  let lastStreamSelection = null;
  let isBusy = false;

  function setMainTab(which) {
    const showAi = which === "ai";
    if (paneSpeech) paneSpeech.hidden = showAi;
    if (paneAi) paneAi.hidden = !showAi;
    mainTabSpeech?.classList.toggle("is-active", !showAi);
    mainTabAi?.classList.toggle("is-active", showAi);
    mainTabSpeech?.setAttribute("aria-selected", String(!showAi));
    mainTabAi?.setAttribute("aria-selected", String(showAi));
    if (showAi) {
      refreshStatus();
      refreshByomModels();
    }
  }

  function setSubTab(tabId) {
    if (!subpanes[tabId]) return;
    for (const btn of subtabBtns) {
      btn.classList.toggle("is-active", btn.dataset.tcTab === tabId);
    }
    for (const [id, el] of Object.entries(subpanes)) {
      if (el) el.hidden = id !== tabId;
    }
  }

  function setStatus(label, busy = false, loadedCount = null) {
    isBusy = Boolean(busy);
    if (statusEl) {
      statusEl.textContent = label || "Bereit";
      statusEl.classList.toggle("is-active", isBusy);
    }
    if (btnUnload && loadedCount !== null) {
      btnUnload.disabled = isBusy || loadedCount === 0;
    }
    if (btnRunTask) btnRunTask.disabled = isBusy;
    if (btnStopTask) btnStopTask.disabled = !isBusy;
  }

  async function persistSettings() {
    if (!isTauriRuntime()) return;
    try {
      await saveTextCoreSettings(settings);
    } catch {
      // still
    }
  }

  async function refreshStatus() {
    if (!isTauriRuntime()) {
      setStatus("Nur Desktop-App", false, 0);
      return;
    }
    try {
      const rep = await textCoreStatus();
      setStatus(rep.state_label, rep.busy, rep.loaded_count);
    } catch {
      // ignore
    }
  }

  async function refreshByomModels() {
    if (!byomList) return;
    if (!isTauriRuntime()) {
      byomList.innerHTML = "";
      return;
    }
    try {
      const models = await textCoreListByomModels();
      byomList.innerHTML = "";
      if (!models || models.length === 0) {
        if (byomDetails && !byomDetails.dataset.userToggled) {
          byomDetails.open = false;
        }
        const hint = document.createElement("div");
        hint.className = "field-hint";
        hint.textContent = "Keine .gguf-Datei gefunden (Standard: ruhig eingeklappt, keine LLM-Laufzeit geladen).";
        byomList.append(hint);
        return;
      }
      if (byomDetails) byomDetails.open = true;
      for (const m of models) {
        const row = document.createElement("label");
        row.className = "tc-byom-row";
        const radio = document.createElement("input");
        radio.type = "radio";
        radio.name = "tc-byom-model";
        radio.value = m.filename;
        radio.checked = settings.byom_selected_model === m.filename;
        radio.addEventListener("change", () => {
          settings.byom_selected_model = m.filename;
          persistSettings();
          notify?.(`BYOM-Modell gewählt: ${m.filename}`);
        });
        const label = document.createElement("span");
        label.className = "tc-byom-name";
        label.textContent = `${m.filename}`;
        const size = document.createElement("span");
        size.className = "field-hint";
        size.textContent = `${Number(m.size_gb).toFixed(2)} GB · ${m.quant_hint}`;
        row.append(radio, label, size);
        byomList.append(row);
      }
    } catch {
      // ignore
    }
  }

  async function ensureListeners() {
    if (listenersReady || !isTauriRuntime()) return;
    listenersReady = true;
    try {
      await listen("ai://status", (event) => {
        const p = event.payload || {};
        setStatus(p.state || "Bereit", Boolean(p.busy), p.loaded_count ?? null);
      });
      await listen("ai://stream", (event) => {
        const p = event.payload || {};
        if (activeRequestId && p.request_id !== activeRequestId) return;
        if (p.kind === "chunk" && streamOutput) {
          streamOutput.textContent += p.text || "";
        }
        if (p.kind === "done") {
          activeRequestId = null;
          setStatus("Bereit", false, null);
        }
      });
    } catch {
      listenersReady = false;
    }
  }

  function getDocText() {
    const view = getEditorView?.();
    return view ? view.state.doc.toString() : "";
  }

  function getSelectedOrFullText() {
    const view = getEditorView?.();
    if (!view) return { text: "", from: 0, to: 0, isSelection: false };
    const sel = view.state.selection.main;
    if (!sel.empty) {
      return {
        text: view.state.doc.sliceString(sel.from, sel.to),
        from: sel.from,
        to: sel.to,
        isSelection: true,
      };
    }
    const full = view.state.doc.toString();
    return { text: full, from: 0, to: full.length, isSelection: false };
  }

  // --- Prüfen: T6, T1, T4 ---
  async function runLanguagesScan() {
    const view = getEditorView?.();
    if (!view || !checkList || !isTauriRuntime()) return;
    setStatus("T6 Spracherkennung…", true);
    try {
      const hits = await textCoreDetectLanguages(getDocText(), getProjectLang?.() || "de");
      checkList.innerHTML = "";
      if (checkMeta) {
        checkMeta.textContent = hits.length
          ? `${hits.length} fremdsprachige Stelle(n) gefunden.`
          : "Keine fremdsprachigen Zitate gefunden.";
      }
      for (const h of hits) {
        const li = document.createElement("li");
        li.className = "lek-item";
        const head = document.createElement("div");
        head.className = "lek-item-head";
        const jump = document.createElement("button");
        jump.type = "button";
        jump.className = "lek-jump-btn";
        jump.textContent = `[${h.lang.toUpperCase()}] ${h.original.slice(0, 42)}${h.original.length > 42 ? "…" : ""}`;
        jump.addEventListener("click", () => jumpToEditorPos(view, h.from_utf16, h.to_utf16, { focus: true }));
        const loc = document.createElement("span");
        loc.className = "field-hint";
        loc.textContent = `Z. ${h.line} · ${Math.round(h.confidence * 100)}%`;
        head.append(jump, loc);

        const actions = document.createElement("div");
        actions.className = "lek-item-actions";
        const applyBtn = document.createElement("button");
        applyBtn.type = "button";
        applyBtn.className = "sm-card-btn";
        applyBtn.textContent = `#lang("${h.lang}")`;
        applyBtn.addEventListener("click", () => {
          view.dispatch({
            changes: { from: h.from_utf16, to: h.to_utf16, insert: h.replacement },
            selection: { anchor: h.from_utf16 + h.replacement.length },
          });
          view.focus();
          li.remove();
        });
        const ignBtn = document.createElement("button");
        ignBtn.type = "button";
        ignBtn.className = "sm-card-btn";
        ignBtn.textContent = "Ignorieren";
        ignBtn.addEventListener("click", () => li.remove());
        actions.append(applyBtn, ignBtn);

        li.append(head, actions);
        checkList.append(li);
      }
    } catch (err) {
      notify?.(`T6 fehlgeschlagen: ${err}`, true);
    } finally {
      refreshStatus();
    }
  }

  async function runPunctScan() {
    const view = getEditorView?.();
    if (!view || !checkList || !isTauriRuntime()) return;
    setStatus("T1 Komma-Lektor…", true);
    try {
      const hints = await textCoreCheckCommas(getDocText(), true);
      const aiOnly = (hints || []).filter((h) => h.source === "Ai");
      checkList.innerHTML = "";
      if (checkMeta) {
        checkMeta.textContent = aiOnly.length
          ? `${aiOnly.length} KI-Satzzeichen-Vorschlag/-Vorschläge (ohne Wortänderung).`
          : "Keine zusätzlichen KI-Kommavorschläge (ggf. T1-Modell im Ressourcen-Manager laden).";
      }
      for (const h of hints || []) {
        const li = document.createElement("li");
        li.className = "lek-item";
        const head = document.createElement("div");
        head.className = "lek-item-head";
        const jump = document.createElement("button");
        jump.type = "button";
        jump.className = "lek-jump-btn";
        jump.textContent = h.message;
        jump.addEventListener("click", () => jumpToEditorPos(view, h.start, h.end, { focus: true }));
        const right = document.createElement("span");
        right.style.display = "inline-flex";
        right.style.gap = "4px";
        right.style.alignItems = "center";
        if (h.source === "Ai") {
          const b = document.createElement("span");
          b.className = "tc-badge-ai";
          b.textContent = "KI";
          right.append(b);
        }
        const loc = document.createElement("span");
        loc.className = "field-hint";
        loc.textContent = `Z. ${h.line}`;
        right.append(loc);
        head.append(jump, right);

        const ctx = document.createElement("div");
        ctx.className = "lek-preview";
        ctx.textContent = `${h.context_before}[${h.suggestion}]${h.context_after}`;

        const actions = document.createElement("div");
        actions.className = "lek-item-actions";
        const applyBtn = document.createElement("button");
        applyBtn.type = "button";
        applyBtn.className = "sm-card-btn";
        applyBtn.textContent = "Übernehmen";
        applyBtn.addEventListener("click", () => {
          view.dispatch({
            changes: { from: h.start, to: h.end, insert: h.suggestion || "," },
            selection: { anchor: h.start + (h.suggestion || ",").length },
          });
          view.focus();
          li.remove();
        });
        const ignBtn = document.createElement("button");
        ignBtn.type = "button";
        ignBtn.className = "sm-card-btn";
        ignBtn.textContent = "Ignorieren";
        ignBtn.addEventListener("click", () => li.remove());
        actions.append(applyBtn, ignBtn);

        li.append(head, ctx, actions);
        checkList.append(li);
      }
    } catch (err) {
      notify?.(`T1 fehlgeschlagen: ${err}`, true);
    } finally {
      refreshStatus();
    }
  }

  async function runConfusablesScan() {
    const view = getEditorView?.();
    if (!view || !checkList || !isTauriRuntime()) return;
    setStatus("T4 Verwechslungs-Radar…", true);
    try {
      const hits = await textCoreCheckConfusables(getDocText());
      checkList.innerHTML = "";
      if (checkMeta) {
        checkMeta.textContent = hits.length
          ? `${hits.length} mögliche Verwechslung(en) gefunden.`
          : "Keine Verwechslungen erkannt.";
      }
      for (const h of hits) {
        const li = document.createElement("li");
        li.className = "lek-item";
        const head = document.createElement("div");
        head.className = "lek-item-head";
        const jump = document.createElement("button");
        jump.type = "button";
        jump.className = "lek-jump-btn";
        jump.textContent = `${h.original} → ${h.suggestion}`;
        jump.addEventListener("click", () => jumpToEditorPos(view, h.from_utf16, h.to_utf16, { focus: true }));
        const loc = document.createElement("span");
        loc.className = "field-hint";
        loc.textContent = `Z. ${h.line} · ${Math.round(h.confidence * 100)}%`;
        head.append(jump, loc);

        const ctx = document.createElement("div");
        ctx.className = "lek-preview";
        ctx.textContent = h.context;

        const actions = document.createElement("div");
        actions.className = "lek-item-actions";
        const subBtn = document.createElement("button");
        subBtn.type = "button";
        subBtn.className = "sm-card-btn";
        subBtn.textContent = "Als #sub";
        subBtn.addEventListener("click", () => {
          const mark = `#sub[${h.original}][${h.suggestion}]`;
          view.dispatch({ changes: { from: h.from_utf16, to: h.to_utf16, insert: mark } });
          view.focus();
          li.remove();
        });
        const repBtn = document.createElement("button");
        repBtn.type = "button";
        repBtn.className = "sm-card-btn";
        repBtn.textContent = "Ersetzen";
        repBtn.addEventListener("click", () => {
          view.dispatch({ changes: { from: h.from_utf16, to: h.to_utf16, insert: h.suggestion } });
          view.focus();
          li.remove();
        });
        const ignBtn = document.createElement("button");
        ignBtn.type = "button";
        ignBtn.className = "sm-card-btn";
        ignBtn.textContent = "Ignorieren";
        ignBtn.addEventListener("click", () => li.remove());
        actions.append(subBtn, repBtn, ignBtn);

        li.append(head, ctx, actions);
        checkList.append(li);
      }
    } catch (err) {
      notify?.(`T4 fehlgeschlagen: ${err}`, true);
    } finally {
      refreshStatus();
    }
  }

  // --- Ordnen: T2 & T3 ---
  async function runEntitiesScan() {
    const view = getEditorView?.();
    if (!view || !orderList || !isTauriRuntime()) return;
    setStatus("T2 Begriffs-Radar…", true);
    try {
      const hits = await textCoreExtractEntities(getDocText(), getProjectDir?.() || null);
      orderList.innerHTML = "";
      if (orderMeta) {
        const mode = hits.some((h) => h.source === "onnx") ? "GLiNER ONNX" : "0-MB-Heuristik";
        orderMeta.textContent = hits.length
          ? `${hits.length} Fundstelle(n) (${mode}).`
          : `Keine Begriffe/Namen gefunden (${mode}).`;
      }
      for (const h of hits) {
        const li = document.createElement("li");
        li.className = "lek-item";
        const head = document.createElement("div");
        head.className = "lek-item-head";
        const jump = document.createElement("button");
        jump.type = "button";
        jump.className = "lek-jump-btn";
        jump.textContent = `${h.text} (${h.label})`;
        jump.addEventListener("click", () => jumpToEditorPos(view, h.from_utf16, h.to_utf16, { focus: true }));
        const flags = [h.in_taxo ? "Taxo" : null, h.in_vocab ? "WB" : null, `Z. ${h.line}`]
          .filter(Boolean)
          .join(" · ");
        const loc = document.createElement("span");
        loc.className = "field-hint";
        loc.textContent = flags;
        head.append(jump, loc);

        const actions = document.createElement("div");
        actions.className = "lek-item-actions";
        const taxoBtn = document.createElement("button");
        taxoBtn.type = "button";
        taxoBtn.className = "sm-card-btn";
        taxoBtn.textContent = "+ Taxo-Entwurf";
        taxoBtn.addEventListener("click", async () => {
          try {
            const draft = await textCoreBuildTaxoDraft(getProjectDir?.() || null, {
              kind: "entity",
              hit: h,
            });
            openTaxoDraft?.(draft);
          } catch (err) {
            notify?.(`Entwurf fehlgeschlagen: ${err}`, true);
          }
        });
        const wbBtn = document.createElement("button");
        wbBtn.type = "button";
        wbBtn.className = "sm-card-btn";
        wbBtn.textContent = "+ Wörterbuch";
        wbBtn.disabled = !getProjectDir?.() || h.in_vocab;
        wbBtn.addEventListener("click", () => {
          addVocabWord?.("project", h.text);
          wbBtn.disabled = true;
        });
        actions.append(taxoBtn, wbBtn);

        li.append(head, actions);
        orderList.append(li);
      }
    } catch (err) {
      notify?.(`T2 fehlgeschlagen: ${err}`, true);
    } finally {
      refreshStatus();
    }
  }

  async function runTimesScan() {
    const view = getEditorView?.();
    if (!view || !orderList || !isTauriRuntime()) return;
    setStatus("T3 Zeit-Finder…", true);
    try {
      const hits = await textCoreExtractTimes(getDocText());
      orderList.innerHTML = "";
      if (orderMeta) {
        orderMeta.textContent = hits.length
          ? `${hits.length} Zeit-/Epochenangabe(n) gefunden.`
          : "Keine Zeitangaben gefunden.";
      }
      for (const h of hits) {
        const li = document.createElement("li");
        li.className = "lek-item";
        const head = document.createElement("div");
        head.className = "lek-item-head";
        const jump = document.createElement("button");
        jump.type = "button";
        jump.className = "lek-jump-btn";
        jump.textContent = `${h.date_label} (${h.kind})`;
        jump.addEventListener("click", () => jumpToEditorPos(view, h.from_utf16, h.to_utf16, { focus: true }));
        const loc = document.createElement("span");
        loc.className = "field-hint";
        loc.textContent = `Z. ${h.line}`;
        head.append(jump, loc);

        const ctx = document.createElement("div");
        ctx.className = "lek-preview";
        ctx.textContent = h.suggested_title;

        const actions = document.createElement("div");
        actions.className = "lek-item-actions";
        const taxoBtn = document.createElement("button");
        taxoBtn.type = "button";
        taxoBtn.className = "sm-card-btn";
        taxoBtn.textContent = "+ Chronologie-Entwurf";
        taxoBtn.addEventListener("click", async () => {
          try {
            const draft = await textCoreBuildTaxoDraft(getProjectDir?.() || null, {
              kind: "time",
              hit: h,
              chapter_name: getChapterPath?.() || "",
            });
            openTaxoDraft?.(draft);
          } catch (err) {
            notify?.(`Entwurf fehlgeschlagen: ${err}`, true);
          }
        });
        actions.append(taxoBtn);

        li.append(head, ctx, actions);
        orderList.append(li);
      }
    } catch (err) {
      notify?.(`T3 fehlgeschlagen: ${err}`, true);
    } finally {
      refreshStatus();
    }
  }

  // --- Gedächtnis: T5 ---
  async function runEchoesScan() {
    const projectDir = getProjectDir?.();
    if (!projectDir || !memoryList || !isTauriRuntime()) {
      notify?.("Bitte zuerst ein Projekt öffnen.", true);
      return;
    }
    const { text } = getSelectedOrFullText();
    setStatus("T5 Notiz-Echo…", true);
    try {
      const hits = await textCoreNoteEchoes(projectDir, text.slice(0, 2000), 10);
      memoryList.innerHTML = "";
      if (memoryMeta) {
        memoryMeta.textContent = hits.length
          ? `${hits.length} verwandte Notiz(en) / Zettel gefunden.`
          : "Keine verwandten Notizen gefunden.";
      }
      for (const h of hits) {
        const li = document.createElement("li");
        li.className = "lek-item";
        const head = document.createElement("div");
        head.className = "lek-item-head";
        const jump = document.createElement("button");
        jump.type = "button";
        jump.className = "lek-jump-btn";
        jump.textContent = `${h.rel_path}:${h.line}`;
        jump.addEventListener("click", () => onJumpToFileLine?.(h.abs_path, h.line));
        const sc = document.createElement("span");
        sc.className = "field-hint";
        sc.textContent = `${Math.round(h.score * 100)}%`;
        head.append(jump, sc);

        const prev = document.createElement("div");
        prev.className = "lek-preview";
        prev.textContent = h.preview;
        li.append(head, prev);

        if (h.cite_keys && h.cite_keys.length > 0) {
          const actions = document.createElement("div");
          actions.className = "lek-item-actions";
          for (const key of h.cite_keys) {
            const btn = document.createElement("button");
            btn.type = "button";
            btn.className = "sm-card-btn";
            btn.textContent = `@${key}`;
            btn.title = h.bib_titles?.[key] || "Zitatschlüssel am Cursor einfügen";
            btn.addEventListener("click", () => {
              const view = getEditorView?.();
              if (!view) return;
              const sel = view.state.selection.main;
              view.dispatch({ changes: { from: sel.from, to: sel.to, insert: `@${key}` } });
              view.focus();
            });
            actions.append(btn);
          }
          li.append(actions);
        }
        memoryList.append(li);
      }
    } catch (err) {
      notify?.(`T5 Notiz-Echo fehlgeschlagen: ${err}`, true);
    } finally {
      refreshStatus();
    }
  }

  async function runDuplicatesScan() {
    const projectDir = getProjectDir?.();
    if (!projectDir || !memoryList || !isTauriRuntime()) {
      notify?.("Bitte zuerst ein Projekt öffnen.", true);
      return;
    }
    setStatus("T5 Doppelungs-Radar…", true);
    try {
      const hits = await textCoreFindDuplicates(projectDir, 0.55, 15);
      memoryList.innerHTML = "";
      if (memoryMeta) {
        memoryMeta.textContent = hits.length
          ? `${hits.length} mögliche Doppelung(en) über Kapitelgrenzen.`
          : "Keine Doppelungen gefunden.";
      }
      for (const h of hits) {
        const li = document.createElement("li");
        li.className = "lek-item";
        const head = document.createElement("div");
        head.className = "lek-item-head";
        const jumpA = document.createElement("button");
        jumpA.type = "button";
        jumpA.className = "lek-jump-btn";
        jumpA.textContent = `${h.rel_path_a}:${h.line_a} ↔ ${h.rel_path_b}:${h.line_b}`;
        jumpA.addEventListener("click", () => onJumpToFileLine?.(h.abs_path_a, h.line_a));
        const sc = document.createElement("span");
        sc.className = "field-hint";
        sc.textContent = `${Math.round(h.score * 100)}%`;
        head.append(jumpA, sc);

        const prev = document.createElement("div");
        prev.className = "lek-preview";
        prev.textContent = h.preview_a;
        const actions = document.createElement("div");
        actions.className = "lek-item-actions";
        const btnB = document.createElement("button");
        btnB.type = "button";
        btnB.className = "sm-card-btn";
        btnB.textContent = "Zu Stelle 2";
        btnB.addEventListener("click", () => onJumpToFileLine?.(h.abs_path_b, h.line_b));
        actions.append(btnB);
        li.append(head, prev, actions);
        memoryList.append(li);
      }
    } catch (err) {
      notify?.(`T5 Doppelungs-Radar fehlgeschlagen: ${err}`, true);
    } finally {
      refreshStatus();
    }
  }

  async function runConsistencyScan() {
    const projectDir = getProjectDir?.();
    if (!projectDir || !memoryList || !isTauriRuntime()) {
      notify?.("Bitte zuerst ein Projekt öffnen.", true);
      return;
    }
    setStatus("Konsistenz-Check…", true);
    try {
      const rep = await textCoreConsistencyCheck(
        projectDir,
        getChapterPath?.() || "",
        getDocText(),
      );
      memoryList.innerHTML = "";
      if (memoryMeta) memoryMeta.textContent = rep.summary;
      for (const f of rep.findings || []) {
        const li = document.createElement("li");
        li.className = "lek-item";
        const head = document.createElement("div");
        head.className = "lek-item-head";
        const title = document.createElement("strong");
        title.textContent = f.card_title;
        head.append(title);
        const msg = document.createElement("div");
        msg.className = "lek-preview";
        msg.textContent = f.message;
        li.append(head, msg);
        memoryList.append(li);
      }
    } catch (err) {
      notify?.(`Konsistenz-Check fehlgeschlagen: ${err}`, true);
    } finally {
      refreshStatus();
    }
  }

  // --- Werkstatt: Streaming & explizite Übernahme ---
  async function runWorkshopTask() {
    if (!isTauriRuntime() || isBusy) return;
    await ensureListeners();
    const sel = getSelectedOrFullText();
    if (!sel.text.trim()) {
      notify?.("Bitte zuerst Text öffnen oder markieren.", true);
      return;
    }
    lastStreamSelection = sel;
    const reqId = `tc-${Date.now()}-${Math.random().toString(16).slice(2, 8)}`;
    activeRequestId = reqId;
    if (streamBox) streamBox.hidden = false;
    if (streamOutput) streamOutput.textContent = "";
    setStatus("Werkstatt arbeitet…", true);

    try {
      await textCoreRunWorkshopTask({
        requestId: reqId,
        request: {
          task: selTask?.value || "style_feedback",
          text: sel.text,
          question: questionInput?.value || "",
          context: "",
          temperature: settings.byom_temperature ?? 0.05,
        },
        projectDir: getProjectDir?.() || null,
        chapterPath: getChapterPath?.() || null,
      });
    } catch (err) {
      notify?.(`KI-Werkstatt: ${err}`, true);
    } finally {
      activeRequestId = null;
      refreshStatus();
    }
  }

  async function cancelActive() {
    if (!isTauriRuntime()) return;
    try {
      await textCoreCancel();
    } catch {
      // ignore
    }
  }

  async function createDraftFromSelection() {
    const view = getEditorView?.();
    if (!view || !isTauriRuntime()) return;
    const sel = view.state.selection.main;
    if (sel.empty) {
      notify?.("Bitte zuerst eine Textstelle markieren.", true);
      return;
    }
    const text = view.state.doc.sliceString(sel.from, sel.to);
    const ctxLo = Math.max(0, sel.from - 60);
    const ctxHi = Math.min(view.state.doc.length, sel.to + 60);
    const context = view.state.doc.sliceString(ctxLo, ctxHi).replace(/\n/g, " ");
    try {
      const draft = await textCoreBuildTaxoDraft(getProjectDir?.() || null, {
        kind: "selection",
        text,
        context,
      });
      openTaxoDraft?.(draft);
    } catch (err) {
      notify?.(`Zettelentwurf fehlgeschlagen: ${err}`, true);
    }
  }

  // Event-Verdrahtung
  mainTabSpeech?.addEventListener("click", () => setMainTab("speech"));
  mainTabAi?.addEventListener("click", () => setMainTab("ai"));
  for (const btn of subtabBtns) {
    btn.addEventListener("click", () => setSubTab(btn.dataset.tcTab));
  }

  btnModels?.addEventListener("click", () => openResourcesAi?.());
  btnUnload?.addEventListener("click", async () => {
    if (!isTauriRuntime()) return;
    const count = await textCoreUnload();
    await refreshStatus();
    notify?.(
      count > 0
        ? `${count} ONNX-Modell(e) entladen — Arbeitsspeicher freigegeben.`
        : "Keine aktiven KI-Modelle im Speicher.",
    );
  });

  chkPolishDictation?.addEventListener("change", () => {
    settings.t1_polish_dictation = Boolean(chkPolishDictation.checked);
    persistSettings();
  });

  document.getElementById("tc-btn-lang")?.addEventListener("click", runLanguagesScan);
  document.getElementById("tc-btn-punct")?.addEventListener("click", runPunctScan);
  document.getElementById("tc-btn-confusables")?.addEventListener("click", runConfusablesScan);
  document.getElementById("tc-btn-entities")?.addEventListener("click", runEntitiesScan);
  document.getElementById("tc-btn-times")?.addEventListener("click", runTimesScan);
  document.getElementById("tc-btn-echoes")?.addEventListener("click", runEchoesScan);
  document.getElementById("tc-btn-duplicates")?.addEventListener("click", runDuplicatesScan);
  document.getElementById("tc-btn-consistency")?.addEventListener("click", runConsistencyScan);

  selTask?.addEventListener("change", () => {
    if (questionInput) {
      questionInput.hidden = selTask.value !== "free_question";
    }
  });
  btnRunTask?.addEventListener("click", runWorkshopTask);
  btnStopTask?.addEventListener("click", cancelActive);

  btnApplySub?.addEventListener("click", () => {
    const view = getEditorView?.();
    const out = streamOutput?.textContent?.trim();
    if (!view || !out || !lastStreamSelection?.isSelection) {
      notify?.("Bitte zuerst Text markieren und Aufgabe ausführen.", true);
      return;
    }
    const snippet = `#sub[${lastStreamSelection.text}][${out}]`;
    view.dispatch({
      changes: { from: lastStreamSelection.from, to: lastStreamSelection.to, insert: snippet },
    });
    view.focus();
  });
  btnApplyNotiz?.addEventListener("click", () => {
    const view = getEditorView?.();
    const out = streamOutput?.textContent?.trim();
    if (!view || !out) return;
    const pos = view.state.selection.main.to;
    const snippet = `#notiz(prio: "info")[${out}]`;
    view.dispatch({ changes: { from: pos, to: pos, insert: ` ${snippet}` } });
    view.focus();
  });
  btnCopy?.addEventListener("click", async () => {
    const out = streamOutput?.textContent || "";
    try {
      await navigator.clipboard.writeText(out);
      notify?.("Ausgabe in Zwischenablage kopiert.");
    } catch {
      notify?.("Konnte nicht kopieren.", true);
    }
  });

  byomDetails?.addEventListener("toggle", () => {
    byomDetails.dataset.userToggled = "1";
  });
  btnOpenLlmDir?.addEventListener("click", async () => {
    if (!isTauriRuntime()) return;
    try {
      await textCoreOpenLlmFolder();
    } catch (err) {
      notify?.(`${err}`, true);
    }
  });
  btnRefreshLlm?.addEventListener("click", refreshByomModels);

  document.addEventListener("keydown", (event) => {
    if (event.key === "Escape" && isBusy) {
      cancelActive();
    }
  });

  async function init() {
    if (!isTauriRuntime()) {
      setStatus("Nur Desktop-App", false, 0);
      return;
    }
    try {
      const loaded = await getTextCoreSettings();
      if (loaded) settings = { ...settings, ...loaded };
      if (chkPolishDictation) chkPolishDictation.checked = Boolean(settings.t1_polish_dictation);
    } catch {
      // defaults
    }
    await ensureListeners();
    await refreshStatus();
    await refreshByomModels();
  }

  return {
    init,
    openWorkshop() {
      openDrawerAiTab?.();
      setMainTab("ai");
      setSubTab("workshop");
    },
    openTab(tabId = "check") {
      openDrawerAiTab?.();
      setMainTab("ai");
      setSubTab(tabId);
    },
    refreshStatus,
    refreshByomModels,
    createDraftFromSelection,
    cancelActive,
  };
}
