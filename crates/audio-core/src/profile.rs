use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use hound::{SampleFormat, WavReader};
use serde::{Deserialize, Serialize};

use crate::dsp::{
    build_channel_variations, build_double_tap_channels, i16_to_f32, interleave_channels,
    synthesize_fallback_key, Rng64,
};
use crate::engine::KeySoundKind;

pub const PROFILE_MANIFEST_NAME: &str = "profile.toml";
const DEFAULT_SAMPLE_RATE: u32 = 44_100;
const VARIATION_COUNT: usize = 6;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SoundProfileManifest {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct DiscoveredSoundProfile {
    pub id: String,
    pub name: String,
    pub description: String,
    pub source: String,
    #[serde(skip_serializing)]
    pub dir: PathBuf,
}

#[derive(Debug, Clone)]
pub struct SampleClip {
    pub channels: u16,
    pub sample_rate: u32,
    pub samples: Vec<f32>,
}

/// Vorab im RAM dekodierte & organisch variierte Samples eines aktiven Sound-Profils.
#[derive(Debug, Clone)]
pub struct LoadedSoundBank {
    pub profile_id: String,
    pub chars: Vec<SampleClip>,
    pub spaces: Vec<SampleClip>,
    pub enters: Vec<SampleClip>,
    pub backspaces: Vec<SampleClip>,
    pub bell: SampleClip,
}

fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

fn scan_dir(dir: &Path, source: &str, out: &mut BTreeMap<String, DiscoveredSoundProfile>) {
    if !dir.is_dir() {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let manifest_path = path.join(PROFILE_MANIFEST_NAME);
        if !manifest_path.is_file() {
            continue;
        }
        let Ok(raw) = fs::read_to_string(&manifest_path) else {
            continue;
        };
        let clean = raw.strip_prefix('\u{feff}').unwrap_or(&raw);
        let Ok(manifest) = toml::from_str::<SoundProfileManifest>(clean) else {
            continue;
        };
        if !is_valid_id(&manifest.id) {
            continue;
        }
        out.insert(
            manifest.id.clone(),
            DiscoveredSoundProfile {
                id: manifest.id,
                name: manifest.name,
                description: manifest.description,
                source: source.to_string(),
                dir: path,
            },
        );
    }
}

/// 2-Ebenen-Scan: Built-in (`assets/sounds/`) + Benutzer (`<data_dir>/sounds/`).
pub fn scan_sound_profiles(builtin_dir: &Path, user_dir: &Path) -> Vec<DiscoveredSoundProfile> {
    let mut map = BTreeMap::new();
    scan_dir(builtin_dir, "builtin", &mut map);
    scan_dir(user_dir, "user", &mut map);

    let mut list: Vec<DiscoveredSoundProfile> = map.into_values().collect();
    list.sort_by(|a, b| {
        let rank = |id: &str| if id == "mechanisch_klassisch" { 0 } else { 1 };
        rank(&a.id)
            .cmp(&rank(&b.id))
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    list
}

fn read_wav_channels(path: &Path) -> Result<(u32, Vec<Vec<f32>>), String> {
    let mut reader = WavReader::open(path)
        .map_err(|e| format!("WAV '{}' konnte nicht geöffnet werden: {e}", path.display()))?;
    let spec = reader.spec();
    let channels = spec.channels.max(1) as usize;
    let mut ch_bufs: Vec<Vec<f32>> = vec![Vec::new(); channels];

    match (spec.sample_format, spec.bits_per_sample) {
        (SampleFormat::Int, 16) => {
            for (idx, s) in reader.samples::<i16>().enumerate() {
                ch_bufs[idx % channels].push(i16_to_f32(s.map_err(|e| e.to_string())?));
            }
        }
        (SampleFormat::Int, bits) => {
            let max_val = ((1i64 << (bits.saturating_sub(1).min(31))) as f32).max(1.0);
            for (idx, s) in reader.samples::<i32>().enumerate() {
                ch_bufs[idx % channels].push((s.map_err(|e| e.to_string())? as f32) / max_val);
            }
        }
        (SampleFormat::Float, _) => {
            for (idx, s) in reader.samples::<f32>().enumerate() {
                ch_bufs[idx % channels].push(s.map_err(|e| e.to_string())?);
            }
        }
    }

    Ok((spec.sample_rate.max(8000), ch_bufs))
}

fn to_clips(channels: u16, sample_rate: u32, buffers: Vec<Vec<f32>>) -> Vec<SampleClip> {
    buffers
        .into_iter()
        .map(|samples| SampleClip {
            channels: channels.max(1),
            sample_rate,
            samples,
        })
        .collect()
}

impl LoadedSoundBank {
    /// Lädt ein Sound-Profil in den RAM oder erzeugt automatisch einen taktilen DSP-Fallback.
    pub fn load(profile_id: &str, profile_dir: Option<&Path>) -> Self {
        let load_opt = |name: &str| -> Option<(u32, Vec<Vec<f32>>)> {
            let dir = profile_dir?;
            let path = dir.join(name);
            if !path.is_file() {
                return None;
            }
            read_wav_channels(&path).ok()
        };

        let (key_sr, key_base) = load_opt("key.wav").unwrap_or_else(|| {
            (
                DEFAULT_SAMPLE_RATE,
                vec![synthesize_fallback_key(
                    KeySoundKind::Char,
                    DEFAULT_SAMPLE_RATE,
                    11,
                )],
            )
        });
        let key_ch = key_base.len().max(1) as u16;

        let chars = to_clips(
            key_ch,
            key_sr,
            build_channel_variations(&key_base, key_sr, VARIATION_COUNT, 1.0, 0.03, 0.92, 101),
        );

        let spaces = if let Some((sr, buf)) = load_opt("space.wav") {
            let ch = buf.len().max(1) as u16;
            to_clips(
                ch,
                sr,
                build_channel_variations(&buf, sr, VARIATION_COUNT, 1.0, 0.03, 0.95, 202),
            )
        } else {
            to_clips(
                key_ch,
                key_sr,
                build_channel_variations(&key_base, key_sr, VARIATION_COUNT, 0.80, 0.03, 0.98, 202),
            )
        };

        let enters = if let Some((sr, buf)) = load_opt("enter.wav") {
            let ch = buf.len().max(1) as u16;
            to_clips(
                ch,
                sr,
                build_channel_variations(&buf, sr, 4, 1.0, 0.03, 1.0, 303),
            )
        } else {
            let double = build_double_tap_channels(&key_base, key_sr, 38.0, 0.95);
            to_clips(
                key_ch,
                key_sr,
                build_channel_variations(&double, key_sr, 4, 0.96, 0.03, 1.0, 303),
            )
        };

        let backspaces = if let Some((sr, buf)) = load_opt("backspace.wav") {
            let ch = buf.len().max(1) as u16;
            to_clips(
                ch,
                sr,
                build_channel_variations(&buf, sr, 4, 1.0, 0.03, 0.85, 404),
            )
        } else {
            to_clips(
                key_ch,
                key_sr,
                build_channel_variations(&key_base, key_sr, 4, 1.15, 0.03, 0.72, 404),
            )
        };

        let bell = if let Some((sr, buf)) = load_opt("bell.wav") {
            SampleClip {
                channels: buf.len().max(1) as u16,
                sample_rate: sr,
                samples: interleave_channels(&buf),
            }
        } else {
            SampleClip {
                channels: 1,
                sample_rate: DEFAULT_SAMPLE_RATE,
                samples: synthesize_fallback_key(KeySoundKind::Bell, DEFAULT_SAMPLE_RATE, 505),
            }
        };

        Self {
            profile_id: profile_id.to_string(),
            chars,
            spaces,
            enters,
            backspaces,
            bell,
        }
    }

    pub fn pick(&self, kind: KeySoundKind, step: usize) -> &SampleClip {
        match kind {
            KeySoundKind::Char => &self.chars[step % self.chars.len()],
            KeySoundKind::Space => &self.spaces[step % self.spaces.len()],
            KeySoundKind::Enter => &self.enters[step % self.enters.len()],
            KeySoundKind::Backspace => &self.backspaces[step % self.backspaces.len()],
            KeySoundKind::Bell => &self.bell,
        }
    }

    /// Wählt eine Variation zufällig ohne direkte Wiederholung des vorherigen Index.
    pub fn pick_random(
        &self,
        kind: KeySoundKind,
        rng: &mut Rng64,
        last_idx: &mut Option<usize>,
    ) -> &SampleClip {
        let list = match kind {
            KeySoundKind::Char => &self.chars,
            KeySoundKind::Space => &self.spaces,
            KeySoundKind::Enter => &self.enters,
            KeySoundKind::Backspace => &self.backspaces,
            KeySoundKind::Bell => return &self.bell,
        };
        let n = list.len();
        let idx = if n <= 1 {
            0
        } else {
            let mut pick = (rng.next_u64() as usize) % n;
            if Some(pick) == *last_idx {
                pick = (pick + 1 + ((rng.next_u64() as usize) % (n - 1))) % n;
            }
            pick
        };
        *last_idx = Some(idx);
        &list[idx]
    }
}
