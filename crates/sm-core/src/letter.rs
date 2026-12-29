use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use chrono::Local;
use serde::{Deserialize, Serialize};

use crate::error::CoreError;
use crate::settings::validate_id;

pub const BRIEF_PROFILES_FILE_NAME: &str = "brief_profile.toml";
const ALLOWED_LETTER_IMAGE_EXTS: &[&str] = &["png", "jpg", "jpeg", "svg", "webp", "gif", "bmp"];
const MAX_LETTER_ASSET_BYTES: u64 = 25 * 1024 * 1024;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct LetterProfile {
    pub id: String,
    pub label: String,
    pub name: String,
    pub return_address: String,
    pub sender_block: String,
    pub phone: String,
    pub email: String,
    pub bank: String,
    pub logo: String,
    pub signature: String,
    pub footer_columns: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LetterProfileStore {
    #[serde(default)]
    pub profile: Vec<LetterProfile>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct LetterMeta {
    pub profile_id: String,
    pub recipient: String,
    pub date: String,
    pub subject: String,
    pub your_ref: String,
    pub our_ref: String,
    pub attachments: String,
    pub show_window_guide: bool,
}

impl LetterMeta {
    pub fn is_empty(&self) -> bool {
        self.profile_id.trim().is_empty()
            && self.recipient.trim().is_empty()
            && self.date.trim().is_empty()
            && self.subject.trim().is_empty()
            && self.your_ref.trim().is_empty()
            && self.our_ref.trim().is_empty()
            && self.attachments.trim().is_empty()
            && !self.show_window_guide
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct EffectiveLetterConfig {
    pub profile_id: String,
    pub label: String,
    pub name: String,
    pub return_address: String,
    pub sender_block: String,
    pub phone: String,
    pub email: String,
    pub bank: String,
    pub logo_path: String,
    pub signature_path: String,
    pub footer_columns: Vec<String>,
    pub recipient: String,
    pub date: String,
    pub subject: String,
    pub your_ref: String,
    pub our_ref: String,
    pub attachments: String,
    pub show_window_guide: bool,
}

fn slugify_profile_id(raw: &str) -> String {
    let mut out = String::new();
    let mut prev_sep = false;
    for ch in raw.trim().to_lowercase().chars() {
        let mapped = match ch {
            'ä' => "ae",
            'ö' => "oe",
            'ü' => "ue",
            'ß' => "ss",
            _ => {
                if ch.is_ascii_alphanumeric() {
                    out.push(ch);
                    prev_sep = false;
                } else if !out.is_empty() && !prev_sep {
                    out.push('_');
                    prev_sep = true;
                }
                continue;
            }
        };
        out.push_str(mapped);
        prev_sep = false;
    }
    let trimmed = out.trim_matches('_').to_string();
    if trimmed.is_empty() {
        "profil".to_string()
    } else {
        trimmed.chars().take(48).collect()
    }
}

fn profiles_path(data_dir: &Path) -> PathBuf {
    data_dir.join(BRIEF_PROFILES_FILE_NAME)
}

/// Lädt alle Absender-/Fußzeilen-Profile aus `<data_dir>/brief_profile.toml`.
pub fn load_letter_profiles(data_dir: &Path) -> Result<Vec<LetterProfile>, CoreError> {
    let path = profiles_path(data_dir);
    if !path.is_file() {
        return Ok(Vec::new());
    }
    let raw = fs::read_to_string(&path).map_err(|source| CoreError::Io {
        path: path.clone(),
        source,
    })?;
    let clean = raw.strip_prefix('\u{feff}').unwrap_or(&raw);
    let store: LetterProfileStore = toml::from_str(clean).map_err(|source| CoreError::TomlParse {
        path,
        source,
    })?;
    Ok(store.profile)
}

/// Speichert alle Absender-/Fußzeilen-Profile in `<data_dir>/brief_profile.toml`.
pub fn save_letter_profiles(data_dir: &Path, profiles: &[LetterProfile]) -> Result<(), CoreError> {
    if !data_dir.exists() {
        fs::create_dir_all(data_dir).map_err(|source| CoreError::Io {
            path: data_dir.to_path_buf(),
            source,
        })?;
    }

    let mut seen = HashSet::new();
    for p in profiles {
        validate_id(&p.id)?;
        if !seen.insert(p.id.as_str()) {
            return Err(CoreError::InvalidPath(format!(
                "Doppelte Profil-ID '{}' in {BRIEF_PROFILES_FILE_NAME}.",
                p.id
            )));
        }
    }

    let store = LetterProfileStore {
        profile: profiles.to_vec(),
    };
    let serialized = toml::to_string_pretty(&store)
        .map_err(|e| CoreError::InvalidPath(format!("TOML-Serialisierung fehlgeschlagen: {e}")))?;
    let path = profiles_path(data_dir);
    fs::write(&path, serialized).map_err(|source| CoreError::Io { path, source })?;
    Ok(())
}

/// Legt ein Profil neu an oder aktualisiert es anhand seiner `id`.
pub fn upsert_letter_profile(
    data_dir: &Path,
    mut profile: LetterProfile,
) -> Result<Vec<LetterProfile>, CoreError> {
    let mut profiles = load_letter_profiles(data_dir)?;
    profile.id = profile.id.trim().to_string();
    if profile.id.is_empty() {
        let base_src = if !profile.label.trim().is_empty() {
            profile.label.as_str()
        } else {
            profile.name.as_str()
        };
        let base = slugify_profile_id(base_src);
        let mut candidate = base.clone();
        let mut n = 2usize;
        while profiles.iter().any(|p| p.id == candidate) {
            candidate = format!("{base}_{n}");
            n += 1;
        }
        profile.id = candidate;
    } else {
        validate_id(&profile.id)?;
    }

    if profile.label.trim().is_empty() {
        profile.label = if !profile.name.trim().is_empty() {
            profile.name.trim().to_string()
        } else {
            profile.id.clone()
        };
    }

    if let Some(existing) = profiles.iter_mut().find(|p| p.id == profile.id) {
        *existing = profile;
    } else {
        profiles.push(profile);
    }
    save_letter_profiles(data_dir, &profiles)?;
    Ok(profiles)
}

/// Dupliziert ein vorhandenes Absender-Profil mit eindeutiger ID.
pub fn duplicate_letter_profile(
    data_dir: &Path,
    id: &str,
) -> Result<(LetterProfile, Vec<LetterProfile>), CoreError> {
    validate_id(id)?;
    let mut profiles = load_letter_profiles(data_dir)?;
    let source = profiles
        .iter()
        .find(|p| p.id == id)
        .cloned()
        .ok_or_else(|| CoreError::InvalidPath(format!("Absender-Profil '{id}' nicht gefunden.")))?;

    let base = format!("{id}_kopie");
    let mut new_id = base.clone();
    let mut n = 2usize;
    while profiles.iter().any(|p| p.id == new_id) {
        new_id = format!("{base}_{n}");
        n += 1;
    }

    let mut copy = source;
    copy.id = new_id;
    let base_label = if copy.label.trim().is_empty() {
        id.to_string()
    } else {
        copy.label.trim().to_string()
    };
    copy.label = format!("{base_label} (Kopie)");
    profiles.push(copy.clone());
    save_letter_profiles(data_dir, &profiles)?;
    Ok((copy, profiles))
}

/// Löscht ein Absender-Profil anhand seiner `id`.
pub fn delete_letter_profile(data_dir: &Path, id: &str) -> Result<Vec<LetterProfile>, CoreError> {
    validate_id(id)?;
    let mut profiles = load_letter_profiles(data_dir)?;
    let before = profiles.len();
    profiles.retain(|p| p.id != id);
    if profiles.len() == before {
        return Err(CoreError::InvalidPath(format!(
            "Absender-Profil '{id}' nicht gefunden."
        )));
    }
    save_letter_profiles(data_dir, &profiles)?;
    Ok(profiles)
}

fn try_stage_letter_image(
    raw_path: &str,
    virtual_stem: &str,
    project_dir: Option<&Path>,
    data_dir: &Path,
    assets: &mut HashMap<String, Vec<u8>>,
) -> String {
    let trimmed = raw_path.trim();
    if trimmed.is_empty() {
        return String::new();
    }

    let candidate = {
        let p = Path::new(trimmed);
        if p.is_absolute() {
            if p.is_file() {
                Some(p.to_path_buf())
            } else {
                None
            }
        } else if let Some(proj) = project_dir {
            let pp = proj.join(p);
            if pp.is_file() {
                Some(pp)
            } else {
                let dp = data_dir.join(p);
                dp.is_file().then_some(dp)
            }
        } else {
            let dp = data_dir.join(p);
            dp.is_file().then_some(dp)
        }
    };

    let Some(file_path) = candidate else {
        return String::new();
    };

    let ext = file_path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .unwrap_or_default();
    if !ALLOWED_LETTER_IMAGE_EXTS.contains(&ext.as_str()) {
        return String::new();
    }

    let Ok(meta) = fs::metadata(&file_path) else {
        return String::new();
    };
    if !meta.is_file() || meta.len() > MAX_LETTER_ASSET_BYTES {
        return String::new();
    }
    let Ok(bytes) = fs::read(&file_path) else {
        return String::new();
    };

    let rel_key = format!("{virtual_stem}.{ext}");
    assets.insert(rel_key.clone(), bytes);
    format!("/{rel_key}")
}

/// Kombiniert Briefkopf-Metadaten mit dem gewählten Absender-Profil und staged Logo/Unterschrift.
pub fn resolve_letter_config(
    meta: &LetterMeta,
    profiles: &[LetterProfile],
    project_dir: Option<&Path>,
    data_dir: &Path,
) -> (EffectiveLetterConfig, HashMap<String, Vec<u8>>) {
    let mut assets = HashMap::new();
    let profile = if meta.profile_id.trim().is_empty() {
        None
    } else {
        profiles.iter().find(|p| p.id == meta.profile_id.trim())
    };

    let (
        profile_id,
        label,
        name,
        return_address,
        sender_block,
        phone,
        email,
        bank,
        logo_path,
        signature_path,
        footer_columns,
    ) = if let Some(p) = profile {
        let logo = try_stage_letter_image(&p.logo, "__sm_letter_logo", project_dir, data_dir, &mut assets);
        let sig = try_stage_letter_image(&p.signature, "__sm_letter_sig", project_dir, data_dir, &mut assets);
        let mut cols: Vec<String> = p
            .footer_columns
            .iter()
            .map(|c| c.trim().to_string())
            .collect();
        while cols.last().is_some_and(|s| s.is_empty()) {
            cols.pop();
        }
        (
            p.id.clone(),
            p.label.clone(),
            p.name.clone(),
            p.return_address.clone(),
            p.sender_block.clone(),
            p.phone.clone(),
            p.email.clone(),
            p.bank.clone(),
            logo,
            sig,
            cols,
        )
    } else {
        (
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            Vec::new(),
        )
    };

    let cfg = EffectiveLetterConfig {
        profile_id,
        label,
        name,
        return_address,
        sender_block,
        phone,
        email,
        bank,
        logo_path,
        signature_path,
        footer_columns,
        recipient: meta.recipient.trim().to_string(),
        date: meta.date.trim().to_string(),
        subject: meta.subject.trim().to_string(),
        your_ref: meta.your_ref.trim().to_string(),
        our_ref: meta.our_ref.trim().to_string(),
        attachments: meta.attachments.trim().to_string(),
        show_window_guide: meta.show_window_guide,
    };

    (cfg, assets)
}

fn format_german_today() -> String {
    let now = Local::now();
    let month_name = match now.format("%m").to_string().as_str() {
        "01" => "Januar",
        "02" => "Februar",
        "03" => "März",
        "04" => "April",
        "05" => "Mai",
        "06" => "Juni",
        "07" => "Juli",
        "08" => "August",
        "09" => "September",
        "10" => "Oktober",
        "11" => "November",
        "12" => "Dezember",
        _ => "",
    };
    let day: u32 = now.format("%d").to_string().parse().unwrap_or(1);
    let year = now.format("%Y");
    format!("{day}. {month_name} {year}")
}

/// Erzeugt eine realistische DIN-5008-Blindtext-Sichtprobe für die `F5`-Vorschau.
pub fn build_blindtext_letter_sample(
    profile: Option<&LetterProfile>,
    show_window_guide: bool,
) -> (LetterMeta, String) {
    let sender_name = profile
        .map(|p| p.name.trim())
        .filter(|s| !s.is_empty())
        .unwrap_or("Max Mustermann");

    let meta = LetterMeta {
        profile_id: profile.map(|p| p.id.clone()).unwrap_or_default(),
        recipient: "Frau Dr. Erika Musterfrau\nArchivstraße 14\n06844 Dessau-Roßlau".to_string(),
        date: format_german_today(),
        subject: "Sichtprobe Ihrer DIN-5008-Briefvorlage".to_string(),
        your_ref: "AZ 14/2026".to_string(),
        our_ref: "SM-018".to_string(),
        attachments: "Musterblatt (1 Seite)".to_string(),
        show_window_guide,
    };

    let body = format!(
        "Sehr geehrte Frau Dr. Musterfrau,\n\n\
         dieser Musterbrief dient zur schnellen Sichtprobe Ihrer Briefvorlage in der \
         Papier-Lesevorschau. Prüfen Sie bitte, ob das Anschriftenfeld sauber im \
         gestrichelten DIN-5008-Sichtfenster sitzt und ob Kopf- sowie Fußzeile ausgewogen \
         auf der Seite stehen.\n\n\
         Alle Angaben, Ränder und Falzmarken lassen sich jederzeit im Briefkopf-Editor \
         oder direkt in den erzeugten Klartextdateien anpassen. Der Fließtext bleibt \
         vollständig von Formatierungsanweisungen frei und lässt sich auch in Jahrzehnten \
         ohne Spezialsoftware weiterbearbeiten.\n\n\
         Mit freundlichen Grüßen\n\n\
         {sender_name}\n"
    );

    (meta, body)
}
