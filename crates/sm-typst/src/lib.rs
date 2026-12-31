//! Eingebetteter Offline-Typst-Compiler (`typst 0.15.1`) für Schreibmaschine RS.
//!
//! Implementiert `sm_core::TypstCompiler` ohne externe `typst`-CLI-Abhängigkeit.
//! Der Font-Index (System-Schriften + eingebettete `typst-assets`) wird einmalig
//! gecached und kann über `spawn_warmup()` im Hintergrund vorab aufgebaut werden.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;

pub mod math;
pub mod preview;
use math::{compile_math_svg_uncached, normalize_formula, sanitize_hex_color, MathCacheKey, MathLruCache};
pub use preview::{PreviewDocumentResult, PreviewPageMeta, StagedPreviewRequest};

use sm_core::{CompileRequest, CompileResult, CoreError, TypstCompiler};
use typst::diag::{eco_format, FileError, FileResult, SourceDiagnostic};
use typst::foundations::{Bytes, Datetime, Dict, Value};
use typst::syntax::{FileId, RootedPath, Source, VirtualPath, VirtualRoot};
use typst::text::{Font, FontBook};
use typst::utils::LazyHash;
use typst::{Library, LibraryExt, World};
use typst_kit::datetime::Time;
use typst_kit::files::{FileLoader, FileStore, FsRoot};
use typst_kit::fonts::FontStore;
use typst_layout::PagedDocument;
use typst_pdf::PdfOptions;

const VIRTUAL_MAIN_NAME: &str = "/__sm_universal__.typ";

/// Eingebetteter Typst-Compiler mit einmalig gecachtem Font-Index (thread-safe).
#[derive(Clone, Default)]
pub struct EmbeddedTypstCompiler {
    fonts: Arc<OnceLock<FontStore>>,
    math_cache: Arc<Mutex<MathLruCache>>,
    pub(crate) preview_cache: Arc<Mutex<preview::PreviewLruCache>>,
}

impl EmbeddedTypstCompiler {
    /// Erzeugt eine neue Instanz ohne sofortiges I/O (Font-Scan erfolgt faul oder via `warmup()`).
    pub fn new() -> Self {
        Self {
            fonts: Arc::new(OnceLock::new()),
            math_cache: Arc::new(Mutex::new(MathLruCache::default())),
            preview_cache: Arc::new(Mutex::new(preview::PreviewLruCache::default())),
        }
    }

    /// Rendert gestagete Kapitel oder einen gesamten Buch-Bauplan zu gecachten SVGs inkl. Metadaten.
    pub fn render_staged_preview(
        &self,
        req: &StagedPreviewRequest,
    ) -> Result<PreviewDocumentResult, CoreError> {
        preview::render_staged_preview(self, req)
    }

    /// Aktuelle Anzahl gecachter Vorschau-Dokumente.
    pub fn preview_cache_len(&self) -> usize {
        self.preview_cache.lock().map(|c| c.len()).unwrap_or(0)
    }

    /// Rendert eine Typst-Math-Formel (inline oder block) mit 256-Einträge-LRU-Cache zu SVG.
    pub fn render_math_svg(
        &self,
        formula: &str,
        display: bool,
        text_color: Option<&str>,
    ) -> Result<String, CoreError> {
        let normalized = normalize_formula(formula);
        if normalized.is_empty() {
            return Err(CoreError::TypstCompile("Die Formel ist leer.".to_string()));
        }
        let color = sanitize_hex_color(text_color);
        let key = MathCacheKey {
            formula: normalized.clone(),
            display,
            color: color.clone(),
        };

        if let Ok(mut cache) = self.math_cache.lock() {
            if let Some(hit) = cache.get(&key) {
                return Ok(hit);
            }
        }

        let svg = compile_math_svg_uncached(self.font_store(), &normalized, display, &color)?;

        if let Ok(mut cache) = self.math_cache.lock() {
            cache.insert(key, svg.clone());
        }

        Ok(svg)
    }

    /// Aktuelle Anzahl gecachter Formel-SVGs.
    pub fn math_cache_len(&self) -> usize {
        self.math_cache.lock().map(|c| c.len()).unwrap_or(0)
    }

    /// Initialisiert den gemeinsamen Font-Index (eingebettete Typst-Fonts + System-Fonts).
    pub fn warmup(&self) {
        let _ = self.font_store();
    }

