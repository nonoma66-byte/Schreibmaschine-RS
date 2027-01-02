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

export async function createProjectFolder(dirPath, title, author, template, defaultPreset) {
  return invoke("create_project", { dirPath, title, author, template, defaultPreset });
}

export async function saveProjectSettings({ manifestPath, meta, layout, bibliography, footnotes, projectUi, typography, letter }) {
  return invoke("save_project_settings", {
    manifestPath,
    meta: meta || null,
    layout: layout || null,
    bibliography: bibliography || null,
    footnotes: footnotes || null,
    projectUi: projectUi || null,
    typography: typography || null,
    letter: letter === undefined ? null : letter,
  });
}

export async function listResources() {
  return invoke("list_resources");
}

export async function downloadResource(id) {
  return invoke("download_resource", { id });
}

export async function removeResource(id) {
  return invoke("remove_resource", { id });
}

export async function listSnapshots(projectDir) {
  return invoke("list_snapshots", { projectDir });
}

export async function listSnapshotFiles(projectDir, snapshotId) {
  return invoke("list_snapshot_files", { projectDir, snapshotId });
}

export async function createSnapshot(projectDir, reason = "manual") {
  return invoke("create_snapshot", { projectDir, reason });
}

export async function restoreSnapshot(projectDir, snapshotId, singleFile = null) {
  return invoke("restore_snapshot", { projectDir, snapshotId, singleFile });
}

export async function exportProjectZip(projectDir, targetZip) {
  return invoke("export_project_zip", { projectDir, targetZip });
}

export async function importProjectZip(zipPath, targetDir) {
  return invoke("import_project_zip", { zipPath, targetDir });
}

export async function searchProject(manifestPath, opts) {
  return invoke("search_project", { manifestPath, opts });
}

export async function replaceInProject(manifestPath, opts, replacement) {
  return invoke("replace_in_project", { manifestPath, opts, replacement });
}

export async function getLektoratSettings() {
  return invoke("get_lektorat_settings");
}

export async function saveLektoratSettings(lektorat) {
  return invoke("save_lektorat_settings", { lektorat });
}

export async function listDictionaries(projectDir = null) {
  return invoke("list_dictionaries", { projectDir: projectDir || null });
}

export async function spellcheckDocument(text, lang, projectDir = null) {
  return invoke("spellcheck_document", { text, lang, projectDir: projectDir || null });
}

export async function spellcheckSuggest(word, lang, projectDir = null) {
  return invoke("spellcheck_suggest", { word, lang, projectDir: projectDir || null });
}

export async function getVocabulary(projectDir = null) {
  return invoke("get_vocabulary", { projectDir: projectDir || null });
}

export async function addVocabularyWord(scope, word, projectDir = null) {
  return invoke("add_vocabulary_word", { scope, word, projectDir: projectDir || null });
}

export async function removeVocabularyWord(scope, word, projectDir = null) {
  return invoke("remove_vocabulary_word", { scope, word, projectDir: projectDir || null });
}

export async function lookupSynonyms(word, projectDir = null) {
  return invoke("lookup_synonyms", { word, projectDir: projectDir || null });
}

export async function readStyleMarotten(projectDir = null) {
  return invoke("read_style_marotten", { projectDir: projectDir || null });
}

export async function openLookupUrl(template, word) {
  return invoke("open_lookup_url", { template, word });
}

export async function openDictsFolder() {
  return invoke("open_dicts_folder");
}

export async function analyzeCommas(text) {
  return invoke("analyze_commas", { text });
}

export async function analyzeQuotes(text, lang = null, projectQuotes = null) {
  return invoke("analyze_quotes", {
    text,
    lang: lang || null,
    projectQuotes: projectQuotes || null,
  });
}

export async function previewProjectQuotes(manifestPath, targetStyle) {
  return invoke("preview_project_quotes", { manifestPath, targetStyle });
}

export async function convertProjectQuotes(manifestPath, targetStyle) {
  return invoke("convert_project_quotes", { manifestPath, targetStyle });
}

export async function addChapter(manifestPath, title) {
  return invoke("add_chapter", { manifestPath, title });
}

export async function renameChapter(manifestPath, index, newTitle) {
  return invoke("rename_chapter", { manifestPath, index, newTitle });
}

export async function moveChapter(manifestPath, index, direction) {
  return invoke("move_chapter", { manifestPath, index, direction });
}

