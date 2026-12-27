//! Strikter Opt-in- & SSRF-sicherer Quellenabruf für URLs, DOIs und ISBNs (Spec 015).
//! Es erfolgen niemals automatische Netzwerkzugriffe – nur nach explizitem Klick.

use std::net::{IpAddr, SocketAddr, ToSocketAddrs};
use std::time::Duration;

use regex::Regex;
use reqwest::header::{ACCEPT, LOCATION, USER_AGENT};
use reqwest::redirect::Policy;
use reqwest::StatusCode;
use serde::{Deserialize, Serialize};
use url::Url;

use crate::bib::{
    find_duplicate_in_entries, generate_citation_key, import_bibtex_clipboard, BibEntry,
};
use crate::error::CoreError;

pub const MAX_REDIRECT_HOPS: usize = 3;
pub const FETCH_TIMEOUT_SECS: u64 = 10;
pub const MAX_RESPONSE_BYTES: usize = 2 * 1024 * 1024;

const TRACKING_PARAMS: &[&str] = &[
    "fbclid", "gclid", "mc_cid", "mc_eid", "si", "igshid", "msclkid", "dclid", "yclid",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BibFetchResult {
    pub entry: BibEntry,
    pub source_kind: String,
    pub source_label: String,
    pub duplicate_of: Option<String>,
    pub duplicate_reason: Option<String>,
    pub warnings: Vec<String>,
}

/// Prüft rein das Schema (Whitelist: ausschließlich `http` und `https`).
pub fn validate_url_scheme_only(raw: &str) -> Result<Url, CoreError> {
    let cleaned: String = raw.chars().filter(|c| !c.is_control()).collect();
    let trimmed = cleaned.trim();
    if trimmed.is_empty() {
        return Err(CoreError::Fetch("URL ist leer.".to_string()));
    }
    let parsed = Url::parse(trimmed)
        .map_err(|e| CoreError::Fetch(format!("Ungültige URL '{trimmed}': {e}")))?;
    match parsed.scheme() {
        "http" | "https" => Ok(parsed),
        other => Err(CoreError::Fetch(format!(
            "Nicht erlaubtes URL-Schema '{other}://'. Zulässig sind ausschließlich http:// und https://."
        ))),
    }
}

/// Bereinigt eine URL: entfernt Steuerzeichen, Whitespace, prüft `http(s)://`-Whitelist
/// und streift Tracking-Parameter (`utm_*`, `fbclid`, `gclid`, `mc_cid`, `si`, …) ab.
pub fn sanitize_url(raw: &str) -> Result<String, CoreError> {
    let cleaned: String = raw
        .chars()
        .filter(|c| !c.is_control() && !c.is_whitespace())
        .collect();
    let mut parsed = validate_url_scheme_only(&cleaned)?;

    if parsed.query().is_some() {
        let kept: Vec<(String, String)> = parsed
            .query_pairs()
            .filter(|(k, _)| {
                let low = k.to_ascii_lowercase();
                !low.starts_with("utm_") && !TRACKING_PARAMS.contains(&low.as_str())
            })
            .map(|(k, v)| (k.into_owned(), v.into_owned()))
            .collect();
        if kept.is_empty() {
            parsed.set_query(None);
        } else {
            let mut ser = url::form_urlencoded::Serializer::new(String::new());
            for (k, v) in kept {
                ser.append_pair(&k, &v);
            }
            let q = ser.finish();
            parsed.set_query(Some(&q));
        }
    }
    if parsed.host_str().is_none() {
        return Err(CoreError::Fetch(
            "URL enthält keinen gültigen Hostnamen.".to_string(),
        ));
    }
    Ok(parsed.to_string())
}

/// Blocklist für Loopback, private Netze, Link-Local, Unspecified, CGNAT, Multicast & IPv4-mapped IPv6.
pub fn is_blocked_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            let o = v4.octets();
            v4.is_loopback()                                   // 127.0.0.0/8
                || v4.is_private()                             // 10/8, 172.16/12, 192.168/16
                || v4.is_link_local()                          // 169.254.0.0/16
                || v4.is_unspecified()                         // 0.0.0.0/8
                || v4.is_broadcast()                           // 255.255.255.255
                || v4.is_multicast()                           // 224.0.0.0/4
                || o[0] == 0                                   // 0.0.0.0/8
                || (o[0] == 100 && (64..=127).contains(&o[1])) // 100.64.0.0/10 (CGNAT)
        }
        IpAddr::V6(v6) => {
            if let Some(mapped) = v6.to_ipv4_mapped() {
                return is_blocked_ip(IpAddr::V4(mapped));
            }
            let seg = v6.segments();
            v6.is_loopback()                       // ::1
                || v6.is_unspecified()             // ::
                || v6.is_multicast()               // ff00::/8
                || (seg[0] & 0xfe00) == 0xfc00     // fc00::/7 (Unique Local)
                || (seg[0] & 0xffc0) == 0xfe80     // fe80::/10 (Link-Local)
        }
    }
}

