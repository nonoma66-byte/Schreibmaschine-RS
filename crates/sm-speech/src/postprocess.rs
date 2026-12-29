use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::sync::OnceLock;

use regex::Regex;

pub const DIKTAT_ERSETZUNGEN_FILE: &str = "diktat_ersetzungen.toml";

#[derive(Debug, Clone)]
pub struct PostProcessOptions {
    pub enable_commands: bool,
    pub quote_style: String,
    pub replacements: BTreeMap<String, String>,
}

impl Default for PostProcessOptions {
    fn default() -> Self {
        Self {
            enable_commands: true,
            quote_style: "de-standard".to_string(),
            replacements: BTreeMap::new(),
        }
    }
}

fn quote_pair_for_style(style: &str) -> (&'static str, &'static str) {
    match style.trim().to_ascii_lowercase().as_str() {
        "de-guillemets" => ("»", "«"),
        "ch-guillemets" => ("«", "»"),
        "en" => ("“", "”"),
        "fr" => ("«\u{202f}", "\u{202f}»"),
        _ => ("„", "“"),
    }
}

/// Lädt optional `<projekt>/diktat_ersetzungen.toml` (flache `key = "wert"`-Tabelle oder `[ersetzungen]`).
pub fn load_project_replacements(project_dir: &Path) -> BTreeMap<String, String> {
    let path = project_dir.join(DIKTAT_ERSETZUNGEN_FILE);
    if !path.is_file() {
        return BTreeMap::new();
    }
    let Ok(raw) = fs::read_to_string(&path) else {
        return BTreeMap::new();
    };
    let clean = raw.strip_prefix('\u{feff}').unwrap_or(&raw);
    let Ok(value) = toml::from_str::<toml::Value>(clean) else {
        return BTreeMap::new();
    };

    let mut map = BTreeMap::new();
    if let Some(table) = value.as_table() {
        for (k, v) in table {
            if let Some(s) = v.as_str() {
                if !k.trim().is_empty() {
                    map.insert(k.trim().to_string(), s.to_string());
                }
            } else if k == "ersetzungen" {
                if let Some(sub) = v.as_table() {
                    for (sk, sv) in sub {
                        if let Some(ss) = sv.as_str() {
                            if !sk.trim().is_empty() {
                                map.insert(sk.trim().to_string(), ss.to_string());
                            }
                        }
                    }
                }
            }
        }
    }
    map
}

/// Entfernt offensichtliche Stör-Wiederholungen (> 4× dasselbe kurze Token/Silbe direkt hintereinander).
pub fn filter_repetitions(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    if words.len() <= 4 {
        return text.trim().to_string();
    }
    let norm = |w: &str| {
        w.trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase()
    };

    let mut out: Vec<&str> = Vec::with_capacity(words.len());
    let mut run_len = 0usize;
    let mut last_norm = String::new();

    for &w in &words {
        let cur = norm(w);
        if !cur.is_empty() && cur.chars().count() <= 6 && cur == last_norm {
            run_len += 1;
            if run_len > 4 {
                continue;
            }
        } else {
            last_norm = cur;
            run_len = 1;
        }
        out.push(w);
    }

    // Falls das Ergebnis nur aus einer einzigen wiederholten Störsilbe besteht, verwerfen
    let unique_count = {
        let mut set = std::collections::HashSet::new();
        for &w in &out {
            let n = norm(w);
            if !n.is_empty() {
                set.insert(n);
            }
        }
        set.len()
    };
    if out.len() >= 4 && unique_count == 1 && norm(out[0]).chars().count() <= 4 {
        return String::new();
    }

    out.join(" ")
}

fn apply_spoken_commands(input: &str, quote_style: &str) -> String {
    let (q_open, q_close) = quote_pair_for_style(quote_style);

    static CMD_PAR: OnceLock<Regex> = OnceLock::new();
    static CMD_NL: OnceLock<Regex> = OnceLock::new();
    static CMD_QOPEN: OnceLock<Regex> = OnceLock::new();
    static CMD_QCLOSE: OnceLock<Regex> = OnceLock::new();
    static CMD_DASH: OnceLock<Regex> = OnceLock::new();
    static CMD_COLON: OnceLock<Regex> = OnceLock::new();
    static CMD_QMARK: OnceLock<Regex> = OnceLock::new();
    static CMD_EXCL: OnceLock<Regex> = OnceLock::new();
    static SPACE_BEFORE_PUNCT: OnceLock<Regex> = OnceLock::new();

    let mut out = input.to_string();
    out = CMD_PAR
        .get_or_init(|| Regex::new(r"(?i)\s*\bneuer absatz\b[.,]?\s*").unwrap())
        .replace_all(&out, "\n\n")
        .into_owned();
    out = CMD_NL
        .get_or_init(|| Regex::new(r"(?i)\s*\bneue zeile\b[.,]?\s*").unwrap())
        .replace_all(&out, "\n")
        .into_owned();
    out = CMD_QOPEN
        .get_or_init(|| Regex::new(r"(?i)\bzitat auf\b[.,]?\s*").unwrap())
        .replace_all(&out, q_open)
        .into_owned();
    out = CMD_QCLOSE
        .get_or_init(|| Regex::new(r"(?i)\s*\bzitat zu\b[.,]?").unwrap())
        .replace_all(&out, q_close)
        .into_owned();
    out = CMD_DASH
        .get_or_init(|| Regex::new(r"(?i)\s*\bgedankenstrich\b[.,]?\s*").unwrap())
        .replace_all(&out, " – ")
        .into_owned();
    out = CMD_COLON
        .get_or_init(|| Regex::new(r"(?i)\s*\bdoppelpunkt\b[.,]?").unwrap())
        .replace_all(&out, ":")
        .into_owned();
    out = CMD_QMARK
        .get_or_init(|| Regex::new(r"(?i)\s*\bfragezeichen\b[.,]?").unwrap())
        .replace_all(&out, "?")
        .into_owned();
    out = CMD_EXCL
        .get_or_init(|| Regex::new(r"(?i)\s*\bausrufezeichen\b[.,]?").unwrap())
        .replace_all(&out, "!")
        .into_owned();

    // Leerzeichen vor Satzzeichen glätten (Zeilenumbrüche erhalten)
    out = SPACE_BEFORE_PUNCT
        .get_or_init(|| Regex::new(r"[ \t]+([.,:;!?])").unwrap())
        .replace_all(&out, "$1")
        .into_owned();

    out.trim().to_string()
}

/// Führt den lokalen <1-ms-Post-Processor aus: Wiederholungs-Schutz, Diktier-Kommandos & `diktat_ersetzungen.toml`.
pub fn postprocess_transcript(raw: &str, opts: &PostProcessOptions) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }

    let mut out = filter_repetitions(trimmed);
    if out.is_empty() {
        return String::new();
    }

    if opts.enable_commands {
        out = apply_spoken_commands(&out, &opts.quote_style);
    }

    // Projektbezogene Eigennamen-Ersetzungen (längste Begriffe zuerst)
    if !opts.replacements.is_empty() {
        let mut pairs: Vec<(&String, &String)> = opts.replacements.iter().collect();
        pairs.sort_by(|a, b| b.0.len().cmp(&a.0.len()));
        for (needle, replacement) in pairs {
            if needle.is_empty() {
                continue;
            }
            let pattern = format!(r"(?i){}", regex::escape(needle));
            if let Ok(re) = Regex::new(&pattern) {
                out = re.replace_all(&out, replacement.as_str()).into_owned();
            }
        }
    }

    out.trim().to_string()
}
