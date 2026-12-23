use std::collections::HashMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use serde_json::Value as JsonValue;
use sm_core::{
    compile_inline, compile_staged, load_presets_from_dir, load_project, load_settings,
    load_theme_css as core_load_theme_css, read_manuscript,
    read_plugin_config as core_read_plugin_config, save_settings, scan_plugins, scan_themes,
    to_typst_root_relative, write_manuscript, write_plugin_config as core_write_plugin_config,
    CliTypstCompiler, CompileRequest, DiscoveredTheme, ExportOverrides, Preset, ProjectMeta,
    StagedCompileRequest, TypstCompiler,
};

use crate::paths::{plugin_entry_url, resolve_assets_dir, resolve_data_dir};

#[derive(Debug, Clone, Serialize)]
pub struct OpenedFile {
    pub path: String,
    pub name: String,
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

#[tauri::command]
pub fn open_file(path: String) -> Result<OpenedFile, String> {
    let p = PathBuf::from(&path);
    let content = read_manuscript(&p).map_err(|e| e.to_string())?;
    let name = p
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.clone());
    Ok(OpenedFile {
        path,
        name,
        content,
    })
}

#[tauri::command]
pub fn save_file(path: String, content: String) -> Result<(), String> {
    write_manuscript(PathBuf::from(&path).as_path(), &content).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn open_project(path: String) -> Result<ProjectDto, String> {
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

    Ok(ProjectDto {
        root_dir: loaded.root_dir.to_string_lossy().into_owned(),
        manifest_path: loaded.manifest_path.to_string_lossy().into_owned(),
        meta: loaded.manifest.project,
        chapters,
    })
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
    id: String,
    persist: Option<bool>,
) -> Result<String, String> {
    let assets_dir = resolve_assets_dir(&app)?;
    let data_dir = resolve_data_dir(&app)?;
    let themes = scan_themes(&assets_dir.join("themes"), &data_dir.path.join("themes"))
        .map_err(|e| e.to_string())?;
    let css = core_load_theme_css(&themes, &id).map_err(|e| e.to_string())?;

    if persist.unwrap_or(true) {
        let mut settings = load_settings(&data_dir.path).map_err(|e| e.to_string())?;
        settings.active_theme = id;
        save_settings(&data_dir.path, &settings).map_err(|e| e.to_string())?;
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
        compile_inline(&compiler, &template_path, content, config_json, output_pdf)
            .map_err(|e| e.to_string())?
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
