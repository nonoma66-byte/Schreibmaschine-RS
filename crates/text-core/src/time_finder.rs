//! T3: Deterministischer deutscher Zeit- & Epochen-Finder (0 MB Rust).
//!
//! Erkennt exakte Daten, Jahreszahlen, Zeiträume, Jahrhunderte („Mitte des 18. Jahrhunderts“),
//! Dekaden, Epochen und relative Zeitangaben → Übergabe als Chronologie-Entwürfe nach TaxoLang.

use regex::Regex;
use serde::{Deserialize, Serialize};
use sm_core::taxo::{slugify_taxo_id, TaxoDraft, TaxoProfile};

use crate::mask::{mask_prosa_typst_length_preserving, OffsetIndex};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TimeHit {
    pub from_utf16: usize,
    pub to_utf16: usize,
    pub line: usize,
    pub date_label: String,
    pub sort_key: String,
    pub kind: String, // "Datum" | "Jahr/Zeitraum" | "Jahrhundert/Dekade" | "Epoche" | "Relativ"
    pub suggested_title: String,
    pub context: String,
    pub confidence: f64,
}

fn month_number(name: &str) -> u32 {
    match name.to_lowercase().as_str() {
        "januar" | "jänner" | "jän" => 1,
        "februar" => 2,
        "märz" => 3,
        "april" => 4,
        "mai" => 5,
        "juni" => 6,
        "juli" => 7,
        "august" => 8,
        "september" => 9,
        "oktober" => 10,
        "november" => 11,
        "dezember" => 12,
        _ => 1,
    }
}

fn season_month(name: &str) -> &'static str {
    match name.to_lowercase().as_str() {
        "frühjahr" | "frühling" => "04",
        "sommer" => "07",
        "herbst" => "10",
        _ => "01",
    }
}

fn century_offset(part: &str) -> u32 {
    match part.to_lowercase().as_str() {
        "anfang" | "beginn" => 15,
        "früh" => 20,
        "mitte" => 50,
        "ende" => 85,
        "ausgang" => 90,
        _ => 0,
    }
}

fn suggest_title_from_sentence(src: &str, masked: &str, start_char: usize, end_char: usize) -> String {
    let offsets = OffsetIndex::new(src);
    let m_chars: Vec<char> = masked.chars().collect();
    let total = m_chars.len();
    let lo_bound = start_char.saturating_sub(90);
    let hi_bound = (end_char + 90).min(total);

    let mut lo = lo_bound;
    let mut i = start_char;
    while i > lo_bound {
        i -= 1;
        let ch = m_chars[i];
        if ch == '\0' || ch == '\n' {
            lo = i + 1;
            break;
        }
        if matches!(ch, '.' | '!' | '?') && i + 1 < start_char && m_chars[i + 1].is_whitespace() {
            lo = i + 1;
            break;
        }
    }

    let mut hi = hi_bound;
    for j in end_char..hi_bound {
        let ch = m_chars[j];
        if ch == '\0' || ch == '\n' {
            hi = j;
            break;
        }
        if matches!(ch, '.' | '!' | '?') {
            hi = j + 1;
            break;
        }
    }

    let sent = offsets
        .slice_chars(src, lo, hi)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if sent.chars().count() > 72 {
        let head: String = sent.chars().take(69).collect();
        format!("{}…", head.trim_end_matches([' ', ',', ';', ':']))
    } else if sent.is_empty() {
        offsets.slice_chars(src, start_char, end_char).to_string()
    } else {
        sent
    }
}

