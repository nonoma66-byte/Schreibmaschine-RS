use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value as JsonValue;
use toml::Value as TomlValue;

use crate::error::CoreError;

pub const SETTINGS_FILE_NAME: &str = "settings.toml";
pub const PLUGIN_CONFIGS_DIR_NAME: &str = "plugin_configs";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AtmosphereSettings {
    pub master_enabled: bool,
    pub sound_enabled: bool,
    pub volume: f32,
    pub sound_profile: String,
    pub ambience_enabled: bool,
    pub ambience_volume: f32,
    pub ambience_preset: String,
    pub bell_enabled: bool,
    pub bell_column: u32,
    pub ruler_visible: bool,
    pub ruler_style: String,
    pub mechanics_enabled: bool,
    pub recoil_enabled: bool,
    pub typewriter_mode: bool,
    pub focus_mode: bool,
    pub desk_decor_enabled: bool,
    pub ui_clicks_enabled: bool,
}

impl Default for AtmosphereSettings {
    fn default() -> Self {
        Self {
            master_enabled: true,
            sound_enabled: true,
            volume: 0.65,
            sound_profile: "mechanisch_klassisch".to_string(),
            ambience_enabled: false,
            ambience_volume: 0.25,
            ambience_preset: "auto".to_string(),
            bell_enabled: true,
            bell_column: 72,
            ruler_visible: true,
            ruler_style: "auto".to_string(),
            mechanics_enabled: true,
            recoil_enabled: true,
            typewriter_mode: false,
            focus_mode: false,
            desk_decor_enabled: true,
            ui_clicks_enabled: false,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct RulerButtonSlot {
    pub command: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct RulerButtonsSettings {
    pub left: Vec<RulerButtonSlot>,
    pub right: Vec<RulerButtonSlot>,
}

impl Default for RulerButtonsSettings {
    fn default() -> Self {
        Self {
            left: vec![
                RulerButtonSlot {
                    command: "format.heading1".to_string(),
                    label: "H1".to_string(),
                },
                RulerButtonSlot {
                    command: "format.bold".to_string(),
                    label: "B".to_string(),
                },
                RulerButtonSlot {
                    command: "format.italic".to_string(),
                    label: "I".to_string(),
                },
            ],
            right: vec![
                RulerButtonSlot {
                    command: "glyphen.open".to_string(),
                    label: "Ↄ".to_string(),
                },
                RulerButtonSlot {
                    command: "core.insertImage".to_string(),
                    label: "IMG".to_string(),
                },
                RulerButtonSlot {
                    command: "core.exportPdf".to_string(),
                    label: "PDF".to_string(),
                },
            ],
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct RulerSettings {
    pub buttons: RulerButtonsSettings,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecentEntry {
    pub kind: String,
    pub path: String,
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct EditorSettings {
    pub autosave_enabled: bool,
    pub autosave_delay_sec: u32,
    pub open_pdf_after_export: bool,
    pub show_invisible_chars: bool,
    pub nbsp_mode: String,
    pub soft_hyphen_mode: String,
    pub snapshot_max_count: u32,
    pub snapshot_min_interval_min: u32,
    pub last_export_preset: Option<String>,
    pub last_export_overrides: Option<crate::preset::ExportOverrides>,
    pub recent_items: Vec<RecentEntry>,
    pub page_guide_mode: String,
    pub normseite_chars: u32,
}

impl Default for EditorSettings {
    fn default() -> Self {
        Self {
            autosave_enabled: false,
            autosave_delay_sec: 15,
            open_pdf_after_export: true,
            show_invisible_chars: false,
            nbsp_mode: "tilde".to_string(),
            soft_hyphen_mode: "typst".to_string(),
            snapshot_max_count: 20,
            snapshot_min_interval_min: 10,
            last_export_preset: None,
            last_export_overrides: None,
            recent_items: Vec::new(),
            page_guide_mode: "standard".to_string(),
            normseite_chars: 1800,
        }
    }
}

/// Fügt einen Eintrag an den Anfang der Liste ein, dedupliziert anhand `path` und kürzt auf `max_items`.
pub fn push_recent_item(list: &mut Vec<RecentEntry>, entry: RecentEntry, max_items: usize) {
    if entry.path.trim().is_empty() {
        return;
    }
    list.retain(|item| item.path != entry.path);
    list.insert(0, entry);
    if max_items > 0 && list.len() > max_items {
        list.truncate(max_items);
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct UiSettings {
    pub custom_titlebar: bool,
    pub lock_key_style: String,
    pub caps_in_focus_mode: bool,
    pub paragraph_spotlight: bool,
    pub daily_word_goal: u32,
    pub reduced_effects: bool,
}

impl Default for UiSettings {
    fn default() -> Self {
        Self {
            custom_titlebar: true,
            lock_key_style: "auto".to_string(),
            caps_in_focus_mode: true,
            paragraph_spotlight: false,
            daily_word_goal: 0,
            reduced_effects: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ThemeSettings {
    pub auto_mode: String,
    pub day_theme: String,
    pub night_theme: String,
    pub day_start_hour: u8,
    pub night_start_hour: u8,
}

impl Default for ThemeSettings {
    fn default() -> Self {
        Self {
            auto_mode: "off".to_string(),
            day_theme: "papier-hell".to_string(),
            night_theme: "nacht".to_string(),
            day_start_hour: 7,
            night_start_hour: 20,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LookupSource {
    pub name: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct LektoratSettings {
    pub spell_lang: String,
    pub spell_squiggles: bool,
    pub repeat_window_words: u32,
    pub max_sentence_words: u32,
    pub smart_quotes_typing: bool,
    pub quote_ratio_warn_percent: u32,
    pub quote_min_words: u32,
    pub lookup: Vec<LookupSource>,
}

impl Default for LektoratSettings {
    fn default() -> Self {
        Self {
            spell_lang: "de_DE".to_string(),
            spell_squiggles: true,
            repeat_window_words: 25,
            max_sentence_words: 35,
            smart_quotes_typing: true,
            quote_ratio_warn_percent: 30,
            quote_min_words: 3,
            lookup: vec![
                LookupSource {
                    name: "Duden".to_string(),
                    url: "https://www.duden.de/suchen/dudenonline/{wort}".to_string(),
                },
                LookupSource {
                    name: "DWDS".to_string(),
                    url: "https://www.dwds.de/wb/{wort}".to_string(),
                },
                LookupSource {
                    name: "Wiktionary".to_string(),
                    url: "https://de.wiktionary.org/wiki/{wort}".to_string(),
                },
                LookupSource {
                    name: "Wikipedia".to_string(),
                    url: "https://de.wikipedia.org/wiki/Spezial:Suche?search={wort}".to_string(),
                },
            ],
        }
    }
}

fn percent_encode_component(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len() * 2);
    for b in raw.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            _ => {
                out.push('%');
                out.push_str(&format!("{b:02X}"));
            }
        }
    }
    out
}

/// Baut eine sichere `http://`/`https://`-Nachschlage-URL mit Prozent-Kodierung für `{wort}` / `{word}`.
pub fn build_lookup_url(template: &str, word: &str) -> Result<String, CoreError> {
    let trimmed = template.trim();
    if !(trimmed.starts_with("https://") || trimmed.starts_with("http://")) {
        return Err(CoreError::InvalidPath(
            "Nur http://- und https://-URLs sind für Nachschlagewerke erlaubt.".to_string(),
        ));
    }
    let clean_word = word.trim();
    if clean_word.is_empty() {
        return Err(CoreError::InvalidPath(
            "Bitte zuerst ein Wort markieren.".to_string(),
        ));
    }
    let encoded = percent_encode_component(clean_word);
    let url = if trimmed.contains("{wort}") || trimmed.contains("{word}") {
        trimmed
            .replace("{wort}", &encoded)
            .replace("{word}", &encoded)
    } else {
        format!("{trimmed}{encoded}")
    };
    Ok(url)
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ToolsSettings {
    pub ghostscript_path: String,
    pub pandoc_path: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DictationSettings {
    pub engine: String,
    pub model: String,
    pub language: String,
    pub mic_device: String,
    pub vad_silence_ms: u32,
    pub vad_threshold: f32,
    pub use_project_hotwords: bool,
    pub hotword_weight: f32,
    pub enable_commands: bool,
    pub push_to_talk: bool,
    pub import_denoise: bool,
    pub auto_unload_secs: u64,
}

impl Default for DictationSettings {
    fn default() -> Self {
        Self {
            engine: "parakeet".to_string(),
            model: "parakeet-tdt-0.6b-v3-int8".to_string(),
            language: "de".to_string(),
            mic_device: String::new(),
            vad_silence_ms: 600,
            vad_threshold: 0.45,
            use_project_hotwords: true,
            hotword_weight: 1.0,
            enable_commands: true,
            push_to_talk: false,
            import_denoise: true,
            auto_unload_secs: 300,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TextCoreSettings {
    pub t6_enabled: bool,
    pub t1_enabled: bool,
    pub t4_enabled: bool,
    pub t2_enabled: bool,
    pub t3_enabled: bool,
    pub t5_enabled: bool,
    pub t1_polish_dictation: bool,
    pub t1_min_confidence: f64,
    pub t4_min_confidence: f64,
    pub t4_min_margin: f64,
    pub t2_labels: Vec<String>,
    pub t2_threshold: f64,
    pub t5_use_onnx: bool,
    pub auto_unload_secs: u64,
    pub coordinate_with_dictation: bool,
    pub byom_selected_model: String,
    pub byom_temperature: f32,
}

impl Default for TextCoreSettings {
    fn default() -> Self {
        Self {
            t6_enabled: true,
            t1_enabled: true,
            t4_enabled: true,
            t2_enabled: true,
            t3_enabled: true,
            t5_enabled: true,
            t1_polish_dictation: false,
            t1_min_confidence: 0.78,
            t4_min_confidence: 0.82,
            t4_min_margin: 0.45,
            t2_labels: vec![
                "Person".to_string(),
                "Ort".to_string(),
                "Fachterminus".to_string(),
                "Institution".to_string(),
                "Historisches Ereignis".to_string(),
            ],
            t2_threshold: 0.45,
            t5_use_onnx: true,
            auto_unload_secs: 600,
            coordinate_with_dictation: true,
            byom_selected_model: String::new(),
            byom_temperature: 0.05,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GhostwriterSettings {
    pub enabled: bool,
    pub min_chars: usize,
    pub debounce_ms: u32,
    pub disable_in_focus: bool,
}

impl Default for GhostwriterSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            min_chars: 4,
            debounce_ms: 150,
            disable_in_focus: true,
        }
    }
}

pub const REGEX_PATTERNS_FILE_NAME: &str = "regex_patterns.toml";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct RegexFavorite {
    pub name: String,
    pub pattern: String,
    pub replacement: String,
    pub case_sensitive: bool,
    pub use_regex: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SearchHistoryStore {
    pub history: Vec<String>,
    pub favorites: Vec<RegexFavorite>,
}

/// Fügt einen Suchbegriff dedupliziert vorne in den Verlauf ein (Standard max. 20 Einträge).
pub fn push_search_history(store: &mut SearchHistoryStore, query: &str, max_items: usize) {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return;
    }
    store.history.retain(|h| h != trimmed);
    store.history.insert(0, trimmed.to_string());
    let limit = max_items.max(1);
    if store.history.len() > limit {
        store.history.truncate(limit);
    }
}

/// Lädt Suchverlauf & Regex-Favoriten aus `<data_dir>/regex_patterns.toml` (Portable-sicher).
pub fn load_search_store(data_dir: &Path) -> Result<SearchHistoryStore, CoreError> {
    let path = data_dir.join(REGEX_PATTERNS_FILE_NAME);
    if !path.exists() {
        return Ok(SearchHistoryStore::default());
    }
    let raw = fs::read_to_string(&path).map_err(|source| CoreError::Io {
        path: path.clone(),
        source,
    })?;
    let clean = raw.strip_prefix('\u{feff}').unwrap_or(&raw);
    toml::from_str(clean).map_err(|source| CoreError::TomlParse { path, source })
}

/// Speichert Suchverlauf & Regex-Favoriten in `<data_dir>/regex_patterns.toml`.
pub fn save_search_store(data_dir: &Path, store: &SearchHistoryStore) -> Result<(), CoreError> {
    if !data_dir.exists() {
        fs::create_dir_all(data_dir).map_err(|source| CoreError::Io {
            path: data_dir.to_path_buf(),
            source,
        })?;
    }
    let path = data_dir.join(REGEX_PATTERNS_FILE_NAME);
    let content = toml::to_string_pretty(store)?;
    fs::write(&path, content.as_bytes()).map_err(|source| CoreError::Io { path, source })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub active_theme: String,
    pub plugin_states: BTreeMap<String, bool>,
    pub atmosphere: AtmosphereSettings,
    pub editor: EditorSettings,
    pub ui: UiSettings,
    pub theme: ThemeSettings,
    pub ruler: RulerSettings,
    pub lektorat: LektoratSettings,
    pub tools: ToolsSettings,
    pub diktat: DictationSettings,
    pub text_core: TextCoreSettings,
    pub ghostwriter: GhostwriterSettings,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            active_theme: "papier-hell".to_string(),
            plugin_states: BTreeMap::new(),
            atmosphere: AtmosphereSettings::default(),
            editor: EditorSettings::default(),
            ui: UiSettings::default(),
            theme: ThemeSettings::default(),
            ruler: RulerSettings::default(),
            lektorat: LektoratSettings::default(),
            tools: ToolsSettings::default(),
            diktat: DictationSettings::default(),
            text_core: TextCoreSettings::default(),
            ghostwriter: GhostwriterSettings::default(),
        }
    }
}

/// Prüft, ob eine Theme- oder Plugin-ID ausschließlich sichere ASCII-Zeichen enthält.
pub fn validate_id(id: &str) -> Result<(), CoreError> {
    if id.is_empty()
        || !id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err(CoreError::InvalidPath(format!(
            "Ungültige ID '{id}': erlaubt sind nur ASCII-Buchstaben, Ziffern, '-' und '_'."
        )));
    }
    Ok(())
}

/// Lädt `<data_dir>/settings.toml` (oder liefert Standardwerte, falls noch nicht vorhanden).
pub fn load_settings(data_dir: &Path) -> Result<AppSettings, CoreError> {
    let path = data_dir.join(SETTINGS_FILE_NAME);
    if !path.exists() {
        return Ok(AppSettings::default());
    }
    let raw = fs::read_to_string(&path).map_err(|source| CoreError::Io {
        path: path.clone(),
        source,
    })?;
    let clean = raw.strip_prefix('\u{feff}').unwrap_or(&raw);
    toml::from_str(clean).map_err(|source| CoreError::TomlParse { path, source })
}

/// Speichert `<data_dir>/settings.toml` im menschenlesbaren TOML-Format.
pub fn save_settings(data_dir: &Path, settings: &AppSettings) -> Result<(), CoreError> {
    if !data_dir.exists() {
        fs::create_dir_all(data_dir).map_err(|source| CoreError::Io {
            path: data_dir.to_path_buf(),
            source,
        })?;
    }
    let path = data_dir.join(SETTINGS_FILE_NAME);
    let content = toml::to_string_pretty(settings)?;
    fs::write(&path, content.as_bytes()).map_err(|source| CoreError::Io { path, source })
}

/// Liest die Plugin-Konfiguration `<data_dir>/plugin_configs/<plugin_id>.toml` als JSON-Objekt.
pub fn read_plugin_config(data_dir: &Path, plugin_id: &str) -> Result<JsonValue, CoreError> {
    validate_id(plugin_id)?;
    let path = data_dir
        .join(PLUGIN_CONFIGS_DIR_NAME)
        .join(format!("{plugin_id}.toml"));
    if !path.exists() {
        return Ok(JsonValue::Object(serde_json::Map::new()));
    }
    let raw = fs::read_to_string(&path).map_err(|source| CoreError::Io {
        path: path.clone(),
        source,
    })?;
    let clean = raw.strip_prefix('\u{feff}').unwrap_or(&raw);
    let parsed: TomlValue = toml::from_str(clean).map_err(|source| CoreError::TomlParse {
        path,
        source,
    })?;
    Ok(serde_json::to_value(parsed)?)
}

fn strip_json_nulls(value: &JsonValue) -> Option<JsonValue> {
    match value {
        JsonValue::Null => None,
        JsonValue::Object(map) => {
            let mut clean = serde_json::Map::new();
            for (k, v) in map {
                if let Some(cv) = strip_json_nulls(v) {
                    clean.insert(k.clone(), cv);
                }
            }
            Some(JsonValue::Object(clean))
        }
        JsonValue::Array(items) => Some(JsonValue::Array(
            items.iter().filter_map(strip_json_nulls).collect(),
        )),
        other => Some(other.clone()),
    }
}

/// Speichert eine Plugin-Konfiguration lesbar als `<data_dir>/plugin_configs/<plugin_id>.toml`.
/// JSON-`null`-Werte werden entfernt, da TOML kein `null` kennt.
pub fn write_plugin_config(
    data_dir: &Path,
    plugin_id: &str,
    value: &JsonValue,
) -> Result<(), CoreError> {
    validate_id(plugin_id)?;
    let cfg_dir = data_dir.join(PLUGIN_CONFIGS_DIR_NAME);
    if !cfg_dir.exists() {
        fs::create_dir_all(&cfg_dir).map_err(|source| CoreError::Io {
            path: cfg_dir.clone(),
            source,
        })?;
    }

    let sanitized = strip_json_nulls(value).unwrap_or_else(|| JsonValue::Object(Default::default()));
    let toml_val = TomlValue::try_from(sanitized)
        .map_err(|err| CoreError::InvalidPath(format!("Konfiguration nicht nach TOML konvertierbar: {err}")))?;
    let content = toml::to_string_pretty(&toml_val)?;

    let path = cfg_dir.join(format!("{plugin_id}.toml"));
    fs::write(&path, content.as_bytes()).map_err(|source| CoreError::Io { path, source })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_settings_is_backward_compatible_without_ui_or_theme_sections() {
        let old_toml = r#"
active_theme = "nacht"
"#;
        let parsed: AppSettings = toml::from_str(old_toml).unwrap();
        assert_eq!(parsed.active_theme, "nacht");
        assert!(parsed.ui.custom_titlebar);
        assert_eq!(parsed.ui.lock_key_style, "auto");
        assert!(parsed.ui.caps_in_focus_mode);
        assert!(!parsed.ui.paragraph_spotlight);
        assert_eq!(parsed.ui.daily_word_goal, 0);
        assert!(!parsed.ui.reduced_effects);
        assert_eq!(parsed.theme.auto_mode, "off");
        assert_eq!(parsed.theme.day_theme, "papier-hell");
        assert_eq!(parsed.theme.night_theme, "nacht");
        assert_eq!(parsed.theme.day_start_hour, 7);
        assert_eq!(parsed.theme.night_start_hour, 20);
    }

    #[test]
    fn app_settings_roundtrips_ui_and_theme_sections() {
        let mut settings = AppSettings::default();
        settings.ui.custom_titlebar = false;
        settings.ui.lock_key_style = "hud".to_string();
        settings.ui.paragraph_spotlight = true;
        settings.ui.daily_word_goal = 1200;
        settings.ui.reduced_effects = true;
        settings.theme.auto_mode = "schedule".to_string();
        settings.theme.day_start_hour = 6;
        settings.theme.night_start_hour = 21;

        let encoded = toml::to_string_pretty(&settings).unwrap();
        let decoded: AppSettings = toml::from_str(&encoded).unwrap();
        assert!(!decoded.ui.custom_titlebar);
        assert_eq!(decoded.ui.lock_key_style, "hud");
        assert!(decoded.ui.paragraph_spotlight);
        assert_eq!(decoded.ui.daily_word_goal, 1200);
        assert!(decoded.ui.reduced_effects);
        assert_eq!(decoded.theme.auto_mode, "schedule");
        assert_eq!(decoded.theme.day_start_hour, 6);
        assert_eq!(decoded.theme.night_start_hour, 21);
    }

    #[test]
    fn app_settings_roundtrips_spec009_ruler_buttons_and_atmosphere_flags() {
        let mut settings = AppSettings::default();
        assert!(settings.atmosphere.desk_decor_enabled);
        assert!(!settings.atmosphere.ui_clicks_enabled);
        assert_eq!(settings.ruler.buttons.left.len(), 3);
        assert_eq!(settings.ruler.buttons.right.len(), 3);

        settings.atmosphere.desk_decor_enabled = false;
        settings.atmosphere.ui_clicks_enabled = true;
        settings.ruler.buttons.left[0] = RulerButtonSlot {
            command: "core.saveFile".to_string(),
            label: "S".to_string(),
        };

        let encoded = toml::to_string_pretty(&settings).unwrap();
        let decoded: AppSettings = toml::from_str(&encoded).unwrap();
        assert!(!decoded.atmosphere.desk_decor_enabled);
        assert!(decoded.atmosphere.ui_clicks_enabled);
        assert_eq!(decoded.ruler.buttons.left[0].command, "core.saveFile");
        assert_eq!(decoded.ruler.buttons.left[0].label, "S");
    }

    #[test]
    fn lektorat_settings_defaults_and_lookup_url_encoding() {
        let settings: AppSettings = toml::from_str("active_theme = \"papier-hell\"\n").unwrap();
        assert_eq!(settings.lektorat.lookup.len(), 4);
        assert_eq!(settings.lektorat.lookup[0].name, "Duden");

        let url = build_lookup_url("https://www.duden.de/suchen/dudenonline/{wort}", "Übergang Straße").unwrap();
        assert_eq!(
            url,
            "https://www.duden.de/suchen/dudenonline/%C3%9Cbergang%20Stra%C3%9Fe"
        );
        assert!(build_lookup_url("javascript:alert(1)", "Test").is_err());
    }
}
