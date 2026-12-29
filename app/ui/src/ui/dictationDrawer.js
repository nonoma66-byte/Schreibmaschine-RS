import { listen } from "@tauri-apps/api/event";

import {
  dictationCalibrateNoise,
  dictationCancelFile,
  dictationListDevices,
  dictationStart,
  dictationStatus,
  dictationStop,
  dictationTranscribeFile,
  dictationUnloadModel,
  getDictationSettings,
  isTauriRuntime,
  pickAudioTranscribeFile,
  saveDictationSettings,
} from "../api/tauri.js";

function getCssVar(name, fallback) {
  const v = getComputedStyle(document.documentElement).getPropertyValue(name).trim();
  return v || fallback;
}

/**
 * Rechtes Werkbank-Panel „Diktat“ (CPU-First Parakeet TDT v3, Silero VAD, 60-FPS-Pegelkurve,
 * Ambience-Ducking, TurboBias-Hotwords & Audio-Datei-Transkription, Spec 020).
 */
export function setupDictationDrawer({
  getProjectDir,
  getQuoteStyle,
  insertChunkAtCursor,
  insertChapterWithText,
  openResourcesAi,
  notify,
}) {
  const drawer = document.getElementById("drawer-dictation");
  const statusEl = document.getElementById("dik-status");
  const setupNotice = document.getElementById("dik-setup-notice");
  const btnOpenRes = document.getElementById("dik-btn-open-resources");
  const canvas = document.getElementById("dik-level-canvas");
  const btnToggle = document.getElementById("dik-btn-toggle");
  const btnUnload = document.getElementById("dik-btn-unload");
  const btnCalibrate = document.getElementById("dik-btn-calibrate");
  const btnRefreshMics = document.getElementById("dik-btn-refresh-mics");

  const selMic = document.getElementById("dik-mic");
  const selModel = document.getElementById("dik-model");
  const selLang = document.getElementById("dik-lang");
  const rngSilence = document.getElementById("dik-silence");
  const valSilence = document.getElementById("dik-silence-val");
  const rngThreshold = document.getElementById("dik-threshold");
  const valThreshold = document.getElementById("dik-threshold-val");
  const chkPtt = document.getElementById("dik-ptt");
  const chkHotwords = document.getElementById("dik-hotwords");
  const chkCommands = document.getElementById("dik-commands");

  const dropZone = document.getElementById("dik-dropzone");
  const btnPickFile = document.getElementById("dik-btn-pick-file");
  const chkDenoise = document.getElementById("dik-import-denoise");
  const chkTimestamps = document.getElementById("dik-import-timestamps");
  const selImportTarget = document.getElementById("dik-import-target");
  const fileProgWrap = document.getElementById("dik-file-progress-wrap");
  const fileProgFill = document.getElementById("dik-file-progress-fill");
  const fileProgLabel = document.getElementById("dik-file-progress-label");
  const btnCancelFile = document.getElementById("dik-btn-cancel-file");

  const miniCapsule = document.getElementById("dictation-mini-capsule");
  const miniStatus = document.getElementById("dik-mini-status");
  const miniStopBtn = document.getElementById("dik-mini-stop");

  let settings = {
    engine: "parakeet",
    model: "parakeet-tdt-0.6b-v3-int8",
    language: "de",
    mic_device: "",
    vad_silence_ms: 600,
    vad_threshold: 0.45,
    use_project_hotwords: true,
    hotword_weight: 1.0,
    enable_commands: true,
    push_to_talk: false,
    import_denoise: true,
    auto_unload_secs: 300,
  };
  let isActive = false;
  let listenersReady = false;
  let lastBars = new Array(16).fill(0);
  let lastSpeaking = false;
  let pttHeld = false;

  function drawLevel() {
    if (!canvas) return;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;
    const w = canvas.width;
    const h = canvas.height;
    ctx.clearRect(0, 0, w, h);

    const accent = getCssVar("--paper-accent", "#b54708");
    const muted = getCssVar("--muted", "rgba(128,128,128,0.35)");
    const count = lastBars.length;
    const gap = 3;
    const barW = Math.max(2, (w - gap * (count - 1)) / count);

    for (let i = 0; i < count; i += 1) {
      const val = Math.max(0.06, Math.min(1, lastBars[i] || 0));
      const bh = val * (h - 6);
      const x = i * (barW + gap);
      const y = (h - bh) / 2;
      ctx.fillStyle = lastSpeaking ? accent : muted;
      ctx.fillRect(x, y, barW, bh);
    }
  }

  function updateStatusUi(label, active, modelLoaded) {
    isActive = Boolean(active);
    if (statusEl) {
      statusEl.textContent = label || "Bereit";
      statusEl.classList.toggle("is-active", isActive);
    }
    if (btnToggle) {
      btnToggle.textContent = settings.push_to_talk
        ? (isActive ? "Loslassen zum Senden" : "Halten zum Sprechen")
        : (isActive ? "Diktat stoppen" : "Diktat starten");
      btnToggle.classList.toggle("is-recording", isActive);
    }
    if (btnUnload) btnUnload.disabled = !modelLoaded || isActive;
    if (miniCapsule) {
      const focusOn = document.body.classList.contains("is-focus-mode");
      miniCapsule.hidden = !(isActive && focusOn);
    }
    if (miniStatus) miniStatus.textContent = label || (isActive ? "Lauscht" : "Bereit");
    if (!isActive) {
      lastBars.fill(0);
      lastSpeaking = false;
      drawLevel();
    }
  }

  function readFormIntoSettings() {
    settings = {
      ...settings,
      mic_device: selMic?.value || "",
      model: selModel?.value || "parakeet-tdt-0.6b-v3-int8",
      language: selLang?.value || "de",
      vad_silence_ms: parseInt(rngSilence?.value || "600", 10) || 600,
      vad_threshold: parseFloat(rngThreshold?.value || "0.45") || 0.45,
      push_to_talk: Boolean(chkPtt?.checked),
      use_project_hotwords: Boolean(chkHotwords?.checked),
      enable_commands: Boolean(chkCommands?.checked),
      import_denoise: Boolean(chkDenoise?.checked),
    };
    return settings;
  }

  function applySettingsToForm() {
    if (selMic && settings.mic_device) selMic.value = settings.mic_device;
    if (selModel) selModel.value = settings.model || "parakeet-tdt-0.6b-v3-int8";
    if (selLang) selLang.value = settings.language || "de";
    if (rngSilence) rngSilence.value = String(settings.vad_silence_ms ?? 600);
    if (valSilence) valSilence.textContent = `${settings.vad_silence_ms ?? 600} ms`;
    if (rngThreshold) rngThreshold.value = String(settings.vad_threshold ?? 0.45);
    if (valThreshold) valThreshold.textContent = Number(settings.vad_threshold ?? 0.45).toFixed(2);
    if (chkPtt) chkPtt.checked = Boolean(settings.push_to_talk);
    if (chkHotwords) chkHotwords.checked = settings.use_project_hotwords !== false;
    if (chkCommands) chkCommands.checked = settings.enable_commands !== false;
    if (chkDenoise) chkDenoise.checked = settings.import_denoise !== false;
  }

  async function persistSettings() {
    readFormIntoSettings();
    if (!isTauriRuntime()) return;
    try {
      await saveDictationSettings(settings);
    } catch {
      // still
    }
  }

  async function refreshDevices() {
    if (!selMic || !isTauriRuntime()) return;
    try {
      const devices = await dictationListDevices();
      const prev = settings.mic_device || selMic.value || "";
      selMic.innerHTML = "";
      const defOpt = document.createElement("option");
      defOpt.value = "";
      defOpt.textContent = "(System-Standard)";
      selMic.append(defOpt);
      for (const dev of devices || []) {
        const opt = document.createElement("option");
        opt.value = dev.name;
        opt.textContent = dev.is_default ? `${dev.name} (Standard)` : dev.name;
        selMic.append(opt);
      }
      if (prev && [...selMic.options].some((o) => o.value === prev)) {
        selMic.value = prev;
      }
    } catch {
      // Mikrofonliste optional
    }
  }

  async function refreshStatus() {
    if (!isTauriRuntime()) {
      updateStatusUi("Nur Desktop-App", false, false);
      if (setupNotice) setupNotice.hidden = true;
      return;
    }
    try {
      const st = await dictationStatus();
      updateStatusUi(st.state_label, st.active, st.model_loaded);
      if (setupNotice) {
        setupNotice.hidden = st.runtime_installed && st.model_installed;
      }
    } catch {
      // ignore
    }
  }

  async function ensureListeners() {
    if (listenersReady || !isTauriRuntime()) return;
    listenersReady = true;
    try {
      await listen("dictation://level", (event) => {
        const p = event.payload || {};
        if (Array.isArray(p.bars)) lastBars = p.bars;
        lastSpeaking = Boolean(p.speaking);
        drawLevel();
      });
      await listen("dictation://status", (event) => {
        const p = event.payload || {};
        updateStatusUi(p.state, p.active, p.model_loaded);
        if (p.message) notify?.(p.message, p.state === "Fehler");
      });
      await listen("dictation://chunk", (event) => {
        const text = event.payload?.text;
        if (text) insertChunkAtCursor?.(text);
      });
      await listen("dictation://file-progress", (event) => {
        const p = event.payload || {};
        if (fileProgWrap) fileProgWrap.hidden = false;
        if (fileProgFill) fileProgFill.style.width = `${Math.round((p.percent || 0) * 100)}%`;
        if (fileProgLabel) fileProgLabel.textContent = p.stage || "";
      });
    } catch {
      listenersReady = false;
    }
  }

  async function start() {
    if (!isTauriRuntime()) {
      notify?.("Das Offline-Diktat ist nur in der Desktop-App verfügbar.", true);
      return;
    }
    await ensureListeners();
    readFormIntoSettings();
    try {
      await dictationStart({
        project_dir: getProjectDir?.() || null,
        quote_style: getQuoteStyle?.() || "de-standard",
        settings,
      });
      await refreshStatus();
    } catch (err) {
      notify?.(`${err}`, true);
      await refreshStatus();
    }
  }

  async function stop() {
    if (!isTauriRuntime()) return;
    try {
      await dictationStop();
    } catch {
      // ignore
    }
  }

  async function toggle() {
    if (isActive) await stop();
    else await start();
  }

  async function runTranscribeFile(filePath) {
    if (!filePath || !isTauriRuntime()) return;
    if (/\.(m4a|aac|mp4)$/i.test(filePath)) {
      notify?.(".m4a / AAC wird aus Lizenzgründen bewusst nicht unterstützt. Bitte .wav, .ogg, .flac oder .mp3 nutzen.", true);
      return;
    }
    await ensureListeners();
    readFormIntoSettings();
    if (fileProgWrap) fileProgWrap.hidden = false;
    if (fileProgFill) fileProgFill.style.width = "5%";
    if (fileProgLabel) fileProgLabel.textContent = "Starte Transkription…";
    if (btnCancelFile) btnCancelFile.disabled = false;

    try {
      const res = await dictationTranscribeFile({
        file_path: filePath,
        project_dir: getProjectDir?.() || null,
        quote_style: getQuoteStyle?.() || "de-standard",
        denoise: Boolean(chkDenoise?.checked),
        with_timestamps: Boolean(chkTimestamps?.checked),
        settings,
      });
      if (res.cancelled) {
        notify?.("Transkription abgebrochen.");
      } else if (res.text) {
        const mode = selImportTarget?.value || "cursor";
        if (mode === "chapter" && insertChapterWithText) {
          const base = filePath.split(/[\\/]/).pop().replace(/\.[^.]+$/, "");
          await insertChapterWithText(`Transkript: ${base}`, res.text);
        } else {
          insertChunkAtCursor?.(res.text);
        }
        notify?.(`Transkription abgeschlossen (${res.chunks} Abschnitt(e)).`);
      }
    } catch (err) {
      notify?.(`Transkription fehlgeschlagen: ${err}`, true);
    } finally {
      if (fileProgWrap) fileProgWrap.hidden = true;
      await refreshStatus();
    }
  }

  async function pickAndTranscribe() {
    const filePath = await pickAudioTranscribeFile();
    if (filePath) await runTranscribeFile(filePath);
  }

  // Events
  btnOpenRes?.addEventListener("click", () => openResourcesAi?.());
  btnRefreshMics?.addEventListener("click", refreshDevices);
  miniStopBtn?.addEventListener("click", stop);

  btnToggle?.addEventListener("click", () => {
    if (!settings.push_to_talk) toggle();
  });
  btnToggle?.addEventListener("pointerdown", () => {
    if (settings.push_to_talk && !pttHeld) {
      pttHeld = true;
      start();
    }
  });
  window.addEventListener("pointerup", () => {
    if (pttHeld) {
      pttHeld = false;
      stop();
    }
  });

  btnUnload?.addEventListener("click", async () => {
    if (!isTauriRuntime()) return;
    await dictationUnloadModel();
    await refreshStatus();
    notify?.("Sprachmodell entladen — Arbeitsspeicher freigegeben.");
  });

  btnCalibrate?.addEventListener("click", async () => {
    if (!isTauriRuntime()) return;
    btnCalibrate.disabled = true;
    const oldText = btnCalibrate.textContent;
    btnCalibrate.textContent = "Messe…";
    try {
      const next = await dictationCalibrateNoise(selMic?.value || null);
      if (rngThreshold) rngThreshold.value = String(next.toFixed(2));
      if (valThreshold) valThreshold.textContent = next.toFixed(2);
      await persistSettings();
      notify?.(`Grundrauschen kalibriert (Schwelle: ${next.toFixed(2)}).`);
    } catch (err) {
      notify?.(`Kalibrierung fehlgeschlagen: ${err}`, true);
    } finally {
      btnCalibrate.disabled = false;
      btnCalibrate.textContent = oldText;
    }
  });

  rngSilence?.addEventListener("input", () => {
    if (valSilence) valSilence.textContent = `${rngSilence.value} ms`;
  });
  rngThreshold?.addEventListener("input", () => {
    if (valThreshold) valThreshold.textContent = Number(rngThreshold.value).toFixed(2);
  });

  for (const el of [selMic, selModel, selLang, rngSilence, rngThreshold, chkPtt, chkHotwords, chkCommands, chkDenoise]) {
    el?.addEventListener("change", () => {
      persistSettings();
      if (el === chkPtt) updateStatusUi(statusEl?.textContent || "Bereit", isActive, false);
    });
  }

  btnPickFile?.addEventListener("click", pickAndTranscribe);
  btnCancelFile?.addEventListener("click", () => dictationCancelFile());

  if (dropZone) {
    dropZone.addEventListener("dragover", (e) => {
      e.preventDefault();
      dropZone.classList.add("is-dragover");
    });
    dropZone.addEventListener("dragleave", () => {
      dropZone.classList.remove("is-dragover");
    });
    dropZone.addEventListener("drop", (e) => {
      e.preventDefault();
      dropZone.classList.remove("is-dragover");
      const f = e.dataTransfer?.files?.[0];
      const p = f?.path;
      if (p) runTranscribeFile(p);
      else notify?.("Bitte über den Knopf „Audio-Datei wählen…“ öffnen.", true);
    });
  }

  async function init() {
    drawLevel();
    if (!isTauriRuntime()) {
      refreshStatus();
      return;
    }
    try {
      settings = await getDictationSettings();
    } catch {
      // defaults
    }
    applySettingsToForm();
    await refreshDevices();
    await refreshStatus();
    await ensureListeners();
  }

  return {
    init,
    toggle,
    start,
    stop,
    pickAndTranscribe,
    refreshStatus,
    onFocusModeChange: () => {
      if (miniCapsule) {
        const focusOn = document.body.classList.contains("is-focus-mode");
        miniCapsule.hidden = !(isActive && focusOn);
      }
    },
    isOpen: () => drawer?.classList.contains("is-open") || false,
  };
}
