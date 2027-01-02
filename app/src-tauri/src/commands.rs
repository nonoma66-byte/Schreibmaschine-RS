use std::collections::HashMap;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use tauri::{Emitter, Manager};
use tauri_plugin_opener::OpenerExt;

use audio_core::{
    list_ambience_presets, normalize_ambience_preset, scan_sound_profiles, AmbiencePresetInfo,
    AudioConfig, AudioEngine, DiscoveredSoundProfile, KeySoundKind, UiClickStyle,
};
use serde::{Deserialize, Serialize};
use serde_json::Value as JsonValue;
use sm_core::{
    add_book_block as core_add_book_block, add_project_chapter, add_word_to_file,
    delete_bib_entry as core_delete_bib_entry, detect_manual_bib_section,
    fetch_source as core_fetch_source, generate_citation_key, import_bibtex_clipboard,
    load_bib_entries as core_load_bib_entries, parse_manual_bibliography,
    render_entry_csl_preview, resolve_csl_file_and_style, run_bib_hygiene, scan_bib_radar,
    scan_footnote_citation_matches, serialize_bib_entry,
    upsert_bib_entry as core_upsert_bib_entry, upsert_bib_raw as core_upsert_bib_raw,
    BibEntry, BibFetchResult, BibHygieneReport, BibPreviewResult, BibRadarHit,
    FootnoteMatchCandidate, ManualBibSection, ParsedReferenceCandidate,
    analyze_commas as core_analyze_commas,
    analyze_quotes as core_analyze_quotes,
    apply_hyphenation_exceptions, apply_project_quote_conversion, build_chapter_context,
    build_lookup_url, check_text_spelling, compile_inline, compile_staged,
    create_project_with_template, create_snapshot as core_create_snapshot,
    delete_note as core_delete_note, delete_taxo_card as core_delete_taxo_card,
    export_project_zip as core_export_project_zip, find_co_occurrences, find_thesaurus_file,
    import_csv as core_import_csv, import_image as core_import_image,
    import_project_zip as core_import_project_zip,
    import_taxo_from_external as core_import_taxo_from_external,
    init_taxo_profile as core_init_taxo_profile, install_verified_resource_files,
    install_verified_resource_from_file, validate_resource_entry_hashes,
    list_available_csl_styles, list_available_dictionaries, list_notes as core_list_notes,
    list_resources_with_status, list_snapshot_files as core_list_snapshot_files,
    list_snapshots as core_list_snapshots, list_taxo_cards as core_list_taxo_cards,
    load_dictionary, load_hyphenation_exceptions, load_all_presets, load_style_marotten,
    load_project, load_resource_manifest, load_settings, load_theme_css as core_load_theme_css,
    maybe_create_auto_snapshot, migrate_legacy_yaml as core_migrate_legacy_yaml,
    move_book_block as core_move_book_block, move_project_chapter, prepare_book_export,
    prepare_chapter_preview, preview_project_quote_conversion, push_recent_item, read_csv_full as core_read_csv_full,
    read_csv_preview as core_read_csv_preview, read_manuscript, read_note as core_read_note,
    read_plugin_config as core_read_plugin_config, remove_book_block as core_remove_book_block,
    remove_project_chapter, remove_resource as core_remove_resource, remove_word_from_file,
    rename_note as core_rename_note, rename_project_chapter,
    replace_in_project as core_replace_in_project, restore_snapshot as core_restore_snapshot,
    rewrite_theme_css_urls, save_settings, save_taxo_card as core_save_taxo_card,
    save_taxo_card_raw as core_save_taxo_card_raw, scan_chapter_radar, scan_plugins, scan_themes,
    search_project as core_search_project, suggest_word, to_typst_root_relative,
    update_book_block as core_update_book_block, update_project_settings,
    write_csv_full as core_write_csv_full, write_manuscript, write_note as core_write_note,
    write_plugin_config as core_write_plugin_config, AtmosphereSettings, BookAuthor, BookBlock,
    ChapterContextPacket, CommaHint, CompileRequest, CsvData, CsvPreview, DictInfo,
    DiscoveredTheme, EditorSettings, ExportOverrides, LektoratSettings, LoadedProject,
    NoteEntry, Preset, ProjectBibliography, ProjectFileMatches,
    ProjectFootnotes, ProjectLayout, ProjectMeta, ProjectQuoteConvertResult,
    ProjectQuoteFilePreview, ProjectReplaceResult, ProjectSearchOptions, ProjectTypography,
    ProjectUiConfig, ProjectVocabulary, QuoteReport, RadarHit, RadarSectionGroup, RecentEntry,
    ResourceResolver, ResourceStatusDto, RulerButtonsSettings, SnapshotInfo, SpellDictionary,
    SpellIssue, StagedCompileRequest, SynonymGroup, TaxoCard,
    TaxoProfile, ThemeAtmosphere, ThemeDesk, ThemeMechanics, ThemePreview, ThemeRuler,
    ThemeSettings, ThesaurusIndex, TypstCompiler, UiSettings, VocabularyDto, ZipSummary,
    NOTES_DIR_NAME, PROJECT_MANIFEST_NAME, VOCABULARY_FILE_NAME,
};

use crate::paths::{
    asset_base_url, plugin_entry_url, resolve_assets_dir, resolve_data_dir, theme_base_url,
    ActiveRootState,
};

