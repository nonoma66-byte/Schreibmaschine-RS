import { listen } from "@tauri-apps/api/event";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";

import {
  addChapter,
  addBookBlock,
  addVocabularyWord,
  analyzeCommas,
  analyzeImportText,
  analyzeQuotes,
  applyDiffMarks,
  audioListAmbiencePresets,
  audioListProfiles,
  audioTriggerKey,
  audioTriggerUiClick,
  bibDeleteEntry,
  bibDetectManualSection,
  bibFetchSource,
  fetchSafeHtml,
  bibGenerateKey,
  bibImportClipboard,
  bibList,
  bibParseManualList,
  bibPreviewCsl,
  bibSaveEntry,
  bibSaveRaw,
  bibScanFootnoteMatches,
  bibScanRadar,
  closeSplashscreen,
  convertProjectQuotes,
  createPrintPackage,
  createProjectFolder,
  createRecipeFile,
  deleteNote,
  detectExternalTools,
  exportPandoc,
  exportPdf,
  exportProjectZip,
  fixImportText,
  getAssetBaseUrl,
  getAtmosphereSettings,
  getDataDirInfo,
  getEditorSettings,
  getGhostwriterSettings,
  getLektoratSettings,
  getRulerButtons,
  getStartupOpenPath,
  getThemeBaseUrl,
  getThemeScheduleSettings,
  getToolsSettings,
  getUiSettings,
  getVocabulary,
  ghostwriterSuggest,
  importCsv,
  importExternalDocument,
  importImage,
  importProjectZip,
  isTauriRuntime,
  listDictionaries,
  listAvailableFonts,
  listCslStyles,
  listIccProfiles,
  listNotes,
  listPlugins,
  listProjectRecipes,
  listSetzkastenPackages,
  parseRecipePreview,
  parseStandaloneRecipe,
  pickRasterImageForVectorize,
  listPresets,
  listProjectAssets,
  listProjectDataFiles,
  readProjectApparatus,
  saveProjectGlossary,
  saveProjectRegisterTerms,
  listSnapshots,
  listThemes,
  loadThemeCss,
  lookupSynonyms,
  moveChapter,
  moveBookBlock,
  vectorizePreview,
  vectorizeSave,
  openDictsFolder,
  openLookupUrl,
  openManuscriptFile,
  openExportedPdf,
  openProjectFolder,
  pickBatchDir,
  pickCsvFile,
  pickDiffFile,
  pickImageFiles,
  pickImportFile,
  pickLegacyYamlFile,
  pickNewProjectDir,
  pickOpenFile,
  pickOpenZip,
  pickProjectDir,
  pickReferenceDoc,
  pickSaveFile,
  pickSaveFormat,
  pickSavePdf,
  pickSaveStandaloneCookFile,
  pickSaveZip,
  pickStandaloneCookFile,
  pickTaxoFiles,
  computeDiffAgainstFile,
  computeDiffAgainstSnapshot,
  previewProjectQuotes,
  readCsvFull,
  readCsvPreview,
  readNote,
  readPluginConfig,
  readProjectChapters,
  readStyleMarotten,
  recordRecentItem,
  removeChapter,
  removeBookBlock,
  removeVocabularyWord,
  renameChapter,
  renameNote,
  renderMathSvg,
  renderPreviewSvgs,
  runProjectPreflight,
  saveAtmosphereSettings,
  saveEditorSettings,
  saveGhostwriterSettings,
  saveLektoratSettings,
  saveManuscriptFile,
  saveProjectSettings,
  saveRulerButtons,
  saveStandaloneRecipe,
  saveThemeScheduleSettings,
  saveToolsSettings,
  saveUiSettings,
  updateBookBlock,
  setPluginEnabled,
  setSplashStatus,
  spellcheckDocument,
  textCoreCheckCommas,
  spellcheckSuggest,
  taxoBuildChapterContext,
  taxoDeleteCard,
  taxoImportExternal,
  taxoInitProfile,
  taxoList,
  taxoMigrateYaml,
  taxoSaveCard,
  taxoSaveRaw,
  taxoScanRadar,
  writeCsvFull,
  writeNote,
  writePluginConfig,
} from "./api/tauri.js";
import { createBlockWidgetRegistry } from "./editor/blockWidgets.js";
import {
  createEditorFacade,
  createProsaEditor,
  insertAtCursor,
  jumpToEditorPos,
  refreshEditorBlockWidgets,
  refreshInteractiveCards,
  refreshMathWidgets,
  redoEditor,
  replaceEditorContent,
  setEditorFocusDimming,
  setEditorBibEntries,
  setFootnoteOffset,
  setGhostwriterConfig,
  setShowInvisibleChars,
  toggleInlineWrap,
  undoEditor,
} from "./editor/editor.js";
import { scanFootnotes } from "./editor/bookProsa.js";
import {
  serializeBild,
  serializeBildreihe,
  serializeCsvTabelle,
  serializeRezept,
  serializeTable,
} from "./editor/prosaBlocks.js";
import { setupDeskDecor } from "./desk.js";
import { parseDocHeader, upsertDocHeader } from "./editor/docHeader.js";
import { createMechanicsEngine } from "./mechanics.js";
import { createPluginHost } from "./plugin-api.js";
import { setupAboutModal } from "./ui/aboutModal.js";
import {
  BLINDTEXT_GERMAN,
  BLINDTEXT_LOREM,
  BLINDTEXT_PROSA_TYPST,
  createBlindtextStore,
} from "./ui/blindtext.js";
import { setupCommandPalette } from "./ui/commandPalette.js";
import { createAutoThemeController } from "./ui/autoTheme.js";
import { setupCsvModal } from "./ui/csvModal.js";
import { setupDiagramModal } from "./ui/diagramModal.js";
import { setupDrawers } from "./ui/drawers.js";
import { setupEditorContextMenu } from "./ui/editorContextMenu.js";
import {
  BOOK_BLOCK_TYPES,
  openBookBlockEditor,
  renderBookBlueprintList,
} from "./ui/bookBlueprint.js";
import { setupFindBar } from "./ui/findBar.js";
import { setupFootnoteApparatus } from "./ui/footnoteApparatus.js";
import { setupHelpModal } from "./ui/helpModal.js";
import { setupLektoratDrawer } from "./ui/lektoratDrawer.js";
import { setupLockKeys } from "./ui/lockKeys.js";
import { setupNotesDrawer } from "./ui/notesDrawer.js";
import {
  computeTextStats,
  extractHeadings,
  renderOutline,
  renderStatsBar,
} from "./ui/outlineAndStats.js";
import { setupPageGuides } from "./ui/pageGuides.js";
import { setupDiffModal } from "./ui/diffModal.js";
import { setupDictationDrawer } from "./ui/dictationDrawer.js";
import { setupTextCoreDrawer } from "./ui/textCoreDrawer.js";
import { setupImportAssistantModal } from "./ui/importAssistantModal.js";
import { setupLetterPane } from "./ui/letterPane.js";
import { setupLetterProfileModal } from "./ui/letterProfileModal.js";
import { setupPreflightPane } from "./ui/preflightPane.js";
import { setupPreviewOverlay } from "./ui/previewOverlay.js";
import { setupProjectSearchModal } from "./ui/projectSearchModal.js";
import { setupPromptModal } from "./ui/promptModal.js";
import { setupRecipeEditorModal } from "./ui/recipeEditorModal.js";
import { setupRecipeInsertModal } from "./ui/recipeInsertModal.js";
import { setupResourcesModal } from "./ui/resourcesModal.js";
import { setupRuler } from "./ui/ruler.js";
import { setupSnapshotsModal } from "./ui/snapshotsModal.js";
import { setupTableModal } from "./ui/tableModal.js";
import { setupBibAssistantModal } from "./ui/bibAssistantModal.js";
import { setupSourcesDrawer } from "./ui/sourcesDrawer.js";
import { setupSourcesEditorModal } from "./ui/sourcesEditorModal.js";
import { setupTaxoDrawer } from "./ui/taxoDrawer.js";
import { setupTaxoEditorModal } from "./ui/taxoEditorModal.js";
import { renderThemeGallery } from "./ui/themeGallery.js";
import { setupThemeStudioModal } from "./ui/themeStudioModal.js";
import { setupTitlebar } from "./ui/titlebar.js";
import { createVectorizeModal } from "./ui/vectorizeModal.js";
import { setupWorkshopsDrawer } from "./ui/workshopsDrawer.js";

const IMAGE_EXTS = new Set(["png", "jpg", "jpeg", "webp", "svg"]);
const CSV_EXTS = new Set(["csv", "tsv"]);

const DEFAULT_ATMOSPHERE = {
  master_enabled: true,
  sound_enabled: true,
  volume: 0.65,
  sound_profile: "mechanisch_klassisch",
  ambience_enabled: false,
  ambience_volume: 0.25,
  ambience_preset: "auto",
  bell_enabled: true,
  bell_column: 72,
  ruler_visible: true,
  ruler_style: "auto",
  mechanics_enabled: true,
  recoil_enabled: true,
  typewriter_mode: false,
  focus_mode: false,
  desk_decor_enabled: true,
  ui_clicks_enabled: false,
};

const FALLBACK_AMBIENCE_PRESETS = [
  { id: "soft_room", name: "Sanfte Raumruhe", description: "Warmes, ruhiges Grundrauschen wie in einem stillen Arbeitszimmer." },
  { id: "rain", name: "Regen (Krimi / Noir)", description: "Gleichmäßiger Regen mit feinen Stereo-Tropfen und sanftem Wind." },
  { id: "fireplace", name: "Kaminfeuer", description: "Ruhige Kamin-Glut mit gelegentlichem Holzknistern im Stereo-Panorama." },
  { id: "clock_room", name: "Standuhr & Archiv (Historiker)", description: "Stiller Lesesaal mit tiefem, gemächlichem 2-Sekunden-Pendel." },
  { id: "clockwork_steam", name: "Uhrwerk & Dampf (Steampunk)", description: "Metallisches Pendel-Ticken mit sporadischem, weichem Dampfzischen." },
  { id: "scifi_hum", name: "Orbital-Brummen (Sci-Fi)", description: "Tiefer Raumschiff-Bordton mit sanfter Luftzirkulation." },
  { id: "ocean", name: "Meeresrauschen", description: "Organisch an- und abschwellende Brandung durch zwei verschobene Wellen." },
  { id: "night_train", name: "Nachtzug", description: "Tiefes, weiches Rollgeräusch mit dezentem Schienenstoß-Rhythmus." },
  { id: "window_wind", name: "Wind am Fenster", description: "Sanfte, unregelmäßige Böen vor der geschlossenen Fensterscheibe." },
];

const WELCOME_TEXT = `= Willkommen in Schreibmaschine RS

Hier steht nichts zwischen dir und deinem Text: ein ruhiges Blatt Papier, gedämpftes Licht und reines *Prosa-Typst* im UTF-8-Klartext.

== So startest du

- Drücke _Strg+K_ (oder _Strg+Umschalt+P_) für die Befehlspalette (Kern- und Plugin-Befehle).
- Drücke _F1_ für Hilfe, Tastenkürzel, Prosa-Typst-Spickzettel und Handbuch.
- Mit _Strg+P_ schaltest du den *Hybrid-Ghostwriter* ein/aus (Übernahme mit _Tab_).
- Mit _F8_ schaltest du den *Fokus-Modus*, mit _F9_ den *Schreibmaschinen-Modus* und mit _Strg+Alt+A_ alle Atmosphäre-Effekte stumm.
- Ziehe ein Bild oder eine CSV-Datei direkt aufs Papier (oder nutze _Strg+Alt+B_).
- Fahre an den *rechten Rand* (_Export_, _Plugins_, _Ton & Ruhe_), um Presets, Themes, Sound-Profile und Erweiterungen zu steuern.
`;

const state = {
  filePath: null,
  fileDir: null,
  fileName: "Unbenannt.typ",
  dirty: false,
  project: null,
  presets: [],
  selectedPresetId: null,
  themes: [],
  activeThemeId: "papier-hell",
  assetBaseUrl: "",
  themeBaseUrl: "",
  soundProfiles: [],
  ambiencePresets: [],
  atmosphere: { ...DEFAULT_ATMOSPHERE },
  editorSettings: {
    autosave_enabled: false,
    autosave_delay_sec: 15,
    open_pdf_after_export: true,
    show_invisible_chars: false,
    nbsp_mode: "tilde",
    soft_hyphen_mode: "typst",
    page_guide_mode: "standard",
    normseite_chars: 1800,
    recent_items: [],
  },
  ghostwriter: {
    enabled: false,
    min_chars: 4,
    debounce_ms: 150,
  },
  ui: {
    custom_titlebar: true,
    lock_key_style: "auto",
    caps_in_focus_mode: true,
    paragraph_spotlight: false,
    daily_word_goal: 0,
    reduced_effects: false,
  },
  themeSchedule: {
    auto_mode: "off",
    day_theme: "papier-hell",
    night_theme: "nacht",
    day_start_hour: 7,
    night_start_hour: 20,
  },
  lastWordCount: 0,
};

let toastTimer = null;
let docChangedTimer = null;
let saveAtmoTimer = null;
let saveUiTimer = null;
let autoSaveTimer = null;
let statsOutlineTimer = null;
let editorView = null;
let blockWidgetRegistry = null;
let drawers = null;
let pluginHost = null;
let palette = null;
let csvModal = null;
let ruler = null;
let deskDecor = null;
let mechanics = null;
let promptModal = null;
let findBar = null;
let footnoteApparatus = null;
let notesDrawer = null;
let taxoDrawer = null;
let taxoEditorModal = null;
let sourcesDrawer = null;
let sourcesEditorModal = null;
let bibAssistantModal = null;
let diagramModal = null;
let tableModal = null;
let workshopsDrawer = null;
let vectorizeModal = null;
let setzkastenPackagesCache = [];
let blindtextStore = null;
let previewOverlay = null;
let preflightPane = null;
let importAssistantModal = null;
let diffModal = null;
let letterPane = null;
let letterProfileModal = null;
let recipeEditorModal = null;
let recipeInsertModal = null;
let dictationDrawer = null;
let textCoreDrawer = null;
let externalToolsStatus = { ghostscript: { found: false }, pandoc: { found: false } };
let titlebar = null;
let lockKeys = null;
let autoTheme = null;
let resourcesModal = null;
let snapshotsModal = null;
let projectSearchModal = null;
let lektoratDrawer = null;
let themeStudioModal = null;
let helpModal = null;
let aboutModal = null;
let pageGuides = null;
let pendingPasteTable = null;
let allowWindowClose = false;

function getActiveProjectDir() {
  if (state.project?.root_dir) return state.project.root_dir;
  if (state.fileDir) return state.fileDir;
  if (state.filePath) {
    const idx = Math.max(state.filePath.lastIndexOf("\\"), state.filePath.lastIndexOf("/"));
    if (idx > 0) return state.filePath.slice(0, idx);
  }
  return null;
}

function getActiveThemeMeta() {
  return state.themes.find((t) => t.id === state.activeThemeId) || null;
}

function showToast(message, isError = false) {
  const el = document.getElementById("toast");
  el.textContent = message;
  el.classList.toggle("is-error", isError);
  el.hidden = false;
  if (toastTimer) clearTimeout(toastTimer);
  toastTimer = setTimeout(
    () => {
      el.hidden = true;
    },
    isError ? 6000 : 3500,
  );
}

function updateDocIndicator() {
  document.getElementById("doc-name").textContent = state.fileName;
  document.getElementById("doc-dirty").hidden = !state.dirty;
  titlebar?.setTitle({
    projectTitle: state.project?.meta?.title || "",
    fileName: state.fileName,
    dirty: state.dirty,
  });
}

function resolveEffectiveRulerStyle() {
  const chosen = state.atmosphere.ruler_style;
  if (chosen && chosen !== "auto") return chosen;
  const themeStyle = getActiveThemeMeta()?.atmosphere?.ruler_style;
  if (themeStyle === "steel" || themeStyle === "minimal" || themeStyle === "brass") {
    return themeStyle;
  }
  return state.activeThemeId === "nacht" ? "steel" : "brass";
}

function resolveEffectiveAmbiencePresetId() {
  const chosen = state.atmosphere.ambience_preset;
  if (chosen && chosen !== "auto") return chosen;
  return getActiveThemeMeta()?.atmosphere?.ambience_preset || "soft_room";
}

function getAmbiencePresetList() {
  return state.ambiencePresets.length > 0 ? state.ambiencePresets : FALLBACK_AMBIENCE_PRESETS;
}

function updateAmbienceDescription() {
  const descEl = document.getElementById("atmo-ambience-description");
  if (!descEl) return;
  const list = getAmbiencePresetList();
  const chosen = state.atmosphere.ambience_preset || "auto";
  if (chosen === "auto") {
    const effectiveId = resolveEffectiveAmbiencePresetId();
    const meta = list.find((p) => p.id === effectiveId);
    descEl.textContent = meta ? `Vom Theme: ${meta.name}` : "Vom Theme gewählt.";
  } else {
    const meta = list.find((p) => p.id === chosen);
    descEl.textContent = meta?.description || "";
  }
}

function renderAmbiencePresetSelect() {
  const select = document.getElementById("atmo-ambience-preset");
  if (!select) return;
  select.innerHTML = "";
  const autoOpt = document.createElement("option");
  autoOpt.value = "auto";
  autoOpt.textContent = "Vom Theme";
  select.append(autoOpt);

  for (const preset of getAmbiencePresetList()) {
    const opt = document.createElement("option");
    opt.value = preset.id;
    opt.textContent = preset.name;
    select.append(opt);
  }
  select.value = state.atmosphere.ambience_preset || "auto";
  updateAmbienceDescription();
}

function resolveUiClickStyle() {
  const fromTheme = getActiveThemeMeta()?.atmosphere?.ui_click_style;
  return fromTheme === "scifi" ? "scifi" : "mechanical";
}

function playUiClick() {
  if (!isTauriRuntime()) return;
  if (!state.atmosphere.master_enabled || !state.atmosphere.ui_clicks_enabled) return;
  audioTriggerUiClick(resolveUiClickStyle()).catch(() => {});
}

function syncThemeAssetsToEngines() {
  const meta = getActiveThemeMeta();
  const themeId = state.activeThemeId;
  const themeBaseUrl = state.themeBaseUrl;
  deskDecor?.setThemeDesk({
    themeId,
    themeBaseUrl,
    deskConfig: meta?.desk || null,
  });
  ruler?.setThemeRuler({
    themeId,
    themeBaseUrl,
    rulerConfig: meta?.ruler || null,
  });
  mechanics?.setThemeMechanics({
    themeId,
    themeBaseUrl,
    mechanicsConfig: meta?.mechanics || null,
  });
}

function syncAtmosphereToUiAndEngines() {
  const a = state.atmosphere;
  const active = Boolean(a.master_enabled);

  document.body.classList.toggle("is-focus-mode", Boolean(a.focus_mode));
  dictationDrawer?.onFocusModeChange();
  document.body.classList.toggle("is-typewriter-mode", Boolean(a.typewriter_mode));
  const dimMode = a.focus_mode
    ? "focus"
    : state.ui.paragraph_spotlight
      ? "spotlight"
      : "off";
  setEditorFocusDimming(editorView, dimMode);
  titlebar?.setFocusMode(Boolean(a.focus_mode));
  titlebar?.setButtonStates({
    focusMode: Boolean(a.focus_mode),
    atmosphereEnabled: Boolean(a.master_enabled),
    ghostwriterEnabled: Boolean(state.ghostwriter.enabled),
  });
  lektoratDrawer?.setFocusMode(Boolean(a.focus_mode));
  lockKeys?.setConfig({
    style: state.ui.lock_key_style,
    focusMode: Boolean(a.focus_mode),
    capsInFocusMode: Boolean(state.ui.caps_in_focus_mode),
  });

  deskDecor?.setEnabled(active && a.desk_decor_enabled !== false);
  deskDecor?.setFocusMode(Boolean(a.focus_mode));
  deskDecor?.setReducedEffects(Boolean(state.ui.reduced_effects));

  ruler?.setVisible(Boolean(a.ruler_visible));
  ruler?.setStyle(resolveEffectiveRulerStyle());
  ruler?.setBellConfig({
    enabled: active && Boolean(a.bell_enabled),
    column: a.bell_column,
  });

  mechanics?.setConfig({
    enabled: active && Boolean(a.mechanics_enabled),
    recoilEnabled: active && Boolean(a.recoil_enabled),
    reducedEffects: Boolean(state.ui.reduced_effects),
  });

  // Formularfelder im Atmosphäre-Drawer synchronisieren
  document.getElementById("atmo-master").checked = Boolean(a.master_enabled);
  document.getElementById("atmo-sound-enabled").checked = Boolean(a.sound_enabled);
  document.getElementById("atmo-volume").value = String(a.volume);
  document.getElementById("atmo-volume-label").textContent = `${Math.round(a.volume * 100)} %`;
  document.getElementById("atmo-ambience-enabled").checked = Boolean(a.ambience_enabled);
  document.getElementById("atmo-ambience-volume").value = String(a.ambience_volume);
  const ambVolLabel = document.getElementById("atmo-ambience-volume-label");
  if (ambVolLabel) {
    ambVolLabel.textContent = `${Math.round(a.ambience_volume * 100)} %`;
  }
  const ambSelect = document.getElementById("atmo-ambience-preset");
  if (ambSelect && ambSelect.options.length > 0) {
    ambSelect.value = a.ambience_preset || "auto";
  }
  updateAmbienceDescription();
  document.getElementById("atmo-ruler-visible").checked = Boolean(a.ruler_visible);
  document.getElementById("atmo-ruler-style").value = a.ruler_style || "auto";
  document.getElementById("atmo-bell-enabled").checked = Boolean(a.bell_enabled);
  document.getElementById("atmo-bell-col").value = String(a.bell_column || 72);
  document.getElementById("atmo-mechanics").checked = Boolean(a.mechanics_enabled);
  document.getElementById("atmo-recoil").checked = Boolean(a.recoil_enabled);
  const decorEl = document.getElementById("atmo-desk-decor");
  if (decorEl) decorEl.checked = a.desk_decor_enabled !== false;
  const clicksEl = document.getElementById("atmo-ui-clicks");
  if (clicksEl) clicksEl.checked = Boolean(a.ui_clicks_enabled);
  document.getElementById("atmo-focus-mode").checked = Boolean(a.focus_mode);
  document.getElementById("atmo-typewriter-mode").checked = Boolean(a.typewriter_mode);

  const profSelect = document.getElementById("atmo-profile");
  if (profSelect.options.length > 0 && a.sound_profile) {
    profSelect.value = a.sound_profile;
  }
}

function persistAtmosphere(debounced = false) {
  syncAtmosphereToUiAndEngines();
  if (!isTauriRuntime()) return;

  const commit = () => {
    saveAtmosphereSettings({ ...state.atmosphere }).catch((err) => {
      showToast(`Atmosphäre-Einstellungen nicht gespeichert: ${err}`, true);
    });
  };

  if (saveAtmoTimer) clearTimeout(saveAtmoTimer);
  if (debounced) {
    saveAtmoTimer = setTimeout(commit, 180);
  } else {
    commit();
  }
}

function syncGhostwriter() {
  const chk = document.getElementById("chk-ghostwriter-enabled");
  if (chk) chk.checked = Boolean(state.ghostwriter.enabled);
  titlebar?.setButtonStates({ ghostwriterEnabled: Boolean(state.ghostwriter.enabled) });
  if (!editorView) return;
  setGhostwriterConfig(editorView, {
    isEnabled: () => Boolean(state.ghostwriter.enabled) && !state.atmosphere.focus_mode,
    getMinChars: () => state.ghostwriter.min_chars || 4,
    getDebounceMs: () => state.ghostwriter.debounce_ms || 150,
    suggestFn: async (prefix, text, minChars) => {
      if (!isTauriRuntime()) return null;
      return ghostwriterSuggest(prefix, text, getActiveProjectDir(), minChars);
    },
  });
}

function toggleGhostwriter() {
  state.ghostwriter.enabled = !state.ghostwriter.enabled;
  syncGhostwriter();
  if (isTauriRuntime()) {
    saveGhostwriterSettings({ ...state.ghostwriter }).catch(() => {});
  }
  showToast(
    state.ghostwriter.enabled
      ? "Hybrid-Ghostwriter aktiv (Übernahme per Tab)."
      : "Hybrid-Ghostwriter ausgeschaltet.",
  );
}

function resolveRecipeRefPath(rawPath) {
  const clean = String(rawPath || "").trim().replace(/\\/g, "/");
  if (!clean) return "";
  const baseDir = (state.project?.root_dir || state.fileDir || "").replace(/\\/g, "/").replace(/\/+$/, "");
  if (baseDir && clean.toLowerCase().startsWith(`${baseDir.toLowerCase()}/`)) {
    return clean.slice(baseDir.length + 1);
  }
  return clean;
}

async function handleInsertCookIntoDoc() {
  if (recipeInsertModal) {
    await recipeInsertModal.open({});
    return;
  }
  if (!isTauriRuntime()) {
    showToast("Rezepte einfügen erfordert die Desktop-App.", true);
    return;
  }
  const selected = await pickStandaloneCookFile();
  if (!selected) return;
  const refPath = resolveRecipeRefPath(selected);
  const snippet = serializeRezept({ path: refPath, portionen: 4 });
  insertBlockSnippet(snippet);
  showToast(`Rezept eingefügt: ${refPath}`);
}

async function handleNewCookRecipe() {
  if (state.project?.root_dir) {
    await handleCreateRecipe();
    return;
  }
  if (!isTauriRuntime()) {
    showToast("Neue .cook-Rezepte erfordern die Desktop-App.", true);
    return;
  }
  const dest = await pickSaveStandaloneCookFile("neues_rezept.cook");
  if (!dest) return;
  const title = dest.split(/[\\/]/).pop().replace(/\.cook$/i, "").replace(/[_-]+/g, " ") || "Neues Rezept";
  const template = `---\ntitle: ${title}\nservings: 4\nprep time: 15 min\ncook time: 20 min\n---\n\n@Zutat{200%g} vorbereiten und im #Topf{} ~{15%min} garen.\n`;
  try {
    await saveStandaloneRecipe(dest, template);
    recipeEditorModal?.openStandalone(dest);
    showToast(`Rezept angelegt: ${dest}`);
  } catch (err) {
    showToast(`Rezept konnte nicht angelegt werden: ${err}`, true);
  }
}

async function handleOpenStandaloneCook(absPath = null) {
  if (!isTauriRuntime()) {
    showToast("Einzelrezepte (.cook) erfordern die Desktop-App.", true);
    return;
  }
  const target = absPath || (await pickStandaloneCookFile());
  if (!target) return;
  recipeEditorModal?.openStandalone(target);
}

async function handleExternalOpenPath(rawPath) {
  if (!rawPath) return;
  const lower = String(rawPath).toLowerCase();
  if (lower.endsWith(".cook")) {
    await handleOpenStandaloneCook(rawPath);
  } else if (lower.endsWith(".smproj") || lower.endsWith("projekt.toml")) {
    await handleOpenProjectByPath(rawPath);
  } else if (lower.endsWith(".typ")) {
    await handleOpenSpecificFile(rawPath, { checkDirty: true, clearProject: true });
  }
}

function toggleFocusMode() {
  state.atmosphere.focus_mode = !state.atmosphere.focus_mode;
  persistAtmosphere(false);
  syncGhostwriter();
  showToast(state.atmosphere.focus_mode ? "Fokus-Modus aktiv (F8)" : "Fokus-Modus beendet");
}

function toggleTypewriterMode() {
  state.atmosphere.typewriter_mode = !state.atmosphere.typewriter_mode;
  persistAtmosphere(false);
  if (state.atmosphere.typewriter_mode) {
    centerActiveLineInDesk(editorView?.state.selection.main.head ?? 0);
  }
  showToast(
    state.atmosphere.typewriter_mode
      ? "Schreibmaschinen-Modus aktiv (F9)"
      : "Schreibmaschinen-Modus beendet",
  );
}

