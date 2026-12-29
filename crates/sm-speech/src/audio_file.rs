use std::fs::File;
use std::path::Path;

use audio_core::{prepare_audio_for_speech, SpeechPrepConfig, SPEECH_SAMPLE_RATE};
use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::{DecoderOptions, CODEC_TYPE_NULL};
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

use crate::engine::SpeechError;

/// Strikt lizenz- und patentfreie Audio-Formate (AAC/`.m4a` ist bewusst ausgeschlossen).
pub const ALLOWED_AUDIO_EXTS: &[&str] = &["wav", "ogg", "flac", "mp3"];

/// Dekodiert eine lizenzfreie Audio-Datei (`.wav`, `.ogg`, `.flac`, `.mp3`) lokal zu 16 kHz Mono `f32`.
/// Bei `denoise == true` läuft verbindlich die 48-kHz-`nnnoiseless`-Pipeline vor dem Downsampling.
pub fn decode_audio_file_to_16k(path: &Path, denoise: bool) -> Result<Vec<f32>, SpeechError> {
    if !path.is_file() {
        return Err(SpeechError::Audio(format!(
            "Audio-Datei nicht gefunden: '{}'",
            path.display()
        )));
    }

    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .unwrap_or_default();

    if matches!(ext.as_str(), "m4a" | "aac" | "mp4") {
        return Err(SpeechError::Audio(
            "Das Format .m4a / AAC wird aus Lizenzgründen bewusst nicht unterstützt. Bitte als .wav, .ogg, .flac oder .mp3 bereitstellen.".to_string(),
        ));
    }
    if !ALLOWED_AUDIO_EXTS.contains(&ext.as_str()) {
        return Err(SpeechError::Audio(format!(
            "Nicht unterstütztes Audio-Format '.{ext}'. Erlaubt sind: .wav, .ogg, .flac, .mp3."
        )));
    }

    let file = File::open(path)
        .map_err(|e| SpeechError::Audio(format!("Datei konnte nicht geöffnet werden: {e}")))?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    hint.with_extension(&ext);

    let probed = symphonia::default::get_probe()
        .format(
            &hint,
            mss,
            &FormatOptions::default(),
            &MetadataOptions::default(),
        )
        .map_err(|e| SpeechError::Audio(format!("Audio-Format nicht lesbar: {e}")))?;

    let mut format = probed.format;
    let track = format
        .tracks()
        .iter()
        .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)
        .ok_or_else(|| SpeechError::Audio("Keine Audio-Spur in der Datei gefunden.".to_string()))?;

    let track_id = track.id;
    let sample_rate = track
        .codec_params
        .sample_rate
        .unwrap_or(SPEECH_SAMPLE_RATE);
    let mut channels = track
        .codec_params
        .channels
        .map(|c| c.count() as u16)
        .unwrap_or(1);

    let mut decoder = symphonia::default::get_codecs()
        .make(&track.codec_params, &DecoderOptions::default())
        .map_err(|e| SpeechError::Audio(format!("Codec wird nicht unterstützt: {e}")))?;

    let mut interleaved: Vec<f32> = Vec::new();
    loop {
        let packet = match format.next_packet() {
            Ok(p) => p,
            Err(SymphoniaError::IoError(ref err))
                if err.kind() == std::io::ErrorKind::UnexpectedEof =>
            {
                break;
            }
            Err(SymphoniaError::ResetRequired) => break,
            Err(_) => break,
        };
        if packet.track_id() != track_id {
            continue;
        }
        match decoder.decode(&packet) {
            Ok(audio_buf) => {
                let spec = *audio_buf.spec();
                channels = spec.channels.count().max(1) as u16;
                let mut sample_buf = SampleBuffer::<f32>::new(audio_buf.capacity() as u64, spec);
                sample_buf.copy_interleaved_ref(audio_buf);
                interleaved.extend_from_slice(sample_buf.samples());
            }
            Err(SymphoniaError::DecodeError(_)) => continue,
            Err(_) => break,
        }
    }

    if interleaved.is_empty() {
        return Err(SpeechError::Audio(
            "Die Audio-Datei enthält keine dekodierbaren Samples.".to_string(),
        ));
    }

    let cfg = SpeechPrepConfig {
        highpass_hz: 80.0,
        normalize_rms: true,
        denoise,
    };
    Ok(prepare_audio_for_speech(
        &interleaved,
        sample_rate,
        channels,
        &cfg,
    ))
}

/// Zerlegt eine längere 16-kHz-Mono-Aufnahme in Abschnitte (< 4 Min.) samt Startzeitpunkt in Sekunden.
pub fn segment_audio_for_transcription(
    pcm_16k: &[f32],
    max_chunk_secs: usize,
) -> Vec<(f64, Vec<f32>)> {
    if pcm_16k.is_empty() {
        return Vec::new();
    }
    let sr = SPEECH_SAMPLE_RATE as usize;
    let target_len = max_chunk_secs.clamp(10, 220) * sr;
    let min_tail = 3 * sr;

    let mut out = Vec::new();
    let mut offset = 0usize;

    while offset < pcm_16k.len() {
        let remaining = pcm_16k.len() - offset;
        let end = if remaining <= target_len + min_tail {
            pcm_16k.len()
        } else {
            // In den letzten 4 Sekunden ein ruhiges RMS-Minimum als saubere Trennstelle suchen
            let search_start = offset + target_len.saturating_sub(4 * sr);
            let search_end = (offset + target_len).min(pcm_16k.len());
            let win = sr / 10; // 100 ms
            let mut best_pos = search_end;
            let mut best_rms = f32::MAX;
            let mut pos = search_start;
            while pos + win <= search_end {
                let sum_sq: f32 = pcm_16k[pos..pos + win].iter().map(|&s| s * s).sum();
                let rms = sum_sq / win as f32;
                if rms < best_rms {
                    best_rms = rms;
                    best_pos = pos + win / 2;
                }
                pos += win / 2;
            }
            best_pos
        };

        let start_secs = offset as f64 / SPEECH_SAMPLE_RATE as f64;
        out.push((start_secs, pcm_16k[offset..end].to_vec()));
        offset = end;
    }

    out
}

/// Formatiert Sekunden kompakt als `MM:SS` (für `#notiz[01:24]`).
pub fn format_timestamp_mmss(secs: f64) -> String {
    let total = secs.max(0.0).floor() as u64;
    let mins = total / 60;
    let rem = total % 60;
    format!("{mins:02}:{rem:02}")
}