export async function removeChapter(manifestPath, index) {
  return invoke("remove_chapter", { manifestPath, index });
}

export async function addBookBlock(manifestPath, block, insertAt = null) {
  return invoke("add_book_block", { manifestPath, block, insertAt });
}

export async function updateBookBlock(manifestPath, index, block) {
  return invoke("update_book_block", { manifestPath, index, block });
}

export async function moveBookBlock(manifestPath, fromIndex, toIndex) {
  return invoke("move_book_block", { manifestPath, fromIndex, toIndex });
}

export async function removeBookBlock(manifestPath, index) {
  return invoke("remove_book_block", { manifestPath, index });
}

export async function listCslStyles(projectDir = null) {
  return invoke("list_csl_styles", { projectDir: projectDir || null });
}

export async function taxoList(projectDir) {
  return invoke("taxo_list", { projectDir });
}

export async function taxoSaveCard(projectDir, card) {
  return invoke("taxo_save_card", { projectDir, card });
}

export async function taxoSaveRaw(projectDir, id, raw) {
  return invoke("taxo_save_raw", { projectDir, id, raw });
}

export async function taxoDeleteCard(projectDir, id) {
  return invoke("taxo_delete_card", { projectDir, id });
}

export async function taxoInitProfile(projectDir, preset) {
  return invoke("taxo_init_profile", { projectDir, preset });
}

export async function taxoImportExternal(projectDir, sourcePaths) {
  return invoke("taxo_import_external", { projectDir, sourcePaths });
}

export async function taxoMigrateYaml(projectDir, yamlPath) {
  return invoke("taxo_migrate_yaml", { projectDir, yamlPath });
}

export async function taxoScanRadar({ projectDir, manifestPath, activeFile, activeContent, selectedCardIds }) {
  return invoke("taxo_scan_radar", {
    projectDir,
    manifestPath: manifestPath || null,
    activeFile: activeFile || null,
    activeContent: activeContent ?? null,
    selectedCardIds: selectedCardIds || [],
  });
}

export async function taxoBuildChapterContext({ projectDir, chapterPath, content, startLine = null, endLine = null }) {
  return invoke("taxo_build_chapter_context", {
    projectDir,
    chapterPath,
    content,
    startLine,
    endLine,
  });
}

export async function getEditorSettings() {
  return invoke("get_editor_settings");
}

export async function saveEditorSettings(editor) {
  return invoke("save_editor_settings", { editor });
}

export async function recordRecentItem(kind, path, label) {
  return invoke("record_recent_item", { kind, path, label });
}

export async function listNotes(projectDir) {
  return invoke("list_notes", { projectDir: projectDir || null });
}

export async function readNote(projectDir, name) {
  return invoke("read_note", { projectDir: projectDir || null, name });
}

export async function writeNote(projectDir, name, content) {
  return invoke("write_note", { projectDir: projectDir || null, name, content });
}

export async function renameNote(projectDir, oldName, newName) {
  return invoke("rename_note", { projectDir: projectDir || null, oldName, newName });
}