function toggleMasterAtmosphere() {
  state.atmosphere.master_enabled = !state.atmosphere.master_enabled;
  persistAtmosphere(false);
  showToast(
    state.atmosphere.master_enabled
      ? "Atmosphäre-Effekte aktiviert"
      : "Atmosphäre-Effekte stummgeschaltet (Ruhe-Modus)",
  );
}

function centerActiveLineInDesk(head) {
  if (!state.atmosphere.typewriter_mode || !editorView) return;
  const desk = document.getElementById("desk");
  if (!desk) return;
  try {
    const coords = editorView.coordsAtPos(head);
    if (!coords) return;
    const deskRect = desk.getBoundingClientRect();
    const targetY = deskRect.top + deskRect.height * 0.44;
    const delta = coords.top - targetY;
    if (Math.abs(delta) > 6) {
      desk.scrollTop += delta;
    }
  } catch {
    // ignore measurement errors outside viewport
  }
}

function renderSoundProfileSelect() {
  const select = document.getElementById("atmo-profile");
  select.innerHTML = "";
  const list =
    state.soundProfiles.length > 0
      ? state.soundProfiles
      : [{ id: "mechanisch_klassisch", name: "Mechanisch Klassisch", source: "builtin" }];
  for (const p of list) {
    const opt = document.createElement("option");
    opt.value = p.id;
    opt.textContent = p.source === "user" ? `${p.name} (Benutzer)` : p.name;
    select.append(opt);
  }
  if (state.atmosphere.sound_profile) {
    select.value = state.atmosphere.sound_profile;
  }
}

async function loadInitialAtmosphere() {
  if (!isTauriRuntime()) {
    state.soundProfiles = [
      { id: "mechanisch_klassisch", name: "Mechanisch Klassisch", source: "builtin" },
    ];
    state.ambiencePresets = [...FALLBACK_AMBIENCE_PRESETS];
    renderSoundProfileSelect();
    renderAmbiencePresetSelect();
    syncAtmosphereToUiAndEngines();
    return;
  }

  try {
    const [profiles, ambiencePresets, loaded] = await Promise.all([
      audioListProfiles(),
      audioListAmbiencePresets(),
      getAtmosphereSettings(),
    ]);
    state.soundProfiles = profiles || [];
    state.ambiencePresets = ambiencePresets || [];
    state.atmosphere = { ...DEFAULT_ATMOSPHERE, ...(loaded || {}) };
    renderSoundProfileSelect();
    renderAmbiencePresetSelect();
    syncAtmosphereToUiAndEngines();
  } catch (err) {
    showToast(`Atmosphäre-Status konnte nicht geladen werden: ${err}`, true);
  }
}

function renderThemeSelect() {
  const gallery = document.getElementById("theme-gallery");
  const desc = document.getElementById("theme-description");
  renderThemeGallery(gallery, {
    themes: state.themes,
    activeThemeId: state.activeThemeId,
    onSelect: (themeId) => {
      if (state.themeSchedule.auto_mode !== "off") {
        state.themeSchedule.auto_mode = "off";
        syncThemeScheduleToUi();
        persistThemeSchedule();
      }
      applyThemeById(themeId, true);
    },
  });

  const daySel = document.getElementById("theme-day-select");
  const nightSel = document.getElementById("theme-night-select");
  for (const sel of [daySel, nightSel]) {
    if (!sel) continue;
    sel.innerHTML = "";
    for (const theme of state.themes) {
      const opt = document.createElement("option");
      opt.value = theme.id;
      opt.textContent = theme.name;
      sel.appendChild(opt);
    }
  }
  if (daySel && state.themeSchedule.day_theme) daySel.value = state.themeSchedule.day_theme;
  if (nightSel && state.themeSchedule.night_theme) nightSel.value = state.themeSchedule.night_theme;

  const active = getActiveThemeMeta();
  if (desc) desc.textContent = active?.description || "";
}

function syncUiSettingsToUi() {
  const u = state.ui;
  const sysReduced = window.matchMedia?.("(prefers-reduced-motion: reduce)")?.matches;
  document.body.classList.toggle("reduced-effects", Boolean(u.reduced_effects));
  deskDecor?.setReducedEffects(Boolean(u.reduced_effects));
  mechanics?.setConfig({ reducedEffects: Boolean(u.reduced_effects) });
  titlebar?.setVisible(Boolean(u.custom_titlebar));
  titlebar?.updateDailyGoal(state.lastWordCount, u.daily_word_goal);
  lockKeys?.setConfig({
    style: u.lock_key_style || "auto",
    focusMode: Boolean(state.atmosphere.focus_mode),
    capsInFocusMode: Boolean(u.caps_in_focus_mode),
  });
  const dimMode = state.atmosphere.focus_mode
    ? "focus"
    : u.paragraph_spotlight
      ? "spotlight"
      : "off";
  setEditorFocusDimming(editorView, dimMode);

  const tbEl = document.getElementById("ui-custom-titlebar");
  if (tbEl) tbEl.checked = Boolean(u.custom_titlebar);
  const lkEl = document.getElementById("ui-lock-key-style");
  if (lkEl) lkEl.value = u.lock_key_style || "auto";
  const cfEl = document.getElementById("ui-caps-focus");
  if (cfEl) cfEl.checked = Boolean(u.caps_in_focus_mode);
  const spEl = document.getElementById("ui-paragraph-spotlight");
  if (spEl) spEl.checked = Boolean(u.paragraph_spotlight);
  const dgEl = document.getElementById("ui-daily-goal");
  if (dgEl) dgEl.value = String(Number(u.daily_word_goal) || 0);
  const reEl = document.getElementById("ui-reduced-effects");
  if (reEl) {
    reEl.checked = Boolean(u.reduced_effects);
    if (sysReduced && !u.reduced_effects) {
      reEl.title = "System bevorzugt reduzierte Bewegung";
    }
  }
}

function persistUiSettings(debounced = false) {
  syncUiSettingsToUi();
  if (!isTauriRuntime()) return;
  const commit = () => {
    saveUiSettings({ ...state.ui }).catch((err) => {
      showToast(`Oberflächen-Einstellungen nicht gespeichert: ${err}`, true);
    });
  };
  if (saveUiTimer) clearTimeout(saveUiTimer);
  if (debounced) saveUiTimer = setTimeout(commit, 220);
  else commit();
}

function syncThemeScheduleToUi() {
  const ts = state.themeSchedule;
  const modeEl = document.getElementById("theme-auto-mode");
  if (modeEl) modeEl.value = ts.auto_mode || "off";
  const schedBox = document.getElementById("theme-auto-schedule");
  if (schedBox) schedBox.hidden = ts.auto_mode === "off";
  const hoursRow = document.getElementById("theme-hours-row");
  if (hoursRow) hoursRow.hidden = ts.auto_mode !== "schedule";
  const daySel = document.getElementById("theme-day-select");
  if (daySel && ts.day_theme) daySel.value = ts.day_theme;
  const nightSel = document.getElementById("theme-night-select");
  if (nightSel && ts.night_theme) nightSel.value = ts.night_theme;
  const dayHour = document.getElementById("theme-day-hour");
  if (dayHour) dayHour.value = String(ts.day_start_hour ?? 7);
  const nightHour = document.getElementById("theme-night-hour");
  if (nightHour) nightHour.value = String(ts.night_start_hour ?? 20);
}

function persistThemeSchedule() {
  syncThemeScheduleToUi();
  autoTheme?.configure({ ...state.themeSchedule });
  if (!isTauriRuntime()) return;
  saveThemeScheduleSettings({ ...state.themeSchedule }).catch((err) => {
    showToast(`Theme-Zeitplan nicht gespeichert: ${err}`, true);
  });
}

async function loadInitialUiAndThemeSchedule() {
  if (!isTauriRuntime()) {
    syncUiSettingsToUi();
    syncThemeScheduleToUi();
    return;
  }
  try {
    const [ui, ts] = await Promise.all([
      getUiSettings(),
      getThemeScheduleSettings(),
    ]);
    state.ui = { ...state.ui, ...(ui || {}) };
    state.themeSchedule = { ...state.themeSchedule, ...(ts || {}) };
    syncUiSettingsToUi();
    syncThemeScheduleToUi();
    autoTheme?.configure({ ...state.themeSchedule });
  } catch (err) {
    showToast(`UI-Einstellungen konnten nicht geladen werden: ${err}`, true);
  }
}

async function applyThemeById(themeId, persist = true) {
  if (!isTauriRuntime()) {
    state.activeThemeId = themeId;
    document.documentElement.setAttribute("data-theme", themeId);
    renderThemeSelect();
    syncAtmosphereToUiAndEngines();
    syncThemeAssetsToEngines();
    lockKeys?.refreshThemeStyle();
    return;
  }

  try {
    const css = await loadThemeCss(themeId, persist);
    let styleEl = document.getElementById("sm-active-theme");
    if (!styleEl) {
      styleEl = document.createElement("style");
      styleEl.id = "sm-active-theme";
    }
    styleEl.textContent = css;
    document.head.appendChild(styleEl);
    document.documentElement.setAttribute("data-theme", themeId);
    state.activeThemeId = themeId;
    renderThemeSelect();
    ruler?.setStyle(resolveEffectiveRulerStyle());
    updateAmbienceDescription();
    lockKeys?.refreshThemeStyle();
    syncThemeAssetsToEngines();
    refreshMathWidgets(editorView);
    workshopsDrawer?.refreshFormulaPreview();
  } catch (err) {
    showToast(`Theme '${themeId}' konnte nicht geladen werden: ${err}`, true);
  }
}

async function loadInitialThemes() {
  if (!isTauriRuntime()) {
    state.themes = [
      {
        id: "papier-hell",
        name: "Papier Hell",
        description: "Warmes Naturpapier (Browser-Vorschau).",
        mode: "light",
        tags: ["Hell", "Papier"],
        preview: { desk_color: "#2f2b27", paper_color: "#fbf8f1", accent_color: "#8a5a2b", text_color: "#23201c" },
      },
      {
        id: "nacht",
        name: "Nacht",
        description: "Ruhiges Schiefergrau (Browser-Vorschau).",
        mode: "dark",
        tags: ["Dunkel", "Schiefer"],
        preview: { desk_color: "#111317", paper_color: "#1c1f26", accent_color: "#c99b5c", text_color: "#ddd8ce" },
      },
      {
        id: "steampunk",
        name: "Steampunk",
        description: "Antik-Messing & Uhrwerk (Browser-Vorschau).",
        mode: "dark",
        tags: ["Dunkel", "Messing", "Uhrwerk"],
        preview: { desk_color: "#1f1812", paper_color: "#f6efe2", accent_color: "#c59b38", text_color: "#2b1d04" },
        mechanics: { mode: "typebar" },
        ruler: { style: "brass", button_engraved: true },
      },
      {
        id: "scifi",
        name: "Sci-Fi 2300",
        description: "Halbtransparentes Datenpad & Laser (Browser-Vorschau).",
        mode: "dark",
        tags: ["Dunkel", "Sci-Fi", "Laser"],
        preview: { desk_color: "#050b14", paper_color: "#0b1a2d", accent_color: "#00e5ff", text_color: "#e0f7fa" },
        mechanics: { mode: "laser", color: "#00f0ff", core_color: "#ffffff", glow: 14, afterglow_ms: 220 },
        ruler: { style: "steel", button_engraved: false },
      },
    ];
    state.activeThemeId = "papier-hell";
    renderThemeSelect();
    syncThemeAssetsToEngines();
    return;
  }

  try {
    const data = await listThemes();
    state.themes = data.themes || [];
    state.activeThemeId = data.active_theme || "papier-hell";
    renderThemeSelect();
    await applyThemeById(state.activeThemeId, false);
  } catch (err) {
    showToast(`Themes konnten nicht geladen werden: ${err}`, true);
  }
}

function updateOutlineAndStats() {
  if (!editorView) return;
  const docText = editorView.state.doc.toString();
  renderOutline(
    document.getElementById("outline-list"),
    extractHeadings(docText),
    (pos) => {
      jumpToEditorPos(editorView, pos, pos, { focus: true });
      drawers?.closeUnpinned();
    },
  );
  const stats = computeTextStats(docText);
  state.lastWordCount = stats.words;
  const statsBar = document.getElementById("stats-bar");
  renderStatsBar(statsBar, stats);
  const pageMetric = pageGuides?.getPageMetrics(docText, editorView.state.selection.main.head);
  if (statsBar && pageMetric?.label) {
    const sep = document.createElement("span");
    sep.className = "stats-sep";
    sep.textContent = " · ";
    const pg = document.createElement("span");
    pg.className = "stats-page";
    pg.textContent = pageMetric.label;
    statsBar.prepend(pg, sep);
  }
  titlebar?.updateDailyGoal(stats.words, state.ui.daily_word_goal);
}

function scheduleOutlineAndStats() {
  if (statsOutlineTimer) clearTimeout(statsOutlineTimer);
  statsOutlineTimer = setTimeout(updateOutlineAndStats, 180);
}

function scheduleAutoSave() {
  if (autoSaveTimer) clearTimeout(autoSaveTimer);
  if (!state.editorSettings.autosave_enabled || !state.dirty || !state.filePath || !isTauriRuntime()) {
    return;
  }
  const delayMs = Math.max(5, Number(state.editorSettings.autosave_delay_sec) || 15) * 1000;
  autoSaveTimer = setTimeout(() => {
    if (state.dirty && state.filePath) {
      handleSaveFile({ silent: true });
    }
  }, delayMs);
}

function getTypographyChars() {
  return {
    nbsp: state.editorSettings.nbsp_mode === "unicode" ? "\u00A0" : "~",
    narrowNbsp: "\u202F",
    softHyphen: state.editorSettings.soft_hyphen_mode === "unicode" ? "\u00AD" : "-?",
  };
}

function insertBlankLineFromCommand(amount) {
  if (!editorView) return;
  const main = editorView.state.selection.main;
  const line = editorView.state.doc.lineAt(main.from);
  const snippet = line.text.trim() === "" ? `#v(${amount})\n` : `\n\n#v(${amount})\n\n`;
  insertAtCursor(editorView, snippet);
}

function toggleInvisibleChars() {
  state.editorSettings.show_invisible_chars = !state.editorSettings.show_invisible_chars;
  setShowInvisibleChars(editorView, state.editorSettings.show_invisible_chars);
  persistEditorSettings();
  showToast(
    state.editorSettings.show_invisible_chars
      ? "Unsichtbare Typografie-Zeichen eingeblendet"
      : "Unsichtbare Typografie-Zeichen ausgeblendet",
  );
}

function syncEditorSettingsToUi() {
  const autoSaveEl = document.getElementById("opt-autosave");
  if (autoSaveEl) {
    autoSaveEl.checked = Boolean(state.editorSettings.autosave_enabled);
  }
  const openAfterEl = document.getElementById("opt-open-after-export");
  if (openAfterEl) {
    openAfterEl.checked = state.editorSettings.open_pdf_after_export !== false;
  }
  const pgModeEl = document.getElementById("page-guide-mode-select");
  if (pgModeEl) {
    pgModeEl.value = state.editorSettings.page_guide_mode || "standard";
  }
  pageGuides?.setMode(
    state.editorSettings.page_guide_mode || "standard",
    state.editorSettings.normseite_chars || 1800,
  );
  setShowInvisibleChars(editorView, Boolean(state.editorSettings.show_invisible_chars));
  renderRecentList();
}

function persistEditorSettings() {
  if (!isTauriRuntime()) return;
  saveEditorSettings({ ...state.editorSettings }).catch((err) => {
    showToast(`Einstellungen nicht gespeichert: ${err}`, true);
  });
}

function renderRecentList() {
  const listEl = document.getElementById("recent-list");
  if (!listEl) return;
  listEl.innerHTML = "";
  const items = state.editorSettings.recent_items || [];
  if (items.length === 0) {
    const empty = document.createElement("li");
    empty.className = "field-hint";
    empty.textContent = "Noch keine Einträge.";
    listEl.append(empty);
    return;
  }
  for (const item of items) {
    const li = document.createElement("li");
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "recent-item";
    btn.title = item.path;
    const prefix = item.kind === "project" ? "Projekt: " : "";
    btn.textContent = `${prefix}${item.label}`;
    btn.addEventListener("click", () => {
      if (item.kind === "project") {
        handleOpenProjectByPath(item.path);
      } else {
        handleOpenSpecificFile(item.path, { checkDirty: true, clearProject: true });
      }
    });
    li.append(btn);
    listEl.append(li);
  }
}

async function trackRecent(kind, path, label) {
  if (!isTauriRuntime() || !path) return;
  try {
    const updated = await recordRecentItem(kind, path, label);
    state.editorSettings.recent_items = updated || [];
    renderRecentList();
  } catch {
    // non-fatal
  }
}

async function loadInitialEditorSettings() {
  if (!isTauriRuntime()) {
    syncEditorSettingsToUi();
    return;
  }
  try {
    const loaded = await getEditorSettings();
    state.editorSettings = {
      autosave_enabled: Boolean(loaded?.autosave_enabled),
      autosave_delay_sec: Number(loaded?.autosave_delay_sec) || 15,
      open_pdf_after_export: loaded?.open_pdf_after_export !== false,
      show_invisible_chars: Boolean(loaded?.show_invisible_chars),
      nbsp_mode: loaded?.nbsp_mode === "unicode" ? "unicode" : "tilde",
      soft_hyphen_mode: loaded?.soft_hyphen_mode === "unicode" ? "unicode" : "typst",
      page_guide_mode: ["standard", "normseite", "brief"].includes(loaded?.page_guide_mode)
        ? loaded.page_guide_mode
        : "standard",
      normseite_chars: Number(loaded?.normseite_chars) || 1800,
      recent_items: Array.isArray(loaded?.recent_items) ? loaded.recent_items : [],
    };
    syncEditorSettingsToUi();
  } catch (err) {
    showToast(`Editor-Einstellungen nicht geladen: ${err}`, true);
  }
}

async function confirmDiscardOrSave() {
  if (!state.dirty || !isTauriRuntime()) return true;
  const choice = await promptModal.confirmUnsavedChanges(state.fileName);
  if (choice === "cancel") return false;
  if (choice === "save") {
    const saved = await handleSaveFile();
    return Boolean(saved);
  }
  return true;
}

function renderChapterList() {
  const metaBox = document.getElementById("project-meta");
  const titleEl = document.getElementById("project-title");
  const authorEl = document.getElementById("project-author");
  const listEl = document.getElementById("chapter-list");
  const scopeSection = document.getElementById("export-scope-section");
  const addChapterBtn = document.getElementById("btn-add-chapter");
  const addBlockSel = document.getElementById("sel-add-book-block");
  const listLabel = document.getElementById("chapter-list-label");

  listEl.innerHTML = "";

  if (state.project) {
    metaBox.hidden = false;
    scopeSection.hidden = false;
    if (addChapterBtn) addChapterBtn.hidden = false;
    if (addBlockSel) addBlockSel.hidden = false;
    if (listLabel) listLabel.textContent = "Buch-Bauplan";
    titleEl.textContent = state.project.meta.title || "Projekt";
    authorEl.textContent = state.project.meta.author || "";

    const bookBlocks =
      Array.isArray(state.project.book) && state.project.book.length > 0
        ? state.project.book
        : state.project.chapters.map((ch) => ({
            type: "chapter",
            include_in_export: true,
            break: "none",
            numbering: "inherit",
            reset_page: false,
            title: ch.title,
            file: ch.file,
            abs_path: ch.path,
          }));

    renderBookBlueprintList(listEl, {
      book: bookBlocks,
      activeFilePath: state.filePath,
      onOpenFile: (absPath) => handleOpenSpecificFile(absPath, { checkDirty: true }),
      onToggleInclude: (idx, checked) => handleToggleBookBlockInclude(idx, checked),
      onEditBlock: (idx) => handleEditBookBlock(idx),
      onMoveBlock: (fromIdx, toIdx) => handleMoveBookBlock(fromIdx, toIdx),
      onRemoveBlock: (idx, label) => handleRemoveBookBlock(idx, label),
    });
  } else {
    metaBox.hidden = true;
    scopeSection.hidden = true;
    if (addChapterBtn) addChapterBtn.hidden = true;
    if (addBlockSel) addBlockSel.hidden = true;
    if (listLabel) listLabel.textContent = "Kapitel & Datei";

    const li = document.createElement("li");
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "chapter-item is-active";
    const main = document.createElement("span");
    main.textContent = state.fileName;
    const sub = document.createElement("span");
    sub.className = "chapter-item-sub";
    sub.textContent = state.filePath || "Noch nicht gespeichert";
    btn.append(main, sub);
    li.append(btn);
    listEl.append(li);
  }
}

function renderPluginList() {
  const listEl = document.getElementById("plugin-list");
  listEl.innerHTML = "";
  const plugins = pluginHost.getPluginStates();

  if (plugins.length === 0) {
    const empty = document.createElement("li");
    empty.className = "field-hint";
    empty.textContent = "Keine Plugins gefunden.";
    listEl.appendChild(empty);
    return;
  }

  for (const p of plugins) {
    const li = document.createElement("li");
    li.className = "plugin-card";

    const head = document.createElement("div");
    head.className = "plugin-card-head";

    const title = document.createElement("span");
    title.className = "plugin-card-title";
    title.textContent = p.name;

    const toggleLabel = document.createElement("label");
    toggleLabel.className = "plugin-toggle";
    const checkbox = document.createElement("input");
    checkbox.type = "checkbox";
    checkbox.checked = Boolean(p.enabled);
    checkbox.addEventListener("change", async () => {
      try {
        await setPluginEnabled(p.id, checkbox.checked);
        await reloadPlugins();
        showToast(`${p.name} ${checkbox.checked ? "aktiviert" : "deaktiviert"}.`);
      } catch (err) {
        checkbox.checked = !checkbox.checked;
        showToast(`Plugin-Status konnte nicht gespeichert werden: ${err}`, true);
      }
    });
    const toggleTxt = document.createElement("span");
    toggleTxt.textContent = p.enabled ? "Aktiv" : "Aus";
    toggleLabel.append(checkbox, toggleTxt);
    head.append(title, toggleLabel);

    const badges = document.createElement("div");
    badges.className = "plugin-card-badges";
    badges.textContent = `v${p.version} · ${p.source === "user" ? "Benutzer" : "Built-in"}`;

    li.append(head, badges);

    if (p.description) {
      const desc = document.createElement("p");
      desc.className = "plugin-card-desc";
      desc.textContent = p.description;
      li.appendChild(desc);
    }

    if (p.error) {
      const errEl = document.createElement("div");
      errEl.className = "plugin-card-error";
      errEl.textContent = `Ladefehler: ${p.error}`;
      li.appendChild(errEl);
    }

    listEl.appendChild(li);
  }
}

async function reloadPlugins() {
  await pluginHost.reloadAll();
  renderPluginList();
  refreshEditorBlockWidgets(editorView);
}

async function loadDataDirInfo() {
  const el = document.getElementById("data-dir-info");
  if (!isTauriRuntime()) {
    el.textContent = "Browser-Vorschau (ohne Tauri-Backend)";
    return;
  }
  try {
    const info = await getDataDirInfo();
    const mode = info.portable ? "Portable" : "AppData";
    el.textContent = `Datenordner (${mode}): ${info.path}`;
  } catch {
    el.textContent = "";
  }
}

function populatePresetSelect() {
  const select = document.getElementById("preset-select");
  select.innerHTML = "";

  if (state.presets.length === 0) {
    const opt = document.createElement("option");
    opt.value = "";
    opt.textContent = "Keine Presets gefunden";
    select.append(opt);
    return;
  }

  for (const preset of state.presets) {
    const opt = document.createElement("option");
    opt.value = preset.id;
    opt.textContent = preset.name;
    select.append(opt);
  }

  if (!state.selectedPresetId || !state.presets.some((p) => p.id === state.selectedPresetId)) {
    state.selectedPresetId = state.presets[0].id;
  }
  select.value = state.selectedPresetId;
  applyPresetDefaultsToForm(getSelectedPreset());
}

function getSelectedPreset() {
  return state.presets.find((p) => p.id === state.selectedPresetId) || null;
}

function updateLayoutFormVisibility(preset = getSelectedPreset()) {
  const twoSided = Boolean(document.getElementById("opt-two-sided")?.checked);
  const paperVal = document.getElementById("opt-paper")?.value || "a4";
  const isDin = preset?.page?.margin_mode === "din5008";
  const dinUnlocked = Boolean(document.getElementById("opt-din-unlock")?.checked);

  const customRow = document.getElementById("opt-custom-size-row");
  if (customRow) customRow.hidden = paperVal !== "custom";

  const insideLbl = document.getElementById("lbl-margin-inside");
  const outsideLbl = document.getElementById("lbl-margin-outside");
  if (insideLbl) insideLbl.textContent = twoSided ? "Innen" : "Links";
  if (outsideLbl) outsideLbl.textContent = twoSided ? "Außen" : "Rechts";

  const corrRow = document.getElementById("opt-binding-corr-row");
  if (corrRow) corrRow.hidden = !twoSided;

  const dinBox = document.getElementById("opt-din5008-box");
  if (dinBox) dinBox.hidden = !isDin;

  const freeBox = document.getElementById("opt-free-margins-box");
  if (freeBox) freeBox.hidden = isDin && !dinUnlocked;
}

function parseMm(raw, fallback) {
  if (raw === undefined || raw === null || raw === "") return fallback;
  const n = parseFloat(String(raw).replace(/mm$/i, "").trim());
  return Number.isFinite(n) ? n : fallback;
}

