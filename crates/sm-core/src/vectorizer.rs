//! Eingebaute Offline-Vektor-Werkstatt auf Basis von `vtracer` (Spec 023 §3).
//!
//! Konvertiert Rastergrafiken (`.png`, `.jpg`, `.jpeg`, `.webp`) ohne externe
//! Binaries in kompakte, skalierbare SVGs:
//! - **Schwarz/Weiß (`Bw`):** Schwellwert + `fill="currentColor"` (Dark-Mode- & EPUB-fest).
//! - **Zweifarbig (`Duotone`):** Zwei saubere Ebenen (Primärfarbe / `currentColor` + Akzentfarbe,
//!   z. B. Schwarz + Rubrikrot für historische Drucke & Faksimile-Absätze).
//! - **Farbig (`Color`):** Reduzierte Palette (2–16 Farben) für Wappen, Illustrationen, Skizzen.

use std::collections::HashSet;
use std::fs;
use std::path::{Component, Path, PathBuf};

use image::imageops::FilterType;
use image::{GenericImageView, ImageReader, Rgba, RgbaImage};
use regex::Regex;
use serde::{Deserialize, Serialize};
use vtracer::{Clustering, ColorImage, Config, FitMode, Hierarchical, Preset};

use crate::error::CoreError;
use crate::setzkasten::{SETZKASTEN_CATEGORY, VECTORS_SUBDIR};

