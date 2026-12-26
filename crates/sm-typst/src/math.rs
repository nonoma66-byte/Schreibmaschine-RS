//! Offline-Formel-Rendering (`$...$` / `$ ... $`) nach SVG über das eingebettete Typst 0.15.1.
//! Enthält einen kleinen, thread-sicheren In-Memory-LRU-Cache (256 Einträge).

use std::collections::{HashMap, VecDeque};

use sm_core::CoreError;
use typst::diag::{FileError, FileResult};
use typst::foundations::{Bytes, Datetime};
use typst::syntax::{FileId, RootedPath, Source, VirtualPath, VirtualRoot};
use typst::text::{Font, FontBook};
use typst::utils::LazyHash;
use typst::{Library, LibraryExt, World};
use typst_kit::fonts::FontStore;
use typst_layout::PagedDocument;
use typst_svg::SvgOptions;

use crate::format_diagnostics;

pub const MATH_CACHE_CAPACITY: usize = 256;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MathCacheKey {
    pub formula: String,
    pub display: bool,
    pub color: String,
}

#[derive(Debug, Default)]
pub struct MathLruCache {
    map: HashMap<MathCacheKey, String>,
    order: VecDeque<MathCacheKey>,
}

impl MathLruCache {
    pub fn get(&mut self, key: &MathCacheKey) -> Option<String> {
        let svg = self.map.get(key)?.clone();
        if let Some(pos) = self.order.iter().position(|k| k == key) {
            self.order.remove(pos);
        }
        self.order.push_back(key.clone());
        Some(svg)
    }

    pub fn insert(&mut self, key: MathCacheKey, svg: String) {
        if let Some(pos) = self.order.iter().position(|k| k == &key) {
            self.order.remove(pos);
        } else if self.map.len() >= MATH_CACHE_CAPACITY {
            if let Some(oldest) = self.order.pop_front() {
                self.map.remove(&oldest);
            }
        }
        self.order.push_back(key.clone());
        self.map.insert(key, svg);
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }

    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }
}

struct MathWorld<'a> {
    library: LazyHash<Library>,
    main_id: FileId,
    source: Source,
    fonts: &'a FontStore,
}

impl World for MathWorld<'_> {
    fn library(&self) -> &LazyHash<Library> {
        &self.library
    }

    fn book(&self) -> &LazyHash<FontBook> {
        self.fonts.book()
    }

    fn main(&self) -> FileId {
        self.main_id
    }

    fn source(&self, id: FileId) -> FileResult<Source> {
        if id == self.main_id {
            Ok(self.source.clone())
        } else {
            Err(FileError::NotFound(std::path::PathBuf::from(
                id.vpath().get_without_slash(),
            )))
        }
    }

    fn file(&self, id: FileId) -> FileResult<Bytes> {
        Err(FileError::NotFound(std::path::PathBuf::from(
            id.vpath().get_without_slash(),
        )))
    }

    fn font(&self, index: usize) -> Option<Font> {
        self.fonts.font(index)
    }

    fn today(&self, _offset: Option<typst::foundations::Duration>) -> Option<Datetime> {
        None
    }
}

/// Validiert eine CSS-Hexfarbe (`#RGB`, `#RRGGBB`, `#RRGGBBAA`) und fällt sonst auf `#1c1917` zurück.
pub fn sanitize_hex_color(raw: Option<&str>) -> String {
    let default_color = "#1c1917";
    let Some(value) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return default_color.to_string();
    };
    if let Some(hex) = value.strip_prefix('#') {
        if matches!(hex.len(), 3 | 6 | 8) && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return format!("#{}", hex.to_ascii_lowercase());
        }
    }
    default_color.to_string()
}

/// Bereinigt eine Formel und entfernt ggf. versehentlich mitgelieferte äußere `$`-Zeichen.
pub fn normalize_formula(raw: &str) -> String {
    let mut trimmed = raw.trim();
    if let Some(inner) = trimmed.strip_prefix('$').and_then(|s| s.strip_suffix('$')) {
        trimmed = inner.trim();
    }
    trimmed.to_string()
}

/// Rendert eine einzelne Typst-Math-Formel ohne Dateisystem-Zugriff zu einem SVG-String.
pub fn compile_math_svg_uncached(
    fonts: &FontStore,
    formula: &str,
    display: bool,
    color: &str,
) -> Result<String, CoreError> {
    if formula.is_empty() {
        return Err(CoreError::TypstCompile("Die Formel ist leer.".to_string()));
    }

    let body = if display {
        format!("$ {formula} $")
    } else {
        format!("${formula}$")
    };
    let margin = if display { "4pt" } else { "1.5pt" };
    let font_size = if display { "13.5pt" } else { "12.5pt" };

    let src_text = format!(
        "#set page(width: auto, height: auto, margin: {margin}, fill: none)\n\
         #set text(size: {font_size}, fill: rgb(\"{color}\"), font: (\"New Computer Modern\", \"Libertinus Serif\"))\n\
         {body}\n"
    );

    let vpath = VirtualPath::new("/__sm_math__.typ")
        .map_err(|e| CoreError::TypstCompile(format!("Ungültiger virtueller Pfad: {e:?}")))?;
    let main_id = FileId::new(RootedPath::new(VirtualRoot::Project, vpath));
    let world = MathWorld {
        library: LazyHash::new(Library::default()),
        main_id,
        source: Source::new(main_id, src_text),
        fonts,
    };

    let warned = typst::compile::<PagedDocument>(&world);
    let document = warned
        .output
        .map_err(|errors| CoreError::TypstCompile(format_diagnostics(&errors)))?;

    let page = document.pages().first().ok_or_else(|| {
        CoreError::TypstCompile("Typst hat keine Seite für die Formel erzeugt.".to_string())
    })?;

    Ok(typst_svg::svg(page, &SvgOptions::default()))
}
