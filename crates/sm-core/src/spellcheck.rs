use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use spellbook::Dictionary;

/// Re-Export des geladenen Pure-Rust-Hunspell-Wörterbuchs (`spellbook`).
pub type SpellDictionary = Dictionary;

use crate::error::CoreError;
use crate::prosa_lexer::prose_spans;
use crate::resolver::{ResourceLayer, ResourceResolver};
use crate::vocabulary::ProjectVocabulary;

/// Metadaten eines lokal gefundenen Hunspell-Wörterbuchs (`.dic` + `.aff`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DictInfo {
    pub id: String,
    pub name: String,
    pub dic_path: String,
    pub aff_path: String,
    pub layer: ResourceLayer,
}

/// Einzelner Rechtschreibfehler mit exakten UTF-16-Offsets für CodeMirror 6.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpellIssue {
    pub word: String,
    pub from_utf16: usize,
    pub to_utf16: usize,
    pub line: usize,
    pub column: usize,
    pub suggestions: Vec<String>,
}

fn normalize_dict_id(stem: &str) -> String {
    let trimmed = stem.trim();
    if let Some(base) = trimmed.strip_suffix("_frami") {
        base.to_string()
    } else {
        trimmed.to_string()
    }
}

fn pretty_dict_name(id: &str) -> String {
    match id {
        "de_DE" => "Deutsch (Deutschland, de_DE)".to_string(),
        "de_AT" => "Deutsch (Österreich, de_AT)".to_string(),
        "de_CH" => "Deutsch (Schweiz, de_CH)".to_string(),
        "en_GB" => "Englisch (UK, en_GB)".to_string(),
        "en_US" => "Englisch (US, en_US)".to_string(),
        "fr_FR" => "Französisch (fr_FR)".to_string(),
        other => other.to_string(),
    }
}

fn scan_dir_for_dicts(dir: &Path, layer: ResourceLayer, out: &mut BTreeMap<String, DictInfo>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            scan_dir_for_dicts(&path, layer, out);
            continue;
        }
        if !path.extension().and_then(|s| s.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("dic")) {
            continue;
        }
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        let aff_path = path.with_extension("aff");
        if !aff_path.is_file() {
            continue;
        }
        let id = normalize_dict_id(stem);
        // Priorität: Project > User > Builtin — bereits gesetzte höhere Ebene nicht überschreiben.
        out.entry(id.clone()).or_insert_with(|| DictInfo {
            name: pretty_dict_name(&id),
            id,
            dic_path: path.to_string_lossy().into_owned(),
            aff_path: aff_path.to_string_lossy().into_owned(),
            layer,
        });
    }
}

/// Listet alle verfügbaren `.dic`/`.aff`-Wörterbuchpaare via `ResourceResolver` auf.
pub fn list_available_dictionaries(resolver: &ResourceResolver) -> Result<Vec<DictInfo>, CoreError> {
    let dirs = resolver.list_dirs("dicts")?;
    let mut found = BTreeMap::new();
    for (layer, dir) in dirs {
        scan_dir_for_dicts(&dir, layer, &mut found);
    }
    Ok(found.into_values().collect())
}