#[derive(Debug, Clone, Serialize)]
pub struct OpenedFile {
    pub path: String,
    pub name: String,
    pub dir: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ChapterDto {
    pub title: String,
    pub file: String,
    pub path: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct BookBlockDto {
    #[serde(rename = "type")]
    pub block_type: String,
    pub include_in_export: bool,
    #[serde(rename = "break")]
    pub page_break: String,
    pub numbering: String,
    pub reset_page: bool,
    pub orientation: Option<String>,
    pub file: Option<String>,
    pub abs_path: Option<String>,
    pub word_count: Option<usize>,
    pub title: String,
    pub subtitle: String,
    pub section: String,
    pub header_style: Option<String>,
    pub bibliography: Option<String>,
    pub status: String,
    pub authors: Vec<BookAuthor>,
    pub id: Option<String>,
    pub filter_category: String,
    pub filter_tag: String,
    pub filter_parent: String,
    pub layout: Option<String>,
    pub fields: Vec<String>,
    pub show_portrait: bool,
    pub sort: Option<String>,
    pub columns: Option<u8>,
    pub column_gutter: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProjectDto {
    pub root_dir: String,
    pub manifest_path: String,
    pub meta: ProjectMeta,
    pub book: Vec<BookBlockDto>,
    pub chapters: Vec<ChapterDto>,
    pub layout: ProjectLayout,
    pub typography: ProjectTypography,
    pub bibliography: ProjectBibliography,
    pub footnotes: ProjectFootnotes,
    pub letter: Option<sm_core::LetterMeta>,
    pub project_ui: ProjectUiConfig,
}

#[derive(Debug, Clone, Serialize)]
struct ResourceProgressPayload {
    id: String,
    downloaded_bytes: u64,
    total_bytes: u64,
    percent: f32,
    stage: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    detail: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProjectChapterContentDto {
    pub title: String,
    pub file: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ThemeDto {
    pub id: String,
    pub name: String,
    pub description: String,
    pub mode: String,
    pub author: String,
    pub version: String,
    pub source: String,
    pub tags: Vec<String>,
    pub preview: ThemePreview,
    pub preview_image_url: Option<String>,
    pub atmosphere: ThemeAtmosphere,
    pub desk: ThemeDesk,
    pub ruler: ThemeRuler,
    pub mechanics: ThemeMechanics,
}

#[derive(Debug, Clone, Serialize)]
pub struct ThemeListDto {
    pub active_theme: String,
    pub themes: Vec<ThemeDto>,
}

#[derive(Debug, Clone, Serialize)]
pub struct LockKeyStatesDto {
    pub caps_lock: bool,
    pub num_lock: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct PluginDto {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub author: String,
    pub entry: String,
    pub entry_url: String,
    pub enabled: bool,
    pub source: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct DataDirDto {
    pub path: String,
    pub portable: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct StagedChapterInput {
    pub file: String,
    pub content: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ExportPdfRequest {
    pub preset_id: String,
    pub output_pdf: String,
    pub scope: String,
    #[serde(default)]
    pub project_path: Option<String>,
    #[serde(default)]
    pub file_path: Option<String>,
    #[serde(default)]
    pub content: Option<String>,
    #[serde(default)]
    pub staged_chapters: Option<Vec<StagedChapterInput>>,
    #[serde(default)]
    pub generated_assets: Option<HashMap<String, String>>,
    #[serde(default)]
    pub overrides: ExportOverrides,
    #[serde(default)]
    pub include_frontmatter: Option<bool>,
    #[serde(default)]
    pub batch_dir: Option<String>,
    #[serde(default)]
    pub gs_profile: Option<String>,
    #[serde(default)]
    pub icc_profile_path: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ExportPdfResponse {
    pub output_pdf: String,
    pub output_files: Vec<String>,
    pub input_bytes: Option<u64>,
    pub output_bytes: Option<u64>,
    pub warnings: Vec<String>,
}

fn update_active_root(state: &tauri::State<'_, ActiveRootState>, root: Option<PathBuf>) {
    if let Ok(mut guard) = state.0.lock() {
        *guard = root;
    }
}

#[tauri::command]
pub fn open_file(
    state: tauri::State<'_, ActiveRootState>,
    path: String,
) -> Result<OpenedFile, String> {
    let p = PathBuf::from(&path);
    let content = read_manuscript(&p).map_err(|e| e.to_string())?;
    let name = p
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.clone());
    let dir_buf = p.parent().map(PathBuf::from);
    let dir = dir_buf
        .as_ref()
        .map(|d| d.to_string_lossy().into_owned())
        .unwrap_or_default();
    if dir_buf.is_some() {
        update_active_root(&state, dir_buf);
    }
    Ok(OpenedFile {
        path,
        name,
        dir,
        content,
    })
}

#[tauri::command]
pub fn save_file(
    app: tauri::AppHandle,
    state: tauri::State<'_, ActiveRootState>,
    path: String,
    content: String,
) -> Result<(), String> {
    let p = PathBuf::from(&path);
    write_manuscript(p.as_path(), &content).map_err(|e| e.to_string())?;
    let active_root = if let Some(parent) = p.parent() {
        let dir = parent.to_path_buf();
        update_active_root(&state, Some(dir.clone()));
        Some(dir)
    } else {
        None
    };

    // Rotierender Auto-Snapshot, falls Datei zu einem Projekt gehört (non-fatal)
    if let Some(dir) = active_root {
        let proj_dir = if dir.join(PROJECT_MANIFEST_NAME).is_file() {
            Some(dir)
        } else {
            dir.parent()
                .filter(|pp| pp.join(PROJECT_MANIFEST_NAME).is_file())
                .map(PathBuf::from)
        };
        if let Some(project_root) = proj_dir {
            if let Ok(data_dir) = resolve_data_dir(&app) {
                let settings = load_settings(&data_dir.path).unwrap_or_default();
                let interval = (settings.editor.snapshot_min_interval_min as u64).max(1) * 60;
                let max_keep = (settings.editor.snapshot_max_count as usize).max(1);
                let _ = maybe_create_auto_snapshot(&project_root, interval, max_keep);
            }
        }
    }
    Ok(())
}

fn project_to_dto(loaded: LoadedProject) -> Result<ProjectDto, String> {
    let mut chapters = Vec::with_capacity(loaded.manifest.chapters.len());
    for entry in &loaded.manifest.chapters {
        let resolved = loaded.resolve_chapter(entry).map_err(|e| e.to_string())?;
        chapters.push(ChapterDto {
            title: entry.title.clone(),
            file: entry.file.clone(),
            path: resolved.to_string_lossy().into_owned(),
        });
    }
    let effective_book = loaded.manifest.effective_book();
    let mut book = Vec::with_capacity(effective_book.len());
    for blk in effective_book {
        let (abs_path, word_count) = match blk.file.as_deref().map(str::trim).filter(|s| !s.is_empty())
        {
            Some(rel) => {
                let abs = loaded
                    .resolve_project_file(rel)
                    .ok()
                    .map(|p| p.to_string_lossy().into_owned());
                let wc = loaded.count_file_words(rel);
                (abs, wc)
            }
            None => (None, None),
        };
        book.push(BookBlockDto {
            block_type: blk.block_type,
            include_in_export: blk.include_in_export,
            page_break: blk.page_break,
            numbering: blk.numbering,
            reset_page: blk.reset_page,
            orientation: blk.orientation,
            file: blk.file,
            abs_path,
            word_count,
            title: blk.title,
            subtitle: blk.subtitle,
            section: blk.section,
            header_style: blk.header_style,
            bibliography: blk.bibliography,
            status: blk.status,
            authors: blk.authors,
            id: blk.id,
            filter_category: blk.filter_category,
            filter_tag: blk.filter_tag,
            filter_parent: blk.filter_parent,
            layout: blk.layout,
            fields: blk.fields,
            show_portrait: blk.show_portrait,
            sort: blk.sort,
            columns: blk.columns,
            column_gutter: blk.column_gutter,
        });
    }
    Ok(ProjectDto {
        root_dir: loaded.root_dir.to_string_lossy().into_owned(),
        manifest_path: loaded.manifest_path.to_string_lossy().into_owned(),
        meta: loaded.manifest.project,
        book,
        chapters,
        layout: loaded.manifest.layout,
        typography: loaded.manifest.typography,
        bibliography: loaded.manifest.bibliography,
        footnotes: loaded.manifest.footnotes,
        letter: loaded.manifest.letter,
        project_ui: loaded.manifest.project_ui,
    })
}

#[tauri::command]
pub fn add_book_block(
    manifest_path: String,
    block: BookBlock,
    insert_at: Option<usize>,
) -> Result<ProjectDto, String> {
    let loaded = core_add_book_block(PathBuf::from(&manifest_path).as_path(), block, insert_at)
        .map_err(|e| e.to_string())?;
    project_to_dto(loaded)
}

#[tauri::command]
pub fn update_book_block(
    manifest_path: String,
    index: usize,
    block: BookBlock,
) -> Result<ProjectDto, String> {
    let loaded = core_update_book_block(PathBuf::from(&manifest_path).as_path(), index, block)
        .map_err(|e| e.to_string())?;
    project_to_dto(loaded)
}

#[tauri::command]
pub fn move_book_block(
    manifest_path: String,
    from_index: usize,
    to_index: usize,
) -> Result<ProjectDto, String> {
    let loaded =
        core_move_book_block(PathBuf::from(&manifest_path).as_path(), from_index, to_index)
            .map_err(|e| e.to_string())?;
    project_to_dto(loaded)
}

#[tauri::command]
pub fn remove_book_block(manifest_path: String, index: usize) -> Result<ProjectDto, String> {
    let loaded = core_remove_book_block(PathBuf::from(&manifest_path).as_path(), index)
        .map_err(|e| e.to_string())?;
    project_to_dto(loaded)
}

#[tauri::command]
pub fn list_csl_styles(
    app: tauri::AppHandle,
    project_dir: Option<String>,
) -> Result<Vec<String>, String> {
    let resolver = build_resolver(&app, project_dir.as_deref())?;
    Ok(list_available_csl_styles(&resolver))
}

// =============================================================================
// Spec 014: TaxoLang-Notizkasten, Profil-Editor, Kapitel-Radar & Hooks
// =============================================================================

#[derive(Debug, Clone, Serialize)]
pub struct TaxoListDto {
    pub profile: TaxoProfile,
    pub cards: Vec<TaxoCard>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TaxoRadarDto {
    pub hits: Vec<RadarHit>,
    pub co_occurrences: Vec<RadarSectionGroup>,
}

#[tauri::command]
pub fn taxo_list(project_dir: String) -> Result<TaxoListDto, String> {
    let (profile, cards) =
        core_list_taxo_cards(PathBuf::from(&project_dir).as_path()).map_err(|e| e.to_string())?;
    Ok(TaxoListDto { profile, cards })
}

#[tauri::command]
pub fn taxo_save_card(project_dir: String, card: TaxoCard) -> Result<TaxoCard, String> {
    core_save_taxo_card(PathBuf::from(&project_dir).as_path(), &card).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn taxo_save_raw(project_dir: String, id: String, raw: String) -> Result<TaxoCard, String> {
    core_save_taxo_card_raw(PathBuf::from(&project_dir).as_path(), &id, &raw)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn taxo_delete_card(project_dir: String, id: String) -> Result<(), String> {
    core_delete_taxo_card(PathBuf::from(&project_dir).as_path(), &id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn taxo_init_profile(project_dir: String, preset: String) -> Result<TaxoProfile, String> {
    core_init_taxo_profile(PathBuf::from(&project_dir).as_path(), &preset)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn taxo_import_external(
    project_dir: String,
    source_paths: Vec<String>,
) -> Result<Vec<TaxoCard>, String> {
    let paths: Vec<PathBuf> = source_paths.into_iter().map(PathBuf::from).collect();
    core_import_taxo_from_external(PathBuf::from(&project_dir).as_path(), &paths)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn taxo_migrate_yaml(project_dir: String, yaml_path: String) -> Result<Vec<TaxoCard>, String> {
    core_migrate_legacy_yaml(
        PathBuf::from(&project_dir).as_path(),
        PathBuf::from(&yaml_path).as_path(),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn taxo_scan_radar(
    project_dir: String,
    manifest_path: Option<String>,
    active_file: Option<String>,
    active_content: Option<String>,
    selected_card_ids: Vec<String>,
) -> Result<TaxoRadarDto, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let proj = PathBuf::from(&project_dir);
        let (_profile, cards) = core_list_taxo_cards(&proj).map_err(|e| e.to_string())?;
        if cards.is_empty() {
            return Ok(TaxoRadarDto {
                hits: Vec::new(),
                co_occurrences: Vec::new(),
            });
        }
        let mut all_hits: Vec<RadarHit> = Vec::new();
        let active_rel_norm = active_file
            .as_deref()
            .map(|f| f.replace('\\', "/"));

        if let Some(ref mp) = manifest_path {
            if let Ok(loaded) = load_project(PathBuf::from(mp).as_path()) {
                for ch in &loaded.manifest.chapters {
                    let ch_rel_norm = ch.file.replace('\\', "/");
                    let abs = match loaded.resolve_chapter(ch) {
                        Ok(p) => p,
                        Err(_) => continue,
                    };
                    let abs_norm = abs.to_string_lossy().replace('\\', "/");
                    let content = if active_rel_norm.as_deref() == Some(abs_norm.as_str())
                        || active_rel_norm.as_deref() == Some(ch_rel_norm.as_str())
                    {
                        active_content.clone().unwrap_or_default()
                    } else {
                        read_manuscript(&abs).unwrap_or_default()
                    };
                    let mut hits = scan_chapter_radar(&cards, &abs.to_string_lossy(), &ch.title, &content);
                    all_hits.append(&mut hits);
                }
            }
        } else if let Some(ref content) = active_content {
            let f = active_file.unwrap_or_else(|| "manuscript.typ".to_string());
            let mut hits = scan_chapter_radar(&cards, &f, "", content);
            all_hits.append(&mut hits);
        }

        let co_occurrences = if selected_card_ids.len() >= 2 {
            find_co_occurrences(&all_hits, &selected_card_ids)
        } else {
            Vec::new()
        };
        Ok(TaxoRadarDto {
            hits: all_hits,
            co_occurrences,
        })
    })
    .await
    .map_err(|e| format!("Kapitel-Radar fehlgeschlagen: {e}"))?
}

#[tauri::command]
pub fn taxo_build_chapter_context(
    project_dir: String,
    chapter_path: String,
    content: String,
    start_line: Option<usize>,
    end_line: Option<usize>,
) -> Result<ChapterContextPacket, String> {
    let (_profile, cards) =
        core_list_taxo_cards(PathBuf::from(&project_dir).as_path()).map_err(|e| e.to_string())?;
    let range = match (start_line, end_line) {
        (Some(s), Some(e)) if e >= s => Some((s, e)),
        _ => None,
    };
    Ok(build_chapter_context(&cards, &chapter_path, &content, range))
}

#[tauri::command]
pub fn open_project(
    state: tauri::State<'_, ActiveRootState>,
    path: String,
) -> Result<ProjectDto, String> {
    let loaded = load_project(PathBuf::from(&path).as_path()).map_err(|e| e.to_string())?;
    update_active_root(&state, Some(loaded.root_dir.clone()));
    project_to_dto(loaded)
}

#[tauri::command]
pub fn create_project(
    state: tauri::State<'_, ActiveRootState>,
    dir_path: String,
    title: String,
    author: String,
    template: Option<String>,
    default_preset: Option<String>,
) -> Result<ProjectDto, String> {
    let tpl = template.as_deref().unwrap_or("roman");
    let loaded = create_project_with_template(
        PathBuf::from(&dir_path).as_path(),
        &title,
        &author,
        tpl,
        default_preset.as_deref(),
    )
    .map_err(|e| e.to_string())?;
    update_active_root(&state, Some(loaded.root_dir.clone()));
    project_to_dto(loaded)
}

#[tauri::command]
pub fn save_project_settings(
    manifest_path: String,
    meta: Option<ProjectMeta>,
    layout: Option<ProjectLayout>,
    bibliography: Option<ProjectBibliography>,
    footnotes: Option<ProjectFootnotes>,
    project_ui: Option<ProjectUiConfig>,
    typography: Option<ProjectTypography>,
    letter: Option<sm_core::LetterMeta>,
) -> Result<ProjectDto, String> {
    let loaded = update_project_settings(
        PathBuf::from(&manifest_path).as_path(),
        meta,
        layout,
        bibliography,
        footnotes,
        project_ui,
        typography,
        letter,
    )
    .map_err(|e| e.to_string())?;
    project_to_dto(loaded)
}

#[tauri::command]
pub fn add_chapter(manifest_path: String, title: String) -> Result<ProjectDto, String> {
    let (loaded, _) = add_project_chapter(PathBuf::from(&manifest_path).as_path(), &title)
        .map_err(|e| e.to_string())?;
    project_to_dto(loaded)
}

#[tauri::command]
pub fn rename_chapter(
    manifest_path: String,
    index: usize,
    new_title: String,
) -> Result<ProjectDto, String> {
    let loaded = rename_project_chapter(PathBuf::from(&manifest_path).as_path(), index, &new_title)
        .map_err(|e| e.to_string())?;
    project_to_dto(loaded)
}

#[tauri::command]
pub fn move_chapter(
    manifest_path: String,
    index: usize,
    direction: i32,
) -> Result<ProjectDto, String> {
    let loaded = move_project_chapter(PathBuf::from(&manifest_path).as_path(), index, direction)
        .map_err(|e| e.to_string())?;
    project_to_dto(loaded)
}

#[tauri::command]
pub fn remove_chapter(manifest_path: String, index: usize) -> Result<ProjectDto, String> {
    let loaded = remove_project_chapter(PathBuf::from(&manifest_path).as_path(), index)
        .map_err(|e| e.to_string())?;
    project_to_dto(loaded)
}

#[tauri::command]
pub fn get_editor_settings(app: tauri::AppHandle) -> Result<EditorSettings, String> {
    let data_dir = resolve_data_dir(&app)?;
    let settings = load_settings(&data_dir.path).map_err(|e| e.to_string())?;
    Ok(settings.editor)
}

#[tauri::command]
pub fn save_editor_settings(app: tauri::AppHandle, editor: EditorSettings) -> Result<(), String> {
    let data_dir = resolve_data_dir(&app)?;
    let mut settings = load_settings(&data_dir.path).map_err(|e| e.to_string())?;
    settings.editor = editor;
    save_settings(&data_dir.path, &settings).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn record_recent_item(
    app: tauri::AppHandle,
    kind: String,
    path: String,
    label: String,
) -> Result<Vec<RecentEntry>, String> {
    let data_dir = resolve_data_dir(&app)?;
    let mut settings = load_settings(&data_dir.path).map_err(|e| e.to_string())?;
    push_recent_item(
        &mut settings.editor.recent_items,
        RecentEntry { kind, path, label },
        8,
    );
    save_settings(&data_dir.path, &settings).map_err(|e| e.to_string())?;
    Ok(settings.editor.recent_items)
}

#[derive(Debug, Clone, Serialize)]
pub struct NotesListDto {
    pub scope: String,
    pub dir: String,
    pub notes: Vec<NoteEntry>,
}

fn resolve_notes_dir(
    app: &tauri::AppHandle,
    project_dir: Option<&str>,
) -> Result<(String, PathBuf), String> {
    if let Some(p) = project_dir.map(str::trim).filter(|s| !s.is_empty()) {
        return Ok(("project".to_string(), PathBuf::from(p).join(NOTES_DIR_NAME)));
    }
    let data_dir = resolve_data_dir(app)?;
    Ok(("global".to_string(), data_dir.path.join(NOTES_DIR_NAME)))
}

#[tauri::command]
pub fn list_notes(
    app: tauri::AppHandle,
    project_dir: Option<String>,
) -> Result<NotesListDto, String> {
    let (scope, dir) = resolve_notes_dir(&app, project_dir.as_deref())?;
    let notes = core_list_notes(&dir).map_err(|e| e.to_string())?;
    Ok(NotesListDto {
        scope,
        dir: dir.to_string_lossy().into_owned(),
        notes,
    })
}

#[tauri::command]
pub fn read_note(
    app: tauri::AppHandle,
    project_dir: Option<String>,
    name: String,
) -> Result<String, String> {
    let (_, dir) = resolve_notes_dir(&app, project_dir.as_deref())?;
    core_read_note(&dir, &name).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn write_note(
    app: tauri::AppHandle,
    project_dir: Option<String>,
    name: String,
    content: String,
) -> Result<NoteEntry, String> {
    let (_, dir) = resolve_notes_dir(&app, project_dir.as_deref())?;
    core_write_note(&dir, &name, &content).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn rename_note(
    app: tauri::AppHandle,
    project_dir: Option<String>,
    old_name: String,
    new_name: String,
) -> Result<NoteEntry, String> {
    let (_, dir) = resolve_notes_dir(&app, project_dir.as_deref())?;
    core_rename_note(&dir, &old_name, &new_name).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_note(
    app: tauri::AppHandle,
    project_dir: Option<String>,
    name: String,
) -> Result<(), String> {
    let (_, dir) = resolve_notes_dir(&app, project_dir.as_deref())?;
    core_delete_note(&dir, &name).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn set_active_root(
    state: tauri::State<'_, ActiveRootState>,
    path: Option<String>,
) -> Result<(), String> {
    update_active_root(&state, path.map(PathBuf::from));
    Ok(())
}

#[tauri::command]
pub fn get_asset_base_url() -> String {
    asset_base_url()
}

#[tauri::command]
pub fn import_image(source_path: String, project_dir: String) -> Result<String, String> {
    core_import_image(
        PathBuf::from(&source_path).as_path(),
        PathBuf::from(&project_dir).as_path(),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn import_csv(source_path: String, project_dir: String) -> Result<CsvPreview, String> {
    core_import_csv(
        PathBuf::from(&source_path).as_path(),
        PathBuf::from(&project_dir).as_path(),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn read_csv_preview(
    project_dir: String,
    rel_path: String,
    max_rows: Option<usize>,
) -> Result<CsvPreview, String> {
    core_read_csv_preview(
        PathBuf::from(&project_dir).as_path(),
        &rel_path,
        max_rows.unwrap_or(5),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn read_csv_full(project_dir: String, rel_path: String) -> Result<CsvData, String> {
    core_read_csv_full(PathBuf::from(&project_dir).as_path(), &rel_path).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn write_csv_full(
    project_dir: String,
    rel_path: String,
    rows: Vec<Vec<String>>,
    delimiter: String,
) -> Result<(), String> {
    let delim = delimiter.chars().next().unwrap_or(';');
    core_write_csv_full(
        PathBuf::from(&project_dir).as_path(),
        &rel_path,
        &rows,
        delim,
    )
    .map_err(|e| e.to_string())
}

#[derive(Serialize)]
pub struct ProjectAssetsDto {
    pub images: Vec<String>,
    pub data_files: Vec<String>,
    pub recipes: Vec<String>,
}

fn collect_rel_files(root: &Path, dir: &Path, out: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') || name == "_sm_gen" {
            continue;
        }
        if path.is_dir() {
            collect_rel_files(root, &path, out);
        } else if path.is_file() {
            if let Ok(rel) = path.strip_prefix(root) {
                out.push(rel.to_string_lossy().replace('\\', "/"));
            }
        }
    }
}

#[tauri::command]
pub fn list_project_assets(project_dir: String) -> Result<ProjectAssetsDto, String> {
    let root = PathBuf::from(&project_dir);
    let mut images = Vec::new();
    let mut data_files = Vec::new();
    let mut recipes = Vec::new();
    if root.join("bilder").is_dir() {
        collect_rel_files(&root, &root.join("bilder"), &mut images);
    }
    if root.join("daten").is_dir() {
        collect_rel_files(&root, &root.join("daten"), &mut data_files);
    }
    if root.join("rezepte").is_dir() {
        collect_rel_files(&root, &root.join("rezepte"), &mut recipes);
    }
    images.sort();
    data_files.sort();
    recipes.sort();
    Ok(ProjectAssetsDto {
        images,
        data_files,
        recipes,
    })
}

#[tauri::command]
pub fn read_project_apparatus_cmd(
    project_dir: String,
) -> Result<sm_core::ProjectApparatusDto, String> {
    sm_core::read_project_apparatus(PathBuf::from(&project_dir).as_path())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn save_project_glossary_cmd(
    project_dir: String,
    entries: Vec<sm_core::GlossaryEntry>,
) -> Result<(), String> {
    sm_core::save_glossary_toml(PathBuf::from(&project_dir).as_path(), &entries)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn save_project_register_terms_cmd(
    project_dir: String,
    terms: Vec<sm_core::RegisterTerm>,
) -> Result<(), String> {
    sm_core::save_register_terms_toml(PathBuf::from(&project_dir).as_path(), &terms)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_project_data_files(project_dir: String) -> Result<Vec<String>, String> {
    let dir = PathBuf::from(&project_dir).join("daten");
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut files = Vec::new();
    let entries = std::fs::read_dir(&dir).map_err(|e| format!("Ordner daten/ nicht lesbar: {e}"))?;
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let ext = path
            .extension()
            .and_then(|s| s.to_str())
            .map(|s| s.to_ascii_lowercase())
            .unwrap_or_default();
        if ext == "csv" || ext == "tsv" {
            if let Some(name) = path.file_name().and_then(|s| s.to_str()) {
                files.push(format!("daten/{name}"));
            }
        }
    }
    files.sort();
    Ok(files)
}

#[tauri::command]
pub fn read_project_chapters(path: String) -> Result<Vec<ProjectChapterContentDto>, String> {
    let loaded = load_project(PathBuf::from(&path).as_path()).map_err(|e| e.to_string())?;
    let mut out = Vec::with_capacity(loaded.manifest.chapters.len());
    for entry in &loaded.manifest.chapters {
        let resolved = loaded.resolve_chapter(entry).map_err(|e| e.to_string())?;
        let content = read_manuscript(&resolved).map_err(|e| e.to_string())?;
        out.push(ProjectChapterContentDto {
            title: entry.title.clone(),
            file: entry.file.clone(),
            content,
        });
    }
    Ok(out)
}

#[tauri::command]
pub fn list_presets(app: tauri::AppHandle) -> Result<Vec<Preset>, String> {
    let assets_dir = resolve_assets_dir(&app)?;
    let data_dir = resolve_data_dir(&app)?;
    load_all_presets(&assets_dir, &data_dir.path).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_themes(app: tauri::AppHandle) -> Result<ThemeListDto, String> {
    let assets_dir = resolve_assets_dir(&app)?;
    let data_dir = resolve_data_dir(&app)?;
    let settings = load_settings(&data_dir.path).map_err(|e| e.to_string())?;
    let themes = scan_themes(&assets_dir.join("themes"), &data_dir.path.join("themes"))
        .map_err(|e| e.to_string())?;

    let active_theme = if themes.iter().any(|t| t.id == settings.active_theme) {
        settings.active_theme
    } else {
        themes
            .first()
            .map(|t| t.id.clone())
            .unwrap_or_else(|| "papier-hell".to_string())
    };

    let origin = theme_base_url();
    let theme_dtos: Vec<ThemeDto> = themes
        .into_iter()
        .map(|t| {
            let preview_image_url = find_theme_preview_image(&t, &origin);
            ThemeDto {
                id: t.id,
                name: t.name,
                description: t.description,
                mode: t.mode,
                author: t.author,
                version: t.version,
                source: t.source,
                tags: t.tags,
                preview: t.preview,
                preview_image_url,
                atmosphere: t.atmosphere,
                desk: t.desk,
                ruler: t.ruler,
                mechanics: t.mechanics,
            }
        })
        .collect();

    Ok(ThemeListDto {
        active_theme,
        themes: theme_dtos,
    })
}

fn find_theme_preview_image(theme: &DiscoveredTheme, origin: &str) -> Option<String> {
    let candidates: Vec<&str> = if let Some(ref explicit) = theme.preview.image {
        vec![explicit.as_str()]
    } else {
        vec!["preview.png", "preview.webp", "preview.jpg"]
    };

    let canon_dir = theme.dir.canonicalize().ok()?;
    for rel in candidates {
        let trimmed = rel.trim().trim_start_matches("./").replace('\\', "/");
        if trimmed.is_empty() || trimmed.starts_with('/') {
            continue;
        }
        let candidate = theme.dir.join(&trimmed);
        if candidate.is_file() {
            if let Ok(canon_file) = candidate.canonicalize() {
                if canon_file.starts_with(&canon_dir) {
                    return Some(format!("{origin}/{}/{}", theme.id, trimmed));
                }
            }
        }
    }
    None
}

#[tauri::command]
pub fn load_theme_css(
    app: tauri::AppHandle,
    engine: tauri::State<'_, AudioEngine>,
    id: String,
    persist: Option<bool>,
) -> Result<String, String> {
    let assets_dir = resolve_assets_dir(&app)?;
    let data_dir = resolve_data_dir(&app)?;
    let themes = scan_themes(&assets_dir.join("themes"), &data_dir.path.join("themes"))
        .map_err(|e| e.to_string())?;
    let raw_css = core_load_theme_css(&themes, &id).map_err(|e| e.to_string())?;
    let css = rewrite_theme_css_urls(&raw_css, &id, &theme_base_url());

    let mut settings = load_settings(&data_dir.path).map_err(|e| e.to_string())?;
    if persist.unwrap_or(true) {
        settings.active_theme = id.clone();
        save_settings(&data_dir.path, &settings).map_err(|e| e.to_string())?;
    }
    if settings.atmosphere.ambience_preset == "auto" {
        let _ = sync_audio_engine(&app, &engine, &id, &settings.atmosphere);
    }

    Ok(css)
}

#[tauri::command]
pub fn list_plugins(app: tauri::AppHandle) -> Result<Vec<PluginDto>, String> {
    let assets_dir = resolve_assets_dir(&app)?;
    let data_dir = resolve_data_dir(&app)?;
    let settings = load_settings(&data_dir.path).map_err(|e| e.to_string())?;
    let plugins = scan_plugins(
        &assets_dir.join("plugins"),
        &data_dir.path.join("plugins"),
        &settings.plugin_states,
    )
    .map_err(|e| e.to_string())?;

    Ok(plugins
        .into_iter()
        .map(|p| {
            let entry_url = plugin_entry_url(&p.id, &p.entry);
            PluginDto {
                id: p.id,
                name: p.name,
                version: p.version,
                description: p.description,
                author: p.author,
                entry: p.entry,
                entry_url,
                enabled: p.enabled,
                source: p.source,
            }
        })
        .collect())
}

#[tauri::command]
pub fn set_plugin_enabled(
    app: tauri::AppHandle,
    id: String,
    enabled: bool,
) -> Result<(), String> {
    sm_core::validate_id(&id).map_err(|e| e.to_string())?;
    let data_dir = resolve_data_dir(&app)?;
    let mut settings = load_settings(&data_dir.path).map_err(|e| e.to_string())?;
    settings.plugin_states.insert(id, enabled);
    save_settings(&data_dir.path, &settings).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn read_plugin_config(app: tauri::AppHandle, id: String) -> Result<JsonValue, String> {
    let data_dir = resolve_data_dir(&app)?;
    core_read_plugin_config(&data_dir.path, &id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn write_plugin_config(
    app: tauri::AppHandle,
    id: String,
    config: JsonValue,
) -> Result<(), String> {
    let data_dir = resolve_data_dir(&app)?;
    core_write_plugin_config(&data_dir.path, &id, &config).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_data_dir_info(app: tauri::AppHandle) -> Result<DataDirDto, String> {
    let info = resolve_data_dir(&app)?;
    Ok(DataDirDto {
        path: info.path.to_string_lossy().into_owned(),
        portable: info.portable,
    })
}

fn resolve_effective_ambience_preset(
    app: &tauri::AppHandle,
    active_theme_id: &str,
    configured: &str,
) -> String {
    let trimmed = configured.trim();
    if !trimmed.is_empty() && !trimmed.eq_ignore_ascii_case("auto") {
        return normalize_ambience_preset(trimmed).to_string();
    }
    if let (Ok(assets_dir), Ok(data_dir)) = (resolve_assets_dir(app), resolve_data_dir(app)) {
        if let Ok(themes) = scan_themes(&assets_dir.join("themes"), &data_dir.path.join("themes")) {
            if let Some(theme) = themes.iter().find(|t| t.id == active_theme_id) {
                if let Some(preset) = theme.atmosphere.ambience_preset.as_deref() {
                    return normalize_ambience_preset(preset).to_string();
                }
            }
        }
    }
    "soft_room".to_string()
}

fn sync_audio_engine(
    app: &tauri::AppHandle,
    engine: &AudioEngine,
    active_theme_id: &str,
    atmo: &AtmosphereSettings,
) -> Result<(), String> {
    let assets_dir = resolve_assets_dir(app)?;
    let data_dir = resolve_data_dir(app)?;
    let ambience_preset =
        resolve_effective_ambience_preset(app, active_theme_id, &atmo.ambience_preset);
    let cfg = AudioConfig {
        enabled: atmo.master_enabled && atmo.sound_enabled,
        volume: atmo.volume,
        profile: atmo.sound_profile.clone(),
        ambience_enabled: atmo.master_enabled && atmo.ambience_enabled,
        ambience_volume: atmo.ambience_volume,
        ambience_preset,
        ui_clicks_enabled: atmo.master_enabled && atmo.ui_clicks_enabled,
    };
    engine.set_config(cfg, assets_dir.join("sounds"), data_dir.path.join("sounds"));
    Ok(())
}

#[tauri::command]
pub fn audio_trigger_key(
    engine: tauri::State<'_, AudioEngine>,
    kind: KeySoundKind,
) -> Result<(), String> {
    engine.trigger_key(kind);
    Ok(())
}

#[tauri::command]
pub fn audio_trigger_ui_click(
    engine: tauri::State<'_, AudioEngine>,
    style: UiClickStyle,
) -> Result<(), String> {
    engine.trigger_ui_click(style);
    Ok(())
}

#[tauri::command]
pub fn get_ruler_buttons(app: tauri::AppHandle) -> Result<RulerButtonsSettings, String> {
    let data_dir = resolve_data_dir(&app)?;
    let settings = load_settings(&data_dir.path).map_err(|e| e.to_string())?;
    Ok(settings.ruler.buttons)
}

#[tauri::command]
pub fn save_ruler_buttons(
    app: tauri::AppHandle,
    buttons: RulerButtonsSettings,
) -> Result<(), String> {
    let data_dir = resolve_data_dir(&app)?;
    let mut settings = load_settings(&data_dir.path).map_err(|e| e.to_string())?;
    settings.ruler.buttons = buttons;
    save_settings(&data_dir.path, &settings).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_resources(app: tauri::AppHandle) -> Result<Vec<ResourceStatusDto>, String> {
    let assets_dir = resolve_assets_dir(&app)?;
    let data_dir = resolve_data_dir(&app)?;
    list_resources_with_status(&assets_dir, &data_dir.path).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn download_resource(app: tauri::AppHandle, id: String) -> Result<String, String> {
    use std::io::Write;
    let assets_dir = resolve_assets_dir(&app)?;
    let data_dir = resolve_data_dir(&app)?;
    let manifest = load_resource_manifest(&assets_dir).map_err(|e| e.to_string())?;
    let entry = manifest
        .into_iter()
        .find(|e| e.id == id)
        .ok_or_else(|| format!("Unbekannte Ressource: '{id}'"))?;

    validate_resource_entry_hashes(&entry).map_err(|e| e.to_string())?;

    let tmp_dir = data_dir.path.join(".downloads");
    std::fs::create_dir_all(&tmp_dir).map_err(|e| e.to_string())?;

    let client = reqwest::Client::builder()
        .user_agent("SchreibmaschineRS/0.5")
        .build()
        .map_err(|e| format!("HTTP-Client-Fehler: {e}"))?;

    let (installed_dir, total_downloaded, total_expected) = if !entry.files.is_empty() {
        let total_expected: u64 = entry.files.iter().map(|f| f.size_bytes).sum();
        let mut downloaded = 0u64;
        let mut parts: Vec<(sm_core::ResourceFileSpec, PathBuf)> =
            Vec::with_capacity(entry.files.len());
        let file_count = entry.files.len();

        for (idx, spec) in entry.files.iter().enumerate() {
            let detail = Some(format!("{}/{}", idx + 1, file_count));
            let tmp_file = tmp_dir.join(format!("{}_{}.part", entry.id, idx));
            let mut resp = match client.get(&spec.url).send().await {
                Ok(r) => r,
                Err(e) => {
                    for (_, p) in &parts {
                        let _ = std::fs::remove_file(p);
                    }
                    return Err(format!("Download fehlgeschlagen ({}): {e}", spec.filename));
                }
            };
            if !resp.status().is_success() {
                for (_, p) in &parts {
                    let _ = std::fs::remove_file(p);
                }
                return Err(format!(
                    "Server meldete HTTP {} für {}.",
                    resp.status(),
                    spec.filename
                ));
            }
            let mut file = match std::fs::File::create(&tmp_file) {
                Ok(f) => f,
                Err(e) => {
                    for (_, p) in &parts {
                        let _ = std::fs::remove_file(p);
                    }
                    return Err(e.to_string());
                }
            };
            parts.push((spec.clone(), tmp_file.clone()));

            loop {
                let chunk = match resp.chunk().await {
                    Ok(Some(c)) => c,
                    Ok(None) => break,
                    Err(e) => {
                        for (_, p) in &parts {
                            let _ = std::fs::remove_file(p);
                        }
                        return Err(format!("Download unterbrochen ({}): {e}", spec.filename));
                    }
                };
                if let Err(e) = file.write_all(&chunk) {
                    for (_, p) in &parts {
                        let _ = std::fs::remove_file(p);
                    }
                    return Err(e.to_string());
                }
                downloaded += chunk.len() as u64;
                let pct = if total_expected > 0 {
                    ((downloaded as f32) / (total_expected as f32)).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let _ = app.emit(
                    "sm://resource-progress",
                    ResourceProgressPayload {
                        id: entry.id.clone(),
                        downloaded_bytes: downloaded,
                        total_bytes: total_expected,
                        percent: pct,
                        stage: "downloading".to_string(),
                        detail: detail.clone(),
                    },
                );
            }
            drop(file);
        }

        let _ = app.emit(
            "sm://resource-progress",
            ResourceProgressPayload {
                id: entry.id.clone(),
                downloaded_bytes: downloaded,
                total_bytes: total_expected,
                percent: 1.0,
                stage: "verifying".to_string(),
                detail: None,
            },
        );

        let installed = install_verified_resource_files(&entry, &parts, &data_dir.path)
            .map_err(|e| e.to_string())?;
        (installed, downloaded, total_expected)
    } else {
        let tmp_file = tmp_dir.join(format!("{}.part", entry.id));
        let mut resp = client
            .get(&entry.url)
            .send()
            .await
            .map_err(|e| format!("Download fehlgeschlagen: {e}"))?;
        if !resp.status().is_success() {
            return Err(format!("Server meldete HTTP {}.", resp.status()));
        }
        let total_bytes = resp.content_length().unwrap_or(entry.size_bytes);
        let mut file = std::fs::File::create(&tmp_file).map_err(|e| e.to_string())?;
        let mut downloaded = 0u64;

        loop {
            let chunk = match resp.chunk().await {
                Ok(Some(c)) => c,
                Ok(None) => break,
                Err(e) => {
                    drop(file);
                    let _ = std::fs::remove_file(&tmp_file);
                    return Err(format!("Download unterbrochen: {e}"));
                }
            };
            if let Err(e) = file.write_all(&chunk) {
                drop(file);
                let _ = std::fs::remove_file(&tmp_file);
                return Err(e.to_string());
            }
            downloaded += chunk.len() as u64;
            let pct = if total_bytes > 0 {
                ((downloaded as f32) / (total_bytes as f32)).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let _ = app.emit(
                "sm://resource-progress",
                ResourceProgressPayload {
                    id: entry.id.clone(),
                    downloaded_bytes: downloaded,
                    total_bytes,
                    percent: pct,
                    stage: "downloading".to_string(),
                    detail: None,
                },
            );
        }
        drop(file);

        let _ = app.emit(
            "sm://resource-progress",
            ResourceProgressPayload {
                id: entry.id.clone(),
                downloaded_bytes: downloaded,
                total_bytes,
                percent: 1.0,
                stage: "verifying".to_string(),
                detail: None,
            },
        );

        let installed = install_verified_resource_from_file(&entry, &tmp_file, &data_dir.path)
            .map_err(|e| e.to_string())?;
        (installed, downloaded, total_bytes)
    };

    if let Some(lektorat) = app.try_state::<LektoratState>() {
        lektorat.invalidate();
    }

    let _ = app.emit(
        "sm://resource-progress",
        ResourceProgressPayload {
            id: entry.id.clone(),
            downloaded_bytes: total_downloaded,
            total_bytes: total_expected,
            percent: 1.0,
            stage: "done".to_string(),
            detail: None,
        },
    );

    Ok(installed_dir.to_string_lossy().into_owned())
}

#[tauri::command]
pub fn remove_resource(app: tauri::AppHandle, id: String) -> Result<(), String> {
    let assets_dir = resolve_assets_dir(&app)?;
    let data_dir = resolve_data_dir(&app)?;
    core_remove_resource(&assets_dir, &data_dir.path, &id).map_err(|e| e.to_string())?;
    if let Some(lektorat) = app.try_state::<LektoratState>() {
        lektorat.invalidate();
    }
    Ok(())
}

// =============================================================================
// Spec 011: Lektorat Basis (Rechtschreibung, Vocabulary, OpenThesaurus, Stil,
//           Mikrotypografie & Browser-Nachschlagen)
// =============================================================================

#[derive(Default)]
struct SpellCacheEntry {
    key: String,
    info: Option<DictInfo>,
    dict: Option<Arc<SpellDictionary>>,
}

#[derive(Default)]
struct ThesaurusCacheEntry {
    path: Option<PathBuf>,
    index: Option<Arc<ThesaurusIndex>>,
}

#[derive(Default)]
pub struct LektoratState {
    spell: Mutex<SpellCacheEntry>,
    thesaurus: Mutex<ThesaurusCacheEntry>,
}

impl LektoratState {
    pub fn invalidate(&self) {
        if let Ok(mut s) = self.spell.lock() {
            *s = SpellCacheEntry::default();
        }
        if let Ok(mut t) = self.thesaurus.lock() {
            *t = ThesaurusCacheEntry::default();
        }
    }

    fn get_or_load_dict(
        &self,
        resolver: &ResourceResolver,
        project_dir: Option<&str>,
        lang: &str,
    ) -> Result<Option<(DictInfo, Arc<SpellDictionary>)>, String> {
        let key = format!("{}::{}", project_dir.unwrap_or(""), lang.trim());
        {
            let guard = self.spell.lock().map_err(|_| "Spellcheck-Lock fehlgeschlagen.".to_string())?;
            if guard.key == key {
                return Ok(match (&guard.info, &guard.dict) {
                    (Some(info), Some(dict)) => Some((info.clone(), Arc::clone(dict))),
                    _ => None,
                });
            }
        }
        let loaded = load_dictionary(resolver, lang).map_err(|e| e.to_string())?;
        let wrapped = loaded.map(|(info, dict)| (info, Arc::new(dict)));
        let mut guard = self.spell.lock().map_err(|_| "Spellcheck-Lock fehlgeschlagen.".to_string())?;
        guard.key = key;
        match &wrapped {
            Some((info, dict)) => {
                guard.info = Some(info.clone());
                guard.dict = Some(Arc::clone(dict));
            }
            None => {
                guard.info = None;
                guard.dict = None;
            }
        }
        Ok(wrapped)
    }

    fn get_or_load_thesaurus(
        &self,
        resolver: &ResourceResolver,
    ) -> Result<Option<Arc<ThesaurusIndex>>, String> {
        let found = find_thesaurus_file(resolver).map_err(|e| e.to_string())?;
        let Some(path) = found else {
            return Ok(None);
        };
        {
            let guard = self
                .thesaurus
                .lock()
                .map_err(|_| "Thesaurus-Lock fehlgeschlagen.".to_string())?;
            if guard.path.as_ref() == Some(&path) {
                return Ok(guard.index.clone());
            }
        }
        let index = Arc::new(ThesaurusIndex::from_file(&path).map_err(|e| e.to_string())?);
        let mut guard = self
            .thesaurus
            .lock()
            .map_err(|_| "Thesaurus-Lock fehlgeschlagen.".to_string())?;
        guard.path = Some(path);
        guard.index = Some(Arc::clone(&index));
        Ok(Some(index))
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct SpellcheckResponseDto {
    pub dict_found: bool,
    pub dict_info: Option<DictInfo>,
    pub issues: Vec<SpellIssue>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SynonymLookupDto {
    pub thesaurus_found: bool,
    pub groups: Vec<SynonymGroup>,
}

fn build_resolver(app: &tauri::AppHandle, project_dir: Option<&str>) -> Result<ResourceResolver, String> {
    let assets_dir = resolve_assets_dir(app)?;
    let data_dir = resolve_data_dir(app)?;
    let proj = project_dir
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(PathBuf::from);
    Ok(ResourceResolver::new(proj, data_dir.path, assets_dir))
}

#[tauri::command]
pub fn get_lektorat_settings(app: tauri::AppHandle) -> Result<LektoratSettings, String> {
    let data_dir = resolve_data_dir(&app)?;
    let settings = load_settings(&data_dir.path).map_err(|e| e.to_string())?;
    Ok(settings.lektorat)
}

#[tauri::command]
pub fn save_lektorat_settings(
    app: tauri::AppHandle,
    lektorat: LektoratSettings,
) -> Result<(), String> {
    let data_dir = resolve_data_dir(&app)?;
    let mut settings = load_settings(&data_dir.path).map_err(|e| e.to_string())?;
    settings.lektorat = lektorat;
    save_settings(&data_dir.path, &settings).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_dictionaries(
    app: tauri::AppHandle,
    project_dir: Option<String>,
) -> Result<Vec<DictInfo>, String> {
    let resolver = build_resolver(&app, project_dir.as_deref())?;
    list_available_dictionaries(&resolver).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn spellcheck_document(
    app: tauri::AppHandle,
    text: String,
    lang: String,
    project_dir: Option<String>,
) -> Result<SpellcheckResponseDto, String> {
    let resolver = build_resolver(&app, project_dir.as_deref())?;
    let data_dir = resolve_data_dir(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<LektoratState>();
        let loaded = state.get_or_load_dict(&resolver, project_dir.as_deref(), &lang)?;
        let Some((info, dict)) = loaded else {
            return Ok(SpellcheckResponseDto {
                dict_found: false,
                dict_info: None,
                issues: Vec::new(),
            });
        };
        let proj = project_dir
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(PathBuf::from);
        let vocab = ProjectVocabulary::load(proj.as_deref(), &data_dir.path)
            .map_err(|e| e.to_string())?;
        let issues = check_text_spelling(&dict, &vocab, &text, 400);
        Ok(SpellcheckResponseDto {
            dict_found: true,
            dict_info: Some(info),
            issues,
        })
    })
    .await
    .map_err(|e| format!("Rechtschreibprüfung fehlgeschlagen: {e}"))?
}

#[tauri::command]
pub async fn spellcheck_suggest(
    app: tauri::AppHandle,
    word: String,
    lang: String,
    project_dir: Option<String>,
) -> Result<Vec<String>, String> {
    let resolver = build_resolver(&app, project_dir.as_deref())?;
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<LektoratState>();
        let loaded = state.get_or_load_dict(&resolver, project_dir.as_deref(), &lang)?;
        let Some((_info, dict)) = loaded else {
            return Ok(Vec::new());
        };
        Ok(suggest_word(&dict, &word, 6))
    })
    .await
    .map_err(|e| format!("Vorschlagssuche fehlgeschlagen: {e}"))?
}

#[tauri::command]
pub fn get_vocabulary(
    app: tauri::AppHandle,
    project_dir: Option<String>,
) -> Result<VocabularyDto, String> {
    let data_dir = resolve_data_dir(&app)?;
    let proj = project_dir
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(PathBuf::from);
    let vocab =
        ProjectVocabulary::load(proj.as_deref(), &data_dir.path).map_err(|e| e.to_string())?;
    Ok(vocab.to_dto())
}

#[tauri::command]
pub fn add_vocabulary_word(
    app: tauri::AppHandle,
    scope: String,
    word: String,
    project_dir: Option<String>,
) -> Result<VocabularyDto, String> {
    let data_dir = resolve_data_dir(&app)?;
    let proj = project_dir
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(PathBuf::from);
    let target = if scope == "project" {
        let dir = proj
            .as_ref()
            .ok_or_else(|| "Kein Projektordner für Projektwörterbuch geöffnet.".to_string())?;
        dir.join(VOCABULARY_FILE_NAME)
    } else {
        data_dir.path.join(VOCABULARY_FILE_NAME)
    };
    add_word_to_file(&target, &word).map_err(|e| e.to_string())?;
    let vocab =
        ProjectVocabulary::load(proj.as_deref(), &data_dir.path).map_err(|e| e.to_string())?;
    Ok(vocab.to_dto())
}

#[tauri::command]
pub fn remove_vocabulary_word(
    app: tauri::AppHandle,
    scope: String,
    word: String,
    project_dir: Option<String>,
) -> Result<VocabularyDto, String> {
    let data_dir = resolve_data_dir(&app)?;
    let proj = project_dir
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(PathBuf::from);
    let target = if scope == "project" {
        let dir = proj
            .as_ref()
            .ok_or_else(|| "Kein Projektordner geöffnet.".to_string())?;
        dir.join(VOCABULARY_FILE_NAME)
    } else {
        data_dir.path.join(VOCABULARY_FILE_NAME)
    };
    remove_word_from_file(&target, &word).map_err(|e| e.to_string())?;
    let vocab =
        ProjectVocabulary::load(proj.as_deref(), &data_dir.path).map_err(|e| e.to_string())?;
    Ok(vocab.to_dto())
}

#[tauri::command]
pub async fn lookup_synonyms(
    app: tauri::AppHandle,
    word: String,
    project_dir: Option<String>,
) -> Result<SynonymLookupDto, String> {
    let resolver = build_resolver(&app, project_dir.as_deref())?;
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<LektoratState>();
        let Some(index) = state.get_or_load_thesaurus(&resolver)? else {
            return Ok(SynonymLookupDto {
                thesaurus_found: false,
                groups: Vec::new(),
            });
        };
        Ok(SynonymLookupDto {
            thesaurus_found: true,
            groups: index.lookup(&word),
        })
    })
    .await
    .map_err(|e| format!("Synonym-Suche fehlgeschlagen: {e}"))?
}

#[tauri::command]
pub fn read_style_marotten(
    app: tauri::AppHandle,
    project_dir: Option<String>,
) -> Result<Vec<String>, String> {
    let data_dir = resolve_data_dir(&app)?;
    let proj = project_dir
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(PathBuf::from);
    Ok(load_style_marotten(proj.as_deref(), &data_dir.path))
}

#[tauri::command]
pub fn open_lookup_url(
    app: tauri::AppHandle,
    template: String,
    word: String,
) -> Result<(), String> {
    let url = build_lookup_url(&template, &word).map_err(|e| e.to_string())?;
    app.opener()
        .open_url(&url, None::<&str>)
        .map_err(|e| format!("Browser konnte nicht geöffnet werden: {e}"))
}

#[tauri::command]
pub fn open_dicts_folder(app: tauri::AppHandle) -> Result<(), String> {
    let data_dir = resolve_data_dir(&app)?;
    let dicts = data_dir.path.join("dicts");
    std::fs::create_dir_all(&dicts).map_err(|e| e.to_string())?;
    app.opener()
        .open_path(dicts.to_string_lossy().into_owned(), None::<&str>)
        .map_err(|e| format!("Wörterbuch-Ordner konnte nicht geöffnet werden: {e}"))
}

// =============================================================================
// Spec 012: 80/20-Kommavorschläge, Anführungszeichen-Zustandsautomat &
//           interaktiver Zitate- & Beleg-Prüfer
// =============================================================================

#[tauri::command]
pub async fn analyze_commas(text: String) -> Result<Vec<CommaHint>, String> {
    tauri::async_runtime::spawn_blocking(move || Ok(core_analyze_commas(&text)))
        .await
        .map_err(|e| format!("Komma-Prüfung fehlgeschlagen: {e}"))?
}

#[tauri::command]
pub async fn analyze_quotes(
    text: String,
    lang: Option<String>,
    project_quotes: Option<String>,
) -> Result<QuoteReport, String> {
    tauri::async_runtime::spawn_blocking(move || {
        Ok(core_analyze_quotes(
            &text,
            lang.as_deref(),
            project_quotes.as_deref(),
        ))
    })
    .await
    .map_err(|e| format!("Zitate-Prüfung fehlgeschlagen: {e}"))?
}

#[tauri::command]
pub async fn preview_project_quotes(
    manifest_path: String,
    target_style: String,
) -> Result<Vec<ProjectQuoteFilePreview>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let loaded =
            load_project(PathBuf::from(&manifest_path).as_path()).map_err(|e| e.to_string())?;
        preview_project_quote_conversion(&loaded, &target_style).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| format!("Projekt-Vorschau fehlgeschlagen: {e}"))?
}

#[tauri::command]
pub async fn convert_project_quotes(
    app: tauri::AppHandle,
    manifest_path: String,
    target_style: String,
) -> Result<ProjectQuoteConvertResult, String> {
    let max_keep = resolve_data_dir(&app)
        .ok()
        .and_then(|d| load_settings(&d.path).ok())
        .map(|s| s.editor.snapshot_max_count as usize)
        .unwrap_or(20);
    tauri::async_runtime::spawn_blocking(move || {
        let loaded =
            load_project(PathBuf::from(&manifest_path).as_path()).map_err(|e| e.to_string())?;
        apply_project_quote_conversion(&loaded, &target_style, max_keep).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| format!("Projekt-Umstellung fehlgeschlagen: {e}"))?
}

#[tauri::command]
pub fn list_snapshots(project_dir: String) -> Result<Vec<SnapshotInfo>, String> {
    core_list_snapshots(PathBuf::from(&project_dir).as_path()).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_snapshot_files(
    project_dir: String,
    snapshot_id: String,
) -> Result<Vec<String>, String> {
    core_list_snapshot_files(PathBuf::from(&project_dir).as_path(), &snapshot_id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn create_snapshot(
    app: tauri::AppHandle,
    project_dir: String,
    reason: Option<String>,
) -> Result<SnapshotInfo, String> {
    let max_keep = resolve_data_dir(&app)
        .ok()
        .and_then(|d| load_settings(&d.path).ok())
        .map(|s| s.editor.snapshot_max_count as usize)
        .unwrap_or(20);
    core_create_snapshot(
        PathBuf::from(&project_dir).as_path(),
        reason.as_deref().unwrap_or("manual"),
        max_keep,
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn restore_snapshot(
    app: tauri::AppHandle,
    project_dir: String,
    snapshot_id: String,
    single_file: Option<String>,
) -> Result<SnapshotInfo, String> {
    let max_keep = resolve_data_dir(&app)
        .ok()
        .and_then(|d| load_settings(&d.path).ok())
        .map(|s| s.editor.snapshot_max_count as usize)
        .unwrap_or(20);
    core_restore_snapshot(
        PathBuf::from(&project_dir).as_path(),
        &snapshot_id,
        single_file.as_deref(),
        max_keep,
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn export_project_zip(
    project_dir: String,
    target_zip: String,
) -> Result<ZipSummary, String> {
    core_export_project_zip(
        PathBuf::from(&project_dir).as_path(),
        PathBuf::from(&target_zip).as_path(),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn import_project_zip(
    state: tauri::State<'_, ActiveRootState>,
    zip_path: String,
    target_dir: String,
) -> Result<ProjectDto, String> {
    let loaded = core_import_project_zip(
        PathBuf::from(&zip_path).as_path(),
        PathBuf::from(&target_dir).as_path(),
    )
    .map_err(|e| e.to_string())?;
    update_active_root(&state, Some(loaded.root_dir.clone()));
    project_to_dto(loaded)
}

#[tauri::command]
pub fn search_project(
    manifest_path: String,
    opts: ProjectSearchOptions,
) -> Result<Vec<ProjectFileMatches>, String> {
    let loaded = load_project(PathBuf::from(&manifest_path).as_path()).map_err(|e| e.to_string())?;
    core_search_project(&loaded, &opts).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn replace_in_project(
    app: tauri::AppHandle,
    manifest_path: String,
    opts: ProjectSearchOptions,
    replacement: String,
) -> Result<ProjectReplaceResult, String> {
    let max_keep = resolve_data_dir(&app)
        .ok()
        .and_then(|d| load_settings(&d.path).ok())
        .map(|s| s.editor.snapshot_max_count as usize)
        .unwrap_or(20);
    let loaded = load_project(PathBuf::from(&manifest_path).as_path()).map_err(|e| e.to_string())?;
    core_replace_in_project(&loaded, &opts, &replacement, max_keep).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn audio_set_config(
    app: tauri::AppHandle,
    engine: tauri::State<'_, AudioEngine>,
    config: AudioConfig,
) -> Result<(), String> {
    let assets_dir = resolve_assets_dir(&app)?;
    let data_dir = resolve_data_dir(&app)?;
    engine.set_config(config, assets_dir.join("sounds"), data_dir.path.join("sounds"));
    Ok(())
}

#[tauri::command]
pub fn audio_list_profiles(app: tauri::AppHandle) -> Result<Vec<DiscoveredSoundProfile>, String> {
    let assets_dir = resolve_assets_dir(&app)?;
    let data_dir = resolve_data_dir(&app)?;
    Ok(scan_sound_profiles(
        &assets_dir.join("sounds"),
        &data_dir.path.join("sounds"),
    ))
}

#[tauri::command]
pub fn audio_list_ambience_presets() -> Vec<AmbiencePresetInfo> {
    list_ambience_presets()
}

#[tauri::command]
pub fn get_atmosphere_settings(
    app: tauri::AppHandle,
    engine: tauri::State<'_, AudioEngine>,
) -> Result<AtmosphereSettings, String> {
    let data_dir = resolve_data_dir(&app)?;
    let settings = load_settings(&data_dir.path).map_err(|e| e.to_string())?;
    sync_audio_engine(&app, &engine, &settings.active_theme, &settings.atmosphere)?;
    Ok(settings.atmosphere)
}

#[tauri::command]
pub fn save_atmosphere_settings(
    app: tauri::AppHandle,
    engine: tauri::State<'_, AudioEngine>,
    atmosphere: AtmosphereSettings,
) -> Result<(), String> {
    let data_dir = resolve_data_dir(&app)?;
    let mut settings = load_settings(&data_dir.path).map_err(|e| e.to_string())?;
    settings.atmosphere = atmosphere;
    save_settings(&data_dir.path, &settings).map_err(|e| e.to_string())?;
    sync_audio_engine(&app, &engine, &settings.active_theme, &settings.atmosphere)?;
    Ok(())
}

fn fill_project_meta_overrides(overrides: &mut ExportOverrides, loaded: &LoadedProject) {
    let meta = &loaded.manifest.project;
    if overrides.title.as_deref().unwrap_or("").is_empty() {
        overrides.title = Some(meta.title.clone());
    }
    if overrides.subtitle.as_deref().unwrap_or("").is_empty() {
        overrides.subtitle = Some(meta.subtitle.clone());
    }
    if overrides.author.as_deref().unwrap_or("").is_empty() {
        overrides.author = Some(meta.author.clone());
    }
    if overrides.editor.as_deref().unwrap_or("").is_empty() {
        overrides.editor = Some(meta.editor.clone());
    }
    if overrides.volume.as_deref().unwrap_or("").is_empty() {
        overrides.volume = Some(meta.volume.clone());
    }
    if overrides.isbn.as_deref().unwrap_or("").is_empty() {
        overrides.isbn = Some(meta.isbn.clone());
    }
    if overrides.lang.as_deref().unwrap_or("").is_empty() {
        overrides.lang = Some(meta.lang.clone());
    }
    let fn_cfg = &loaded.manifest.footnotes;
    if overrides.footnote_numbering.as_deref().unwrap_or("").is_empty() {
        overrides.footnote_numbering = Some(fn_cfg.numbering.clone());
    }
    if overrides.footnote_style.as_deref().unwrap_or("").is_empty() {
        overrides.footnote_style = Some(fn_cfg.style.clone());
    }
    if overrides
        .footnote_hanging_indent
        .as_deref()
        .unwrap_or("")
        .is_empty()
    {
        overrides.footnote_hanging_indent = Some(fn_cfg.hanging_indent.clone());
    }
    let layout_ov = &loaded.manifest.layout.overrides;
    if overrides
        .chapter_start
        .as_deref()
        .unwrap_or("")
        .is_empty()
    {
        if let Some(ref cs) = layout_ov.chapter_start {
            overrides.chapter_start = Some(cs.clone());
        }
    }
    if overrides.columns.is_none() {
        overrides.columns = layout_ov.columns;
    }
    if overrides
        .column_gutter
        .as_deref()
        .unwrap_or("")
        .is_empty()
    {
        if let Some(ref g) = layout_ov.column_gutter {
            overrides.column_gutter = Some(g.clone());
        }
    }
    // Spec 027: Projekt-Standards für Tabellen & Rezepte (explizite Export-Overrides behalten Vorrang)
    if overrides.table_border.is_none() {
        overrides.table_border = layout_ov.table_border.clone();
    }
    if overrides.table_zebra.is_none() {
        overrides.table_zebra = layout_ov.table_zebra.clone();
    }
    if overrides.table_header_bg.is_none() {
        overrides.table_header_bg = layout_ov.table_header_bg.clone();
    }
    if overrides.table_zebra_bg.is_none() {
        overrides.table_zebra_bg = layout_ov.table_zebra_bg.clone();
    }
    if overrides.table_density.is_none() {
        overrides.table_density = layout_ov.table_density.clone();
    }
    if overrides.table_stroke_width.is_none() {
        overrides.table_stroke_width = layout_ov.table_stroke_width.clone();
    }
    if overrides.table_caption_pos.is_none() {
        overrides.table_caption_pos = layout_ov.table_caption_pos.clone();
    }
    if overrides.table_full_width.is_none() {
        overrides.table_full_width = layout_ov.table_full_width;
    }
    if overrides.table_footer_hl.is_none() {
        overrides.table_footer_hl = layout_ov.table_footer_hl;
    }
    if overrides.rezept_layout.is_none() {
        overrides.rezept_layout = layout_ov.rezept_layout.clone();
    }
    if overrides.rezept_text_stil.is_none() {
        overrides.rezept_text_stil = layout_ov.rezept_text_stil.clone();
    }
    if overrides.rezept_spalte.is_none() {
        overrides.rezept_spalte = layout_ov.rezept_spalte.clone();
    }
    if overrides.rezept_akzent.is_none() {
        overrides.rezept_akzent = layout_ov.rezept_akzent.clone();
    }
    if overrides.rezept_sw.is_none() {
        overrides.rezept_sw = layout_ov.rezept_sw;
    }
    if overrides.rezept_bild_pos.is_none() {
        overrides.rezept_bild_pos = layout_ov.rezept_bild_pos.clone();
    }
    if overrides.rezept_zeiten.is_none() {
        overrides.rezept_zeiten = layout_ov.rezept_zeiten;
    }
    if overrides.rezept_geschirr.is_none() {
        overrides.rezept_geschirr = layout_ov.rezept_geschirr;
    }
    if overrides.rezept_tags.is_none() {
        overrides.rezept_tags = layout_ov.rezept_tags;
    }
    if overrides.rezept_hervorhebung.is_none() {
        overrides.rezept_hervorhebung = layout_ov.rezept_hervorhebung;
    }
    // Spec 023: Getrennte Projekt-Schriften & Setzkasten-Standards
    if overrides.heading_font.is_none() {
        overrides.heading_font = layout_ov.heading_font.clone();
    }
    if overrides.body_font.is_none() {
        overrides.body_font = layout_ov.body_font.clone().or_else(|| layout_ov.font.clone());
    }
    if overrides.setzkasten_paket.is_none() {
        overrides.setzkasten_paket = layout_ov.setzkasten_paket.clone();
    }
    if overrides.setzkasten_color_mode.is_none() {
        overrides.setzkasten_color_mode = layout_ov.setzkasten_color_mode.clone();
    }
    if overrides.setzkasten_initial_style.is_none() {
        overrides.setzkasten_initial_style = layout_ov.setzkasten_initial_style.clone();
    }
    if overrides.setzkasten_primary.is_none() {
        overrides.setzkasten_primary = layout_ov.setzkasten_primary.clone();
    }
    if overrides.setzkasten_accent.is_none() {
        overrides.setzkasten_accent = layout_ov.setzkasten_accent.clone();
    }
    if overrides.setzkasten_chapter_head.is_none() {
        overrides.setzkasten_chapter_head = layout_ov.setzkasten_chapter_head;
    }
    if overrides.setzkasten_framed_page_numbers.is_none() {
        overrides.setzkasten_framed_page_numbers = layout_ov.setzkasten_framed_page_numbers;
    }
    if overrides.setzkasten_mirror_corners.is_none() {
        overrides.setzkasten_mirror_corners = layout_ov.setzkasten_mirror_corners;
    }
    if overrides.setzkasten_footer_progress.is_none() {
        overrides.setzkasten_footer_progress = layout_ov.setzkasten_footer_progress;
    }
    if overrides.setzkasten_auto_dropcap.is_none() {
        overrides.setzkasten_auto_dropcap = layout_ov.setzkasten_auto_dropcap;
    }
}

fn attach_setzkasten_runtime(
    config: &mut sm_core::EffectiveExportConfig,
    project_dir: Option<&Path>,
    data_dir: &Path,
    assets_dir: &Path,
) {
    let resolver = ResourceResolver::new(
        project_dir.map(Path::to_path_buf),
        data_dir.to_path_buf(),
        assets_dir.to_path_buf(),
    );
    if let Ok(resolved) = sm_core::resolve_setzkasten_runtime(
        &resolver,
        project_dir,
        &config.setzkasten,
        config.typography.pure_black_text,
    ) {
        config.setzkasten.resolved = resolved;
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct RenderPreviewRequest {
    pub preset_id: String,
    pub scope: String,
    #[serde(default)]
    pub correction_mode: bool,
    #[serde(default)]
    pub project_path: Option<String>,
    #[serde(default)]
    pub file_path: Option<String>,
    #[serde(default)]
    pub content: Option<String>,
    #[serde(default)]
    pub cursor_ratio: Option<f64>,
    #[serde(default)]
    pub staged_chapters: Option<Vec<StagedChapterInput>>,
    #[serde(default)]
    pub generated_assets: Option<HashMap<String, String>>,
    #[serde(default)]
    pub overrides: ExportOverrides,
}

#[tauri::command]
pub fn render_preview_svgs(
    app: tauri::AppHandle,
    compiler: tauri::State<'_, sm_typst::EmbeddedTypstCompiler>,
    request: RenderPreviewRequest,
) -> Result<sm_typst::PreviewDocumentResult, String> {
    let assets_dir = resolve_assets_dir(&app)?;
    let data_dir = resolve_data_dir(&app)?;
    let presets = load_all_presets(&assets_dir, &data_dir.path).map_err(|e| e.to_string())?;
    let preset = presets
        .into_iter()
        .find(|p| p.id == request.preset_id)
        .ok_or_else(|| format!("Preset '{}' nicht gefunden.", request.preset_id))?;
    let template_path = sm_core::resolve_preset_template_path(&preset, &assets_dir, &data_dir.path)
        .map_err(|e| e.to_string())?;

    let mut overrides = request.overrides;
    overrides.proof_mode = Some(if request.correction_mode {
        "proof".to_string()
    } else {
        "clean".to_string()
    });
    let compiler = compiler.inner();

    let mut generated_assets: HashMap<String, Vec<u8>> = request
        .generated_assets
        .unwrap_or_default()
        .into_iter()
        .map(|(k, v)| (k, v.into_bytes()))
        .collect();
    sm_core::stage_template_media(&template_path, &mut generated_assets)
        .map_err(|e| e.to_string())?;

    if request.scope == "book" {
        let proj_path = request
            .project_path
            .as_deref()
            .ok_or_else(|| "Kein Projektpfad für die Gesamtbuch-Vorschau angegeben.".to_string())?;
        let loaded = load_project(PathBuf::from(proj_path).as_path()).map_err(|e| e.to_string())?;
        fill_project_meta_overrides(&mut overrides, &loaded);
        let mut config = preset.to_effective_config(&overrides);
        if overrides.margin_column_enabled.is_none() {
            if let Some(ref mc) = loaded.manifest.layout.margin_column {
                config.margin_column = mc.clone();
            }
        }
        if let Some(ref hc) = loaded.manifest.layout.historical {
            if overrides.historical_alinea_alternate.is_none() {
                config.historical.alinea_alternate = hc.alinea_alternate;
            }
            if overrides.historical_keep_zwangsligaturen.is_none() {
                config.historical.keep_zwangsligaturen = hc.keep_zwangsligaturen;
            }
            if overrides.historical_ligatures.is_none() {
                config.historical.historical_ligatures = hc.historical_ligatures;
            }
            if overrides.historical_rubrum_color.is_none() {
                config.historical.rubrum_color = hc.rubrum_color.clone();
            }
            if overrides.historical_alinea_blue.is_none() {
                config.historical.alinea_blue = hc.alinea_blue.clone();
            }
            if overrides.historical_gesperrt_tracking.is_none() {
                config.historical.gesperrt_tracking = hc.gesperrt_tracking.clone();
            }
            if config.historical.antiqua_font.is_none() {
                config.historical.antiqua_font = hc.antiqua_font.clone();
            }
            if config.historical.alinea_svg.is_none() {
                config.historical.alinea_svg = hc.alinea_svg.clone();
            }
            if config.historical.manicula_svg.is_none() {
                config.historical.manicula_svg = hc.manicula_svg.clone();
            }
        }
        config.margin_glossary = sm_core::apparatus::collect_margin_glossary_items(loaded.root_dir.as_path());
        attach_setzkasten_runtime(&mut config, Some(loaded.root_dir.as_path()), &data_dir.path, &assets_dir);
        apply_effective_letter_config(
            &preset,
            overrides.letter.as_ref().or(loaded.manifest.letter.as_ref()),
            Some(loaded.root_dir.as_path()),
            &data_dir.path,
            &mut config,
            &mut generated_assets,
        );
        let config_json = serde_json::to_string(&config).map_err(|e| e.to_string())?;

        let mut preprocessed: HashMap<String, String> = request
            .staged_chapters
            .unwrap_or_default()
            .into_iter()
            .map(|ch| (ch.file.trim().replace('\\', "/"), ch.content))
            .collect();

        // Live-Änderungen der aktuell geöffneten Datei direkt einfließen lassen
        if let (Some(fp), Some(live)) = (request.file_path.as_deref(), request.content.as_deref()) {
            if let Ok(rel) = to_typst_root_relative(&loaded.root_dir, Path::new(fp)) {
                let rel_clean = rel.trim_start_matches('/').replace('\\', "/");
                preprocessed.insert(rel_clean, live.to_string());
            }
        }

        let proj_dir_str = loaded.root_dir.to_string_lossy().into_owned();
        let resolver = build_resolver(&app, Some(&proj_dir_str))?;
        let mut prepared = prepare_book_export(&loaded, &resolver, &preprocessed, &config.typography.lang)
            .map_err(|e| e.to_string())?;
        if config.margin_column.enabled && config.margin_column.glossary_auto_first && !config.margin_glossary.is_empty() {
            for (_rel, body) in prepared.staged_files.iter_mut() {
                *body = sm_core::apparatus::inject_auto_first_margin_glossary(body, &config.margin_glossary);
            }
        }
        generated_assets.extend(prepared.extra_assets);

        let mut res = compiler
            .render_staged_preview(&sm_typst::StagedPreviewRequest {
                template_path,
                source_root: Some(loaded.root_dir),
                chapters: prepared.staged_files,
                generated_assets,
                config_json,
                book_plan_json: Some(prepared.book_plan_json),
                cursor_ratio: request.cursor_ratio,
            })
            .map_err(|e| e.to_string())?;
        res.warnings.extend(prepared.warnings);
        return Ok(res);
    }

    // Kapitel-Vorschau (schnell) — nutzt Buch-Bauplan-Metadaten, wenn die Datei zum Projekt gehört
    let live_content = request
        .staged_chapters
        .as_ref()
        .and_then(|l| l.first())
        .map(|c| c.content.clone())
        .or_else(|| request.content.clone())
        .unwrap_or_default();

    if let (Some(proj_path), Some(fp)) = (
        request.project_path.as_deref(),
        request.file_path.as_deref(),
    ) {
        if let Ok(loaded) = load_project(PathBuf::from(proj_path).as_path()) {
            fill_project_meta_overrides(&mut overrides, &loaded);
            let mut config = preset.to_effective_config(&overrides);
            attach_setzkasten_runtime(&mut config, Some(loaded.root_dir.as_path()), &data_dir.path, &assets_dir);
            apply_effective_letter_config(
                &preset,
                overrides.letter.as_ref().or(loaded.manifest.letter.as_ref()),
                Some(loaded.root_dir.as_path()),
                &data_dir.path,
                &mut config,
                &mut generated_assets,
            );
            let config_json = serde_json::to_string(&config).map_err(|e| e.to_string())?;
            if let Ok(rel) = to_typst_root_relative(&loaded.root_dir, Path::new(fp)) {
                let rel_clean = rel.trim_start_matches('/').replace('\\', "/");
                let proj_dir_str = loaded.root_dir.to_string_lossy().into_owned();
                if let Ok(resolver) = build_resolver(&app, Some(&proj_dir_str)) {
                    if let Ok(prepared) = prepare_chapter_preview(
                        &loaded,
                        &resolver,
                        &rel_clean,
                        &live_content,
                        &config.typography.lang,
                    ) {
                        generated_assets.extend(prepared.extra_assets);
                        let mut res = compiler
                            .render_staged_preview(&sm_typst::StagedPreviewRequest {
                                template_path,
                                source_root: Some(loaded.root_dir),
                                chapters: prepared.staged_files,
                                generated_assets,
                                config_json,
                                book_plan_json: Some(prepared.book_plan_json),
                                cursor_ratio: request.cursor_ratio,
                            })
                            .map_err(|e| e.to_string())?;
                        res.warnings.extend(prepared.warnings);
                        return Ok(res);
                    }
                }
            }
        }
    }

    let source_root: Option<PathBuf> = request
        .project_path
        .as_deref()
        .and_then(|p| PathBuf::from(p).parent().map(PathBuf::from))
        .or_else(|| {
            request
                .file_path
                .as_deref()
                .and_then(|p| PathBuf::from(p).parent().map(PathBuf::from))
        });

    let mut final_content = live_content;
    let mut recipe_warnings = Vec::new();
    if let Some(ref root) = source_root {
        if let Ok(ex) = load_hyphenation_exceptions(root) {
            final_content = apply_hyphenation_exceptions(&final_content, &ex);
        }
    }
    final_content = sm_core::sm_cooklang::stage_recipes_for_text_with_options(
        &final_content,
        source_root.as_deref(),
        request.project_path.is_none(),
        &mut generated_assets,
        &mut recipe_warnings,
    );
    let mut config = preset.to_effective_config(&overrides);
    attach_setzkasten_runtime(&mut config, source_root.as_deref(), &data_dir.path, &assets_dir);
    apply_effective_letter_config(
        &preset,
        overrides.letter.as_ref(),
        source_root.as_deref(),
        &data_dir.path,
        &mut config,
        &mut generated_assets,
    );
    let config_json = serde_json::to_string(&config).map_err(|e| e.to_string())?;

    let mut res = compiler
        .render_staged_preview(&sm_typst::StagedPreviewRequest {
            template_path,
            source_root,
            chapters: vec![("manuscript.typ".to_string(), final_content)],
            generated_assets,
            config_json,
            book_plan_json: None,
            cursor_ratio: request.cursor_ratio,
        })
        .map_err(|e| e.to_string())?;
    res.warnings.extend(recipe_warnings);
    Ok(res)
}

#[tauri::command]
pub fn export_pdf(
    app: tauri::AppHandle,
    compiler: tauri::State<'_, sm_typst::EmbeddedTypstCompiler>,
    request: ExportPdfRequest,
) -> Result<ExportPdfResponse, String> {
    let assets_dir = resolve_assets_dir(&app)?;
    let data_dir = resolve_data_dir(&app)?;
    let presets = load_all_presets(&assets_dir, &data_dir.path).map_err(|e| e.to_string())?;
    let preset = presets
        .into_iter()
        .find(|p| p.id == request.preset_id)
        .ok_or_else(|| format!("Preset '{}' nicht gefunden.", request.preset_id))?;
    let template_path = sm_core::resolve_preset_template_path(&preset, &assets_dir, &data_dir.path)
        .map_err(|e| e.to_string())?;
    let mut base_template_assets: HashMap<String, Vec<u8>> = HashMap::new();
    sm_core::stage_template_media(&template_path, &mut base_template_assets)
        .map_err(|e| e.to_string())?;

    let mut overrides = request.overrides;
    let include_frontmatter = request.include_frontmatter.unwrap_or(true);
    let gs_profile = sm_core::GhostscriptProfile::from_key(request.gs_profile.as_deref());
    let gs_binary_opt = if gs_profile.requires_ghostscript() {
        let data_dir = resolve_data_dir(&app)?;
        let settings = load_settings(&data_dir.path).unwrap_or_default();
        let status = sm_core::detect_ghostscript(Some(&settings.tools.ghostscript_path));
        if !status.found {
            return Err("Ghostscript wurde nicht gefunden. Bitte installieren oder in den Werkzeug-Einstellungen den Pfad angeben.".to_string());
        }
        status.path.map(PathBuf::from)
    } else {
        None
    };
    if gs_profile.is_pdfx() {
        overrides.pure_black_text = Some(true);
    }
    let icc_path_opt = request
        .icc_profile_path
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(PathBuf::from);

    let output_pdf = PathBuf::from(&request.output_pdf);
    let compiler = compiler.inner();

    let source_root: Option<PathBuf> = if matches!(request.scope.as_str(), "project" | "chapters_batch") {
        request
            .project_path
            .as_deref()
            .and_then(|p| PathBuf::from(p).parent().map(PathBuf::from))
    } else {
        request
            .file_path
            .as_deref()
            .and_then(|p| PathBuf::from(p).parent().map(PathBuf::from))
    };

    let has_staged = request.staged_chapters.as_ref().is_some_and(|c| !c.is_empty())
        || request
            .generated_assets
            .as_ref()
            .is_some_and(|a| !a.is_empty());

    let mut extra_warnings: Vec<String> = Vec::new();

    let maybe_apply_gs = |target_pdf: &Path, title: &str| -> Result<(Option<u64>, Option<u64>), String> {
        let Some(ref gs_bin) = gs_binary_opt else {
            let sz = std::fs::metadata(target_pdf).ok().map(|m| m.len());
            return Ok((sz, sz));
        };
        let gs_res = sm_core::run_ghostscript(
            target_pdf,
            target_pdf,
            &sm_core::GhostscriptOptions {
                profile: gs_profile,
                icc_profile_path: icc_path_opt.clone(),
                title: title.to_string(),
                gs_binary: gs_bin.clone(),
            },
        )
        .map_err(|e| e.to_string())?;
        Ok((Some(gs_res.input_bytes), Some(gs_res.output_bytes)))
    };

    // Stapel-Export: jedes aktive Kapitel als eigene Datei
    if request.scope == "chapters_batch" {
        let proj_path = request
            .project_path
            .as_deref()
            .ok_or_else(|| "Kein Projektpfad für den Stapel-Export angegeben.".to_string())?;
        let batch_dir_str = request
            .batch_dir
            .as_deref()
            .ok_or_else(|| "Kein Zielordner für den Stapel-Export angegeben.".to_string())?;
        let batch_dir = PathBuf::from(batch_dir_str);
        std::fs::create_dir_all(&batch_dir).map_err(|e| e.to_string())?;

        let loaded = load_project(PathBuf::from(proj_path).as_path()).map_err(|e| e.to_string())?;
        fill_project_meta_overrides(&mut overrides, &loaded);
        let mut config = preset.to_effective_config(&overrides);
        attach_setzkasten_runtime(&mut config, Some(loaded.root_dir.as_path()), &data_dir.path, &assets_dir);
        let config_json = serde_json::to_string(&config).map_err(|e| e.to_string())?;
        let proj_dir_str = loaded.root_dir.to_string_lossy().into_owned();
        let resolver = build_resolver(&app, Some(&proj_dir_str))?;

        let pre_assets: HashMap<String, Vec<u8>> = request
            .generated_assets
            .unwrap_or_default()
            .into_iter()
            .map(|(k, v)| (k, v.into_bytes()))
            .collect();

        let mut output_files = Vec::new();
        let mut total_in = 0u64;
        let mut total_out = 0u64;
        let active_chapters: Vec<_> = loaded
            .manifest
            .effective_book()
            .into_iter()
            .filter(|b| b.include_in_export && b.block_type == "chapter" && b.file.is_some())
            .collect();

        if active_chapters.is_empty() {
            return Err("Keine aktiven Kapitel im Projekt gefunden.".to_string());
        }

        for (idx, ch) in active_chapters.iter().enumerate() {
            let rel = ch.file.as_deref().unwrap_or_default();
            let prepared = sm_core::prepare_single_chapter_export(
                &loaded,
                &resolver,
                rel,
                None,
                &config.typography.lang,
                include_frontmatter,
            )
            .map_err(|e| e.to_string())?;
            extra_warnings.extend(prepared.warnings);

            let mut assets = pre_assets.clone();
            assets.extend(prepared.extra_assets);

            let fname = sm_core::sanitize_batch_filename(idx, &ch.title, ch.file.as_deref(), "pdf");
            let target_pdf = batch_dir.join(&fname);
            let c_res = compile_staged(
                compiler,
                &StagedCompileRequest {
                    template_path: template_path.clone(),
                    source_root: Some(loaded.root_dir.clone()),
                    chapters: prepared.staged_files,
                    generated_assets: assets,
                    config_json: config_json.clone(),
                    output_pdf: target_pdf.clone(),
                    book_plan_json: Some(prepared.book_plan_json),
                },
            )
            .map_err(|e| e.to_string())?;
            extra_warnings.extend(c_res.warnings);
            let (in_b, out_b) = maybe_apply_gs(&target_pdf, &ch.title)?;
            total_in += in_b.unwrap_or(0);
            total_out += out_b.unwrap_or(0);
            output_files.push(target_pdf.to_string_lossy().into_owned());
        }

        let first = output_files.first().cloned().unwrap_or_default();
        return Ok(ExportPdfResponse {
            output_pdf: first,
            output_files,
            input_bytes: Some(total_in),
            output_bytes: Some(total_out),
            warnings: extra_warnings,
        });
    }

    let result = if request.scope == "project" {
        let proj_path = request
            .project_path
            .as_deref()
            .ok_or_else(|| "Kein Projektpfad für den Projektexport angegeben.".to_string())?;
        let loaded = load_project(PathBuf::from(proj_path).as_path()).map_err(|e| e.to_string())?;
        fill_project_meta_overrides(&mut overrides, &loaded);
        let mut config = preset.to_effective_config(&overrides);
        if overrides.margin_column_enabled.is_none() {
            if let Some(ref mc) = loaded.manifest.layout.margin_column {
                config.margin_column = mc.clone();
            }
        }
        if let Some(ref hc) = loaded.manifest.layout.historical {
            if overrides.historical_alinea_alternate.is_none() {
                config.historical.alinea_alternate = hc.alinea_alternate;
            }
            if overrides.historical_keep_zwangsligaturen.is_none() {
                config.historical.keep_zwangsligaturen = hc.keep_zwangsligaturen;
            }
            if overrides.historical_ligatures.is_none() {
                config.historical.historical_ligatures = hc.historical_ligatures;
            }
            if overrides.historical_rubrum_color.is_none() {
                config.historical.rubrum_color = hc.rubrum_color.clone();
            }
            if overrides.historical_alinea_blue.is_none() {
                config.historical.alinea_blue = hc.alinea_blue.clone();
            }
            if overrides.historical_gesperrt_tracking.is_none() {
                config.historical.gesperrt_tracking = hc.gesperrt_tracking.clone();
            }
            if config.historical.antiqua_font.is_none() {
                config.historical.antiqua_font = hc.antiqua_font.clone();
            }
            if config.historical.alinea_svg.is_none() {
                config.historical.alinea_svg = hc.alinea_svg.clone();
            }
            if config.historical.manicula_svg.is_none() {
                config.historical.manicula_svg = hc.manicula_svg.clone();
            }
        }
        config.margin_glossary = sm_core::apparatus::collect_margin_glossary_items(loaded.root_dir.as_path());
        attach_setzkasten_runtime(&mut config, Some(loaded.root_dir.as_path()), &data_dir.path, &assets_dir);
        let mut generated_assets: HashMap<String, Vec<u8>> = request
            .generated_assets
            .unwrap_or_default()
            .into_iter()
            .map(|(k, v)| (k, v.into_bytes()))
            .collect();
        generated_assets.extend(base_template_assets.clone());
        apply_effective_letter_config(
            &preset,
            overrides.letter.as_ref().or(loaded.manifest.letter.as_ref()),
            Some(loaded.root_dir.as_path()),
            &data_dir.path,
            &mut config,
            &mut generated_assets,
        );
        let config_json = serde_json::to_string(&config).map_err(|e| e.to_string())?;

        let preprocessed: HashMap<String, String> = request
            .staged_chapters
            .unwrap_or_default()
            .into_iter()
            .map(|ch| (ch.file.trim().replace('\\', "/"), ch.content))
            .collect();

        let proj_dir_str = loaded.root_dir.to_string_lossy().into_owned();
        let resolver = build_resolver(&app, Some(&proj_dir_str))?;
        let mut prepared = sm_core::prepare_book_export_with_options(
            &loaded,
            &resolver,
            &preprocessed,
            &config.typography.lang,
            include_frontmatter,
        )
        .map_err(|e| e.to_string())?;
        if config.margin_column.enabled && config.margin_column.glossary_auto_first && !config.margin_glossary.is_empty() {
            for (_rel, body) in prepared.staged_files.iter_mut() {
                *body = sm_core::apparatus::inject_auto_first_margin_glossary(body, &config.margin_glossary);
            }
        }
        extra_warnings.extend(prepared.warnings);
        generated_assets.extend(prepared.extra_assets);

        compile_staged(
            compiler,
            &StagedCompileRequest {
                template_path,
                source_root: Some(loaded.root_dir),
                chapters: prepared.staged_files,
                generated_assets,
                config_json,
                output_pdf,
                book_plan_json: Some(prepared.book_plan_json),
            },
        )
        .map_err(|e| e.to_string())?
    } else if request.scope == "current" && request.project_path.is_some() && request.file_path.is_some() {
        let proj_path = request.project_path.as_deref().unwrap();
        let fp = request.file_path.as_deref().unwrap();
        let loaded = load_project(PathBuf::from(proj_path).as_path()).map_err(|e| e.to_string())?;
        fill_project_meta_overrides(&mut overrides, &loaded);
        let mut config = preset.to_effective_config(&overrides);
        attach_setzkasten_runtime(&mut config, Some(loaded.root_dir.as_path()), &data_dir.path, &assets_dir);
        let mut cur_letter_assets = base_template_assets.clone();
        apply_effective_letter_config(
            &preset,
            overrides.letter.as_ref().or(loaded.manifest.letter.as_ref()),
            Some(loaded.root_dir.as_path()),
            &data_dir.path,
            &mut config,
            &mut cur_letter_assets,
        );
        let config_json = serde_json::to_string(&config).map_err(|e| e.to_string())?;
        let live_content = request
            .staged_chapters
            .as_ref()
            .and_then(|l| l.first())
            .map(|c| c.content.clone())
            .or_else(|| request.content.clone());
        let rel = to_typst_root_relative(&loaded.root_dir, Path::new(fp)).ok();
        if let Some(rel_path) = rel {
            let rel_clean = rel_path.trim_start_matches('/').replace('\\', "/");
            let proj_dir_str = loaded.root_dir.to_string_lossy().into_owned();
            let resolver = build_resolver(&app, Some(&proj_dir_str))?;
            if let Ok(prepared) = sm_core::prepare_single_chapter_export(
                &loaded,
                &resolver,
                &rel_clean,
                live_content.as_deref(),
                &config.typography.lang,
                include_frontmatter,
            ) {
                extra_warnings.extend(prepared.warnings);
                let mut generated_assets: HashMap<String, Vec<u8>> = request
                    .generated_assets
                    .unwrap_or_default()
                    .into_iter()
                    .map(|(k, v)| (k, v.into_bytes()))
                    .collect();
                generated_assets.extend(cur_letter_assets);
                generated_assets.extend(prepared.extra_assets);
                compile_staged(
                    compiler,
                    &StagedCompileRequest {
                        template_path,
                        source_root: Some(loaded.root_dir),
                        chapters: prepared.staged_files,
                        generated_assets,
                        config_json,
                        output_pdf,
                        book_plan_json: Some(prepared.book_plan_json),
                    },
                )
                .map_err(|e| e.to_string())?
            } else {
                let final_content = live_content.unwrap_or_default();
                compile_staged(
                    compiler,
                    &StagedCompileRequest {
                        template_path,
                        source_root: Some(loaded.root_dir),
                        chapters: vec![("manuscript.typ".to_string(), final_content)],
                        generated_assets: cur_letter_assets,
                        config_json,
                        output_pdf,
                        book_plan_json: None,
                    },
                )
                .map_err(|e| e.to_string())?
            }
        } else {
            let final_content = live_content.unwrap_or_default();
            compile_staged(
                compiler,
                &StagedCompileRequest {
                    template_path,
                    source_root: source_root,
                    chapters: vec![("manuscript.typ".to_string(), final_content)],
                    generated_assets: cur_letter_assets,
                    config_json,
                    output_pdf,
                    book_plan_json: None,
                },
            )
            .map_err(|e| e.to_string())?
        }
    } else if has_staged {
        let mut raw_content = request
            .staged_chapters
            .as_ref()
            .and_then(|l| l.first())
            .map(|c| c.content.clone())
            .unwrap_or_else(|| request.content.clone().unwrap_or_default());
        if let Some(ref root) = source_root {
            if let Ok(ex) = load_hyphenation_exceptions(root) {
                raw_content = apply_hyphenation_exceptions(&raw_content, &ex);
            }
        }
        let mut generated_assets: HashMap<String, Vec<u8>> = request
            .generated_assets
            .unwrap_or_default()
            .into_iter()
            .map(|(k, v)| (k, v.into_bytes()))
            .collect();
        generated_assets.extend(base_template_assets);

        let mut config = preset.to_effective_config(&overrides);
        apply_effective_letter_config(
            &preset,
            overrides.letter.as_ref(),
            source_root.as_deref(),
            &data_dir.path,
            &mut config,
            &mut generated_assets,
        );
        attach_setzkasten_runtime(&mut config, source_root.as_deref(), &data_dir.path, &assets_dir);
        let config_json = serde_json::to_string(&config).map_err(|e| e.to_string())?;

        compile_staged(
            compiler,
            &StagedCompileRequest {
                template_path,
                source_root,
                chapters: vec![("manuscript.typ".to_string(), raw_content)],
                generated_assets,
                config_json,
                output_pdf,
                book_plan_json: None,
            },
        )
        .map_err(|e| e.to_string())?
    } else if let Some(content) = request.content.as_deref() {
        let mut final_content = content.to_string();
        if let Some(ref root) = source_root {
            if let Ok(ex) = load_hyphenation_exceptions(root) {
                final_content = apply_hyphenation_exceptions(&final_content, &ex);
            }
        }
        let mut generated_assets = base_template_assets;
        final_content = sm_core::sm_cooklang::stage_recipes_for_text_with_options(
            &final_content,
            source_root.as_deref(),
            request.project_path.is_none(),
            &mut generated_assets,
            &mut extra_warnings,
        );
        let mut config = preset.to_effective_config(&overrides);
        apply_effective_letter_config(
            &preset,
            overrides.letter.as_ref(),
            source_root.as_deref(),
            &data_dir.path,
            &mut config,
            &mut generated_assets,
        );
        attach_setzkasten_runtime(&mut config, source_root.as_deref(), &data_dir.path, &assets_dir);
        let config_json = serde_json::to_string(&config).map_err(|e| e.to_string())?;
        if source_root.is_some() || !generated_assets.is_empty() {
            compile_staged(
                compiler,
                &StagedCompileRequest {
                    template_path,
                    source_root,
                    chapters: vec![("manuscript.typ".to_string(), final_content)],
                    generated_assets,
                    config_json,
                    output_pdf,
                    book_plan_json: None,
                },
            )
            .map_err(|e| e.to_string())?
        } else {
            compile_inline(compiler, &template_path, &final_content, config_json, output_pdf)
                .map_err(|e| e.to_string())?
        }
    } else {
        let file_path_str = request
            .file_path
            .as_deref()
            .ok_or_else(|| "Keine Datei oder Textinhalt für den Export angegeben.".to_string())?;
        let file_path = PathBuf::from(file_path_str);
        let root_dir = file_path
            .parent()
            .ok_or_else(|| "Elternordner der Datei nicht ermittelbar.".to_string())?
            .to_path_buf();
        let rel = to_typst_root_relative(&root_dir, &file_path).map_err(|e| e.to_string())?;
        let mut config = preset.to_effective_config(&overrides);
        attach_setzkasten_runtime(&mut config, Some(root_dir.as_path()), &data_dir.path, &assets_dir);
        let config_json = serde_json::to_string(&config).map_err(|e| e.to_string())?;

        compiler
            .compile(&CompileRequest {
                template_path,
                root_dir,
                chapters: vec![rel],
                config_json,
                output_pdf,
                book_plan_json: None,
            })
            .map_err(|e| e.to_string())?
    };

    let doc_title = overrides.title.as_deref().unwrap_or("Dokument");
    let (input_bytes, output_bytes) = maybe_apply_gs(&result.output_pdf, doc_title)?;

    extra_warnings.extend(result.warnings);
    let out_str = result.output_pdf.to_string_lossy().into_owned();
    Ok(ExportPdfResponse {
        output_pdf: out_str.clone(),
        output_files: vec![out_str],
        input_bytes,
        output_bytes,
        warnings: extra_warnings,
    })
}

pub struct SplashState {
    pub started_at: Instant,
    pub shown_at: std::sync::Mutex<Option<Instant>>,
    pub closed: AtomicBool,
}

impl Default for SplashState {
    fn default() -> Self {
        Self {
            started_at: Instant::now(),
            shown_at: std::sync::Mutex::new(None),
            closed: AtomicBool::new(false),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct SplashInfoDto {
    pub version: String,
    pub theme_id: String,
    pub theme_name: String,
    pub mode: String,
    pub image_data_url: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
struct SplashStatusPayload {
    message: String,
    progress: f32,
}

fn encode_base64(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(((input.len() + 2) / 3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 0x3f) as usize] as char);
        out.push(TABLE[((n >> 12) & 0x3f) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((n >> 6) & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(n & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

fn image_mime_for_path(path: &Path) -> Option<&'static str> {
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    match ext.as_str() {
        "png" => Some("image/png"),
        "jpg" | "jpeg" => Some("image/jpeg"),
        "webp" => Some("image/webp"),
        _ => None,
    }
}

fn is_safe_splash_filename(name: &str) -> bool {
    let p = Path::new(name);
    if p.is_absolute() || name.contains("..") {
        return false;
    }
    let mut comps = p.components();
    matches!((comps.next(), comps.next()), (Some(Component::Normal(_)), None))
        && image_mime_for_path(p).is_some()
}

fn find_splash_image(
    assets_dir: &Path,
    data_dir: &Path,
    theme_dir: Option<&Path>,
    theme_id: &str,
    explicit_name: Option<&str>,
) -> Option<PathBuf> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Some(td) = theme_dir {
        if td.is_dir() {
            dirs.push(td.to_path_buf());
        }
    }
    dirs.push(data_dir.join("splash"));
    dirs.push(assets_dir.join("splash"));

    let try_name = |name: &str| -> Option<PathBuf> {
        if !is_safe_splash_filename(name) {
            return None;
        }
        for dir in &dirs {
            let cand = dir.join(name);
            if cand.is_file() {
                return Some(cand);
            }
        }
        None
    };

    if let Some(name) = explicit_name {
        let trimmed = name.trim();
        if !trimmed.is_empty() {
            if let Some(found) = try_name(trimmed) {
                return Some(found);
            }
        }
    }

    let mut keys = vec![theme_id.to_string()];
    if let Some((prefix, _)) = theme_id.split_once(['-', '_']) {
        if !prefix.is_empty() && prefix != theme_id {
            keys.push(prefix.to_string());
        }
    }
    for key in &keys {
        for ext in ["png", "jpg", "jpeg", "webp"] {
            if let Some(found) = try_name(&format!("splash_{key}.{ext}")) {
                return Some(found);
            }
        }
    }

    for base in ["splash", "preview"] {
        for ext in ["png", "jpg", "jpeg", "webp"] {
            if base == "preview" {
                if let Some(td) = theme_dir {
                    let cand = td.join(format!("{base}.{ext}"));
                    if cand.is_file() {
                        return Some(cand);
                    }
                }
            } else if let Some(found) = try_name(&format!("{base}.{ext}")) {
                return Some(found);
            }
        }
    }
    None
}

fn resolve_effective_theme_id_for_splash(settings: &sm_core::AppSettings) -> String {
    if settings.theme.auto_mode.eq_ignore_ascii_case("schedule") {
        use chrono::Timelike;
        let hour = chrono::Local::now().hour() as u8;
        let day_s = settings.theme.day_start_hour % 24;
        let night_s = settings.theme.night_start_hour % 24;
        let is_day = if day_s <= night_s {
            hour >= day_s && hour < night_s
        } else {
            hour >= day_s || hour < night_s
        };
        let picked = if is_day {
            settings.theme.day_theme.trim()
        } else {
            settings.theme.night_theme.trim()
        };
        if !picked.is_empty() {
            return picked.to_string();
        }
    }
    settings.active_theme.clone()
}

pub fn reveal_main_and_close_splash(app: &tauri::AppHandle) {
    if let Some(main_win) = app.get_webview_window("main") {
        let _ = main_win.show();
        let _ = main_win.set_focus();
    }
    if let Some(splash_win) = app.get_webview_window("splash") {
        let _ = splash_win.close();
    }
}

#[tauri::command]
pub fn get_splash_info(app: tauri::AppHandle) -> Result<SplashInfoDto, String> {
    let assets_dir = resolve_assets_dir(&app)?;
    let data_dir = resolve_data_dir(&app)?;
    let settings = load_settings(&data_dir.path).unwrap_or_default();
    let themes = scan_themes(&assets_dir.join("themes"), &data_dir.path.join("themes"))
        .unwrap_or_default();
    let effective_theme_id = resolve_effective_theme_id_for_splash(&settings);
    let active = themes
        .iter()
        .find(|t| t.id == effective_theme_id)
        .or_else(|| themes.iter().find(|t| t.id == settings.active_theme));

    let theme_id = active
        .map(|t| t.id.clone())
        .unwrap_or_else(|| effective_theme_id.clone());
    let theme_name = active
        .map(|t| t.name.clone())
        .unwrap_or_else(|| "Papier Hell".to_string());
    let mode = active
        .map(|t| t.mode.clone())
        .unwrap_or_else(|| "light".to_string());
    let explicit = active.and_then(|t| t.atmosphere.splash_image.as_deref());
    let theme_dir_path = active.map(|t| PathBuf::from(&t.dir));

    let image_data_url = find_splash_image(
        &assets_dir,
        &data_dir.path,
        theme_dir_path.as_deref(),
        &theme_id,
        explicit,
    )
        .and_then(|path| {
            let mime = image_mime_for_path(&path)?;
            let bytes = std::fs::read(&path).ok()?;
            Some(format!("data:{mime};base64,{}", encode_base64(&bytes)))
        });

    Ok(SplashInfoDto {
        version: env!("CARGO_PKG_VERSION").to_string(),
        theme_id,
        theme_name,
        mode,
        image_data_url,
    })
}

#[tauri::command]
pub fn set_splash_status(
    app: tauri::AppHandle,
    message: String,
    progress: f32,
) -> Result<(), String> {
    let payload = SplashStatusPayload {
        message,
        progress: progress.clamp(0.0, 1.0),
    };
    let _ = app.emit_to("splash", "splash:status", payload);
    Ok(())
}

#[tauri::command]
pub fn show_splashscreen(
    app: tauri::AppHandle,
    splash: tauri::State<'_, SplashState>,
) -> Result<(), String> {
    if splash.closed.load(Ordering::SeqCst) {
        return Ok(());
    }
    if let Ok(mut guard) = splash.shown_at.lock() {
        if guard.is_none() {
            *guard = Some(Instant::now());
        }
    }
    if let Some(splash_win) = app.get_webview_window("splash") {
        let _ = splash_win.show();
    }
    Ok(())
}

#[tauri::command]
pub fn close_splashscreen(
    app: tauri::AppHandle,
    splash: tauri::State<'_, SplashState>,
) -> Result<(), String> {
    if splash.closed.swap(true, Ordering::SeqCst) {
        return Ok(());
    }
    let min_display = Duration::from_millis(750);
    let anchor = splash
        .shown_at
        .lock()
        .ok()
        .and_then(|g| *g)
        .unwrap_or(splash.started_at);
    let remaining = min_display.saturating_sub(anchor.elapsed());

    std::thread::spawn(move || {
        if !remaining.is_zero() {
            std::thread::sleep(remaining);
        }
        reveal_main_and_close_splash(&app);
    });
    Ok(())
}

#[tauri::command]
pub fn open_exported_pdf(path: String) -> Result<(), String> {
    let p = PathBuf::from(&path);
    if !p.is_file() {
        return Err(format!("PDF-Datei nicht gefunden: {path}"));
    }
    let is_pdf = p
        .extension()
        .and_then(|s| s.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("pdf"));
    if !is_pdf {
        return Err("Es können nur .pdf-Dateien geöffnet werden.".to_string());
    }

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        std::process::Command::new("cmd")
            .args(["/C", "start", "", &path])
            .creation_flags(0x0800_0000)
            .spawn()
            .map_err(|e| format!("PDF konnte nicht geöffnet werden: {e}"))?;
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(&path)
            .spawn()
            .map_err(|e| format!("PDF konnte nicht geöffnet werden: {e}"))?;
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        std::process::Command::new("xdg-open")
            .arg(&path)
            .spawn()
            .map_err(|e| format!("PDF konnte nicht geöffnet werden: {e}"))?;
    }
    Ok(())
}

#[tauri::command]
pub fn render_math_svg(
    compiler: tauri::State<'_, sm_typst::EmbeddedTypstCompiler>,
    formula: String,
    display: bool,
    color: Option<String>,
) -> Result<String, String> {
    compiler
        .render_math_svg(&formula, display, color.as_deref())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_theme_base_url() -> String {
    theme_base_url()
}

#[tauri::command]
pub fn get_ui_settings(app: tauri::AppHandle) -> Result<UiSettings, String> {
    let data_dir = resolve_data_dir(&app)?;
    let settings = load_settings(&data_dir.path).map_err(|e| e.to_string())?;
    Ok(settings.ui)
}

#[tauri::command]
pub fn save_ui_settings(app: tauri::AppHandle, ui: UiSettings) -> Result<(), String> {
    let data_dir = resolve_data_dir(&app)?;
    let mut settings = load_settings(&data_dir.path).map_err(|e| e.to_string())?;
    let custom_titlebar = ui.custom_titlebar;
    settings.ui = ui;
    save_settings(&data_dir.path, &settings).map_err(|e| e.to_string())?;
    if let Some(main_win) = app.get_webview_window("main") {
        let _ = main_win.set_decorations(!custom_titlebar);
    }
    Ok(())
}

#[tauri::command]
pub fn get_theme_schedule_settings(app: tauri::AppHandle) -> Result<ThemeSettings, String> {
    let data_dir = resolve_data_dir(&app)?;
    let settings = load_settings(&data_dir.path).map_err(|e| e.to_string())?;
    Ok(settings.theme)
}

#[tauri::command]
pub fn save_theme_schedule_settings(
    app: tauri::AppHandle,
    theme: ThemeSettings,
) -> Result<(), String> {
    let data_dir = resolve_data_dir(&app)?;
    let mut settings = load_settings(&data_dir.path).map_err(|e| e.to_string())?;
    settings.theme = theme;
    save_settings(&data_dir.path, &settings).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn set_window_decorations(app: tauri::AppHandle, decorations: bool) -> Result<(), String> {
    if let Some(main_win) = app.get_webview_window("main") {
        main_win
            .set_decorations(decorations)
            .map_err(|e| format!("Fensterrahmen konnte nicht geändert werden: {e}"))?;
    }
    Ok(())
}

#[cfg(target_os = "windows")]
#[link(name = "user32")]
extern "system" {
    fn GetKeyState(n_virt_key: i32) -> i16;
}

#[tauri::command]
pub fn get_lock_key_states() -> LockKeyStatesDto {
    #[cfg(target_os = "windows")]
    {
        const VK_CAPITAL: i32 = 0x14;
        const VK_NUMLOCK: i32 = 0x90;
        let (caps_lock, num_lock) = unsafe {
            (
                (GetKeyState(VK_CAPITAL) & 1) != 0,
                (GetKeyState(VK_NUMLOCK) & 1) != 0,
            )
        };
        LockKeyStatesDto {
            caps_lock,
            num_lock,
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        LockKeyStatesDto {
            caps_lock: false,
            num_lock: false,
        }
    }
}

// =============================================================================
// Spec 015: Quellen-Werkstatt (literatur.bib, CSL-Vorschau, SSRF-Abruf, Assistent)
// =============================================================================

#[derive(Debug, Clone, Serialize)]
pub struct BibRadarDto {
    pub hits: Vec<BibRadarHit>,
    pub hygiene: BibHygieneReport,
}

fn collect_chapters_for_bib(
    manifest_path: Option<&str>,
    active_file: Option<&str>,
    active_content: Option<&str>,
) -> Vec<(String, String, String)> {
    let mut chapters: Vec<(String, String, String)> = Vec::new();
    let norm_active = active_file.map(|s| s.replace('\\', "/"));

    if let Some(mp) = manifest_path.filter(|s| !s.trim().is_empty()) {
        if let Ok(loaded) = load_project(PathBuf::from(mp).as_path()) {
            for blk in loaded.manifest.effective_book() {
                if !blk.include_in_export || blk.block_type != "chapter" {
                    continue;
                }
                if let Some(ref rel) = blk.file {
                    if let Ok(abs) = loaded.resolve_project_file(rel) {
                        let abs_str = abs.to_string_lossy().into_owned();
                        let norm_abs = abs_str.replace('\\', "/");
                        let text = if norm_active.as_deref() == Some(norm_abs.as_str()) {
                            active_content.unwrap_or("").to_string()
                        } else if abs.is_file() {
                            read_manuscript(&abs).unwrap_or_default()
                        } else {
                            continue;
                        };
                        chapters.push((abs_str, blk.title.clone(), text));
                    }
                }
            }
        }
    }

    if chapters.is_empty() {
        if let (Some(af), Some(ac)) = (active_file, active_content) {
            if !ac.is_empty() {
                let title = Path::new(af)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("Dokument")
                    .to_string();
                chapters.push((af.to_string(), title, ac.to_string()));
            }
        }
    }

    chapters
}

#[tauri::command]
pub fn bib_list(project_dir: String, bib_file: Option<String>) -> Result<Vec<BibEntry>, String> {
    core_load_bib_entries(Path::new(&project_dir), bib_file.as_deref()).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn bib_save_entry(
    project_dir: String,
    bib_file: Option<String>,
    original_key: Option<String>,
    entry: BibEntry,
) -> Result<BibEntry, String> {
    core_upsert_bib_entry(
        Path::new(&project_dir),
        bib_file.as_deref(),
        original_key.as_deref(),
        &entry,
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn bib_save_raw(
    project_dir: String,
    bib_file: Option<String>,
    original_key: Option<String>,
    raw_block: String,
) -> Result<BibEntry, String> {
    core_upsert_bib_raw(
        Path::new(&project_dir),
        bib_file.as_deref(),
        original_key.as_deref(),
        &raw_block,
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn bib_delete_entry(
    project_dir: String,
    bib_file: Option<String>,
    key: String,
) -> Result<bool, String> {
    core_delete_bib_entry(Path::new(&project_dir), bib_file.as_deref(), &key)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn bib_generate_key(
    author: String,
    year: String,
    title: String,
    existing_keys: Vec<String>,
) -> String {
    generate_citation_key(&author, &year, &title, &existing_keys)
}

#[tauri::command]
pub fn bib_preview_csl(
    app: tauri::AppHandle,
    project_dir: Option<String>,
    csl_name: Option<String>,
    lang: Option<String>,
    raw_block: Option<String>,
    entry: Option<BibEntry>,
) -> Result<BibPreviewResult, String> {
    let resolver = build_resolver(&app, project_dir.as_deref())?;
    let proj_path = project_dir.as_deref().map(Path::new);
    let (_path, style, label) = resolve_csl_file_and_style(
        &resolver,
        proj_path,
        csl_name.as_deref().unwrap_or("stadtarchiv.csl"),
    )
    .map_err(|e| e.to_string())?;
    let block = match raw_block.filter(|s| !s.trim().is_empty()) {
        Some(r) => r,
        None => match entry {
            Some(e) => serialize_bib_entry(&e),
            None => return Err("Kein Eintrag für die Vorschau übergeben.".to_string()),
        },
    };
    Ok(render_entry_csl_preview(
        &block,
        &style,
        &label,
        lang.as_deref().unwrap_or("de"),
    ))
}

#[tauri::command]
pub fn bib_scan_radar(
    project_dir: String,
    bib_file: Option<String>,
    manifest_path: Option<String>,
    active_file: Option<String>,
    active_content: Option<String>,
) -> Result<BibRadarDto, String> {
    let entries = core_load_bib_entries(Path::new(&project_dir), bib_file.as_deref())
        .map_err(|e| e.to_string())?;
    let chapters = collect_chapters_for_bib(
        manifest_path.as_deref(),
        active_file.as_deref(),
        active_content.as_deref(),
    );
    let hits = scan_bib_radar(&chapters);
    let hygiene = run_bib_hygiene(&entries, &chapters);
    Ok(BibRadarDto { hits, hygiene })
}

#[derive(Debug, Clone, Serialize)]
pub struct SafeHtmlFetchResult {
    pub final_url: String,
    pub html: String,
}

#[tauri::command]
pub async fn fetch_safe_html(url: String) -> Result<SafeHtmlFetchResult, String> {
    let (final_url, html) = sm_core::safe_http_get(
        url.trim(),
        "text/html,application/xhtml+xml;q=0.9,*/*;q=0.8",
    )
    .await
    .map_err(|e| e.to_string())?;
    Ok(SafeHtmlFetchResult { final_url, html })
}

#[tauri::command]
pub async fn bib_fetch_source(
    project_dir: String,
    bib_file: Option<String>,
    kind: String,
    query: String,
) -> Result<BibFetchResult, String> {
    let existing = core_load_bib_entries(Path::new(&project_dir), bib_file.as_deref())
        .unwrap_or_default();
    core_fetch_source(&kind, &query, &existing)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn bib_import_clipboard(
    project_dir: String,
    bib_file: Option<String>,
    raw_text: String,
) -> Result<Vec<ParsedReferenceCandidate>, String> {
    let existing = core_load_bib_entries(Path::new(&project_dir), bib_file.as_deref())
        .unwrap_or_default();
    import_bibtex_clipboard(&raw_text, &existing).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn bib_parse_manual_list(
    project_dir: String,
    bib_file: Option<String>,
    raw_text: String,
) -> Result<Vec<ParsedReferenceCandidate>, String> {
    let existing = core_load_bib_entries(Path::new(&project_dir), bib_file.as_deref())
        .unwrap_or_default();
    Ok(parse_manual_bibliography(&raw_text, &existing))
}

#[tauri::command]
pub fn bib_detect_manual_section(content: String) -> Option<ManualBibSection> {
    detect_manual_bib_section(&content)
}

#[tauri::command]
pub fn bib_scan_footnote_matches(
    project_dir: String,
    bib_file: Option<String>,
    content: String,
) -> Result<Vec<FootnoteMatchCandidate>, String> {
    let existing = core_load_bib_entries(Path::new(&project_dir), bib_file.as_deref())
        .unwrap_or_default();
    Ok(scan_footnote_citation_matches(&content, &existing))
}

// =============================================================================
// Spec 017: Werkzeuge, Pandoc-Export, Dokument-Import, Preflight & Diff
// =============================================================================

#[tauri::command]
pub fn detect_external_tools(app: tauri::AppHandle) -> Result<sm_core::ToolsStatusReport, String> {
    let data_dir = resolve_data_dir(&app)?;
    let settings = load_settings(&data_dir.path).unwrap_or_default();
    Ok(sm_core::detect_all_tools(&settings.tools))
}

#[tauri::command]
pub fn get_tools_settings(app: tauri::AppHandle) -> Result<sm_core::ToolsSettings, String> {
    let data_dir = resolve_data_dir(&app)?;
    let settings = load_settings(&data_dir.path).unwrap_or_default();
    Ok(settings.tools)
}

#[tauri::command]
pub fn save_tools_settings(
    app: tauri::AppHandle,
    tools: sm_core::ToolsSettings,
) -> Result<sm_core::ToolsStatusReport, String> {
    let data_dir = resolve_data_dir(&app)?;
    let mut settings = load_settings(&data_dir.path).unwrap_or_default();
    settings.tools = tools.clone();
    save_settings(&data_dir.path, &settings).map_err(|e| e.to_string())?;
    Ok(sm_core::detect_all_tools(&tools))
}

#[tauri::command]
pub fn list_icc_profiles(
    app: tauri::AppHandle,
    project_dir: Option<String>,
) -> Result<Vec<sm_core::IccProfileInfo>, String> {
    let data_dir = resolve_data_dir(&app)?;
    let proj = project_dir
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(PathBuf::from);
    Ok(sm_core::list_installed_icc_profiles(&data_dir.path, proj.as_deref()))
}

#[derive(Debug, Clone, Deserialize)]
pub struct ExportPandocRequest {
    pub format: String,
    pub scope: String,
    pub output_path: String,
    #[serde(default)]
    pub batch_dir: Option<String>,
    #[serde(default)]
    pub project_path: Option<String>,
    #[serde(default)]
    pub file_path: Option<String>,
    #[serde(default)]
    pub content: Option<String>,
    #[serde(default)]
    pub include_frontmatter: Option<bool>,
    #[serde(default)]
    pub proof_mode: bool,
    #[serde(default)]
    pub reference_doc: Option<String>,
    #[serde(default)]
    pub cover_image: Option<String>,
    #[serde(default)]
    pub staged_chapters: Option<Vec<StagedChapterInput>>,
    #[serde(default)]
    pub generated_assets: Option<HashMap<String, String>>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ExportPandocResponse {
    pub output_files: Vec<String>,
    pub output_bytes: u64,
    pub warnings: Vec<String>,
}

#[tauri::command]
pub fn export_pandoc(
    app: tauri::AppHandle,
    request: ExportPandocRequest,
) -> Result<ExportPandocResponse, String> {
    let fmt = sm_core::PandocFormat::from_key(&request.format)
        .ok_or_else(|| format!("Unbekanntes Exportformat '{}'.", request.format))?;
    let data_dir = resolve_data_dir(&app)?;
    let settings = load_settings(&data_dir.path).unwrap_or_default();
    let pandoc = sm_core::detect_pandoc(Some(&settings.tools.pandoc_path));
    let pandoc_bin = pandoc
        .path
        .map(PathBuf::from)
        .ok_or_else(|| "Pandoc wurde nicht gefunden. Bitte installieren oder Pfad in den Werkzeug-Einstellungen angeben.".to_string())?;

    let include_frontmatter = request.include_frontmatter.unwrap_or(true);
    let ref_doc = request
        .reference_doc
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(PathBuf::from);
    let cover_img = request
        .cover_image
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(PathBuf::from);
    let generated_assets: HashMap<String, Vec<u8>> = request
        .generated_assets
        .unwrap_or_default()
        .into_iter()
        .map(|(k, v)| (k, v.into_bytes()))
        .collect();
    let normalize_rel = |p: &str| -> String {
        let s = p.replace('\\', "/");
        s.trim_start_matches("./").trim_start_matches('/').to_string()
    };
    let staged_map: HashMap<String, String> = request
        .staged_chapters
        .unwrap_or_default()
        .into_iter()
        .map(|ch| (normalize_rel(&ch.file), ch.content))
        .collect();

    if request.scope == "chapters_batch" {
        let proj_path = request
            .project_path
            .as_deref()
            .ok_or_else(|| "Kein Projektpfad für den Stapel-Export angegeben.".to_string())?;
        let batch_dir_str = request
            .batch_dir
            .as_deref()
            .ok_or_else(|| "Kein Zielordner für den Stapel-Export angegeben.".to_string())?;
        let batch_dir = PathBuf::from(batch_dir_str);
        std::fs::create_dir_all(&batch_dir).map_err(|e| e.to_string())?;

        let loaded = load_project(Path::new(proj_path)).map_err(|e| e.to_string())?;
        let bib_path = loaded
            .resolve_project_file(&loaded.manifest.bibliography.file)
            .ok()
            .filter(|p| p.is_file());
        let proj_dir_str = loaded.root_dir.to_string_lossy().into_owned();
        let resolver = build_resolver(&app, Some(&proj_dir_str))?;
        let csl_path = resolve_csl_file_and_style(
            &resolver,
            Some(&loaded.root_dir),
            &loaded.manifest.bibliography.csl,
        )
        .ok()
        .and_then(|(p, _, _)| p);

        let chapters: Vec<_> = loaded
            .manifest
            .effective_book()
            .into_iter()
            .filter(|b| b.include_in_export && b.block_type == "chapter" && b.file.is_some())
            .collect();

        let mut output_files = Vec::new();
        let mut total_bytes = 0u64;
        let mut warnings = Vec::new();

        for (idx, ch) in chapters.iter().enumerate() {
            let rel = ch.file.as_deref().unwrap_or_default();
            let norm_rel = normalize_rel(rel);
            let src = if let Some(staged_txt) = staged_map.get(&norm_rel) {
                staged_txt.clone()
            } else {
                let abs = loaded.resolve_project_file(rel).map_err(|e| e.to_string())?;
                read_manuscript(&abs).map_err(|e| e.to_string())?
            };
            let fname = sm_core::sanitize_batch_filename(
                idx,
                &ch.title,
                ch.file.as_deref(),
                fmt.extension(),
            );
            let out_path = batch_dir.join(fname);
            let res = sm_core::run_pandoc_export(&sm_core::PandocExportRequest {
                pandoc_binary: pandoc_bin.clone(),
                format: fmt,
                typst_source: src,
                output_path: out_path,
                project_root: Some(loaded.root_dir.clone()),
                title: ch.title.clone(),
                author: loaded.manifest.project.author.clone(),
                lang: loaded.manifest.project.lang.clone(),
                bib_path: bib_path.clone(),
                csl_path: csl_path.clone(),
                reference_doc: ref_doc.clone(),
                cover_image: cover_img.clone(),
                proof_mode: request.proof_mode,
                generated_assets: generated_assets.clone(),
            })
            .map_err(|e| e.to_string())?;
            total_bytes += res.output_bytes;
            warnings.extend(res.warnings);
            output_files.push(res.output_path.to_string_lossy().into_owned());
        }

        return Ok(ExportPandocResponse {
            output_files,
            output_bytes: total_bytes,
            warnings,
        });
    }

    let (typst_source, project_root, title, author, lang, bib_path, csl_path) =
        if request.scope == "project" {
            let proj_path = request
                .project_path
                .as_deref()
                .ok_or_else(|| "Kein Projektpfad angegeben.".to_string())?;
            let loaded = load_project(Path::new(proj_path)).map_err(|e| e.to_string())?;
            let mut combined = String::new();
            let mut seen_first_ch = false;
            for blk in loaded.manifest.effective_book() {
                if !blk.include_in_export {
                    continue;
                }
                if blk.block_type == "chapter" {
                    seen_first_ch = true;
                } else if !include_frontmatter
                    && !seen_first_ch
                    && sm_core::FRONTMATTER_BLOCK_TYPES.contains(&blk.block_type.as_str())
                {
                    continue;
                }
                if let Some(ref rel) = blk.file {
                    let norm_rel = normalize_rel(rel);
                    let txt_opt = if let Some(staged_txt) = staged_map.get(&norm_rel) {
                        Some(staged_txt.clone())
                    } else if let Ok(abs) = loaded.resolve_project_file(rel) {
                        if abs.is_file() {
                            read_manuscript(&abs).ok()
                        } else {
                            None
                        }
                    } else {
                        None
                    };
                    if let Some(txt) = txt_opt {
                        if !combined.is_empty() {
                            combined.push_str("\n\n");
                        }
                        combined.push_str(&txt);
                    }
                }
            }
            let bib = loaded
                .resolve_project_file(&loaded.manifest.bibliography.file)
                .ok()
                .filter(|p| p.is_file());
            let proj_dir_str = loaded.root_dir.to_string_lossy().into_owned();
            let resolver = build_resolver(&app, Some(&proj_dir_str))?;
            let csl = resolve_csl_file_and_style(
                &resolver,
                Some(&loaded.root_dir),
                &loaded.manifest.bibliography.csl,
            )
            .ok()
            .and_then(|(p, _, _)| p);
            (
                combined,
                Some(loaded.root_dir),
                loaded.manifest.project.title,
                loaded.manifest.project.author,
                loaded.manifest.project.lang,
                bib,
                csl,
            )
        } else {
            let content = request.content.unwrap_or_default();
            let root = request
                .project_path
                .as_deref()
                .and_then(|p| Path::new(p).parent().map(PathBuf::from))
                .or_else(|| {
                    request
                        .file_path
                        .as_deref()
                        .and_then(|p| Path::new(p).parent().map(PathBuf::from))
                });
            let (title, author, lang, bib, csl) = if let Some(ref proj_path) = request.project_path {
                if let Ok(loaded) = load_project(Path::new(proj_path)) {
                    let bib = loaded
                        .resolve_project_file(&loaded.manifest.bibliography.file)
                        .ok()
                        .filter(|p| p.is_file());
                    let proj_dir_str = loaded.root_dir.to_string_lossy().into_owned();
                    let csl = build_resolver(&app, Some(&proj_dir_str))
                        .ok()
                        .and_then(|r| {
                            resolve_csl_file_and_style(
                                &r,
                                Some(&loaded.root_dir),
                                &loaded.manifest.bibliography.csl,
                            )
                            .ok()
                            .and_then(|(p, _, _)| p)
                        });
                    (
                        loaded.manifest.project.title,
                        loaded.manifest.project.author,
                        loaded.manifest.project.lang,
                        bib,
                        csl,
                    )
                } else {
                    (String::new(), String::new(), "de".to_string(), None, None)
                }
            } else {
                (String::new(), String::new(), "de".to_string(), None, None)
            };
            (content, root, title, author, lang, bib, csl)
        };

    let res = sm_core::run_pandoc_export(&sm_core::PandocExportRequest {
        pandoc_binary: pandoc_bin,
        format: fmt,
        typst_source,
        output_path: PathBuf::from(&request.output_path),
        project_root,
        title,
        author,
        lang,
        bib_path,
        csl_path,
        reference_doc: ref_doc,
        cover_image: cover_img,
        proof_mode: request.proof_mode,
        generated_assets,
    })
    .map_err(|e| e.to_string())?;

    Ok(ExportPandocResponse {
        output_files: vec![res.output_path.to_string_lossy().into_owned()],
        output_bytes: res.output_bytes,
        warnings: res.warnings,
    })
}

#[tauri::command]
pub fn import_external_document(
    app: tauri::AppHandle,
    source_path: String,
    project_dir: Option<String>,
) -> Result<sm_core::ImportResult, String> {
    let data_dir = resolve_data_dir(&app)?;
    let settings = load_settings(&data_dir.path).unwrap_or_default();
    let pandoc = sm_core::detect_pandoc(Some(&settings.tools.pandoc_path));
    let pandoc_bin = pandoc.path.map(PathBuf::from);
    let proj = project_dir
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(PathBuf::from);
    sm_core::import_document(
        Path::new(&source_path),
        proj.as_deref(),
        pandoc_bin.as_deref(),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn analyze_import_text(content: String, quote_style: Option<String>) -> sm_core::ImportAnalysis {
    sm_core::analyze_import_structure(&content, quote_style.as_deref().unwrap_or("de-standard"))
}

#[tauri::command]
pub fn fix_import_text(
    content: String,
    issue_kinds: Vec<sm_core::ImportIssueKind>,
    quote_style: Option<String>,
) -> String {
    sm_core::fix_import_issues(&content, &issue_kinds, quote_style.as_deref().unwrap_or("de-standard"))
}

#[tauri::command]
pub fn run_project_preflight_cmd(
    app: tauri::AppHandle,
    manifest_path: String,
    preset_id: String,
    overrides: ExportOverrides,
    active_file: Option<String>,
    active_content: Option<String>,
) -> Result<sm_core::PreflightReport, String> {
    let assets_dir = resolve_assets_dir(&app)?;
    let data_dir = resolve_data_dir(&app)?;
    let presets = load_all_presets(&assets_dir, &data_dir.path).map_err(|e| e.to_string())?;
    let preset = presets
        .into_iter()
        .find(|p| p.id == preset_id)
        .ok_or_else(|| format!("Preset '{preset_id}' nicht gefunden."))?;

    let loaded = load_project(Path::new(&manifest_path)).map_err(|e| e.to_string())?;
    let mut eff_ov = overrides;
    fill_project_meta_overrides(&mut eff_ov, &loaded);
    let effective_cfg = preset.to_effective_config(&eff_ov);

    let mut live_overrides = HashMap::new();
    if let (Some(fp), Some(content)) = (active_file.as_deref(), active_content) {
        if let Ok(rel) = to_typst_root_relative(&loaded.root_dir, Path::new(fp)) {
            live_overrides.insert(rel.trim_start_matches('/').replace('\\', "/"), content);
        }
    }

    sm_core::run_project_preflight(&loaded, &effective_cfg, &live_overrides)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn create_print_package_cmd(
    app: tauri::AppHandle,
    compiler: tauri::State<'_, sm_typst::EmbeddedTypstCompiler>,
    manifest_path: String,
    preset_id: String,
    overrides: ExportOverrides,
    target_zip: String,
    include_frontmatter: Option<bool>,
    gs_profile: Option<String>,
    icc_profile_path: Option<String>,
) -> Result<sm_core::ZipSummary, String> {
    let assets_dir = resolve_assets_dir(&app)?;
    let data_dir = resolve_data_dir(&app)?;
    let presets = load_all_presets(&assets_dir, &data_dir.path).map_err(|e| e.to_string())?;
    let preset = presets
        .into_iter()
        .find(|p| p.id == preset_id)
        .ok_or_else(|| format!("Preset '{preset_id}' nicht gefunden."))?;
    let template_path = sm_core::resolve_preset_template_path(&preset, &assets_dir, &data_dir.path)
        .map_err(|e| e.to_string())?;

    let loaded = load_project(Path::new(&manifest_path)).map_err(|e| e.to_string())?;
    let mut eff_ov = overrides;
    fill_project_meta_overrides(&mut eff_ov, &loaded);
    let effective_cfg = preset.to_effective_config(&eff_ov);
    let report = sm_core::run_project_preflight(&loaded, &effective_cfg, &HashMap::new())
        .map_err(|e| e.to_string())?;

    let proj_dir_str = loaded.root_dir.to_string_lossy().into_owned();
    let resolver = build_resolver(&app, Some(&proj_dir_str))?;

    // PDF im Temp-Ordner kompilieren
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp_pdf = std::env::temp_dir().join(format!(
        "{}_{stamp}.pdf",
        loaded
            .manifest
            .project
            .title
            .chars()
            .filter(|c| c.is_alphanumeric() || *c == '_' || *c == '-')
            .collect::<String>()
            .chars()
            .take(36)
            .collect::<String>()
    ));

    let prepared = sm_core::prepare_book_export_with_options(
        &loaded,
        &resolver,
        &HashMap::new(),
        &effective_cfg.typography.lang,
        include_frontmatter.unwrap_or(true),
    )
    .map_err(|e| e.to_string())?;
    let config_json = serde_json::to_string(&effective_cfg).map_err(|e| e.to_string())?;
    let _ = compile_staged(
        compiler.inner(),
        &StagedCompileRequest {
            template_path,
            source_root: Some(loaded.root_dir.clone()),
            chapters: prepared.staged_files,
            generated_assets: prepared.extra_assets,
            config_json,
            output_pdf: tmp_pdf.clone(),
            book_plan_json: Some(prepared.book_plan_json),
        },
    )
    .map_err(|e| e.to_string())?;

    let profile = sm_core::GhostscriptProfile::from_key(gs_profile.as_deref());
    if profile.requires_ghostscript() {
        let data_dir = resolve_data_dir(&app)?;
        let settings = load_settings(&data_dir.path).unwrap_or_default();
        if let Some(gs_bin) = sm_core::detect_ghostscript(Some(&settings.tools.ghostscript_path)).path {
            let icc = icc_profile_path
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(PathBuf::from);
            let _ = sm_core::run_ghostscript(
                &tmp_pdf,
                &tmp_pdf,
                &sm_core::GhostscriptOptions {
                    profile,
                    icc_profile_path: icc,
                    title: loaded.manifest.project.title.clone(),
                    gs_binary: PathBuf::from(gs_bin),
                },
            );
        }
    }

    let summary = sm_core::create_print_package(
        &loaded,
        &resolver,
        &report,
        Some(&tmp_pdf),
        Path::new(&target_zip),
    )
    .map_err(|e| e.to_string());
    let _ = std::fs::remove_file(&tmp_pdf);
    summary
}

#[tauri::command]
pub fn compute_diff_against_snapshot(
    project_dir: String,
    snapshot_id: String,
    rel_file: String,
    current_text: String,
) -> Result<sm_core::DiffResult, String> {
    let snap_zip = PathBuf::from(&project_dir)
        .join(sm_core::SNAPSHOTS_DIR_NAME)
        .join(&snapshot_id);
    if !snap_zip.is_file() {
        return Err(format!("Snapshot '{snapshot_id}' nicht gefunden."));
    }
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp_file = std::env::temp_dir().join(format!("sm_diff_snap_{stamp}.typ"));
    sm_core::extract_single_file_safe(&snap_zip, &rel_file, &tmp_file)
        .map_err(|e| e.to_string())?;
    let snap_text = read_manuscript(&tmp_file).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_file(&tmp_file);
    Ok(sm_core::compute_editorial_diff(
        &current_text,
        &snap_text,
        &format!("Snapshot: {snapshot_id}"),
    ))
}

#[tauri::command]
pub fn compute_diff_against_file(
    app: tauri::AppHandle,
    external_path: String,
    current_text: String,
) -> Result<sm_core::DiffResult, String> {
    let p = Path::new(&external_path);
    let ext = p
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let other_text = if ext == "typ" || ext == "txt" {
        read_manuscript(p).map_err(|e| e.to_string())?
    } else {
        let data_dir = resolve_data_dir(&app)?;
        let settings = load_settings(&data_dir.path).unwrap_or_default();
        let pandoc_bin = sm_core::detect_pandoc(Some(&settings.tools.pandoc_path))
            .path
            .map(PathBuf::from);
        sm_core::import_document(p, None, pandoc_bin.as_deref())
            .map_err(|e| e.to_string())?
            .typst_content
    };
    let label = p
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(&external_path)
        .to_string();
    Ok(sm_core::compute_editorial_diff(&current_text, &other_text, &label))
}

#[tauri::command]
pub fn apply_diff_marks(
    base_text: String,
    revised_text: String,
    selected_hunk_ids: Option<Vec<usize>>,
    author: Option<String>,
) -> String {
    sm_core::apply_diff_as_correction_marks(
        &base_text,
        &revised_text,
        selected_hunk_ids.as_deref(),
        author.as_deref(),
    )
}

// --- Spec 018: Briefmaschine & Word-Briefvorlagen-Extraktor ---

fn apply_effective_letter_config(
    preset: &Preset,
    letter_meta: Option<&sm_core::LetterMeta>,
    project_dir: Option<&Path>,
    data_dir: &Path,
    config: &mut sm_core::EffectiveExportConfig,
    generated_assets: &mut HashMap<String, Vec<u8>>,
) {
    if preset.page.margin_mode != "din5008" {
        return;
    }
    let Some(meta) = letter_meta else {
        return;
    };
    if meta.is_empty() {
        return;
    }
    let profiles = sm_core::load_letter_profiles(data_dir).unwrap_or_default();
    let (eff_letter, letter_assets) =
        sm_core::resolve_letter_config(meta, &profiles, project_dir, data_dir);
    generated_assets.extend(letter_assets);
    config.letter = Some(eff_letter);
}

#[derive(Debug, Clone, Serialize)]
pub struct DuplicateLetterProfileDto {
    pub profile: sm_core::LetterProfile,
    pub profiles: Vec<sm_core::LetterProfile>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LetterBlindtextPreviewRequest {
    pub preset_id: String,
    pub profile_id: Option<String>,
    pub din5008_form: Option<String>,
    pub din5008_fold_marks: Option<bool>,
    pub show_window_guide: Option<bool>,
}

#[tauri::command]
pub fn list_letter_profiles(app: tauri::AppHandle) -> Result<Vec<sm_core::LetterProfile>, String> {
    let data_dir = resolve_data_dir(&app)?;
    sm_core::load_letter_profiles(&data_dir.path).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn save_letter_profile(
    app: tauri::AppHandle,
    profile: sm_core::LetterProfile,
) -> Result<Vec<sm_core::LetterProfile>, String> {
    let data_dir = resolve_data_dir(&app)?;
    sm_core::upsert_letter_profile(&data_dir.path, profile).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn duplicate_letter_profile(
    app: tauri::AppHandle,
    id: String,
) -> Result<DuplicateLetterProfileDto, String> {
    let data_dir = resolve_data_dir(&app)?;
    let (profile, profiles) =
        sm_core::duplicate_letter_profile(&data_dir.path, &id).map_err(|e| e.to_string())?;
    Ok(DuplicateLetterProfileDto { profile, profiles })
}

#[tauri::command]
pub fn delete_letter_profile(
    app: tauri::AppHandle,
    id: String,
) -> Result<Vec<sm_core::LetterProfile>, String> {
    let data_dir = resolve_data_dir(&app)?;
    sm_core::delete_letter_profile(&data_dir.path, &id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn extract_word_letter_template(
    app: tauri::AppHandle,
    file_path: String,
    template_name: Option<String>,
) -> Result<sm_core::ExtractedWordTemplateInfo, String> {
    let data_dir = resolve_data_dir(&app)?;
    sm_core::extract_word_letter_template(
        Path::new(&file_path),
        &data_dir.path,
        template_name.as_deref(),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_word_letter_templates(
    app: tauri::AppHandle,
) -> Result<Vec<sm_core::WordTemplateSummary>, String> {
    let data_dir = resolve_data_dir(&app)?;
    sm_core::list_word_letter_templates(&data_dir.path).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_word_letter_template(
    app: tauri::AppHandle,
    slug: String,
) -> Result<Vec<sm_core::WordTemplateSummary>, String> {
    let data_dir = resolve_data_dir(&app)?;
    sm_core::delete_word_letter_template(&data_dir.path, &slug).map_err(|e| e.to_string())?;
    sm_core::list_word_letter_templates(&data_dir.path).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn render_letter_blindtext_preview(
    app: tauri::AppHandle,
    compiler: tauri::State<'_, sm_typst::EmbeddedTypstCompiler>,
    request: LetterBlindtextPreviewRequest,
) -> Result<sm_typst::PreviewDocumentResult, String> {
    let assets_dir = resolve_assets_dir(&app)?;
    let data_dir = resolve_data_dir(&app)?;
    let presets = load_all_presets(&assets_dir, &data_dir.path).map_err(|e| e.to_string())?;
    let preset = presets
        .into_iter()
        .find(|p| p.id == request.preset_id)
        .ok_or_else(|| format!("Preset '{}' nicht gefunden.", request.preset_id))?;
    let template_path = sm_core::resolve_preset_template_path(&preset, &assets_dir, &data_dir.path)
        .map_err(|e| e.to_string())?;

    let mut generated_assets: HashMap<String, Vec<u8>> = HashMap::new();
    sm_core::stage_template_media(&template_path, &mut generated_assets)
        .map_err(|e| e.to_string())?;

    let profiles = sm_core::load_letter_profiles(&data_dir.path).unwrap_or_default();
    let active_profile = request
        .profile_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .and_then(|id| profiles.iter().find(|p| p.id == id))
        .or_else(|| profiles.first());

    let (meta, sample_body) = sm_core::build_blindtext_letter_sample(
        active_profile,
        request.show_window_guide.unwrap_or(true),
    );
    let (eff_letter, letter_assets) =
        sm_core::resolve_letter_config(&meta, &profiles, None, &data_dir.path);
    generated_assets.extend(letter_assets);

    let overrides = ExportOverrides {
        din5008_form: request.din5008_form,
        din5008_fold_marks: request.din5008_fold_marks,
        proof_mode: Some("clean".to_string()),
        ..Default::default()
    };
    let mut config = preset.to_effective_config(&overrides);
    config.letter = Some(eff_letter);
    let config_json = serde_json::to_string(&config).map_err(|e| e.to_string())?;

    compiler
        .inner()
        .render_staged_preview(&sm_typst::StagedPreviewRequest {
            template_path,
            source_root: None,
            chapters: vec![("manuscript.typ".to_string(), sample_body)],
            generated_assets,
            config_json,
            book_plan_json: None,
            cursor_ratio: Some(0.0),
        })
        .map_err(|e| e.to_string())
}

// --- Spec 019: Cooklang-Modul & Kochbuch-Werkstatt ---

#[tauri::command]
pub fn list_project_recipes(project_dir: String) -> Result<Vec<sm_core::RecipeFileEntry>, String> {
    sm_core::list_project_recipes(Path::new(&project_dir)).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn read_recipe_file(project_dir: String, rel_path: String) -> Result<String, String> {
    sm_core::read_recipe_file(Path::new(&project_dir), &rel_path).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn save_recipe_file(
    project_dir: String,
    rel_path: String,
    content: String,
) -> Result<sm_core::RecipePreviewPayload, String> {
    sm_core::write_recipe_file(Path::new(&project_dir), &rel_path, &content)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn create_recipe_file(
    project_dir: String,
    title: String,
) -> Result<sm_core::RecipeFileEntry, String> {
    sm_core::create_recipe_file(Path::new(&project_dir), &title).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn parse_recipe_preview(
    project_dir: Option<String>,
    rel_path: Option<String>,
    raw_source: Option<String>,
    target_servings: Option<u32>,
) -> Result<sm_core::RecipePreviewPayload, String> {
    let proj_path = project_dir
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(Path::new);

    let fallback_title = rel_path
        .as_deref()
        .and_then(|r| Path::new(r).file_stem())
        .and_then(|s| s.to_str())
        .map(|s| s.replace(['_', '-'], " "));

    let source_owned = if let Some(raw) = raw_source {
        raw
    } else if let (Some(proj), Some(rel)) = (proj_path, rel_path.as_deref()) {
        sm_core::read_recipe_file(proj, rel).map_err(|e| e.to_string())?
    } else {
        return Err("Weder Rezepttext noch Rezeptpfad angegeben.".to_string());
    };

    sm_core::parse_recipe_with_warenkunde(
        proj_path,
        &source_owned,
        fallback_title.as_deref(),
        target_servings,
    )
    .map_err(|e| e.to_string())
}

// --- Spec 020: Hardware-Erkennung & CPU-First-Offline-Diktat (Parakeet TDT v3 & SpeechEngine) ---

#[derive(Debug, Clone, Serialize)]
pub struct HardwareReportDto {
    pub profile: sm_core::HardwareProfile,
    pub recommendations: sm_core::HardwareRecommendations,
}

#[tauri::command]
pub fn get_hardware_profile() -> HardwareReportDto {
    let profile = sm_core::detect_hardware_profile();
    let recommendations = sm_core::recommend_for_hardware(&profile);
    HardwareReportDto {
        profile,
        recommendations,
    }
}

#[tauri::command]
pub fn get_dictation_settings(app: tauri::AppHandle) -> Result<sm_core::DictationSettings, String> {
    let data_dir = resolve_data_dir(&app)?;
    let settings = load_settings(&data_dir.path).map_err(|e| e.to_string())?;
    Ok(settings.diktat)
}

#[tauri::command]
pub fn save_dictation_settings(
    app: tauri::AppHandle,
    diktat: sm_core::DictationSettings,
) -> Result<sm_core::DictationSettings, String> {
    let data_dir = resolve_data_dir(&app)?;
    let mut settings = load_settings(&data_dir.path).unwrap_or_default();
    settings.diktat = diktat.clone();
    save_settings(&data_dir.path, &settings).map_err(|e| e.to_string())?;
    Ok(diktat)
}

#[tauri::command]
pub fn dictation_list_devices() -> Vec<sm_speech::InputDeviceInfo> {
    sm_speech::list_input_devices()
}

#[tauri::command]
pub fn dictation_status(
    app: tauri::AppHandle,
    speech: tauri::State<'_, crate::dictation_state::SpeechCoordinator>,
) -> Result<crate::dictation_state::DictationStatusDto, String> {
    let data_dir = resolve_data_dir(&app)?;
    let settings = load_settings(&data_dir.path).unwrap_or_default();
    Ok(speech.status(&data_dir.path, &settings.diktat.model))
}

fn collect_hotwords(data_dir: &Path, project_dir: Option<&Path>) -> Vec<String> {
    let mut vocab = ProjectVocabulary::load(project_dir, data_dir).unwrap_or_default();
    if let Some(proj) = project_dir {
        let taxo_terms = sm_core::collect_taxo_vocabulary_terms(proj);
        vocab.extend_extra_terms(taxo_terms);
    }
    vocab.all_words()
}

#[tauri::command]
pub fn dictation_start(
    app: tauri::AppHandle,
    audio: tauri::State<'_, AudioEngine>,
    speech: tauri::State<'_, crate::dictation_state::SpeechCoordinator>,
    request: crate::dictation_state::DictationStartRequest,
) -> Result<(), String> {
    let data_dir = resolve_data_dir(&app)?;
    let mut app_settings = load_settings(&data_dir.path).unwrap_or_default();
    let diktat = request.settings.unwrap_or_else(|| app_settings.diktat.clone());
    app_settings.diktat = diktat.clone();
    let _ = save_settings(&data_dir.path, &app_settings);

    // RAM-Schutz-Koordination mit text_core (Spec 021)
    let tc_settings = app_settings.text_core.clone();
    #[cfg(feature = "local-ai")]
    let text_core_opt = tauri::Manager::try_state::<crate::text_core_state::TextCoreCoordinator>(&app);
    #[cfg(feature = "local-ai")]
    if tc_settings.coordinate_with_dictation {
        if let Some(ref tc) = text_core_opt {
            tc.unload_all();
        }
    }

    let proj_path = request
        .project_dir
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(PathBuf::from);
    let hotwords = if diktat.use_project_hotwords {
        collect_hotwords(&data_dir.path, proj_path.as_deref())
    } else {
        Vec::new()
    };
    let quote_style = request
        .quote_style
        .unwrap_or_else(|| "de-standard".to_string());

    #[cfg(feature = "local-ai")]
    let polish_fn: Option<std::sync::Arc<dyn Fn(&str) -> String + Send + Sync>> =
        if tc_settings.t1_polish_dictation {
            text_core_opt.map(|text_core| {
                let tc = text_core.inner().clone();
                let dd = data_dir.path.clone();
                std::sync::Arc::new(move |raw: &str| {
                    tc.polish_dictation_if_enabled(&dd, &tc_settings, raw)
                }) as std::sync::Arc<dyn Fn(&str) -> String + Send + Sync>
            })
        } else {
            None
        };
    #[cfg(not(feature = "local-ai"))]
    let polish_fn: Option<std::sync::Arc<dyn Fn(&str) -> String + Send + Sync>> = {
        let _ = tc_settings;
        None
    };

    speech.start_live(
        app,
        audio.inner().clone(),
        data_dir.path,
        diktat,
        hotwords,
        proj_path,
        quote_style,
        polish_fn,
    )
}

#[tauri::command]
pub fn dictation_stop(
    speech: tauri::State<'_, crate::dictation_state::SpeechCoordinator>,
) {
    speech.stop_live();
}

#[tauri::command]
pub fn dictation_calibrate_noise(
    speech: tauri::State<'_, crate::dictation_state::SpeechCoordinator>,
    device_name: Option<String>,
) -> Result<f32, String> {
    speech.calibrate_noise(device_name.as_deref())
}

#[tauri::command]
pub fn dictation_unload_model(
    speech: tauri::State<'_, crate::dictation_state::SpeechCoordinator>,
) {
    speech.unload_engine();
}

#[tauri::command]
pub async fn dictation_transcribe_file(
    app: tauri::AppHandle,
    speech: tauri::State<'_, crate::dictation_state::SpeechCoordinator>,
    request: crate::dictation_state::DictationFileRequest,
) -> Result<crate::dictation_state::DictationFileResult, String> {
    let data_dir = resolve_data_dir(&app)?;
    let app_settings = load_settings(&data_dir.path).unwrap_or_default();
    #[cfg(feature = "local-ai")]
    if app_settings.text_core.coordinate_with_dictation {
        if let Some(text_core) = tauri::Manager::try_state::<crate::text_core_state::TextCoreCoordinator>(&app) {
            text_core.unload_all();
        }
    }
    let diktat = request.settings.clone().unwrap_or(app_settings.diktat);
    let proj_path = request
        .project_dir
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(PathBuf::from);
    let hotwords = if diktat.use_project_hotwords {
        collect_hotwords(&data_dir.path, proj_path.as_deref())
    } else {
        Vec::new()
    };
    let coord = speech.inner().clone();
    let data_path = data_dir.path;
    tauri::async_runtime::spawn_blocking(move || {
        coord.transcribe_file_blocking(&app, &data_path, request, diktat, hotwords)
    })
    .await
    .map_err(|e| format!("Transkriptions-Task abgebrochen: {e}"))?
}

#[tauri::command]
pub fn dictation_cancel_file(
    speech: tauri::State<'_, crate::dictation_state::SpeechCoordinator>,
) {
    speech.cancel_file();
}

// =============================================================================
// Spec 021: Lokale KI (text_core T0–T6), ProjektGedächtnis & BYOM (.gguf)
// =============================================================================

#[tauri::command]
pub fn get_text_core_settings(app: tauri::AppHandle) -> Result<sm_core::TextCoreSettings, String> {
    let data_dir = resolve_data_dir(&app)?;
    let settings = load_settings(&data_dir.path).map_err(|e| e.to_string())?;
    Ok(settings.text_core)
}

#[tauri::command]
pub fn save_text_core_settings(
    app: tauri::AppHandle,
    settings: sm_core::TextCoreSettings,
) -> Result<(), String> {
    let data_dir = resolve_data_dir(&app)?;
    let mut app_settings = load_settings(&data_dir.path).unwrap_or_default();
    app_settings.text_core = settings;
    save_settings(&data_dir.path, &app_settings).map_err(|e| e.to_string())
}

#[cfg(feature = "local-ai")]
#[tauri::command]
pub fn text_core_status(
    app: tauri::AppHandle,
    text_core: tauri::State<'_, crate::text_core_state::TextCoreCoordinator>,
) -> Result<text_core::TextCoreStatusReport, String> {
    let data_dir = resolve_data_dir(&app)?;
    Ok(text_core.status(&data_dir.path))
}

#[cfg(feature = "local-ai")]
#[tauri::command]
pub fn text_core_unload(
    text_core: tauri::State<'_, crate::text_core_state::TextCoreCoordinator>,
) -> usize {
    text_core.unload_all()
}

#[cfg(feature = "local-ai")]
#[tauri::command]
pub fn text_core_cancel(
    text_core: tauri::State<'_, crate::text_core_state::TextCoreCoordinator>,
) {
    text_core.cancel();
}

#[cfg(feature = "local-ai")]
#[tauri::command]
pub async fn text_core_detect_languages(
    text_core: tauri::State<'_, crate::text_core_state::TextCoreCoordinator>,
    text: String,
    default_lang: Option<String>,
) -> Result<Vec<text_core::LanguageHit>, String> {
    let tc = text_core.inner().clone();
    let lang = default_lang.unwrap_or_else(|| "de".to_string());
    tauri::async_runtime::spawn_blocking(move || Ok(tc.detect_languages(&text, &lang)))
        .await
        .map_err(|e| format!("Spracherkennung abgebrochen: {e}"))?
}

#[cfg(feature = "local-ai")]
#[tauri::command]
pub async fn text_core_check_commas(
    app: tauri::AppHandle,
    speech: tauri::State<'_, crate::dictation_state::SpeechCoordinator>,
    text_core: tauri::State<'_, crate::text_core_state::TextCoreCoordinator>,
    text: String,
    include_ai: bool,
) -> Result<Vec<CommaHint>, String> {
    let data_dir = resolve_data_dir(&app)?;
    let app_settings = load_settings(&data_dir.path).unwrap_or_default();
    let tc = text_core.inner().clone();
    let sp = speech.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        tc.check_commas(&app, &data_dir.path, &sp, &app_settings.text_core, &text, include_ai)
    })
    .await
    .map_err(|e| format!("KI-Kommaprüfung abgebrochen: {e}"))?
}

#[cfg(feature = "local-ai")]
#[tauri::command]
pub async fn text_core_check_confusables(
    app: tauri::AppHandle,
    speech: tauri::State<'_, crate::dictation_state::SpeechCoordinator>,
    text_core: tauri::State<'_, crate::text_core_state::TextCoreCoordinator>,
    text: String,
) -> Result<Vec<text_core::ConfusableHit>, String> {
    let data_dir = resolve_data_dir(&app)?;
    let app_settings = load_settings(&data_dir.path).unwrap_or_default();
    let tc = text_core.inner().clone();
    let sp = speech.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        tc.check_confusables(&app, &data_dir.path, &sp, &app_settings.text_core, &text)
    })
    .await
    .map_err(|e| format!("Verwechslungs-Radar abgebrochen: {e}"))?
}

#[cfg(feature = "local-ai")]
#[tauri::command]
pub async fn text_core_extract_entities(
    app: tauri::AppHandle,
    speech: tauri::State<'_, crate::dictation_state::SpeechCoordinator>,
    text_core: tauri::State<'_, crate::text_core_state::TextCoreCoordinator>,
    text: String,
    project_dir: Option<String>,
    labels: Option<Vec<String>>,
) -> Result<Vec<text_core::EntityHit>, String> {
    let data_dir = resolve_data_dir(&app)?;
    let app_settings = load_settings(&data_dir.path).unwrap_or_default();
    let tc = text_core.inner().clone();
    let sp = speech.inner().clone();
    let proj_opt = project_dir
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(PathBuf::from);
    let label_vec = labels.unwrap_or_default();
    tauri::async_runtime::spawn_blocking(move || {
        tc.extract_entities(
            &app,
            &data_dir.path,
            &sp,
            &app_settings.text_core,
            proj_opt.as_deref(),
            &text,
            &label_vec,
        )
    })
    .await
    .map_err(|e| format!("Begriffs-Radar abgebrochen: {e}"))?
}

#[cfg(feature = "local-ai")]
#[tauri::command]
pub async fn text_core_extract_times(
    text_core: tauri::State<'_, crate::text_core_state::TextCoreCoordinator>,
    text: String,
) -> Result<Vec<text_core::TimeHit>, String> {
    let tc = text_core.inner().clone();
    tauri::async_runtime::spawn_blocking(move || Ok(tc.extract_times(&text)))
        .await
        .map_err(|e| format!("Zeit-Finder abgebrochen: {e}"))?
}

#[cfg(feature = "local-ai")]
#[derive(serde::Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TaxoDraftSource {
    Entity { hit: text_core::EntityHit },
    Time { hit: text_core::TimeHit, chapter_name: Option<String> },
    Selection { text: String, context: Option<String> },
}

#[cfg(feature = "local-ai")]
#[tauri::command]
pub fn text_core_build_taxo_draft(
    text_core: tauri::State<'_, crate::text_core_state::TextCoreCoordinator>,
    project_dir: Option<String>,
    source: TaxoDraftSource,
) -> sm_core::TaxoDraft {
    let proj_opt = project_dir
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(PathBuf::from);
    match source {
        TaxoDraftSource::Entity { hit } => {
            text_core.build_taxo_draft_from_entity(proj_opt.as_deref(), &hit)
        }
        TaxoDraftSource::Time { hit, chapter_name } => text_core.build_taxo_draft_from_time(
            proj_opt.as_deref(),
            &hit,
            chapter_name.as_deref().unwrap_or(""),
        ),
        TaxoDraftSource::Selection { text, context } => {
            let trimmed = text.trim();
            let entities = text_core.extract_times(trimmed);
            if let Some(th) = entities.first() {
                text_core.build_taxo_draft_from_time(proj_opt.as_deref(), th, "")
            } else {
                let fake_entity = text_core::EntityHit {
                    from_utf16: 0,
                    to_utf16: trimmed.encode_utf16().count(),
                    line: 1,
                    text: trimmed.to_string(),
                    label: "Begriff".to_string(),
                    score: 1.0,
                    context: context.unwrap_or_else(|| trimmed.to_string()),
                    in_taxo: false,
                    in_vocab: false,
                    source: "selection".to_string(),
                };
                text_core.build_taxo_draft_from_entity(proj_opt.as_deref(), &fake_entity)
            }
        }
    }
}

#[cfg(feature = "local-ai")]
#[tauri::command]
pub async fn text_core_note_echoes(
    app: tauri::AppHandle,
    speech: tauri::State<'_, crate::dictation_state::SpeechCoordinator>,
    text_core: tauri::State<'_, crate::text_core_state::TextCoreCoordinator>,
    project_dir: String,
    query_text: String,
    limit: Option<usize>,
) -> Result<Vec<text_core::NoteEchoHit>, String> {
    let data_dir = resolve_data_dir(&app)?;
    let app_settings = load_settings(&data_dir.path).unwrap_or_default();
    let tc = text_core.inner().clone();
    let sp = speech.inner().clone();
    let proj = PathBuf::from(project_dir);
    tauri::async_runtime::spawn_blocking(move || {
        Ok(tc.note_echoes(
            &app,
            &data_dir.path,
            &sp,
            &app_settings.text_core,
            &proj,
            &query_text,
            limit.unwrap_or(8),
        ))
    })
    .await
    .map_err(|e| format!("Notiz-Echo abgebrochen: {e}"))?
}

#[cfg(feature = "local-ai")]
#[tauri::command]
pub async fn text_core_find_duplicates(
    app: tauri::AppHandle,
    speech: tauri::State<'_, crate::dictation_state::SpeechCoordinator>,
    text_core: tauri::State<'_, crate::text_core_state::TextCoreCoordinator>,
    project_dir: String,
    min_score: Option<f64>,
    limit: Option<usize>,
) -> Result<Vec<text_core::DuplicateHit>, String> {
    let data_dir = resolve_data_dir(&app)?;
    let app_settings = load_settings(&data_dir.path).unwrap_or_default();
    let tc = text_core.inner().clone();
    let sp = speech.inner().clone();
    let proj = PathBuf::from(project_dir);
    tauri::async_runtime::spawn_blocking(move || {
        Ok(tc.find_duplicates(
            &app,
            &data_dir.path,
            &sp,
            &app_settings.text_core,
            &proj,
            min_score.unwrap_or(0.55),
            limit.unwrap_or(15),
        ))
    })
    .await
    .map_err(|e| format!("Doppelungs-Radar abgebrochen: {e}"))?
}

#[cfg(feature = "local-ai")]
#[tauri::command]
pub async fn text_core_consistency_check(
    text_core: tauri::State<'_, crate::text_core_state::TextCoreCoordinator>,
    project_dir: String,
    chapter_path: Option<String>,
    content: String,
) -> Result<text_core::ConsistencyReport, String> {
    let tc = text_core.inner().clone();
    let proj = PathBuf::from(project_dir);
    let ch = chapter_path.unwrap_or_default();
    tauri::async_runtime::spawn_blocking(move || Ok(tc.consistency_check(&proj, &ch, &content)))
        .await
        .map_err(|e| format!("Konsistenz-Check abgebrochen: {e}"))?
}

#[cfg(feature = "local-ai")]
#[tauri::command]
pub fn text_core_list_byom_models(
    app: tauri::AppHandle,
    text_core: tauri::State<'_, crate::text_core_state::TextCoreCoordinator>,
) -> Result<Vec<text_core::ByomModelInfo>, String> {
    let data_dir = resolve_data_dir(&app)?;
    Ok(text_core.list_byom_models(&data_dir.path))
}

#[cfg(feature = "local-ai")]
#[tauri::command]
pub fn text_core_open_llm_folder(app: tauri::AppHandle) -> Result<(), String> {
    let data_dir = resolve_data_dir(&app)?;
    let llm_dir = text_core::llm_models_dir(&data_dir.path);
    std::fs::create_dir_all(&llm_dir).map_err(|e| e.to_string())?;
    app.opener()
        .open_path(llm_dir.to_string_lossy().into_owned(), None::<&str>)
        .map_err(|e| format!("Modell-Ordner konnte nicht geöffnet werden: {e}"))
}

#[cfg(feature = "local-ai")]
#[tauri::command]
pub async fn text_core_run_workshop_task(
    app: tauri::AppHandle,
    speech: tauri::State<'_, crate::dictation_state::SpeechCoordinator>,
    text_core: tauri::State<'_, crate::text_core_state::TextCoreCoordinator>,
    request_id: String,
    request: text_core::LlmRequest,
    project_dir: Option<String>,
    chapter_path: Option<String>,
) -> Result<String, String> {
    let data_dir = resolve_data_dir(&app)?;
    let app_settings = load_settings(&data_dir.path).unwrap_or_default();
    let tc = text_core.inner().clone();
    let sp = speech.inner().clone();
    let proj_opt = project_dir
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(PathBuf::from);
    let ch = chapter_path.unwrap_or_default();
    tauri::async_runtime::spawn_blocking(move || {
        tc.run_workshop_task(
            &app,
            &data_dir.path,
            &sp,
            &app_settings.text_core,
            proj_opt.as_deref(),
            &ch,
            request,
            request_id,
        )
    })
    .await
    .map_err(|e| format!("KI-Werkstatt abgebrochen: {e}"))?
}

// Kompakte No-Op-Stubs für Builds ohne `--features local-ai` (Spec 022 DoD)
#[cfg(not(feature = "local-ai"))]
#[tauri::command]
pub fn text_core_status() -> Result<serde_json::Value, String> {
    Ok(serde_json::json!({
        "runtime_installed": false,
        "state_label": "Deaktiviert (ohne local-ai gebaut)",
        "busy": false,
        "loaded_count": 0,
        "modules": [],
        "byom_models_dir": "",
        "byom_models_count": 0,
        "byom_cli_available": false
    }))
}

#[cfg(not(feature = "local-ai"))]
#[tauri::command]
pub fn text_core_unload() -> usize { 0 }

#[cfg(not(feature = "local-ai"))]
#[tauri::command]
pub fn text_core_cancel() {}

#[cfg(not(feature = "local-ai"))]
#[tauri::command]
pub async fn text_core_detect_languages() -> Result<Vec<serde_json::Value>, String> { Ok(Vec::new()) }

#[cfg(not(feature = "local-ai"))]
#[tauri::command]
pub async fn text_core_check_commas(text: String) -> Result<Vec<CommaHint>, String> {
    Ok(core_analyze_commas(&text))
}

#[cfg(not(feature = "local-ai"))]
#[tauri::command]
pub async fn text_core_check_confusables() -> Result<Vec<serde_json::Value>, String> { Ok(Vec::new()) }

#[cfg(not(feature = "local-ai"))]
#[tauri::command]
pub async fn text_core_extract_entities() -> Result<Vec<serde_json::Value>, String> { Ok(Vec::new()) }

#[cfg(not(feature = "local-ai"))]
#[tauri::command]
pub async fn text_core_extract_times() -> Result<Vec<serde_json::Value>, String> { Ok(Vec::new()) }

#[cfg(not(feature = "local-ai"))]
#[tauri::command]
pub fn text_core_build_taxo_draft() -> sm_core::TaxoDraft { sm_core::TaxoDraft::default() }

#[cfg(not(feature = "local-ai"))]
#[tauri::command]
pub async fn text_core_note_echoes() -> Result<Vec<serde_json::Value>, String> { Ok(Vec::new()) }

#[cfg(not(feature = "local-ai"))]
#[tauri::command]
pub async fn text_core_find_duplicates() -> Result<Vec<serde_json::Value>, String> { Ok(Vec::new()) }

#[cfg(not(feature = "local-ai"))]
#[tauri::command]
pub async fn text_core_consistency_check() -> Result<serde_json::Value, String> {
    Ok(serde_json::json!({ "findings": [], "summary": "local-ai ist in diesem Build deaktiviert." }))
}

#[cfg(not(feature = "local-ai"))]
#[tauri::command]
pub fn text_core_list_byom_models() -> Result<Vec<serde_json::Value>, String> { Ok(Vec::new()) }

#[cfg(not(feature = "local-ai"))]
#[tauri::command]
pub fn text_core_open_llm_folder(app: tauri::AppHandle) -> Result<(), String> {
    let data_dir = resolve_data_dir(&app)?;
    let llm_dir = data_dir.path.join("models").join("llm");
    std::fs::create_dir_all(&llm_dir).map_err(|e| e.to_string())?;
    app.opener()
        .open_path(llm_dir.to_string_lossy().into_owned(), None::<&str>)
        .map_err(|e| format!("Modell-Ordner konnte nicht geöffnet werden: {e}"))
}

#[cfg(not(feature = "local-ai"))]
#[tauri::command]
pub async fn text_core_run_workshop_task() -> Result<String, String> {
    Err("Dieses Build wurde ohne Feature 'local-ai' erstellt.".to_string())
}

// =============================================================================
// Spec 022: Theme-Studio, Hybrid-Ghostwriter, Alltagshelfer & v1.0-Finish
// =============================================================================

pub struct StartupOpenPathState(pub std::sync::Mutex<Option<String>>);

#[tauri::command]
pub fn get_startup_open_path(
    state: tauri::State<'_, StartupOpenPathState>,
) -> Option<String> {
    state.0.lock().ok().and_then(|mut g| g.take())
}

#[tauri::command]
pub async fn ghostwriter_suggest(
    app: tauri::AppHandle,
    prefix: String,
    text: String,
    project_dir: Option<String>,
    min_chars: Option<usize>,
) -> Result<Option<String>, String> {
    let data_dir = resolve_data_dir(&app).ok().map(|d| d.path);
    let proj_opt = project_dir
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(PathBuf::from);
    let min_c = min_chars.unwrap_or(4);
    tauri::async_runtime::spawn_blocking(move || {
        let idx = sm_core::GhostwriterIndex::build(&text, proj_opt.as_deref(), data_dir.as_deref());
        Ok(idx.suggest(&prefix, min_c))
    })
    .await
    .map_err(|e| format!("Ghostwriter-Fehler: {e}"))?
}

#[tauri::command]
pub fn get_ghostwriter_settings(app: tauri::AppHandle) -> Result<sm_core::GhostwriterSettings, String> {
    let data_dir = resolve_data_dir(&app)?;
    let settings = load_settings(&data_dir.path).map_err(|e| e.to_string())?;
    Ok(settings.ghostwriter)
}

#[tauri::command]
pub fn save_ghostwriter_settings(
    app: tauri::AppHandle,
    settings: sm_core::GhostwriterSettings,
) -> Result<(), String> {
    let data_dir = resolve_data_dir(&app)?;
    let mut app_settings = load_settings(&data_dir.path).unwrap_or_default();
    app_settings.ghostwriter = settings;
    save_settings(&data_dir.path, &app_settings).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn load_search_store_cmd(app: tauri::AppHandle) -> Result<sm_core::SearchHistoryStore, String> {
    let data_dir = resolve_data_dir(&app)?;
    sm_core::load_search_store(&data_dir.path).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn save_search_store_cmd(
    app: tauri::AppHandle,
    store: sm_core::SearchHistoryStore,
) -> Result<(), String> {
    let data_dir = resolve_data_dir(&app)?;
    sm_core::save_search_store(&data_dir.path, &store).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn push_search_history_cmd(
    app: tauri::AppHandle,
    query: String,
) -> Result<sm_core::SearchHistoryStore, String> {
    let data_dir = resolve_data_dir(&app)?;
    let mut store = sm_core::load_search_store(&data_dir.path).unwrap_or_default();
    sm_core::push_search_history(&mut store, &query, 20);
    sm_core::save_search_store(&data_dir.path, &store).map_err(|e| e.to_string())?;
    Ok(store)
}

#[tauri::command]
pub fn save_user_theme_cmd(
    app: tauri::AppHandle,
    payload: sm_core::ThemeStudioPayload,
) -> Result<sm_core::DiscoveredTheme, String> {
    let data_dir = resolve_data_dir(&app)?;
    sm_core::save_user_theme(&data_dir.path, &payload).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn export_theme_bundle_cmd(
    app: tauri::AppHandle,
    theme_id: String,
    dest_path: String,
) -> Result<(), String> {
    let assets_dir = resolve_assets_dir(&app)?;
    let data_dir = resolve_data_dir(&app)?;
    sm_core::export_theme_bundle(
        &assets_dir.join("themes"),
        &data_dir.path.join("themes"),
        &theme_id,
        Path::new(&dest_path),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn import_theme_bundle_cmd(
    app: tauri::AppHandle,
    src_path: String,
) -> Result<sm_core::DiscoveredTheme, String> {
    let data_dir = resolve_data_dir(&app)?;
    sm_core::import_theme_bundle(Path::new(&src_path), &data_dir.path).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn read_standalone_recipe_cmd(abs_path: String) -> Result<String, String> {
    sm_core::read_standalone_recipe_file(Path::new(&abs_path)).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn save_standalone_recipe_cmd(
    abs_path: String,
    content: String,
) -> Result<sm_core::RecipePreviewPayload, String> {
    sm_core::save_standalone_recipe_file(Path::new(&abs_path), &content).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn parse_standalone_recipe_cmd(
    abs_path: Option<String>,
    raw_source: Option<String>,
    target_servings: Option<u32>,
) -> Result<sm_core::RecipePreviewPayload, String> {
    let path_opt = abs_path
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(Path::new);
    sm_core::parse_standalone_recipe_preview(path_opt, raw_source.as_deref(), target_servings)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn export_single_recipe_pdf_cmd(
    app: tauri::AppHandle,
    compiler: tauri::State<'_, sm_typst::EmbeddedTypstCompiler>,
    cook_path: String,
    output_pdf: String,
    options: sm_core::RecipeFormatOptions,
) -> Result<String, String> {
    let assets_dir = resolve_assets_dir(&app)?;
    let data_dir = resolve_data_dir(&app)?;
    let raw_cook = sm_core::read_standalone_recipe_file(Path::new(&cook_path)).map_err(|e| e.to_string())?;
    let fallback_title = Path::new(&cook_path)
        .file_stem()
        .and_then(|s| s.to_str())
        .map(|s| s.replace(['_', '-'], " "));
    let preview = sm_core::parse_recipe_with_warenkunde(
        None,
        &raw_cook,
        fallback_title.as_deref(),
        options.portionen,
    )
    .map_err(|e| e.to_string())?;
    let json_bytes = serde_json::to_vec(&preview.recipe).map_err(|e| e.to_string())?;
    let mut generated_assets: HashMap<String, Vec<u8>> = HashMap::new();
    generated_assets.insert("rezept_single.json".to_string(), json_bytes);

    let presets = load_all_presets(&assets_dir, &data_dir.path).map_err(|e| e.to_string())?;
    let preset = presets
        .iter()
        .find(|p| p.id == "kochbuch")
        .or_else(|| presets.first())
        .ok_or_else(|| "Kein Export-Preset gefunden.".to_string())?;
    let template_path = sm_core::resolve_preset_template_path(preset, &assets_dir, &data_dir.path)
        .map_err(|e| e.to_string())?;
    sm_core::stage_template_media(&template_path, &mut generated_assets).map_err(|e| e.to_string())?;

    let mut cfg = preset.to_effective_config(&ExportOverrides {
        proof_mode: Some("clean".to_string()),
        ..Default::default()
    });
    cfg.meta.title = preview.recipe.title.clone();
    let config_json = serde_json::to_string(&cfg).map_err(|e| e.to_string())?;
    let body = sm_core::build_standalone_recipe_typst("rezept_single.json", &options);
    let out_path = PathBuf::from(&output_pdf);
    if let Some(parent) = out_path.parent() {
        if !parent.as_os_str().is_empty() {
            let _ = std::fs::create_dir_all(parent);
        }
    }
    let _res = compile_staged(
        compiler.inner(),
        &StagedCompileRequest {
            template_path,
            output_pdf: out_path.clone(),
            source_root: Path::new(&cook_path).parent().map(Path::to_path_buf),
            chapters: vec![("manuscript.typ".to_string(), body)],
            generated_assets,
            config_json,
            book_plan_json: None,
        },
    )
    .map_err(|e| e.to_string())?;
    Ok(out_path.to_string_lossy().into_owned())
}

#[tauri::command]
pub fn get_handbook_markdown() -> String {
    include_str!("../../../docs/ANLEITUNG.md").to_string()
}

#[derive(serde::Serialize)]
pub struct AppAboutInfoDto {
    pub version: String,
    pub features: Vec<String>,
    pub data_dir: String,
    pub portable: bool,
    pub licenses_text: String,
    pub credit: String,
}

#[tauri::command]
pub fn get_app_about_info(app: tauri::AppHandle) -> Result<AppAboutInfoDto, String> {
    let data_dir = resolve_data_dir(&app)?;
    let mut features = Vec::new();
    #[cfg(feature = "local-ai")]
    features.push("local-ai".to_string());
    if sm_core::taxo_engine_name() == "taxolang-native" {
        features.push("taxolang-native".to_string());
    } else {
        features.push("taxolang-fallback".to_string());
    }
    Ok(AppAboutInfoDto {
        version: env!("CARGO_PKG_VERSION").to_string(),
        features,
        data_dir: data_dir.path.to_string_lossy().into_owned(),
        portable: data_dir.portable,
        licenses_text: include_str!("../../../LICENSES.txt").to_string(),
        credit: "Developed by Gemini and a Human".to_string(),
    })
}

#[tauri::command]
pub fn open_data_dir_folder(app: tauri::AppHandle) -> Result<(), String> {
    let data_dir = resolve_data_dir(&app)?;
    std::fs::create_dir_all(&data_dir.path).map_err(|e| e.to_string())?;
    app.opener()
        .open_path(data_dir.path.to_string_lossy().into_owned(), None::<&str>)
        .map_err(|e| format!("Datenordner konnte nicht geöffnet werden: {e}"))
}

#[tauri::command]
pub fn extract_office_tables_cmd(path: String) -> Result<Vec<sm_core::ImportedTableDto>, String> {
    sm_core::extract_office_tables(Path::new(&path)).map_err(|e| e.to_string())
}

#[derive(Debug, Clone, Deserialize)]
pub struct RenderRecipeProsaRequest {
    pub project_dir: Option<String>,
    pub rel_path: Option<String>,
    pub abs_path: Option<String>,
    pub raw_source: Option<String>,
    pub target_servings: Option<u32>,
    #[serde(default)]
    pub empty_template: bool,
    #[serde(default)]
    pub options: sm_core::sm_cooklang::ProsaRecipeRenderOptions,
}

#[tauri::command]
pub fn render_recipe_as_prosa_cmd(request: RenderRecipeProsaRequest) -> Result<String, String> {
    if request.empty_template {
        return Ok(sm_core::sm_cooklang::render_empty_recipe_template(
            &request.options,
        ));
    }

    let (raw, fallback_title) = if let Some(src) = request.raw_source {
        let fb = request
            .rel_path
            .as_deref()
            .or(request.abs_path.as_deref())
            .and_then(|p| Path::new(p).file_stem().and_then(|s| s.to_str()))
            .map(|s| s.replace(['_', '-'], " "));
        (src, fb)
    } else if let (Some(proj), Some(rel)) = (request.project_dir.as_deref(), request.rel_path.as_deref()) {
        let raw = sm_core::read_recipe_file(Path::new(proj), rel).map_err(|e| e.to_string())?;
        let fb = Path::new(rel)
            .file_stem()
            .and_then(|s| s.to_str())
            .map(|s| s.replace(['_', '-'], " "));
        (raw, fb)
    } else if let Some(abs) = request.abs_path.as_deref() {
        let raw = sm_core::read_standalone_recipe_file(Path::new(abs)).map_err(|e| e.to_string())?;
        let fb = Path::new(abs)
            .file_stem()
            .and_then(|s| s.to_str())
            .map(|s| s.replace(['_', '-'], " "));
        (raw, fb)
    } else {
        return Err("Keine Rezeptquelle angegeben.".to_string());
    };

    let parsed = sm_core::sm_cooklang::parse_cooklang_recipe(
        &raw,
        fallback_title.as_deref(),
        request.target_servings,
    )
    .map_err(|e| e.to_string())?;

    Ok(sm_core::sm_cooklang::render_recipe_to_prosa_typst(
        &parsed,
        &request.options,
    ))
}

#[tauri::command]
pub fn list_setzkasten_packages_cmd(
    app: tauri::AppHandle,
    project_dir: Option<String>,
) -> Result<Vec<sm_core::SetzkastenSummaryDto>, String> {
    let resolver = build_resolver(&app, project_dir.as_deref())?;
    let list = sm_core::discover_setzkasten_packages(&resolver).map_err(|e| e.to_string())?;
    Ok(list.iter().map(sm_core::SetzkastenSummaryDto::from).collect())
}

#[tauri::command]
pub fn list_available_fonts_cmd(
    compiler: tauri::State<'_, sm_typst::EmbeddedTypstCompiler>,
    project_dir: Option<String>,
) -> Result<Vec<sm_typst::AvailableFontDto>, String> {
    let proj = project_dir
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(PathBuf::from);
    Ok(compiler.list_available_fonts(proj.as_deref()))
}

#[tauri::command]
pub fn vectorize_preview(
    source_path: String,
    options: Option<sm_core::VectorizeOptions>,
) -> Result<sm_core::VectorizeResult, String> {
    let opts = options.unwrap_or_default();
    sm_core::vectorize_file(Path::new(&source_path), &opts).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn vectorize_save(
    source_path: String,
    project_dir: String,
    target_rel_path: String,
    options: Option<sm_core::VectorizeOptions>,
) -> Result<sm_core::VectorizeSaveResult, String> {
    let opts = options.unwrap_or_default();
    sm_core::save_vectorized_svg(
        Path::new(&source_path),
        Path::new(&project_dir),
        &target_rel_path,
        &opts,
    )
    .map_err(|e| e.to_string())
}
