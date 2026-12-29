use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::{self, Sender};
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

use rodio::buffer::SamplesBuffer;
use rodio::{OutputStream, OutputStreamHandle, Sink, Source};
use serde::{Deserialize, Serialize};

use crate::ambience::{normalize_ambience_preset, synthesize_ambience_stereo};
use crate::dsp::{synthesize_ui_click, Rng64, UiClickStyle};
use crate::profile::{scan_sound_profiles, LoadedSoundBank};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum KeySoundKind {
    Char,
    Space,
    Enter,
    Backspace,
    Bell,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AudioConfig {
    pub enabled: bool,
    pub volume: f32,
    pub profile: String,
    pub ambience_enabled: bool,
    pub ambience_volume: f32,
    pub ambience_preset: String,
    pub ui_clicks_enabled: bool,
}

impl Default for AudioConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            volume: 0.65,
            profile: "mechanisch_klassisch".to_string(),
            ambience_enabled: false,
            ambience_volume: 0.25,
            ambience_preset: "soft_room".to_string(),
            ui_clicks_enabled: false,
        }
    }
}

enum AudioCmd {
    TriggerKey(KeySoundKind),
    TriggerUiClick(UiClickStyle),
    SetAmbienceDuck(bool),
    SetConfig {
        config: AudioConfig,
        builtin_dir: PathBuf,
        user_dir: PathBuf,
    },
}

/// Thread-sichere, nicht-blockierende Audio-Engine auf eigenem OS-Thread.
/// Fällt bei fehlendem Ausgabegerät still zurück (kein Absturz).
#[derive(Clone)]
pub struct AudioEngine {
    tx: Sender<AudioCmd>,
}

impl Default for AudioEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl AudioEngine {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel::<AudioCmd>();

        let _ = thread::Builder::new()
            .name("sm-audio".to_string())
            .spawn(move || run_audio_thread(rx));

        Self { tx }
    }

    pub fn trigger_key(&self, kind: KeySoundKind) {
        let _ = self.tx.send(AudioCmd::TriggerKey(kind));
    }

    pub fn trigger_ui_click(&self, style: UiClickStyle) {
        let _ = self.tx.send(AudioCmd::TriggerUiClick(style));
    }

    pub fn set_config(&self, config: AudioConfig, builtin_dir: PathBuf, user_dir: PathBuf) {
        let _ = self.tx.send(AudioCmd::SetConfig {
            config,
            builtin_dir,
            user_dir,
        });
    }

    /// Blendet laufende Ambience-Kulissen während des Diktats sanft ab bzw. wieder ein (Spec 020).
    pub fn set_ambience_duck(&self, ducked: bool) {
        let _ = self.tx.send(AudioCmd::SetAmbienceDuck(ducked));
    }
}

fn ensure_output(
    stream_slot: &mut Option<(OutputStream, OutputStreamHandle)>,
) -> Option<&OutputStreamHandle> {
    if stream_slot.is_none() {
        if let Ok(pair) = OutputStream::try_default() {
            *stream_slot = Some(pair);
        }
    }
    stream_slot.as_ref().map(|(_, h)| h)
}

