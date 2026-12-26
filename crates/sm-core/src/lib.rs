pub mod archive;
pub mod compiler;
pub mod doc_header;
pub mod document;
pub mod error;
pub mod media;
pub mod notes;
pub mod plugin;
pub mod preset;
pub mod project;
pub mod prosa_lexer;
pub mod resolver;
pub mod resources;
pub mod search;
pub mod settings;
pub mod snapshots;
pub mod theme;

pub use archive::{
    create_zip_from_dir, export_project_zip, extract_single_file_safe, extract_zip_safe,
    import_project_zip, list_zip_entries, ZipSummary,
};
pub use compiler::{
    compile_inline, compile_staged, to_typst_root_relative, CliTypstCompiler, CompileRequest,
    CompileResult, StagedCompileRequest, TypstCompiler,
};
pub use doc_header::{
    format_sm_header, parse_sm_header, remove_sm_header, upsert_sm_header, DocHeaderConfig,
};
pub use document::{read_manuscript, write_manuscript};
pub use error::CoreError;
pub use media::{
    detect_csv_delimiter, import_csv, import_image, parse_csv, read_csv_full, read_csv_preview,
    resolve_project_relative, sanitize_filename, serialize_csv, write_csv_full, CsvData,
    CsvPreview, ALLOWED_CSV_EXTS, ALLOWED_IMAGE_EXTS, DATA_DIR_NAME, IMAGES_DIR_NAME,
};
pub use notes::{
    delete_note, list_notes, read_note, rename_note, write_note, NoteEntry, ALLOWED_NOTE_EXTS,
    NOTES_DIR_NAME,
};
pub use plugin::{
    resolve_plugin_asset, scan_plugins, DiscoveredPlugin, PluginManifest, PLUGIN_MANIFEST_NAME,
};
pub use preset::{
    load_preset, load_presets_from_dir, EffectiveExportConfig, ExportMeta, ExportOverrides,
    HeaderConfig, PageConfig, Preset, StructureConfig, TypographyConfig,
};
pub use project::{
    add_project_chapter, create_project, create_project_with_template, load_project,
    move_project_chapter, remove_project_chapter, rename_project_chapter, save_project_manifest,
    update_project_settings, ChapterEntry, LoadedProject, ProjectBibliography, ProjectFootnotes,
    ProjectLayout, ProjectLayoutOverrides, ProjectManifest, ProjectMeta, ProjectUiConfig,
    PROJECT_MANIFEST_NAME,
};
pub use prosa_lexer::{lex_prosa_typst, prose_spans, LexSpan, SpanKind};
pub use resolver::{ResolvedResource, ResourceLayer, ResourceResolver};
pub use resources::{
    install_verified_resource_from_file, list_resources_with_status, load_resource_manifest,
    remove_resource, verify_sha256_file, ResourceEntry, ResourceManifest, ResourceStatusDto,
    RESOURCES_MANIFEST_NAME,
};
pub use search::{
    replace_in_project, search_project, ProjectFileMatches, ProjectReplaceResult,
    ProjectSearchMatch, ProjectSearchOptions,
};
pub use settings::{
    load_settings, push_recent_item, read_plugin_config, save_settings, validate_id,
    write_plugin_config, AppSettings, AtmosphereSettings, EditorSettings, RecentEntry,
    RulerButtonSlot, RulerButtonsSettings, RulerSettings, ThemeSettings, UiSettings,
    PLUGIN_CONFIGS_DIR_NAME, SETTINGS_FILE_NAME,
};
pub use snapshots::{
    create_snapshot, list_snapshot_files, list_snapshots, maybe_create_auto_snapshot,
    restore_snapshot, SnapshotInfo, SNAPSHOTS_DIR_NAME,
};
pub use theme::{
    load_theme_css, resolve_theme_asset, rewrite_theme_css_urls, scan_themes, DiscoveredTheme,
    ThemeAtmosphere, ThemeDesk, ThemeDeskCorners, ThemeDeskProp, ThemeGear, ThemeManifest,
    ThemeMechanics, ThemePreview, ThemeRuler, THEME_CSS_NAME, THEME_MANIFEST_NAME,
};