function collectLayoutOverridesFromForm() {
  const fontSizeVal = parseFloat(document.getElementById("opt-font-size")?.value);
  const paperVal = document.getElementById("opt-paper")?.value || "a4";
  const wVal = parseFloat(document.getElementById("opt-width-mm")?.value);
  const hVal = parseFloat(document.getElementById("opt-height-mm")?.value);
  const isDin = getSelectedPreset()?.page?.margin_mode === "din5008";
  const letterMeta = isDin && letterPane ? letterPane.collectLetterMeta() : undefined;
  return {
    font_size_pt: Number.isFinite(fontSizeVal) ? fontSizeVal : undefined,
    chapter_start: document.getElementById("opt-chapter-start")?.value,
    header_mode: document.getElementById("opt-header-mode")?.value,
    caption_size: document.getElementById("opt-caption-size")?.value,
    caption_italic: document.getElementById("opt-caption-italic")?.checked,
    justify: document.getElementById("opt-justify")?.checked,
    two_sided: document.getElementById("opt-two-sided")?.checked,
    paper: paperVal,
    width_mm: paperVal === "custom" && Number.isFinite(wVal) ? wVal : undefined,
    height_mm: paperVal === "custom" && Number.isFinite(hVal) ? hVal : undefined,
    orientation: document.getElementById("opt-orientation")?.value || "portrait",
    margin_inside_mm: parseMm(document.getElementById("opt-margin-inside")?.value, 25),
    margin_outside_mm: parseMm(document.getElementById("opt-margin-outside")?.value, 20),
    margin_top_mm: parseMm(document.getElementById("opt-margin-top")?.value, 25),
    margin_bottom_mm: parseMm(document.getElementById("opt-margin-bottom")?.value, 25),
    binding_correction_mm: parseMm(document.getElementById("opt-binding-corr")?.value, 0),
    par_style: document.getElementById("opt-par-style")?.value || "halfskip",
    oldstyle_figures: Boolean(document.getElementById("opt-oldstyle")?.checked),
    pure_black_text: Boolean(document.getElementById("opt-pure-black")?.checked),
    din5008_form: document.getElementById("opt-din-form")?.value || "B",
    din5008_fold_marks: Boolean(document.getElementById("opt-din-fold-marks")?.checked),
    din5008_footer_mm: parseMm(document.getElementById("opt-din-footer")?.value, 20),
    din5008_unlock_margins: Boolean(document.getElementById("opt-din-unlock")?.checked),
    quotes:
      (document.getElementById("lek-quote-style")?.value &&
        document.getElementById("lek-quote-style").value !== "auto"
        ? document.getElementById("lek-quote-style").value
        : state.project?.typography?.quotes) || undefined,
    proof_mode: document.getElementById("opt-proof-mode")?.value || "clean",
    proof_watermark: Boolean(document.getElementById("opt-proof-watermark")?.checked),
    footnote_numbering: document.getElementById("opt-fn-numbering")?.value || "project",
    footnote_style: document.getElementById("opt-fn-style")?.value || "hanging",
    footnote_hanging_indent: document.getElementById("opt-fn-indent")?.value?.trim() || "1.5em",
    columns: parseInt(document.getElementById("opt-columns")?.value || "1", 10) || 1,
    column_gutter: document.getElementById("opt-column-gutter")?.value?.trim() || "5mm",
    bleed_mm: document.getElementById("opt-bleed-3mm")?.checked ? 3.0 : 0.0,
    crop_marks: Boolean(document.getElementById("opt-crop-marks")?.checked),
    letter: letterMeta,
    // Spec 027: Projekt-Standards für Tabellen & Rezepte
    table_border: document.getElementById("opt-tbl-border")?.value || "booktabs",
    table_zebra: document.getElementById("opt-tbl-zebra")?.value || "none",
    table_header_bg: document.getElementById("opt-tbl-header-bg")?.value?.trim() || "none",
    table_zebra_bg: document.getElementById("opt-tbl-zebra-bg")?.value?.trim() || "none",
    table_density: document.getElementById("opt-tbl-density")?.value || "normal",
    table_stroke_width: document.getElementById("opt-tbl-stroke-w")?.value?.trim() || "",
    table_caption_pos: document.getElementById("opt-tbl-caption-pos")?.value || "top",
    table_full_width: document.getElementById("opt-tbl-full-width")?.checked ?? true,
    table_footer_hl: Boolean(document.getElementById("opt-tbl-footer-hl")?.checked),
    rezept_layout: document.getElementById("opt-rez-layout")?.value || "randspalte-links",
    rezept_text_stil: document.getElementById("opt-rez-text-stil")?.value || "randspalte-links",
    rezept_spalte: document.getElementById("opt-rez-spalte")?.value?.trim() || "34%",
    rezept_akzent: document.getElementById("opt-rez-akzent")?.value?.trim() || "",
    rezept_sw: Boolean(document.getElementById("opt-rez-sw")?.checked),
    rezept_zeiten: document.getElementById("opt-rez-zeiten")?.checked ?? true,
    rezept_geschirr: document.getElementById("opt-rez-geschirr")?.checked ?? true,
    rezept_tags: document.getElementById("opt-rez-tags")?.checked ?? true,
    rezept_hervorhebung: document.getElementById("opt-rez-hl")?.checked ?? true,
    // Spec 023: Getrennte Projekt-Schriftarten & Setzkasten-Buchschmuck
    heading_font: document.getElementById("opt-heading-font")?.value?.trim() || undefined,
    body_font: document.getElementById("opt-body-font")?.value?.trim() || undefined,
    setzkasten_paket: document.getElementById("opt-sk-paket")?.value?.trim() || "",
    setzkasten_primary: document.getElementById("opt-sk-primary")?.value?.trim() || "",
    setzkasten_accent: document.getElementById("opt-sk-accent")?.value?.trim() || "",
    setzkasten_chapter_head: Boolean(document.getElementById("opt-sk-chapter-head")?.checked),
    setzkasten_framed_page_numbers: Boolean(document.getElementById("opt-sk-framed-nums")?.checked),
    setzkasten_mirror_corners: Boolean(document.getElementById("opt-sk-mirror-corners")?.checked),
    setzkasten_footer_progress: Boolean(document.getElementById("opt-sk-footer-progress")?.checked),
    setzkasten_auto_dropcap: Boolean(document.getElementById("opt-sk-auto-dropcap")?.checked),
    // Spec 024: Marginalien-Layout (Tufte) & Historischer Satz
    margin_column_enabled: Boolean(document.getElementById("opt-mc-enabled")?.checked),
    margin_column_width: document.getElementById("opt-mc-width")?.value?.trim() || "48mm",
    margin_column_footnotes: document.getElementById("opt-mc-footnotes")?.value || "bottom",
    margin_column_glossary_auto_first: Boolean(document.getElementById("opt-mc-auto-glossary")?.checked),
    margin_column_paragraph_numbers: Boolean(document.getElementById("opt-mc-par-nums")?.checked),
    historical_alinea_alternate: Boolean(document.getElementById("opt-hist-alinea-alt")?.checked),
    historical_keep_zwangsligaturen: document.getElementById("opt-hist-zwangslig")?.checked ?? true,
    historical_ligatures: Boolean(document.getElementById("opt-hist-hlig")?.checked),
  };
}

function applyProjectOverridesToForm(ov) {
  if (!ov) return;
  const setVal = (id, val) => {
    const el = document.getElementById(id);
    if (el && val !== undefined && val !== null && val !== "") el.value = String(val);
  };
  const setCheck = (id, val) => {
    const el = document.getElementById(id);
    if (el && typeof val === "boolean") el.checked = val;
  };
  if (ov.paper) setVal("opt-paper", ov.paper);
  if (ov.width) setVal("opt-width-mm", parseMm(ov.width, 170));
  if (ov.height) setVal("opt-height-mm", parseMm(ov.height, 240));
  if (ov.orientation) setVal("opt-orientation", ov.orientation);
  if (ov.binding === "two-sided") setCheck("opt-two-sided", true);
  else if (ov.binding === "one-sided") setCheck("opt-two-sided", false);
  if (ov.margin_inside) setVal("opt-margin-inside", parseMm(ov.margin_inside, 25));
  if (ov.margin_outside) setVal("opt-margin-outside", parseMm(ov.margin_outside, 20));
  if (ov.margin_top) setVal("opt-margin-top", parseMm(ov.margin_top, 25));
  if (ov.margin_bottom) setVal("opt-margin-bottom", parseMm(ov.margin_bottom, 25));
  if (ov.binding_correction) setVal("opt-binding-corr", parseMm(ov.binding_correction, 0));
  if (ov.font_size) setVal("opt-font-size", parseFloat(String(ov.font_size)));
  if (ov.paragraph_style) setVal("opt-par-style", ov.paragraph_style === "spacing" ? "halfskip" : ov.paragraph_style);
  setCheck("opt-oldstyle", ov.oldstyle_figures);
  setCheck("opt-pure-black", ov.pure_black_text);
  if (ov.din5008_form) setVal("opt-din-form", ov.din5008_form);
  setCheck("opt-din-fold-marks", ov.din5008_fold_marks);
  setCheck("opt-din-unlock", ov.din5008_unlock_margins);
  if (ov.din5008_footer) setVal("opt-din-footer", parseMm(ov.din5008_footer, 20));
  if (ov.chapter_start) setVal("opt-chapter-start", ov.chapter_start);
  if (ov.columns === 1 || ov.columns === 2) setVal("opt-columns", String(ov.columns));
  if (ov.column_gutter) setVal("opt-column-gutter", ov.column_gutter);
  // Spec 027: Tabellen- & Rezept-Standards aus projekt.toml laden
  const syncHexPicker = (pickerId, hex) => {
    const pk = document.getElementById(pickerId);
    if (pk && typeof hex === "string" && /^#[0-9a-fA-F]{6}$/.test(hex.trim())) {
      pk.value = hex.trim();
    }
  };
  if (ov.table_border) setVal("opt-tbl-border", ov.table_border === "grid" ? "gitter" : ov.table_border);
  if (ov.table_zebra) setVal("opt-tbl-zebra", ov.table_zebra);
  if (ov.table_density) setVal("opt-tbl-density", ov.table_density);
  if (typeof ov.table_stroke_width === "string") {
    const swEl = document.getElementById("opt-tbl-stroke-w");
    if (swEl) swEl.value = ov.table_stroke_width;
  }
  if (typeof ov.table_header_bg === "string") {
    setVal("opt-tbl-header-bg", ov.table_header_bg);
    syncHexPicker("opt-tbl-header-bg-picker", ov.table_header_bg);
  }
  if (typeof ov.table_zebra_bg === "string") {
    setVal("opt-tbl-zebra-bg", ov.table_zebra_bg);
    syncHexPicker("opt-tbl-zebra-bg-picker", ov.table_zebra_bg);
  }
  if (ov.table_caption_pos) setVal("opt-tbl-caption-pos", ov.table_caption_pos);
  setCheck("opt-tbl-full-width", ov.table_full_width);
  setCheck("opt-tbl-footer-hl", ov.table_footer_hl);
  if (ov.rezept_layout) setVal("opt-rez-layout", ov.rezept_layout);
  if (ov.rezept_text_stil) setVal("opt-rez-text-stil", ov.rezept_text_stil);
  if (ov.rezept_spalte) setVal("opt-rez-spalte", ov.rezept_spalte);
  if (typeof ov.rezept_akzent === "string") {
    const akEl = document.getElementById("opt-rez-akzent");
    if (akEl) akEl.value = ov.rezept_akzent;
    syncHexPicker("opt-rez-akzent-picker", ov.rezept_akzent);
  }
  setCheck("opt-rez-sw", ov.rezept_sw);
  setCheck("opt-rez-zeiten", ov.rezept_zeiten);
  setCheck("opt-rez-geschirr", ov.rezept_geschirr);
  setCheck("opt-rez-tags", ov.rezept_tags);
  setCheck("opt-rez-hl", ov.rezept_hervorhebung);
  // Spec 023: Schriftarten & Setzkasten aus projekt.toml laden
  if (typeof ov.heading_font === "string") {
    ensureSelectOption(document.getElementById("opt-heading-font"), ov.heading_font);
    setVal("opt-heading-font", ov.heading_font);
  }
  if (typeof ov.body_font === "string") {
    ensureSelectOption(document.getElementById("opt-body-font"), ov.body_font);
    setVal("opt-body-font", ov.body_font);
  }
  updateFontSamples();
  if (typeof ov.setzkasten_paket === "string") {
    const skSel = document.getElementById("opt-sk-paket");
    if (skSel) {
      if (ov.setzkasten_paket) ensureSelectOption(skSel, ov.setzkasten_paket);
      skSel.value = ov.setzkasten_paket;
    }
  }
  if (typeof ov.setzkasten_primary === "string") {
    const el = document.getElementById("opt-sk-primary");
    if (el) el.value = ov.setzkasten_primary;
    syncHexPicker("opt-sk-primary-picker", ov.setzkasten_primary);
  }
  if (typeof ov.setzkasten_accent === "string") {
    const el = document.getElementById("opt-sk-accent");
    if (el) el.value = ov.setzkasten_accent;
    syncHexPicker("opt-sk-accent-picker", ov.setzkasten_accent);
  }
  setCheck("opt-sk-chapter-head", ov.setzkasten_chapter_head);
  setCheck("opt-sk-framed-nums", ov.setzkasten_framed_page_numbers);
  setCheck("opt-sk-mirror-corners", ov.setzkasten_mirror_corners);
  setCheck("opt-sk-footer-progress", ov.setzkasten_footer_progress);
  setCheck("opt-sk-auto-dropcap", ov.setzkasten_auto_dropcap);
  setCheck("opt-mc-enabled", ov.margin_column_enabled);
  setVal("opt-mc-width", ov.margin_column_width);
  setVal("opt-mc-footnotes", ov.margin_column_footnotes);
  setCheck("opt-mc-auto-glossary", ov.margin_column_glossary_auto_first);
  setCheck("opt-mc-par-nums", ov.margin_column_paragraph_numbers);
  setCheck("opt-hist-alinea-alt", ov.historical_alinea_alternate);
  setCheck("opt-hist-zwangslig", ov.historical_keep_zwangsligaturen);
  setCheck("opt-hist-hlig", ov.historical_ligatures);
  syncWorkshopsSetzkastenInfo();
  updateLayoutFormVisibility(getSelectedPreset());
}

function applyDocHeaderToForm(content) {
  const hdr = parseDocHeader(content);
  if (!hdr) return;
  if (hdr.preset && state.presets.some((p) => p.id === hdr.preset)) {
    state.selectedPresetId = hdr.preset;
    const sel = document.getElementById("preset-select");
    if (sel) sel.value = hdr.preset;
    applyPresetDefaultsToForm(getSelectedPreset());
  }
  const setVal = (id, val) => {
    const el = document.getElementById(id);
    if (el && val) el.value = val;
  };
  if (hdr.paper) setVal("opt-paper", hdr.paper);
  if (hdr.orientation) setVal("opt-orientation", hdr.orientation);
  if (hdr.binding === "two-sided") document.getElementById("opt-two-sided").checked = true;
  else if (hdr.binding === "one-sided") document.getElementById("opt-two-sided").checked = false;
  if (hdr.font_size) setVal("opt-font-size", String(parseFloat(hdr.font_size)));
  if (hdr.margin) {
    const parts = hdr.margin.split(",").map((s) => parseMm(s, NaN));
    if (parts.length === 4 && parts.every(Number.isFinite)) {
      setVal("opt-margin-inside", String(parts[0]));
      setVal("opt-margin-outside", String(parts[1]));
      setVal("opt-margin-top", String(parts[2]));
      setVal("opt-margin-bottom", String(parts[3]));
    }
  }
  if (hdr.din5008_form) setVal("opt-din-form", hdr.din5008_form);
  if (hdr.din5008_fold_marks === "false") {
    document.getElementById("opt-din-fold-marks").checked = false;
  } else if (hdr.din5008_fold_marks === "true") {
    document.getElementById("opt-din-fold-marks").checked = true;
  }
  letterPane?.applyLetterMeta({
    profile_id: hdr.letter_profile || "",
    recipient: hdr.letter_to || "",
    date: hdr.letter_date || "",
    subject: hdr.letter_subject || "",
    your_ref: hdr.letter_your_ref || "",
    our_ref: hdr.letter_our_ref || "",
    attachments: hdr.letter_attachments || "",
    show_window_guide: hdr.letter_guide === "true",
  });
  updateLayoutFormVisibility(getSelectedPreset());
}

function applyPresetDefaultsToForm(preset) {
  const desc = document.getElementById("preset-description");
  if (!preset) {
    desc.textContent = "";
    return;
  }
  desc.textContent = preset.description || "";
  document.getElementById("opt-font-size").value = String(preset.typography.font_size_pt);
  document.getElementById("opt-chapter-start").value = preset.structure.chapter_start;
  document.getElementById("opt-header-mode").value = preset.headers.header_mode;
  document.getElementById("opt-caption-size").value = preset.typography.caption_size || "small";
  document.getElementById("opt-caption-italic").checked =
    preset.typography.caption_italic !== false;
  document.getElementById("opt-justify").checked = Boolean(preset.typography.justify);
  document.getElementById("opt-two-sided").checked = Boolean(preset.page.two_sided);

  const paperKey =
    preset.page.paper === "custom" && preset.page.width_mm === 170 && preset.page.height_mm === 240
      ? "170x240mm"
      : preset.page.paper === "custom" && preset.page.width_mm === 120 && preset.page.height_mm === 190
        ? "120x190mm"
        : preset.page.paper || "a4";
  const paperEl = document.getElementById("opt-paper");
  if (paperEl) paperEl.value = paperKey;
  if (preset.page.width_mm) document.getElementById("opt-width-mm").value = String(preset.page.width_mm);
  if (preset.page.height_mm) document.getElementById("opt-height-mm").value = String(preset.page.height_mm);
  document.getElementById("opt-orientation").value = preset.page.orientation || "portrait";
  document.getElementById("opt-margin-inside").value = String(preset.page.margin_inside_mm ?? 25);
  document.getElementById("opt-margin-outside").value = String(preset.page.margin_outside_mm ?? 20);
  document.getElementById("opt-margin-top").value = String(preset.page.margin_top_mm ?? 25);
  document.getElementById("opt-margin-bottom").value = String(preset.page.margin_bottom_mm ?? 25);
  document.getElementById("opt-binding-corr").value = String(preset.page.binding_correction_mm ?? 0);
  document.getElementById("opt-par-style").value = preset.typography.par_style || "halfskip";
  document.getElementById("opt-oldstyle").checked = Boolean(preset.typography.oldstyle_figures);
  document.getElementById("opt-pure-black").checked = Boolean(preset.typography.pure_black_text);
  document.getElementById("opt-din-form").value = preset.page.din5008_form || "B";
  document.getElementById("opt-din-fold-marks").checked = preset.page.din5008_fold_marks !== false;
  document.getElementById("opt-din-footer").value = String(preset.page.din5008_footer_mm ?? 20);
  document.getElementById("opt-din-unlock").checked = false;
  const colsEl = document.getElementById("opt-columns");
  if (colsEl) colsEl.value = String(preset.page.columns === 2 ? 2 : 1);
  const gutterEl = document.getElementById("opt-column-gutter");
  if (gutterEl) gutterEl.value = preset.page.column_gutter || "5mm";
  if (preset.footnotes) {
    const fnNum = document.getElementById("opt-fn-numbering");
    if (fnNum && preset.footnotes.numbering) fnNum.value = preset.footnotes.numbering;
    const fnStyle = document.getElementById("opt-fn-style");
    if (fnStyle && preset.footnotes.style) fnStyle.value = preset.footnotes.style;
    const fnInd = document.getElementById("opt-fn-indent");
    if (fnInd && preset.footnotes.hanging_indent) fnInd.value = preset.footnotes.hanging_indent;
  }
  // Spec 027: Tabellen- & Rezept-Standards aus Preset übernehmen
  const setOptVal = (id, val) => {
    const el = document.getElementById(id);
    if (el) el.value = val;
  };
  const setOptChk = (id, val) => {
    const el = document.getElementById(id);
    if (el) el.checked = Boolean(val);
  };
  const syncPk = (pickerId, hex) => {
    const pk = document.getElementById(pickerId);
    if (pk && typeof hex === "string" && /^#[0-9a-fA-F]{6}$/.test(hex.trim())) {
      pk.value = hex.trim();
    }
  };
  const tbl = preset.tables || {};
  setOptVal("opt-tbl-border", tbl.border === "grid" ? "gitter" : (tbl.border || "booktabs"));
  setOptVal("opt-tbl-zebra", tbl.zebra || "none");
  setOptVal("opt-tbl-density", tbl.density || "normal");
  setOptVal("opt-tbl-stroke-w", tbl.stroke_width || "");
  setOptVal("opt-tbl-header-bg", tbl.header_bg || "#EAE6DC");
  syncPk("opt-tbl-header-bg-picker", tbl.header_bg || "#EAE6DC");
  setOptVal("opt-tbl-zebra-bg", tbl.zebra_bg || "#F5F3EE");
  syncPk("opt-tbl-zebra-bg-picker", tbl.zebra_bg || "#F5F3EE");
  setOptVal("opt-tbl-caption-pos", tbl.caption_pos || "top");
  setOptChk("opt-tbl-full-width", tbl.full_width !== false);
  setOptChk("opt-tbl-footer-hl", Boolean(tbl.footer_hl));
  const rez = preset.recipes || {};
  setOptVal("opt-rez-layout", rez.layout || "randspalte-links");
  setOptVal("opt-rez-text-stil", rez.text_stil || "randspalte-links");
  setOptVal("opt-rez-spalte", rez.spalte || "34%");
  setOptVal("opt-rez-akzent", rez.akzent || "");
  syncPk("opt-rez-akzent-picker", rez.akzent || "#b54708");
  setOptChk("opt-rez-sw", Boolean(rez.sw));
  setOptChk("opt-rez-zeiten", rez.zeiten !== false);
  setOptChk("opt-rez-geschirr", rez.geschirr !== false);
  setOptChk("opt-rez-tags", rez.tags !== false);
  setOptChk("opt-rez-hl", rez.hervorhebung !== false);
  // Spec 023: Schriftarten & Setzkasten aus Preset übernehmen
  const hFont = preset.typography?.heading_font || "";
  const bFont = preset.typography?.body_font || "";
  const hSel = document.getElementById("opt-heading-font");
  const bSel = document.getElementById("opt-body-font");
  if (hSel) {
    if (hFont) ensureSelectOption(hSel, hFont);
    hSel.value = hFont;
  }
  if (bSel) {
    if (bFont) ensureSelectOption(bSel, bFont);
    bSel.value = bFont;
  }
  updateFontSamples();
  const sk = preset.setzkasten || {};
  const skSel = document.getElementById("opt-sk-paket");
  if (skSel) {
    if (sk.paket) ensureSelectOption(skSel, sk.paket);
    skSel.value = sk.paket || "";
  }
  setOptVal("opt-sk-primary", sk.primary_color || "");
  syncPk("opt-sk-primary-picker", sk.primary_color || "#2b2b2b");
  setOptVal("opt-sk-accent", sk.accent_color || "");
  syncPk("opt-sk-accent-picker", sk.accent_color || "#8b2626");
  setOptChk("opt-sk-chapter-head", Boolean(sk.chapter_head));
  setOptChk("opt-sk-framed-nums", Boolean(sk.framed_page_numbers));
  setOptChk("opt-sk-mirror-corners", Boolean(sk.mirror_corners));
  setOptChk("opt-sk-footer-progress", Boolean(sk.footer_progress));
  setOptChk("opt-sk-auto-dropcap", Boolean(sk.auto_dropcap));
  syncWorkshopsSetzkastenInfo();
  updateLayoutFormVisibility(preset);
}

async function ensureActiveProjectDir() {
  const existing = getActiveProjectDir();
  if (existing) return existing;
  showToast(
    "Bitte speichere das Dokument zuerst, damit bilder/ bzw. daten/ angelegt werden können.",
    true,
  );
  return null;
}

async function pickAndImportImages(multiple = false) {
  if (!isTauriRuntime()) {
    showToast("Bildimport ist nur in der Desktop-App verfügbar.", true);
    return [];
  }
  const projectDir = await ensureActiveProjectDir();
  if (!projectDir) return [];
  const files = await pickImageFiles({ multiple });
  if (!files || files.length === 0) return [];

  const relPaths = [];
  for (const src of files) {
    try {
      const rel = await importImage(src, projectDir);
      relPaths.push(rel);
    } catch (err) {
      showToast(`Bildimport fehlgeschlagen: ${err}`, true);
    }
  }
  return relPaths;
}

function insertBlockSnippet(snippet) {
  const main = editorView.state.selection.main;
  const atEnd = main.to >= editorView.state.doc.length;
  const trailing = atEnd ? "\n\n" : "\n";
  insertAtCursor(editorView, `\n${snippet}${trailing}`);
}

async function handleInsertImage() {
  const rels = await pickAndImportImages(false);
  if (rels.length === 0) return;
  insertBlockSnippet(serializeBild({ path: rels[0] }));
  showToast(`Bild eingefügt: ${rels[0]}`);
}

async function handleInsertImageRow() {
  const rels = await pickAndImportImages(true);
  if (rels.length === 0) return;
  const snippet =
    rels.length === 1
      ? serializeBild({ path: rels[0] })
      : serializeBildreihe(rels.map((p) => ({ path: p, caption: "" })));
  insertBlockSnippet(snippet);
  showToast(`${rels.length} Bild(er) eingefügt.`);
}

async function handleInsertAusbruch(mode = "aussen") {
  const rels = await pickAndImportImages(false);
  if (rels.length === 0) return;
  const snippet =
    mode === "rand"
      ? serializeBild({ path: rels[0], ausbruch: "rand", height: "6cm", caption: "" })
      : serializeBild({ path: rels[0], ausbruch: "aussen", caption: "" });
  insertBlockSnippet(snippet);
  showToast(`Bild (Ausbruch ${mode}) eingefügt: ${rels[0]}`);
}

async function handleInsertVollbild(opts = {}) {
  const rels = await pickAndImportImages(false);
  if (rels.length === 0) return;
  const height = opts.height || "100%";
  const isFull = height === "100%";
  const args = [`"${rels[0]}"`];
  if (opts.side && opts.side !== "auto") args.push(`seite: "${opts.side}"`);
  if (!isFull) {
    args.push(`hoehe: ${height}`);
    if (opts.position && opts.position !== "oben") args.push(`position: "${opts.position}"`);
  }
  if (opts.after === "vakat" && isFull) args.push(`danach: "vakat"`);
  if (opts.withOverlay) {
    if (opts.boxPosition && opts.boxPosition !== "unten-links") {
      args.push(`box_position: "${opts.boxPosition}"`);
    }
    if (opts.boxStyle && opts.boxStyle !== "hell") {
      args.push(`box_stil: "${opts.boxStyle}"`);
    }
  }
  const snippet = opts.withOverlay
    ? `#vollbild(${args.join(", ")})[\n  == Titel\n  Kurze Bildbeschreibung.\n]`
    : `#vollbild(${args.join(", ")})`;
  insertBlockSnippet(snippet);
  showToast(`Vollbild eingefügt: ${rels[0]}`);
}

function handleInsertVakat() {
  insertBlockSnippet("#vakat");
}

function handleInsertTwoColumns({ withLine = false } = {}) {
  const opts = withLine ? "abstand: 5mm, linie: true" : "abstand: 5mm";
  insertBlockSnippet(`#zweispaltig(${opts})[\n  Linke Spalte …\n\n  #spaltenumbruch\n\n  Rechte Spalte …\n]`);
}

function handleInsertColumnBreak() {
  insertBlockSnippet("#spaltenumbruch");
}

function handleInsertTable() {
  const snippet = serializeTable({
    columns: 2,
    rows: [
      ["*Spalte 1*", "*Spalte 2*"],
      ["Wert A", "Wert B"],
    ],
  });
  insertBlockSnippet(snippet);
}

async function handleLinkCsv() {
  if (!isTauriRuntime()) {
    showToast("CSV-Import ist nur in der Desktop-App verfügbar.", true);
    return;
  }
  const projectDir = await ensureActiveProjectDir();
  if (!projectDir) return;
  const file = await pickCsvFile();
  if (!file) return;

  try {
    const preview = await importCsv(file, projectDir);
    const snippet = serializeCsvTabelle({
      path: preview.rel_path,
      title: "",
      delimiter: preview.delimiter,
    });
    insertBlockSnippet(snippet);
    showToast(`CSV verknüpft: ${preview.rel_path}`);
  } catch (err) {
    showToast(`CSV-Import fehlgeschlagen: ${err}`, true);
  }
}

async function handleDroppedPaths(paths) {
  if (!paths || paths.length === 0) return;
  const projectDir = await ensureActiveProjectDir();
  if (!projectDir) return;

  const images = [];
  const csvs = [];
  for (const p of paths) {
    const ext = p.split(".").pop()?.toLowerCase() || "";
    if (IMAGE_EXTS.has(ext)) images.push(p);
    else if (CSV_EXTS.has(ext)) csvs.push(p);
  }

  if (images.length > 0) {
    const rels = [];
    for (const src of images) {
      try {
        rels.push(await importImage(src, projectDir));
      } catch (err) {
        showToast(`Bildimport fehlgeschlagen: ${err}`, true);
      }
    }
    if (rels.length === 1) {
      insertBlockSnippet(serializeBild({ path: rels[0] }));
      showToast(`Bild abgelegt: ${rels[0]}`);
    } else if (rels.length > 1) {
      insertBlockSnippet(serializeBildreihe(rels.map((p) => ({ path: p, caption: "" }))));
      showToast(`Bild-Reihe eingefügt (${rels.length} Bilder).`);
    }
  }

  for (const csvPath of csvs) {
    try {
      const preview = await importCsv(csvPath, projectDir);
      insertBlockSnippet(
        serializeCsvTabelle({ path: preview.rel_path, delimiter: preview.delimiter }),
      );
      showToast(`CSV verknüpft: ${preview.rel_path}`);
    } catch (err) {
      showToast(`CSV-Import fehlgeschlagen: ${err}`, true);
    }
  }

  if (images.length === 0 && csvs.length === 0) {
    showToast("Unterstützt werden Bilder (.png, .jpg, .webp, .svg) sowie .csv / .tsv.", true);
  }
}

