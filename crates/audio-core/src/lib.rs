pub mod ambience;
pub mod dsp;
pub mod engine;
pub mod profile;
pub mod speech_prep;

pub use ambience::{
    is_valid_ambience_preset, list_ambience_presets, normalize_ambience_preset,
    synthesize_ambience_stereo, AmbiencePresetInfo,
};
pub use dsp::{synthesize_ui_click, UiClickStyle};
pub use engine::{AudioConfig, AudioEngine, KeySoundKind};
pub use profile::{
    scan_sound_profiles, DiscoveredSoundProfile, LoadedSoundBank, SampleClip,
    SoundProfileManifest, PROFILE_MANIFEST_NAME,
};
pub use speech_prep::{
    denoise_48k_mono, downmix_to_mono, prepare_audio_for_speech, preprocess_speech, resample_mono,
    SpeechPrepConfig, DENOISE_FRAME_SIZE, DENOISE_SAMPLE_RATE, SPEECH_SAMPLE_RATE,
};
