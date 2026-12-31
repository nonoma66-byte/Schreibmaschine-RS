//! Einheitliche Offline-SVG-Vorschaupipeline für `F5`-Lesevorschau & Buch-Leuchttisch (Spec 016).
//!
//! Kompiliert gestagete Kapitel oder gesamte Buch-Baupläne mit dem eingebetteten Typst-Compiler
//! im Arbeitsspeicher zu gestochen scharfen SVGs inkl. Seiten-Metadaten (`is_vakat`,
//! `has_fullscreen`, `chapter_start`, `chapter_file`, Seitenverhältnis) und kleinem LRU-Cache.

use std::collections::{HashMap, VecDeque};
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;
use sha2::{Digest, Sha256};
use sm_core::{CompileRequest, CoreError};
use typst::foundations::{Label, Selector, Value};
use typst::introspection::{Introspector, MetadataElem};
use typst::utils::PicoStr;
use typst_layout::PagedDocument;
use typst_svg::SvgOptions;

use crate::EmbeddedTypstCompiler;

pub const PREVIEW_CACHE_CAPACITY: usize = 8;
static PREVIEW_TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone)]
pub struct StagedPreviewRequest {
    pub template_path: PathBuf,
    pub source_root: Option<PathBuf>,
    pub chapters: Vec<(String, String)>,
    pub generated_assets: HashMap<String, Vec<u8>>,
    pub config_json: String,
    pub book_plan_json: Option<String>,
    pub cursor_ratio: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PreviewPageMeta {
    pub page_number: usize,
    pub logical_page: u64,
    pub width_pt: f64,
    pub height_pt: f64,
    pub aspect_ratio: f64,
    pub is_vakat: bool,
    pub has_fullscreen: bool,
    pub chapter_start: Option<String>,
    pub chapter_file: Option<String>,
    pub chapter_title: Option<String>,
    pub svg: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PreviewDocumentResult {
    pub cache_key: String,
    pub from_cache: bool,
    pub total_pages: usize,
    pub aspect_ratio: f64,
    pub initial_page: usize,
    pub pages: Vec<PreviewPageMeta>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone)]
struct CachedPreviewEntry {
    pages: Vec<PreviewPageMeta>,
    warnings: Vec<String>,
    aspect_ratio: f64,
}

#[derive(Debug, Default)]
pub(crate) struct PreviewLruCache {
    map: HashMap<String, CachedPreviewEntry>,
    order: VecDeque<String>,
}

impl PreviewLruCache {
    fn get(&mut self, key: &str) -> Option<CachedPreviewEntry> {
        let entry = self.map.get(key)?.clone();
        if let Some(pos) = self.order.iter().position(|k| k == key) {
            self.order.remove(pos);
        }
        self.order.push_back(key.to_string());
        Some(entry)
    }

    fn insert(&mut self, key: String, entry: CachedPreviewEntry) {
        if let Some(pos) = self.order.iter().position(|k| k == &key) {
            self.order.remove(pos);
        } else if self.map.len() >= PREVIEW_CACHE_CAPACITY {
            if let Some(oldest) = self.order.pop_front() {
                self.map.remove(&oldest);
            }
        }
        self.order.push_back(key.clone());
        self.map.insert(key, entry);
    }

