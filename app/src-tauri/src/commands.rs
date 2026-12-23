use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use sm_core::{
    compile_inline, load_presets_from_dir, load_project, read_manuscript, to_typst_root_relative,
    write_manuscript, CliTypstCompiler, CompileRequest, ExportOverrides, Preset, ProjectMeta,
    TypstCompiler,
};

use crate::paths::resolve_assets_dir;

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
pub fn list_presets(app: tauri::AppHandle) -> Result<Vec<Preset>, String> {
    let assets_dir = resolve_assets_dir(&app)?;
    load_presets_from_dir(&assets_dir.join("presets")).map_err(|e| e.to_string())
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

    let result = if request.scope == "project" {
        let proj_path = request
            .project_path
            .as_deref()
            .ok_or_else(|| "Kein Projektpfad für den Projektexport angegeben.".to_string())?;
        let loaded = load_project(PathBuf::from(proj_path).as_path()).map_err(|e| e.to_string())?;
        if loaded.manifest.chapters.is_empty() {
            return Err("Das Projekt enthält keine Kapitel.".to_string());
        }

        if overrides.title.as_deref().unwrap_or("").is_empty() {
            overrides.title = Some(loaded.manifest.project.title.clone());
        }
        if overrides.subtitle.as_deref().unwrap_or("").is_empty() {
            overrides.subtitle = Some(loaded.manifest.project.subtitle.clone());
        }
        if overrides.author.as_deref().unwrap_or("").is_empty() {
            overrides.author = Some(loaded.manifest.project.author.clone());
        }
        if overrides.lang.as_deref().unwrap_or("").is_empty() {
            overrides.lang = Some(loaded.manifest.project.lang.clone());
        }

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
