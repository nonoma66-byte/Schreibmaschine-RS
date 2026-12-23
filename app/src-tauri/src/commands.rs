use std::collections::HashMap;
use std::path::PathBuf;

use audio_core::{
    list_ambience_presets, normalize_ambience_preset, scan_sound_profiles, AmbiencePresetInfo,
    AudioConfig, AudioEngine, DiscoveredSoundProfile, KeySoundKind,
};
use serde::{Deserialize, Serialize};
use serde_json::Value as JsonValue;
use sm_core::{
    compile_inline, compile_staged, import_csv as core_import_csv,
    import_image as core_import_image, load_presets_from_dir, load_project, load_settings,
    load_theme_css as core_load_theme_css, read_csv_full as core_read_csv_full,
    read_csv_preview as core_read_csv_preview, read_manuscript,
    read_plugin_config as core_read_plugin_config, save_settings, scan_plugins, scan_themes,
    to_typst_root_relative, write_csv_full as core_write_csv_full, write_manuscript,
    write_plugin_config as core_write_plugin_config, AtmosphereSettings, CliTypstCompiler,
    CompileRequest, CsvData, CsvPreview, DiscoveredTheme, ExportOverrides, Preset, ProjectMeta,
    StagedCompileRequest, TypstCompiler,
};

use crate::paths::{
    asset_base_url, plugin_entry_url, resolve_assets_dir, resolve_data_dir, ActiveRootState,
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
pub struct ProjectDto {
    pub root_dir: String,
    pub manifest_path: String,
    pub meta: ProjectMeta,
    pub chapters: Vec<ChapterDto>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProjectChapterContentDto {
    pub title: String,
    pub file: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ThemeListDto {
    pub active_theme: String,
    pub themes: Vec<DiscoveredTheme>,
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
}

#[derive(Debug, Clone, Serialize)]
pub struct ExportPdfResponse {
    pub output_pdf: String,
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
    state: tauri::State<'_, ActiveRootState>,
    path: String,
    content: String,
) -> Result<(), String> {
    let p = PathBuf::from(&path);
    write_manuscript(p.as_path(), &content).map_err(|e| e.to_string())?;
    if let Some(parent) = p.parent() {
        update_active_root(&state, Some(parent.to_path_buf()));
    }
    Ok(())
}

#[tauri::command]
pub fn open_project(
    state: tauri::State<'_, ActiveRootState>,
    path: String,
) -> Result<ProjectDto, String> {
    let loaded = load_project(PathBuf::from(&path).as_path()).map_err(|e| e.to_string())?;
    let mut chapters = Vec::with_capacity(loaded.manifest.chapters.len());
    for entry in &loaded.manifest.chapters {
        let resolved = loaded.resolve_chapter(entry).map_err(|e| e.to_string())?;
        chapters.push(ChapterDto {
            title: entry.title.clone(),
            file: entry.file.clone(),
            path: resolved.to_string_lossy().into_owned(),
        });
    }

    update_active_root(&state, Some(loaded.root_dir.clone()));

    Ok(ProjectDto {
        root_dir: loaded.root_dir.to_string_lossy().into_owned(),
        manifest_path: loaded.manifest_path.to_string_lossy().into_owned(),
        meta: loaded.manifest.project,
        chapters,
    })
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
    load_presets_from_dir(&assets_dir.join("presets")).map_err(|e| e.to_string())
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

    Ok(ThemeListDto {
        active_theme,
        themes,
    })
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
    let css = core_load_theme_css(&themes, &id).map_err(|e| e.to_string())?;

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

fn fill_project_meta_overrides(overrides: &mut ExportOverrides, meta: &ProjectMeta) {
    if overrides.title.as_deref().unwrap_or("").is_empty() {
        overrides.title = Some(meta.title.clone());
    }
    if overrides.subtitle.as_deref().unwrap_or("").is_empty() {
        overrides.subtitle = Some(meta.subtitle.clone());
    }
    if overrides.author.as_deref().unwrap_or("").is_empty() {
        overrides.author = Some(meta.author.clone());
    }
    if overrides.lang.as_deref().unwrap_or("").is_empty() {
        overrides.lang = Some(meta.lang.clone());
    }
}

#[tauri::command]
pub fn export_pdf(
    app: tauri::AppHandle,
    request: ExportPdfRequest,
) -> Result<ExportPdfResponse, String> {
    let assets_dir = resolve_assets_dir(&app)?;
    let template_path = assets_dir.join("templates").join("universal.typ");
    let presets = load_presets_from_dir(&assets_dir.join("presets")).map_err(|e| e.to_string())?;
    let preset = presets
        .into_iter()
        .find(|p| p.id == request.preset_id)
        .ok_or_else(|| format!("Preset '{}' nicht gefunden.", request.preset_id))?;

    let mut overrides = request.overrides;
    let output_pdf = PathBuf::from(&request.output_pdf);
    let compiler = CliTypstCompiler::default();

    let source_root: Option<PathBuf> = if request.scope == "project" {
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

    let result = if has_staged {
        if request.scope == "project" {
            if let Some(proj_path) = request.project_path.as_deref() {
                let loaded =
                    load_project(PathBuf::from(proj_path).as_path()).map_err(|e| e.to_string())?;
                fill_project_meta_overrides(&mut overrides, &loaded.manifest.project);
            }
        }

        let chapters: Vec<(String, String)> = match request.staged_chapters {
            Some(list) if !list.is_empty() => list
                .into_iter()
                .map(|ch| (ch.file, ch.content))
                .collect(),
            _ => vec![(
                "manuscript.typ".to_string(),
                request.content.unwrap_or_default(),
            )],
        };

        let generated_assets: HashMap<String, Vec<u8>> = request
            .generated_assets
            .unwrap_or_default()
            .into_iter()
            .map(|(k, v)| (k, v.into_bytes()))
            .collect();

        let config = preset.to_effective_config(&overrides);
        let config_json = serde_json::to_string(&config).map_err(|e| e.to_string())?;

        compile_staged(
            &compiler,
            &StagedCompileRequest {
                template_path,
                source_root,
                chapters,
                generated_assets,
                config_json,
                output_pdf,
            },
        )
        .map_err(|e| e.to_string())?
    } else if request.scope == "project" {
        let proj_path = request
            .project_path
            .as_deref()
            .ok_or_else(|| "Kein Projektpfad für den Projektexport angegeben.".to_string())?;
        let loaded = load_project(PathBuf::from(proj_path).as_path()).map_err(|e| e.to_string())?;
        if loaded.manifest.chapters.is_empty() {
            return Err("Das Projekt enthält keine Kapitel.".to_string());
        }

        fill_project_meta_overrides(&mut overrides, &loaded.manifest.project);

        let mut chapters = Vec::with_capacity(loaded.manifest.chapters.len());
        for entry in &loaded.manifest.chapters {
            let abs = loaded.resolve_chapter(entry).map_err(|e| e.to_string())?;
            let rel = to_typst_root_relative(&loaded.root_dir, &abs).map_err(|e| e.to_string())?;
            chapters.push(rel);
        }

        let config = preset.to_effective_config(&overrides);
        let config_json = serde_json::to_string(&config).map_err(|e| e.to_string())?;

        compiler
            .compile(&CompileRequest {
                template_path,
                root_dir: loaded.root_dir,
                chapters,
                config_json,
                output_pdf,
            })
            .map_err(|e| e.to_string())?
    } else if let Some(content) = request.content.as_deref() {
        let config = preset.to_effective_config(&overrides);
        let config_json = serde_json::to_string(&config).map_err(|e| e.to_string())?;
        if source_root.is_some() {
            compile_staged(
                &compiler,
                &StagedCompileRequest {
                    template_path,
                    source_root,
                    chapters: vec![("manuscript.typ".to_string(), content.to_string())],
                    generated_assets: HashMap::new(),
                    config_json,
                    output_pdf,
                },
            )
            .map_err(|e| e.to_string())?
        } else {
            compile_inline(&compiler, &template_path, content, config_json, output_pdf)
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
        let config = preset.to_effective_config(&overrides);
        let config_json = serde_json::to_string(&config).map_err(|e| e.to_string())?;

        compiler
            .compile(&CompileRequest {
                template_path,
                root_dir,
                chapters: vec![rel],
                config_json,
                output_pdf,
            })
            .map_err(|e| e.to_string())?
    };

    Ok(ExportPdfResponse {
        output_pdf: result.output_pdf.to_string_lossy().into_owned(),
        warnings: result.warnings,
    })
}