    pub(crate) fn len(&self) -> usize {
        self.map.len()
    }
}

struct TempDirGuard(PathBuf);

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn validate_staged_rel_path(rel: &str) -> Result<PathBuf, CoreError> {
    let trimmed = rel.trim_start_matches('/');
    if trimmed.is_empty() {
        return Err(CoreError::InvalidPath("Leerer Staging-Pfad.".to_string()));
    }
    let path = Path::new(trimmed);
    if path.is_absolute() {
        return Err(CoreError::InvalidPath(format!(
            "Absoluter Staging-Pfad nicht erlaubt: '{rel}'"
        )));
    }
    for component in path.components() {
        match component {
            Component::CurDir | Component::Normal(_) => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(CoreError::InvalidPath(format!(
                    "Unsicherer Staging-Pfad nicht erlaubt: '{rel}'"
                )));
            }
        }
    }
    Ok(path.to_path_buf())
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<(), CoreError> {
    if !src.is_dir() {
        return Ok(());
    }
    fs::create_dir_all(dst).map_err(|source| CoreError::Io {
        path: dst.to_path_buf(),
        source,
    })?;
    let entries = fs::read_dir(src).map_err(|source| CoreError::Io {
        path: src.to_path_buf(),
        source,
    })?;
    for entry in entries {
        let entry = entry.map_err(|source| CoreError::Io {
            path: src.to_path_buf(),
            source,
        })?;
        let file_type = entry.file_type().map_err(|source| CoreError::Io {
            path: entry.path(),
            source,
        })?;
        if file_type.is_symlink() {
            continue;
        }
        let dst_path = dst.join(entry.file_name());
        if file_type.is_dir() {
            copy_dir_recursive(&entry.path(), &dst_path)?;
        } else if file_type.is_file() {
            fs::copy(entry.path(), &dst_path).map_err(|source| CoreError::Io {
                path: dst_path,
                source,
            })?;
        }
    }
    Ok(())
}

fn collect_media_fingerprint(root: &Path, sub: &str, out: &mut Vec<(String, u64, u128)>) {
    let dir = root.join(sub);
    if !dir.is_dir() {
        return;
    }
    fn walk(base: &Path, cur: &Path, out: &mut Vec<(String, u64, u128)>) {
        let Ok(rd) = fs::read_dir(cur) else {
            return;
        };
        for entry in rd.flatten() {
            let Ok(ft) = entry.file_type() else {
                continue;
            };
            if ft.is_symlink() {
                continue;
            }
            let p = entry.path();
            if ft.is_dir() {
                walk(base, &p, out);
            } else if ft.is_file() {
                let rel = p
                    .strip_prefix(base)
                    .map(|r| r.to_string_lossy().replace('\\', "/"))
                    .unwrap_or_default();
                let meta = fs::metadata(&p).ok();
                let size = meta.as_ref().map(|m| m.len()).unwrap_or(0);
                let mtime = meta
                    .and_then(|m| m.modified().ok())
                    .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                    .map(|d| d.as_nanos())
                    .unwrap_or(0);
                out.push((rel, size, mtime));
            }
        }
    }
    walk(root, &dir, out);
}

fn compute_cache_key(req: &StagedPreviewRequest) -> String {
    let mut hasher = Sha256::new();

    hasher.update(b"tpl:");
    if let Ok(bytes) = fs::read(&req.template_path) {
        hasher.update(&bytes);
    } else {
        hasher.update(req.template_path.to_string_lossy().as_bytes());
    }

    hasher.update(b"\ncfg:");
    hasher.update(req.config_json.as_bytes());

    hasher.update(b"\nplan:");
    if let Some(ref plan) = req.book_plan_json {
        hasher.update(plan.as_bytes());
    }

    hasher.update(b"\nchapters:");
    let mut chapters_sorted: Vec<&(String, String)> = req.chapters.iter().collect();
    chapters_sorted.sort_by(|a, b| a.0.cmp(&b.0));
    for (rel, body) in chapters_sorted {
        hasher.update(rel.as_bytes());
        hasher.update(b"=");
        hasher.update((body.len() as u64).to_le_bytes());
        hasher.update(body.as_bytes());
        hasher.update(b"\0");
    }

    hasher.update(b"\nassets:");
    let mut asset_keys: Vec<&String> = req.generated_assets.keys().collect();
    asset_keys.sort();
    for k in asset_keys {
        if let Some(bytes) = req.generated_assets.get(k) {
            hasher.update(k.as_bytes());
            hasher.update(b"=");
            hasher.update((bytes.len() as u64).to_le_bytes());
            hasher.update(bytes);
            hasher.update(b"\0");
        }
    }

    hasher.update(b"\nmedia:");
    if let Some(ref root) = req.source_root {
        let mut entries = Vec::new();
        collect_media_fingerprint(root, "bilder", &mut entries);
        collect_media_fingerprint(root, "daten", &mut entries);
        entries.sort_by(|a, b| a.0.cmp(&b.0));
        for (rel, size, mtime) in entries {
            hasher.update(rel.as_bytes());
            hasher.update(size.to_le_bytes());
            hasher.update(mtime.to_le_bytes());
        }
    }

    let digest = hasher.finalize();
    let mut hex = String::with_capacity(digest.len() * 2);
    for byte in digest {
        use std::fmt::Write;
        let _ = write!(&mut hex, "{byte:02x}");
    }
    hex
}

fn compute_initial_page(total_pages: usize, cursor_ratio: Option<f64>) -> usize {
    if total_pages == 0 {
        return 1;
    }
    let Some(ratio) = cursor_ratio else {
        return 1;
    };
    if !ratio.is_finite() {
        return 1;
    }
    let clamped = ratio.clamp(0.0, 1.0);
    let idx = (clamped * (total_pages.saturating_sub(1) as f64)).round() as usize;
    (idx + 1).clamp(1, total_pages)
}

fn label_selector(name: &str) -> Option<Selector> {
    let label = Label::new(PicoStr::intern(name))?;
    Some(Selector::Label(label))
}

fn extract_chapter_meta(value: &Value) -> (Option<String>, Option<String>) {
    if let Value::Dict(dict) = value {
        let file = dict
            .get("file")
            .ok()
            .and_then(|v| match v {
                Value::Str(s) => {
                    let t = s.as_str().trim();
                    if t.is_empty() {
                        None
                    } else {
                        Some(t.to_string())
                    }
                }
                _ => None,
            });
        let title = dict
            .get("title")
            .ok()
            .and_then(|v| match v {
                Value::Str(s) => {
                    let t = s.as_str().trim();
                    if t.is_empty() {
                        None
                    } else {
                        Some(t.to_string())
                    }
                }
                _ => None,
            });
        (file, title)
    } else {
        (None, None)
    }
}

fn build_preview_pages(document: &PagedDocument) -> Vec<PreviewPageMeta> {
    let pages = document.pages();
    let total = pages.len();
    let introspector = document.introspector();

    let mut vakat_flags = vec![false; total];
    if let Some(sel) = label_selector("sm-vakat-page") {
        for elem in introspector.query(&sel) {
            if let Some(pg) = elem.location().and_then(|loc| introspector.page(loc)) {
                let idx = pg.get().saturating_sub(1);
                if idx < total {
                    vakat_flags[idx] = true;
                }
            }
        }
    }

    let mut fullscreen_flags = vec![false; total];
    if let Some(sel) = label_selector("sm-fullscreen-page") {
        for elem in introspector.query(&sel) {
            if let Some(pg) = elem.location().and_then(|loc| introspector.page(loc)) {
                let idx = pg.get().saturating_sub(1);
                if idx < total {
                    fullscreen_flags[idx] = true;
                }
            }
        }
    }

    let mut chapter_starts: Vec<Option<(Option<String>, Option<String>)>> = vec![None; total];
    if let Some(sel) = label_selector("sm-chapter-page") {
        for elem in introspector.query(&sel) {
            if let Some(pg) = elem.location().and_then(|loc| introspector.page(loc)) {
                let idx = pg.get().saturating_sub(1);
                if idx < total && chapter_starts[idx].is_none() {
                    let info = elem
                        .to_packed::<MetadataElem>()
                        .map(|m| extract_chapter_meta(&m.value))
                        .unwrap_or((None, None));
                    chapter_starts[idx] = Some(info);
                }
            }
        }
    }

    let mut out = Vec::with_capacity(total);
    let mut current_file: Option<String> = None;
    let mut current_title: Option<String> = None;
    let svg_opts = SvgOptions::default();

    for (idx, page) in pages.iter().enumerate() {
        let page_number = idx + 1;
        let size = page.frame.size();
        let width_pt = size.x.to_pt();
        let height_pt = size.y.to_pt();
        let aspect_ratio = if height_pt > 0.0 {
            width_pt / height_pt
        } else {
            0.707
        };

        let is_vakat = vakat_flags[idx];
        let has_fullscreen = fullscreen_flags[idx];

        let mut chapter_start = None;
        if let Some((file_opt, title_opt)) = chapter_starts[idx].take() {
            chapter_start = Some(if page_number % 2 == 0 {
                "left".to_string()
            } else {
                "right".to_string()
            });
            if file_opt.is_some() {
                current_file = file_opt;
            }
            if title_opt.is_some() {
                current_title = title_opt;
            }
        }

        let svg = typst_svg::svg(page, &svg_opts);

        out.push(PreviewPageMeta {
            page_number,
            logical_page: page.number,
            width_pt,
            height_pt,
            aspect_ratio,
            is_vakat,
            has_fullscreen,
            chapter_start,
            chapter_file: if is_vakat && current_file.is_none() {
                None
            } else {
                current_file.clone()
            },
            chapter_title: if is_vakat && current_title.is_none() {
                None
            } else {
                current_title.clone()
            },
            svg,
        });
    }

    out
}

fn make_temp_dir(prefix: &str) -> Result<PathBuf, CoreError> {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let seq = PREVIEW_TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    let temp_dir = std::env::temp_dir().join(format!("{prefix}_{pid}_{stamp}_{seq}"));
    fs::create_dir_all(&temp_dir).map_err(|source| CoreError::Io {
        path: temp_dir.clone(),
        source,
    })?;
    Ok(temp_dir)
}

pub(crate) fn render_staged_preview(
    compiler: &EmbeddedTypstCompiler,
    req: &StagedPreviewRequest,
) -> Result<PreviewDocumentResult, CoreError> {
    if req.chapters.is_empty() {
        return Err(CoreError::InvalidPath(
            "Mindestens ein Kapitel ist für die Vorschau erforderlich.".to_string(),
        ));
    }

    let cache_key = compute_cache_key(req);
    if let Ok(mut cache) = compiler.preview_cache.lock() {
        if let Some(hit) = cache.get(&cache_key) {
            let total_pages = hit.pages.len();
            return Ok(PreviewDocumentResult {
                cache_key,
                from_cache: true,
                total_pages,
                aspect_ratio: hit.aspect_ratio,
                initial_page: compute_initial_page(total_pages, req.cursor_ratio),
                pages: hit.pages,
                warnings: hit.warnings,
            });
        }
    }

    let temp_dir = make_temp_dir("schreibmaschine_rs_preview")?;
    let _guard = TempDirGuard(temp_dir.clone());

    if let Some(ref src_root) = req.source_root {
        for sub in ["bilder", "daten"] {
            let src_sub = src_root.join(sub);
            if src_sub.is_dir() {
                copy_dir_recursive(&src_sub, &temp_dir.join(sub))?;
            }
        }
    }

    let mut typst_chapters = Vec::with_capacity(req.chapters.len());
    for (rel, content) in &req.chapters {
        let rel_path = validate_staged_rel_path(rel)?;
        let target = temp_dir.join(&rel_path);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|source| CoreError::Io {
                path: parent.to_path_buf(),
                source,
            })?;
        }
        fs::write(&target, content.as_bytes()).map_err(|source| CoreError::Io {
            path: target,
            source,
        })?;
        let parts: Vec<String> = rel_path
            .components()
            .filter_map(|c| match c {
                Component::Normal(os) => Some(os.to_string_lossy().into_owned()),
                _ => None,
            })
            .collect();
        typst_chapters.push(format!("/{}", parts.join("/")));
    }

    for (rel, bytes) in &req.generated_assets {
        let rel_path = validate_staged_rel_path(rel)?;
        let target = temp_dir.join(&rel_path);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|source| CoreError::Io {
                path: parent.to_path_buf(),
                source,
            })?;
        }
        fs::write(&target, bytes).map_err(|source| CoreError::Io {
            path: target,
            source,
        })?;
    }

    let extra_fonts = req.source_root.as_ref().map(|r| r.join("fonts"));
    let (document, warnings) = compiler.compile_document_with_fonts(
        &CompileRequest {
            template_path: req.template_path.clone(),
            root_dir: temp_dir,
            chapters: typst_chapters,
            config_json: req.config_json.clone(),
            output_pdf: PathBuf::new(),
            book_plan_json: req.book_plan_json.clone(),
        },
        extra_fonts.as_deref(),
    )?;

    let pages = build_preview_pages(&document);
    let total_pages = pages.len();
    let aspect_ratio = pages.first().map(|p| p.aspect_ratio).unwrap_or(0.707);

    if let Ok(mut cache) = compiler.preview_cache.lock() {
        cache.insert(
            cache_key.clone(),
            CachedPreviewEntry {
                pages: pages.clone(),
                warnings: warnings.clone(),
                aspect_ratio,
            },
        );
    }

    Ok(PreviewDocumentResult {
        cache_key,
        from_cache: false,
        total_pages,
        aspect_ratio,
        initial_page: compute_initial_page(total_pages, req.cursor_ratio),
        pages,
        warnings,
    })
}
