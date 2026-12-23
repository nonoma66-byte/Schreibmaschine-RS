import { invoke } from "@tauri-apps/api/core";
import { open as openDialog, save as saveDialog } from "@tauri-apps/plugin-dialog";

export function isTauriRuntime() {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export async function openManuscriptFile(path) {
  return invoke("open_file", { path });
}

export async function saveManuscriptFile(path, content) {
  return invoke("save_file", { path, content });
}

export async function openProjectFolder(path) {
  return invoke("open_project", { path });
}

export async function readProjectChapters(path) {
  return invoke("read_project_chapters", { path });
}

export async function listPresets() {
  return invoke("list_presets");
}

export async function listThemes() {
  return invoke("list_themes");
}

export async function loadThemeCss(id, persist = true) {
  return invoke("load_theme_css", { id, persist });
}

export async function listPlugins() {
  return invoke("list_plugins");
}

export async function setPluginEnabled(id, enabled) {
  return invoke("set_plugin_enabled", { id, enabled });
}

export async function readPluginConfig(id) {
  return invoke("read_plugin_config", { id });
}

export async function writePluginConfig(id, config) {
  return invoke("write_plugin_config", { id, config });
}

export async function getDataDirInfo() {
  return invoke("get_data_dir_info");
}

export async function exportPdf(request) {
  return invoke("export_pdf", { request });
}

export async function pickOpenFile() {
  if (!isTauriRuntime()) return null;
  const selected = await openDialog({
    multiple: false,
    directory: false,
    filters: [{ name: "Prosa-Typst (.typ)", extensions: ["typ", "txt"] }],
  });
  return typeof selected === "string" ? selected : null;
}

export async function pickProjectDir() {
  if (!isTauriRuntime()) return null;
  const selected = await openDialog({
    multiple: false,
    directory: true,
    title: "Projektordner wählen (mit projekt.toml)",
  });
  return typeof selected === "string" ? selected : null;
}

export async function pickSaveFile(defaultPath) {
  if (!isTauriRuntime()) return null;
  const selected = await saveDialog({
    defaultPath: defaultPath || "manuskript.typ",
    filters: [{ name: "Prosa-Typst (.typ)", extensions: ["typ"] }],
  });
  return typeof selected === "string" ? selected : null;
}

export async function pickSavePdf(defaultPath) {
  if (!isTauriRuntime()) return null;
  const selected = await saveDialog({
    defaultPath: defaultPath || "export.pdf",
    filters: [{ name: "PDF-Dokument (.pdf)", extensions: ["pdf"] }],
  });
  return typeof selected === "string" ? selected : null;
}