/// Findet alle deutschen Zeit- und Epochenausdrücke im Prosa-Typst-Text (0 MB, ohne ONNX).
pub fn extract_time_expressions(src: &str) -> Vec<TimeHit> {
    if src.trim().is_empty() {
        return Vec::new();
    }
    let masked = mask_prosa_typst_length_preserving(src);
    let offsets = OffsetIndex::new(src);

    let mut raw: Vec<(usize, usize, TimeHit)> = Vec::new();
    let mut push_match = |b_start: usize, b_end: usize, sort_key: String, kind: &str, conf: f64| {
        let slice = &masked[b_start..b_end];
        if slice.contains('\0') {
            return;
        }
        let s_char = masked[..b_start].chars().count();
        let e_char = s_char + slice.chars().count();
        let label = offsets.slice_chars(src, s_char, e_char).trim().to_string();
        if label.is_empty() {
            return;
        }
        let from_utf16 = offsets.char_to_utf16(s_char);
        let to_utf16 = offsets.char_to_utf16(e_char);
        raw.push((
            s_char,
            e_char,
            TimeHit {
                from_utf16,
                to_utf16,
                line: offsets.line_of_char(s_char),
                date_label: label,
                sort_key,
                kind: kind.to_string(),
                suggested_title: suggest_title_from_sentence(src, &masked, s_char, e_char),
                context: offsets.context_snippet(src, s_char, e_char, 26),
                confidence: conf,
            },
        ));
    };

    // 1. Exakte Daten (14. Juli 1789)
    let re_date_month = Regex::new(
        r"(?i)\b(?P<day>[1-3]?\d)\.\s*(?P<month>Januar|Jänner|Februar|März|April|Mai|Juni|Juli|August|September|Oktober|November|Dezember)\s+(?P<year>[12]\d{3}|\d{3})\b",
    )
    .unwrap();
    for caps in re_date_month.captures_iter(&masked) {
        let m = caps.get(0).unwrap();
        let day: u32 = caps["day"].parse().unwrap_or(0);
        let mon = month_number(&caps["month"]);
        let yr: u32 = caps["year"].parse().unwrap_or(0);
        if (1..=31).contains(&day) {
            push_match(m.start(), m.end(), format!("{yr:04}-{mon:02}-{day:02}"), "Datum", 0.98);
        }
    }

    // 2. Numerische Daten (14.07.1789)
    let re_date_dot = Regex::new(r"\b(?P<day>[0-3]?\d)\.(?P<month>[01]?\d)\.(?P<year>[12]\d{3})\b").unwrap();
    for caps in re_date_dot.captures_iter(&masked) {
        let m = caps.get(0).unwrap();
        let day: u32 = caps["day"].parse().unwrap_or(0);
        let mon: u32 = caps["month"].parse().unwrap_or(0);
        let yr: u32 = caps["year"].parse().unwrap_or(0);
        if (1..=31).contains(&day) && (1..=12).contains(&mon) {
            push_match(m.start(), m.end(), format!("{yr:04}-{mon:02}-{day:02}"), "Datum", 0.98);
        }
    }

    // 3. Jahreszeit + Jahr
    let re_season = Regex::new(
        r"(?i)\b(?:im\s+|seit\s+|ab\s+|bis\s+)?(?P<season>Frühjahr|Frühling|Sommer|Herbst|Winter)\s+(?:des\s+Jahres\s+)?(?P<year>[12]\d{3})\b",
    )
    .unwrap();
    for caps in re_season.captures_iter(&masked) {
        let m = caps.get(0).unwrap();
        let yr: u32 = caps["year"].parse().unwrap_or(0);
        let mon = season_month(&caps["season"]);
        push_match(m.start(), m.end(), format!("{yr:04}-{mon}"), "Jahr/Zeitraum", 0.94);
    }

    // 4. Jahresbereiche (1848/49, 1914–1918)
    let re_range = Regex::new(r"\b(?P<y1>[12]\d{3})\s*(?:–|-|/|bis)\s*(?P<y2>[12]\d{3}|\d{2})\b").unwrap();
    for caps in re_range.captures_iter(&masked) {
        let m = caps.get(0).unwrap();
        let yr: u32 = caps["y1"].parse().unwrap_or(0);
        push_match(m.start(), m.end(), format!("{yr:04}"), "Jahr/Zeitraum", 0.93);
    }

    // 5. Kontext-Jahreszahlen (im Jahre 1789, um 1815, ...)
    let re_year_ctx = Regex::new(
        r"(?i)\b(?:im\s+Jahre?|Anno|um|ab|seit|bis|nach|vor|gegen|zwischen)\s+(?P<year>[12]\d{3})(?:\s+und\s+(?P<year2>[12]\d{3}))?\b",
    )
    .unwrap();
    for caps in re_year_ctx.captures_iter(&masked) {
        let m = caps.get(0).unwrap();
        let yr: u32 = caps["year"].parse().unwrap_or(0);
        push_match(m.start(), m.end(), format!("{yr:04}"), "Jahr/Zeitraum", 0.92);
    }

    // 6. Jahrhunderte („Mitte des 18. Jahrhunderts“)
    let re_century = Regex::new(
        r"(?i)\b(?:(?P<part>Anfang|Beginn|Mitte|Ende|Ausgang)\s+des\s+|im\s+|seit\s+dem\s+|bis\s+ins\s+)?(?P<num>[12]?\d)\.\s*(?:Jahrhundert(?:s|en)?|Jh\.?)",
    )
    .unwrap();
    for caps in re_century.captures_iter(&masked) {
        let m = caps.get(0).unwrap();
        let c_num: u32 = caps["num"].parse().unwrap_or(0);
        if (1..=21).contains(&c_num) {
            let part = caps.name("part").map(|p| p.as_str()).unwrap_or("");
            let approx = (c_num - 1) * 100 + century_offset(part);
            push_match(m.start(), m.end(), format!("{approx:04}"), "Jahrhundert/Dekade", 0.91);
        }
    }

    // 7. Dekaden („Ende der 1920er Jahre“)
    let re_decade = Regex::new(
        r"(?i)\b(?:(?P<part>Anfang|Beginn|Mitte|Ende)\s+der\s+|in\s+den\s+)?(?P<dec>[12]\d{2}0)er(?:[- ]?Jahren?)?\b",
    )
    .unwrap();
    for caps in re_decade.captures_iter(&masked) {
        let m = caps.get(0).unwrap();
        let dec: u32 = caps["dec"].parse().unwrap_or(0);
        let add = match caps.name("part").map(|p| p.as_str().to_lowercase()).as_deref() {
            Some("mitte") => 5,
            Some("ende") => 8,
            _ => 0,
        };
        push_match(m.start(), m.end(), format!("{:04}", dec + add), "Jahrhundert/Dekade", 0.91);
    }

    // 8. Epochen
    let re_epoch = Regex::new(
        r"(?i)\b(?:im\s+|in\s+der\s+|während\s+des\s+|während\s+der\s+|zur\s+Zeit\s+des\s+|zur\s+Zeit\s+der\s+)?(Spätmittelalters?|Frühmittelalters?|Hochmittelalters?|Mittelalters?|Renaissance|Barocks?|Aufklärung|Biedermeiers?|Vormärz|Gründerzeit|Weimarer\s+Republik|Kaiserreichs?|Dreißigjährigen\s+Krieges|Nachkriegszeit|Reformationszeit|Antike|Spätantike|Völkerwanderungszeit)\b",
    )
    .unwrap();
    for m in re_epoch.find_iter(&masked) {
        push_match(m.start(), m.end(), String::new(), "Epoche", 0.88);
    }

    // 9. Relative Zeitangaben
    let re_rel = Regex::new(
        r"(?i)\b(?:(?:im\s+(?:Frühjahr|Frühling|Sommer|Herbst|Winter)|am\s+(?:Morgen|Abend)|in\s+der\s+Nacht)\s+des\s+(?:folgenden|nächsten|vorigen|selben|darauffolgenden)\s+Jahres|(?:ein(?:en|e|em)?|zwei|drei|vier|fünf|sechs|sieben|acht|neun|zehn|wenige|einige|mehrere|\d+)\s+(?:Tage?n?|Wochen?|Monate?n?|Jahre?n?|Jahrzehnte?n?)\s+(?:später|zuvor|vorher|danach|darauf)|am\s+Vorabend\s+(?:der|des)\s+[A-ZÄÖÜ][A-Za-zÄÖÜäöüß-]+|im\s+(?:folgenden|darauffolgenden|nächsten|vorigen)\s+(?:Jahr|Monat|Sommer|Winter|Herbst|Frühjahr))\b",
    )
    .unwrap();
    for m in re_rel.find_iter(&masked) {
        push_match(m.start(), m.end(), String::new(), "Relativ", 0.86);
    }

    // 10. Überlappungsfrei deduplizieren (höchste Konfidenz, dann längere Spanne)
    raw.sort_by(|a, b| {
        b.2.confidence
            .partial_cmp(&a.2.confidence)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| (b.1 - b.0).cmp(&(a.1 - a.0)))
            .then_with(|| a.0.cmp(&b.0))
    });

    let mut kept: Vec<(usize, usize, TimeHit)> = Vec::new();
    for item in raw {
        if !kept.iter().any(|k| item.0 < k.1 && item.1 > k.0) {
            kept.push(item);
        }
    }
    kept.sort_by_key(|k| (k.0, k.1));
    kept.into_iter().map(|k| k.2).collect()
}