export async function deleteNote(projectDir, name) {
  return invoke("delete_note", { projectDir: projectDir || null, name });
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

export async function listProjectAssets(projectDir) {
  return invoke("list_project_assets", { projectDir });
}

export async function readProjectApparatus(projectDir) {
  return invoke("read_project_apparatus_cmd", { projectDir });
}

export async function saveProjectGlossary(projectDir, entries) {
  return invoke("save_project_glossary_cmd", { projectDir, entries });
}

export async function saveProjectRegisterTerms(projectDir, terms) {
  return invoke("save_project_register_terms_cmd", { projectDir, terms });
}

export async function listProjectDataFiles(projectDir) {
  return invoke("list_project_data_files", { projectDir });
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

export async function audioTriggerUiClick(style) {
  return invoke("audio_trigger_ui_click", { style });
}

export async function getRulerButtons() {
  return invoke("get_ruler_buttons");
}

export async function saveRulerButtons(buttons) {
  return invoke("save_ruler_buttons", { buttons });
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

export async function exportPandoc(request) {
  return invoke("export_pandoc", { request });
}

export async function detectExternalTools() {
  return invoke("detect_external_tools");
}

export async function getToolsSettings() {
  return invoke("get_tools_settings");
}

export async function saveToolsSettings(tools) {
  return invoke("save_tools_settings", { tools });
}

export async function listIccProfiles(projectDir = null) {
  return invoke("list_icc_profiles", { projectDir: projectDir || null });
}

export async function importExternalDocument(sourcePath, projectDir = null) {
  return invoke("import_external_document", { sourcePath, projectDir: projectDir || null });
}

export async function analyzeImportText(content, quoteStyle = null) {
  return invoke("analyze_import_text", { content, quoteStyle: quoteStyle || null });
}

export async function fixImportText(content, issueKinds, quoteStyle = null) {
  return invoke("fix_import_text", { content, issueKinds, quoteStyle: quoteStyle || null });
}

export async function runProjectPreflight(manifestPath, presetId, overrides, activeFile = null, activeContent = null) {
  return invoke("run_project_preflight_cmd", {
    manifestPath,
    presetId,
    overrides,
    activeFile: activeFile || null,
    activeContent: activeContent ?? null,
  });
}

export async function createPrintPackage({
  manifestPath,
  presetId,
  overrides,
  targetZip,
  includeFrontmatter = true,
  gsProfile = "standard",
  iccProfilePath = null,
}) {
  return invoke("create_print_package_cmd", {
    manifestPath,
    presetId,
    overrides,
    targetZip,
    includeFrontmatter,
    gsProfile,
    iccProfilePath: iccProfilePath || null,
  });
}

export async function computeDiffAgainstSnapshot(projectDir, snapshotId, relFile, currentText) {
  return invoke("compute_diff_against_snapshot", { projectDir, snapshotId, relFile, currentText });
}

export async function computeDiffAgainstFile(externalPath, currentText) {
  return invoke("compute_diff_against_file", { externalPath, currentText });
}

export async function applyDiffMarks(baseText, revisedText, selectedHunkIds = null, author = null) {
  return invoke("apply_diff_marks", {
    baseText,
    revisedText,
    selectedHunkIds: selectedHunkIds || null,
    author: author || null,
  });
}

export async function pickImportFile() {
  if (!isTauriRuntime()) return null;
  const selected = await openDialog({
    multiple: false,
    directory: false,
    title: "Dokument importieren (.docx, .odt, .html, .md, .dj)",
    filters: [{ name: "Dokumente", extensions: ["docx", "odt", "html", "htm", "md", "markdown", "dj", "djot"] }],
  });
  return typeof selected === "string" ? selected : null;
}

export async function pickBatchDir() {
  if (!isTauriRuntime()) return null;
  const selected = await openDialog({
    multiple: false,
    directory: true,
    title: "Zielordner für kapitelweisen Stapel-Export wählen",
  });
  return typeof selected === "string" ? selected : null;
}

export async function pickSaveFormat(defaultPath, format) {
  if (!isTauriRuntime()) return null;
  const ext = String(format || "pdf").toLowerCase();
  const labels = {
    pdf: "PDF-Dokument (.pdf)",
    docx: "Word-Dokument (.docx)",
    epub: "E-Book (.epub)",
    odt: "LibreOffice-Dokument (.odt)",
    html: "Webseite (.html)",
  };
  const selected = await saveDialog({
    defaultPath: defaultPath || `export.${ext}`,
    filters: [{ name: labels[ext] || ext.toUpperCase(), extensions: [ext] }],
  });
  return typeof selected === "string" ? selected : null;
}

export async function pickReferenceDoc() {
  if (!isTauriRuntime()) return null;
  const selected = await openDialog({
    multiple: false,
    directory: false,
    title: "Word-Mustervorlage wählen (--reference-doc)",
    filters: [{ name: "Word-Vorlage", extensions: ["docx"] }],
  });
  return typeof selected === "string" ? selected : null;
}

export async function pickDiffFile() {
  if (!isTauriRuntime()) return null;
  const selected = await openDialog({
    multiple: false,
    directory: false,
    title: "Vergleichsdatei wählen (.typ, .docx, .odt, .md)",
    filters: [{ name: "Text & Dokumente", extensions: ["typ", "txt", "docx", "odt", "md", "html", "dj"] }],
  });
  return typeof selected === "string" ? selected : null;
}

export async function renderPreviewSvgs(request) {
  return invoke("render_preview_svgs", { request });
}

export async function openExportedPdf(path) {
  return invoke("open_exported_pdf", { path });
}

export async function renderMathSvg(formula, display = false, color = null) {
  return invoke("render_math_svg", { formula, display, color });
}

export async function getThemeBaseUrl() {
  return invoke("get_theme_base_url");
}

export async function getUiSettings() {
  return invoke("get_ui_settings");
}

export async function saveUiSettings(ui) {
  return invoke("save_ui_settings", { ui });
}

export async function getThemeScheduleSettings() {
  return invoke("get_theme_schedule_settings");
}

export async function saveThemeScheduleSettings(theme) {
  return invoke("save_theme_schedule_settings", { theme });
}

export async function setWindowDecorations(decorations) {
  return invoke("set_window_decorations", { decorations });
}

export async function getLockKeyStates() {
  return invoke("get_lock_key_states");
}

export async function setSplashStatus(message, progress) {
  return invoke("set_splash_status", { message, progress });
}

export async function closeSplashscreen() {
  return invoke("close_splashscreen");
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

export async function pickNewProjectDir() {
  if (!isTauriRuntime()) return null;
  const selected = await openDialog({
    multiple: false,
    directory: true,
    title: "Zielordner für neues Projekt wählen",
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

export async function pickSaveZip(defaultPath) {
  if (!isTauriRuntime()) return null;
  const selected = await saveDialog({
    defaultPath: defaultPath || "projekt.zip",
    filters: [{ name: "Projekt-Archiv (.zip)", extensions: ["zip"] }],
  });
  return typeof selected === "string" ? selected : null;
}

export async function pickOpenZip() {
  if (!isTauriRuntime()) return null;
  const selected = await openDialog({
    multiple: false,
    directory: false,
    filters: [{ name: "Projekt-Archiv (.zip)", extensions: ["zip"] }],
  });
  return typeof selected === "string" ? selected : null;
}

export async function pickTaxoFiles() {
  if (!isTauriRuntime()) return [];
  const selected = await openDialog({
    multiple: true,
    directory: false,
    title: "Externe TaxoLang-Zettel wählen (.taxo)",
    filters: [{ name: "TaxoLang-Zettel (.taxo)", extensions: ["taxo"] }],
  });
  if (!selected) return [];
  return Array.isArray(selected) ? selected : [selected];
}

export async function pickLegacyYamlFile() {
  if (!isTauriRuntime()) return null;
  const selected = await openDialog({
    multiple: false,
    directory: false,
    title: "Altdatei importieren (lexikon.yaml / zeitschiene.yaml)",
    filters: [{ name: "YAML-Dateien", extensions: ["yaml", "yml"] }],
  });
  return typeof selected === "string" ? selected : null;
}

// =============================================================================
// Spec 015: Quellen-Werkstatt (literatur.bib, CSL-Vorschau, SSRF-Abruf, Assistent)
// =============================================================================

export async function bibList(projectDir, bibFile = null) {
  return invoke("bib_list", { projectDir, bibFile });
}

export async function bibSaveEntry(projectDir, entry, { bibFile = null, originalKey = null } = {}) {
  return invoke("bib_save_entry", { projectDir, bibFile, originalKey, entry });
}

export async function bibSaveRaw(projectDir, rawBlock, { bibFile = null, originalKey = null } = {}) {
  return invoke("bib_save_raw", { projectDir, bibFile, originalKey, rawBlock });
}

export async function bibDeleteEntry(projectDir, key, bibFile = null) {
  return invoke("bib_delete_entry", { projectDir, bibFile, key });
}

export async function bibGenerateKey({ author = "", year = "", title = "", existingKeys = [] }) {
  return invoke("bib_generate_key", { author, year, title, existingKeys });
}

export async function bibPreviewCsl({ projectDir = null, cslName = null, lang = "de", rawBlock = null, entry = null }) {
  return invoke("bib_preview_csl", { projectDir, cslName, lang, rawBlock, entry });
}

export async function bibScanRadar({ projectDir, bibFile = null, manifestPath = null, activeFile = null, activeContent = null }) {
  return invoke("bib_scan_radar", { projectDir, bibFile, manifestPath, activeFile, activeContent });
}

export async function bibFetchSource(projectDir, kind, query, bibFile = null) {
  return invoke("bib_fetch_source", { projectDir, bibFile, kind, query });
}

export async function fetchSafeHtml(url) {
  return invoke("fetch_safe_html", { url });
}

export async function bibImportClipboard(projectDir, rawText, bibFile = null) {
  return invoke("bib_import_clipboard", { projectDir, bibFile, rawText });
}

export async function bibParseManualList(projectDir, rawText, bibFile = null) {
  return invoke("bib_parse_manual_list", { projectDir, bibFile, rawText });
}

export async function bibDetectManualSection(content) {
  return invoke("bib_detect_manual_section", { content });
}

export async function bibScanFootnoteMatches(projectDir, content, bibFile = null) {
  return invoke("bib_scan_footnote_matches", { projectDir, bibFile, content });
}

// =============================================================================
// Spec 018: Briefmaschine & Word-Briefvorlagen-Extraktor
// =============================================================================

export async function listLetterProfiles() {
  return invoke("list_letter_profiles");
}

export async function saveLetterProfile(profile) {
  return invoke("save_letter_profile", { profile });
}

export async function duplicateLetterProfile(id) {
  return invoke("duplicate_letter_profile", { id });
}

export async function deleteLetterProfile(id) {
  return invoke("delete_letter_profile", { id });
}

export async function extractWordLetterTemplate(filePath, templateName = null) {
  return invoke("extract_word_letter_template", { filePath, templateName });
}

export async function listWordLetterTemplates() {
  return invoke("list_word_letter_templates");
}

export async function deleteWordLetterTemplate(slug) {
  return invoke("delete_word_letter_template", { slug });
}

export async function renderLetterBlindtextPreview(request) {
  return invoke("render_letter_blindtext_preview", { request });
}

export async function pickWordTemplateFile() {
  if (!isTauriRuntime()) return null;
  const selected = await openDialog({
    multiple: false,
    directory: false,
    title: "Word-Briefvorlage wählen (.dotx / .docx)",
    filters: [{ name: "Word-Briefvorlagen (.dotx, .docx)", extensions: ["dotx", "docx"] }],
  });
  return typeof selected === "string" ? selected : null;
}

export async function pickLetterAssetFile(title = "Grafik wählen (Logo / Unterschrift)") {
  if (!isTauriRuntime()) return null;
  const selected = await openDialog({
    multiple: false,
    directory: false,
    title,
    filters: [{ name: "Bilder", extensions: ["png", "jpg", "jpeg", "svg", "webp", "gif", "bmp"] }],
  });
  return typeof selected === "string" ? selected : null;
}

// =============================================================================
// Spec 019: Cooklang-Modul & Kochbuch-Werkstatt
// =============================================================================

export async function listProjectRecipes(projectDir) {
  return invoke("list_project_recipes", { projectDir });
}

export async function readRecipeFile(projectDir, relPath) {
  return invoke("read_recipe_file", { projectDir, relPath });
}

export async function saveRecipeFile(projectDir, relPath, content) {
  return invoke("save_recipe_file", { projectDir, relPath, content });
}

export async function createRecipeFile(projectDir, title) {
  return invoke("create_recipe_file", { projectDir, title });
}

export async function parseRecipePreview({ projectDir = null, relPath = null, rawSource = null, targetServings = null } = {}) {
  return invoke("parse_recipe_preview", { projectDir, relPath, rawSource, targetServings });
}

// =============================================================================
// Spec 020: Hardware-Erkennung & CPU-First-Offline-Diktat (Parakeet TDT v3)
// =============================================================================

export async function getHardwareProfile() {
  return invoke("get_hardware_profile");
}

export async function getDictationSettings() {
  return invoke("get_dictation_settings");
}

export async function saveDictationSettings(diktat) {
  return invoke("save_dictation_settings", { diktat });
}

export async function dictationListDevices() {
  return invoke("dictation_list_devices");
}

export async function dictationStatus() {
  return invoke("dictation_status");
}

export async function dictationStart(request = {}) {
  return invoke("dictation_start", { request });
}

export async function dictationStop() {
  return invoke("dictation_stop");
}

export async function dictationCalibrateNoise(deviceName = null) {
  return invoke("dictation_calibrate_noise", { deviceName });
}

export async function dictationUnloadModel() {
  return invoke("dictation_unload_model");
}

export async function dictationTranscribeFile(request) {
  return invoke("dictation_transcribe_file", { request });
}

export async function dictationCancelFile() {
  return invoke("dictation_cancel_file");
}

export async function pickAudioTranscribeFile() {
  if (!isTauriRuntime()) return null;
  const selected = await openDialog({
    multiple: false,
    directory: false,
    title: "Audio-Datei für Offline-Transkription wählen",
    filters: [{ name: "Lizenzfreie Audio-Dateien (.wav, .ogg, .flac, .mp3)", extensions: ["wav", "ogg", "flac", "mp3"] }],
  });
  return typeof selected === "string" ? selected : null;
}

// =============================================================================
// Spec 021: Lokale KI (text_core T0–T6), ProjektGedächtnis & BYOM (.gguf)
// =============================================================================

export async function getTextCoreSettings() {
  return invoke("get_text_core_settings");
}

export async function saveTextCoreSettings(settings) {
  return invoke("save_text_core_settings", { settings });
}

export async function textCoreStatus() {
  return invoke("text_core_status");
}

export async function textCoreUnload() {
  return invoke("text_core_unload");
}

export async function textCoreCancel() {
  return invoke("text_core_cancel");
}

export async function textCoreDetectLanguages(text, defaultLang = "de") {
  return invoke("text_core_detect_languages", { text, defaultLang });
}

export async function textCoreCheckCommas(text, includeAi = true) {
  return invoke("text_core_check_commas", { text, includeAi });
}

export async function textCoreCheckConfusables(text) {
  return invoke("text_core_check_confusables", { text });
}

export async function textCoreExtractEntities(text, projectDir = null, labels = null) {
  return invoke("text_core_extract_entities", { text, projectDir, labels });
}

export async function textCoreExtractTimes(text) {
  return invoke("text_core_extract_times", { text });
}

export async function textCoreBuildTaxoDraft(projectDir, source) {
  return invoke("text_core_build_taxo_draft", { projectDir, source });
}

export async function textCoreNoteEchoes(projectDir, queryText, limit = 8) {
  return invoke("text_core_note_echoes", { projectDir, queryText, limit });
}

export async function textCoreFindDuplicates(projectDir, minScore = 0.55, limit = 15) {
  return invoke("text_core_find_duplicates", { projectDir, minScore, limit });
}

export async function textCoreConsistencyCheck(projectDir, chapterPath, content) {
  return invoke("text_core_consistency_check", { projectDir, chapterPath, content });
}

export async function textCoreListByomModels() {
  return invoke("text_core_list_byom_models");
}

export async function textCoreOpenLlmFolder() {
  return invoke("text_core_open_llm_folder");
}

export async function textCoreRunWorkshopTask({ requestId, request, projectDir = null, chapterPath = null }) {
  return invoke("text_core_run_workshop_task", { requestId, request, projectDir, chapterPath });
}

// =============================================================================
// Spec 022: Theme-Studio, Hybrid-Ghostwriter, Alltagshelfer & v1.0-Finish
// =============================================================================

export async function ghostwriterSuggest(prefix, text, projectDir = null, minChars = 4) {
  return invoke("ghostwriter_suggest", { prefix, text, projectDir, minChars });
}

export async function getGhostwriterSettings() {
  return invoke("get_ghostwriter_settings");
}

export async function saveGhostwriterSettings(settings) {
  return invoke("save_ghostwriter_settings", { settings });
}

export async function loadSearchStore() {
  return invoke("load_search_store_cmd");
}

export async function saveSearchStore(store) {
  return invoke("save_search_store_cmd", { store });
}

export async function pushSearchHistory(query) {
  return invoke("push_search_history_cmd", { query });
}

export async function saveUserTheme(payload) {
  return invoke("save_user_theme_cmd", { payload });
}

export async function exportThemeBundle(themeId, destPath) {
  return invoke("export_theme_bundle_cmd", { themeId, destPath });
}

export async function importThemeBundle(srcPath) {
  return invoke("import_theme_bundle_cmd", { srcPath });
}

export async function pickThemeImportFile() {
  if (!isTauriRuntime()) return null;
  const selected = await openDialog({
    multiple: false,
    directory: false,
    title: "Theme-Paket importieren (.zip / .json)",
    filters: [{ name: "Theme-Paket", extensions: ["zip", "json"] }],
  });
  return typeof selected === "string" ? selected : null;
}

export async function pickThemeExportFile(defaultName = "theme.zip") {
  if (!isTauriRuntime()) return null;
  const selected = await saveDialog({
    defaultPath: defaultName,
    title: "Theme-Paket exportieren",
    filters: [
      { name: "Theme-ZIP", extensions: ["zip"] },
      { name: "Theme-JSON", extensions: ["json"] },
    ],
  });
  return typeof selected === "string" ? selected : null;
}

export async function readStandaloneRecipe(absPath) {
  return invoke("read_standalone_recipe_cmd", { absPath });
}

export async function saveStandaloneRecipe(absPath, content) {
  return invoke("save_standalone_recipe_cmd", { absPath, content });
}

export async function parseStandaloneRecipe({ absPath = null, rawSource = null, targetServings = null } = {}) {
  return invoke("parse_standalone_recipe_cmd", { absPath, rawSource, targetServings });
}

export async function exportSingleRecipePdf({ cookPath, outputPdf, options = {} }) {
  return invoke("export_single_recipe_pdf_cmd", { cookPath, outputPdf, options });
}

export async function pickOfficeTableFile() {
  if (!isTauriRuntime()) return null;
  const selected = await openDialog({
    multiple: false,
    directory: false,
    title: "Tabelle aus Word oder LibreOffice importieren",
    filters: [
      { name: "Word / LibreOffice (*.docx, *.odt)", extensions: ["docx", "odt"] },
      { name: "Word-Dokument (*.docx)", extensions: ["docx"] },
      { name: "LibreOffice Writer (*.odt)", extensions: ["odt"] },
    ],
  });
  return typeof selected === "string" ? selected : null;
}

export async function extractOfficeTables(path) {
  return invoke("extract_office_tables_cmd", { path });
}

export async function renderRecipeAsProsa(request) {
  return invoke("render_recipe_as_prosa_cmd", { request });
}

export async function listSetzkastenPackages(projectDir = null) {
  return invoke("list_setzkasten_packages_cmd", { projectDir });
}

export async function listAvailableFonts(projectDir = null) {
  return invoke("list_available_fonts_cmd", { projectDir });
}

export async function vectorizePreview(sourcePath, options = null) {
  return invoke("vectorize_preview", { sourcePath, options: options || null });
}

export async function vectorizeSave(sourcePath, projectDir, targetRelPath, options = null) {
  return invoke("vectorize_save", {
    sourcePath,
    projectDir,
    targetRelPath,
    options: options || null,
  });
}

export async function pickRasterImageForVectorize() {
  if (!isTauriRuntime()) return null;
  const selected = await openDialog({
    multiple: false,
    directory: false,
    title: "Rastergrafik für die Vektor-Werkstatt wählen",
    filters: [{ name: "Bilder (PNG, JPG, WebP)", extensions: ["png", "jpg", "jpeg", "webp"] }],
  });
  return typeof selected === "string" ? selected : null;
}

export async function pickStandaloneCookFile() {
  if (!isTauriRuntime()) return null;
  const selected = await openDialog({
    multiple: false,
    directory: false,
    title: "Cooklang-Rezept öffnen (.cook)",
    filters: [{ name: "Cooklang Rezept (.cook)", extensions: ["cook"] }],
  });
  return typeof selected === "string" ? selected : null;
}

export async function pickSaveStandaloneCookFile(defaultName = "neues_rezept.cook") {
  if (!isTauriRuntime()) return null;
  const selected = await saveDialog({
    defaultPath: defaultName,
    title: "Neues Cooklang-Rezept anlegen (.cook)",
    filters: [{ name: "Cooklang Rezept (.cook)", extensions: ["cook"] }],
  });
  return typeof selected === "string" ? selected : null;
}

export async function pickRecipePdfOutput(defaultName = "rezept.pdf") {
  if (!isTauriRuntime()) return null;
  const selected = await saveDialog({
    defaultPath: defaultName,
    title: "Einzelrezept als PDF speichern",
    filters: [{ name: "PDF-Dokument", extensions: ["pdf"] }],
  });
  return typeof selected === "string" ? selected : null;
}

export async function getHandbookMarkdown() {
  return invoke("get_handbook_markdown");
}

export async function getAppAboutInfo() {
  return invoke("get_app_about_info");
}

export async function openDataDirFolder() {
  return invoke("open_data_dir_folder");
}

export async function getStartupOpenPath() {
  return invoke("get_startup_open_path");
}