function showLargeTablePrompt(payload) {
  pendingPasteTable = payload;
  const banner = document.getElementById("paste-prompt");
  document.getElementById("paste-prompt-text").textContent =
    `Große Tabelle erkannt (${payload.rows.length} Zeilen). Wie einfügen?`;
  banner.hidden = false;
}

function hideLargeTablePrompt() {
  pendingPasteTable = null;
  document.getElementById("paste-prompt").hidden = true;
}

async function handleNewFile() {
  if (!(await confirmDiscardOrSave())) return;
  state.project = null;
  state.filePath = null;
  state.fileDir = null;
  state.fileName = "Unbenannt.typ";
  state.dirty = false;
  if (autoSaveTimer) clearTimeout(autoSaveTimer);
  replaceEditorContent(editorView, "");
  refreshInteractiveCards(editorView);
  updateDocIndicator();
  renderChapterList();
  updateOutlineAndStats();
  notesDrawer?.refresh();
  lektoratDrawer?.refreshDocument();
  editorView.focus();
  pluginHost.emit("document:opened", { path: null, name: state.fileName, content: "" });
  showToast("Neues Dokument angelegt.");
}

async function handleOpenSpecificFile(path, { checkDirty = false, clearProject = false } = {}) {
  if (!isTauriRuntime()) {
    showToast("Dateizugriff ist nur in der Desktop-App (Tauri) verfügbar.", true);
    return;
  }
  if (checkDirty && path !== state.filePath && !(await confirmDiscardOrSave())) {
    return;
  }
  try {
    const opened = await openManuscriptFile(path);
    if (clearProject) state.project = null;
    state.filePath = opened.path;
    state.fileDir = opened.dir || state.fileDir;
    state.fileName = opened.name;
    state.dirty = false;
    if (autoSaveTimer) clearTimeout(autoSaveTimer);
    replaceEditorContent(editorView, opened.content);
    refreshInteractiveCards(editorView);
    updateDocIndicator();
    renderChapterList();
    updateOutlineAndStats();
    findBar?.refresh();
    updateProjectFootnoteOffset();
    footnoteApparatus?.render();
    taxoDrawer?.scheduleRadar();
    sourcesDrawer?.scheduleRadar();
    if (clearProject) {
      notesDrawer?.refresh();
      taxoDrawer?.refresh();
      sourcesDrawer?.refresh();
    }
    lektoratDrawer?.refreshDocument();
    if (!state.project) {
      applyDocHeaderToForm(opened.content);
      trackRecent("file", opened.path, opened.name);
    }
    editorView.focus();
    pluginHost.emit("document:opened", {
      path: opened.path,
      name: opened.name,
      content: opened.content,
    });
    showToast(`Geöffnet: ${opened.name}`);
  } catch (err) {
    showToast(`Fehler beim Öffnen: ${err}`, true);
  }
}

async function handleOpenFile() {
  if (!(await confirmDiscardOrSave())) return;
  const path = await pickOpenFile();
  if (!path) return;
  await handleOpenSpecificFile(path, { checkDirty: false, clearProject: true });
}

async function handleOpenProjectByPath(dirOrManifest) {
  if (!(await confirmDiscardOrSave())) return;
  try {
    const project = await openProjectFolder(dirOrManifest);
    state.project = project;

    const projPreset = project.layout?.preset || project.meta.default_preset;
    if (
      projPreset &&
      state.presets.some((p) => p.id === projPreset)
    ) {
      state.selectedPresetId = projPreset;
      document.getElementById("preset-select").value = state.selectedPresetId;
      applyPresetDefaultsToForm(getSelectedPreset());
    }
    if (project.layout?.overrides) {
      applyProjectOverridesToForm(project.layout.overrides);
    }
    letterPane?.applyLetterMeta(project.letter || null);
    syncProjectBookForms(project);
    await refreshCslStylesSelect(project.root_dir);
    await refreshSetzkastenAndFontPickers(project.root_dir);

    if (project.chapters.length > 0) {
      await handleOpenSpecificFile(project.chapters[0].path, { checkDirty: false });
    } else {
      renderChapterList();
      refreshInteractiveCards(editorView);
    }
    updateProjectFootnoteOffset();
    notesDrawer?.refresh();
    taxoDrawer?.refresh();
    sourcesDrawer?.refresh();
    refreshProjectRecipes();
    lektoratDrawer?.refreshDocument();
    trackRecent("project", project.root_dir, project.meta.title || project.root_dir);
    showToast(`Projekt geöffnet: ${project.meta.title}`);
  } catch (err) {
    showToast(`Projekt konnte nicht geöffnet werden: ${err}`, true);
  }
}

async function refreshProjectRecipes() {
  const sec = document.getElementById("project-recipes-section");
  const listEl = document.getElementById("recipe-list");
  if (!sec || !listEl) return;
  const projDir = state.project?.root_dir;
  if (!projDir || !isTauriRuntime()) {
    sec.hidden = true;
    listEl.innerHTML = "";
    return;
  }
  try {
    const recipes = await listProjectRecipes(projDir);
    sec.hidden = false;
    listEl.innerHTML = "";
    if (!recipes.length) {
      const li = document.createElement("li");
      li.className = "field-hint";
      li.textContent = "Noch keine .cook-Rezepte.";
      listEl.append(li);
      return;
    }
    for (const r of recipes) {
      const li = document.createElement("li");
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "outline-item";
      btn.textContent = r.servings ? `${r.title} (${r.servings} Port.)` : r.title;
      btn.title = r.rel_path;
      btn.addEventListener("click", () => recipeEditorModal?.open(r.rel_path, r.servings || null));
      li.append(btn);
      listEl.append(li);
    }
  } catch {
    sec.hidden = true;
  }
}

async function handleCreateRecipe() {
  const projDir = state.project?.root_dir;
  if (!projDir || !isTauriRuntime()) {
    showToast("Bitte zuerst ein Projekt öffnen.", true);
    return;
  }
  const title = await promptModal?.promptInput({
    title: "Neues Rezept anlegen (.cook)",
    label: "Rezeptname",
    initialValue: "",
    placeholder: "z. B. Linseneintopf",
    confirmLabel: "Anlegen",
  });
  if (!title) return;
  try {
    const entry = await createRecipeFile(projDir, title);
    await refreshProjectRecipes();
    recipeEditorModal?.open(entry.rel_path, entry.servings || 4);
    showToast(`Rezept angelegt: ${entry.rel_path}`);
  } catch (err) {
    showToast(`Rezept konnte nicht angelegt werden: ${err}`, true);
  }
}

async function handleOpenProject() {
  if (!(await confirmDiscardOrSave())) return;
  const dir = await pickProjectDir();
  if (!dir) return;
  await handleOpenProjectByPath(dir);
}

async function handleNewProject() {
  if (!isTauriRuntime()) {
    showToast("Projekte anlegen ist nur in der Desktop-App (Tauri) verfügbar.", true);
    return;
  }
  if (!(await confirmDiscardOrSave())) return;
  const fallbackCsl = [
    "stadtarchiv.csl",
    "stadtarchiv_lang.csl",
    "din-1505-2.csl",
    "apa.csl",
    "chicago-author-date.csl",
    "historische-zeitschrift.csl",
    "deutsche-sprache.csl",
    "ieee.csl",
  ];
  let cslStyles = fallbackCsl;
  try {
    const loaded = await listCslStyles(null);
    if (Array.isArray(loaded) && loaded.length > 0) cslStyles = loaded;
  } catch {
    cslStyles = fallbackCsl;
  }
  const info = await promptModal.promptNewProject({
    presets: state.presets,
    defaultPresetId: state.selectedPresetId || "taschenbuch",
    cslStyles,
  });
  if (!info) return;
  const dir = await pickNewProjectDir();
  if (!dir) return;
  try {
    let project = await createProjectFolder(dir, info.title, info.author, info.template || "roman", info.defaultPreset);
    if (info.csl && info.csl !== project.bibliography?.csl) {
      project = await saveProjectSettings({
        manifestPath: project.manifest_path,
        bibliography: {
          file: project.bibliography?.file || "literatur.bib",
          csl: info.csl,
          mode: project.bibliography?.mode || "global",
        },
      });
    }
    state.project = project;
    syncProjectBookForms(state.project);
    await refreshCslStylesSelect(state.project.root_dir);
    await refreshSetzkastenAndFontPickers(state.project.root_dir);
    if (project.chapters.length > 0) {
      await handleOpenSpecificFile(project.chapters[0].path, { checkDirty: false });
    } else {
      renderChapterList();
    }
    notesDrawer?.refresh();
    taxoDrawer?.refresh();
    sourcesDrawer?.refresh();
    refreshProjectRecipes();
    lektoratDrawer?.refreshDocument();
    trackRecent("project", project.root_dir, project.meta.title);
    showToast(`Projekt angelegt: ${project.meta.title}`);
  } catch (err) {
    showToast(`Projekt konnte nicht angelegt werden: ${err}`, true);
  }
}

function syncCslSelectValue(el, csl) {
  if (!el || !csl) return;
  if (![...el.options].some((o) => o.value === csl)) {
    const opt = document.createElement("option");
    opt.value = csl;
    opt.textContent = csl;
    el.append(opt);
  }
  el.value = csl;
}

async function syncProjectBookForms(project) {
  if (!project) return;
  if (project.footnotes) {
    const fnNum = document.getElementById("opt-fn-numbering");
    if (fnNum && project.footnotes.numbering) fnNum.value = project.footnotes.numbering;
    const fnStyle = document.getElementById("opt-fn-style");
    if (fnStyle && project.footnotes.style) fnStyle.value = project.footnotes.style;
    const fnInd = document.getElementById("opt-fn-indent");
    if (fnInd && project.footnotes.hanging_indent) fnInd.value = project.footnotes.hanging_indent;
  }
  if (project.bibliography) {
    const bf = document.getElementById("opt-bib-file");
    if (bf && project.bibliography.file) bf.value = project.bibliography.file;
    const bm = document.getElementById("opt-bib-mode");
    if (bm && project.bibliography.mode) bm.value = project.bibliography.mode;
    if (project.bibliography.csl) {
      syncCslSelectValue(document.getElementById("opt-bib-csl"), project.bibliography.csl);
      syncCslSelectValue(document.getElementById("project-csl-select"), project.bibliography.csl);
    }
  }
}

async function refreshCslStylesSelect(projectDir = null) {
  const selects = [
    document.getElementById("opt-bib-csl"),
    document.getElementById("project-csl-select"),
  ].filter(Boolean);
  if (selects.length === 0) return;
  const fallback = [
    "stadtarchiv.csl",
    "stadtarchiv_lang.csl",
    "din-1505-2.csl",
    "apa.csl",
    "chicago-author-date.csl",
    "historische-zeitschrift.csl",
    "deutsche-sprache.csl",
    "ieee.csl",
  ];
  let styles = fallback;
  if (isTauriRuntime()) {
    try {
      const loaded = await listCslStyles(projectDir);
      if (Array.isArray(loaded) && loaded.length > 0) styles = loaded;
    } catch {
      styles = fallback;
    }
  }
  const prev =
    state.project?.bibliography?.csl ||
    selects[0].value ||
    "din-1505-2.csl";
  for (const sel of selects) {
    sel.innerHTML = "";
    for (const s of styles) {
      const opt = document.createElement("option");
      opt.value = s;
      opt.textContent = s;
      sel.append(opt);
    }
    if (prev) syncCslSelectValue(sel, prev);
  }
}

function ensureSelectOption(sel, value, label = null) {
  if (!sel || !value) return;
  const exists = [...sel.options].some((o) => o.value === value);
  if (!exists) {
    const opt = document.createElement("option");
    opt.value = value;
    opt.textContent = label || value;
    sel.append(opt);
  }
}

function updateFontSamples() {
  const hVal = document.getElementById("opt-heading-font")?.value?.trim() || "";
  const bVal = document.getElementById("opt-body-font")?.value?.trim() || "";
  const hSample = document.getElementById("opt-heading-font-sample");
  const bSample = document.getElementById("opt-body-font-sample");
  if (hSample) hSample.style.fontFamily = hVal ? `"${hVal}", Georgia, serif` : "";
  if (bSample) bSample.style.fontFamily = bVal ? `"${bVal}", Georgia, serif` : "";
}

async function refreshSetzkastenAndFontPickers(projectDir = null) {
  if (!isTauriRuntime()) return;
  const hSel = document.getElementById("opt-heading-font");
  const bSel = document.getElementById("opt-body-font");
  const skSel = document.getElementById("opt-sk-paket");

  try {
    const fonts = await listAvailableFonts(projectDir);
    if (Array.isArray(fonts) && (hSel || bSel)) {
      const groups = [
        ["project", "Projekt (fonts/)"],
        ["embedded", "Eingebettet"],
        ["system", "System"],
      ];
      for (const [sel, fallbackVal] of [
        [hSel, state.project?.layout?.overrides?.heading_font || ""],
        [bSel, state.project?.layout?.overrides?.body_font || ""],
      ]) {
        if (!sel) continue;
        const prev = sel.value || fallbackVal || "";
        sel.innerHTML = "";
        const defOpt = document.createElement("option");
        defOpt.value = "";
        defOpt.textContent = "Preset-Standard";
        sel.append(defOpt);
        for (const [srcKey, label] of groups) {
          const items = fonts.filter((f) => f.source === srcKey);
          if (items.length === 0) continue;
          const og = document.createElement("optgroup");
          og.label = label;
          for (const f of items) {
            const opt = document.createElement("option");
            opt.value = f.family;
            opt.textContent = f.family;
            og.append(opt);
          }
          sel.append(og);
        }
        if (prev) {
          ensureSelectOption(sel, prev);
          sel.value = prev;
        }
      }
      updateFontSamples();
    }
  } catch {
    // Font-Liste optional, Fallback bleibt Preset-Standard
  }

  try {
    const pkgs = await listSetzkastenPackages(projectDir);
    if (Array.isArray(pkgs) && skSel) {
      setzkastenPackagesCache = pkgs;
      const prev = skSel.value || state.project?.layout?.overrides?.setzkasten_paket || "";
      skSel.innerHTML = "";
      const noneOpt = document.createElement("option");
      noneOpt.value = "";
      noneOpt.textContent = "Ohne Stilpaket";
      skSel.append(noneOpt);
      for (const p of pkgs) {
        const opt = document.createElement("option");
        opt.value = p.id;
        const suffix = p.layer === "project" ? " (Projekt)" : p.layer === "user" ? " (Eigene)" : "";
        opt.textContent = `${p.name}${suffix}`;
        skSel.append(opt);
      }
      if (prev) {
        ensureSelectOption(skSel, prev);
        skSel.value = prev;
      }
      syncWorkshopsSetzkastenInfo();
    }
  } catch {
    // Setzkasten-Liste optional
  }
}

function syncWorkshopsSetzkastenInfo() {
  const activeId = document.getElementById("opt-sk-paket")?.value?.trim() || "";
  const pkg = setzkastenPackagesCache.find((p) => p.id === activeId);
  workshopsDrawer?.updateSetzkastenInfo({
    packageName: pkg?.name || activeId || "",
    vignettes: Array.isArray(pkg?.available_vignettes) ? pkg.available_vignettes : [],
  });
}

async function updateProjectFootnoteOffset() {
  if (!editorView) return;
  if (
    !state.project?.manifest_path ||
    state.project.footnotes?.numbering !== "project" ||
    !isTauriRuntime()
  ) {
    setFootnoteOffset(editorView, 0);
    return;
  }
  try {
    const allChapters = await readProjectChapters(state.project.manifest_path);
    const activeRel = state.project.chapters.find((c) => c.path === state.filePath)?.file;
    if (!activeRel) {
      setFootnoteOffset(editorView, 0);
      return;
    }
    let offset = 0;
    for (const ch of allChapters) {
      if (ch.file === activeRel) break;
      offset += scanFootnotes(ch.content || "").length;
    }
    setFootnoteOffset(editorView, offset);
  } catch {
    setFootnoteOffset(editorView, 0);
  }
}

function getProjectRegisterIds() {
  const blocks = state.project?.book || [];
  const ids = blocks
    .filter((b) => b.type === "register" && b.id)
    .map((b) => b.id);
  const defaults = ["personen", "orte", "stichwort"];
  for (const d of defaults) {
    if (!ids.includes(d)) ids.push(d);
  }
  return ids;
}

async function handleInsertRegisterEntry() {
  if (!editorView) return;
  const main = editorView.state.selection.main;
  const selText = main.empty ? "" : editorView.state.sliceDoc(main.from, main.to).trim();
  const ids = getProjectRegisterIds();
  const info = await promptModal.promptForm?.({
    title: "Als Registereintrag auszeichnen",
    fields: [
      { id: "term", label: "Begriff", value: selText, placeholder: "z. B. Müller, Wilhelm" },
      { id: "art", label: "Register", value: ids[0], options: ids.map((id) => ({ value: id, label: id })) },
      { id: "unter", label: "Untereintrag (optional)", value: "", placeholder: "z. B. Schloss" },
    ],
    confirmLabel: "Einfügen",
  });
  let term = selText;
  let art = ids[0];
  let unter = "";
  if (info) {
    term = (info.term || "").trim();
    art = (info.art || ids[0]).trim();
    unter = (info.unter || "").trim();
  } else {
    // Fallback ohne promptForm
    const fallbackTerm = await promptModal.promptInput({
      title: "Als Registereintrag auszeichnen",
      label: `Begriff (Register: ${ids.join(", ")})`,
      initialValue: selText,
      confirmLabel: "Einfügen",
    });
    if (!fallbackTerm) return;
    term = fallbackTerm.trim();
  }
  if (!term) return;
  const args = [`"${term.replace(/"/g, '\\"')}"`];
  if (unter) args.push(`unter: "${unter.replace(/"/g, '\\"')}"`);
  if (art) args.push(`art: "${art.replace(/"/g, '\\"')}"`);
  const snippet = selText ? `#reg(${args.join(", ")})[${selText}]` : `#reg(${args.join(", ")})`;
  editorView.dispatch({
    changes: { from: main.from, to: main.to, insert: snippet },
    selection: { anchor: main.from + snippet.length },
  });
  editorView.focus();
}

function handleInsertFootnote() {
  if (!editorView) return;
  const main = editorView.state.selection.main;
  const selText = editorView.state.sliceDoc(main.from, main.to);
  const insert = `#footnote[${selText}]`;
  const cursor = main.from + "#footnote[".length + selText.length;
  editorView.dispatch({
    changes: { from: main.from, to: main.to, insert },
    selection: { anchor: cursor },
  });
  editorView.focus();
}

async function handleAddBookBlockByType(type) {
  if (!state.project?.manifest_path || !type) return;
  const meta = BOOK_BLOCK_TYPES.find((t) => t.type === type) || { label: type };
  const initial = {
    type,
    include_in_export: true,
    break: "none",
    numbering: "inherit",
    reset_page: false,
    orientation: null,
    file:
      type === "impressum"
        ? "titelei/impressum.typ"
        : type === "infobox"
          ? "titelei/hinweis.typ"
          : null,
    title: type === "chapter" ? "" : meta.label,
    subtitle: "",
    section: "",
    header_style: type === "chapter" ? "simple" : null,
    bibliography: type === "chapter" ? "inherit" : null,
    status: type === "chapter" ? "entwurf" : "",
    authors: [],
    id: type === "register" ? "stichwort" : null,
  };
  const edited = await openBookBlockEditor(initial, { isNew: true });
  if (!edited) return;
  try {
    state.project = await addBookBlock(state.project.manifest_path, edited, null);
    renderChapterList();
    showToast(`Baustein hinzugefügt: ${edited.title || meta.label}`);
  } catch (err) {
    showToast(`Baustein konnte nicht angelegt werden: ${err}`, true);
  }
}

async function handleEditBookBlock(index) {
  if (!state.project?.manifest_path) return;
  const blk = state.project.book?.[index];
  if (!blk) return;
  const edited = await openBookBlockEditor(blk, { isNew: false });
  if (!edited) return;
  try {
    state.project = await updateBookBlock(state.project.manifest_path, index, edited);
    renderChapterList();
    showToast("Baustein gespeichert.");
  } catch (err) {
    showToast(`Baustein nicht gespeichert: ${err}`, true);
  }
}

async function handleToggleBookBlockInclude(index, include) {
  if (!state.project?.manifest_path) return;
  const blk = state.project.book?.[index];
  if (!blk) return;
  try {
    state.project = await updateBookBlock(state.project.manifest_path, index, {
      ...blk,
      include_in_export: Boolean(include),
    });
    renderChapterList();
  } catch (err) {
    showToast(`Export-Status nicht geändert: ${err}`, true);
  }
}

async function handleMoveBookBlock(fromIdx, toIdx) {
  if (!state.project?.manifest_path) return;
  try {
    state.project = await moveBookBlock(state.project.manifest_path, fromIdx, toIdx);
    renderChapterList();
    updateProjectFootnoteOffset();
  } catch (err) {
    showToast(`Reihenfolge nicht geändert: ${err}`, true);
  }
}

async function handleRemoveBookBlock(index, label) {
  if (!state.project?.manifest_path) return;
  const ok = await promptModal.confirmAction({
    title: "Baustein entfernen",
    message: `„${label}“ aus dem Buch-Bauplan in projekt.toml entfernen? Eventuelle .typ-Dateien bleiben erhalten.`,
    confirmLabel: "Entfernen",
    danger: true,
  });
  if (!ok) return;
  try {
    state.project = await removeBookBlock(state.project.manifest_path, index);
    renderChapterList();
    showToast(`Aus Bauplan entfernt: ${label}`);
  } catch (err) {
    showToast(`Baustein nicht entfernt: ${err}`, true);
  }
}

async function handleAddChapter() {
  if (!state.project?.manifest_path) return;
  const title = await promptModal.promptInput({
    title: "Neues Kapitel",
    label: "Kapiteltitel",
    placeholder: "z. B. Zweites Kapitel",
    confirmLabel: "Anlegen",
  });
  if (!title) return;
  try {
    const updated = await addChapter(state.project.manifest_path, title);
    state.project = updated;
    renderChapterList();
    const last = updated.chapters[updated.chapters.length - 1];
    if (last) {
      await handleOpenSpecificFile(last.path, { checkDirty: true });
    }
  } catch (err) {
    showToast(`Kapitel konnte nicht angelegt werden: ${err}`, true);
  }
}

async function handleRenameChapter(index, currentTitle) {
  if (!state.project?.manifest_path) return;
  const next = await promptModal.promptInput({
    title: "Kapitel umbenennen",
    label: "Neuer Titel",
    initialValue: currentTitle,
    confirmLabel: "Umbenennen",
  });
  if (!next || next === currentTitle) return;
  try {
    state.project = await renameChapter(state.project.manifest_path, index, next);
    renderChapterList();
  } catch (err) {
    showToast(`Kapitel konnte nicht umbenannt werden: ${err}`, true);
  }
}

async function handleMoveChapter(index, direction) {
  if (!state.project?.manifest_path) return;
  try {
    state.project = await moveChapter(state.project.manifest_path, index, direction);
    renderChapterList();
  } catch (err) {
    showToast(`Reihenfolge nicht geändert: ${err}`, true);
  }
}

async function handleRemoveChapter(index, title) {
  if (!state.project?.manifest_path) return;
  const ok = await promptModal.confirmAction({
    title: "Kapitel entfernen",
    message: `„${title}“ aus projekt.toml entfernen? Die .typ-Datei bleibt auf dem Datenträger erhalten.`,
    confirmLabel: "Entfernen",
    danger: true,
  });
  if (!ok) return;
  try {
    state.project = await removeChapter(state.project.manifest_path, index);
    renderChapterList();
    showToast(`Aus projekt.toml entfernt: ${title}`);
  } catch (err) {
    showToast(`Kapitel konnte nicht entfernt werden: ${err}`, true);
  }
}

async function handleSaveFile({ silent = false } = {}) {
  if (!isTauriRuntime()) {
    if (!silent) showToast("Speichern ist nur in der Desktop-App (Tauri) verfügbar.", true);
    return false;
  }

  let targetPath = state.filePath;
  if (!targetPath) {
    if (silent) return false;
    targetPath = await pickSaveFile(state.fileName);
    if (!targetPath) return false;
  }

  try {
    const content = editorView.state.doc.toString();
    await saveManuscriptFile(targetPath, content);
    state.filePath = targetPath;
    const idx = Math.max(targetPath.lastIndexOf("\\"), targetPath.lastIndexOf("/"));
    state.fileDir = idx > 0 ? targetPath.slice(0, idx) : null;
    state.fileName = targetPath.split(/[\\/]/).pop() || targetPath;
    state.dirty = false;
    if (autoSaveTimer) clearTimeout(autoSaveTimer);
    updateDocIndicator();
    renderChapterList();
    refreshInteractiveCards(editorView);
    if (!state.project) {
      trackRecent("file", targetPath, state.fileName);
    }
    pluginHost.emit("document:saved", {
      path: targetPath,
      name: state.fileName,
      content,
    });
    if (!silent) showToast(`Gespeichert: ${state.fileName}`);
    titlebar?.flashSaveLamp();
    return true;
  } catch (err) {
    showToast(`Fehler beim Speichern: ${err}`, true);
    return false;
  }
}

async function handleExportProjectZip() {
  if (!isTauriRuntime()) {
    showToast("ZIP-Export ist nur in der Desktop-App verfügbar.", true);
    return;
  }
  if (!state.project?.root_dir) {
    showToast("Bitte zuerst ein Projekt öffnen.", true);
    return;
  }
  if (promptModal?.confirmAction) {
    const confirmed = await promptModal.confirmAction({
      title: "Projekt-Archiv & Schriftlizenzen",
      message:
        "Das Projekt-ZIP archiviert den gesamten Projektordner (inkl. ggf. vorhandener Dateien in fonts/). Bitte gib Schriftarten nur weiter, wenn eine gültige, passende Lizenz dafür vorliegt.",
      confirmLabel: "Verstanden & archivieren",
    });
    if (!confirmed) return;
  }
  const safeName = (state.project.meta.title || "projekt").replace(/[^\p{L}\p{N}_-]+/gu, "_");
  const targetZip = await pickSaveZip(`${safeName}.zip`);
  if (!targetZip) return;
  try {
    const summary = await exportProjectZip(state.project.root_dir, targetZip);
    showToast(`Projekt archiviert (${summary.file_count} Dateien).`);
  } catch (err) {
    showToast(`ZIP-Export fehlgeschlagen: ${err}`, true);
  }
}

async function handleImportProjectZip() {
  if (!isTauriRuntime()) {
    showToast("ZIP-Import ist nur in der Desktop-App verfügbar.", true);
    return;
  }
  if (!(await confirmDiscardOrSave())) return;
  const zipPath = await pickOpenZip();
  if (!zipPath) return;
  const targetDir = await pickNewProjectDir();
  if (!targetDir) return;
  try {
    const project = await importProjectZip(zipPath, targetDir);
    state.project = project;
    const projPreset = project.layout?.preset || project.meta.default_preset;
    if (projPreset && state.presets.some((p) => p.id === projPreset)) {
      state.selectedPresetId = projPreset;
      document.getElementById("preset-select").value = state.selectedPresetId;
      applyPresetDefaultsToForm(getSelectedPreset());
    }
    if (project.layout?.overrides) {
      applyProjectOverridesToForm(project.layout.overrides);
    }
    if (project.chapters.length > 0) {
      await handleOpenSpecificFile(project.chapters[0].path, { checkDirty: false });
    } else {
      renderChapterList();
    }
    notesDrawer?.refresh();
    lektoratDrawer?.refreshDocument();
    trackRecent("project", project.root_dir, project.meta.title);
    showToast(`Projekt importiert: ${project.meta.title}`);
  } catch (err) {
    showToast(`ZIP-Import fehlgeschlagen: ${err}`, true);
  }
}

