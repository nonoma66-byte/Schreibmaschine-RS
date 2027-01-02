use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use citationberg::{FontStyle, FontVariant, FontWeight, IndependentStyle, LocaleCode, Style, VerticalAlign};
use hayagriva::archive::{locales as hayagriva_locales, ArchivedStyle};
use hayagriva::citationberg;
use hayagriva::io::from_yaml_str;
use hayagriva::{
    BibliographyDriver, BibliographyRequest, CitationItem, CitationRequest, ElemChild,
    ElemChildren, Library,
};
use regex::Regex;
use serde::Serialize;

use crate::document::read_manuscript;
use crate::error::CoreError;
use crate::project::{BookAuthor, BookBlock, LoadedProject};
use crate::prosa_lexer::{lex_prosa_typst, prose_spans, SpanKind};
use crate::resolver::ResourceResolver;

pub const HYPHENATION_FILE_NAME: &str = "trennung.txt";
pub const STAGED_BIB_DIR: &str = "__sm_bib__";
pub const FRONTMATTER_BLOCK_TYPES: &[&str] = &[
    "schmutztitel",
    "titel",
    "impressum",
    "inhalt",
    "infobox",
    "autoren",
];

fn is_frontmatter_type(block_type: &str) -> bool {
    FRONTMATTER_BLOCK_TYPES.contains(&block_type)
}

/// Erzeugt einen sauberen Stapel-Dateinamen wie `01_mueller.pdf`.
pub fn sanitize_batch_filename(index: usize, title: &str, file: Option<&str>, ext: &str) -> String {
    let base_raw = file
        .and_then(|f| Path::new(f).file_stem())
        .and_then(|s| s.to_str())
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(title);
    let mut slug = String::new();
    let mut last_us = false;
    for ch in base_raw.trim().chars() {
        let mapped = match ch {
            'ä' | 'Ä' => Some("ae"),
            'ö' | 'Ö' => Some("oe"),
            'ü' | 'Ü' => Some("ue"),
            'ß' => Some("ss"),
            c if c.is_ascii_alphanumeric() => {
                slug.push(c.to_ascii_lowercase());
                last_us = false;
                None
            }
            _ => {
                if !slug.is_empty() && !last_us {
                    slug.push('_');
                    last_us = true;
                }
                None
            }
        };
        if let Some(m) = mapped {
            slug.push_str(m);
            last_us = false;
        }
    }
    let clean_slug = slug.trim_matches('_');
    let clean_slug = if clean_slug.is_empty() {
        "kapitel"
    } else {
        clean_slug
    };
    let clean_ext = ext.trim_start_matches('.');
    // Wenn der Dateistamm bereits mit Ziffern beginnt (z. B. `01_kapitel`), nicht doppelt nummerieren
    let has_leading_digits = clean_slug
        .split('_')
        .next()
        .is_some_and(|first| !first.is_empty() && first.bytes().all(|b| b.is_ascii_digit()));
    if has_leading_digits {
        format!("{clean_slug}.{clean_ext}")
    } else {
        format!("{:02}_{clean_slug}.{clean_ext}", index + 1)
    }
}

/// Ein deduplizierter, alphabetisch sortierter Eintrag für das automatische Autorenverzeichnis.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct AuthorIndexEntry {
    pub name: String,
    pub sort_key: String,
    pub orte: Vec<String>,
    pub anchors: Vec<String>,
}

/// Ein aufgelöster Zettel-Eintrag für `type = "taxo_verzeichnis"` in `universal.typ` (Spec 014).
#[derive(Debug, Clone, Serialize)]
pub struct TaxoDirectoryEntry {
    pub id: String,
    pub title: String,
    pub category: String,
    pub parent: String,
    pub depth: usize,
    pub date: String,
    pub synonyms: Vec<String>,
    pub tags: Vec<String>,
    pub fields: Vec<(String, String)>,
    pub body: String,
    pub portrait: Option<String>,
}