fn check_hostname_not_local(host: &str) -> Result<(), CoreError> {
    let low = host.trim_end_matches('.').to_ascii_lowercase();
    if low == "localhost"
        || low.ends_with(".localhost")
        || low.ends_with(".local")
        || low.ends_with(".internal")
    {
        return Err(CoreError::Fetch(format!(
            "Lokaler Hostname '{host}' ist aus Sicherheitsgründen blockiert (SSRF-Schutz)."
        )));
    }
    Ok(())
}

/// Validiert eine URL und löst den Hostnamen auf; weist jede blockierte IP ab.
pub fn validate_and_resolve_public_url(raw_url: &str) -> Result<(Url, String, SocketAddr), CoreError> {
    let clean = sanitize_url(raw_url)?;
    let url = Url::parse(&clean).map_err(|e| CoreError::Fetch(e.to_string()))?;
    let host = url
        .host_str()
        .ok_or_else(|| CoreError::Fetch("URL enthält keinen Hostnamen.".to_string()))?
        .to_string();
    check_hostname_not_local(&host)?;
    let port = url.port_or_known_default().unwrap_or(443);

    // Direktes IP-Literal prüfen (inkl. [::1] / 127.0.0.1 / 169.254.169.254)
    let stripped = host.trim_matches(['[', ']']);
    if let Ok(ip) = stripped.parse::<IpAddr>() {
        if is_blocked_ip(ip) {
            return Err(CoreError::Fetch(format!(
                "IP-Adresse '{ip}' liegt in einem blockierten Netzbereich (SSRF-Schutz)."
            )));
        }
        return Ok((url, stripped.to_string(), SocketAddr::new(ip, port)));
    }

    let addrs: Vec<SocketAddr> = (host.as_str(), port)
        .to_socket_addrs()
        .map_err(|e| CoreError::Fetch(format!("DNS-Auflösung für '{host}' fehlgeschlagen: {e}")))?
        .collect();

    if addrs.is_empty() {
        return Err(CoreError::Fetch(format!(
            "Keine IP-Adresse für Host '{host}' gefunden."
        )));
    }

    for addr in &addrs {
        if is_blocked_ip(addr.ip()) {
            return Err(CoreError::Fetch(format!(
                "Ziel '{host}' löst auf blockierte IP '{}' auf (SSRF-Schutz).",
                addr.ip()
            )));
        }
    }

    Ok((url, host, addrs[0]))
}