async function handlePersistLayoutSettings() {
  const ov = collectLayoutOverridesFromForm();
  const presetId = state.selectedPresetId || "artikel_a4";

  if (state.project?.manifest_path && isTauriRuntime()) {
    try {
      const layout = {
        preset: presetId,
        overrides: {
          paper: ov.paper,
          width: ov.width_mm ? `${ov.width_mm}mm` : undefined,
          height: ov.height_mm ? `${ov.height_mm}mm` : undefined,
          orientation: ov.orientation,
          binding: ov.two_sided ? "two-sided" : "one-sided",
          margin_inside: `${ov.margin_inside_mm}mm`,
          margin_outside: `${ov.margin_outside_mm}mm`,
          margin_top: `${ov.margin_top_mm}mm`,
          margin_bottom: `${ov.margin_bottom_mm}mm`,
          binding_correction: `${ov.binding_correction_mm}mm`,
          font_size: ov.font_size_pt ? `${ov.font_size_pt}pt` : undefined,
          paragraph_style: ov.par_style,
          oldstyle_figures: ov.oldstyle_figures,
          pure_black_text: ov.pure_black_text,
          din5008_form: ov.din5008_form,
          din5008_fold_marks: ov.din5008_fold_marks,
          din5008_unlock_margins: ov.din5008_unlock_margins,
          din5008_footer: `${ov.din5008_footer_mm}mm`,
          chapter_start: ov.chapter_start || undefined,
          columns: ov.columns === 1 || ov.columns === 2 ? ov.columns : undefined,
          column_gutter: ov.column_gutter || undefined,
          table_border: ov.table_border,
          table_zebra: ov.table_zebra,
          table_header_bg: ov.table_header_bg,
          table_zebra_bg: ov.table_zebra_bg,
          table_density: ov.table_density,
          table_stroke_width: ov.table_stroke_width,
          table_caption_pos: ov.table_caption_pos,
          table_full_width: ov.table_full_width,
          table_footer_hl: ov.table_footer_hl,
          rezept_layout: ov.rezept_layout,
          rezept_text_stil: ov.rezept_text_stil,
          rezept_spalte: ov.rezept_spalte,
          rezept_akzent: ov.rezept_akzent,
          rezept_sw: ov.rezept_sw,
          rezept_zeiten: ov.rezept_zeiten,
          rezept_geschirr: ov.rezept_geschirr,
          rezept_tags: ov.rezept_tags,
          rezept_hervorhebung: ov.rezept_hervorhebung,
          heading_font: ov.heading_font,
          body_font: ov.body_font,
          setzkasten_paket: ov.setzkasten_paket,
          setzkasten_primary: ov.setzkasten_primary,
          setzkasten_accent: ov.setzkasten_accent,
          setzkasten_chapter_head: ov.setzkasten_chapter_head,
          setzkasten_framed_page_numbers: ov.setzkasten_framed_page_numbers,
          setzkasten_mirror_corners: ov.setzkasten_mirror_corners,
          setzkasten_footer_progress: ov.setzkasten_footer_progress,
          setzkasten_auto_dropcap: ov.setzkasten_auto_dropcap,
        },
      };
      const footnotes = {
        numbering: ov.footnote_numbering || "project",
        style: ov.footnote_style || "hanging",
        hanging_indent: ov.footnote_hanging_indent || "1.5em",
      };
      const bibliography = {
        file: document.getElementById("opt-bib-file")?.value?.trim() || "literatur.bib",
        csl: document.getElementById("opt-bib-csl")?.value || "din-1505-2.csl",
        mode: document.getElementById("opt-bib-mode")?.value || "global",
      };
      state.project = await saveProjectSettings({
        manifestPath: state.project.manifest_path,
        layout,
        footnotes,
        bibliography,
        letter: ov.letter || null,
      });
      syncCslSelectValue(document.getElementById("project-csl-select"), bibliography.csl);
      sourcesDrawer?.refresh();
      updateProjectFootnoteOffset();
      showToast("Layout-, Tabellen-, Rezept-, Fußnoten- & Literatur-Standards in projekt.toml gespeichert.");
    } catch (err) {
      showToast(`Speichern fehlgeschlagen: ${err}`, true);
    }
    return;
  }

  // Ebene 2: Loses Einzeldokument -> `// @sm ...` in Zeile 1
  if (!editorView) return;
  const docText = editorView.state.doc.toString();
  const headerPayload = {
    preset: presetId,
    paper: ov.paper,
    orientation: ov.orientation,
    binding: ov.two_sided ? "two-sided" : "one-sided",
    margin: `${ov.margin_inside_mm}mm,${ov.margin_outside_mm}mm,${ov.margin_top_mm}mm,${ov.margin_bottom_mm}mm`,
    font_size: ov.font_size_pt ? `${ov.font_size_pt}pt` : "",
  };
  if (ov.letter) {
    headerPayload.din5008_form = ov.din5008_form;
    headerPayload.din5008_fold_marks = ov.din5008_fold_marks ? "true" : "false";
    headerPayload.letter_profile = ov.letter.profile_id || "";
    headerPayload.letter_to = ov.letter.recipient || "";
    headerPayload.letter_date = ov.letter.date || "";
    headerPayload.letter_subject = ov.letter.subject || "";
    headerPayload.letter_your_ref = ov.letter.your_ref || "";
    headerPayload.letter_our_ref = ov.letter.our_ref || "";
    headerPayload.letter_attachments = ov.letter.attachments || "";
    headerPayload.letter_guide = ov.letter.show_window_guide ? "true" : "";
  }
  const nextText = upsertDocHeader(docText, headerPayload);
  editorView.dispatch({
    changes: { from: 0, to: editorView.state.doc.length, insert: nextText },
  });
  showToast("Layout als // @sm-Kopfzeile im Dokument gespeichert.");
}

function hasChapterChanges(beforeChapters, afterChapters) {
  if (!Array.isArray(beforeChapters) || !Array.isArray(afterChapters)) return false;
  if (beforeChapters.length !== afterChapters.length) return true;
  for (let i = 0; i < beforeChapters.length; i += 1) {
    if (
      beforeChapters[i]?.file !== afterChapters[i]?.file ||
      beforeChapters[i]?.content !== afterChapters[i]?.content
    ) {
      return true;
    }
  }
  return false;
}

async function fetchPreviewData({ scope, correctionMode }) {
  if (!isTauriRuntime()) {
    throw new Error("Die F5-Vorschau ist nur in der Desktop-App (Tauri) verfügbar.");
  }
  const preset = getSelectedPreset();
  if (!preset) {
    throw new Error("Kein Layout-Preset ausgewählt.");
  }

  const effectiveScope = scope === "book" && state.project ? "book" : "chapter";
  const docContent = editorView ? editorView.state.doc.toString() : "";
  const docLen = docContent.length;
  const cursorHead = editorView ? editorView.state.selection.main.head : 0;
  const cursorRatio = docLen > 0 ? Math.max(0, Math.min(1, cursorHead / docLen)) : 0;

  const overrides = {
    ...collectLayoutOverridesFromForm(),
    proof_mode: correctionMode ? "proof" : "clean",
    title:
      effectiveScope === "book" && state.project?.meta.title
        ? state.project.meta.title
        : state.fileName.replace(/\.typ$/i, ""),
  };

  let jobChapters = [];
  if (effectiveScope === "book" && state.project?.manifest_path) {
    const loadedChapters = await readProjectChapters(state.project.manifest_path);
    const activeNorm = state.filePath ? state.filePath.replace(/\\/g, "/").toLowerCase() : "";
    jobChapters = loadedChapters.map((ch) => {
      const chAbsNorm = ch.abs_path ? ch.abs_path.replace(/\\/g, "/").toLowerCase() : "";
      const isMatch = activeNorm && (chAbsNorm === activeNorm || activeNorm.endsWith(`/${ch.file.replace(/\\/g, "/").toLowerCase()}`));
      return {
        title: ch.title,
        file: ch.file,
        content: isMatch ? docContent : ch.content,
      };
    });
  } else {
    jobChapters = [
      {
        title: state.fileName.replace(/\.typ$/i, ""),
        file: "manuscript.typ",
        content: docContent,
      },
    ];
  }

  const origChapters = jobChapters.map((ch) => ({ file: ch.file, content: ch.content }));
  const job = await pluginHost.runBeforeCompile({
    scope: effectiveScope === "book" ? "project" : "current",
    presetId: preset.id,
    chapters: jobChapters,
    assets: {},
    overrides,
  });

  const hasAssets = job.assets && Object.keys(job.assets).length > 0;
  const hasChangedChapters = hasChapterChanges(origChapters, job.chapters);
  return renderPreviewSvgs({
    preset_id: preset.id,
    scope: effectiveScope,
    correction_mode: Boolean(correctionMode),
    project_path: state.project?.manifest_path || null,
    file_path: state.filePath || null,
    content: effectiveScope === "chapter" ? (job.chapters[0]?.content ?? docContent) : docContent,
    cursor_ratio: effectiveScope === "chapter" ? cursorRatio : null,
    staged_chapters:
      hasAssets || hasChangedChapters || effectiveScope === "book"
        ? job.chapters.map((ch) => ({ file: ch.file, content: ch.content }))
        : null,
    generated_assets: hasAssets ? job.assets : null,
    overrides: job.overrides || overrides,
  });
}

