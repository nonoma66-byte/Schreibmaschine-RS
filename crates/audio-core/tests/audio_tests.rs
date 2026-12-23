use std::path::{Path, PathBuf};

use audio_core::dsp::{
    build_channel_variations, resample_pitch, soft_limit, synthesize_ambience_loop,
    synthesize_fallback_key, Biquad, Rng64,
};
use audio_core::{
    list_ambience_presets, scan_sound_profiles, synthesize_ambience_stereo, AudioEngine,
    KeySoundKind, LoadedSoundBank,
};

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .canonicalize()
        .expect("Workspace-Root auflösbar")
}

#[test]
fn dsp_primitives_and_fallback_synthesis() {
    let mut rng = Rng64::new(42);
    for _ in 0..16 {
        let v = rng.next_f32();
        assert!((0.0..1.0).contains(&v));
    }

    let mut lp = Biquad::lowpass(44_100.0, 2000.0, 0.707);
    let out = lp.process(1.0);
    assert!(out.is_finite());

    assert!(soft_limit(5.0) <= 1.0);
    assert!(soft_limit(-5.0) >= -1.0);

    let resampled = resample_pitch(&[0.0, 0.5, 1.0, 0.5, 0.0], 0.8);
    assert!(resampled.len() > 5);

    for kind in [
        KeySoundKind::Char,
        KeySoundKind::Space,
        KeySoundKind::Enter,
        KeySoundKind::Backspace,
        KeySoundKind::Bell,
    ] {
        let buf = synthesize_fallback_key(kind, 44_100, 99);
        assert!(buf.len() > 200);
        assert!(buf.iter().all(|s| s.is_finite() && s.abs() <= 1.0));
    }

    let amb = synthesize_ambience_loop(44_100, 2.0);
    assert_eq!(amb.len(), 88_200);
    assert!(amb.iter().all(|s| s.is_finite() && s.abs() <= 1.0));
}

#[test]
fn scans_all_four_builtin_sound_profiles_and_loads_bank() {
    let root = workspace_root();
    let empty_user = std::env::temp_dir().join("sm_audio_empty_user_dir");
    let profiles = scan_sound_profiles(&root.join("assets/sounds"), &empty_user);
    let ids: Vec<&str> = profiles.iter().map(|p| p.id.as_str()).collect();

    for expected in ["mechanisch_klassisch", "buero", "historiker", "steampunk"] {
        assert!(ids.contains(&expected), "Profil fehlt: {expected}");
    }

    for p in &profiles {
        let bank = LoadedSoundBank::load(&p.id, Some(&p.dir));
        assert_eq!(bank.profile_id, p.id);
        assert!(!bank.chars.is_empty());
        assert!(!bank.spaces.is_empty());
        assert!(!bank.enters.is_empty());
        assert!(!bank.backspaces.is_empty());
        assert!(!bank.bell.samples.is_empty());
    }
}

#[test]
fn stereo_ambience_presets_and_non_repeating_variations() {
    let presets = list_ambience_presets();
    let ids: Vec<&str> = presets.iter().map(|p| p.id.as_str()).collect();
    for expected in [
        "soft_room",
        "rain",
        "fireplace",
        "clock_room",
        "clockwork_steam",
        "scifi_hum",
    ] {
        assert!(ids.contains(&expected), "Ambience-Preset fehlt: {expected}");
        let buf = synthesize_ambience_stereo(expected, 44_100, 4.0, 42);
        assert_eq!(buf.len(), 44_100 * 4 * 2);
        let peak = buf.iter().fold(0.0_f32, |acc, &s| acc.max(s.abs()));
        assert!(peak > 0.005, "Preset '{expected}' ist zu leise/still: {peak}");
        assert!(buf.iter().all(|s| s.is_finite() && s.abs() <= 1.0));
    }

    // 2-ms-End-Fade in generierten Tipp-Variationen
    let base = vec![0.6_f32; 4000];
    let vars = build_channel_variations(&[base], 44_100, 6, 1.0, 0.03, 0.92, 101);
    assert_eq!(vars.len(), 6);
    for v in &vars {
        let last = *v.last().unwrap();
        assert!(last.abs() < 0.02, "End-Fade fehlt: {last}");
    }

    // Nicht-wiederholende Zufallsauswahl
    let bank = LoadedSoundBank::load("test", None);
    let mut rng = Rng64::new(12345);
    let mut last_idx = None;
    let mut prev_ptr: Option<*const f32> = None;
    for _ in 0..50 {
        let clip = bank.pick_random(KeySoundKind::Char, &mut rng, &mut last_idx);
        let cur_ptr = clip.samples.as_ptr();
        if let Some(p) = prev_ptr {
            assert_ne!(cur_ptr, p, "Direkte Wiederholung bei pick_random!");
        }
        prev_ptr = Some(cur_ptr);
    }
}

#[test]
fn audio_engine_accepts_triggers_without_panic() {
    let engine = AudioEngine::new();
    engine.trigger_key(KeySoundKind::Char);
    engine.trigger_key(KeySoundKind::Space);
    engine.trigger_key(KeySoundKind::Enter);
    engine.trigger_key(KeySoundKind::Backspace);
    engine.trigger_key(KeySoundKind::Bell);
}
