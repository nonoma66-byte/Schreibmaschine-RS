use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

pub const SM_HEADER_PREFIX: &str = "// @sm ";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct DocHeaderConfig {
    pub preset: Option<String>,
    pub paper: Option<String>,
    pub margin: Option<String>,
    pub orientation: Option<String>,
    pub binding: Option<String>,
    pub font_size: Option<String>,
    pub quotes: Option<String>,
    pub extra: BTreeMap<String, String>,
}

/// Parst einen optionalen `// @sm key="value" ...`-Kopfkommentar in Zeile 1 einer `.typ`-Datei.
pub fn parse_sm_header(content: &str) -> Option<DocHeaderConfig> {
    let clean = content.strip_prefix('\u{feff}').unwrap_or(content);
    let first_line = clean.lines().next()?.trim_end_matches('\r');
    let rest = first_line.trim_start().strip_prefix("// @sm")?.trim();
    if rest.is_empty() {
        return Some(DocHeaderConfig::default());
    }

    let mut cfg = DocHeaderConfig::default();
    let chars: Vec<char> = rest.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        while i < chars.len() && chars[i].is_whitespace() {
            i += 1;
        }
        let key_start = i;
        while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_' || chars[i] == '-') {
            i += 1;
        }
        let key: String = chars[key_start..i].iter().collect();
        if key.is_empty() || i >= chars.len() || chars[i] != '=' {
            break;
        }
        i += 1; // '='
        if i >= chars.len() {
            break;
        }
        let value = if chars[i] == '"' || chars[i] == '\'' {
            let quote = chars[i];
            i += 1;
            let mut val = String::new();
            while i < chars.len() && chars[i] != quote {
                if chars[i] == '\\' && i + 1 < chars.len() {
                    i += 1;
                    match chars[i] {
                        'n' => val.push('\n'),
                        'r' => {}
                        't' => val.push('\t'),
                        '\\' => val.push('\\'),
                        '"' => val.push('"'),
                        '\'' => val.push('\''),
                        other => val.push(other),
                    }
                } else {
                    val.push(chars[i]);
                }
                i += 1;
            }
            if i < chars.len() {
                i += 1;
            }
            val
        } else {
            let vs = i;
            while i < chars.len() && !chars[i].is_whitespace() {
                i += 1;
            }
            chars[vs..i].iter().collect()
        };

        match key.as_str() {
            "preset" => cfg.preset = Some(value),
            "paper" => cfg.paper = Some(value),
            "margin" => cfg.margin = Some(value),
            "orientation" => cfg.orientation = Some(value),
            "binding" => cfg.binding = Some(value),
            "font_size" => cfg.font_size = Some(value),
            "quotes" => cfg.quotes = Some(value),
            _ => {
                cfg.extra.insert(key, value);
            }
        }
    }

    Some(cfg)
}

/// Escaped einen Wert für die einzeilige `// @sm key="..."`-Kopfzeile.
fn escape_header_value(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.trim().chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\r' => {}
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}

/// Serialisiert eine `DocHeaderConfig` als valide Typst-Kommentarzeile (`// @sm ...`).
pub fn format_sm_header(cfg: &DocHeaderConfig) -> String {
    let mut parts = Vec::new();
    let push_opt = |parts: &mut Vec<String>, key: &str, opt: &Option<String>| {
        if let Some(ref val) = opt {
            let clean = escape_header_value(val);
            if !clean.is_empty() {
                parts.push(format!("{key}=\"{clean}\""));
            }
        }
    };
    push_opt(&mut parts, "preset", &cfg.preset);
    push_opt(&mut parts, "paper", &cfg.paper);
    push_opt(&mut parts, "margin", &cfg.margin);
    push_opt(&mut parts, "orientation", &cfg.orientation);
    push_opt(&mut parts, "binding", &cfg.binding);
    push_opt(&mut parts, "font_size", &cfg.font_size);
    push_opt(&mut parts, "quotes", &cfg.quotes);
    for (k, v) in &cfg.extra {
        let clean = escape_header_value(v);
        if !clean.is_empty() {
            parts.push(format!("{k}=\"{clean}\""));
        }
    }
    if parts.is_empty() {
        "// @sm".to_string()
    } else {
        format!("{SM_HEADER_PREFIX}{}", parts.join(" "))
    }
}

/// Setzt oder aktualisiert die `// @sm ...`-Zeile in Zeile 1 einer `.typ`-Datei.
pub fn upsert_sm_header(content: &str, cfg: &DocHeaderConfig) -> String {
    let header = format_sm_header(cfg);
    let clean = content.strip_prefix('\u{feff}').unwrap_or(content);
    let eol = if clean.contains("\r\n") { "\r\n" } else { "\n" };

    if parse_sm_header(clean).is_some() {
        if let Some(nl) = clean.find('\n') {
            format!("{header}{eol}{}", &clean[nl + 1..])
        } else {
            header
        }
    } else if clean.is_empty() {
        format!("{header}{eol}")
    } else {
        format!("{header}{eol}{clean}")
    }
}

/// Entfernt eine vorhandene `// @sm ...`-Zeile aus Zeile 1.
pub fn remove_sm_header(content: &str) -> String {
    let clean = content.strip_prefix('\u{feff}').unwrap_or(content);
    if parse_sm_header(clean).is_none() {
        return clean.to_string();
    }
    if let Some(nl) = clean.find('\n') {
        clean[nl + 1..].to_string()
    } else {
        String::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_upserts_and_removes_sm_header() {
        let doc = "= Titel\n\nHallo Welt.";
        let cfg = DocHeaderConfig {
            preset: Some("artikel_a4".to_string()),
            paper: Some("a4".to_string()),
            margin: Some("20mm,20mm,25mm,20mm".to_string()),
            ..Default::default()
        };
        let with_header = upsert_sm_header(doc, &cfg);
        assert!(with_header.starts_with("// @sm preset=\"artikel_a4\" paper=\"a4\" margin=\"20mm,20mm,25mm,20mm\"\n= Titel"));
        let parsed = parse_sm_header(&with_header).unwrap();
        assert_eq!(parsed, cfg);

        let updated = upsert_sm_header(&with_header, &DocHeaderConfig {
            preset: Some("jahrbuch".to_string()),
            ..Default::default()
        });
        assert!(updated.starts_with("// @sm preset=\"jahrbuch\"\n= Titel"));
        assert_eq!(remove_sm_header(&updated), doc);
    }
}