/// Wandelt einen T3-Zeittreffer in einen Chronologie-Zettelentwurf für TaxoLang um.
pub fn time_hit_to_taxo_draft(
    hit: &TimeHit,
    chapter_name: &str,
    profile: Option<&TaxoProfile>,
) -> TaxoDraft {
    let category = profile
        .and_then(|p| {
            p.categories
                .iter()
                .find(|c| c.eq_ignore_ascii_case("ereignis") || c.eq_ignore_ascii_case("zeit"))
                .cloned()
                .or_else(|| p.categories.first().cloned())
        })
        .unwrap_or_else(|| "ereignis".to_string());

    let mut fields = std::collections::BTreeMap::new();
    if !hit.sort_key.is_empty() {
        fields.insert("sort_key".to_string(), hit.sort_key.clone());
    }
    if !chapter_name.trim().is_empty() {
        fields.insert("quelle".to_string(), chapter_name.trim().to_string());
    }

    let id_seed = if !hit.sort_key.is_empty() {
        format!("{} {}", hit.sort_key, hit.date_label)
    } else {
        hit.date_label.clone()
    };

    TaxoDraft {
        suggested_id: slugify_taxo_id(&id_seed),
        title: if hit.suggested_title.trim().is_empty() {
            hit.date_label.clone()
        } else {
            hit.suggested_title.clone()
        },
        category,
        date: Some(hit.date_label.clone()),
        tags: vec!["chronologie".to_string(), hit.kind.to_lowercase()],
        fields,
        body: format!(
            "Chronologie-Entwurf aus text_core (T3 · {}, Z. {}).\n\nKontext: {}",
            hit.kind, hit.line, hit.context
        ),
        source_hint: format!("T3 {} (Z. {})", hit.kind, hit.line),
        ..Default::default()
    }
}
