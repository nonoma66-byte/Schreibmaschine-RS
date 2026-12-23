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

export async function setActiveRoot(path) {
  return invoke("set_active_root", { path });
}

export async function getAssetBaseUrl() {
  return invoke("get_asset_base_url");
}

export async function importImage(sourcePath, projectDir) {
  return invoke("import_image", { sourcePath, projectDir });
}

export async function importCsv(sourcePath, projectDir) {
  return invoke("import_csv", { sourcePath, projectDir });
}

export async function readCsvPreview(projectDir, relPath, maxRows = 5) {
  return invoke("read_csv_preview", { projectDir, relPath, maxRows });
}

export async function readCsvFull(projectDir, relPath) {
  return invoke("read_csv_full", { projectDir, relPath });
}

export async function writeCsvFull(projectDir, relPath, rows, delimiter) {
  return invoke("write_csv_full", { projectDir, relPath, rows, delimiter });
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

export async function audioTriggerKey(kind) {
  return invoke("audio_trigger_key", { kind });
}

export async function audioSetConfig(config) {
  return invoke("audio_set_config", { config });
}

export async function audioListProfiles() {
  return invoke("audio_list_profiles");
}

export async function audioListAmbiencePresets() {
  return invoke("audio_list_ambience_presets");
}

export async function getAtmosphereSettings() {
  return invoke("get_atmosphere_settings");
}

export async function saveAtmosphereSettings(atmosphere) {
  return invoke("save_atmosphere_settings", { atmosphere });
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

export async function pickImageFiles({ multiple = false } = {}) {
  if (!isTauriRuntime()) return [];
  const selected = await openDialog({
    multiple,
    directory: false,
    filters: [{ name: "Bilder", extensions: ["png", "jpg", "jpeg", "webp", "svg"] }],
  });
  if (!selected) return [];
  return Array.isArray(selected) ? selected : [selected];
}

export async function pickCsvFile() {
  if (!isTauriRuntime()) return null;
  const selected = await openDialog({
    multiple: false,
    directory: false,
    filters: [{ name: "Tabellen (CSV/TSV)", extensions: ["csv", "tsv"] }],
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