    /// Startet den einmaligen Font-Scan in einem benannten Hintergrund-Thread.
    pub fn spawn_warmup(&self) {
        let compiler = self.clone();
        let _ = thread::Builder::new()
            .name("sm-typst-fonts".to_string())
            .spawn(move || compiler.warmup());
    }

    fn font_store(&self) -> &FontStore {
        self.fonts.get_or_init(|| {
            let mut store = FontStore::new();
            store.extend(typst_kit::fonts::embedded());
            store.extend(typst_kit::fonts::system());
            store
        })
    }

    fn build_store_with_project_fonts(&self, extra_fonts_dir: Option<&Path>) -> Option<FontStore> {
        let dir = extra_fonts_dir?;
        if !dir.is_dir() {
            return None;
        }
        let has_font = fs::read_dir(dir).ok().is_some_and(|rd| {
            rd.flatten().any(|e| {
                e.path()
                    .extension()
                    .and_then(|s| s.to_str())
                    .is_some_and(|ext| matches!(ext.to_ascii_lowercase().as_str(), "ttf" | "otf" | "ttc" | "woff" | "woff2"))
            })
        });
        if !has_font {
            return None;
        }
        let mut store = FontStore::new();
        store.extend(typst_kit::fonts::scan(dir));
        store.extend(typst_kit::fonts::embedded());
        store.extend(typst_kit::fonts::system());
        Some(store)
    }

    /// Listet alle offline verfügbaren Schriftfamilien (Projekt > Eingebettet > System).
    pub fn list_available_fonts(&self, project_dir: Option<&Path>) -> Vec<AvailableFontDto> {
        use std::collections::BTreeMap;
        let mut by_key: BTreeMap<String, AvailableFontDto> = BTreeMap::new();

        let mut insert_family = |raw: &str, source: &str| {
            let clean = raw.trim();
            if clean.is_empty() {
                return;
            }
            let key = clean.to_lowercase();
            by_key.entry(key).or_insert_with(|| AvailableFontDto {
                family: clean.to_string(),
                source: source.to_string(),
            });
        };

        if let Some(proj) = project_dir {
            let fdir = proj.join("fonts");
            if fdir.is_dir() {
                for (_, info) in typst_kit::fonts::scan(&fdir) {
                    insert_family(&info.family, "project");
                }
            }
        }
        for (_, info) in typst_kit::fonts::embedded() {
            insert_family(&info.family, "embedded");
        }
        for (fam, _) in self.font_store().book().families() {
            insert_family(fam, "system");
        }

        let mut out: Vec<AvailableFontDto> = by_key.into_values().collect();
        out.sort_by(|a, b| a.family.to_lowercase().cmp(&b.family.to_lowercase()));
        out
    }
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct AvailableFontDto {
    pub family: String,
    pub source: String,
}

struct OfflineProjectLoader {
    main_id: FileId,
    main_bytes: Bytes,
    project: FsRoot,
}

impl FileLoader for OfflineProjectLoader {
    fn load(&self, id: FileId) -> FileResult<Bytes> {
        if id == self.main_id {
            return Ok(self.main_bytes.clone());
        }
        match id.root() {
            VirtualRoot::Project => self.project.load(id.vpath()),
            VirtualRoot::Package(spec) => Err(FileError::Other(Some(eco_format!(
                "Externe Typst-Pakete sind im Offline-Modus deaktiviert ({spec})."
            )))),
        }
    }
}

struct SingleExportWorld<'a> {
    library: LazyHash<Library>,
    main: FileId,
    files: FileStore<OfflineProjectLoader>,
    fonts: &'a FontStore,
    time: Time,
}

impl World for SingleExportWorld<'_> {
    fn library(&self) -> &LazyHash<Library> {
        &self.library
    }

    fn book(&self) -> &LazyHash<FontBook> {
        self.fonts.book()
    }

    fn main(&self) -> FileId {
        self.main
    }

    fn source(&self, id: FileId) -> FileResult<Source> {
        self.files.source(id)
    }

    fn file(&self, id: FileId) -> FileResult<Bytes> {
        self.files.file(id)
    }

    fn font(&self, index: usize) -> Option<Font> {
        self.fonts.font(index)
    }

    fn today(&self, offset: Option<typst::foundations::Duration>) -> Option<Datetime> {
        self.time.today(offset)
    }
}

