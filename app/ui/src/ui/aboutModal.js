import humanAvatarUrl from "../assets/about_avatar_human.png";
import { getAppAboutInfo, isTauriRuntime, openDataDirFolder } from "../api/tauri.js";
import { renderMarkdown } from "./markdownRender.js";

/**
 * „Über Schreibmaschine RS“-Dialog (Spec 022 §4):
 * Dual-Medaillon (Sternbild Gemini & Human-Avatar), Version, aktive Features,
 * Datenordner inkl. Öffnen-Button und formatierte Lizenzen (ohne rohes Markdown).
 */
export function setupAboutModal({ notify }) {
  const backdrop = document.getElementById("about-modal-backdrop");
  if (!backdrop) {
    return { open: () => {}, close: () => {}, isOpen: () => false };
  }

  const verEl = document.getElementById("about-version");
  const featEl = document.getElementById("about-features");
  const dirEl = document.getElementById("about-data-dir");
  const creditEl = document.getElementById("about-credit");
  const licEl = document.getElementById("about-licenses");
  const avatarEl = document.getElementById("about-human-avatar");
  const btnOpenDir = document.getElementById("about-btn-open-dir");
  const btnClose = document.getElementById("about-btn-close");

  if (avatarEl && humanAvatarUrl) {
    avatarEl.src = humanAvatarUrl;
  }

  async function open() {
    backdrop.hidden = false;
    if (!isTauriRuntime()) return;
    try {
      const info = await getAppAboutInfo();
      if (verEl) verEl.textContent = `v${info.version}${info.portable ? " · Portable" : ""}`;
      if (featEl) featEl.textContent = (info.features || []).join(" · ") || "Standard";
      if (dirEl) dirEl.textContent = info.data_dir || "—";
      if (creditEl) {
        const raw = info.credit || "Developed by Gemini and a Human";
        creditEl.textContent = raw.startsWith("„") ? raw : `„${raw}“`;
      }
      if (licEl) {
        licEl.innerHTML = renderMarkdown(info.licenses_text || "");
      }
    } catch (err) {
      notify?.(`Info konnte nicht geladen werden: ${err}`, true);
    }
  }

  function close() {
    backdrop.hidden = true;
  }

  btnOpenDir?.addEventListener("click", async () => {
    try {
      await openDataDirFolder();
    } catch (err) {
      notify?.(`${err}`, true);
    }
  });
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

  return { open, close, isOpen: () => !backdrop.hidden };
}