/// Liest eine Hunspell-Datei (`.dic` oder `.aff`) als UTF-8; fällt bei Latin-1/ISO-8859-1 sauber zurück.
pub fn read_hunspell_text(path: &Path) -> Result<String, CoreError> {
    let bytes = fs::read(path).map_err(|source| CoreError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    let text = match std::str::from_utf8(&bytes) {
        Ok(valid) => valid.to_string(),
        Err(_) => bytes.iter().map(|&b| b as char).collect(),
    };
    Ok(text.strip_prefix('\u{feff}').unwrap_or(&text).to_string())
}

/// Lädt das angeforderte Hunspell-Wörterbuch in `spellbook::Dictionary`.
pub fn load_dictionary(
    resolver: &ResourceResolver,
    lang_id: &str,
) -> Result<Option<(DictInfo, Dictionary)>, CoreError> {
    let dicts = list_available_dictionaries(resolver)?;
    let requested = lang_id.trim();
    let info = dicts
        .iter()
        .find(|d| d.id.eq_ignore_ascii_case(requested))
        .or_else(|| {
            let short = requested.split(['_', '-']).next().unwrap_or(requested);
            dicts.iter().find(|d| d.id.to_lowercase().starts_with(&short.to_lowercase()))
        })
        .cloned();

    let Some(info) = info else {
        return Ok(None);
    };

    let aff = read_hunspell_text(PathBuf::from(&info.aff_path).as_path())?;
    let dic = read_hunspell_text(PathBuf::from(&info.dic_path).as_path())?;
    let dict = Dictionary::new(&aff, &dic).map_err(|err| {
        CoreError::InvalidPath(format!(
            "Wörterbuch '{}' konnte nicht geladen werden: {err}",
            info.id
        ))
    })?;
    Ok(Some((info, dict)))
}

fn is_word_char(ch: char) -> bool {
    ch.is_alphabetic()
}

fn is_internal_joiner(ch: char) -> bool {
    matches!(ch, '-' | '\'' | '’')
}

fn check_word_or_hyphenated(dict: &Dictionary, vocab: &ProjectVocabulary, word: &str) -> bool {
    if vocab.contains(word) || dict.check(word) {
        return true;
    }
    if word.contains('-') {
        let parts: Vec<&str> = word.split('-').filter(|p| !p.is_empty()).collect();
        if parts.len() >= 2 && parts.iter().all(|p| vocab.contains(p) || dict.check(p)) {
            return true;
        }
    }
    false
}

/// Liefert Korrekturvorschläge für ein einzelnes Wort (max. `max_suggestions`).
pub fn suggest_word(dict: &Dictionary, word: &str, max_suggestions: usize) -> Vec<String> {
    let mut out = Vec::new();
    dict.suggest(word, &mut out);
    out.truncate(max_suggestions);
    out
}

/// Berechnet eine Byte-Offset → UTF-16-Code-Unit-Hilfsstruktur sowie Zeilenanfänge.
struct TextOffsets {
    line_starts: Vec<usize>,
    utf16_at_byte: Vec<usize>,
}

impl TextOffsets {
    fn new(text: &str) -> Self {
        let mut line_starts = vec![0usize];
        let mut utf16_at_byte = vec![0usize; text.len() + 1];
        let mut utf16_pos = 0usize;
        for (byte_idx, ch) in text.char_indices() {
            utf16_at_byte[byte_idx] = utf16_pos;
            utf16_pos += ch.len_utf16();
            if ch == '\n' {
                line_starts.push(byte_idx + 1);
            }
        }
        utf16_at_byte[text.len()] = utf16_pos;
        Self {
            line_starts,
            utf16_at_byte,
        }
    }

    fn utf16(&self, byte_idx: usize) -> usize {
        self.utf16_at_byte
            .get(byte_idx)
            .copied()
            .unwrap_or_else(|| *self.utf16_at_byte.last().unwrap_or(&0))
    }

    fn line_col(&self, byte_idx: usize) -> (usize, usize) {
        let line_idx = match self.line_starts.binary_search(&byte_idx) {
            Ok(i) => i,
            Err(i) => i.saturating_sub(1),
        };
        let line_start = self.line_starts[line_idx];
        let col = self.utf16(byte_idx).saturating_sub(self.utf16(line_start)) + 1;
        (line_idx + 1, col)
    }
}

fn is_url_or_email_or_cite(src: &str, start: usize, end: usize) -> bool {
    if start > 0 {
        let prev = src[..start].chars().next_back();
        if matches!(prev, Some('@' | '/')) {
            return true;
        }
        if start >= 4 && src[..start].ends_with("://") {
            return true;
        }
    }
    let slice = &src[start..end];
    if slice.eq_ignore_ascii_case("http")
        || slice.eq_ignore_ascii_case("https")
        || slice.eq_ignore_ascii_case("www")
    {
        let rest = &src[end..];
        if rest.starts_with("://") || rest.starts_with('.') {
            return true;
        }
    }
    // E-Mail-Kontext grob überspringen
    let after = &src[end..];
    if after.starts_with('@') {
        return true;
    }
    // Großgeschriebene Abkürzungen / reine Großbuchstaben (z. B. DIN, PDF, USA) überspringen
    if slice.chars().all(|c| c.is_uppercase()) && slice.chars().count() <= 6 {
        return true;
    }
    // Überspringe Label-Referenzen wie <eq:name>
    if start > 0 && src[..start].ends_with('<') && after.starts_with('>') {
        return true;
    }
    false
}

/// Prüft ausschließlich die Fließtext-Abschnitte (`prosa_lexer::prose_spans`) mit `spellbook`
/// und dem gemeinsamen `ProjectVocabulary`.
pub fn check_text_spelling(
    dict: &Dictionary,
    vocab: &ProjectVocabulary,
    text: &str,
    max_issues: usize,
) -> Vec<SpellIssue> {
    let spans = prose_spans(text);
    let offsets = TextOffsets::new(text);
    let mut suggestion_cache: HashMap<String, Vec<String>> = HashMap::new();
    let mut issues = Vec::new();

    for span in spans {
        let seg = &text[span.start..span.end];
        let mut iter = seg.char_indices().peekable();
        while let Some((rel_idx, ch)) = iter.next() {
            if !is_word_char(ch) {
                continue;
            }
            let word_rel_start = rel_idx;
            let mut word_rel_end = rel_idx + ch.len_utf8();

            while let Some(&(next_idx, next_ch)) = iter.peek() {
                if is_word_char(next_ch) {
                    word_rel_end = next_idx + next_ch.len_utf8();
                    iter.next();
                } else if is_internal_joiner(next_ch) {
                    // Joiner nur übernehmen, wenn direkt danach wieder ein Buchstabe folgt.
                    let after_joiner = next_idx + next_ch.len_utf8();
                    if let Some(following) = seg[after_joiner..].chars().next() {
                        if is_word_char(following) {
                            word_rel_end = after_joiner;
                            iter.next();
                            continue;
                        }
                    }
                    break;
                } else {
                    break;
                }
            }

            let abs_start = span.start + word_rel_start;
            let abs_end = span.start + word_rel_end;
            let word = &text[abs_start..abs_end];

            if word.chars().count() < 2 {
                continue;
            }
            if is_url_or_email_or_cite(text, abs_start, abs_end) {
                continue;
            }
            if check_word_or_hyphenated(dict, vocab, word) {
                continue;
            }

            let (line, column) = offsets.line_col(abs_start);
            let suggestions = suggestion_cache
                .entry(word.to_string())
                .or_insert_with(|| suggest_word(dict, word, 6))
                .clone();

            issues.push(SpellIssue {
                word: word.to_string(),
                from_utf16: offsets.utf16(abs_start),
                to_utf16: offsets.utf16(abs_end),
                line,
                column,
                suggestions,
            });

            if issues.len() >= max_issues {
                return issues;
            }
        }
    }

    issues
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_dict() -> Dictionary {
        let aff = "SET UTF-8\nTRY esianrtolcdugmphbyfvkwzESIANRTOLCDUGMPHBYFVKWZ\n";
        let dic = "6\nHaus\nBaum\nBuch\nschreiben\nWelt\nGarten\n";
        Dictionary::new(aff, dic).unwrap()
    }

    #[test]
    fn spellcheck_skips_typst_calls_and_code_and_respects_vocab() {
        let dict = test_dict();
        let vocab = ProjectVocabulary::from_lists(["Dessau"], []);
        let src = r#"= Haus
#bild("pfad/fehrler.png", breite: 50%)
`fehrlercode` // fehrlerkommentar
Haus in Dessau mit Fehrler @zitatkey.
"#;
        let issues = check_text_spelling(&dict, &vocab, src, 50);
        let words: Vec<&str> = issues.iter().map(|i| i.word.as_str()).collect();
        assert_eq!(words, vec!["in", "mit", "Fehrler"]);
        assert!(issues.iter().any(|i| i.word == "Fehrler"));
        let fehrler = issues.iter().find(|i| i.word == "Fehrler").unwrap();
        assert_eq!(fehrler.line, 4);
    }

    #[test]
    fn spellcheck_utf16_offsets_handle_umlauts() {
        let dict = test_dict();
        let vocab = ProjectVocabulary::default();
        let src = "Übung Fehrler";
        let issues = check_text_spelling(&dict, &vocab, src, 50);
        let fehrler = issues.iter().find(|i| i.word == "Fehrler").unwrap();
        let utf16: Vec<u16> = src.encode_utf16().collect();
        let sliced = String::from_utf16(&utf16[fehrler.from_utf16..fehrler.to_utf16]).unwrap();
        assert_eq!(sliced, "Fehrler");
    }
}