/// Laufzeit-Baustein im JSON-Bauplan für `universal.typ` (`sys.inputs.book_plan`).
#[derive(Debug, Clone, Serialize)]
pub struct BookPlanBlock {
    #[serde(rename = "type")]
    pub block_type: String,
    #[serde(rename = "break")]
    pub page_break: String,
    pub numbering: String,
    pub reset_page: bool,
    pub orientation: Option<String>,
    pub path: Option<String>,
    pub bib_path: Option<String>,
    pub anchor: Option<String>,
    pub title: String,
    pub subtitle: String,
    pub section: String,
    pub header_style: String,
    pub status: String,
    pub authors: Vec<BookAuthor>,
    pub id: String,
    pub layout: String,
    pub show_portrait: bool,
    pub taxo_entries: Vec<TaxoDirectoryEntry>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub glossary_entries: Vec<crate::apparatus::GlossaryEntry>,
    pub columns: Option<u8>,
    pub column_gutter: Option<String>,
    pub source_file: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct BookPlanBibliography {
    pub file: String,
    pub csl: String,
    pub mode: String,
    pub has_visible_block: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct BookPlanPayload {
    pub blocks: Vec<BookPlanBlock>,
    pub authors_index: Vec<AuthorIndexEntry>,
    pub bibliography: BookPlanBibliography,
}

#[derive(Debug, Clone)]
pub struct PreparedBookExport {
    pub staged_files: Vec<(String, String)>,
    pub extra_assets: HashMap<String, Vec<u8>>,
    pub book_plan_json: String,
    pub warnings: Vec<String>,
}

/// DIN-5007-1-Sortierschlüssel (`ä→a`, `ö→o`, `ü→u`, `ß→ss`).
pub fn german_sort_key(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.trim().chars() {
        for lc in ch.to_lowercase() {
            match lc {
                'ä' | 'à' | 'á' | 'â' | 'ã' | 'å' => out.push('a'),
                'ö' | 'ò' | 'ó' | 'ô' | 'õ' => out.push('o'),
                'ü' | 'ù' | 'ú' | 'û' => out.push('u'),
                'ß' => out.push_str("ss"),
                'é' | 'è' | 'ê' | 'ë' => out.push('e'),
                'í' | 'ì' | 'î' | 'ï' => out.push('i'),
                'ç' => out.push('c'),
                'ñ' => out.push('n'),
                c => out.push(c),
            }
        }
    }
    out
}

fn is_academic_title(token: &str) -> bool {
    let clean = token.trim_end_matches('.');
    let lower = clean.to_lowercase();
    matches!(
        lower.as_str(),
        "dr" | "prof" | "pd" | "h.c" | "hc" | "mult" | "rer" | "nat" | "phil" | "med" | "jur"
            | "ing" | "habil" | "univ" | "mag" | "dipl" | "b.a" | "m.a" | "ph.d"
    ) || lower.starts_with("dipl.-")
        || lower.starts_with("dr.-")
        || lower.starts_with("prof.-")
}

/// Leitet einen Sortierschlüssel nach Nachname ab (vorrangig `author.sort`).
pub fn derive_author_sort_key(author: &BookAuthor) -> String {
    let explicit = author.sort.trim();
    if !explicit.is_empty() {
        return german_sort_key(explicit);
    }
    let name = author.name.trim();
    if name.contains(',') {
        return german_sort_key(name);
    }
    let parts: Vec<&str> = name
        .split_whitespace()
        .filter(|t| !is_academic_title(t))
        .collect();
    if parts.is_empty() {
        return german_sort_key(name);
    }
    if parts.len() == 1 {
        return german_sort_key(parts[0]);
    }
    let last = parts[parts.len() - 1];
    let first = parts[..parts.len() - 1].join(" ");
    german_sort_key(&format!("{last}, {first}"))
}

/// Sammelt, dedupliziert und sortiert alle Autoren aus aktiven `chapter`-Blöcken.
pub fn build_authors_index(book: &[BookBlock]) -> Vec<AuthorIndexEntry> {
    let mut by_key: HashMap<String, AuthorIndexEntry> = HashMap::new();

    for (idx, blk) in book.iter().enumerate() {
        if !blk.include_in_export || blk.block_type != "chapter" {
            continue;
        }
        let anchor = format!("sm-ch-{idx}");
        for author in &blk.authors {
            let clean_name = author.name.trim();
            if clean_name.is_empty() {
                continue;
            }
            let norm = german_sort_key(clean_name);
            let entry = by_key.entry(norm).or_insert_with(|| AuthorIndexEntry {
                name: clean_name.to_string(),
                sort_key: derive_author_sort_key(author),
                orte: Vec::new(),
                anchors: Vec::new(),
            });
            // Wenn ein späterer Eintrag einen expliziten Sortierschlüssel hat, bevorzugen
            if !author.sort.trim().is_empty() {
                entry.sort_key = german_sort_key(&author.sort);
            }
            let ort = author.ort.trim();
            if !ort.is_empty() && !entry.orte.iter().any(|o| o.eq_ignore_ascii_case(ort)) {
                entry.orte.push(ort.to_string());
            }
            if !entry.anchors.contains(&anchor) {
                entry.anchors.push(anchor.clone());
            }
        }
    }

    let mut entries: Vec<AuthorIndexEntry> = by_key.into_values().collect();
    entries.sort_by(|a, b| a.sort_key.cmp(&b.sort_key).then_with(|| a.name.cmp(&b.name)));
    entries
}

/// Lädt projektspezifische Silbentrennungs-Ausnahmen aus `trennung.txt`.
/// Unterstützte Trennmarker: `-?`, `\u{00AD}` (Soft Hyphen), `|` und `·`.
pub fn load_hyphenation_exceptions(project_root: &Path) -> Result<Vec<(String, String)>, CoreError> {
    let path = project_root.join(HYPHENATION_FILE_NAME);
    if !path.is_file() {
        return Ok(Vec::new());
    }
    let raw = fs::read_to_string(&path).map_err(|source| CoreError::Io { path, source })?;
    let mut out = Vec::new();
    for line in raw.strip_prefix('\u{feff}').unwrap_or(&raw).lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with("//") {
            continue;
        }
        let typst_word = trimmed
            .replace('\u{00AD}', "-?")
            .replace('|', "-?")
            .replace('·', "-?");
        let plain = typst_word.replace("-?", "");
        if plain.is_empty() || !typst_word.contains("-?") {
            continue;
        }
        out.push((plain, typst_word));
    }
    // Längste Wörter zuerst ersetzen, um Teilwort-Kollisionen zu vermeiden
    out.sort_by(|a, b| b.0.chars().count().cmp(&a.0.chars().count()));
    Ok(out)
}

fn match_leading_case(orig: &str, replacement: &str) -> String {
    let Some(orig_first) = orig.chars().next() else {
        return replacement.to_string();
    };
    let Some(rep_first) = replacement.chars().next() else {
        return replacement.to_string();
    };
    if orig_first.is_uppercase() && rep_first.is_lowercase() {
        let mut s: String = rep_first.to_uppercase().collect();
        s.push_str(&replacement[rep_first.len_utf8()..]);
        s
    } else if orig_first.is_lowercase() && rep_first.is_uppercase() {
        let mut s: String = rep_first.to_lowercase().collect();
        s.push_str(&replacement[rep_first.len_utf8()..]);
        s
    } else {
        replacement.to_string()
    }
}

fn is_word_char(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '_'
}

fn replace_words_in_prose(segment: &str, map: &HashMap<String, String>) -> String {
    let mut out = String::with_capacity(segment.len());
    let mut chars = segment.char_indices().peekable();
    while let Some((start, ch)) = chars.next() {
        if is_word_char(ch) {
            let mut end = start + ch.len_utf8();
            while let Some(&(next_i, next_ch)) = chars.peek() {
                if is_word_char(next_ch) {
                    end = next_i + next_ch.len_utf8();
                    chars.next();
                } else {
                    break;
                }
            }
            let word = &segment[start..end];
            if let Some(rep) = map.get(&word.to_lowercase()) {
                out.push_str(&match_leading_case(word, rep));
            } else {
                out.push_str(word);
            }
        } else {
            out.push(ch);
        }
    }
    out
}

/// Wendet Silbentrennungs-Ausnahmen ausschließlich auf `SpanKind::Prose`-Abschnitte an.
pub fn apply_hyphenation_exceptions(src: &str, exceptions: &[(String, String)]) -> String {
    if exceptions.is_empty() || src.is_empty() {
        return src.to_string();
    }
    let map: HashMap<String, String> = exceptions
        .iter()
        .map(|(plain, rep)| (plain.to_lowercase(), rep.clone()))
        .collect();
    let spans = prose_spans(src);
    if spans.is_empty() {
        return src.to_string();
    }
    let mut out = String::with_capacity(src.len() + 32);
    let mut cursor = 0usize;
    for sp in spans {
        if sp.start > cursor {
            out.push_str(&src[cursor..sp.start]);
        }
        out.push_str(&replace_words_in_prose(&src[sp.start..sp.end], &map));
        cursor = sp.end;
    }
    if cursor < src.len() {
        out.push_str(&src[cursor..]);
    }
    out
}

/// Lädt eine BibLaTeX- (`.bib`) oder Hayagriva-YAML-Bibliothek (`.yml` / `.yaml`).
pub fn load_bib_library(bib_path: &Path) -> Result<Library, CoreError> {
    let raw = fs::read_to_string(bib_path).map_err(|source| CoreError::Io {
        path: bib_path.to_path_buf(),
        source,
    })?;
    let clean = raw.strip_prefix('\u{feff}').unwrap_or(&raw);
    let ext = bib_path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if ext == "yml" || ext == "yaml" {
        from_yaml_str(clean).map_err(|e| CoreError::InvalidPath(format!("YAML-Literaturfehler: {e}")))
    } else {
        crate::bib::parse_bib_library_enriched(clean)
    }
}

/// Extrahiert alle zitierten Schlüssel (`@key` und `#cite(<key>)`), die in `library` existieren.
pub fn extract_cited_keys(src: &str, library: &Library) -> Vec<String> {
    let at_re = Regex::new(r"@([A-Za-z0-9][A-Za-z0-9_:\-./]*)").expect("valid regex");
    let cite_re = Regex::new(r"#cite\(\s*<([A-Za-z0-9][A-Za-z0-9_:\-./]*)>").expect("valid regex");
    let mut seen = HashSet::new();
    let mut keys = Vec::new();

    for sp in lex_prosa_typst(src) {
        let slice = &src[sp.start..sp.end];
        match sp.kind {
            SpanKind::Prose => {
                for caps in at_re.captures_iter(slice) {
                    let k = caps[1].trim_end_matches(['.', ',', ';', ':']);
                    if library.get(k).is_some() && seen.insert(k.to_string()) {
                        keys.push(k.to_string());
                    }
                }
            }
            SpanKind::TypstCall => {
                for caps in cite_re.captures_iter(slice) {
                    let k = &caps[1];
                    if library.get(k).is_some() && seen.insert(k.to_string()) {
                        keys.push(k.to_string());
                    }
                }
            }
            _ => {}
        }
    }
    keys
}

fn fallback_archived_style(csl_name: &str) -> ArchivedStyle {
    let stem = csl_name
        .trim()
        .trim_end_matches(".csl")
        .to_ascii_lowercase();
    if let Some(found) = ArchivedStyle::by_name(&stem) {
        return found;
    }
    match stem.as_str() {
        "din-1505-2" | "din1505" | "historische-zeitschrift" => ArchivedStyle::DeutscheSprache,
        "apa" | "apa7" => ArchivedStyle::AmericanPsychologicalAssociation,
        "chicago" | "chicago-author-date" => ArchivedStyle::ChicagoAuthorDate,
        "chicago-notes" | "chicago-fullnotes" => ArchivedStyle::ChicagoNotes,
        "ieee" => ArchivedStyle::InstituteOfElectricalAndElectronicsEngineers,
        _ => ArchivedStyle::ChicagoAuthorDate,
    }
}

/// Ergänzt in der temporären Staging-Kopie einer `.csl`-Datei einen Platzhalter (`&#xE000;`)
/// als Fallback für `first-reference-note-number`, da Typst diesen Wert derzeit nicht an
/// hayagriva übergibt. `universal.typ` ersetzt `\u{E000}` per `query(selector(cite))`
/// durch die echte Fußnotennummer des Erstbelegs.
pub fn inject_first_note_number_fallback(csl_bytes: &[u8]) -> Vec<u8> {
    let Ok(xml) = std::str::from_utf8(csl_bytes) else {
        return csl_bytes.to_vec();
    };
    if !xml.contains("first-reference-note-number") {
        return csl_bytes.to_vec();
    }
    let re = Regex::new(r#"<text\b[^>]*variable="first-reference-note-number"[^>]*/>"#)
        .expect("valid regex");
    if !re.is_match(xml) {
        return csl_bytes.to_vec();
    }
    let replaced = re.replace_all(xml, |caps: &regex::Captures| {
        let orig = &caps[0];
        let fallback = orig.replace(
            r#"variable="first-reference-note-number""#,
            r#"value="&#xE000;""#,
        );
        format!(
            "<choose><if variable=\"first-reference-note-number\">{orig}</if><else>{fallback}</else></choose>"
        )
    });
    replaced.into_owned().into_bytes()
}

/// Löst eine CSL-Datei über Projektordner → `ResourceResolver` (Projekt / `<data_dir>/csl` / `assets/csl`)
/// auf und liefert den geparsten `IndependentStyle` (oder einen eingebauten `hayagriva`-Stil als Fallback).
pub fn resolve_csl_file_and_style(
    resolver: &ResourceResolver,
    project_root: Option<&Path>,
    csl_name: &str,
) -> Result<(Option<PathBuf>, IndependentStyle, String), CoreError> {
    let clean = csl_name.trim();
    let effective_name = if clean.is_empty() {
        "din-1505-2.csl"
    } else {
        clean
    };

    let mut found_path: Option<PathBuf> = None;
    if let Some(root) = project_root {
        let direct = root.join(effective_name);
        if direct.is_file() {
            found_path = Some(direct);
        }
    }
    if found_path.is_none() {
        if let Some(res) = resolver.resolve("csl", effective_name)? {
            if res.path.is_file() {
                found_path = Some(res.path);
            }
        }
    }

    if let Some(path) = found_path {
        let xml = fs::read_to_string(&path).map_err(|source| CoreError::Io {
            path: path.clone(),
            source,
        })?;
        match Style::from_xml(&xml) {
            Ok(Style::Independent(ind)) => {
                return Ok((Some(path), ind, effective_name.to_string()));
            }
            Ok(Style::Dependent(dep)) => {
                let parent_href = dep.parent_link.href.as_str();
                if let Some(archived) = ArchivedStyle::by_id(parent_href) {
                    if let Style::Independent(ind) = archived.get() {
                        return Ok((Some(path), ind, effective_name.to_string()));
                    }
                }
            }
            Err(_) => {}
        }
        let archived = fallback_archived_style(effective_name);
        if let Style::Independent(ind) = archived.get() {
            return Ok((Some(path), ind, archived.names().first().copied().unwrap_or("chicago-author-date").to_string()));
        }
    }

    let archived = fallback_archived_style(effective_name);
    let label = archived
        .names()
        .first()
        .copied()
        .unwrap_or("chicago-author-date")
        .to_string();
    match archived.get() {
        Style::Independent(ind) => Ok((None, ind, label)),
        Style::Dependent(_) => match ArchivedStyle::ChicagoAuthorDate.get() {
            Style::Independent(ind) => Ok((None, ind, "chicago-author-date".to_string())),
            Style::Dependent(_) => Err(CoreError::InvalidPath(
                "Kein nutzbarer CSL-Stil verfügbar.".to_string(),
            )),
        },
    }
}

/// Listet verfügbare `.csl`-Dateien aus allen Resolver-Ebenen sowie bekannte eingebaute Stile.
pub fn list_available_csl_styles(resolver: &ResourceResolver) -> Vec<String> {
    let mut set: Vec<String> = Vec::new();
    let mut push_unique = |name: String| {
        if !set.iter().any(|existing| existing.eq_ignore_ascii_case(&name)) {
            set.push(name);
        }
    };
    if let Ok(dirs) = resolver.list_dirs("csl") {
        for (_layer, dir) in dirs {
            if let Ok(rd) = fs::read_dir(dir) {
                for entry in rd.flatten() {
                    let p = entry.path();
                    if p.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("csl")) {
                        if let Some(name) = p.file_name().and_then(|n| n.to_str()) {
                            push_unique(name.to_string());
                        }
                    }
                }
            }
        }
    }
    for builtin in [
        "stadtarchiv.csl",
        "stadtarchiv_lang.csl",
        "din-1505-2.csl",
        "apa.csl",
        "chicago-author-date.csl",
        "historische-zeitschrift.csl",
        "deutsche-sprache.csl",
        "ieee.csl",
    ] {
        push_unique(builtin.to_string());
    }
    set
}

fn escape_typst_text(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\\' | '#' | '*' | '_' | '$' | '<' | '>' | '@' | '[' | ']' | '~' | '`' => {
                out.push('\\');
                out.push(ch);
            }
            _ => out.push(ch),
        }
    }
    out
}

