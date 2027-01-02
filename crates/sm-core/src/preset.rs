use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::CoreError;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Preset {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template: Option<String>,
    #[serde(default)]
    pub page: PageConfig,
    #[serde(default)]
    pub typography: TypographyConfig,
    #[serde(default)]
    pub structure: StructureConfig,
    #[serde(default)]
    pub headers: HeaderConfig,
    #[serde(default)]
    pub footnotes: FootnoteConfig,
    #[serde(default)]
    pub tables: TableDefaultsConfig,
    #[serde(default)]
    pub recipes: RecipeDefaultsConfig,
    #[serde(default)]
    pub setzkasten: crate::setzkasten::SetzkastenConfig,
    #[serde(default)]
    pub margin_column: MarginColumnConfig,
    #[serde(default)]
    pub historical: HistoricalConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct MarginColumnConfig {
    pub enabled: bool,
    pub width: String,
    pub gutter: String,
    pub footnotes: String,
    pub glossary_auto_first: bool,
    pub timeline_continue: bool,
    pub paragraph_numbers: bool,
}

impl Default for MarginColumnConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            width: "48mm".to_string(),
            gutter: "6mm".to_string(),
            footnotes: "bottom".to_string(),
            glossary_auto_first: false,
            timeline_continue: true,
            paragraph_numbers: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct HistoricalConfig {
    pub rubrum_color: String,
    pub alinea_blue: String,
    pub alinea_alternate: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alinea_svg: Option<String>,
    pub keep_zwangsligaturen: bool,
    pub gesperrt_tracking: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub antiqua_font: Option<String>,
    pub historical_ligatures: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub manicula_svg: Option<String>,
}

impl Default for HistoricalConfig {
    fn default() -> Self {
        Self {
            rubrum_color: "#9e1b1b".to_string(),
            alinea_blue: "#1d4e89".to_string(),
            alinea_alternate: false,
            alinea_svg: None,
            keep_zwangsligaturen: true,
            gesperrt_tracking: "0.12em".to_string(),
            antiqua_font: None,
            historical_ligatures: false,
            manicula_svg: None,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarginGlossaryItem {
    pub id: String,
    pub begriff: String,
    #[serde(default)]
    pub synonyme: Vec<String>,
    pub kurz: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct TableDefaultsConfig {
    pub border: String,
    pub zebra: String,
    pub header_bg: String,
    pub zebra_bg: String,
    pub density: String,
    pub stroke_width: String,
    pub caption_pos: String,
    pub full_width: bool,
    pub footer_hl: bool,
}

impl Default for TableDefaultsConfig {
    fn default() -> Self {
        Self {
            border: "booktabs".to_string(),
            zebra: "none".to_string(),
            header_bg: "#EAE6DC".to_string(),
            zebra_bg: "#F5F3EE".to_string(),
            density: "normal".to_string(),
            stroke_width: String::new(),
            caption_pos: "top".to_string(),
            full_width: true,
            footer_hl: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct RecipeDefaultsConfig {
    pub layout: String,
    pub text_stil: String,
    pub spalte: String,
    pub akzent: String,
    pub sw: bool,
    pub bild_pos: String,
    pub zeiten: bool,
    pub geschirr: bool,
    pub tags: bool,
    pub hervorhebung: bool,
}

impl Default for RecipeDefaultsConfig {
    fn default() -> Self {
        Self {
            layout: "randspalte-links".to_string(),
            text_stil: "randspalte-links".to_string(),
            spalte: "34%".to_string(),
            akzent: String::new(),
            sw: false,
            bild_pos: "oben".to_string(),
            zeiten: true,
            geschirr: true,
            tags: true,
            hervorhebung: true,
        }
    }
}

fn is_valid_hex_color(raw: &str) -> bool {
    let bytes = raw.as_bytes();
    if bytes.first() != Some(&b'#') {
        return false;
    }
    matches!(bytes.len(), 4 | 7) && bytes[1..].iter().all(|b| b.is_ascii_hexdigit())
}

fn is_valid_stroke_width(raw: &str) -> bool {
    let s = raw.trim().to_ascii_lowercase();
    for unit in ["pt", "mm", "cm", "em"] {
        if let Some(num) = s.strip_suffix(unit) {
            if let Ok(v) = num.trim().parse::<f64>() {
                return v.is_finite() && v > 0.0 && v <= 20.0;
            }
            return false;
        }
    }
    false
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct FootnoteConfig {
    pub numbering: String,
    pub style: String,
    pub hanging_indent: String,
}

impl Default for FootnoteConfig {
    fn default() -> Self {
        Self {
            numbering: "project".to_string(),
            style: "hanging".to_string(),
            hanging_indent: "1.5em".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct PageConfig {
    pub paper: String,
    pub width_mm: Option<f64>,
    pub height_mm: Option<f64>,
    pub two_sided: bool,
    pub margin_mode: String,
    pub orientation: String,
    pub margin_inside_mm: f64,
    pub margin_outside_mm: f64,
    pub margin_top_mm: f64,
    pub margin_bottom_mm: f64,
    pub binding_correction_mm: f64,
    pub din5008_form: String,
    pub din5008_fold_marks: bool,
    pub din5008_footer_mm: f64,
    pub columns: u8,
    pub column_gutter: String,
    pub bleed_mm: f64,
    pub crop_marks: bool,
}

impl Default for PageConfig {
    fn default() -> Self {
        Self {
            paper: "a4".to_string(),
            width_mm: None,
            height_mm: None,
            two_sided: false,
            margin_mode: "free".to_string(),
            orientation: "portrait".to_string(),
            margin_inside_mm: 25.0,
            margin_outside_mm: 25.0,
            margin_top_mm: 25.0,
            margin_bottom_mm: 25.0,
            binding_correction_mm: 0.0,
            din5008_form: "B".to_string(),
            din5008_fold_marks: true,
            din5008_footer_mm: 20.0,
            columns: 1,
            column_gutter: "5mm".to_string(),
            bleed_mm: 0.0,
            crop_marks: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct TypographyConfig {
    pub font_family: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heading_font: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body_font: Option<String>,
    pub font_size_pt: f64,
    pub line_leading_em: f64,
    pub justify: bool,
    pub par_style: String,
    pub lang: String,
    pub caption_size: String,
    pub caption_italic: bool,
    pub oldstyle_figures: bool,
    pub pure_black_text: bool,
    pub quotes: Option<String>,
}

impl Default for TypographyConfig {
    fn default() -> Self {
        Self {
            font_family: "serif".to_string(),
            heading_font: None,
            body_font: None,
            font_size_pt: 11.0,
            line_leading_em: 0.65,
            justify: true,
            par_style: "halfskip".to_string(),
            lang: "de".to_string(),
            caption_size: "small".to_string(),
            caption_italic: true,
            oldstyle_figures: false,
            pure_black_text: false,
            quotes: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct StructureConfig {
    pub chapter_start: String,
    pub heading_numbering: String,
    pub show_frontmatter: bool,
}

impl Default for StructureConfig {
    fn default() -> Self {
        Self {
            chapter_start: "flow".to_string(),
            heading_numbering: "none".to_string(),
            show_frontmatter: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct HeaderConfig {
    pub header_mode: String,
    pub header_rule: bool,
    pub page_num_pos: String,
    pub page_num_first: bool,
}

impl Default for HeaderConfig {
    fn default() -> Self {
        Self {
            header_mode: "none".to_string(),
            header_rule: true,
            page_num_pos: "bottom-center".to_string(),
            page_num_first: true,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ExportOverrides {
    pub font_size_pt: Option<f64>,
    pub font_family: Option<String>,
    pub heading_font: Option<String>,
    pub body_font: Option<String>,
    pub par_style: Option<String>,
    pub oldstyle_figures: Option<bool>,
    pub pure_black_text: Option<bool>,
    pub chapter_start: Option<String>,
    pub justify: Option<bool>,
    pub header_mode: Option<String>,
    pub two_sided: Option<bool>,
    pub paper: Option<String>,
    pub width_mm: Option<f64>,
    pub height_mm: Option<f64>,
    pub orientation: Option<String>,
    pub margin_inside_mm: Option<f64>,
    pub margin_outside_mm: Option<f64>,
    pub margin_top_mm: Option<f64>,
    pub margin_bottom_mm: Option<f64>,
    pub binding_correction_mm: Option<f64>,
    pub din5008_form: Option<String>,
    pub din5008_fold_marks: Option<bool>,
    pub din5008_unlock_margins: Option<bool>,
    pub din5008_footer_mm: Option<f64>,
    pub title: Option<String>,
    pub subtitle: Option<String>,
    pub author: Option<String>,
    pub lang: Option<String>,
    pub caption_size: Option<String>,
    pub caption_italic: Option<bool>,
    pub quotes: Option<String>,
    pub proof_mode: Option<String>,
    pub proof_watermark: Option<bool>,
    pub footnote_numbering: Option<String>,
    pub footnote_style: Option<String>,
    pub footnote_hanging_indent: Option<String>,
    pub editor: Option<String>,
    pub volume: Option<String>,
    pub isbn: Option<String>,
    pub columns: Option<u8>,
    pub column_gutter: Option<String>,
    pub bleed_mm: Option<f64>,
    pub crop_marks: Option<bool>,
    pub letter: Option<crate::letter::LetterMeta>,
    // Spec 027: Tabellen-Standards
    pub table_border: Option<String>,
    pub table_zebra: Option<String>,
    pub table_header_bg: Option<String>,
    pub table_zebra_bg: Option<String>,
    pub table_density: Option<String>,
    pub table_stroke_width: Option<String>,
    pub table_caption_pos: Option<String>,
    pub table_full_width: Option<bool>,
    pub table_footer_hl: Option<bool>,
    // Spec 027: Rezept-Standards
    pub rezept_layout: Option<String>,
    pub rezept_text_stil: Option<String>,
    pub rezept_spalte: Option<String>,
    pub rezept_akzent: Option<String>,
    pub rezept_sw: Option<bool>,
    pub rezept_bild_pos: Option<String>,
    pub rezept_zeiten: Option<bool>,
    pub rezept_geschirr: Option<bool>,
    pub rezept_tags: Option<bool>,
    pub rezept_hervorhebung: Option<bool>,
    // Spec 023: Setzkasten-Stilpakete & Optionen
    pub setzkasten_paket: Option<String>,
    pub setzkasten_color_mode: Option<String>,
    pub setzkasten_primary: Option<String>,
    pub setzkasten_accent: Option<String>,
    pub setzkasten_initial_style: Option<String>,
    pub setzkasten_chapter_head: Option<bool>,
    pub setzkasten_framed_page_numbers: Option<bool>,
    pub setzkasten_mirror_corners: Option<bool>,
    pub setzkasten_footer_progress: Option<bool>,
    pub setzkasten_auto_dropcap: Option<bool>,
    // Spec 024: Marginalien-Layout (Tufte) & Historischer Satz
    pub margin_column_enabled: Option<bool>,
    pub margin_column_width: Option<String>,
    pub margin_column_gutter: Option<String>,
    pub margin_column_footnotes: Option<String>,
    pub margin_column_glossary_auto_first: Option<bool>,
    pub margin_column_timeline_continue: Option<bool>,
    pub margin_column_paragraph_numbers: Option<bool>,
    pub historical_rubrum_color: Option<String>,
    pub historical_alinea_blue: Option<String>,
    pub historical_alinea_alternate: Option<bool>,
    pub historical_keep_zwangsligaturen: Option<bool>,
    pub historical_gesperrt_tracking: Option<String>,
    pub historical_antiqua_font: Option<String>,
    pub historical_ligatures: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ProofConfig {
    pub mode: String,
    pub watermark: bool,
}

impl Default for ProofConfig {
    fn default() -> Self {
        Self {
            mode: "clean".to_string(),
            watermark: false,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ExportMeta {
    pub title: String,
    pub subtitle: String,
    pub author: String,
    #[serde(default)]
    pub editor: String,
    #[serde(default)]
    pub volume: String,
    #[serde(default)]
    pub isbn: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EffectiveExportConfig {
    pub preset_id: String,
    pub page: PageConfig,
    pub typography: TypographyConfig,
    pub structure: StructureConfig,
    pub headers: HeaderConfig,
    #[serde(default)]
    pub footnotes: FootnoteConfig,
    #[serde(default)]
    pub tables: TableDefaultsConfig,
    #[serde(default)]
    pub recipes: RecipeDefaultsConfig,
    #[serde(default)]
    pub setzkasten: crate::setzkasten::SetzkastenConfig,
    #[serde(default)]
    pub margin_column: MarginColumnConfig,
    #[serde(default)]
    pub historical: HistoricalConfig,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub margin_glossary: Vec<MarginGlossaryItem>,
    pub meta: ExportMeta,
    #[serde(default)]
    pub proof: ProofConfig,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub letter: Option<crate::letter::EffectiveLetterConfig>,
}

impl Preset {
    /// Kombiniert Preset-Defaults mit optionalen UI-/Projekt-Überschreibungen für `sys.inputs.config`.
    pub fn to_effective_config(&self, overrides: &ExportOverrides) -> EffectiveExportConfig {
        let mut page = self.page.clone();
        if let Some(two_sided) = overrides.two_sided {
            page.two_sided = two_sided;
        }
        if let Some(ref paper) = overrides.paper {
            let trimmed = paper.trim().to_ascii_lowercase();
            match trimmed.as_str() {
                "a4" | "a5" => {
                    page.paper = trimmed;
                    page.width_mm = None;
                    page.height_mm = None;
                }
                "170x240mm" => {
                    page.paper = "custom".to_string();
                    page.width_mm = Some(170.0);
                    page.height_mm = Some(240.0);
                }
                "120x190mm" => {
                    page.paper = "custom".to_string();
                    page.width_mm = Some(120.0);
                    page.height_mm = Some(190.0);
                }
                "custom" => {
                    page.paper = "custom".to_string();
                    if let Some(w) = overrides.width_mm {
                        if (50.0..=1000.0).contains(&w) {
                            page.width_mm = Some(w);
                        }
                    }
                    if let Some(h) = overrides.height_mm {
                        if (50.0..=1000.0).contains(&h) {
                            page.height_mm = Some(h);
                        }
                    }
                }
                _ => {}
            }
        }
        if let Some(ref orientation) = overrides.orientation {
            if matches!(orientation.as_str(), "portrait" | "landscape") {
                page.orientation = orientation.clone();
            }
        }
        if let Some(cols) = overrides.columns {
            if matches!(cols, 1 | 2) {
                page.columns = cols;
            }
        }
        if let Some(ref gutter) = overrides.column_gutter {
            let trimmed = gutter.trim();
            if !trimmed.is_empty() {
                page.column_gutter = trimmed.to_string();
            }
        }
        if let Some(bleed) = overrides.bleed_mm {
            if (0.0..=20.0).contains(&bleed) {
                page.bleed_mm = bleed;
            }
        }
        if let Some(crop) = overrides.crop_marks {
            page.crop_marks = crop;
        }

        let is_din_locked =
            page.margin_mode == "din5008" && overrides.din5008_unlock_margins != Some(true);
        if let Some(ref form) = overrides.din5008_form {
            if matches!(form.as_str(), "A" | "B") {
                page.din5008_form = form.clone();
            }
        }
        if let Some(fold) = overrides.din5008_fold_marks {
            page.din5008_fold_marks = fold;
        }
        if let Some(footer_mm) = overrides.din5008_footer_mm {
            if (5.0..=60.0).contains(&footer_mm) {
                page.din5008_footer_mm = footer_mm;
            }
        }

        if is_din_locked {
            // Normschutz: Anschriftenfeld, Falz- & Lochmarken bleiben geschützt
            page.margin_inside_mm = 25.0;
            page.margin_top_mm = if page.din5008_form == "A" { 27.0 } else { 45.0 };
            page.margin_bottom_mm = page.din5008_footer_mm.max(15.0);
            if let Some(outside) = overrides.margin_outside_mm {
                if (10.0..=60.0).contains(&outside) {
                    page.margin_outside_mm = outside;
                }
            }
        } else {
            if let Some(v) = overrides.margin_inside_mm {
                if (0.0..=100.0).contains(&v) {
                    page.margin_inside_mm = v;
                }
            }
            if let Some(v) = overrides.margin_outside_mm {
                if (0.0..=100.0).contains(&v) {
                    page.margin_outside_mm = v;
                }
            }
            if let Some(v) = overrides.margin_top_mm {
                if (0.0..=100.0).contains(&v) {
                    page.margin_top_mm = v;
                }
            }
            if let Some(v) = overrides.margin_bottom_mm {
                if (0.0..=100.0).contains(&v) {
                    page.margin_bottom_mm = v;
                }
            }
            if let Some(v) = overrides.binding_correction_mm {
                if (0.0..=30.0).contains(&v) {
                    page.binding_correction_mm = v;
                }
            }
        }

        let mut typography = self.typography.clone();
        if let Some(font_size_pt) = overrides.font_size_pt {
            if font_size_pt > 4.0 && font_size_pt < 72.0 {
                typography.font_size_pt = font_size_pt;
            }
        }
        if let Some(ref ff) = overrides.font_family {
            let trimmed = ff.trim();
            if !trimmed.is_empty() {
                typography.font_family = trimmed.to_string();
            }
        }
        if let Some(ref hf) = overrides.heading_font {
            let trimmed = hf.trim();
            typography.heading_font = (!trimmed.is_empty()).then(|| trimmed.to_string());
        }
        if let Some(ref bf) = overrides.body_font {
            let trimmed = bf.trim();
            typography.body_font = (!trimmed.is_empty()).then(|| trimmed.to_string());
        }
        if let Some(ref ps) = overrides.par_style {
            if matches!(ps.as_str(), "indent" | "halfskip" | "spacing") {
                typography.par_style = if ps == "spacing" {
                    "halfskip".to_string()
                } else {
                    ps.clone()
                };
            }
        }
        if let Some(oldstyle) = overrides.oldstyle_figures {
            typography.oldstyle_figures = oldstyle;
        }
        if let Some(pure_black) = overrides.pure_black_text {
            typography.pure_black_text = pure_black;
        }
        if let Some(justify) = overrides.justify {
            typography.justify = justify;
        }
        if let Some(ref lang) = overrides.lang {
            let trimmed = lang.trim();
            if !trimmed.is_empty() {
                typography.lang = trimmed.to_string();
            }
        }
        if let Some(ref caption_size) = overrides.caption_size {
            let trimmed = caption_size.trim();
            if matches!(
                trimmed,
                "tiny" | "scriptsize" | "footnotesize" | "small" | "normal"
            ) {
                typography.caption_size = trimmed.to_string();
            }
        }
        if let Some(caption_italic) = overrides.caption_italic {
            typography.caption_italic = caption_italic;
        }
        if let Some(ref quotes) = overrides.quotes {
            let trimmed = quotes.trim();
            if !trimmed.is_empty() {
                typography.quotes = Some(trimmed.to_string());
            }
        }

        let mut structure = self.structure.clone();
        if let Some(ref chapter_start) = overrides.chapter_start {
            let trimmed = chapter_start.trim();
            match trimmed {
                "auto" | "flow" => structure.chapter_start = "flow".to_string(),
                "page" | "any" => structure.chapter_start = "any".to_string(),
                "right" | "left" => structure.chapter_start = trimmed.to_string(),
                other if !other.is_empty() => structure.chapter_start = other.to_string(),
                _ => {}
            }
        }

        let mut headers = self.headers.clone();
        if let Some(ref header_mode) = overrides.header_mode {
            let trimmed = header_mode.trim();
            if !trimmed.is_empty() {
                headers.header_mode = trimmed.to_string();
            }
        }

        let mut footnotes = self.footnotes.clone();
        if let Some(ref num) = overrides.footnote_numbering {
            if matches!(num.as_str(), "project" | "chapter" | "page") {
                footnotes.numbering = num.clone();
            }
        }
        if let Some(ref st) = overrides.footnote_style {
            if matches!(st.as_str(), "hanging" | "block" | "indent") {
                footnotes.style = st.clone();
            }
        }
        if let Some(ref hi) = overrides.footnote_hanging_indent {
            let trimmed = hi.trim();
            if !trimmed.is_empty() {
                footnotes.hanging_indent = trimmed.to_string();
            }
        }

        let meta = ExportMeta {
            title: overrides.title.clone().unwrap_or_default(),
            subtitle: overrides.subtitle.clone().unwrap_or_default(),
            author: overrides.author.clone().unwrap_or_default(),
            editor: overrides.editor.clone().unwrap_or_default(),
            volume: overrides.volume.clone().unwrap_or_default(),
            isbn: overrides.isbn.clone().unwrap_or_default(),
        };

        let proof = ProofConfig {
            mode: match overrides.proof_mode.as_deref() {
                Some("proof") => "proof".to_string(),
                _ => "clean".to_string(),
            },
            watermark: overrides.proof_watermark.unwrap_or(false),
        };

        let mut tables = self.tables.clone();
        if let Some(ref b) = overrides.table_border {
            let norm = b.trim().to_ascii_lowercase();
            match norm.as_str() {
                "grid" | "gitter" => tables.border = "gitter".to_string(),
                "booktabs" | "horizontal" | "aussen" | "minimal" | "none" => {
                    tables.border = norm;
                }
                _ => {}
            }
        }
        if let Some(ref z) = overrides.table_zebra {
            let norm = z.trim().to_ascii_lowercase();
            if matches!(norm.as_str(), "none" | "rows" | "cols") {
                tables.zebra = norm;
            }
        }
        if let Some(ref hc) = overrides.table_header_bg {
            let trimmed = hc.trim();
            if trimmed.eq_ignore_ascii_case("none") {
                tables.header_bg = "none".to_string();
            } else if is_valid_hex_color(trimmed) {
                tables.header_bg = trimmed.to_string();
            }
        }
        if let Some(ref zc) = overrides.table_zebra_bg {
            let trimmed = zc.trim();
            if trimmed.eq_ignore_ascii_case("none") {
                tables.zebra_bg = "none".to_string();
            } else if is_valid_hex_color(trimmed) {
                tables.zebra_bg = trimmed.to_string();
            }
        }
        if let Some(ref d) = overrides.table_density {
            let norm = d.trim().to_ascii_lowercase();
            if matches!(norm.as_str(), "compact" | "normal" | "airy") {
                tables.density = norm;
            }
        }
        if let Some(ref sw) = overrides.table_stroke_width {
            let trimmed = sw.trim();
            if trimmed.is_empty() {
                tables.stroke_width = String::new();
            } else if is_valid_stroke_width(trimmed) {
                tables.stroke_width = trimmed.to_ascii_lowercase();
            }
        }
        if let Some(ref cp) = overrides.table_caption_pos {
            let norm = cp.trim().to_ascii_lowercase();
            if matches!(norm.as_str(), "top" | "bottom") {
                tables.caption_pos = norm;
            }
        }
        if let Some(fw) = overrides.table_full_width {
            tables.full_width = fw;
        }
        if let Some(fh) = overrides.table_footer_hl {
            tables.footer_hl = fh;
        }

        let mut recipes = self.recipes.clone();
        if let Some(ref l) = overrides.rezept_layout {
            let norm = l.trim().to_ascii_lowercase();
            if matches!(
                norm.as_str(),
                "randspalte-links" | "randspalte-rechts" | "klassisch" | "kompakt" | "zweispaltig"
            ) {
                recipes.layout = norm;
            }
        }
        if let Some(ref ts) = overrides.rezept_text_stil {
            let norm = ts.trim().to_ascii_lowercase();
            if matches!(
                norm.as_str(),
                "einspaltig" | "zweispaltig" | "randspalte-links" | "randspalte-rechts"
            ) {
                recipes.text_stil = norm;
            }
        }
        if let Some(ref sp) = overrides.rezept_spalte {
            let trimmed = sp.trim();
            if !trimmed.is_empty() {
                recipes.spalte = trimmed.to_string();
            }
        }
        if let Some(ref ak) = overrides.rezept_akzent {
            let trimmed = ak.trim();
            if trimmed.is_empty() {
                recipes.akzent = String::new();
            } else if is_valid_hex_color(trimmed) {
                recipes.akzent = trimmed.to_string();
            }
        }
        if let Some(sw) = overrides.rezept_sw {
            recipes.sw = sw;
        }
        if let Some(ref bp) = overrides.rezept_bild_pos {
            let norm = bp.trim().to_ascii_lowercase();
            if matches!(norm.as_str(), "oben" | "unten" | "aus") {
                recipes.bild_pos = norm;
            }
        }
        if let Some(z) = overrides.rezept_zeiten {
            recipes.zeiten = z;
        }
        if let Some(g) = overrides.rezept_geschirr {
            recipes.geschirr = g;
        }
        if let Some(t) = overrides.rezept_tags {
            recipes.tags = t;
        }
        if let Some(h) = overrides.rezept_hervorhebung {
            recipes.hervorhebung = h;
        }

        let mut setzkasten = self.setzkasten.clone();
        if let Some(ref p) = overrides.setzkasten_paket {
            let trimmed = p.trim();
            if trimmed.is_empty() {
                setzkasten.paket = String::new();
            } else if crate::settings::validate_id(trimmed).is_ok() {
                setzkasten.paket = trimmed.to_string();
            }
        }
        if let Some(ref cm) = overrides.setzkasten_color_mode {
            let trimmed = cm.trim().to_ascii_lowercase();
            if matches!(trimmed.as_str(), "buchdruck-sw" | "zweifarb" | "frei") {
                setzkasten.color_mode = trimmed;
            }
        }
        if let Some(ref ist) = overrides.setzkasten_initial_style {
            let trimmed = ist.trim().to_ascii_lowercase();
            if !trimmed.is_empty() {
                setzkasten.initial_style = trimmed;
            }
        }
        if let Some(ref pc) = overrides.setzkasten_primary {
            let trimmed = pc.trim();
            if trimmed.is_empty() {
                setzkasten.primary_color = String::new();
            } else if is_valid_hex_color(trimmed) {
                setzkasten.primary_color = trimmed.to_string();
            }
        }
        if let Some(ref ac) = overrides.setzkasten_accent {
            let trimmed = ac.trim();
            if trimmed.is_empty() {
                setzkasten.accent_color = String::new();
            } else if is_valid_hex_color(trimmed) {
                setzkasten.accent_color = trimmed.to_string();
            }
        }
        if let Some(v) = overrides.setzkasten_chapter_head {
            setzkasten.chapter_head = v;
        }
        if let Some(v) = overrides.setzkasten_framed_page_numbers {
            setzkasten.framed_page_numbers = v;
        }
        if let Some(v) = overrides.setzkasten_mirror_corners {
            setzkasten.mirror_corners = v;
        }
        if let Some(v) = overrides.setzkasten_footer_progress {
            setzkasten.footer_progress = v;
        }
        if let Some(v) = overrides.setzkasten_auto_dropcap {
            setzkasten.auto_dropcap = v;
        }

        let mut margin_column = self.margin_column.clone();
        if let Some(v) = overrides.margin_column_enabled {
            margin_column.enabled = v;
        }
        if let Some(ref w) = overrides.margin_column_width {
            let trimmed = w.trim();
            if is_valid_stroke_width(trimmed) || trimmed.ends_with("mm") || trimmed.ends_with("cm") {
                margin_column.width = trimmed.to_string();
            }
        }
        if let Some(ref g) = overrides.margin_column_gutter {
            let trimmed = g.trim();
            if is_valid_stroke_width(trimmed) || trimmed.ends_with("mm") || trimmed.ends_with("cm") {
                margin_column.gutter = trimmed.to_string();
            }
        }
        if let Some(ref f) = overrides.margin_column_footnotes {
            let trimmed = f.trim().to_ascii_lowercase();
            if matches!(trimmed.as_str(), "bottom" | "margin") {
                margin_column.footnotes = trimmed;
            }
        }
        if let Some(v) = overrides.margin_column_glossary_auto_first {
            margin_column.glossary_auto_first = v;
        }
        if let Some(v) = overrides.margin_column_timeline_continue {
            margin_column.timeline_continue = v;
        }
        if let Some(v) = overrides.margin_column_paragraph_numbers {
            margin_column.paragraph_numbers = v;
        }

        let mut historical = self.historical.clone();
        if let Some(ref c) = overrides.historical_rubrum_color {
            let trimmed = c.trim();
            if is_valid_hex_color(trimmed) {
                historical.rubrum_color = trimmed.to_string();
            }
        }
        if let Some(ref c) = overrides.historical_alinea_blue {
            let trimmed = c.trim();
            if is_valid_hex_color(trimmed) {
                historical.alinea_blue = trimmed.to_string();
            }
        }
        if let Some(v) = overrides.historical_alinea_alternate {
            historical.alinea_alternate = v;
        }
        if let Some(v) = overrides.historical_keep_zwangsligaturen {
            historical.keep_zwangsligaturen = v;
        }
        if let Some(ref t) = overrides.historical_gesperrt_tracking {
            let trimmed = t.trim();
            if is_valid_stroke_width(trimmed) {
                historical.gesperrt_tracking = trimmed.to_string();
            }
        }
        if let Some(ref f) = overrides.historical_antiqua_font {
            let trimmed = f.trim();
            historical.antiqua_font = if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_string())
            };
        }
        if let Some(v) = overrides.historical_ligatures {
            historical.historical_ligatures = v;
        }

        EffectiveExportConfig {
            preset_id: self.id.clone(),
            page,
            typography,
            structure,
            headers,
            footnotes,
            tables,
            recipes,
            setzkasten,
            margin_column,
            historical,
            margin_glossary: Vec::new(),
            meta,
            proof,
            letter: None,
        }
    }
}

/// Lädt ein einzelnes TOML-Preset.
pub fn load_preset(path: &Path) -> Result<Preset, CoreError> {
    let raw = fs::read_to_string(path).map_err(|source| CoreError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    let clean = raw.strip_prefix('\u{feff}').unwrap_or(&raw);
    toml::from_str(clean).map_err(|source| CoreError::TomlParse {
        path: path.to_path_buf(),
        source,
    })
}

/// Lädt alle `*.toml`-Presets aus einem Verzeichnis (sortiert nach Anzeigename).
pub fn load_presets_from_dir(dir: &Path) -> Result<Vec<Preset>, CoreError> {
    let entries = fs::read_dir(dir).map_err(|source| CoreError::Io {
        path: dir.to_path_buf(),
        source,
    })?;

    let mut presets = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|source| CoreError::Io {
            path: dir.to_path_buf(),
            source,
        })?;
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) == Some("toml") {
            presets.push(load_preset(&path)?);
        }
    }

    presets.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(presets)
}

/// Lädt alle Builtin-Presets, Nutzer-Presets (`<data_dir>/presets/*.toml`) und extrahierte
/// Word-Briefvorlagen (`<data_dir>/templates/*/preset.toml`). Nutzer-Presets überschreiben Builtins
/// bei gleicher `id`.
pub fn load_all_presets(assets_dir: &Path, data_dir: &Path) -> Result<Vec<Preset>, CoreError> {
    use std::collections::BTreeMap;
    let mut by_id: BTreeMap<String, Preset> = BTreeMap::new();

    let builtin_dir = assets_dir.join("presets");
    if builtin_dir.is_dir() {
        for p in load_presets_from_dir(&builtin_dir)? {
            by_id.insert(p.id.clone(), p);
        }
    }

    let user_presets_dir = data_dir.join("presets");
    if user_presets_dir.is_dir() {
        if let Ok(list) = load_presets_from_dir(&user_presets_dir) {
            for p in list {
                by_id.insert(p.id.clone(), p);
            }
        }
    }

    let user_templates_dir = data_dir.join("templates");
    if user_templates_dir.is_dir() {
        if let Ok(entries) = fs::read_dir(&user_templates_dir) {
            for entry in entries.flatten() {
                let dir = entry.path();
                if !dir.is_dir() {
                    continue;
                }
                let preset_path = dir.join("preset.toml");
                if preset_path.is_file() {
                    if let Ok(p) = load_preset(&preset_path) {
                        by_id.insert(p.id.clone(), p);
                    }
                }
            }
        }
    }

    let mut presets: Vec<Preset> = by_id.into_values().collect();
    presets.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(presets)
}

/// Löst den Typst-Vorlagenpfad eines Presets sicher auf (Standard: `assets/templates/universal.typ`).
pub fn resolve_preset_template_path(
    preset: &Preset,
    assets_dir: &Path,
    data_dir: &Path,
) -> Result<std::path::PathBuf, CoreError> {
    let Some(ref rel_raw) = preset.template else {
        return Ok(assets_dir.join("templates").join("universal.typ"));
    };
    let trimmed = rel_raw.trim();
    if trimmed.is_empty() {
        return Ok(assets_dir.join("templates").join("universal.typ"));
    }

    let normalized = trimmed.replace('\\', "/");
    let rel_path = Path::new(&normalized);
    if rel_path.is_absolute() {
        return Err(CoreError::InvalidPath(format!(
            "Absoluter Vorlagenpfad nicht erlaubt: '{trimmed}'"
        )));
    }
    let mut clean = std::path::PathBuf::new();
    for component in rel_path.components() {
        match component {
            std::path::Component::CurDir => {}
            std::path::Component::Normal(part) => clean.push(part),
            _ => {
                return Err(CoreError::InvalidPath(format!(
                    "Unsicherer Vorlagenpfad nicht erlaubt: '{trimmed}'"
                )));
            }
        }
    }
    if clean.as_os_str().is_empty() {
        return Ok(assets_dir.join("templates").join("universal.typ"));
    }

    let candidate = data_dir.join(&clean);
    if !candidate.is_file() {
        return Err(CoreError::InvalidPath(format!(
            "Vorlagendatei nicht gefunden: '{}'",
            candidate.display()
        )));
    }
    let canon_root = data_dir.canonicalize().map_err(|source| CoreError::Io {
        path: data_dir.to_path_buf(),
        source,
    })?;
    let canon_cand = candidate.canonicalize().map_err(|source| CoreError::Io {
        path: candidate.clone(),
        source,
    })?;
    if !canon_cand.starts_with(&canon_root) {
        return Err(CoreError::InvalidPath(format!(
            "Vorlagenpfad '{trimmed}' verlässt den Datenordner."
        )));
    }
    Ok(canon_cand)
}
