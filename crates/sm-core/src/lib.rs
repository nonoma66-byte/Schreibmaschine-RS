pub mod compiler;
pub mod document;
pub mod error;
pub mod media;
pub mod plugin;
pub mod preset;
pub mod project;
pub mod settings;
pub mod theme;

pub use compiler::{
    compile_inline, compile_staged, to_typst_root_relative, CliTypstCompiler, CompileRequest,
    CompileResult, StagedCompileRequest, TypstCompiler,
};
pub use document::{read_manuscript, write_manuscript};
pub use error::CoreError;
pub use media::{
    detect_csv_delimiter, import_csv, import_image, parse_csv, read_csv_full, read_csv_preview,
    resolve_project_relative, sanitize_filename, serialize_csv, write_csv_full, CsvData,
    CsvPreview, ALLOWED_CSV_EXTS, ALLOWED_IMAGE_EXTS, DATA_DIR_NAME, IMAGES_DIR_NAME,
};
pub use plugin::{
    resolve_plugin_asset, scan_plugins, DiscoveredPlugin, PluginManifest, PLUGIN_MANIFEST_NAME,
};
pub use preset::{
    load_preset, load_presets_from_dir, EffectiveExportConfig, ExportMeta, ExportOverrides,
    HeaderConfig, PageConfig, Preset, StructureConfig, TypographyConfig,
};
pub use project::{
    load_project, ChapterEntry, LoadedProject, ProjectManifest, ProjectMeta, PROJECT_MANIFEST_NAME,
};
pub use settings::{
    load_settings, read_plugin_config, save_settings, validate_id, write_plugin_config,
    AppSettings, AtmosphereSettings, PLUGIN_CONFIGS_DIR_NAME, SETTINGS_FILE_NAME,
};
pub use theme::{
    load_theme_css, scan_themes, DiscoveredTheme, ThemeAtmosphere, ThemeManifest, THEME_CSS_NAME,
    THEME_MANIFEST_NAME,
};