fn format_diagnostic(diag: &SourceDiagnostic) -> String {
    let mut out = diag.message.to_string();
    for hint in &diag.hints {
        out.push_str("\nHinweis: ");
        out.push_str(hint.v.as_str());
    }
    out
}

pub(crate) fn format_diagnostics(diags: &[SourceDiagnostic]) -> String {
    diags
        .iter()
        .map(format_diagnostic)
        .collect::<Vec<_>>()
        .join("\n\n")
}

impl EmbeddedTypstCompiler {
    pub(crate) fn compile_document(
        &self,
        req: &CompileRequest,
    ) -> Result<(PagedDocument, Vec<String>), CoreError> {
        let proj_fonts = req.root_dir.join("fonts");
        let extra = proj_fonts.is_dir().then_some(proj_fonts.as_path());
        self.compile_document_with_fonts(req, extra)
    }

    pub(crate) fn compile_document_with_fonts(
        &self,
        req: &CompileRequest,
        extra_fonts_dir: Option<&Path>,
    ) -> Result<(PagedDocument, Vec<String>), CoreError> {
        let template_raw =
            fs::read_to_string(&req.template_path).map_err(|source| CoreError::Io {
                path: req.template_path.clone(),
                source,
            })?;
        let template_clean = template_raw
            .strip_prefix('\u{feff}')
            .unwrap_or(&template_raw);

        let root_dir: PathBuf =
            fs::canonicalize(&req.root_dir).unwrap_or_else(|_| req.root_dir.clone());
        let chapters_json = serde_json::to_string(&req.chapters)?;

        let mut inputs = Dict::new();
        inputs.insert("config".into(), Value::Str(req.config_json.clone().into()));
        inputs.insert("chapters".into(), Value::Str(chapters_json.into()));
        if req.chapters.len() == 1 {
            inputs.insert(
                "manuscript".into(),
                Value::Str(req.chapters[0].clone().into()),
            );
        }
        if let Some(ref plan) = req.book_plan_json {
            inputs.insert("book_plan".into(), Value::Str(plan.clone().into()));
        }

        let library = Library::builder().with_inputs(inputs).build();
        let vpath = VirtualPath::new(VIRTUAL_MAIN_NAME)
            .map_err(|e| CoreError::TypstCompile(format!("Ungültiger virtueller Pfad: {e:?}")))?;
        let main_id = FileId::new(RootedPath::new(VirtualRoot::Project, vpath));
        let loader = OfflineProjectLoader {
            main_id,
            main_bytes: Bytes::from_string(template_clean.to_string()),
            project: FsRoot::new(root_dir),
        };

        let project_store = self.build_store_with_project_fonts(extra_fonts_dir);
        let fonts_ref: &FontStore = project_store.as_ref().unwrap_or_else(|| self.font_store());

        let world = SingleExportWorld {
            library: LazyHash::new(library),
            main: main_id,
            files: FileStore::new(loader),
            fonts: fonts_ref,
            time: Time::system(),
        };

        let warned = typst::compile::<PagedDocument>(&world);
        let mut warnings: Vec<String> = warned.warnings.iter().map(format_diagnostic).collect();
        warnings.retain(|w| !w.trim().is_empty());

        let document = warned
            .output
            .map_err(|errors| CoreError::TypstCompile(format_diagnostics(&errors)))?;

        Ok((document, warnings))
    }
}

impl TypstCompiler for EmbeddedTypstCompiler {
    fn compile(&self, req: &CompileRequest) -> Result<CompileResult, CoreError> {
        if let Some(parent) = req.output_pdf.parent() {
            if !parent.as_os_str().is_empty() && !parent.exists() {
                fs::create_dir_all(parent).map_err(|source| CoreError::Io {
                    path: parent.to_path_buf(),
                    source,
                })?;
            }
        }

        let (document, warnings) = self.compile_document(req)?;

        let pdf_bytes = typst_pdf::pdf(&document, &PdfOptions::default()).map_err(|errors| {
            CoreError::TypstCompile(format_diagnostics(&errors))
        })?;

        fs::write(&req.output_pdf, pdf_bytes).map_err(|source| CoreError::Io {
            path: req.output_pdf.clone(),
            source,
        })?;

        Ok(CompileResult {
            output_pdf: req.output_pdf.clone(),
            warnings,
        })
    }
}
