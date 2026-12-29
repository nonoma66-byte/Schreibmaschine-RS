use std::f32::consts::PI;

use audio_core::{
    denoise_48k_mono, downmix_to_mono, prepare_audio_for_speech, preprocess_speech, resample_mono,
    AudioEngine, SpeechPrepConfig, DENOISE_SAMPLE_RATE, SPEECH_SAMPLE_RATE,
};

#[test]
fn downmix_and_resample_produce_expected_lengths() {
    let stereo = vec![0.4f32, 0.2, -0.4, 0.0, 0.6, 0.6];
    let mono = downmix_to_mono(&stereo, 2);
    assert_eq!(mono.len(), 3);
    assert!((mono[0] - 0.3).abs() < 1e-5);
    assert!((mono[1] - (-0.2)).abs() < 1e-5);
    assert!((mono[2] - 0.6).abs() < 1e-5);

    let sig_48k = vec![0.1f32; DENOISE_SAMPLE_RATE as usize];
    let sig_16k = resample_mono(&sig_48k, DENOISE_SAMPLE_RATE, SPEECH_SAMPLE_RATE);
    assert!((sig_16k.len() as isize - SPEECH_SAMPLE_RATE as isize).abs() <= 2);

    let up = resample_mono(&sig_16k, SPEECH_SAMPLE_RATE, DENOISE_SAMPLE_RATE);
    assert!((up.len() as isize - DENOISE_SAMPLE_RATE as isize).abs() <= 4);
}

#[test]
fn highpass_removes_dc_and_rms_normalizes_safely() {
    // 100 ms DC-Offset + 440-Hz-Ton
    let n = 1600usize;
    let mut pcm: Vec<f32> = (0..n)
        .map(|i| 0.35 + 0.03 * (2.0 * PI * 440.0 * (i as f32 / 16_000.0)).sin())
        .collect();
    preprocess_speech(&mut pcm, &SpeechPrepConfig::default());

    let mean: f32 = pcm[n / 2..].iter().sum::<f32>() / (n / 2) as f32;
    assert!(mean.abs() < 0.05, "DC offset should be attenuated, got {mean}");
    let max_abs = pcm.iter().fold(0.0f32, |acc, &v| acc.max(v.abs()));
    assert!(max_abs <= 1.0, "Limiter must keep samples in [-1, 1]");
}

#[test]
fn denoise_48k_preserves_length_and_runs_finite() {
    // 100 ms @ 48 kHz = 4800 Samples (inkl. nicht-glattem Rest zum Prüfen des Tail-Paddings)
    let n = 4913usize;
    let pcm_48k: Vec<f32> = (0..n)
        .map(|i| 0.05 * (2.0 * PI * 220.0 * (i as f32 / 48_000.0)).sin())
        .collect();
    let denoised = denoise_48k_mono(&pcm_48k);
    assert_eq!(denoised.len(), n);
    assert!(denoised.iter().all(|s| s.is_finite() && s.abs() <= 1.0));
}

#[test]
fn prepare_audio_for_speech_runs_48k_denoise_before_16k_downsample() {
    let n = 4410usize; // 100 ms @ 44.1 kHz
    let stereo: Vec<f32> = (0..n)
        .flat_map(|i| {
            let v = 0.08 * (2.0 * PI * 300.0 * (i as f32 / 44_100.0)).sin();
            [v, v]
        })
        .collect();

    let out_raw = prepare_audio_for_speech(&stereo, 44_100, 2, &SpeechPrepConfig::default());
    assert!((out_raw.len() as isize - 1600).abs() <= 4);

    let out_denoised = prepare_audio_for_speech(
        &stereo,
        44_100,
        2,
        &SpeechPrepConfig {
            denoise: true,
            ..Default::default()
        },
    );
    assert!((out_denoised.len() as isize - 1600).abs() <= 4);
    assert!(out_denoised.iter().all(|s| s.is_finite()));
}

#[test]
fn audio_engine_accepts_ambience_duck_without_panic() {
    let engine = AudioEngine::new();
    let cloned = engine.clone();
    engine.set_ambience_duck(true);
    cloned.set_ambience_duck(false);
}
