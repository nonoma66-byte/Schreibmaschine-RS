pub mod compiler;
pub mod document;
pub mod error;
pub mod preset;
pub mod project;

pub use compiler::{
    compile_inline, to_typst_root_relative, CliTypstCompiler, CompileRequest, CompileResult,
    TypstCompiler,
};
pub use document::{read_manuscript, write_manuscript};
pub use error::CoreError;
pub use preset::{
    load_preset, load_presets_from_dir, EffectiveExportConfig, ExportMeta, ExportOverrides,
    HeaderConfig, PageConfig, Preset, StructureConfig, TypographyConfig,
};
pub use project::{
    load_project, ChapterEntry, LoadedProject, ProjectManifest, ProjectMeta, PROJECT_MANIFEST_NAME,
};
