use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use sm_core::{
    detect_hardware_profile, list_resources_with_status, load_settings, recommend_for_hardware,
    save_settings, AppSettings, DictationSettings, GpuVendor, HardwareProfile,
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
fn hardware_recommendations_cover_cuda_vulkan_cpu_and_avx2() {
    let cuda_hw = HardwareProfile {
        gpu_name: Some("RTX 4070".to_string()),
        gpu_vendor: GpuVendor::Nvidia,
        vram_mb: 12_288,
        has_cuda: true,
        has_vulkan: true,
        ram_mb: 32_768,
        has_avx2: true,
    };
    let rec_cuda = recommend_for_hardware(&cuda_hw);
    assert_eq!(rec_cuda.recommended_text_core_backend, "CUDA");
    assert!(!rec_cuda.enable_memory_coordinator);
    assert!(rec_cuda.recommended_speech_ids.contains(&"parakeet-tdt-0.6b-v3-int8".to_string()));
    assert!(rec_cuda.recommended_speech_ids.contains(&"onnxruntime-win-x64".to_string()));
    assert!(rec_cuda.speech_note.contains("AVX2"));

    let vulkan_hw = HardwareProfile {
        gpu_name: Some("RX 7600".to_string()),
        gpu_vendor: GpuVendor::Amd,
        vram_mb: 8_192,
        has_cuda: false,
        has_vulkan: true,
        ram_mb: 16_384,
        has_avx2: true,
    };
    let rec_vk = recommend_for_hardware(&vulkan_hw);
    assert_eq!(rec_vk.recommended_text_core_backend, "Vulkan");
    assert!(rec_vk.enable_memory_coordinator);

    let cpu_hw = HardwareProfile {
        gpu_name: None,
        gpu_vendor: GpuVendor::Unknown,
        vram_mb: 0,
        has_cuda: false,
        has_vulkan: false,
        ram_mb: 8_192,
        has_avx2: false,
    };
    let rec_cpu = recommend_for_hardware(&cpu_hw);
    assert_eq!(rec_cpu.recommended_text_core_backend, "CPU");
    assert!(rec_cpu.enable_memory_coordinator);
    assert!(rec_cpu.speech_note.contains("ohne AVX2"));

    // Live-Erkennung läuft offline ohne Absturz
    let live = detect_hardware_profile();
    assert!(live.ram_mb > 0);
}

#[test]
fn dictation_settings_roundtrip_and_resource_recommendations() {
    let data_dir = make_temp_dir("sm020_settings");
    let mut settings = AppSettings::default();
    settings.diktat = DictationSettings {
        engine: "parakeet".to_string(),
        model: "parakeet-tdt-0.6b-v3-int8".to_string(),
        language: "de".to_string(),
        mic_device: "USB-Mikrofon".to_string(),
        vad_silence_ms: 750,
        vad_threshold: 0.52,
        use_project_hotwords: true,
        hotword_weight: 1.3,
        enable_commands: false,
        push_to_talk: true,
        import_denoise: true,
        auto_unload_secs: 180,
    };
    save_settings(&data_dir, &settings).unwrap();
    let loaded = load_settings(&data_dir).unwrap();
    assert_eq!(loaded.diktat, settings.diktat);

    let assets_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let resources = list_resources_with_status(&assets_dir, &data_dir).unwrap();
    let parakeet = resources.iter().find(|r| r.entry.id == "parakeet-tdt-0.6b-v3-int8").unwrap();
    assert!(parakeet.recommended);
    assert!(parakeet.recommendation_reason.is_some());
    sm_core::validate_resource_entry_hashes(&parakeet.entry).unwrap();
    let ort = resources.iter().find(|r| r.entry.id == "onnxruntime-win-x64").unwrap();
    assert!(ort.recommended);
    sm_core::validate_resource_entry_hashes(&ort.entry).unwrap();
    let vad = resources.iter().find(|r| r.entry.id == "silero-vad-v5").unwrap();
    assert!(vad.recommended);
    sm_core::validate_resource_entry_hashes(&vad.entry).unwrap();

    let _ = fs::remove_dir_all(&data_dir);
}