/// Testbare Redirect-Schleife: prüft vor **jedem Hop** die Sicherheits-Schleuse
/// und bricht nach maximal `MAX_REDIRECT_HOPS` Hops ab.
pub fn follow_redirects_with_policy<F, G>(
    initial_url: &str,
    mut validate_hop: G,
    mut fetch_hop: F,
) -> Result<(String, String), CoreError>
where
    G: FnMut(&str) -> Result<Url, CoreError>,
    F: FnMut(&Url) -> Result<(u16, Option<String>, String), CoreError>,
{
    let mut current_raw = initial_url.to_string();
    for hop in 0..=MAX_REDIRECT_HOPS {
        let valid_url = validate_hop(&current_raw)?;
        let (status, location, body) = fetch_hop(&valid_url)?;
        if matches!(status, 301 | 302 | 303 | 307 | 308) {
            if hop >= MAX_REDIRECT_HOPS {
                return Err(CoreError::Fetch(format!(
                    "Zu viele Weiterleitungen (maximal {MAX_REDIRECT_HOPS} erlaubt)."
                )));
            }
            let Some(loc) = location else {
                return Err(CoreError::Fetch(
                    "Weiterleitung ohne Location-Header.".to_string(),
                ));
            };
            let next_url = valid_url
                .join(loc.trim())
                .map_err(|e| CoreError::Fetch(format!("Ungültiges Redirect-Ziel '{loc}': {e}")))?;
            current_raw = next_url.to_string();
            continue;
        }
        return Ok((valid_url.to_string(), body));
    }
    Err(CoreError::Fetch(format!(
        "Zu viele Weiterleitungen (maximal {MAX_REDIRECT_HOPS} erlaubt)."
    )))
}

/// Führt einen SSRF-sicheren HTTP-GET-Abruf durch (max. 3 geprüfte Redirect-Hops, 10 s Timeout, 2 MB Limit).
pub async fn safe_http_get(raw_url: &str, accept: &str) -> Result<(String, String), CoreError> {
    let mut current_url = raw_url.to_string();

    for hop in 0..=MAX_REDIRECT_HOPS {
        let (url, host, pinned_addr) = validate_and_resolve_public_url(&current_url)?;
        let client = reqwest::Client::builder()
            .redirect(Policy::none())
            .timeout(Duration::from_secs(FETCH_TIMEOUT_SECS))
            .resolve(&host, pinned_addr)
            .build()
            .map_err(|e| CoreError::Fetch(format!("HTTP-Client-Fehler: {e}")))?;

        let mut resp = client
            .get(url.clone())
            .header(ACCEPT, accept)
            .header(USER_AGENT, "SchreibmaschineRS/0.5 (Offline-First Sources Workshop)")
            .send()
            .await
            .map_err(|e| CoreError::Fetch(format!("Abruf fehlgeschlagen: {e}")))?;

        let status = resp.status();
        if status.is_redirection() {
            if hop >= MAX_REDIRECT_HOPS {
                return Err(CoreError::Fetch(format!(
                    "Zu viele Weiterleitungen (maximal {MAX_REDIRECT_HOPS} erlaubt)."
                )));
            }
            let loc = resp
                .headers()
                .get(LOCATION)
                .and_then(|v| v.to_str().ok())
                .ok_or_else(|| {
                    CoreError::Fetch("Weiterleitung ohne gültigen Location-Header.".to_string())
                })?;
            let next = url
                .join(loc.trim())
                .map_err(|e| CoreError::Fetch(format!("Ungültiges Redirect-Ziel: {e}")))?;
            current_url = next.to_string();
            continue;
        }

        if status != StatusCode::OK {
            return Err(CoreError::Fetch(format!(
                "Server antwortete mit Status {status} für '{url}'."
            )));
        }

        if let Some(cl) = resp.content_length() {
            if cl > MAX_RESPONSE_BYTES as u64 {
                return Err(CoreError::Fetch(format!(
                    "Antwort überschreitet das Limit von {} MB.",
                    MAX_RESPONSE_BYTES / (1024 * 1024)
                )));
            }
        }

        let mut buf: Vec<u8> = Vec::new();
        while let Some(chunk) = resp
            .chunk()
            .await
            .map_err(|e| CoreError::Fetch(format!("Lesefehler beim Abruf: {e}")))?
        {
            if buf.len() + chunk.len() > MAX_RESPONSE_BYTES {
                return Err(CoreError::Fetch(format!(
                    "Antwort überschreitet das Limit von {} MB.",
                    MAX_RESPONSE_BYTES / (1024 * 1024)
                )));
            }
            buf.extend_from_slice(&chunk);
        }

        let body = String::from_utf8_lossy(&buf).into_owned();
        return Ok((url.to_string(), body));
    }

    Err(CoreError::Fetch(format!(
        "Zu viele Weiterleitungen (maximal {MAX_REDIRECT_HOPS} erlaubt)."
    )))
}