function formatBytesHuman(bytes) {
  if (!Number.isFinite(bytes) || bytes <= 0) return "0 B";
  if (bytes >= 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1).replace(".", ",")} MB`;
  if (bytes >= 1024) return `${Math.round(bytes / 1024)} KB`;
  return `${bytes} B`;
}

function setExportDrawerTab(tabId) {
  document.querySelectorAll("[data-exp-tab]").forEach((btn) => {
    const active = btn.dataset.expTab === tabId;
    btn.classList.toggle("is-active", active);
    btn.setAttribute("aria-selected", String(active));
  });
  for (const id of ["export", "import", "preflight"]) {
    const pane = document.getElementById(`exp-pane-${id}`);
    if (pane) pane.hidden = id !== tabId;
  }
  if (tabId === "preflight" && state.project?.manifest_path) {
    preflightPane?.render();
  }
}

function updateExportControlsUi() {
  const fmt = document.getElementById("export-format")?.value || "pdf";
  const scope = state.project ? document.getElementById("export-scope")?.value || "project" : "current";
  const gsProf = document.getElementById("opt-gs-profile")?.value || "standard";
  const pdfOpts = document.getElementById("export-pdf-opts");
  const pandocOpts = document.getElementById("export-pandoc-opts");
  const pdfxBox = document.getElementById("opt-pdfx-box");
  const expBtn = document.getElementById("btn-export-pdf");

  if (pdfOpts) pdfOpts.hidden = fmt !== "pdf";
  if (pandocOpts) pandocOpts.hidden = fmt === "pdf" || fmt !== "docx";
  if (pdfxBox) pdfxBox.hidden = !(fmt === "pdf" && (gsProf === "pdfx3" || gsProf === "pdfx4"));

  const gsSel = document.getElementById("opt-gs-profile");
  if (gsSel) {
    const hasGs = Boolean(externalToolsStatus.ghostscript?.found);
    for (const opt of gsSel.options) {
      opt.disabled = opt.value !== "standard" && !hasGs;
    }
    if (!hasGs && gsSel.value !== "standard") gsSel.value = "standard";
  }

  const fmtSel = document.getElementById("export-format");
  if (fmtSel) {
    const hasPandoc = Boolean(externalToolsStatus.pandoc?.found);
    for (const opt of fmtSel.options) {
      opt.disabled = opt.value !== "pdf" && !hasPandoc;
    }
    if (!hasPandoc && fmtSel.value !== "pdf") fmtSel.value = "pdf";
  }

  if (expBtn && !expBtn.disabled) {
    const fmtLabel = fmt.toUpperCase();
    expBtn.textContent =
      scope === "chapters_batch"
        ? `Kapitelweise als ${fmtLabel} exportieren…`
        : `Als ${fmtLabel} exportieren…`;
  }
}

async function refreshExternalToolsAndIcc() {
  if (!isTauriRuntime()) return;
  try {
    const [status, savedTools, iccs] = await Promise.all([
      detectExternalTools(),
      getToolsSettings(),
      listIccProfiles(state.project?.root_dir || null),
    ]);
    externalToolsStatus = status;

    const gsBadge = document.getElementById("tool-badge-gs");
    if (gsBadge) {
      gsBadge.classList.toggle("is-ok", status.ghostscript.found);
      gsBadge.classList.toggle("is-missing", !status.ghostscript.found);
      gsBadge.textContent = status.ghostscript.found
        ? `GS ${status.ghostscript.version || "OK"}`
        : "GS: fehlt";
      gsBadge.title = status.ghostscript.found
        ? `Ghostscript gefunden (${status.ghostscript.path})`
        : "Optional: Ghostscript für /ebook, PDF/X & PDF/A";
    }
    const pBadge = document.getElementById("tool-badge-pandoc");
    if (pBadge) {
      pBadge.classList.toggle("is-ok", status.pandoc.found);
      pBadge.classList.toggle("is-missing", !status.pandoc.found);
      pBadge.textContent = status.pandoc.found
        ? `Pandoc ${status.pandoc.version || "OK"}`
        : "Pandoc: fehlt";
      pBadge.title = status.pandoc.found
        ? `Pandoc gefunden (${status.pandoc.path})`
        : "Optional: Pandoc für DOCX/EPUB/ODT/HTML";
    }
    const gsInput = document.getElementById("tool-path-gs");
    if (gsInput && !gsInput.matches(":focus")) gsInput.value = savedTools.ghostscript_path || "";
    const pInput = document.getElementById("tool-path-pandoc");
    if (pInput && !pInput.matches(":focus")) pInput.value = savedTools.pandoc_path || "";

    const iccSel = document.getElementById("opt-icc-profile");
    if (iccSel) {
      const prev = iccSel.value;
      iccSel.innerHTML = '<option value="">(Standard / keines installiert)</option>';
      for (const icc of iccs || []) {
        const opt = document.createElement("option");
        opt.value = icc.path;
        opt.textContent = `${icc.name} (${icc.source === "project" ? "Projekt" : "Nutzer"})`;
        iccSel.append(opt);
      }
      if (prev && [...iccSel.options].some((o) => o.value === prev)) iccSel.value = prev;
    }
    updateExportControlsUi();
  } catch {
    // optional
  }
}

async function handleImportDocument() {
  if (!isTauriRuntime()) {
    showToast("Dokument-Import ist nur in der Desktop-App verfügbar.", true);
    return;
  }
  const sourcePath = await pickImportFile();
  if (!sourcePath) return;
  const targetMode = document.getElementById("import-target-mode")?.value || "project_chapter";
  const projDir = targetMode === "project_chapter" && state.project?.root_dir ? state.project.root_dir : null;
  try {
    const res = await importExternalDocument(sourcePath, projDir);
    const stem = sourcePath.split(/[\\/]/).pop().replace(/\.[^.]+$/, "") || "Import";
    if (targetMode === "project_chapter" && state.project?.manifest_path) {
      const updated = await addChapter(state.project.manifest_path, stem);
      state.project = updated;
      renderChapterList();
      const added = updated.chapters[updated.chapters.length - 1];
      if (added) {
        await saveManuscriptFile(added.path, res.typst_content);
        await handleOpenSpecificFile(added.path, { checkDirty: false });
      }
    } else {
      if (!(await confirmDiscardOrSave())) return;
      state.filePath = null;
      state.fileDir = null;
      state.fileName = `${stem}.typ`;
      state.dirty = true;
      setEditorDocument(res.typst_content);
      updateDocIndicator();
    }
    const imgNote = res.extracted_images?.length ? ` · ${res.extracted_images.length} Bild(er)` : "";
    showToast(`Importiert (${res.source_format}${res.used_pandoc ? ", Pandoc" : ""}${imgNote}).`);
    importAssistantModal?.open();
  } catch (err) {
    showToast(`Import fehlgeschlagen: ${err}`, true);
  }
}

async function handleExportPdf() {
  if (!isTauriRuntime()) {
    showToast("Export ist nur in der Desktop-App (Tauri) verfügbar.", true);
    return;
  }

  const format = document.getElementById("export-format")?.value || "pdf";
  const includeFrontmatter = document.getElementById("opt-include-frontmatter")?.checked !== false;
  const scope = state.project ? document.getElementById("export-scope").value : "current";
  const gsProfile = document.getElementById("opt-gs-profile")?.value || "standard";
  const iccProfilePath = document.getElementById("opt-icc-profile")?.value || null;
  const proofMode = document.getElementById("opt-proof-mode")?.value === "proof";
  const preset = getSelectedPreset();

  const btn = document.getElementById("btn-export-pdf");
  const baseName =
    scope === "project" && state.project?.meta.title
      ? state.project.meta.title.replace(/[^\p{L}\p{N}_-]+/gu, "_")
      : state.fileName.replace(/\.typ$/i, "");

  // Pandoc-Export (DOCX / EPUB / ODT / HTML)
  if (format !== "pdf") {
    let outputPath = "";
    let batchDir = null;
    if (scope === "chapters_batch") {
      batchDir = await pickBatchDir();
      if (!batchDir) return;
      outputPath = batchDir;
    } else {
      outputPath = await pickSaveFormat(`${baseName}.${format}`, format);
      if (!outputPath) return;
    }
    btn.disabled = true;
    btn.textContent = "Exportiere…";
    try {
      const currentText = editorView?.state.doc.toString() || "";
      let jobChapters = [];
      if ((scope === "project" || scope === "chapters_batch") && state.project?.manifest_path) {
        const loadedChapters = await readProjectChapters(state.project.manifest_path);
        jobChapters = loadedChapters.map((ch) => ({
          title: ch.title,
          file: ch.file,
          content: ch.content,
        }));
      } else {
        jobChapters = [
          {
            title: state.fileName.replace(/\.typ$/i, ""),
            file: "manuscript.typ",
            content: currentText,
          },
        ];
      }
      const origChapters = jobChapters.map((ch) => ({ file: ch.file, content: ch.content }));
      const job = await pluginHost.runBeforeCompile({
        scope: scope === "current" ? "current" : "project",
        presetId: preset?.id || "",
        format,
        chapters: jobChapters,
        assets: {},
        overrides: collectLayoutOverridesFromForm(),
      });
      const hasAssets = job.assets && Object.keys(job.assets).length > 0;
      const hasChangedChapters = hasChapterChanges(origChapters, job.chapters);

      const res = await exportPandoc({
        format,
        scope,
        output_path: outputPath,
        batch_dir: batchDir,
        project_path: state.project?.manifest_path || null,
        file_path: state.filePath || null,
        content:
          scope === "current" ? (job.chapters[0]?.content ?? currentText) : null,
        staged_chapters:
          hasAssets || hasChangedChapters
            ? job.chapters.map((ch) => ({ file: ch.file, content: ch.content }))
            : null,
        generated_assets: hasAssets ? job.assets : null,
        include_frontmatter: includeFrontmatter,
        proof_mode: proofMode,
        reference_doc: document.getElementById("opt-ref-doc")?.value?.trim() || null,
        cover_image: null,
      });
      const label =
        scope === "chapters_batch"
          ? `${res.output_files.length} ${format.toUpperCase()}-Datei(en) erstellt.`
          : `${format.toUpperCase()} erstellt (${formatBytesHuman(res.output_bytes)}).`;
      showToast(label);
    } catch (err) {
      showToast(`Export fehlgeschlagen: ${err}`, true);
    } finally {
      btn.disabled = false;
      updateExportControlsUi();
    }
    return;
  }

  if (!preset) {
    showToast("Kein Layout-Preset ausgewählt.", true);
    return;
  }

  let outputPdf = "";
  let batchDir = null;
  if (scope === "chapters_batch") {
    batchDir = await pickBatchDir();
    if (!batchDir) return;
    outputPdf = batchDir;
  } else {
    outputPdf = await pickSavePdf(`${baseName}_${preset.id}.pdf`);
    if (!outputPdf) return;
  }

  btn.disabled = true;
  btn.textContent = "Exportiere…";

  try {
    const overrides = {
      ...collectLayoutOverridesFromForm(),
      title:
        scope === "project" ? state.project?.meta.title : state.fileName.replace(/\.typ$/i, ""),
    };

    let jobChapters = [];
    if (scope === "project" && state.project?.manifest_path) {
      const loadedChapters = await readProjectChapters(state.project.manifest_path);
      jobChapters = loadedChapters.map((ch) => ({
        title: ch.title,
        file: ch.file,
        content: ch.content,
      }));
    } else if (scope === "current") {
      jobChapters = [
        {
          title: state.fileName.replace(/\.typ$/i, ""),
          file: "manuscript.typ",
          content: editorView.state.doc.toString(),
        },
      ];
    }

    const origChapters = jobChapters.map((ch) => ({ file: ch.file, content: ch.content }));
    const job =
      scope === "chapters_batch"
        ? { chapters: [], assets: {}, overrides }
        : await pluginHost.runBeforeCompile({
            scope: scope === "project" ? "project" : "current",
            presetId: preset.id,
            chapters: jobChapters,
            assets: {},
            overrides,
          });

    const hasAssets = job.assets && Object.keys(job.assets).length > 0;
    const hasChangedChapters =
      scope !== "chapters_batch" && hasChapterChanges(origChapters, job.chapters);
    const request = {
      preset_id: preset.id,
      output_pdf: outputPdf,
      scope,
      project_path: state.project?.manifest_path || null,
      file_path: scope === "current" ? state.filePath : null,
      content: scope === "current" ? job.chapters[0]?.content ?? "" : null,
      staged_chapters:
        hasAssets || hasChangedChapters
          ? job.chapters.map((ch) => ({ file: ch.file, content: ch.content }))
          : null,
      generated_assets: hasAssets ? job.assets : null,
      overrides: job.overrides || overrides,
      include_frontmatter: includeFrontmatter,
      batch_dir: batchDir,
      gs_profile: gsProfile,
      icc_profile_path: iccProfilePath,
    };

    const res = await exportPdf(request);
    if (scope === "chapters_batch") {
      const savings =
        gsProfile !== "standard" && res.input_bytes && res.output_bytes
          ? ` — ${formatBytesHuman(res.output_bytes)} (vorher ${formatBytesHuman(res.input_bytes)})`
          : "";
      showToast(`${res.output_files.length} Kapitel-PDFs erstellt${savings}.`);
    } else {
      const outName = res.output_pdf.split(/[\\/]/).pop() || res.output_pdf;
      const savings =
        gsProfile !== "standard" && res.input_bytes && res.output_bytes
          ? `: ${formatBytesHuman(res.output_bytes)} (vorher ${formatBytesHuman(res.input_bytes)})`
          : `: ${outName}`;
      if (res.warnings && res.warnings.length > 0) {
        showToast(`PDF erstellt${savings} — ${res.warnings.length} Hinweis(e).`);
      } else {
        showToast(`PDF erstellt${savings}`);
      }
      const openAfter = document.getElementById("opt-open-after-export")?.checked;
      if (openAfter && res.output_pdf) {
        openExportedPdf(res.output_pdf).catch(() => {});
      }
    }
  } catch (err) {
    showToast(`Export fehlgeschlagen: ${err}`, true);
  } finally {
    btn.disabled = false;
    updateExportControlsUi();
  }
}

async function loadInitialPresets() {
  if (!isTauriRuntime()) {
    state.presets = [
      {
        id: "taschenbuch",
        name: "Taschenbuch (120×190 mm)",
        description: "Browser-Vorschau ohne Tauri-Backend.",
        page: { two_sided: true },
        typography: { font_size_pt: 10.5, justify: true },
        structure: { chapter_start: "right" },
        headers: { header_mode: "section" },
      },
      {
        id: "artikel_a4",
        name: "Artikel (DIN A4)",
        description: "Browser-Vorschau ohne Tauri-Backend.",
        page: { two_sided: false },
        typography: { font_size_pt: 11.0, justify: true },
        structure: { chapter_start: "flow" },
        headers: { header_mode: "none" },
      },
    ];
    populatePresetSelect();
    return;
  }

  try {
    state.presets = await listPresets();
    populatePresetSelect();
  } catch (err) {
    showToast(`Presets konnten nicht geladen werden: ${err}`, true);
  }
}

function registerCoreCommands() {
  pluginHost.registerCoreCommand({
    id: "format.heading1",
    title: "Format: Überschrift 1 (= )",
    run: () => {
      if (!editorView) return;
      const line = editorView.state.doc.lineAt(editorView.state.selection.main.from);
      if (line.text.startsWith("= ")) {
        editorView.dispatch({ changes: { from: line.from, to: line.from + 2, insert: "" } });
      } else {
        editorView.dispatch({ changes: { from: line.from, to: line.from, insert: "= " } });
      }
      editorView.focus();
    },
  });
  pluginHost.registerCoreCommand({
    id: "format.bold",
    title: "Format: Fett (*…*)",
    shortcut: "Mod-B",
    run: () => {
      if (editorView) {
        toggleInlineWrap(editorView, "*");
        editorView.focus();
      }
    },
  });
  pluginHost.registerCoreCommand({
    id: "format.italic",
    title: "Format: Kursiv (_…_)",
    shortcut: "Mod-I",
    run: () => {
      if (editorView) {
        toggleInlineWrap(editorView, "_");
        editorView.focus();
      }
    },
  });
  pluginHost.registerCoreCommand({ id: "core.openPalette", title: "Befehlspalette öffnen", shortcut: "Mod-K", run: () => palette?.toggle() });
  pluginHost.registerCoreCommand({ id: "core.toggleGhostwriter", title: "Hybrid-Ghostwriter umschalten", shortcut: "Mod-P", run: toggleGhostwriter });
  pluginHost.registerCoreCommand({ id: "core.openHelp", title: "Hilfe, Kürzel & Handbuch öffnen", shortcut: "F1", run: () => helpModal?.toggle() });
  pluginHost.registerCoreCommand({ id: "core.openThemeStudio", title: "Theme-Studio öffnen…", run: () => themeStudioModal?.open() });
  pluginHost.registerCoreCommand({ id: "core.openAbout", title: "Über Schreibmaschine RS…", run: () => aboutModal?.open() });
  pluginHost.registerCoreCommand({ id: "core.openStandaloneCook", title: "Einzelrezept (.cook) öffnen…", run: () => handleOpenStandaloneCook() });
  pluginHost.registerCoreCommand({ id: "core.openBlindtextWorkshop", title: "Blindtext-Werkstatt öffnen", run: () => { drawers.open("workshops"); workshopsDrawer?.setTab("blindtext"); } });
  pluginHost.registerCoreCommand({ id: "core.blindtextLorem", title: "Blindtext einfügen: Lorem Ipsum", run: () => insertBlockSnippet(blindtextStore?.get("lorem")?.text || BLINDTEXT_LOREM) });
  pluginHost.registerCoreCommand({ id: "core.blindtextGerman", title: "Blindtext einfügen: Deutscher Fließtext", run: () => insertBlockSnippet(blindtextStore?.get("german")?.text || BLINDTEXT_GERMAN) });
  pluginHost.registerCoreCommand({ id: "core.blindtextTypst", title: "Blindtext einfügen: Prosa-Typst-Muster", run: () => insertBlockSnippet(blindtextStore?.get("typst")?.text || BLINDTEXT_PROSA_TYPST) });
  pluginHost.registerCoreCommand({ id: "core.newFile", title: "Neues Dokument", run: handleNewFile });
  pluginHost.registerCoreCommand({ id: "core.newProject", title: "Neues Projekt anlegen…", run: handleNewProject });
  pluginHost.registerCoreCommand({ id: "core.openFile", title: "Datei öffnen…", shortcut: "Mod-O", run: handleOpenFile });
  pluginHost.registerCoreCommand({ id: "core.openProject", title: "Projekt öffnen…", run: handleOpenProject });
  pluginHost.registerCoreCommand({ id: "core.resources", title: "Ressourcen verwalten…", run: () => resourcesModal?.open() });
  pluginHost.registerCoreCommand({ id: "core.snapshots", title: "Snapshots / Versionen…", run: () => snapshotsModal?.open() });
  pluginHost.registerCoreCommand({ id: "core.projectSearch", title: "Projektweit suchen & ersetzen", shortcut: "Mod-Shift-H", run: () => projectSearchModal?.open() });
  pluginHost.registerCoreCommand({ id: "core.exportProjectZip", title: "Projekt als .zip exportieren…", run: handleExportProjectZip });
  pluginHost.registerCoreCommand({ id: "core.importProjectZip", title: "Projekt aus .zip importieren…", run: handleImportProjectZip });
  pluginHost.registerCoreCommand({ id: "core.addChapter", title: "Kapitel hinzufügen…", run: handleAddChapter });
  pluginHost.registerCoreCommand({ id: "core.saveFile", title: "Speichern", shortcut: "Mod-S", run: handleSaveFile });
  pluginHost.registerCoreCommand({ id: "core.find", title: "Suchen", shortcut: "Mod-F", run: () => findBar?.open({ withReplace: false }) });
  pluginHost.registerCoreCommand({ id: "core.replace", title: "Suchen & Ersetzen", shortcut: "Mod-H", run: () => findBar?.open({ withReplace: true }) });
  pluginHost.registerCoreCommand({ id: "core.openNotes", title: "Notizkasten öffnen", run: () => drawers.open("notes") });
  pluginHost.registerCoreCommand({ id: "core.openSources", title: "Quellen-Werkstatt öffnen", run: () => drawers.open("sources") });
  pluginHost.registerCoreCommand({ id: "core.newSource", title: "Quelle anlegen (BibTeX)", run: () => sourcesEditorModal?.open({ entry: null, isNew: true, existingKeys: (sourcesDrawer?.getEntries() || []).map((e) => e.key) }) });
  pluginHost.registerCoreCommand({ id: "core.bibAssistant", title: "Literaturliste & Fußnoten → BibTeX", run: () => bibAssistantModal?.open() });
  pluginHost.registerCoreCommand({ id: "core.newTaxoCard", title: "TaxoLang: Neuen Zettel anlegen", run: () => taxoEditorModal?.open({ card: {}, profile: taxoDrawer?.getProfile(), cards: taxoDrawer?.getCards() || [], isNewCard: true }) });
  pluginHost.registerCoreCommand({ id: "core.insertAnker", title: "TaxoLang: Anker einfügen (#anker)", run: () => insertAtCursor(editorView, '#anker("")') });
  pluginHost.registerCoreCommand({ id: "core.insertInfobox", title: "TaxoLang: Infobox einfügen (#infobox)", run: () => insertBlockSnippet('#infobox(titel: "Hinweis")[\n  \n]') });
  pluginHost.registerCoreCommand({ id: "core.openWorkshops", title: "Werkstätten öffnen", run: () => drawers.open("workshops") });
  pluginHost.registerCoreCommand({ id: "core.openLektorat", title: "Lektorat öffnen", run: () => lektoratDrawer?.openTab("spell") });
  pluginHost.registerCoreCommand({ id: "core.openMicrotypography", title: "Lektorat: Mikrotypografie prüfen", run: () => lektoratDrawer?.openTab("microtypo") });
  pluginHost.registerCoreCommand({ id: "core.openCorrection", title: "Lektorat: Korrekturmarkierungen", run: () => lektoratDrawer?.openTab("correction") });
  pluginHost.registerCoreCommand({ id: "core.openStyle", title: "Lektorat: Stil & Synonyme", run: () => lektoratDrawer?.openTab("style") });
  pluginHost.registerCoreCommand({ id: "core.openCommas", title: "Lektorat: Kommavorschläge (80/20)", run: () => lektoratDrawer?.openTab("microtypo") });
  pluginHost.registerCoreCommand({ id: "core.openQuotes", title: "Lektorat: Zitate & Belege", run: () => lektoratDrawer?.openTab("quotes") });
  pluginHost.registerCoreCommand({ id: "core.openDiagramWorkshop", title: "Diagramm-Werkstatt öffnen…", run: () => diagramModal?.open({}) });
  pluginHost.registerCoreCommand({ id: "core.openTableWorkshop", title: "Tabellen-Werkstatt öffnen…", run: () => tableModal?.open({}) });
  pluginHost.registerCoreCommand({ id: "core.openRecipeInsertModal", title: "Rezept einfügen / gestalten…", run: () => recipeInsertModal?.open({}) });
  pluginHost.registerCoreCommand({ id: "core.openFormulaWorkshop", title: "Formel-Werkstatt öffnen", run: () => workshopsDrawer?.openFormulaEditor(null, null) });
  pluginHost.registerCoreCommand({ id: "core.insertImage", title: "Bild einfügen…", shortcut: "Mod-Alt-B", run: handleInsertImage });
  pluginHost.registerCoreCommand({ id: "core.insertImageRow", title: "Bild-Reihe einfügen…", run: handleInsertImageRow });
  pluginHost.registerCoreCommand({ id: "core.insertVollbild", title: "Vollbild einfügen (#vollbild)…", run: () => handleInsertVollbild({}) });
  pluginHost.registerCoreCommand({ id: "core.insertVakat", title: "Vakatseite einfügen (#vakat)", run: handleInsertVakat });
  pluginHost.registerCoreCommand({ id: "core.insertTwoColumns", title: "Zweispaltigen Abschnitt einfügen", run: () => handleInsertTwoColumns({ withLine: false }) });
  pluginHost.registerCoreCommand({ id: "core.insertColumnBreak", title: "Spaltenumbruch einfügen (#spaltenumbruch)", run: handleInsertColumnBreak });
  pluginHost.registerCoreCommand({ id: "core.togglePreview", title: "Papier-Lesevorschau (F5)", shortcut: "F5", run: () => previewOverlay?.toggle() });
  pluginHost.registerCoreCommand({ id: "core.openLighttable", title: "Buch-Leuchttisch öffnen (F5)", run: () => previewOverlay?.open({ mode: "lighttable", scope: state.project ? "book" : "chapter" }) });
  pluginHost.registerCoreCommand({ id: "core.insertTable", title: "Tabelle einfügen…", run: handleInsertTable });
  pluginHost.registerCoreCommand({ id: "core.linkCsv", title: "CSV/TSV-Tabelle verknüpfen…", run: handleLinkCsv });
  pluginHost.registerCoreCommand({ id: "core.insertFootnote", title: "Fußnote einfügen (#footnote[...])", run: handleInsertFootnote });
  pluginHost.registerCoreCommand({ id: "core.toggleFootnoteApparatus", title: "Fußnoten-Apparat ein-/ausblenden", shortcut: "Mod-Alt-F", run: () => footnoteApparatus?.toggle() });
  pluginHost.registerCoreCommand({ id: "core.insertRegister", title: "Als Registereintrag auszeichnen (#reg)", shortcut: "Mod-Alt-R", run: handleInsertRegisterEntry });
  pluginHost.registerCoreCommand({ id: "core.insertNoIndent", title: "Abschnitt ohne Einzug (#ohne-einzug[...])", run: () => insertBlockSnippet("#ohne-einzug[\n  \n]") });
  pluginHost.registerCoreCommand({ id: "core.insertIndent", title: "Eingerückter Block (#einzug[...])", run: () => insertAtCursor(editorView, "#einzug[]") });
  pluginHost.registerCoreCommand({ id: "core.insertHalfBlank", title: "Halbe Leerzeile einfügen (#v(0.5em))", shortcut: "Mod-Alt-Enter", run: () => insertBlankLineFromCommand("0.5em") });
  pluginHost.registerCoreCommand({ id: "core.insertFullBlank", title: "Ganze Leerzeile einfügen (#v(1em))", shortcut: "Mod-Shift-Enter", run: () => insertBlankLineFromCommand("1em") });
  pluginHost.registerCoreCommand({ id: "core.insertNbsp", title: "Festes Leerzeichen einfügen", shortcut: "Mod-Shift-Space", run: () => insertAtCursor(editorView, getTypographyChars().nbsp) });
  pluginHost.registerCoreCommand({ id: "core.insertNarrowNbsp", title: "Schmales festes Leerzeichen einfügen", shortcut: "Mod-Alt-Space", run: () => insertAtCursor(editorView, getTypographyChars().narrowNbsp) });
  pluginHost.registerCoreCommand({ id: "core.insertSoftHyphen", title: "Bedingten Trenner einfügen", shortcut: "Mod--", run: () => insertAtCursor(editorView, getTypographyChars().softHyphen) });
  pluginHost.registerCoreCommand({ id: "core.toggleInvisibleChars", title: "Unsichtbare Typografie-Zeichen ein-/ausblenden", run: toggleInvisibleChars });
  pluginHost.registerCoreCommand({ id: "core.exportPdf", title: "Als PDF exportieren…", run: handleExportPdf });
  pluginHost.registerCoreCommand({ id: "core.importDocument", title: "Dokument importieren (.docx/.odt/.html/.md/.dj)…", run: handleImportDocument });
  pluginHost.registerCoreCommand({ id: "core.openImportAssistant", title: "Import-Struktur-Assistent öffnen…", run: () => importAssistantModal?.open() });
  pluginHost.registerCoreCommand({ id: "core.openVectorizeModal", title: "Vektor-Werkstatt (SVG) öffnen…", run: () => vectorizeModal?.open() });
  pluginHost.registerCoreCommand({ id: "core.openLetterHeader", title: "Briefkopf bearbeiten (DIN 5008)", run: () => { drawers.open("export"); setExportDrawerTab("export"); document.getElementById("opt-din5008-box")?.scrollIntoView({ behavior: "smooth", block: "center" }); } });
  pluginHost.registerCoreCommand({ id: "core.openLetterProfiles", title: "Absender-Profile verwalten (brief_profile.toml)…", run: () => letterProfileModal?.open(letterPane?.collectLetterMeta().profile_id || "") });
  pluginHost.registerCoreCommand({ id: "core.extractWordTemplate", title: "Word-Briefvorlage (.dotx/.docx) extrahieren…", run: () => letterPane?.runWordExtract() });
  pluginHost.registerCoreCommand({ id: "core.openLetterBlindtextPreview", title: "Brief-Sichtprobe mit Blindtext (F5)", run: () => letterPane?.openBlindtextForPreset() });
  pluginHost.registerCoreCommand({ id: "core.newRecipe", title: "Neues Rezept anlegen (.cook)…", run: () => handleCreateRecipe() });
  pluginHost.registerCoreCommand({ id: "core.toggleDictation", title: "Diktat starten / stoppen", shortcut: "Mod-Shift-D", run: () => dictationDrawer?.toggle() });
  pluginHost.registerCoreCommand({ id: "core.openDictation", title: "Diktat-Werkbank öffnen", run: () => drawers.open("dictation") });
  pluginHost.registerCoreCommand({ id: "core.transcribeAudio", title: "Audio-Datei offline transkribieren…", run: () => { drawers.open("dictation"); dictationDrawer?.pickAndTranscribe(); } });
  pluginHost.registerCoreCommand({ id: "core.runPreflight", title: "Druck-Preflight starten", run: () => { drawers.open("export"); setExportDrawerTab("preflight"); preflightPane?.run(); } });
  pluginHost.registerCoreCommand({ id: "core.createPrintPackage", title: "Druckpaket verpacken (.zip)…", run: () => preflightPane?.packageProject() });
  pluginHost.registerCoreCommand({ id: "core.openEditorialDiff", title: "Redaktions-Diff öffnen…", run: () => diffModal?.open() });
  pluginHost.registerCoreCommand({ id: "core.toggleFocus", title: "Fokus-Modus umschalten", shortcut: "F8", run: toggleFocusMode });
  pluginHost.registerCoreCommand({ id: "core.toggleTypewriter", title: "Schreibmaschinen-Modus (Zeile zentrieren)", shortcut: "F9", run: toggleTypewriterMode });
  pluginHost.registerCoreCommand({ id: "core.toggleAtmosphere", title: "Atmosphäre-Effekte (Ton & Mechanik) ein/aus", shortcut: "Mod-Alt-A", run: toggleMasterAtmosphere });
  pluginHost.registerCoreCommand({
    id: "core.toggleSpotlight",
    title: "Absatz-Spotlight umschalten",
    run: () => {
      state.ui.paragraph_spotlight = !state.ui.paragraph_spotlight;
      persistUiSettings(false);
      showToast(state.ui.paragraph_spotlight ? "Absatz-Spotlight aktiv" : "Absatz-Spotlight beendet");
    },
  });
  pluginHost.registerCoreCommand({
    id: "core.toggleReducedEffects",
    title: "Reduzierte UI-Effekte umschalten",
    run: () => {
      state.ui.reduced_effects = !state.ui.reduced_effects;
      persistUiSettings(false);
      showToast(state.ui.reduced_effects ? "Reduzierte UI-Effekte aktiv" : "UI-Effekte wieder aktiv");
    },
  });
  pluginHost.registerCoreCommand({
    id: "core.toggleCustomTitlebar",
    title: "Eigene Titelleiste ein-/ausschalten",
    run: () => {
      state.ui.custom_titlebar = !state.ui.custom_titlebar;
      persistUiSettings(false);
    },
  });
  pluginHost.registerCoreCommand({ id: "core.openAtmosphere", title: "Atmosphäre & Sound öffnen", run: () => drawers.open("atmosphere") });
  pluginHost.registerCoreCommand({ id: "core.openPlugins", title: "Plugins verwalten", run: () => drawers.open("plugins") });
  pluginHost.registerCoreCommand({
    id: "core.reloadPlugins",
    title: "Plugins neu laden",
    run: async () => {
      await reloadPlugins();
      showToast("Plugins neu geladen.");
    },
  });
}

function registerThemeCommands() {
  for (const theme of state.themes) {
    pluginHost.registerCoreCommand({
      id: `theme.${theme.id}`,
      title: `Theme: ${theme.name}`,
      source: "Theme",
      run: () => applyThemeById(theme.id, true),
    });
  }
}

function bindAtmosphereControls() {
  document.getElementById("atmo-master").addEventListener("change", (e) => {
    state.atmosphere.master_enabled = e.target.checked;
    persistAtmosphere(false);
  });
  document.getElementById("atmo-sound-enabled").addEventListener("change", (e) => {
    state.atmosphere.sound_enabled = e.target.checked;
    persistAtmosphere(false);
  });
  document.getElementById("atmo-profile").addEventListener("change", (e) => {
    state.atmosphere.sound_profile = e.target.value;
    persistAtmosphere(false);
  });
  document.getElementById("atmo-btn-preview").addEventListener("click", () => {
    if (isTauriRuntime()) {
      audioTriggerKey("char").catch(() => {});
      setTimeout(() => audioTriggerKey("bell").catch(() => {}), 260);
    }
    mechanics?.triggerKey({ kind: "char" });
  });
  document.getElementById("atmo-volume").addEventListener("input", (e) => {
    state.atmosphere.volume = parseFloat(e.target.value);
    persistAtmosphere(true);
  });
  document.getElementById("atmo-ambience-enabled").addEventListener("change", (e) => {
    state.atmosphere.ambience_enabled = e.target.checked;
    persistAtmosphere(false);
  });
  document.getElementById("atmo-ambience-preset").addEventListener("change", (e) => {
    state.atmosphere.ambience_preset = e.target.value;
    persistAtmosphere(false);
  });
  document.getElementById("atmo-ambience-volume").addEventListener("input", (e) => {
    state.atmosphere.ambience_volume = parseFloat(e.target.value);
    persistAtmosphere(true);
  });
  document.getElementById("atmo-ruler-visible").addEventListener("change", (e) => {
    state.atmosphere.ruler_visible = e.target.checked;
    persistAtmosphere(false);
  });
  document.getElementById("atmo-ruler-style").addEventListener("change", (e) => {
    state.atmosphere.ruler_style = e.target.value;
    persistAtmosphere(false);
  });
  document.getElementById("atmo-bell-enabled").addEventListener("change", (e) => {
    state.atmosphere.bell_enabled = e.target.checked;
    persistAtmosphere(false);
  });
  document.getElementById("atmo-bell-col").addEventListener("change", (e) => {
    const val = Math.max(50, Math.min(80, parseInt(e.target.value, 10) || 72));
    state.atmosphere.bell_column = val;
    persistAtmosphere(false);
  });
  document.getElementById("atmo-mechanics").addEventListener("change", (e) => {
    state.atmosphere.mechanics_enabled = e.target.checked;
    persistAtmosphere(false);
  });
  document.getElementById("atmo-recoil").addEventListener("change", (e) => {
    state.atmosphere.recoil_enabled = e.target.checked;
    persistAtmosphere(false);
    playUiClick();
  });
  document.getElementById("atmo-desk-decor")?.addEventListener("change", (e) => {
    state.atmosphere.desk_decor_enabled = e.target.checked;
    persistAtmosphere(false);
    playUiClick();
  });
  document.getElementById("atmo-ui-clicks")?.addEventListener("change", (e) => {
    state.atmosphere.ui_clicks_enabled = e.target.checked;
    persistAtmosphere(false);
    if (e.target.checked) playUiClick();
  });
  document.getElementById("atmo-focus-mode").addEventListener("change", (e) => {
    state.atmosphere.focus_mode = e.target.checked;
    persistAtmosphere(false);
  });
  document.getElementById("atmo-typewriter-mode").addEventListener("change", (e) => {
    state.atmosphere.typewriter_mode = e.target.checked;
    persistAtmosphere(false);
    if (state.atmosphere.typewriter_mode) {
      centerActiveLineInDesk(editorView?.state.selection.main.head ?? 0);
    }
  });
}

async function setupNativeDragDrop() {
  if (!isTauriRuntime()) return;
  const overlay = document.getElementById("drop-overlay");
  try {
    await getCurrentWebview().onDragDropEvent((event) => {
      const { type, paths } = event.payload;
      if (type === "enter" || type === "over") overlay.hidden = false;
      else if (type === "leave") overlay.hidden = true;
      else if (type === "drop") {
        overlay.hidden = true;
        handleDroppedPaths(paths);
      }
    });
  } catch (err) {
    showToast(`Drag-&-Drop konnte nicht initialisiert werden: ${err}`, true);
  }
}

async function init() {
  if (isTauriRuntime()) {
    try {
      const [assetUrl, themeUrl] = await Promise.all([
        getAssetBaseUrl(),
        getThemeBaseUrl(),
      ]);
      state.assetBaseUrl = assetUrl;
      state.themeBaseUrl = themeUrl;
    } catch {
      state.assetBaseUrl = "";
      state.themeBaseUrl = "";
    }
  }

  promptModal = setupPromptModal();

  deskDecor = setupDeskDecor(document.getElementById("desk"));

  mechanics = createMechanicsEngine(
    document.getElementById("mechanics-canvas"),
    document.getElementById("paper"),
  );

  ruler = setupRuler(document.getElementById("paper-ruler"), {
    onBell: () => {
      if (isTauriRuntime() && state.atmosphere.master_enabled && state.atmosphere.bell_enabled) {
        audioTriggerKey("bell").catch(() => {});
      }
    },
    getCommands: () => pluginHost?.listAllCommands() || [],
    onSaveButtons: (buttons) => {
      if (!isTauriRuntime()) return;
      saveRulerButtons(buttons).catch((err) => {
        showToast(`Lineal-Knöpfe nicht gespeichert: ${err}`, true);
      });
    },
    onUiClick: playUiClick,
  });

  blockWidgetRegistry = createBlockWidgetRegistry(() => {
    refreshEditorBlockWidgets(editorView);
  });

  csvModal = setupCsvModal({
    readCsvFullFn: readCsvFull,
    writeCsvFullFn: writeCsvFull,
    notify: showToast,
    onSaved: () => refreshInteractiveCards(editorView),
  });

  const getMathColor = () => {
    const cssColor = getComputedStyle(document.getElementById("paper") || document.body).color;
    const rgb = cssColor.match(/\d+/g);
    if (rgb && rgb.length >= 3) {
      const hex = (n) => Math.max(0, Math.min(255, Number(n))).toString(16).padStart(2, "0");
      return `#${hex(rgb[0])}${hex(rgb[1])}${hex(rgb[2])}`;
    }
    return state.activeThemeId === "nacht" ? "#e5e7eb" : "#1c1917";
  };

  tableModal = setupTableModal({
    onInsertNew: (typst) => insertBlockSnippet(typst),
    notify: showToast,
  });

  diagramModal = setupDiagramModal({
    getProjectDir: getActiveProjectDir,
    listProjectDataFiles: (dir) => (isTauriRuntime() ? listProjectDataFiles(dir) : Promise.resolve([])),
    readCsvFull: (dir, relPath) => (isTauriRuntime() ? readCsvFull(dir, relPath) : Promise.resolve(null)),
    onInsertNew: (payload) => {
      if (payload && typeof payload === "object") {
        const lang = payload.language === "mermaid" ? "mermaid" : "chart";
        insertBlockSnippet(`\`\`\`${lang}\n${payload.code}\n\`\`\``);
      } else {
        insertBlockSnippet(`\`\`\`mermaid\n${payload}\n\`\`\``);
      }
    },
    notify: showToast,
  });

  const cardContext = {
    getAssetBaseUrl: () => state.assetBaseUrl,
    getProjectDir: getActiveProjectDir,
    pickAndImportImages,
    readCsvPreview,
    openCsvEditor: (relPath) => csvModal.open(getActiveProjectDir(), relPath),
    openTableEditor: (tableData, onApply) => tableModal.open({ tableData, onApply }),
    parseRecipePreview: isTauriRuntime() ? parseRecipePreview : null,
    parseStandaloneRecipe: isTauriRuntime() ? parseStandaloneRecipe : null,
    openRecipeEditor: (path, servings, opts = {}) => {
      const isAbs = /^([a-zA-Z]:[\\/]|\/)/.test(path || "");
      if (opts?.isStandalone || isAbs || !state.project?.root_dir) {
        recipeEditorModal?.openStandalone(path);
      } else {
        recipeEditorModal?.open(path, servings);
      }
    },
    openTaxoCardById: (cardId) => {
      if (!cardId) return;
      const cards = taxoDrawer?.getCards() || [];
      const found = cards.find((c) => c.id === cardId);
      if (found) {
        taxoEditorModal?.open({ card: found, profile: taxoDrawer?.getProfile(), cards, isNewCard: false });
      } else {
        drawers.open("taxo");
      }
    },
  };

  const mathConfig = {
    renderMathSvg: isTauriRuntime() ? renderMathSvg : null,
    getTextColor: getMathColor,
    onEditFormula: (span, onReplace) => workshopsDrawer?.openFormulaEditor(span, onReplace),
  };

  window.addEventListener("sm:open-diagram-workshop", (event) => {
    const detail = event.detail || {};
    diagramModal.open({
      language: detail.language || null,
      code: detail.code || null,
      initialMode: detail.initialMode || null,
      onApply: detail.onApply || null,
    });
  });

  editorView = createProsaEditor({
    parent: document.getElementById("editor-host"),
    initialContent: WELCOME_TEXT,
    blockWidgetRegistry,
    cardContext,
    mathConfig,
    showInvisibleChars: Boolean(state.editorSettings.show_invisible_chars),
    getTypographyChars,
    onOpenFootnoteApparatus: (idx) => footnoteApparatus?.open(idx),
    getTaxoTitleById: (id) => taxoDrawer?.getTitleById(id) || "",
    getBibPreviewFn: (entry) => sourcesDrawer?.getEntryPreview(entry) || Promise.resolve(null),
    getSmartQuotesConfig: () =>
      lektoratDrawer?.getSmartQuotesConfig?.() || {
        enabled: true,
        lang: state.project?.meta?.lang || "de",
        projectQuotes: state.project?.typography?.quotes || null,
      },
    onChange: (text) => {
      if (!state.dirty) {
        state.dirty = true;
        updateDocIndicator();
      }
      scheduleAutoSave();
      scheduleOutlineAndStats();
      lektoratDrawer?.onDocChanged();
      footnoteApparatus?.onDocChanged();
      taxoDrawer?.scheduleRadar();
      sourcesDrawer?.scheduleRadar();
      if (findBar?.isOpen()) findBar.refresh();
      if (docChangedTimer) clearTimeout(docChangedTimer);
      docChangedTimer = setTimeout(() => {
        pluginHost?.emit("document:changed", {
          path: state.filePath,
          name: state.fileName,
          content: text,
        });
      }, 250);
    },
    onSave: handleSaveFile,
    onOpen: handleOpenFile,
    onInsertImage: handleInsertImage,
    onLargeTablePaste: showLargeTablePrompt,
    onKeyStroke: ({ kind, strikeX }) => {
      if (state.atmosphere.master_enabled && state.atmosphere.sound_enabled && isTauriRuntime()) {
        audioTriggerKey(kind).catch(() => {});
      }
      mechanics.triggerKey({ kind, strikeX });
    },
    onCursorChange: ({ line, column, docChanged, head }) => {
      ruler.updateCursor({ line, column, typed: docChanged });
      lektoratDrawer?.onCursorChanged();
      footnoteApparatus?.onCursorChanged();
      if (state.atmosphere.typewriter_mode) {
        centerActiveLineInDesk(head);
      }
    },
  });

  drawers = setupDrawers({
    onCloseFocus: () => editorView.focus(),
    onDrawerToggle: () => playUiClick(),
  });

  blindtextStore = createBlindtextStore({
    readConfig: isTauriRuntime() ? (id) => readPluginConfig(id) : null,
    writeConfig: isTauriRuntime() ? (id, cfg) => writePluginConfig(id, cfg) : null,
  });

  workshopsDrawer = setupWorkshopsDrawer({
    openDrawer: (id) => drawers.open(id),
    openDiagramModal: (opts) => diagramModal.open(opts),
    openTableModal: (opts) => tableModal.open(opts),
    linkCsv: handleLinkCsv,
    insertDiagramCode: (code) => insertBlockSnippet(`\`\`\`mermaid\n${code}\n\`\`\``),
    insertFormula: (typst, isBlock) => {
      if (isBlock) insertBlockSnippet(typst);
      else insertAtCursor(editorView, typst);
    },
    insertImage: handleInsertImage,
    insertImageRow: handleInsertImageRow,
    insertAusbruch: handleInsertAusbruch,
    insertVollbild: handleInsertVollbild,
    insertVakat: handleInsertVakat,
    insertTwoColumns: handleInsertTwoColumns,
    insertColumnBreak: handleInsertColumnBreak,
    insertInfobox2: ({ variant = "hinweis", style = "linie", radius = "3pt", sw = false, icon = true } = {}) => {
      const opts = [`variante: "${variant}"`, `stil: "${style}"`];
      if (radius && radius !== "3pt") opts.push(`radius: ${radius}`);
      if (sw) opts.push("sw: true");
      if (icon === false) opts.push("icon: false");
      insertBlockSnippet(`#infobox(${opts.join(", ")})[\n  \n]`);
    },
    openVectorizeModal: () => vectorizeModal?.open(),
    insertSetzkastenSnippet: (kind) => {
      if (kind === "szene") insertBlockSnippet("#szene");
      else if (kind === "initiale") insertAtCursor(editorView, "#initiale[E]s ");
      else if (kind === "brief") insertBlockSnippet("#brief[\n  Lieber Freund,\n  \n]");
      else if (kind === "zierkasten") insertBlockSnippet("#zierkasten[\n  Motto oder Zitat\n]");
      else if (kind === "vignette") insertAtCursor(editorView, '#vignette("name")');
      else if (typeof kind === "string" && kind.startsWith("#zierkasten")) insertBlockSnippet(kind);
      else if (typeof kind === "string" && kind.startsWith("#")) insertAtCursor(editorView, kind);
    },
    insertVignetteName: (name) => insertAtCursor(editorView, `#vignette("${name}")`),
    openSetzkastenSettings: () => {
      drawers.open("export");
      setExportDrawerTab("export");
      const skEl = document.getElementById("opt-sk-paket");
      const details = skEl?.closest("details");
      if (details) {
        details.open = true;
        details.scrollIntoView({ behavior: "smooth", block: "nearest" });
      }
    },
    insertCookIntoDoc: handleInsertCookIntoDoc,
    insertEmptyRecipe: () => recipeInsertModal?.open({ source: "empty", mode: "prosa" }),
    openStandaloneCook: () => handleOpenStandaloneCook(),
    newCookRecipe: handleNewCookRecipe,
    blindtextStore,
    insertBlindtext: (txt) => insertBlockSnippet(txt),
    openHistcalc: () => {
      if (!pluginHost?.runCommand("histcalc.open")) {
        showToast("Plugin „Historischer Quellenrechner“ ist nicht aktiviert (siehe Plugins-Drawer).", true);
      }
    },
    openZeitstrahl: () => {
      if (!pluginHost?.runCommand("zeitstrahl.openWorkshop")) {
        showToast("Plugin „Zeitstrahl- & Synchronopse-Werkstatt“ ist nicht aktiviert (siehe Plugins-Drawer).", true);
      }
    },
    openOcrFraktur: () => {
      if (!pluginHost?.runCommand("ocr_fraktur.open")) {
        showToast("Plugin „OCR-, Langes-s- & Editions-Werkstatt“ ist nicht aktiviert (siehe Plugins-Drawer).", true);
      }
    },
    openBuchApparat: () => {
      if (!pluginHost?.runCommand("buch_apparat.open")) {
        showToast("Plugin „Buch-Apparat (Register & Glossar)“ ist nicht aktiviert (siehe Plugins-Drawer).", true);
      }
    },
    openFachsatz: () => {
      if (!pluginHost?.runCommand("fachsatz.open")) {
        showToast("Plugin „MINT- & Fachsatz-Werkstatt“ ist nicht aktiviert (siehe Plugins-Drawer).", true);
      }
    },
    openWebSchaeler: () => {
      if (!pluginHost?.runCommand("web_schaeler.open")) {
        showToast("Plugin „Web-Schäler“ ist nicht aktiviert (siehe Plugins-Drawer).", true);
      }
    },
    openAbcjs: () => {
      if (!pluginHost?.runCommand("abcjs.open")) {
        showToast("Plugin „Notensatz-Incipits (ABC / abcjs)“ ist nicht aktiviert (siehe Plugins-Drawer).", true);
      }
    },
    promptForName: (opts) => promptModal?.promptInput(opts),
    renderMathSvg: isTauriRuntime() ? renderMathSvg : null,
    getMathColor,
    notify: showToast,
  });

  previewOverlay = setupPreviewOverlay({
    fetchPreview: fetchPreviewData,
    hasProject: () => Boolean(state.project?.manifest_path),
    onJumpToChapter: async ({ chapterFile, pageNumber, totalPages }) => {
      if (chapterFile && state.project?.root_dir) {
        const cleanRel = String(chapterFile).replace(/^[/\\]+/, "").replace(/\\/g, "/");
        const sep = state.project.root_dir.includes("\\") ? "\\" : "/";
        const targetPath = `${state.project.root_dir}${sep}${cleanRel.replace(/\//g, sep)}`;
        if (targetPath.toLowerCase() !== (state.filePath || "").toLowerCase()) {
          await handleOpenSpecificFile(targetPath, { checkDirty: true });
        }
        editorView?.focus();
        return;
      }
      if (editorView && totalPages > 1) {
        const ratio = Math.max(0, Math.min(1, (pageNumber - 1) / (totalPages - 1)));
        const pos = Math.round(ratio * editorView.state.doc.length);
        editorView.dispatch({ selection: { anchor: pos }, scrollIntoView: true });
      }
      editorView?.focus();
    },
    onRestoreEditorFocus: () => editorView?.focus(),
    notify: showToast,
  });

  // Spec 018: Absender-Profile & Briefkopf-Editor / Word-Vorlagen-Extraktor
  letterProfileModal = setupLetterProfileModal({
    onProfilesChanged: (profiles, selectedId) => {
      letterPane?.populateProfiles(profiles, selectedId);
    },
    notify: showToast,
  });

  letterPane = setupLetterPane({
    getSelectedPresetId: () => state.selectedPresetId,
    selectPresetById: (presetId) => {
      if (!presetId || !state.presets.some((p) => p.id === presetId)) return;
      state.selectedPresetId = presetId;
      const sel = document.getElementById("preset-select");
      if (sel) sel.value = presetId;
      applyPresetDefaultsToForm(getSelectedPreset());
      drawers.open("export");
      setExportDrawerTab("export");
    },
    reloadPresets: async (selectId = "") => {
      await loadInitialPresets();
      if (selectId && state.presets.some((p) => p.id === selectId)) {
        state.selectedPresetId = selectId;
        const sel = document.getElementById("preset-select");
        if (sel) sel.value = selectId;
        applyPresetDefaultsToForm(getSelectedPreset());
      }
    },
    onPersistLetter: () => handlePersistLayoutSettings(),
    onOpenProfileModal: (id) => letterProfileModal?.open(id),
    onOpenBlindtextPreview: ({ customFetch, customTitle }) =>
      previewOverlay?.open({ mode: "single", scope: "chapter", customFetch, customTitle }),
    promptForName: async (defaultName) => {
      if (!promptModal?.promptInput) return defaultName;
      return promptModal.promptInput({
        title: "Word-Briefvorlage benennen",
        label: "Anzeigename für das extrahierte Brief-Preset",
        initialValue: defaultName,
        placeholder: "z. B. Verein Briefkopf",
        confirmLabel: "Extrahieren",
      });
    },
    notify: showToast,
  });
  letterPane.refreshProfiles();
  letterPane.refreshWordTemplates();

  // Spec 027: Flexibler Rezept-Einfüge- & Gestaltungsdialog
  recipeInsertModal = setupRecipeInsertModal({
    getProjectDir: () => state.project?.root_dir || null,
    getProjectDefaults: () => ({
      ...(state.project?.layout?.overrides || {}),
      ...collectLayoutOverridesFromForm(),
    }),
    resolveRecipeRefPath,
    onInsertSnippet: (snippet) => insertBlockSnippet(snippet),
    notify: showToast,
  });

  // Bidirektionale Farb-Picker-Synchronisation für Tabellen-, Rezept- & Setzkasten-Standards (Spec 023 / 027)
  for (const [textId, pickerId] of [
    ["opt-tbl-header-bg", "opt-tbl-header-bg-picker"],
    ["opt-tbl-zebra-bg", "opt-tbl-zebra-bg-picker"],
    ["opt-rez-akzent", "opt-rez-akzent-picker"],
    ["opt-sk-primary", "opt-sk-primary-picker"],
    ["opt-sk-accent", "opt-sk-accent-picker"],
  ]) {
    const txtEl = document.getElementById(textId);
    const pkEl = document.getElementById(pickerId);
    txtEl?.addEventListener("input", () => {
      if (pkEl && /^#[0-9a-fA-F]{6}$/.test(txtEl.value.trim())) {
        pkEl.value = txtEl.value.trim();
      }
    });
    pkEl?.addEventListener("input", () => {
      if (txtEl) txtEl.value = pkEl.value.toUpperCase();
    });
  }

  document.getElementById("opt-heading-font")?.addEventListener("change", updateFontSamples);
  document.getElementById("opt-body-font")?.addEventListener("change", updateFontSamples);
  document.getElementById("opt-sk-paket")?.addEventListener("change", (e) => {
    const chosenId = e.target.value;
    const pkg = setzkastenPackagesCache.find((p) => p.id === chosenId);
    if (pkg) {
      const pTxt = document.getElementById("opt-sk-primary");
      const pPk = document.getElementById("opt-sk-primary-picker");
      const aTxt = document.getElementById("opt-sk-accent");
      const aPk = document.getElementById("opt-sk-accent-picker");
      if (pTxt && !pTxt.value.trim() && pPk && /^#[0-9a-fA-F]{6}$/.test(pkg.primary || "")) {
        pPk.value = pkg.primary;
      }
      if (aTxt && !aTxt.value.trim() && aPk && /^#[0-9a-fA-F]{6}$/.test(pkg.accent || "")) {
        aPk.value = pkg.accent;
      }
    }
    syncWorkshopsSetzkastenInfo();
  });

  // Spec 023: Eingebaute Rust-Vektor-Werkstatt (vtracer)
  vectorizeModal = createVectorizeModal({
    getProjectDir: () => state.project?.root_dir || null,
    getActiveSetzkastenId: () => document.getElementById("opt-sk-paket")?.value?.trim() || "eigenes-paket",
    vectorizePreview,
    vectorizeSave,
    pickRasterImage: pickRasterImageForVectorize,
    insertAtCursor: (snippet) => insertBlockSnippet(snippet),
    onSaved: async () => {
      await refreshSetzkastenAndFontPickers(state.project?.root_dir || null);
    },
    showToast,
  });

  // Spec 019: Cooklang-Rezepteditor (.cook)
  recipeEditorModal = setupRecipeEditorModal({
    getProjectDir: () => state.project?.root_dir || null,
    onSaved: () => {
      refreshProjectRecipes();
      refreshInteractiveCards(editorView);
    },
    onInsertRezept: (rawPath, servings, _formatOpts = {}, meta = {}) => {
      if (recipeInsertModal) {
        recipeInsertModal.open({
          source: meta?.isStandalone ? "file" : "project",
          relPath: meta?.isStandalone ? "" : rawPath,
          absPath: meta?.isStandalone ? rawPath : "",
          rawSource: typeof meta?.rawSource === "string" ? meta.rawSource : null,
          servings: servings || 4,
        });
        return;
      }
      const refPath = resolveRecipeRefPath(rawPath);
      const snippet = serializeRezept({ path: refPath, portionen: servings || 4 });
      insertBlockSnippet(snippet);
      showToast(`Rezept eingefügt: ${refPath}`);
    },
    onOpenTaxoCardById: (cardId) => {
      const cards = taxoDrawer?.getCards() || [];
      const found = cards.find((c) => c.id === cardId);
      if (found) {
        taxoEditorModal?.open({ card: found, profile: taxoDrawer?.getProfile(), cards, isNewCard: false });
      } else {
        drawers.open("taxo");
      }
    },
    notify: showToast,
  });
  document.getElementById("btn-add-recipe")?.addEventListener("click", () => handleCreateRecipe());

  // Spec 020: Offline-Diktat (CPU-First Parakeet TDT v3 & SpeechEngine)
  dictationDrawer = setupDictationDrawer({
    getProjectDir: () => state.project?.root_dir || null,
    getQuoteStyle: () => {
      const sel = document.getElementById("lek-quote-style")?.value;
      if (sel && sel !== "auto") return sel;
      return state.project?.typography?.quotes || "de-standard";
    },
    insertChunkAtCursor: (text) => {
      if (!editorView || !text) return;
      const sel = editorView.state.selection.main;
      const prevChar = sel.from > 0 ? editorView.state.doc.sliceString(sel.from - 1, sel.from) : "";
      const needsSpace = prevChar && !/[\s\n([„»«“‘]/.test(prevChar) && !text.startsWith("\n");
      const insert = needsSpace ? ` ${text}` : text;
      editorView.dispatch({
        changes: { from: sel.from, to: sel.to, insert },
        selection: { anchor: sel.from + insert.length },
        scrollIntoView: true,
        userEvent: "input.dictation",
      });
    },
    insertChapterWithText: async (title, text) => {
      if (!state.project?.manifest_path || !isTauriRuntime()) {
        insertBlockSnippet(`\n\n= ${title}\n\n${text}\n`);
        return;
      }
      try {
        const updated = await addChapter(state.project.manifest_path, title);
        state.project = updated;
        renderChapterList();
        const ch = updated.chapters[updated.chapters.length - 1];
        if (ch?.path) {
          await saveFile(ch.path, `= ${title}\n\n${text}\n`);
          await handleOpenSpecificFile(ch.path, { checkDirty: false });
        }
      } catch (err) {
        showToast(`Kapitel konnte nicht erstellt werden: ${err}`, true);
      }
    },
    openResourcesAi: () => resourcesModal?.open("ai"),
    notify: showToast,
  });
  dictationDrawer.init();

  // Spec 021: KI-Werkstatt (text_core T0–T6, ProjektGedächtnis & BYOM)
  textCoreDrawer = setupTextCoreDrawer({
    getEditorView: () => editorView,
    getProjectDir: getActiveProjectDir,
    getChapterPath: () => state.filePath || "",
    getProjectLang: () => state.project?.meta?.lang || "de",
    openResourcesAi: () => resourcesModal?.open("ai"),
    openTaxoDraft: (draft) => {
      taxoEditorModal?.openDraft(draft, {
        profile: taxoDrawer?.getProfile(),
        cards: taxoDrawer?.getCards() || [],
      });
    },
    addVocabWord: (scope, word) => lektoratDrawer?.addVocabWord(scope, word),
    onJumpToFileLine: async (absPath, lineNo) => {
      if (!absPath) return;
      if (absPath !== state.filePath) {
        await handleOpenSpecificFile(absPath, { checkDirty: true });
      }
      if (!editorView) return;
      const targetLine = Math.max(1, Math.min(editorView.state.doc.lines, Number(lineNo) || 1));
      const ln = editorView.state.doc.line(targetLine);
      jumpToEditorPos(editorView, ln.from, ln.to, { focus: true });
    },
    openDrawerAiTab: () => drawers.open("dictation"),
    notify: showToast,
  });
  textCoreDrawer.init();

  document.getElementById("editor-host")?.addEventListener("sm-open-doc-header", () => {
    drawers.open("export");
    setExportDrawerTab("export");
    const isDin = getSelectedPreset()?.page?.margin_mode === "din5008";
    const target = document.getElementById(isDin ? "opt-din5008-box" : "preset-select");
    target?.scrollIntoView({ behavior: "smooth", block: "center" });
  });

  findBar = setupFindBar({
    getView: () => editorView,
    notify: showToast,
  });

  footnoteApparatus = setupFootnoteApparatus({
    getEditorView: () => editorView,
    getSpellErrors: () => lektoratDrawer?.getSpellErrors() || [],
    onRunSpellcheck: async () => {
      if (lektoratDrawer?.runSpellcheck) await lektoratDrawer.runSpellcheck();
      else lektoratDrawer?.openTab("spell");
    },
    notify: showToast,
  });

  notesDrawer = setupNotesDrawer({
    isTauriRuntime,
    getProjectDir: () => state.project?.root_dir || null,
    listNotes,
    readNote,
    writeNote,
    renameNote,
    deleteNote,
    promptModal,
    notify: showToast,
  });

  taxoEditorModal = setupTaxoEditorModal({
    onSaveCard: async (card) => {
      const dir = getActiveProjectDir();
      if (!dir) return;
      await taxoSaveCard(dir, card);
      showToast(`Zettel gespeichert: ${card.title}`);
      await taxoDrawer?.refresh();
    },
    onSaveRaw: async (id, raw) => {
      const dir = getActiveProjectDir();
      if (!dir) return;
      const saved = await taxoSaveRaw(dir, id, raw);
      showToast(`Zettel gespeichert: ${saved.title}`);
      await taxoDrawer?.refresh();
    },
    onDeleteCard: async (id) => {
      const dir = getActiveProjectDir();
      if (!dir) return;
      await taxoDeleteCard(dir, id);
      showToast("Zettel entfernt.");
      await taxoDrawer?.refresh();
    },
    notify: showToast,
  });

  taxoDrawer = setupTaxoDrawer({
    isTauriRuntime,
    getProjectDir: () => state.project?.root_dir || null,
    getManifestPath: () => state.project?.manifest_path || null,
    getActiveFile: () => state.filePath,
    getActiveContent: () => editorView?.state.doc.toString() || "",
    getAssetBaseUrl: () => state.assetBaseUrl,
    api: {
      taxoList,
      taxoInitProfile,
      taxoImportExternal,
      taxoMigrateYaml,
      taxoScanRadar,
      taxoBuildChapterContext,
    },
    openCardEditor: (opts) => taxoEditorModal.open(opts),
    onInsertAnker: (card) => {
      insertAtCursor(editorView, `#anker("${card.id}")`);
      showToast(`Anker eingefügt: ${card.title}`);
    },
    onInsertInfobox: (card) => {
      const txt = (card.summary || "").replace(/\]/g, "\\]");
      insertBlockSnippet(`#infobox(titel: "${card.title.replace(/"/g, '\\"')}")[\n  ${txt}\n]`);
      showToast(`Infobox eingefügt: ${card.title}`);
    },
    onInsertRegister: (card) => {
      const art = card.category === "ort" ? "orte" : card.category === "figur" || card.category === "autor" ? "personen" : "stichwort";
      insertAtCursor(editorView, `#reg("${card.title.replace(/"/g, '\\"')}", art: "${art}")`);
      showToast(`Registereintrag eingefügt: ${card.title}`);
    },
    onJumpToHit: async (hit) => {
      if (!hit?.file) return;
      const normHit = hit.file.replace(/\\/g, "/");
      const normCur = (state.filePath || "").replace(/\\/g, "/");
      if (normHit && normHit !== normCur && isTauriRuntime()) {
        await handleOpenSpecificFile(hit.file, { checkDirty: true });
      }
      jumpToEditorPos(editorView, hit.char_start, hit.char_end, { focus: true });
    },
    pickTaxoFiles,
    pickLegacyYamlFile,
    notify: showToast,
  });

  sourcesEditorModal = setupSourcesEditorModal({
    api: {
      bibGenerateKey,
      bibPreviewCsl,
      bibFetchSource,
      bibImportClipboard,
    },
    getProjectDir: () => state.project?.root_dir || null,
    getBibFile: () => state.project?.bibliography?.file || null,
    getCslStyle: () => state.project?.bibliography?.csl || "stadtarchiv.csl",
    getProjectLang: () => state.project?.meta?.lang || "de",
    onSaveEntry: async (originalKey, entry) => {
      const dir = getActiveProjectDir();
      if (!dir) return;
      const saved = await bibSaveEntry(dir, entry, {
        bibFile: state.project?.bibliography?.file || null,
        originalKey,
      });
      showToast(`Quelle gespeichert: @${saved.key}`);
      await sourcesDrawer?.refresh();
      sourcesDrawer?.selectKey(saved.key);
    },
    onSaveRaw: async (originalKey, rawBlock) => {
      const dir = getActiveProjectDir();
      if (!dir) return;
      const saved = await bibSaveRaw(dir, rawBlock, {
        bibFile: state.project?.bibliography?.file || null,
        originalKey,
      });
      showToast(`Quelle gespeichert: @${saved.key}`);
      await sourcesDrawer?.refresh();
      sourcesDrawer?.selectKey(saved.key);
    },
    onDeleteEntry: async (key) => {
      const dir = getActiveProjectDir();
      if (!dir) return;
      await bibDeleteEntry(dir, key, state.project?.bibliography?.file || null);
      showToast(`Quelle entfernt: @${key}`);
      await sourcesDrawer?.refresh();
    },
    notify: showToast,
  });

  bibAssistantModal = setupBibAssistantModal({
    api: {
      bibDetectManualSection,
      bibParseManualList,
      bibScanFootnoteMatches,
    },
    getProjectDir: () => state.project?.root_dir || null,
    getBibFile: () => state.project?.bibliography?.file || null,
    getEditorView: () => editorView,
    onSaveEntry: async (originalKey, entry) => {
      const dir = getActiveProjectDir();
      if (!dir) return;
      await bibSaveEntry(dir, entry, {
        bibFile: state.project?.bibliography?.file || null,
        originalKey,
      });
    },
    onEntriesUpdated: async () => {
      await sourcesDrawer?.refresh();
    },
    notify: showToast,
  });

  sourcesDrawer = setupSourcesDrawer({
    isTauriRuntime,
    getProjectDir: () => state.project?.root_dir || null,
    getBibFile: () => state.project?.bibliography?.file || null,
    getManifestPath: () => state.project?.manifest_path || null,
    getCslStyle: () => state.project?.bibliography?.csl || "stadtarchiv.csl",
    getProjectLang: () => state.project?.meta?.lang || "de",
    getActiveFile: () => state.filePath,
    getActiveContent: () => editorView?.state.doc.toString() || "",
    api: {
      listCslStyles,
      bibList,
      bibPreviewCsl,
      bibScanRadar,
    },
    openEditor: (opts) => sourcesEditorModal?.open(opts),
    openAssistant: () => bibAssistantModal?.open(),
    onSaveCslStyle: async (csl) => {
      if (!state.project?.manifest_path || !isTauriRuntime()) return;
      try {
        state.project = await saveProjectSettings({
          manifestPath: state.project.manifest_path,
          bibliography: {
            file: state.project.bibliography?.file || "literatur.bib",
            csl,
            mode: state.project.bibliography?.mode || "global",
          },
        });
        syncCslSelectValue(document.getElementById("opt-bib-csl"), csl);
        syncCslSelectValue(document.getElementById("project-csl-select"), csl);
        showToast(`Zitierstil gesetzt: ${csl}`);
      } catch (err) {
        showToast(`Zitierstil konnte nicht gespeichert werden: ${err}`, true);
      }
    },
    onInsertAtCite: (entry) => {
      insertAtCursor(editorView, `@${entry.key}`);
      showToast(`Eingefügt: @${entry.key}`);
    },
    onInsertFullCite: (entry) => {
      const snippet = `#cite(<${entry.key}>, supplement: [S. ])`;
      insertAtCursor(editorView, snippet);
      const pos = editorView.state.selection.main.head;
      editorView.dispatch({ selection: { anchor: Math.max(0, pos - 2) } });
      editorView.focus();
    },
    onJumpToHit: async (hit) => {
      if (!hit?.file) return;
      const normHit = hit.file.replace(/\\/g, "/");
      const normCur = (state.filePath || "").replace(/\\/g, "/");
      if (normHit && normHit !== normCur && isTauriRuntime()) {
        await handleOpenSpecificFile(hit.file, { checkDirty: true });
      }
      jumpToEditorPos(editorView, hit.char_start, hit.char_end, { focus: true });
    },
    onEntriesChanged: (nextEntries) => {
      setEditorBibEntries(editorView, nextEntries);
    },
    notify: showToast,
  });

  resourcesModal = setupResourcesModal({
    notify: showToast,
    onChanged: () => lektoratDrawer?.onResourcesChanged(),
  });

  lektoratDrawer = setupLektoratDrawer({
    getEditorView: () => editorView,
    getProjectDir: getActiveProjectDir,
    getProjectLang: () => state.project?.meta?.lang || "de",
    getProjectTypography: () => state.project?.typography || null,
    getManifestPath: () => state.project?.manifest_path || null,
    openChapterFile: (path) => handleOpenSpecificFile(path, { checkDirty: true }),
    saveQuoteStylePreference: async ({ quotes, italicize_quote_marks }) => {
      if (state.project?.manifest_path && isTauriRuntime()) {
        try {
          state.project = await saveProjectSettings({
            manifestPath: state.project.manifest_path,
            typography: {
              quotes: quotes || null,
              italicize_quote_marks: Boolean(italicize_quote_marks),
            },
          });
          showToast("Anführungszeichen-Stil in projekt.toml gespeichert.");
        } catch (err) {
          showToast(`Speichern fehlgeschlagen: ${err}`, true);
        }
        return;
      }
      if (!editorView) return;
      const cur = editorView.state.doc.toString();
      const existing = parseDocHeader(cur) || {};
      const next = upsertDocHeader(cur, { ...existing, quotes: quotes || "" });
      editorView.dispatch({ changes: { from: 0, to: editorView.state.doc.length, insert: next } });
      showToast("Anführungszeichen-Stil in // @sm-Kopfzeile gesichert.");
    },
    isTauriRuntime,
    drawers,
    api: {
      getLektoratSettings,
      saveLektoratSettings,
      listDictionaries,
      spellcheckDocument,
  textCoreCheckCommas,
      spellcheckSuggest,
      getVocabulary,
      addVocabularyWord,
      removeVocabularyWord,
      lookupSynonyms,
      readStyleMarotten,
      readProjectChapters,
      taxoList,
      analyzeCommas,
      textCoreCheckCommas,
      analyzeQuotes,
      previewProjectQuotes,
      convertProjectQuotes,
      openLookupUrl,
      openDictsFolder,
    },
    openResourcesModal: () => resourcesModal?.open(),
    notify: showToast,
  });

  setupEditorContextMenu({
    getEditorView: () => editorView,
    getSpellErrors: () => lektoratDrawer?.getSpellErrors() || [],
    getLookupSources: () => lektoratDrawer?.getLookupSources() || [],
    suggestWordFn: (word) =>
      isTauriRuntime()
        ? spellcheckSuggest(
            word,
            document.getElementById("lek-spell-lang")?.value || "de_DE",
            getActiveProjectDir(),
          )
        : Promise.resolve([]),
    lookupSynonymsFn: (word) =>
      isTauriRuntime()
        ? lookupSynonyms(word, getActiveProjectDir())
        : Promise.resolve({ thesaurus_found: false, groups: [] }),
    addVocabWordFn: (scope, word) => lektoratDrawer?.addVocabWord(scope, word),
    openLookupUrlFn: (url, word) => openLookupUrl(url, word),
    openLektoratTabFn: (tab) => lektoratDrawer?.openTab(tab),
    onInsertRegister: handleInsertRegisterEntry,
    onInsertFootnote: handleInsertFootnote,
    onInsertAnker: () => insertAtCursor(editorView, '#anker("")'),
    onInsertInfobox: () => insertBlockSnippet('#infobox(titel: "Hinweis")[\n  \n]'),
    onImportSelectionToSources: () => bibAssistantModal?.open(),
    onOpenSources: () => drawers.open("sources"),
    onCreateTaxoDraftFromSelection: () => textCoreDrawer?.createDraftFromSelection(),
    onSendSelectionToAiWorkshop: () => textCoreDrawer?.openWorkshop(),
    notify: showToast,
  });

  snapshotsModal = setupSnapshotsModal({
    getProjectDir: () => state.project?.root_dir || null,
    promptModal,
    notify: showToast,
    onRestored: () => {
      if (state.filePath) {
        handleOpenSpecificFile(state.filePath, { checkDirty: false });
      }
    },
  });

  projectSearchModal = setupProjectSearchModal({
    getManifestPath: () => state.project?.manifest_path || null,
    promptModal,
    notify: showToast,
    onJumpToMatch: async (match) => {
      if (!match?.abs_path) return;
      if (match.abs_path !== state.filePath) {
        await handleOpenSpecificFile(match.abs_path, { checkDirty: true });
      }
      jumpToEditorPos(editorView, match.char_start, match.char_end, { focus: true });
    },
    onReplaced: async () => {
      if (state.filePath) {
        await handleOpenSpecificFile(state.filePath, { checkDirty: false });
      }
    },
  });

  pluginHost = createPluginHost({
    createEditorFacade: (track) => createEditorFacade(editorView, blockWidgetRegistry, track),
    drawers,
    openLektoratTab: (tab) => lektoratDrawer?.openTab(tab),
    mechanics,
    projectApi: {
      getDir: getActiveProjectDir,
      listDataFiles: (dir) => (isTauriRuntime() ? listProjectDataFiles(dir) : Promise.resolve([])),
      readCsv: (dir, relPath) => (isTauriRuntime() ? readCsvFull(dir, relPath) : Promise.resolve(null)),
      listTaxoCards: (dir) => (isTauriRuntime() ? taxoList(dir) : Promise.resolve([])),
      readChapters: async () => {
        if (state.project?.manifest_path && isTauriRuntime()) {
          const rows = (await readProjectChapters(state.project.manifest_path)) || [];
          const rootNorm = String(state.project.root_dir || "").replace(/\\/g, "/").replace(/\/+$/, "");
          const openNorm = String(state.filePath || "").replace(/\\/g, "/");
          return rows.map((r, idx) => {
            const relNorm = String(r.file || "").replace(/\\/g, "/").replace(/^\/+/, "");
            const fullNorm = rootNorm ? `${rootNorm}/${relNorm}` : relNorm;
            const isOpen = openNorm && fullNorm.toLowerCase() === openNorm.toLowerCase();
            return {
              id: relNorm || `kap_${idx + 1}`,
              title: r.title || relNorm || `Kapitel ${idx + 1}`,
              path: relNorm,
              text: isOpen ? editorView.state.doc.toString() : String(r.content || ""),
            };
          });
        }
        return [
          {
            id: state.fileName || "aktiv",
            title: state.fileName || "Aktuelles Dokument",
            path: state.filePath || state.fileName || "",
            text: editorView.state.doc.toString(),
          },
        ];
      },
      listAssets: async () => {
        const dir = getActiveProjectDir();
        if (!dir || !isTauriRuntime()) {
          return { images: [], data_files: [], recipes: [], bib_keys: [] };
        }
        const [assets, bibEntries] = await Promise.all([
          listProjectAssets(dir).catch(() => ({ images: [], data_files: [], recipes: [] })),
          bibList(dir).catch(() => []),
        ]);
        const bib_keys = (Array.isArray(bibEntries) ? bibEntries : [])
          .map((e) => e?.key)
          .filter(Boolean);
        return {
          images: assets?.images || [],
          data_files: assets?.data_files || [],
          recipes: assets?.recipes || [],
          bib_keys,
        };
      },
      jumpToChapterSpan: async (chapterPath, startU16, endU16) => {
        if (!chapterPath) return false;
        const rel = String(chapterPath).replace(/^[/\\]+/, "").replace(/\\/g, "/");
        if (state.project?.root_dir && !/^[A-Za-z]:[/\\]/.test(chapterPath)) {
          const sep = state.project.root_dir.includes("\\") ? "\\" : "/";
          const targetAbs = `${state.project.root_dir.replace(/[/\\]+$/, "")}${sep}${rel.replace(/\//g, sep)}`;
          const openNorm = String(state.filePath || "").replace(/\\/g, "/").toLowerCase();
          if (openNorm !== targetAbs.replace(/\\/g, "/").toLowerCase()) {
            await handleOpenSpecificFile(targetAbs, { checkDirty: true });
          }
        }
        jumpToEditorPos(editorView, Math.max(0, Number(startU16) || 0), Math.max(0, Number(endU16) || 0), { focus: true });
        return true;
      },
      openProjectSearch: (query, replacement = "") => {
        projectSearchModal?.open({ query, replacement });
      },
      readApparatus: () => {
        const dir = getActiveProjectDir();
        if (!dir || !isTauriRuntime()) {
          return Promise.resolve({ glossary: [], register_terms: [], eigennamen: [], vocab_words: [] });
        }
        return readProjectApparatus(dir);
      },
      saveGlossary: (entries) => {
        const dir = getActiveProjectDir();
        if (!dir || !isTauriRuntime()) return Promise.resolve();
        return saveProjectGlossary(dir, entries);
      },
      saveRegisterTerms: (terms) => {
        const dir = getActiveProjectDir();
        if (!dir || !isTauriRuntime()) return Promise.resolve();
        return saveProjectRegisterTerms(dir, terms);
      },
      fetchSafeHtml: (url) => {
        if (!isTauriRuntime()) {
          return Promise.reject(new Error("SSRF-geschützter HTML-Abruf ist nur in der Desktop-App verfügbar."));
        }
        return fetchSafeHtml(url);
      },
    },
    notify: showToast,
    configStore: {
      read: (id) => (isTauriRuntime() ? readPluginConfig(id) : Promise.resolve({})),
      write: (id, cfg) => (isTauriRuntime() ? writePluginConfig(id, cfg) : Promise.resolve()),
    },
    listPluginsFn: () => (isTauriRuntime() ? listPlugins() : Promise.resolve([])),
  });

  palette = setupCommandPalette({
    getCommands: () => pluginHost.listAllCommands(),
    onCloseFocus: () => editorView.focus(),
  });

  themeStudioModal = setupThemeStudioModal({
    getActiveTheme: () => getActiveThemeMeta(),
    getSoundProfiles: () => state.soundProfiles,
    getAmbiencePresets: () => getAmbiencePresetList(),
    onPreviewSound: (profId) => {
      if (!isTauriRuntime() || !profId) return;
      const prev = state.atmosphere.sound_profile;
      state.atmosphere.sound_profile = profId;
      saveAtmosphereSettings({ ...state.atmosphere })
        .then(() => audioTriggerKey("char"))
        .finally(() => {
          state.atmosphere.sound_profile = prev;
        });
    },
    onPreviewAmbience: (ambId) => {
      if (!ambId) return;
      state.atmosphere.ambience_preset = ambId;
      state.atmosphere.ambience_enabled = true;
      persistAtmosphere(false);
    },
    onThemeSaved: async (saved) => {
      if (isTauriRuntime()) {
        try {
          const data = await listThemes();
          state.themes = data.themes || [];
        } catch {
          // keep cached list
        }
      }
      if (saved?.id) {
        await applyThemeById(saved.id, true);
      }
    },
    onLinkProjectTheme: async (themeId) => {
      if (!state.project?.manifest_path || !isTauriRuntime()) return;
      state.project = await saveProjectSettings({
        manifestPath: state.project.manifest_path,
        projectUi: { theme: themeId },
      });
      showToast(`Projekt-Theme gespeichert: ${themeId}`);
    },
    hasProject: () => Boolean(state.project?.manifest_path),
    notify: showToast,
  });

  helpModal = setupHelpModal({
    getCommands: () => pluginHost.listAllCommands(),
    notify: showToast,
  });

  aboutModal = setupAboutModal({
    notify: showToast,
  });

  titlebar = setupTitlebar({
    onNewFile: () => handleNewFile(),
    onOpenFile: () => handleOpenFile(),
    onSaveFile: () => handleSaveFile(),
    onUndo: () => undoEditor(editorView),
    onRedo: () => redoEditor(editorView),
    onFind: () => findBar?.open({ withReplace: false }),
    onTogglePreview: () => previewOverlay?.toggle(),
    onOpenPalette: () => palette?.open(),
    onToggleGhostwriter: () => toggleGhostwriter(),
    onToggleFocus: () => toggleFocusMode(),
    onToggleAtmosphere: () => toggleMasterAtmosphere(),
    onOpenHelp: () => helpModal?.toggle(),
    onOpenAbout: () => aboutModal?.open(),
  });

  lockKeys = setupLockKeys();
  autoTheme = createAutoThemeController({
    onSwitchTheme: (themeId) => {
      if (themeId && themeId !== state.activeThemeId && state.themes.some((t) => t.id === themeId)) {
        applyThemeById(themeId, true);
      }
    },
  });

  pluginHost.attachShortcutListener();
  registerCoreCommands();

  // Globale Shortcuts (Capture-Phase verhindert Doppel-Toggle & WebView2-Druckdialog)
  window.addEventListener(
    "keydown",
    (event) => {
      if (event.repeat) return;
      const mod = event.ctrlKey || event.metaKey;
      const key = event.key.toLowerCase();
      if (mod && !event.altKey && !event.shiftKey && key === "s") {
        if (themeStudioModal?.isOpen()) {
          event.preventDefault();
          event.stopPropagation();
          themeStudioModal.save();
          return;
        }
        if (recipeEditorModal?.isOpen() || recipeInsertModal?.isOpen()) return;
        if (tableModal?.isOpen()) {
          event.preventDefault();
          event.stopPropagation();
          tableModal.save();
          return;
        }
        const taxoBd = document.getElementById("taxo-editor-backdrop");
        if (taxoBd && !taxoBd.hidden) {
          event.preventDefault();
          event.stopPropagation();
          document.getElementById("taxo-btn-save")?.click();
          return;
        }
        const srcBd = document.getElementById("sources-editor-backdrop");
        if (srcBd && !srcBd.hidden) {
          event.preventDefault();
          event.stopPropagation();
          document.getElementById("src-btn-save")?.click();
          return;
        }
        const lpBd = document.getElementById("letter-profile-backdrop");
        if (lpBd && !lpBd.hidden) {
          event.preventDefault();
          event.stopPropagation();
          document.getElementById("lp-btn-save")?.click();
          return;
        }
        const notesDrawerEl = document.getElementById("drawer-notes");
        if (notesDrawerEl && notesDrawerEl.contains(document.activeElement)) {
          event.preventDefault();
          event.stopPropagation();
          notesDrawer?.flushSave().then(() => showToast("Notiz gespeichert."));
          return;
        }
        event.preventDefault();
        event.stopPropagation();
        handleSaveFile();
      } else if (mod && !event.altKey && !event.shiftKey && key === "o") {
        event.preventDefault();
        event.stopPropagation();
        handleOpenFile();
      } else if (mod && !event.altKey && event.shiftKey && key === "d") {
        event.preventDefault();
        event.stopPropagation();
        dictationDrawer?.toggle();
      } else if (mod && !event.altKey && !event.shiftKey && key === "p") {
        event.preventDefault();
        event.stopPropagation();
        toggleGhostwriter();
      } else if (
        (mod && !event.altKey && !event.shiftKey && key === "k") ||
        (mod && !event.altKey && event.shiftKey && key === "p")
      ) {
        event.preventDefault();
        event.stopPropagation();
        palette.toggle();
      } else if (event.key === "F1") {
        event.preventDefault();
        event.stopPropagation();
        helpModal?.toggle();
      } else if (mod && !event.altKey && key === "f") {
        event.preventDefault();
        event.stopPropagation();
        findBar?.open({ withReplace: false });
      } else if (mod && !event.altKey && event.shiftKey && key === "h") {
        event.preventDefault();
        event.stopPropagation();
        projectSearchModal?.open();
      } else if (mod && !event.altKey && !event.shiftKey && key === "h") {
        event.preventDefault();
        event.stopPropagation();
        findBar?.open({ withReplace: true });
      } else if (event.key === "F5") {
        event.preventDefault();
        event.stopPropagation();
        previewOverlay?.toggle();
      } else if (event.key === "F8") {
        event.preventDefault();
        event.stopPropagation();
        toggleFocusMode();
      } else if (event.key === "F9") {
        event.preventDefault();
        event.stopPropagation();
        toggleTypewriterMode();
      } else if (mod && event.altKey && key === "a") {
        event.preventDefault();
        event.stopPropagation();
        toggleMasterAtmosphere();
      } else if (mod && event.altKey && key === "f") {
        event.preventDefault();
        event.stopPropagation();
        footnoteApparatus?.toggle();
      } else if (mod && event.altKey && key === "r") {
        event.preventDefault();
        event.stopPropagation();
        handleInsertRegisterEntry();
      } else if (mod && !event.altKey && !event.shiftKey && event.key === "-") {
        event.preventDefault();
        event.stopPropagation();
        insertAtCursor(editorView, getTypographyChars().softHyphen);
      }
    },
    { capture: true },
  );

  document.getElementById("paste-btn-inline").addEventListener("click", () => {
    if (!pendingPasteTable) return;
    const { inlineTypst, view } = pendingPasteTable;
    hideLargeTablePrompt();
    view.dispatch(view.state.replaceSelection(inlineTypst));
    view.focus();
  });

  document.getElementById("paste-btn-csv").addEventListener("click", async () => {
    if (!pendingPasteTable) return;
    const payload = pendingPasteTable;
    hideLargeTablePrompt();
    const projectDir = await ensureActiveProjectDir();
    if (!projectDir) {
      payload.view.dispatch(payload.view.state.replaceSelection(payload.inlineTypst));
      return;
    }
    try {
      const relPath = `daten/tabelle_${Date.now()}.csv`;
      await writeCsvFull(projectDir, relPath, payload.rows, ";");
      const snippet = serializeCsvTabelle({ path: relPath, title: "", delimiter: ";" });
      payload.view.dispatch(payload.view.state.replaceSelection(snippet));
      payload.view.focus();
      showToast(`Tabelle als CSV gespeichert: ${relPath}`);
    } catch (err) {
      showToast(`CSV-Export beim Einfügen fehlgeschlagen: ${err}`, true);
    }
  });

  document.getElementById("paste-btn-cancel").addEventListener("click", hideLargeTablePrompt);

  document.getElementById("btn-new-file").addEventListener("click", handleNewFile);
  document.getElementById("btn-new-project").addEventListener("click", handleNewProject);
  document.getElementById("btn-snapshots")?.addEventListener("click", () => snapshotsModal?.open());
  document.getElementById("btn-project-search")?.addEventListener("click", () => projectSearchModal?.open());
  document.getElementById("btn-export-zip")?.addEventListener("click", handleExportProjectZip);
  document.getElementById("btn-import-zip")?.addEventListener("click", handleImportProjectZip);
  document.getElementById("btn-open-resources")?.addEventListener("click", () => resourcesModal?.open());
  document.getElementById("btn-layout-reset")?.addEventListener("click", () => {
    applyPresetDefaultsToForm(getSelectedPreset());
    showToast("Preset-Standardwerte wiederhergestellt.");
  });
  document.getElementById("btn-layout-persist")?.addEventListener("click", handlePersistLayoutSettings);
  document.getElementById("opt-two-sided")?.addEventListener("change", () => updateLayoutFormVisibility());
  document.getElementById("opt-paper")?.addEventListener("change", () => updateLayoutFormVisibility());
  document.getElementById("opt-din-unlock")?.addEventListener("change", () => updateLayoutFormVisibility());
  document.getElementById("btn-add-chapter").addEventListener("click", handleAddChapter);
  const addBlockSel = document.getElementById("sel-add-book-block");
  if (addBlockSel) {
    for (const bt of BOOK_BLOCK_TYPES) {
      const opt = document.createElement("option");
      opt.value = bt.type;
      opt.textContent = `${bt.icon} ${bt.label}`;
      addBlockSel.append(opt);
    }
    addBlockSel.addEventListener("change", () => {
      const chosen = addBlockSel.value;
      addBlockSel.value = "";
      if (chosen) handleAddBookBlockByType(chosen);
    });
  }
  refreshCslStylesSelect(null);
  refreshSetzkastenAndFontPickers(null);
  document.getElementById("project-csl-select")?.addEventListener("change", async (e) => {
    const csl = e.target.value;
    if (!csl || !state.project?.manifest_path || !isTauriRuntime()) return;
    try {
      state.project = await saveProjectSettings({
        manifestPath: state.project.manifest_path,
        bibliography: {
          file: state.project.bibliography?.file || "literatur.bib",
          csl,
          mode: state.project.bibliography?.mode || "global",
        },
      });
      syncCslSelectValue(document.getElementById("opt-bib-csl"), csl);
      sourcesDrawer?.refresh();
      showToast(`Zitierstil gespeichert: ${csl}`);
    } catch (err) {
      showToast(`Zitierstil konnte nicht gespeichert werden: ${err}`, true);
    }
  });
  document.getElementById("btn-save-file").addEventListener("click", () => handleSaveFile());
  document.getElementById("btn-open-file").addEventListener("click", handleOpenFile);
  document.getElementById("btn-open-project").addEventListener("click", handleOpenProject);
  document.getElementById("opt-autosave").addEventListener("change", (e) => {
    state.editorSettings.autosave_enabled = e.target.checked;
    persistEditorSettings();
    if (e.target.checked) scheduleAutoSave();
  });
  document.getElementById("opt-open-after-export").addEventListener("change", (e) => {
    state.editorSettings.open_pdf_after_export = e.target.checked;
    persistEditorSettings();
  });
  document.getElementById("btn-open-preview")?.addEventListener("click", () => {
    previewOverlay?.open({ mode: "single", scope: "chapter" });
  });
  document.getElementById("btn-export-pdf").addEventListener("click", handleExportPdf);

  // Spec 017: Export-Drawer-Tabs, Werkzeugpfade, Import, Preflight & Redaktions-Diff
  document.querySelectorAll("[data-exp-tab]").forEach((btn) => {
    btn.addEventListener("click", () => setExportDrawerTab(btn.dataset.expTab));
  });
  document.getElementById("export-format")?.addEventListener("change", updateExportControlsUi);
  document.getElementById("export-scope")?.addEventListener("change", updateExportControlsUi);
  document.getElementById("opt-gs-profile")?.addEventListener("change", updateExportControlsUi);
  document.getElementById("btn-toggle-tool-paths")?.addEventListener("click", () => {
    const box = document.getElementById("tool-paths-box");
    if (box) box.hidden = !box.hidden;
  });
  document.getElementById("btn-save-tool-paths")?.addEventListener("click", async () => {
    try {
      const gs = document.getElementById("tool-path-gs")?.value?.trim() || "";
      const pd = document.getElementById("tool-path-pandoc")?.value?.trim() || "";
      await saveToolsSettings({ ghostscript_path: gs, pandoc_path: pd });
      await refreshExternalToolsAndIcc();
      showToast("Werkzeugpfade geprüft und gespeichert.");
    } catch (err) {
      showToast(`Speichern fehlgeschlagen: ${err}`, true);
    }
  });
  document.getElementById("btn-pick-ref-doc")?.addEventListener("click", async () => {
    const p = await pickReferenceDoc();
    const inp = document.getElementById("opt-ref-doc");
    if (p && inp) inp.value = p;
  });
  document.getElementById("btn-import-doc")?.addEventListener("click", handleImportDocument);
  document.getElementById("btn-open-import-assistant")?.addEventListener("click", () => importAssistantModal?.open());
  document.getElementById("btn-open-diff")?.addEventListener("click", () => diffModal?.open());
  document.getElementById("pf-btn-detektiv")?.addEventListener("click", () => {
    if (!pluginHost?.runCommand("manuskript_detektiv.open")) {
      showToast("Plugin „Manuskript-Detektiv“ ist nicht aktiviert (siehe Plugins-Drawer).", true);
    }
  });
  document.getElementById("lek-btn-detektiv")?.addEventListener("click", () => {
    if (!pluginHost?.runCommand("manuskript_detektiv.open")) {
      showToast("Plugin „Manuskript-Detektiv“ ist nicht aktiviert (siehe Plugins-Drawer).", true);
    }
  });

  preflightPane = setupPreflightPane({
    isTauriRuntime,
    getProject: () => state.project,
    getPresetId: () => state.selectedPresetId || "artikel_a4",
    getOverrides: () => collectLayoutOverridesFromForm(),
    getActiveFile: () => state.filePath,
    getActiveContent: () => editorView?.state.doc.toString() ?? "",
    getExportOptions: () => ({
      includeFrontmatter: document.getElementById("opt-include-frontmatter")?.checked !== false,
      gsProfile: document.getElementById("opt-gs-profile")?.value || "standard",
      iccProfilePath: document.getElementById("opt-icc-profile")?.value || null,
    }),
    runPreflightFn: runProjectPreflight,
    createPrintPackageFn: createPrintPackage,
    pickSaveZip,
    promptModal,
    onJumpToFinding: async (finding) => {
      if (!finding?.file || !state.project?.root_dir) return;
      const sep = state.project.root_dir.includes("\\") ? "\\" : "/";
      const cleanRel = String(finding.file).replace(/^[/\\]+/, "").replace(/\\/g, "/");
      const absPath = cleanRel.includes(":") ? finding.file : `${state.project.root_dir}${sep}${cleanRel.replace(/\//g, sep)}`;
      if (absPath.toLowerCase() !== (state.filePath || "").toLowerCase()) {
        await handleOpenSpecificFile(absPath, { checkDirty: true });
      }
      if (editorView && finding.line) {
        const lineNo = Math.max(1, Math.min(editorView.state.doc.lines, finding.line));
        const lineObj = editorView.state.doc.line(lineNo);
        editorView.dispatch({ selection: { anchor: lineObj.from }, scrollIntoView: true });
        editorView.focus();
      }
    },
    notify: showToast,
  });

  importAssistantModal = setupImportAssistantModal({
    getDocumentText: () => editorView?.state.doc.toString() || "",
    applyDocumentText: (nextText) => {
      if (!editorView) return;
      editorView.dispatch({
        changes: { from: 0, to: editorView.state.doc.length, insert: nextText },
      });
      editorView.focus();
    },
    analyzeImportTextFn: analyzeImportText,
    fixImportTextFn: fixImportText,
    openBibAssistant: () => bibAssistantModal?.open(),
    notify: showToast,
  });

  diffModal = setupDiffModal({
    isTauriRuntime,
    getProject: () => state.project,
    getActiveFile: () => state.filePath,
    getDocumentText: () => editorView?.state.doc.toString() || "",
    applyDocumentText: (nextText) => {
      if (!editorView) return;
      editorView.dispatch({
        changes: { from: 0, to: editorView.state.doc.length, insert: nextText },
      });
      editorView.focus();
    },
    listSnapshotsFn: listSnapshots,
    computeDiffSnapshotFn: computeDiffAgainstSnapshot,
    computeDiffFileFn: computeDiffAgainstFile,
    applyDiffMarksFn: applyDiffMarks,
    pickDiffFile,
    notify: showToast,
  });
  document.getElementById("btn-open-palette").addEventListener("click", () => palette.open());
  document.getElementById("btn-reload-plugins").addEventListener("click", async () => {
    await reloadPlugins();
    showToast("Plugins neu geladen.");
  });

  document.getElementById("preset-select").addEventListener("change", (event) => {
    state.selectedPresetId = event.target.value;
    applyPresetDefaultsToForm(getSelectedPreset());
  });

  document.getElementById("theme-auto-mode")?.addEventListener("change", (event) => {
    state.themeSchedule.auto_mode = event.target.value;
    persistThemeSchedule();
  });
  document.getElementById("theme-day-select")?.addEventListener("change", (event) => {
    state.themeSchedule.day_theme = event.target.value;
    persistThemeSchedule();
  });
  document.getElementById("theme-night-select")?.addEventListener("change", (event) => {
    state.themeSchedule.night_theme = event.target.value;
    persistThemeSchedule();
  });
  document.getElementById("theme-day-hour")?.addEventListener("change", (event) => {
    state.themeSchedule.day_start_hour = Math.max(0, Math.min(23, parseInt(event.target.value, 10) || 7));
    persistThemeSchedule();
  });
  document.getElementById("theme-night-hour")?.addEventListener("change", (event) => {
    state.themeSchedule.night_start_hour = Math.max(0, Math.min(23, parseInt(event.target.value, 10) || 20));
    persistThemeSchedule();
  });

  document.getElementById("ui-custom-titlebar")?.addEventListener("change", (event) => {
    state.ui.custom_titlebar = event.target.checked;
    persistUiSettings(false);
  });
  document.getElementById("ui-lock-key-style")?.addEventListener("change", (event) => {
    state.ui.lock_key_style = event.target.value;
    persistUiSettings(false);
  });
  document.getElementById("ui-caps-focus")?.addEventListener("change", (event) => {
    state.ui.caps_in_focus_mode = event.target.checked;
    persistUiSettings(false);
  });
  document.getElementById("ui-paragraph-spotlight")?.addEventListener("change", (event) => {
    state.ui.paragraph_spotlight = event.target.checked;
    persistUiSettings(false);
  });
  document.getElementById("ui-daily-goal")?.addEventListener("input", (event) => {
    state.ui.daily_word_goal = Math.max(0, parseInt(event.target.value, 10) || 0);
    persistUiSettings(true);
  });
  document.getElementById("ui-reduced-effects")?.addEventListener("change", (event) => {
    state.ui.reduced_effects = event.target.checked;
    persistUiSettings(false);
  });
  document.getElementById("btn-open-theme-studio")?.addEventListener("click", () => {
    themeStudioModal?.open();
  });
  document.getElementById("btn-open-help")?.addEventListener("click", () => {
    helpModal?.open();
  });
  document.getElementById("btn-open-about")?.addEventListener("click", () => {
    aboutModal?.open();
  });
  document.getElementById("page-guide-mode-select")?.addEventListener("change", (event) => {
    state.editorSettings.page_guide_mode = event.target.value;
    pageGuides?.setMode(
      state.editorSettings.page_guide_mode,
      state.editorSettings.normseite_chars || 1800,
    );
    updateOutlineAndStats();
    persistEditorSettings();
  });
  document.getElementById("chk-ghostwriter-enabled")?.addEventListener("change", (event) => {
    state.ghostwriter.enabled = event.target.checked;
    syncGhostwriter();
    if (isTauriRuntime()) {
      saveGhostwriterSettings({ ...state.ghostwriter }).catch(() => {});
    }
  });

  bindAtmosphereControls();
  updateDocIndicator();
  renderChapterList();
  pageGuides = setupPageGuides(
    document.getElementById("paper"),
    document.getElementById("page-guides"),
  );
  updateOutlineAndStats();
  setupNativeDragDrop();

  if (isTauriRuntime()) {
    try {
      const appWin = getCurrentWebviewWindow();
      await appWin.onCloseRequested(async (event) => {
        if (allowWindowClose) return;
        event.preventDefault();
        await notesDrawer?.flushSave();
        const ok = await confirmDiscardOrSave();
        if (ok) {
          allowWindowClose = true;
          await appWin.destroy();
        }
      });
    } catch {
      // optional
    }
  }

  try {
    const report = (msg, pct) => {
      if (isTauriRuntime()) setSplashStatus(msg, pct).catch(() => {});
    };

    report("Lade Presets & Themes…", 0.25);
    await Promise.all([
      loadInitialPresets(),
      loadInitialThemes(),
      loadDataDirInfo(),
      loadInitialEditorSettings(),
      loadInitialUiAndThemeSchedule(),
    ]);

    report("Lade Audio & Atmosphäre…", 0.60);
    await loadInitialAtmosphere();
    if (isTauriRuntime()) {
      try {
        const savedButtons = await getRulerButtons();
        if (savedButtons) ruler?.setButtons(savedButtons);
      } catch {
        // default buttons remain active
      }
    }
    syncThemeAssetsToEngines();
    await lockKeys?.refreshFromBackend();

    report("Initialisiere Plugins & Notizen…", 0.85);
    registerThemeCommands();
    if (isTauriRuntime()) {
      try {
        const gw = await getGhostwriterSettings();
        if (gw) state.ghostwriter = { ...state.ghostwriter, ...gw };
      } catch {
        // default disabled
      }
    }
    syncGhostwriter();
    await Promise.all([
      reloadPlugins(),
      blindtextStore?.load().then(() => workshopsDrawer?.refreshBlindtext()),
      notesDrawer.refresh(),
      taxoDrawer.refresh(),
      sourcesDrawer.refresh(),
      lektoratDrawer.init(),
      refreshExternalToolsAndIcc(),
    ]);
    lektoratDrawer.refreshDocument();

    if (isTauriRuntime()) {
      try {
        await listen("sm://open-file", (event) => {
          handleExternalOpenPath(event.payload);
        });
        const startupPath = await getStartupOpenPath();
        if (startupPath) {
          await handleExternalOpenPath(startupPath);
        }
      } catch {
        // optional
      }
    }

    report("Bereit zum Schreiben", 1.0);
  } finally {
    if (isTauriRuntime()) {
      closeSplashscreen().catch(() => {});
    }
  }
}

init();