fn escape_typst_string(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn elem_children_to_typst(children: &ElemChildren) -> String {
    let mut out = String::new();
    for ch in &children.0 {
        match ch {
            ElemChild::Text(formatted) => {
                let mut piece = escape_typst_text(&formatted.text);
                let fmt = formatted.formatting;
                if fmt.font_style == FontStyle::Italic {
                    piece = format!("#emph[{piece}]");
                }
                if fmt.font_weight == FontWeight::Bold {
                    piece = format!("#strong[{piece}]");
                }
                if fmt.font_variant == FontVariant::SmallCaps {
                    piece = format!("#smallcaps[{piece}]");
                }
                if fmt.vertical_align == VerticalAlign::Sup {
                    piece = format!("#super[{piece}]");
                } else if fmt.vertical_align == VerticalAlign::Sub {
                    piece = format!("#sub[{piece}]");
                }
                if fmt.text_decoration == citationberg::TextDecoration::Underline {
                    piece = format!("#underline[{piece}]");
                }
                out.push_str(&piece);
            }
            ElemChild::Elem(el) => {
                out.push_str(&elem_children_to_typst(&el.children));
            }
            ElemChild::Markup(m) => {
                out.push_str(&escape_typst_text(m));
            }
            ElemChild::Link { text, url } => {
                out.push_str(&format!(
                    "#link(\"{}\")[{}]",
                    escape_typst_string(url),
                    escape_typst_text(&text.text)
                ));
            }
            ElemChild::Transparent { .. } => {}
        }
    }
    out
}

/// Formatiert die zitierten Einträge eines Kapitels per `hayagriva` als Typst-Literaturblock.
pub fn render_chapter_bibliography_typst(
    library: &Library,
    cited_keys: &[String],
    style: &IndependentStyle,
    lang: &str,
    title: &str,
) -> Option<String> {
    if cited_keys.is_empty() {
        return None;
    }
    let locales = hayagriva_locales();
    let mut driver = BibliographyDriver::new();
    let mut any_added = false;
    for key in cited_keys {
        if let Some(entry) = library.get(key) {
            driver.citation(CitationRequest::from_items(
                vec![CitationItem::with_entry(entry)],
                style,
                &locales,
            ));
            any_added = true;
        }
    }
    if !any_added {
        return None;
    }
    let locale_code = if lang.trim().to_ascii_lowercase().starts_with("en") {
        Some(LocaleCode::en_us())
    } else {
        Some(LocaleCode("de-DE".to_string()))
    };
    let rendered = driver.finish(BibliographyRequest::new(style, locale_code, &locales));
    let bib = rendered.bibliography?;
    if bib.items.is_empty() {
        return None;
    }

    let mut entries_typst = Vec::with_capacity(bib.items.len());
    for item in &bib.items {
        let mut line = String::new();
        if let Some(ref first) = item.first_field {
            let first_children = ElemChildren(vec![first.clone()]);
            line.push_str(&elem_children_to_typst(&first_children));
            line.push(' ');
        }
        line.push_str(&elem_children_to_typst(&item.content));
        entries_typst.push(format!("[{}]", line.trim()));
    }

    let hanging = if bib.hanging_indent { "true" } else { "false" };
    let title_esc = escape_typst_text(title);
    Some(format!(
        "#_sm_chapter_bib(title: [{title_esc}], hanging: {hanging}, entries: (\n  {},\n))\n",
        entries_typst.join(",\n  ")
    ))
}

fn strip_duplicate_leading_heading(content: &str, title: &str) -> String {
    let target = title.trim();
    if target.is_empty() {
        return content.to_string();
    }
    let mut lines = content.split_inclusive('\n');
    let Some(first) = lines.next() else {
        return content.to_string();
    };
    let trimmed = first.trim();
    if let Some(rest) = trimmed.strip_prefix("= ") {
        if rest.trim() == target {
            let remainder: String = lines.collect();
            return remainder.trim_start_matches(['\r', '\n']).to_string();
        }
    }
    content.to_string()
}

fn normalize_staged_rel(rel: &str) -> String {
    let clean = rel.trim().replace('\\', "/");
    format!("/{}", clean.trim_start_matches('/'))
}

fn collect_taxo_directory_entries(
    loaded: &LoadedProject,
    blk: &BookBlock,
    extra_assets: &mut HashMap<String, Vec<u8>>,
) -> Vec<TaxoDirectoryEntry> {
    let Ok((_profile, all_cards)) = crate::taxo::list_taxo_cards(&loaded.root_dir) else {
        return Vec::new();
    };
    if all_cards.is_empty() {
        return Vec::new();
    }

    // Lookup für Parent-Unterbaum-Filter (`filter_parent`)
    let parent_map: HashMap<String, Option<String>> = all_cards
        .iter()
        .map(|c| {
            let p = c
                .parent
                .as_deref()
                .map(|s| s.trim().to_ascii_lowercase())
                .filter(|s| !s.is_empty());
            (c.id.to_ascii_lowercase(), p)
        })
        .collect();
    let title_to_id: HashMap<String, String> = all_cards
        .iter()
        .map(|c| (c.title.trim().to_ascii_lowercase(), c.id.to_ascii_lowercase()))
        .collect();

    let resolve_parent_key = |card: &crate::taxo::TaxoCard| -> Option<String> {
        let raw = card.parent.as_deref()?.trim().to_ascii_lowercase();
        if raw.is_empty() {
            return None;
        }
        if parent_map.contains_key(&raw) {
            Some(raw)
        } else {
            title_to_id.get(&raw).cloned().or(Some(raw))
        }
    };

    let cat_filter = blk.filter_category.trim().to_ascii_lowercase();
    let tag_filter = blk.filter_tag.trim().to_ascii_lowercase();
    let parent_filter = blk.filter_parent.trim().to_ascii_lowercase();

    let is_in_subtree = |card: &crate::taxo::TaxoCard| -> bool {
        if parent_filter.is_empty() {
            return true;
        }
        let target = title_to_id
            .get(&parent_filter)
            .cloned()
            .unwrap_or_else(|| parent_filter.clone());
        let mut cur = card.id.to_ascii_lowercase();
        let mut seen = HashSet::new();
        while seen.insert(cur.clone()) {
            if cur == target {
                return true;
            }
            if let Some(Some(p_raw)) = parent_map.get(&cur) {
                cur = title_to_id.get(p_raw).cloned().unwrap_or_else(|| p_raw.clone());
            } else {
                break;
            }
        }
        false
    };

    let mut filtered: Vec<&crate::taxo::TaxoCard> = all_cards
        .iter()
        .filter(|c| {
            if !cat_filter.is_empty() && !c.category.eq_ignore_ascii_case(&cat_filter) {
                return false;
            }
            if !tag_filter.is_empty() && !c.tags.iter().any(|t| t.eq_ignore_ascii_case(&tag_filter))
            {
                return false;
            }
            is_in_subtree(c)
        })
        .collect();

    let sort_mode = blk.sort.as_deref().unwrap_or("alpha").to_ascii_lowercase();
    let mut ordered_with_depth: Vec<(&crate::taxo::TaxoCard, usize)> = Vec::new();

    if sort_mode == "tree" {
        let included_ids: HashSet<String> = filtered
            .iter()
            .map(|c| c.id.to_ascii_lowercase())
            .collect();
        let mut children: HashMap<Option<String>, Vec<&crate::taxo::TaxoCard>> = HashMap::new();
        for c in &filtered {
            let pk = resolve_parent_key(c).filter(|p| included_ids.contains(p));
            children.entry(pk).or_default().push(*c);
        }
        for list in children.values_mut() {
            list.sort_by(|a, b| german_sort_key(&a.title).cmp(&german_sort_key(&b.title)));
        }
        let mut visited: HashSet<String> = HashSet::new();
        fn dfs<'a>(
            node: &'a crate::taxo::TaxoCard,
            depth: usize,
            children: &HashMap<Option<String>, Vec<&'a crate::taxo::TaxoCard>>,
            visited: &mut HashSet<String>,
            out: &mut Vec<(&'a crate::taxo::TaxoCard, usize)>,
        ) {
            if !visited.insert(node.id.to_ascii_lowercase()) {
                return;
            }
            out.push((node, depth));
            if let Some(kids) = children.get(&Some(node.id.to_ascii_lowercase())) {
                for kid in kids {
                    dfs(kid, depth + 1, children, visited, out);
                }
            }
        }
        if let Some(roots) = children.get(&None) {
            for r in roots {
                dfs(r, 0, &children, &mut visited, &mut ordered_with_depth);
            }
        }
        for c in filtered {
            if !visited.contains(&c.id.to_ascii_lowercase()) {
                dfs(c, 0, &children, &mut visited, &mut ordered_with_depth);
            }
        }
    } else if sort_mode == "chrono" {
        filtered.sort_by(|a, b| {
            let da = a.date.as_deref().unwrap_or("9999");
            let db = b.date.as_deref().unwrap_or("9999");
            da.cmp(db)
                .then_with(|| german_sort_key(&a.title).cmp(&german_sort_key(&b.title)))
        });
        ordered_with_depth = filtered.into_iter().map(|c| (c, 0)).collect();
    } else {
        filtered.sort_by(|a, b| german_sort_key(&a.title).cmp(&german_sort_key(&b.title)));
        ordered_with_depth = filtered.into_iter().map(|c| (c, 0)).collect();
    }

    let mut out = Vec::with_capacity(ordered_with_depth.len());
    for (card, depth) in ordered_with_depth {
        let mut fields = Vec::new();
        if !blk.fields.is_empty() {
            for fname in &blk.fields {
                if let Some(val) = card.fields.get(fname) {
                    if !val.trim().is_empty() {
                        fields.push((fname.clone(), val.clone()));
                    }
                }
            }
        } else {
            for (k, v) in &card.fields {
                if !matches!(
                    k.as_str(),
                    "title" | "category" | "parent" | "parents" | "synonyms" | "tags" | "date"
                ) && !v.trim().is_empty()
                {
                    fields.push((k.clone(), v.clone()));
                }
            }
        }

        let portrait = if blk.show_portrait {
            if let Some(ref rel) = card.portrait_rel {
                if let Ok(abs) = loaded.resolve_project_file(rel) {
                    if let Ok(bytes) = fs::read(&abs) {
                        if let Some(fname) = abs.file_name().and_then(|n| n.to_str()) {
                            let asset_rel = format!("__sm_taxo_media__/{fname}");
                            extra_assets.insert(asset_rel.clone(), bytes);
                            Some(format!("/{asset_rel}"))
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                } else {
                    None
                }
            } else {
                None
            }
        } else {
            None
        };

        out.push(TaxoDirectoryEntry {
            id: card.id.clone(),
            title: card.title.clone(),
            category: card.category.clone(),
            parent: card.parent.clone().unwrap_or_default(),
            depth,
            date: card.date.clone().unwrap_or_default(),
            synonyms: card.synonyms.clone(),
            tags: card.tags.clone(),
            fields,
            body: crate::taxo::taxo_body_to_plain(&card.body),
            portrait,
        });
    }
    out
}

/// Bereitet den gesamten Buch-Bauplan eines Projekts für `compile_staged` vor (inkl. Titelei).
pub fn prepare_book_export(
    loaded: &LoadedProject,
    resolver: &ResourceResolver,
    preprocessed_chapters: &HashMap<String, String>,
    effective_lang: &str,
) -> Result<PreparedBookExport, CoreError> {
    prepare_book_export_with_options(loaded, resolver, preprocessed_chapters, effective_lang, true)
}

/// Bereitet den Buch-Bauplan wahlweise mit oder ohne führende Titelei vor (Spec 017).
pub fn prepare_book_export_with_options(
    loaded: &LoadedProject,
    resolver: &ResourceResolver,
    preprocessed_chapters: &HashMap<String, String>,
    effective_lang: &str,
    include_frontmatter: bool,
) -> Result<PreparedBookExport, CoreError> {
    let effective_book = loaded.manifest.effective_book();
    let exceptions = load_hyphenation_exceptions(&loaded.root_dir)?;
    let mut warnings = Vec::new();
    let mut staged_files: Vec<(String, String)> = Vec::new();
    let mut extra_assets: HashMap<String, Vec<u8>> = HashMap::new();
    let mut staged_paths_seen: HashSet<String> = HashSet::new();

    // Literaturdatenbank & CSL auflösen (falls vorhanden)
    let bib_cfg = &loaded.manifest.bibliography;
    let bib_file_trimmed = bib_cfg.file.trim();
    let mut staged_bib_path = String::new();
    let mut bib_library: Option<Library> = None;
    if !bib_file_trimmed.is_empty() {
        if let Ok(abs_bib) = loaded.resolve_project_file(bib_file_trimmed) {
            if abs_bib.is_file() {
                match load_bib_library(&abs_bib) {
                    Ok(lib) => bib_library = Some(lib),
                    Err(e) => warnings.push(format!("Kapitel-Bibliografie übersprungen: {e}")),
                }
                let ext = abs_bib
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("bib")
                    .to_ascii_lowercase();
                let use_enriched_yaml = ext != "yml"
                    && ext != "yaml"
                    && bib_library
                        .as_ref()
                        .is_some_and(crate::bib::library_has_enriched_manuscripts);
                if use_enriched_yaml {
                    if let Some(ref lib) = bib_library {
                        if let Ok(yaml) = hayagriva::io::to_yaml_str(lib) {
                            let rel_bib = format!("{STAGED_BIB_DIR}/literatur.yml");
                            extra_assets.insert(rel_bib.clone(), yaml.into_bytes());
                            staged_bib_path = format!("/{rel_bib}");
                        }
                    }
                }
                if staged_bib_path.is_empty() {
                    match fs::read(&abs_bib) {
                        Ok(bytes) => {
                            let rel_bib = format!("{STAGED_BIB_DIR}/literatur.{ext}");
                            extra_assets.insert(rel_bib.clone(), bytes);
                            staged_bib_path = format!("/{rel_bib}");
                        }
                        Err(e) => warnings.push(format!("Bibliografie nicht lesbar: {e}")),
                    }
                }
            }
        }
    }

    let (csl_file_opt, parsed_style, style_label) =
        resolve_csl_file_and_style(resolver, Some(&loaded.root_dir), &bib_cfg.csl)?;
    let staged_csl_value = if let Some(ref csl_path) = csl_file_opt {
        let rel_csl = format!("{STAGED_BIB_DIR}/style.csl");
        let bytes = fs::read(csl_path).map_err(|source| CoreError::Io {
            path: csl_path.clone(),
            source,
        })?;
        extra_assets.insert(rel_csl.clone(), inject_first_note_number_fallback(&bytes));
        format!("/{rel_csl}")
    } else {
        style_label
    };

    let authors_index = build_authors_index(&effective_book);
    let mut has_visible_lit = false;
    let mut seen_first_chapter = false;
    let mut plan_blocks = Vec::new();

    for (idx, blk) in effective_book.iter().enumerate() {
        if !blk.include_in_export {
            continue;
        }
        if blk.block_type == "chapter" {
            seen_first_chapter = true;
        } else if !include_frontmatter && !seen_first_chapter && is_frontmatter_type(&blk.block_type) {
            continue;
        }
        if blk.block_type == "literatur" {
            has_visible_lit = true;
        }

        let mut staged_path: Option<String> = None;
        let mut bib_path_for_block: Option<String> = None;

        let needs_file = matches!(blk.block_type.as_str(), "chapter" | "impressum" | "infobox");
        if needs_file {
            if let Some(ref rel_file) = blk.file {
                let rel_clean = rel_file.trim().replace('\\', "/");
                if !rel_clean.is_empty() {
                    let raw_content = if let Some(pre) = preprocessed_chapters.get(&rel_clean) {
                        pre.clone()
                    } else {
                        let abs = loaded.resolve_project_file(&rel_clean)?;
                        if abs.is_file() {
                            read_manuscript(&abs)?
                        } else {
                            warnings.push(format!("Datei fehlt: {rel_clean}"));
                            String::new()
                        }
                    };

                    let header_style = blk.header_style.as_deref().unwrap_or("simple");
                    let adjusted = if blk.block_type == "chapter"
                        && matches!(header_style, "block" | "cover")
                    {
                        strip_duplicate_leading_heading(&raw_content, &blk.title)
                    } else {
                        raw_content.clone()
                    };
                    let hyphenated = apply_hyphenation_exceptions(&adjusted, &exceptions);
                    let with_recipes = sm_cooklang::stage_recipes_for_text(
                        &hyphenated,
                        &loaded.root_dir,
                        &mut extra_assets,
                        &mut warnings,
                    );

                    if staged_paths_seen.insert(rel_clean.clone()) {
                        staged_files.push((rel_clean.clone(), with_recipes));
                    }
                    staged_path = Some(normalize_staged_rel(&rel_clean));

                    // Kapitelweise CSL-Bibliografie via hayagriva
                    if blk.block_type == "chapter" {
                        let effective_bib_mode = match blk.bibliography.as_deref() {
                            Some("none") => "none",
                            Some("chapter") => "chapter",
                            _ => match bib_cfg.mode.as_str() {
                                "chapter" | "both" => "chapter",
                                _ => "none",
                            },
                        };
                        if effective_bib_mode == "chapter" {
                            if let Some(ref lib) = bib_library {
                                let cited = extract_cited_keys(&raw_content, lib);
                                if let Some(bib_typst) = render_chapter_bibliography_typst(
                                    lib,
                                    &cited,
                                    &parsed_style,
                                    effective_lang,
                                    "Literatur",
                                ) {
                                    let bib_rel = format!("{STAGED_BIB_DIR}/ch_{idx}_bib.typ");
                                    staged_files.push((bib_rel.clone(), bib_typst));
                                    bib_path_for_block = Some(format!("/{bib_rel}"));
                                }
                            }
                        }
                    }
                }
            }
        }

        let header_style = blk
            .header_style
            .clone()
            .unwrap_or_else(|| "simple".to_string());
        let taxo_entries = if blk.block_type == "taxo_verzeichnis" {
            collect_taxo_directory_entries(loaded, blk, &mut extra_assets)
        } else {
            Vec::new()
        };
        let glossary_entries = if blk.block_type == "glossar" {
            crate::apparatus::collect_public_glossary_for_export(&loaded.root_dir, false)
        } else if blk.block_type == "abkuerzungen" {
            crate::apparatus::collect_public_glossary_for_export(&loaded.root_dir, true)
        } else {
            Vec::new()
        };

        plan_blocks.push(BookPlanBlock {
            block_type: blk.block_type.clone(),
            page_break: blk.page_break.clone(),
            numbering: blk.numbering.clone(),
            reset_page: blk.reset_page,
            orientation: blk.orientation.clone(),
            path: staged_path,
            bib_path: bib_path_for_block,
            anchor: if blk.block_type == "chapter" {
                Some(format!("sm-ch-{idx}"))
            } else {
                None
            },
            title: blk.title.clone(),
            subtitle: blk.subtitle.clone(),
            section: blk.section.clone(),
            header_style,
            status: blk.status.clone(),
            authors: blk.authors.clone(),
            id: blk.id.clone().unwrap_or_default(),
            layout: blk.layout.clone().unwrap_or_else(|| "liste".to_string()),
            show_portrait: blk.show_portrait,
            taxo_entries,
            glossary_entries,
            columns: blk.columns,
            column_gutter: blk.column_gutter.clone(),
            source_file: blk.file.clone(),
        });
    }

    let payload = BookPlanPayload {
        blocks: plan_blocks,
        authors_index,
        bibliography: BookPlanBibliography {
            file: staged_bib_path,
            csl: staged_csl_value,
            mode: bib_cfg.mode.clone(),
            has_visible_block: has_visible_lit,
        },
    };
    let book_plan_json = serde_json::to_string(&payload)?;

    Ok(PreparedBookExport {
        staged_files,
        extra_assets,
        book_plan_json,
        warnings,
    })
}

/// Bereitet genau ein einzelnes Kapitel für die schnelle `F5`-Kapitelvorschau vor (Spec 016).
/// Übernimmt dabei Kopfstil, Autoren, Rubrik, Spalten und kapitelweise CSL-Literatur.
pub fn prepare_chapter_preview(
    loaded: &LoadedProject,
    resolver: &ResourceResolver,
    active_rel_file: &str,
    live_content: &str,
    effective_lang: &str,
) -> Result<PreparedBookExport, CoreError> {
    let target_norm = active_rel_file
        .trim()
        .replace('\\', "/")
        .trim_start_matches('/')
        .to_ascii_lowercase();

    let effective_book = loaded.manifest.effective_book();
    let Some((idx, blk)) = effective_book.iter().enumerate().find(|(_, b)| {
        b.block_type == "chapter"
            && b.file.as_deref().is_some_and(|f| {
                f.trim()
                    .replace('\\', "/")
                    .trim_start_matches('/')
                    .to_ascii_lowercase()
                    == target_norm
            })
    }) else {
        return Err(CoreError::InvalidPath(format!(
            "Kapitel '{active_rel_file}' nicht im Buch-Bauplan gefunden."
        )));
    };

    let rel_clean = blk
        .file
        .as_deref()
        .unwrap_or(active_rel_file)
        .trim()
        .replace('\\', "/");
    let exceptions = load_hyphenation_exceptions(&loaded.root_dir)?;
    let mut warnings = Vec::new();
    let mut staged_files: Vec<(String, String)> = Vec::new();
    let mut extra_assets: HashMap<String, Vec<u8>> = HashMap::new();

    // Literaturdatenbank & CSL auflösen (falls vorhanden)
    let bib_cfg = &loaded.manifest.bibliography;
    let bib_file_trimmed = bib_cfg.file.trim();
    let mut staged_bib_path = String::new();
    let mut bib_library: Option<Library> = None;
    if !bib_file_trimmed.is_empty() {
        if let Ok(abs_bib) = loaded.resolve_project_file(bib_file_trimmed) {
            if abs_bib.is_file() {
                match load_bib_library(&abs_bib) {
                    Ok(lib) => bib_library = Some(lib),
                    Err(e) => warnings.push(format!("Kapitel-Bibliografie übersprungen: {e}")),
                }
                let ext = abs_bib
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("bib")
                    .to_ascii_lowercase();
                let use_enriched_yaml = ext != "yml"
                    && ext != "yaml"
                    && bib_library
                        .as_ref()
                        .is_some_and(crate::bib::library_has_enriched_manuscripts);
                if use_enriched_yaml {
                    if let Some(ref lib) = bib_library {
                        if let Ok(yaml) = hayagriva::io::to_yaml_str(lib) {
                            let rel_bib = format!("{STAGED_BIB_DIR}/literatur.yml");
                            extra_assets.insert(rel_bib.clone(), yaml.into_bytes());
                            staged_bib_path = format!("/{rel_bib}");
                        }
                    }
                }
                if staged_bib_path.is_empty() {
                    if let Ok(bytes) = fs::read(&abs_bib) {
                        let rel_bib = format!("{STAGED_BIB_DIR}/literatur.{ext}");
                        extra_assets.insert(rel_bib.clone(), bytes);
                        staged_bib_path = format!("/{rel_bib}");
                    }
                }
            }
        }
    }

    let (csl_file_opt, parsed_style, style_label) =
        resolve_csl_file_and_style(resolver, Some(&loaded.root_dir), &bib_cfg.csl)?;
    let staged_csl_value = if let Some(ref csl_path) = csl_file_opt {
        let rel_csl = format!("{STAGED_BIB_DIR}/style.csl");
        let bytes = fs::read(csl_path).map_err(|source| CoreError::Io {
            path: csl_path.clone(),
            source,
        })?;
        extra_assets.insert(rel_csl.clone(), inject_first_note_number_fallback(&bytes));
        format!("/{rel_csl}")
    } else {
        style_label
    };

    let header_style = blk.header_style.as_deref().unwrap_or("simple");
    let adjusted = if matches!(header_style, "block" | "cover") {
        strip_duplicate_leading_heading(live_content, &blk.title)
    } else {
        live_content.to_string()
    };
    let hyphenated = apply_hyphenation_exceptions(&adjusted, &exceptions);
    let with_recipes = sm_cooklang::stage_recipes_for_text(
        &hyphenated,
        &loaded.root_dir,
        &mut extra_assets,
        &mut warnings,
    );
    staged_files.push((rel_clean.clone(), with_recipes));

    let mut bib_path_for_block: Option<String> = None;
    let effective_bib_mode = match blk.bibliography.as_deref() {
        Some("none") => "none",
        Some("chapter") => "chapter",
        _ => match bib_cfg.mode.as_str() {
            "chapter" | "both" => "chapter",
            _ => "none",
        },
    };
    if effective_bib_mode == "chapter" {
        if let Some(ref lib) = bib_library {
            let cited = extract_cited_keys(live_content, lib);
            if let Some(bib_typst) = render_chapter_bibliography_typst(
                lib,
                &cited,
                &parsed_style,
                effective_lang,
                "Literatur",
            ) {
                let bib_rel = format!("{STAGED_BIB_DIR}/ch_{idx}_bib.typ");
                staged_files.push((bib_rel.clone(), bib_typst));
                bib_path_for_block = Some(format!("/{bib_rel}"));
            }
        }
    }

    let plan_block = BookPlanBlock {
        block_type: blk.block_type.clone(),
        page_break: "none".to_string(),
        numbering: blk.numbering.clone(),
        reset_page: false,
        orientation: blk.orientation.clone(),
        path: Some(normalize_staged_rel(&rel_clean)),
        bib_path: bib_path_for_block,
        anchor: Some(format!("sm-ch-{idx}")),
        title: blk.title.clone(),
        subtitle: blk.subtitle.clone(),
        section: blk.section.clone(),
        header_style: header_style.to_string(),
        status: blk.status.clone(),
        authors: blk.authors.clone(),
        id: blk.id.clone().unwrap_or_default(),
        layout: blk.layout.clone().unwrap_or_else(|| "liste".to_string()),
        show_portrait: blk.show_portrait,
        taxo_entries: Vec::new(),
        glossary_entries: Vec::new(),
        columns: blk.columns,
        column_gutter: blk.column_gutter.clone(),
        source_file: blk.file.clone(),
    };

    let payload = BookPlanPayload {
        blocks: vec![plan_block],
        authors_index: Vec::new(),
        bibliography: BookPlanBibliography {
            file: staged_bib_path,
            csl: staged_csl_value,
            mode: bib_cfg.mode.clone(),
            has_visible_block: false,
        },
    };
    let book_plan_json = serde_json::to_string(&payload)?;

    Ok(PreparedBookExport {
        staged_files,
        extra_assets,
        book_plan_json,
        warnings,
    })
}

/// Bereitet ein einzelnes Kapitel für den Export vor — wahlweise mit führender Titelei (Spec 017).
pub fn prepare_single_chapter_export(
    loaded: &LoadedProject,
    resolver: &ResourceResolver,
    active_rel_file: &str,
    live_content_opt: Option<&str>,
    effective_lang: &str,
    include_frontmatter: bool,
) -> Result<PreparedBookExport, CoreError> {
    if !include_frontmatter {
        let live_owned;
        let content = match live_content_opt {
            Some(c) => c,
            None => {
                let abs = loaded.resolve_project_file(active_rel_file)?;
                live_owned = read_manuscript(&abs)?;
                &live_owned
            }
        };
        return prepare_chapter_preview(loaded, resolver, active_rel_file, content, effective_lang);
    }

    let target_norm = active_rel_file
        .trim()
        .replace('\\', "/")
        .trim_start_matches('/')
        .to_ascii_lowercase();

    let mut cloned = loaded.clone();
    let mut seen_first_chapter = false;
    let mut found = false;
    let mut new_book = cloned.manifest.effective_book();
    for blk in &mut new_book {
        if blk.block_type == "chapter" {
            seen_first_chapter = true;
            let matches = blk.file.as_deref().is_some_and(|f| {
                f.trim()
                    .replace('\\', "/")
                    .trim_start_matches('/')
                    .to_ascii_lowercase()
                    == target_norm
            });
            blk.include_in_export = matches;
            if matches {
                found = true;
            }
        } else if !seen_first_chapter && is_frontmatter_type(&blk.block_type) {
            // Führende Titelei wie im Buch-Bauplan beibehalten
        } else {
            blk.include_in_export = false;
        }
    }
    if !found {
        return Err(CoreError::InvalidPath(format!(
            "Kapitel '{active_rel_file}' nicht im Buch-Bauplan gefunden."
        )));
    }
    cloned.manifest.book = new_book;

    let mut preprocessed = HashMap::new();
    if let Some(live) = live_content_opt {
        let rel_clean = active_rel_file
            .trim()
            .replace('\\', "/")
            .trim_start_matches('/')
            .to_string();
        preprocessed.insert(rel_clean, live.to_string());
    }
    prepare_book_export_with_options(&cloned, resolver, &preprocessed, effective_lang, true)
}
