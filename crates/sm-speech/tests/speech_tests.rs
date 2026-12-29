use std::collections::BTreeMap;
use std::f32::consts::PI;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use sm_speech::{
    decode_audio_file_to_16k, filter_repetitions, format_timestamp_mmss,
    load_project_replacements, postprocess_transcript, segment_audio_for_transcription,
    ParakeetEngine, PostProcessOptions, PreRollBuffer, SpeechEngine, VadSegmenter,
    DIKTAT_ERSETZUNGEN_FILE, PRE_ROLL_SAMPLES, VAD_WINDOW_SAMPLES,
};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn make_temp_dir(prefix: &str) -> PathBuf {
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let p = std::env::temp_dir().join(format!("{prefix}_{}_{}", std::process::id(), n));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    p
}

#[test]
fn preroll_keeps_latest_samples() {
    let mut pr = PreRollBuffer::new(PRE_ROLL_SAMPLES);
    let data: Vec<f32> = (0..(PRE_ROLL_SAMPLES + 100)).map(|i| i as f32).collect();
    pr.push_slice(&data);
    assert_eq!(pr.len(), PRE_ROLL_SAMPLES);
    let drained = pr.drain_vec();
    assert_eq!(drained[0], 100.0);
    assert_eq!(*drained.last().unwrap(), (PRE_ROLL_SAMPLES + 99) as f32);
    assert!(pr.is_empty());
}

#[test]
fn vad_segmenter_prepends_preroll_and_splits_on_silence() {
    let mut vad = VadSegmenter::new(None, 0.30, 400);
    assert!(!vad.uses_silero());

    // 500 ms Stille (füllt Pre-Roll)
    let silence_pre = vec![0.0f32; 8_000];
    assert!(vad.push(&silence_pre).is_empty());

    // 400 ms "Sprache" (250 Hz Sinus)
    let speech: Vec<f32> = (0..6_400)
        .map(|i| 0.25 * (2.0 * PI * 250.0 * (i as f32 / 16_000.0)).sin())
        .collect();
    assert!(vad.push(&speech).is_empty());
    assert!(vad.is_speaking());

    // 600 ms Stille (schließt Chunk ab)
    let silence_post = vec![0.0f32; 9_600 + VAD_WINDOW_SAMPLES];
    let chunks = vad.push(&silence_post);
    assert_eq!(chunks.len(), 1);
    assert!(!vad.is_speaking());
    // Pre-Roll (~6400) + Sprache (6400) + Stille (~6400)
    assert!(chunks[0].len() >= 12_000, "got len {}", chunks[0].len());
}

#[test]
fn postprocessor_filters_repetitions_applies_commands_and_replacements() {
    // Wiederholungs-Schutz
    assert_eq!(filter_repetitions("pf pf pf pf pf pf pf"), "");
    assert_eq!(filter_repetitions("ja ja ja ja ja ja sagte er"), "ja ja ja ja sagte er");

    let mut replacements = BTreeMap::new();
    replacements.insert("Dessau Rosslau".to_string(), "Dessau-Roßlau".to_string());

    let opts = PostProcessOptions {
        enable_commands: true,
        quote_style: "de-guillemets".to_string(),
        replacements,
    };
    let res = postprocess_transcript(
        "Wir fuhren nach Dessau Rosslau neuer absatz Er sagte zitat auf Hallo Welt zitat zu",
        &opts,
    );
    assert_eq!(res, "Wir fuhren nach Dessau-Roßlau\n\nEr sagte »Hallo Welt«");

    // Projekt-Ersatzdatei laden
    let dir = make_temp_dir("sm020_repl");
    fs::write(
        dir.join(DIKTAT_ERSETZUNGEN_FILE),
        "[ersetzungen]\n\"Anhalt Zerbst\" = \"Anhalt-Zerbst\"\n",
    )
    .unwrap();
    let loaded = load_project_replacements(&dir);
    assert_eq!(loaded.get("Anhalt Zerbst").map(String::as_str), Some("Anhalt-Zerbst"));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn audio_file_decoder_supports_wav_and_rejects_m4a_aac() {
    let dir = make_temp_dir("sm020_audio");
    let m4a = dir.join("interview.m4a");
    fs::write(&m4a, b"FAKE").unwrap();
    let err_m4a = decode_audio_file_to_16k(&m4a, false).unwrap_err();
    assert!(err_m4a.to_string().contains("Lizenz"));

    let aac = dir.join("memo.aac");
    fs::write(&aac, b"FAKE").unwrap();
    let err_aac = decode_audio_file_to_16k(&aac, false).unwrap_err();
    assert!(err_aac.to_string().contains("Lizenz"));

    // Gültige 44.1-kHz-WAV erzeugen (200 ms Sinus)
    let wav = dir.join("test.wav");
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: 44_100,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = hound::WavWriter::create(&wav, spec).unwrap();
    for i in 0..8_820 {
        let s = (0.2 * (2.0 * PI * 300.0 * (i as f32 / 44_100.0)).sin() * 32_767.0) as i16;
        writer.write_sample(s).unwrap();
    }
    writer.finalize().unwrap();

    let pcm_raw = decode_audio_file_to_16k(&wav, false).unwrap();
    assert!((pcm_raw.len() as isize - 3_200).abs() <= 8);

    let pcm_denoised = decode_audio_file_to_16k(&wav, true).unwrap();
    assert!((pcm_denoised.len() as isize - 3_200).abs() <= 8);

    let segs = segment_audio_for_transcription(&vec![0.0; 16_000 * 60], 45);
    assert_eq!(segs.len(), 2);
    assert_eq!(format_timestamp_mmss(84.5), "01:24");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn parakeet_engine_contract() {
    let dir = make_temp_dir("sm020_engine");
    let mut engine = ParakeetEngine::new(dir.clone());
    assert_eq!(engine.id(), "parakeet");
    assert!(engine.supports_hotwords());
    assert!(!engine.supports_initial_prompt());
    assert!(!engine.is_loaded());
    assert!(engine.load(&dir.join("missing")).is_err());
    engine.unload();
    let _ = fs::remove_dir_all(&dir);
}