fn run_audio_thread(rx: mpsc::Receiver<AudioCmd>) {
    let mut stream_slot: Option<(OutputStream, OutputStreamHandle)> = None;
    let mut config = AudioConfig::default();
    let mut bank = LoadedSoundBank::load(&config.profile, None);
    let mut bank_loaded_from_disk = false;
    let mut ambience_sink: Option<Sink> = None;
    let mut ambience_ducked = false;
    let mut ambience_cache: HashMap<String, Vec<f32>> = HashMap::new();
    let mut active_ambience_preset: Option<String> = None;
    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x5A17_9C31);
    let mut rng = Rng64::new(seed);
    let mut last_indices: [Option<usize>; 4] = [None; 4];

    while let Ok(cmd) = rx.recv() {
        match cmd {
            AudioCmd::SetAmbienceDuck(ducked) => {
                ambience_ducked = ducked;
                if let Some(sink) = ambience_sink.as_ref() {
                    let target = if ambience_ducked {
                        (config.ambience_volume * 0.08).clamp(0.0, 1.0)
                    } else {
                        config.ambience_volume
                    };
                    sink.set_volume(target);
                }
            }
            AudioCmd::SetConfig {
                config: next_cfg,
                builtin_dir,
                user_dir,
            } => {
                let profile_changed = next_cfg.profile != config.profile;
                config = next_cfg;
                config.volume = config.volume.clamp(0.0, 1.0);
                config.ambience_volume = config.ambience_volume.clamp(0.0, 1.0);
                let target_preset = normalize_ambience_preset(&config.ambience_preset).to_string();
                config.ambience_preset = target_preset.clone();

                if profile_changed || !bank_loaded_from_disk {
                    let profiles = scan_sound_profiles(&builtin_dir, &user_dir);
                    let dir = profiles
                        .iter()
                        .find(|p| p.id == config.profile)
                        .map(|p| p.dir.as_path());
                    bank = LoadedSoundBank::load(&config.profile, dir);
                    bank_loaded_from_disk = true;
                    last_indices = [None; 4];
                }

                // Stereo-Ambience-Loop steuern (24 s = gerades Vielfaches für Standuhr-Pendel)
                if config.ambience_enabled && config.ambience_volume > 0.005 {
                    let needs_restart = active_ambience_preset.as_deref()
                        != Some(target_preset.as_str())
                        || ambience_sink.is_none();
                    if needs_restart {
                        if let Some(old) = ambience_sink.take() {
                            old.stop();
                        }
                        if let Some(handle) = ensure_output(&mut stream_slot) {
                            let samples = ambience_cache
                                .entry(target_preset.clone())
                                .or_insert_with(|| {
                                    synthesize_ambience_stereo(&target_preset, 44_100, 24.0, 42)
                                })
                                .clone();
                            if let Ok(sink) = Sink::try_new(handle) {
                                let vol = if ambience_ducked {
                                    (config.ambience_volume * 0.08).clamp(0.0, 1.0)
                                } else {
                                    config.ambience_volume
                                };
                                sink.set_volume(vol);
                                sink.append(
                                    SamplesBuffer::new(2, 44_100, samples).repeat_infinite(),
                                );
                                ambience_sink = Some(sink);
                                active_ambience_preset = Some(target_preset);
                            }
                        }
                    } else if let Some(sink) = ambience_sink.as_ref() {
                        let vol = if ambience_ducked {
                            (config.ambience_volume * 0.08).clamp(0.0, 1.0)
                        } else {
                            config.ambience_volume
                        };
                        sink.set_volume(vol);
                    }
                } else {
                    if let Some(sink) = ambience_sink.take() {
                        sink.stop();
                    }
                    active_ambience_preset = None;
                }
            }
            AudioCmd::TriggerKey(kind) => {
                if !config.enabled || config.volume <= 0.005 {
                    continue;
                }
                let Some(handle) = ensure_output(&mut stream_slot) else {
                    continue;
                };
                let mut bell_slot = None;
                let last_slot = match kind {
                    KeySoundKind::Char => &mut last_indices[0],
                    KeySoundKind::Space => &mut last_indices[1],
                    KeySoundKind::Enter => &mut last_indices[2],
                    KeySoundKind::Backspace => &mut last_indices[3],
                    KeySoundKind::Bell => &mut bell_slot,
                };
                let clip = bank.pick_random(kind, &mut rng, last_slot);
                if let Ok(sink) = Sink::try_new(handle) {
                    let gain = if matches!(kind, KeySoundKind::Bell) {
                        (config.volume * 0.92).clamp(0.0, 1.0)
                    } else {
                        config.volume
                    };
                    sink.set_volume(gain);
                    sink.append(SamplesBuffer::new(
                        clip.channels,
                        clip.sample_rate,
                        clip.samples.clone(),
                    ));
                    sink.detach();
                }
            }
            AudioCmd::TriggerUiClick(style) => {
                if !config.enabled || !config.ui_clicks_enabled || config.volume <= 0.005 {
                    continue;
                }
                let Some(handle) = ensure_output(&mut stream_slot) else {
                    continue;
                };
                let samples = synthesize_ui_click(style, 44_100);
                if let Ok(sink) = Sink::try_new(handle) {
                    sink.set_volume((config.volume * 0.45).clamp(0.0, 1.0));
                    sink.append(SamplesBuffer::new(1, 44_100, samples));
                    sink.detach();
                }
            }
        }
    }
}
