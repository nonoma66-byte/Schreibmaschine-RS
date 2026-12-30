//! CPU-First-Offline-Diktat für Schreibmaschine RS (Spec 020).
//!
//! Kapselt `altunenes/parakeet-rs` v0.5 (INT8 ONNX, `ort` mit `load-dynamic`), Silero VAD v5,
//! native `cpal`-Mikrofonaufnahme, den lokalen Post-Processor sowie lizenzsaubere
//! Audio-Datei-Dekodierung (`.wav`, `.ogg`, `.flac`, `.mp3` — ohne AAC/`.m4a`).

pub mod audio_file;
pub mod capture;
pub mod engine;
pub mod postprocess;
pub mod vad;

pub use parakeet_rs::ort;

pub use audio_file::{
    decode_audio_file_to_16k, format_timestamp_mmss, segment_audio_for_transcription,
    ALLOWED_AUDIO_EXTS,
};
pub use capture::{list_input_devices, CaptureHandle, InputDeviceInfo};
pub use engine::{
    find_ort_dylib, shared_ort_environment, ParakeetEngine, SpeechEngine, SpeechError,
    TranscribeOptions,
};
pub use postprocess::{
    filter_repetitions, load_project_replacements, postprocess_transcript, PostProcessOptions,
    DIKTAT_ERSETZUNGEN_FILE,
};
pub use vad::{
    calibrate_noise_floor, compute_level_packet, LevelPacket, PreRollBuffer, VadSegmenter,
    DEFAULT_SILENCE_MS, MAX_CHUNK_MS, PRE_ROLL_SAMPLES, VAD_WINDOW_SAMPLES,
};
