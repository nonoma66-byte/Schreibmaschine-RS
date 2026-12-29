use std::sync::mpsc::Sender;

use audio_core::{downmix_to_mono, resample_mono, SPEECH_SAMPLE_RATE};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, Stream};
use serde::{Deserialize, Serialize};

use crate::engine::SpeechError;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputDeviceInfo {
    pub name: String,
    pub is_default: bool,
}

/// Listet verfügbare System-Mikrofone via `cpal` (Windows: WASAPI).
pub fn list_input_devices() -> Vec<InputDeviceInfo> {
    let host = cpal::default_host();
    let default_name = host
        .default_input_device()
        .and_then(|d| d.name().ok())
        .unwrap_or_default();

    let mut out = Vec::new();
    if let Ok(devices) = host.input_devices() {
        for dev in devices {
            if let Ok(name) = dev.name() {
                let is_default = !default_name.is_empty() && name == default_name;
                out.push(InputDeviceInfo { name, is_default });
            }
        }
    }
    out
}

/// Aktive native Mikrofonaufnahme; stoppt beim `Drop` automatisch.
pub struct CaptureHandle {
    _stream: Stream,
}

// `cpal::Stream` ist auf Windows (WASAPI) nicht automatisch `Send`, lebt aber im dedizierten Worker-Thread.
impl CaptureHandle {
    pub fn start(
        device_name: Option<&str>,
        tx: Sender<Vec<f32>>,
    ) -> Result<Self, SpeechError> {
        let host = cpal::default_host();
        let device = if let Some(target) = device_name.map(str::trim).filter(|s| !s.is_empty()) {
            host.input_devices()
                .map_err(|e| SpeechError::Audio(format!("Mikrofone nicht abrufbar: {e}")))?
                .find(|d| d.name().ok().as_deref() == Some(target))
                .or_else(|| host.default_input_device())
        } else {
            host.default_input_device()
        }
        .ok_or_else(|| SpeechError::Audio("Kein Mikrofon-Eingabegerät gefunden.".to_string()))?;

        let supported = device
            .default_input_config()
            .map_err(|e| SpeechError::Audio(format!("Mikrofon-Konfiguration fehlgeschlagen: {e}")))?;

        let sample_rate = supported.sample_rate().0;
        let channels = supported.channels();
        let config = supported.config();

        let err_fn = |err| {
            eprintln!("[sm-speech] Audio-Stream-Fehler: {err}");
        };

        let tx_f32 = tx.clone();
        let stream = match supported.sample_format() {
            SampleFormat::F32 => device.build_input_stream(
                &config,
                move |data: &[f32], _| {
                    let mono = downmix_to_mono(data, channels);
                    let pcm_16k = resample_mono(&mono, sample_rate, SPEECH_SAMPLE_RATE);
                    let _ = tx_f32.send(pcm_16k);
                },
                err_fn,
                None,
            ),
            SampleFormat::I16 => {
                let tx_i16 = tx.clone();
                device.build_input_stream(
                    &config,
                    move |data: &[i16], _| {
                        let f32_buf: Vec<f32> = data.iter().map(|&s| s as f32 / 32768.0).collect();
                        let mono = downmix_to_mono(&f32_buf, channels);
                        let pcm_16k = resample_mono(&mono, sample_rate, SPEECH_SAMPLE_RATE);
                        let _ = tx_i16.send(pcm_16k);
                    },
                    err_fn,
                    None,
                )
            }
            SampleFormat::U16 => {
                let tx_u16 = tx;
                device.build_input_stream(
                    &config,
                    move |data: &[u16], _| {
                        let f32_buf: Vec<f32> = data
                            .iter()
                            .map(|&s| (s as f32 - 32768.0) / 32768.0)
                            .collect();
                        let mono = downmix_to_mono(&f32_buf, channels);
                        let pcm_16k = resample_mono(&mono, sample_rate, SPEECH_SAMPLE_RATE);
                        let _ = tx_u16.send(pcm_16k);
                    },
                    err_fn,
                    None,
                )
            }
            other => {
                return Err(SpeechError::Audio(format!(
                    "Nicht unterstütztes Mikrofon-Sampleformat: {other:?}"
                )));
            }
        }
        .map_err(|e| SpeechError::Audio(format!("Mikrofon-Stream konnte nicht gestartet werden: {e}")))?;

        stream
            .play()
            .map_err(|e| SpeechError::Audio(format!("Mikrofon-Aufnahme konnte nicht starten: {e}")))?;

        Ok(Self { _stream: stream })
    }
}