fn decode_html_entities(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&nbsp;", " ")
        .replace("&#x27;", "'")
        .replace("&#x2F;", "/")
        .trim()
        .to_string()
}

fn extract_meta_content(html: &str, keys: &[&str]) -> Option<String> {
    let meta_re = Regex::new(r"(?is)<meta\s+([^>]+)>").expect("valid regex");
    let attr_re = Regex::new(r#"(?is)([a-zA-Z0-9_:\-]+)\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s"'>]+))"#)
        .expect("valid regex");

    for cap in meta_re.captures_iter(html) {
        let attrs_str = &cap[1];
        let mut name_val: Option<String> = None;
        let mut prop_val: Option<String> = None;
        let mut content_val: Option<String> = None;

        for ac in attr_re.captures_iter(attrs_str) {
            let k = ac[1].to_ascii_lowercase();
            let v = ac
                .get(2)
                .or_else(|| ac.get(3))
                .or_else(|| ac.get(4))
                .map(|m| m.as_str().to_string())
                .unwrap_or_default();
            match k.as_str() {
                "name" => name_val = Some(v.to_ascii_lowercase()),
                "property" => prop_val = Some(v.to_ascii_lowercase()),
                "content" => content_val = Some(v),
                _ => {}
            }
        }

        let matched = name_val
            .as_deref()
            .is_some_and(|n| keys.iter().any(|k| k.eq_ignore_ascii_case(n)))
            || prop_val
                .as_deref()
                .is_some_and(|p| keys.iter().any(|k| k.eq_ignore_ascii_case(p)));
        if matched {
            if let Some(c) = content_val {
                let dec = decode_html_entities(&c);
                if !dec.is_empty() {
                    return Some(dec);
                }
            }
        }
    }
    None
}

fn extract_html_title(html: &str) -> Option<String> {
    let re = Regex::new(r"(?is)<title[^>]*>(.*?)</title>").expect("valid regex");
    re.captures(html)
        .map(|c| decode_html_entities(&c[1]))
        .filter(|s| !s.is_empty())
}

/// Liest OpenGraph, Dublin Core, `citation_*` und `<title>` rein textbasiert aus HTML aus
/// und erzeugt **stets** einen `@online`-Eintrag mit bereinigter URL und `urldate`.
pub fn extract_html_metadata_to_bib(
    url: &str,
    html: &str,
    today_iso: &str,
    existing_keys: &[String],
) -> BibEntry {
    let clean_url = sanitize_url(url).unwrap_or_else(|_| url.trim().to_string());
    let title = extract_meta_content(
        html,
        &["citation_title", "og:title", "dc.title", "dcterms.title", "twitter:title"],
    )
    .or_else(|| extract_html_title(html))
    .unwrap_or_else(|| clean_url.clone());

    let author = extract_meta_content(
        html,
        &[
            "citation_author",
            "author",
            "article:author",
            "dc.creator",
            "dcterms.creator",
        ],
    )
    .or_else(|| extract_meta_content(html, &["og:site_name"]))
    .unwrap_or_default();

    let raw_date = extract_meta_content(
        html,
        &[
            "citation_publication_date",
            "citation_date",
            "article:published_time",
            "dc.date",
            "dcterms.created",
            "date",
        ],
    )
    .unwrap_or_default();
    let year_re = Regex::new(r"\b(\d{4})\b").expect("valid regex");
    let year = year_re
        .find(&raw_date)
        .map(|m| m.as_str().to_string())
        .unwrap_or_default();

    let key = generate_citation_key(&author, &year, &title, existing_keys);
    let mut fields = Vec::new();
    if !author.is_empty() {
        fields.push(("author".to_string(), author));
    }
    fields.push(("title".to_string(), title));
    if !year.is_empty() {
        fields.push(("year".to_string(), year));
    }
    fields.push(("url".to_string(), clean_url));
    fields.push(("urldate".to_string(), today_iso.to_string()));

    let mut entry = BibEntry {
        key,
        entry_type: "online".to_string(),
        fields,
        raw_block: String::new(),
        line: 0,
    };
    entry.raw_block = crate::bib::serialize_bib_entry(&entry);
    entry
}

fn extract_xml_tag(xml: &str, tag_local: &str) -> Option<String> {
    let pattern = format!(r"(?is)<(?:[a-zA-Z0-9_]+:)?{tag_local}[^>]*>(.*?)</(?:[a-zA-Z0-9_]+:)?{tag_local}>");
    let re = Regex::new(&pattern).ok()?;
    re.captures(xml)
        .map(|c| decode_html_entities(&c[1]))
        .filter(|s| !s.is_empty())
}

fn extract_xml_tags_all(xml: &str, tag_local: &str) -> Vec<String> {
    let pattern = format!(r"(?is)<(?:[a-zA-Z0-9_]+:)?{tag_local}[^>]*>(.*?)</(?:[a-zA-Z0-9_]+:)?{tag_local}>");
    let Ok(re) = Regex::new(&pattern) else {
        return Vec::new();
    };
    re.captures_iter(xml)
        .map(|c| decode_html_entities(&c[1]))
        .filter(|s| !s.is_empty())
        .collect()
}

/// Prüft die Prüfziffer einer normalisierten ISBN-10 oder ISBN-13 (nur Ziffern/`X`).
pub fn is_valid_isbn_checksum(isbn: &str) -> bool {
    let bytes = isbn.as_bytes();
    if bytes.len() == 10 {
        let mut sum: u32 = 0;
        for (i, &b) in bytes.iter().enumerate() {
            let val = if i == 9 && (b == b'X' || b == b'x') {
                10
            } else if b.is_ascii_digit() {
                (b - b'0') as u32
            } else {
                return false;
            };
            sum += val * (10 - i as u32);
        }
        sum % 11 == 0
    } else if bytes.len() == 13 {
        if !bytes.iter().all(|b| b.is_ascii_digit()) {
            return false;
        }
        let sum: u32 = bytes
            .iter()
            .take(12)
            .enumerate()
            .map(|(i, &b)| {
                let d = (b - b'0') as u32;
                if i % 2 == 0 { d } else { d * 3 }
            })
            .sum();
        let check = (10 - (sum % 10)) % 10;
        check == (bytes[12] - b'0') as u32
    } else {
        false
    }
}

fn clean_dc_author(raw: &str) -> String {
    let life_re = Regex::new(r"\s*,\s*(?:[\*†ca\.\s]*\d{4}\s*(?:[-–]\s*(?:\d{4})?)?)\s*$")
        .expect("valid regex");
    life_re
        .replace(raw.trim(), "")
        .trim()
        .trim_end_matches(',')
        .trim()
        .to_string()
}

/// Parst Dublin-Core-XML (DNB & K10plus) zu einem `BibEntry`.
/// Nutzt `<dc:contributor>` als Fallback, falls `<dc:creator>` leer ist,
/// entfernt angehängte Lebensdaten und trennt `Ort : Verlag`.
pub fn parse_dc_xml_to_bib(isbn: &str, xml: &str, existing_keys: &[String]) -> Option<BibEntry> {
    let title = extract_xml_tag(xml, "title")?;
    let mut creators = extract_xml_tags_all(xml, "creator");
    if creators.is_empty() {
        creators = extract_xml_tags_all(xml, "contributor");
    }
    let author = creators
        .into_iter()
        .map(|a| clean_dc_author(&a))
        .filter(|a| !a.is_empty())
        .collect::<Vec<_>>()
        .join(" and ");
    let raw_pub = extract_xml_tag(xml, "publisher").unwrap_or_default();
    let (address, publisher) = if let Some((addr, name)) = raw_pub.split_once(':') {
        (addr.trim().to_string(), name.trim().to_string())
    } else {
        (String::new(), raw_pub.trim().to_string())
    };
    let date = extract_xml_tag(xml, "date").unwrap_or_default();
    let year_re = Regex::new(r"\b(\d{4})\b").expect("valid regex");
    let year = year_re
        .find(&date)
        .map(|m| m.as_str().to_string())
        .unwrap_or_default();

    let key = generate_citation_key(&author, &year, &title, existing_keys);
    let mut fields = Vec::new();
    if !author.is_empty() {
        fields.push(("author".to_string(), author));
    }
    fields.push(("title".to_string(), title));
    if !publisher.is_empty() {
        fields.push(("publisher".to_string(), publisher));
    }
    if !address.is_empty() {
        fields.push(("address".to_string(), address));
    }
    if !year.is_empty() {
        fields.push(("year".to_string(), year));
    }
    fields.push(("isbn".to_string(), isbn.to_string()));

    let mut entry = BibEntry {
        key,
        entry_type: "book".to_string(),
        fields,
        raw_block: String::new(),
        line: 0,
    };
    entry.raw_block = crate::bib::serialize_bib_entry(&entry);
    Some(entry)
}

fn parse_openlibrary_json_to_bib(
    isbn: &str,
    json_str: &str,
    existing_keys: &[String],
) -> Option<BibEntry> {
    let val: serde_json::Value = serde_json::from_str(json_str).ok()?;
    let obj = val.as_object()?;
    let first = obj.values().next()?;
    let title = first.get("title")?.as_str()?.trim().to_string();
    let authors: Vec<String> = first
        .get("authors")
        .and_then(|a| a.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.get("name").and_then(|n| n.as_str()).map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    let author = authors.join(" and ");
    let publisher = first
        .get("publishers")
        .and_then(|p| p.as_array())
        .and_then(|a| a.first())
        .and_then(|x| x.get("name").and_then(|n| n.as_str()))
        .unwrap_or("")
        .to_string();
    let address = first
        .get("publish_places")
        .and_then(|p| p.as_array())
        .and_then(|a| a.first())
        .and_then(|x| x.get("name").and_then(|n| n.as_str()))
        .unwrap_or("")
        .to_string();
    let pub_date = first
        .get("publish_date")
        .and_then(|d| d.as_str())
        .unwrap_or("");
    let year_re = Regex::new(r"\b(\d{4})\b").expect("valid regex");
    let year = year_re
        .find(pub_date)
        .map(|m| m.as_str().to_string())
        .unwrap_or_default();

    let key = generate_citation_key(&author, &year, &title, existing_keys);
    let mut fields = Vec::new();
    if !author.is_empty() {
        fields.push(("author".to_string(), author));
    }
    fields.push(("title".to_string(), title));
    if !publisher.is_empty() {
        fields.push(("publisher".to_string(), publisher));
    }
    if !address.is_empty() {
        fields.push(("address".to_string(), address));
    }
    if !year.is_empty() {
        fields.push(("year".to_string(), year));
    }
    fields.push(("isbn".to_string(), isbn.to_string()));

    let mut entry = BibEntry {
        key,
        entry_type: "book".to_string(),
        fields,
        raw_block: String::new(),
        line: 0,
    };
    entry.raw_block = crate::bib::serialize_bib_entry(&entry);
    Some(entry)
}

/// Ruft per Content Negotiation BibTeX für eine DOI ab (`doi.org` / Crossref).
pub async fn fetch_doi(doi_raw: &str, existing: &[BibEntry]) -> Result<BibFetchResult, CoreError> {
    let doi = crate::bib::normalize_doi(doi_raw);
    if !doi.starts_with("10.") {
        return Err(CoreError::Fetch(format!(
            "'{doi_raw}' sieht nicht nach einer gültigen DOI (10.xxxx/…) aus."
        )));
    }
    let url = format!("https://doi.org/{doi}");
    let (_final_url, body) = safe_http_get(&url, "application/x-bibtex").await?;
    let cands = import_bibtex_clipboard(&body, existing)?;
    let first = cands
        .into_iter()
        .next()
        .ok_or_else(|| CoreError::Fetch("Crossref lieferte keinen lesbaren BibTeX-Eintrag.".to_string()))?;

    let mut entry = BibEntry {
        key: first.suggested_key,
        entry_type: first.entry_type,
        fields: first.fields,
        raw_block: String::new(),
        line: 0,
    };
    if entry.get_field("doi").is_none() {
        entry.set_field("doi", doi);
    }
    entry.raw_block = crate::bib::serialize_bib_entry(&entry);

    Ok(BibFetchResult {
        entry,
        source_kind: "doi".to_string(),
        source_label: "Crossref / DOI.org".to_string(),
        duplicate_of: first.duplicate_of,
        duplicate_reason: first.duplicate_reason,
        warnings: Vec::new(),
    })
}

/// Ruft Metadaten zu einer ISBN über DNB (SRU), K10plus (SRU) und OpenLibrary ab.
pub async fn fetch_isbn(isbn_raw: &str, existing: &[BibEntry]) -> Result<BibFetchResult, CoreError> {
    let isbn = crate::bib::normalize_isbn(isbn_raw);
    if isbn.len() != 10 && isbn.len() != 13 {
        return Err(CoreError::Fetch(format!(
            "'{isbn_raw}' ist keine gültige ISBN-10 oder ISBN-13."
        )));
    }
    if !is_valid_isbn_checksum(&isbn) {
        return Err(CoreError::Fetch(format!(
            "Die Prüfziffer der ISBN '{isbn}' ist ungültig – bitte Ziffern prüfen."
        )));
    }
    let existing_keys: Vec<String> = existing.iter().map(|e| e.key.clone()).collect();
    let mut warnings = Vec::new();

    // 1. Deutsche Nationalbibliothek (SRU / oai_dc)
    let dnb_url = format!(
        "https://services.dnb.de/sru/dnb?version=1.1&operation=searchRetrieve&query=isbn%3D{isbn}&recordSchema=oai_dc&maximumRecords=1"
    );
    match safe_http_get(&dnb_url, "application/xml, text/xml").await {
        Ok((_u, xml)) => {
            if let Some(entry) = parse_dc_xml_to_bib(&isbn, &xml, &existing_keys) {
                let dup = find_duplicate_in_entries(&entry.fields, existing);
                return Ok(BibFetchResult {
                    entry,
                    source_kind: "isbn".to_string(),
                    source_label: "Deutsche Nationalbibliothek (DNB)".to_string(),
                    duplicate_of: dup.as_ref().map(|d| d.0.clone()),
                    duplicate_reason: dup.as_ref().map(|d| d.1.clone()),
                    warnings,
                });
            }
            warnings.push("Nicht in DNB gefunden, prüfe K10plus.".to_string());
        }
        Err(_) => {
            warnings.push("DNB nicht erreichbar, prüfe K10plus.".to_string());
        }
    }

    // 2. Fallback: K10plus-Verbundkatalog (SRU / dc, kostenfrei & ohne API-Key)
    let k10_url = format!(
        "https://sru.k10plus.de/opac-de-627?version=1.1&operation=searchRetrieve&query=pica.isb%3D{isbn}&recordSchema=dc&maximumRecords=1"
    );
    match safe_http_get(&k10_url, "application/xml, text/xml").await {
        Ok((_u, xml)) => {
            if let Some(entry) = parse_dc_xml_to_bib(&isbn, &xml, &existing_keys) {
                let dup = find_duplicate_in_entries(&entry.fields, existing);
                return Ok(BibFetchResult {
                    entry,
                    source_kind: "isbn".to_string(),
                    source_label: "K10plus-Verbundkatalog".to_string(),
                    duplicate_of: dup.as_ref().map(|d| d.0.clone()),
                    duplicate_reason: dup.as_ref().map(|d| d.1.clone()),
                    warnings,
                });
            }
            warnings.push("Nicht in K10plus gefunden, prüfe OpenLibrary.".to_string());
        }
        Err(_) => {
            warnings.push("K10plus nicht erreichbar, prüfe OpenLibrary.".to_string());
        }
    }

    // 3. Fallback: OpenLibrary JSON API
    let ol_url = format!(
        "https://openlibrary.org/api/books?bibkeys=ISBN:{isbn}&format=json&jscmd=data"
    );
    if let Ok((_u, json_str)) = safe_http_get(&ol_url, "application/json").await {
        if let Some(entry) = parse_openlibrary_json_to_bib(&isbn, &json_str, &existing_keys) {
            let dup = find_duplicate_in_entries(&entry.fields, existing);
            return Ok(BibFetchResult {
                entry,
                source_kind: "isbn".to_string(),
                source_label: "OpenLibrary".to_string(),
                duplicate_of: dup.as_ref().map(|d| d.0.clone()),
                duplicate_reason: dup.as_ref().map(|d| d.1.clone()),
                warnings,
            });
        }
    }

    Err(CoreError::Fetch(format!(
        "Keine Buchdaten für ISBN '{isbn}' in DNB, K10plus oder OpenLibrary gefunden (z. B. bei Self-Publishing / Amazon KDP). Bitte Titel manuell eintragen oder per URL/DOI abrufen."
    )))
}

/// Ruft eine Webseite SSRF-sicher ab und erzeugt immer einen `@online`-Eintrag mit `urldate`.
pub async fn fetch_url(url_raw: &str, existing: &[BibEntry]) -> Result<BibFetchResult, CoreError> {
    let clean_url = sanitize_url(url_raw)?;
    let (final_url, html) = safe_http_get(&clean_url, "text/html,application/xhtml+xml").await?;
    let existing_keys: Vec<String> = existing.iter().map(|e| e.key.clone()).collect();
    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    let entry = extract_html_metadata_to_bib(&final_url, &html, &today, &existing_keys);
    let dup = find_duplicate_in_entries(&entry.fields, existing);

    Ok(BibFetchResult {
        entry,
        source_kind: "url".to_string(),
        source_label: "Webseite (@online)".to_string(),
        duplicate_of: dup.as_ref().map(|d| d.0.clone()),
        duplicate_reason: dup.as_ref().map(|d| d.1.clone()),
        warnings: Vec::new(),
    })
}

/// Automatischer Dispatcher für URL, DOI oder ISBN (strikt Opt-in!).
pub async fn fetch_source(
    kind: &str,
    query: &str,
    existing: &[BibEntry],
) -> Result<BibFetchResult, CoreError> {
    let q = query.trim();
    if q.is_empty() {
        return Err(CoreError::Fetch("Bitte URL, DOI oder ISBN eingeben.".to_string()));
    }
    let effective = match kind.trim().to_ascii_lowercase().as_str() {
        "doi" | "isbn" | "url" => kind.trim().to_ascii_lowercase(),
        _ => {
            if q.to_ascii_lowercase().starts_with("10.")
                || q.to_ascii_lowercase().starts_with("doi:")
                || q.to_ascii_lowercase().contains("doi.org/10.")
            {
                "doi".to_string()
            } else if q.contains("://") || q.to_ascii_lowercase().starts_with("file:") || q.to_ascii_lowercase().starts_with("javascript:") || q.to_ascii_lowercase().starts_with("data:") {
                "url".to_string()
            } else {
                let digits: String = q.chars().filter(|c| c.is_ascii_digit() || *c == 'X' || *c == 'x').collect();
                if digits.len() == 10 || digits.len() == 13 {
                    "isbn".to_string()
                } else {
                    "url".to_string()
                }
            }
        }
    };

    match effective.as_str() {
        "doi" => fetch_doi(q, existing).await,
        "isbn" => fetch_isbn(q, existing).await,
        _ => fetch_url(q, existing).await,
    }
}
