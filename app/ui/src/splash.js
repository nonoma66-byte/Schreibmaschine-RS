import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

const bgEl = document.getElementById("splash-bg");
const scrimEl = document.getElementById("splash-scrim");
const versionEl = document.getElementById("splash-version");
const statusEl = document.getElementById("splash-status");
const progressEl = document.getElementById("splash-progress");

function setProgress(message, progress) {
  if (typeof message === "string" && message.trim()) {
    statusEl.textContent = message;
  }
  const pct = Math.max(4, Math.min(100, Math.round((Number(progress) || 0) * 100)));
  progressEl.style.width = `${pct}%`;
}

async function waitForImageReady(imgEl, dataUrl) {
  return new Promise((resolve) => {
    let settled = false;
    const finish = (ok) => {
      if (settled) return;
      settled = true;
      clearTimeout(timer);
      resolve(ok);
    };
    const timer = setTimeout(() => finish(imgEl.complete && imgEl.naturalWidth > 0), 800);

    imgEl.onload = () => {
      if (typeof imgEl.decode === "function") {
        imgEl.decode().then(() => finish(true)).catch(() => finish(true));
      } else {
        finish(true);
      }
    };
    imgEl.onerror = () => finish(false);
    imgEl.src = dataUrl;
  });
}

function nextTwoFrames() {
  return new Promise((resolve) => {
    requestAnimationFrame(() => requestAnimationFrame(resolve));
  });
}

async function initSplash() {
  const statusListener = listen("splash:status", (event) => {
    const payload = event.payload || {};
    setProgress(payload.message, payload.progress);
  }).catch(() => {});

  try {
    const info = await invoke("get_splash_info");
    if (info?.version) {
      versionEl.textContent = `Version ${info.version}`;
    }
    if (info?.mode === "dark") {
      document.body.classList.add("is-dark");
    }
    if (info?.image_data_url) {
      const ok = await waitForImageReady(bgEl, info.image_data_url);
      if (ok) {
        bgEl.hidden = false;
        scrimEl.hidden = false;
        document.body.classList.add("has-image");
      }
    }
    setProgress("Starte Schreibmaschine RS…", 0.12);
  } catch {
    // Ruhiger Fallback auf typografisches Poster
  }

  await statusListener;
  await nextTwoFrames();
  invoke("show_splashscreen").catch(() => {});
}

initSplash();