pub const MAX_RASTER_BYTES: u64 = 24 * 1024 * 1024;
pub const MAX_VECTORIZE_DIM: u32 = 2400;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VectorizeMode {
    #[default]
    Bw,
    Duotone,
    Color,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct VectorizeOptions {
    pub mode: VectorizeMode,
    /// Helligkeits-Schwellwert (0..=255): dunkler als dieser Wert gilt als Vordergrund.
    pub threshold: u8,
    /// Adaptive Bradley–Roth-Schwellwertbildung bei ungleichmäßig beleuchteten Scans.
    pub adaptive: bool,
    /// Kleinstpartikel-Filter (Seitenlänge in px, 0..=64).
    pub filter_speckle: usize,
    /// Kurven-Vereinfachung in px (`0.0` = aus).
    pub simplify: f64,
    /// Maximale Farbanzahl im Modus `Color` (2..=16).
    pub max_colors: usize,
    /// Primärfarbe als Hex (z. B. `#1f1f1f`).
    pub primary_color: String,
    /// Akzentfarbe im Modus `Duotone` (z. B. `#8b2626` Rubrikrot).
    pub accent_color: String,
    /// Verwendet `currentColor` für Schwarz (bzw. Primärschicht in `Duotone`).
    pub use_current_color: bool,
    /// Entfernt weiße/sehr helle Hintergrundpfade im Modus `Color`.
    pub remove_background: bool,
}

impl Default for VectorizeOptions {
    fn default() -> Self {
        Self {
            mode: VectorizeMode::Bw,
            threshold: 185,
            adaptive: false,
            filter_speckle: 4,
            simplify: 1.2,
            max_colors: 6,
            primary_color: "#1f1f1f".to_string(),
            accent_color: "#8b2626".to_string(),
            use_current_color: true,
            remove_background: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VectorizeResult {
    pub svg: String,
    pub original_bytes: u64,
    pub svg_bytes: u64,
    pub width: u32,
    pub height: u32,
    pub source_width: u32,
    pub source_height: u32,
    pub was_downscaled: bool,
    pub looks_like_photo: bool,
    pub mode: VectorizeMode,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VectorizeSaveResult {
    pub saved_path: String,
    pub relative_path: String,
    pub svg_bytes: u64,
    pub original_bytes: u64,
    pub width: u32,
    pub height: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vignette_name: Option<String>,
}

fn parse_hex_rgb(raw: &str) -> Option<(u8, u8, u8)> {
    let s = raw.trim().strip_prefix('#').unwrap_or(raw.trim());
    if s.len() == 3 && s.chars().all(|c| c.is_ascii_hexdigit()) {
        let mut chars = s.chars();
        let r = u8::from_str_radix(&format!("{0}{0}", chars.next()?), 16).ok()?;
        let g = u8::from_str_radix(&format!("{0}{0}", chars.next()?), 16).ok()?;
        let b = u8::from_str_radix(&format!("{0}{0}", chars.next()?), 16).ok()?;
        return Some((r, g, b));
    }
    if s.len() == 6 && s.chars().all(|c| c.is_ascii_hexdigit()) {
        let r = u8::from_str_radix(&s[0..2], 16).ok()?;
        let g = u8::from_str_radix(&s[2..4], 16).ok()?;
        let b = u8::from_str_radix(&s[4..6], 16).ok()?;
        return Some((r, g, b));
    }
    None
}

fn normalize_hex(raw: &str, fallback: &str) -> String {
    match parse_hex_rgb(raw) {
        Some((r, g, b)) => format!("#{:02x}{:02x}{:02x}", r, g, b),
        None => fallback.to_string(),
    }
}

/// Flattens alpha onto white paper so transparent PNGs (e.g. signatures) vectorize cleanly.
fn flatten_to_white(img: &RgbaImage) -> RgbaImage {
    let (w, h) = img.dimensions();
    let mut out = RgbaImage::new(w, h);
    for (x, y, px) in img.enumerate_pixels() {
        let a = px[3] as f32 / 255.0;
        let r = (px[0] as f32 * a + 255.0 * (1.0 - a)).round().clamp(0.0, 255.0) as u8;
        let g = (px[1] as f32 * a + 255.0 * (1.0 - a)).round().clamp(0.0, 255.0) as u8;
        let b = (px[2] as f32 * a + 255.0 * (1.0 - a)).round().clamp(0.0, 255.0) as u8;
        out.put_pixel(x, y, Rgba([r, g, b, 255]));
    }
    out
}

fn luminance(r: u8, g: u8, b: u8) -> f32 {
    0.299 * r as f32 + 0.587 * g as f32 + 0.114 * b as f32
}

/// Grobe Heuristik für fotorealistische Bilder (Hinweis auf WebP/JPG laut Spec 023).
fn detect_looks_like_photo(img: &RgbaImage) -> bool {
    let (w, h) = img.dimensions();
    if w < 16 || h < 16 {
        return false;
    }
    let step_x = (w / 64).max(1);
    let step_y = (h / 64).max(1);
    let mut buckets: HashSet<(u8, u8, u8)> = HashSet::new();
    let mut total = 0usize;
    let mut near_white = 0usize;
    let mut mid_chroma = 0usize;

    let mut y = 0;
    while y < h {
        let mut x = 0;
        while x < w {
            let p = img.get_pixel(x, y);
            let (r, g, b) = (p[0], p[1], p[2]);
            buckets.insert((r >> 4, g >> 4, b >> 4));
            let max_c = r.max(g).max(b);
            let min_c = r.min(g).min(b);
            let chroma = max_c - min_c;
            if max_c > 235 && min_c > 225 {
                near_white += 1;
            }
            if chroma >= 18 && chroma <= 120 {
                mid_chroma += 1;
            }
            total += 1;
            x += step_x;
        }
        y += step_y;
    }

    if total == 0 {
        return false;
    }
    let white_ratio = near_white as f32 / total as f32;
    let mid_chroma_ratio = mid_chroma as f32 / total as f32;
    buckets.len() >= 180 && white_ratio < 0.35 && mid_chroma_ratio > 0.25
}

fn color_image_from_rgba(rgba: &RgbaImage) -> ColorImage {
    let (w, h) = rgba.dimensions();
    ColorImage {
        pixels: rgba.as_raw().clone(),
        width: w as usize,
        height: h as usize,
    }
}

fn extract_svg_inner(svg: &str) -> String {
    let start = match svg.find("<svg") {
        Some(idx) => idx,
        None => return String::new(),
    };
    let open_end = match svg[start..].find('>') {
        Some(rel) => start + rel + 1,
        None => return String::new(),
    };
    let close = match svg.rfind("</svg>") {
        Some(idx) if idx >= open_end => idx,
        _ => return String::new(),
    };
    svg[open_end..close].trim().to_string()
}

fn wrap_svg(width: u32, height: u32, body: &str) -> String {
    let trimmed = body.trim();
    if trimmed.is_empty() {
        return format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {h}\" width=\"{w}\" height=\"{h}\"></svg>\n",
            w = width,
            h = height
        );
    }
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {h}\" width=\"{w}\" height=\"{h}\">\n{body}\n</svg>\n",
        w = width,
        h = height,
        body = trimmed
    )
}

fn is_near_white_hex(hex: &str) -> bool {
    if let Some((r, g, b)) = parse_hex_rgb(hex) {
        r >= 242 && g >= 242 && b >= 242
    } else {
        false
    }
}

/// Entfernt Hintergrund-`<g fill="...">...</g>`-Gruppen und einzelne `<path ... fill="..."/>`
/// mit weißem / fast weißem Füllfarbton (wie von `vtracer::svg::SvgWriter` ausgegeben).
fn strip_near_white_shapes(inner: &str) -> String {
    let mut out = String::with_capacity(inner.len());
    let mut skip_group = false;

    for line in inner.lines() {
        let trimmed = line.trim();
        if skip_group {
            if trimmed == "</g>" {
                skip_group = false;
            }
            continue;
        }
        if trimmed.starts_with("<g ") {
            if let Some(fill) = extract_fill_attr(trimmed) {
                if is_near_white_hex(fill) {
                    skip_group = true;
                    continue;
                }
            }
            out.push_str(trimmed);
            out.push('\n');
            continue;
        }
        if trimmed.starts_with("<path ") {
            if let Some(fill) = extract_fill_attr(trimmed) {
                if is_near_white_hex(fill) {
                    continue;
                }
            }
        }
        if !trimmed.is_empty() {
            out.push_str(trimmed);
            out.push('\n');
        }
    }
    out.trim().to_string()
}

fn extract_fill_attr(tag: &str) -> Option<&str> {
    let marker = "fill=\"";
    let start = tag.find(marker)? + marker.len();
    let end = tag[start..].find('"')? + start;
    Some(&tag[start..end])
}

fn strip_fill_attrs(inner: &str) -> String {
    let re = Regex::new(r#"\s*fill="[^"]*""#).expect("valid strip fill regex");
    re.replace_all(inner, "").into_owned()
}

fn build_bw_config(opts: &VectorizeOptions) -> Config {
    let mut cfg = Config::from_preset(Preset::Bw);
    cfg.clustering = Clustering::Binary;
    cfg.mode = FitMode::Spline;
    cfg.filter_speckle = opts.filter_speckle.clamp(0, 64);
    cfg.simplify = if opts.simplify > 0.01 {
        Some(opts.simplify.clamp(0.1, 10.0))
    } else {
        None
    };
    cfg.binary_threshold = opts.threshold;
    cfg.binary_adaptive = opts.adaptive;
    cfg.binary_adaptive_window = 0;
    cfg.binary_adaptive_t = 15.0;
    cfg.path_precision = Some(2);
    cfg.optimize = 2;
    cfg
}

fn vec_err(msg: impl Into<String>) -> CoreError {
    CoreError::Fetch(msg.into())
}

fn trace_bw_inner(img: &RgbaImage, opts: &VectorizeOptions) -> Result<String, CoreError> {
    let cfg = build_bw_config(opts);
    let pipeline = cfg
        .build()
        .map_err(|e| vec_err(format!("VTracer-Konfiguration ungültig: {e}")))?;
    let color_img = color_image_from_rgba(img);
    let svg = pipeline
        .to_svg(&color_img)
        .map_err(|e| vec_err(format!("Vektorisierung fehlgeschlagen: {e}")))?;
    Ok(extract_svg_inner(&svg))
}

fn sq_dist(a: (u8, u8, u8), b: (u8, u8, u8)) -> f32 {
    let dr = a.0 as f32 - b.0 as f32;
    let dg = a.1 as f32 - b.1 as f32;
    let db = a.2 as f32 - b.2 as f32;
    0.299 * dr * dr + 0.587 * dg * dg + 0.114 * db * db
}

/// Vektorisiert ein bereits geladenes Bild-Bytearray (PNG, JPG, WebP) offline in Rust.
pub fn vectorize_image_bytes(
    bytes: &[u8],
    options: &VectorizeOptions,
) -> Result<VectorizeResult, CoreError> {
    let original_bytes = bytes.len() as u64;
    if original_bytes == 0 {
        return Err(vec_err("Bilddatei ist leer."));
    }
    if original_bytes > MAX_RASTER_BYTES {
        return Err(vec_err(format!(
            "Bilddatei ist zu groß ({:.1} MB, Maximum: {:.0} MB).",
            original_bytes as f64 / (1024.0 * 1024.0),
            MAX_RASTER_BYTES as f64 / (1024.0 * 1024.0)
        )));
    }

    let reader = ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| vec_err(format!("Bildformat konnte nicht erkannt werden: {e}")))?;
    let decoded = reader
        .decode()
        .map_err(|e| vec_err(format!("Bild konnte nicht dekodiert werden: {e}")))?;

    let (source_width, source_height) = decoded.dimensions();
    let max_side = source_width.max(source_height);
    let (working, was_downscaled) = if max_side > MAX_VECTORIZE_DIM {
        let scale = MAX_VECTORIZE_DIM as f32 / max_side as f32;
        let nw = ((source_width as f32 * scale).round() as u32).max(1);
        let nh = ((source_height as f32 * scale).round() as u32).max(1);
        (decoded.resize_exact(nw, nh, FilterType::Lanczos3), true)
    } else {
        (decoded, false)
    };

    let rgba = flatten_to_white(&working.to_rgba8());
    let (width, height) = rgba.dimensions();
    let looks_like_photo = detect_looks_like_photo(&rgba);

    let primary_hex = normalize_hex(&options.primary_color, "#1f1f1f");
    let accent_hex = normalize_hex(&options.accent_color, "#8b2626");
    let primary_fill = if options.use_current_color {
        "currentColor".to_string()
    } else {
        primary_hex.clone()
    };

    let body = match options.mode {
        VectorizeMode::Bw => {
            let inner = strip_near_white_shapes(&trace_bw_inner(&rgba, options)?);
            let inner = strip_fill_attrs(&inner);
            if inner.is_empty() {
                String::new()
            } else {
                format!("<g fill=\"{primary_fill}\">\n{inner}\n</g>")
            }
        }
        VectorizeMode::Duotone => {
            let p_rgb = parse_hex_rgb(&primary_hex).unwrap_or((31, 31, 31));
            let a_rgb = parse_hex_rgb(&accent_hex).unwrap_or((139, 38, 38));
            let thresh = options.threshold as f32;
            let white = Rgba([255, 255, 255, 255]);
            let black = Rgba([0, 0, 0, 255]);

            let mut primary_mask = RgbaImage::from_pixel(width, height, white);
            let mut accent_mask = RgbaImage::from_pixel(width, height, white);

            for (x, y, px) in rgba.enumerate_pixels() {
                let (r, g, b) = (px[0], px[1], px[2]);
                let lum = luminance(r, g, b);
                if lum >= thresh {
                    continue;
                }
                let max_c = r.max(g).max(b);
                let min_c = r.min(g).min(b);
                let chroma = max_c - min_c;
                let d_primary = sq_dist((r, g, b), p_rgb);
                let d_accent = sq_dist((r, g, b), a_rgb);
                let is_accent = chroma >= 28 && d_accent < d_primary * 1.15;
                if is_accent {
                    accent_mask.put_pixel(x, y, black);
                } else {
                    primary_mask.put_pixel(x, y, black);
                }
            }

            let mut mask_opts = options.clone();
            mask_opts.adaptive = false;
            mask_opts.threshold = 128;

            let p_inner = strip_fill_attrs(&strip_near_white_shapes(&trace_bw_inner(
                &primary_mask,
                &mask_opts,
            )?));
            let a_inner = strip_fill_attrs(&strip_near_white_shapes(&trace_bw_inner(
                &accent_mask,
                &mask_opts,
            )?));

            let mut layers = Vec::new();
            if !p_inner.is_empty() {
                layers.push(format!("<g fill=\"{primary_fill}\">\n{p_inner}\n</g>"));
            }
            if !a_inner.is_empty() {
                layers.push(format!("<g fill=\"{accent_hex}\">\n{a_inner}\n</g>"));
            }
            layers.join("\n")
        }
        VectorizeMode::Color => {
            let mut cfg = Config::from_preset(Preset::Poster);
            cfg.clustering = Clustering::ColorCluster;
            cfg.hierarchical = Hierarchical::Cutout;
            cfg.mode = FitMode::Spline;
            cfg.filter_speckle = options.filter_speckle.clamp(0, 64);
            cfg.simplify = if options.simplify > 0.01 {
                Some(options.simplify.clamp(0.1, 10.0))
            } else {
                None
            };
            cfg.max_colors = Some(options.max_colors.clamp(2, 16));
            cfg.path_precision = Some(2);
            cfg.optimize = 2;

            let pipeline = cfg
                .build()
                .map_err(|e| vec_err(format!("VTracer-Konfiguration ungültig: {e}")))?;
            let color_img = color_image_from_rgba(&rgba);
            let raw_svg = pipeline
                .to_svg(&color_img)
                .map_err(|e| vec_err(format!("Vektorisierung fehlgeschlagen: {e}")))?;
            let inner = extract_svg_inner(&raw_svg);
            if options.remove_background {
                strip_near_white_shapes(&inner)
            } else {
                inner
            }
        }
    };

    let svg = wrap_svg(width, height, &body);
    let svg_bytes = svg.len() as u64;

    Ok(VectorizeResult {
        svg,
        original_bytes,
        svg_bytes,
        width,
        height,
        source_width,
        source_height,
        was_downscaled,
        looks_like_photo,
        mode: options.mode,
    })
}

/// Vektorisiert eine Rasterdatei von der Festplatte.
pub fn vectorize_file(
    source_path: &Path,
    options: &VectorizeOptions,
) -> Result<VectorizeResult, CoreError> {
    if !source_path.is_file() {
        return Err(CoreError::InvalidPath(format!(
            "Quelldatei nicht gefunden: {}",
            source_path.display()
        )));
    }
    let meta = fs::metadata(source_path).map_err(|source| CoreError::Io {
        path: source_path.to_path_buf(),
        source,
    })?;
    if meta.len() > MAX_RASTER_BYTES {
        return Err(vec_err(format!(
            "Bilddatei ist zu groß ({:.1} MB, Maximum: {:.0} MB).",
            meta.len() as f64 / (1024.0 * 1024.0),
            MAX_RASTER_BYTES as f64 / (1024.0 * 1024.0)
        )));
    }
    let bytes = fs::read(source_path).map_err(|source| CoreError::Io {
        path: source_path.to_path_buf(),
        source,
    })?;
    vectorize_image_bytes(&bytes, options)
}

fn validate_target_svg_rel_path(target_rel_path: &str) -> Result<PathBuf, CoreError> {
    let norm = target_rel_path.trim().replace('\\', "/");
    if norm.is_empty() {
        return Err(CoreError::InvalidPath("Zielpfad darf nicht leer sein.".to_string()));
    }
    if norm.starts_with('/') || norm.contains(':') {
        return Err(CoreError::InvalidPath(format!(
            "Zielpfad muss relativ zum Projektordner sein: {norm}"
        )));
    }
    if !norm.to_ascii_lowercase().ends_with(".svg") {
        return Err(CoreError::InvalidPath(
            "Zielpfad muss auf .svg enden.".to_string(),
        ));
    }

    let allowed_prefix = norm.starts_with(&format!("{VECTORS_SUBDIR}/"))
        || norm.starts_with(&format!("{SETZKASTEN_CATEGORY}/"));
    if !allowed_prefix {
        return Err(CoreError::InvalidPath(format!(
            "Zielpfad muss unter '{VECTORS_SUBDIR}/' oder '{SETZKASTEN_CATEGORY}/' liegen."
        )));
    }

    let mut clean = PathBuf::new();
    for comp in Path::new(&norm).components() {
        match comp {
            Component::Normal(c) => clean.push(c),
            Component::CurDir => {}
            _ => {
                return Err(CoreError::InvalidPath(format!(
                    "Ungültiger Zielpfad (Traversal nicht erlaubt): {norm}"
                )));
            }
        }
    }
    Ok(clean)
}

/// Vektorisiert `source_path` und speichert das SVG sicher im Projektordner
/// unter `<projekt>/bilder/vektoren/...` oder `<projekt>/setzkasten/...`.
pub fn save_vectorized_svg(
    source_path: &Path,
    project_dir: &Path,
    target_rel_path: &str,
    options: &VectorizeOptions,
) -> Result<VectorizeSaveResult, CoreError> {
    if !project_dir.is_dir() {
        return Err(CoreError::InvalidPath(format!(
            "Projektordner nicht gefunden: {}",
            project_dir.display()
        )));
    }
    let clean_rel = validate_target_svg_rel_path(target_rel_path)?;
    let res = vectorize_file(source_path, options)?;
    let target_abs = project_dir.join(&clean_rel);
    if let Some(parent) = target_abs.parent() {
        fs::create_dir_all(parent).map_err(|source| CoreError::Io {
            path: parent.to_path_buf(),
            source,
        })?;
    }
    fs::write(&target_abs, res.svg.as_bytes()).map_err(|source| CoreError::Io {
        path: target_abs.clone(),
        source,
    })?;

    // Wenn direkt in ein neues Projekt-Setzkasten-Paket gespeichert wird, eine minimale paket.toml anlegen,
    // damit `discover_setzkasten_packages` das Paket sofort erkennt.
    let mut comps = clean_rel.components();
    if let (Some(Component::Normal(cat)), Some(Component::Normal(pkg)), Some(Component::Normal(file))) =
        (comps.next(), comps.next(), comps.next())
    {
        if cat == SETZKASTEN_CATEGORY && comps.next().is_none() {
            let pkg_id = pkg.to_string_lossy();
            let file_name = file.to_string_lossy();
            let manifest_path = project_dir
                .join(SETZKASTEN_CATEGORY)
                .join(pkg)
                .join(crate::setzkasten::SETZKASTEN_MANIFEST_NAME);
            if !manifest_path.exists() {
                let elem_line = match file_name.to_ascii_lowercase().as_str() {
                    "szene.svg" => format!("scene_break = \"{}\"\n", file_name),
                    "kapitel_kopf.svg" => format!("chapter_head = \"{}\"\n", file_name),
                    "initiale_rahmen.svg" => format!("dropcap_frame = \"{}\"\n", file_name),
                    "siegel.svg" => format!("seal = \"{}\"\n", file_name),
                    "fortschritt.svg" => format!("footer_progress = \"{}\"\n", file_name),
                    "ecke.svg" => format!("corner = \"{}\"\n", file_name),
                    _ => String::new(),
                };
                let manifest = format!(
                    "id = \"{}\"\nname = \"{}\"\ndescription = \"Eigenes Projekt-Setzkasten-Paket (Vektor-Werkstatt)\"\n\n[colors]\nprimary = \"#2b2b2b\"\naccent = \"#8b2626\"\n\n[elements]\n{}",
                    pkg_id, pkg_id, elem_line
                );
                let _ = fs::write(&manifest_path, manifest.as_bytes());
            }
        }
    }

    let rel_str = clean_rel.to_string_lossy().replace('\\', "/");
    let vignette_name = clean_rel
        .file_stem()
        .and_then(|s| s.to_str())
        .map(|s| s.to_string());

    Ok(VectorizeSaveResult {
        saved_path: target_abs.to_string_lossy().into_owned(),
        relative_path: rel_str,
        svg_bytes: res.svg_bytes,
        original_bytes: res.original_bytes,
        width: res.width,
        height: res.height,
        vignette_name,
    })
}
