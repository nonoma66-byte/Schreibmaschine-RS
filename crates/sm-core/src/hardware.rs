use serde::{Deserialize, Serialize};
use sysinfo::System;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GpuVendor {
    Nvidia,
    Amd,
    Intel,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareProfile {
    pub gpu_name: Option<String>,
    pub gpu_vendor: GpuVendor,
    pub vram_mb: u64,
    pub has_cuda: bool,
    pub has_vulkan: bool,
    pub ram_mb: u64,
    pub has_avx2: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareRecommendations {
    pub recommended_speech_ids: Vec<String>,
    pub recommended_text_core_backend: String,
    pub recommended_text_core_ids: Vec<String>,
    pub enable_memory_coordinator: bool,
    pub speech_note: String,
    pub text_core_note: String,
}

fn detect_avx2() -> bool {
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    {
        std::arch::is_x86_feature_detected!("avx2")
    }
    #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
    {
        false
    }
}

#[cfg(target_os = "windows")]
fn probe_dll(name: &str) -> bool {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::FreeLibrary;
    use windows::Win32::System::LibraryLoader::LoadLibraryW;

    let wide: Vec<u16> = OsStr::new(name).encode_wide().chain(Some(0)).collect();
    unsafe {
        match LoadLibraryW(PCWSTR(wide.as_ptr())) {
            Ok(module) => {
                let _ = FreeLibrary(module);
                true
            }
            Err(_) => false,
        }
    }
}

#[cfg(target_os = "windows")]
fn detect_gpu_windows() -> (Option<String>, GpuVendor, u64, bool, bool) {
    use windows::Win32::Graphics::Dxgi::{
        CreateDXGIFactory1, IDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE,
    };

    let has_cuda = probe_dll("nvcuda.dll");
    let has_vulkan = probe_dll("vulkan-1.dll");

    let mut best: Option<(String, GpuVendor, u64)> = None;
    let Ok(factory) = (unsafe { CreateDXGIFactory1::<IDXGIFactory1>() }) else {
        return (None, GpuVendor::Unknown, 0, has_cuda, has_vulkan);
    };

    let mut idx = 0u32;
    loop {
        let adapter = match unsafe { factory.EnumAdapters1(idx) } {
            Ok(a) => a,
            Err(_) => break,
        };
        idx += 1;

        let Ok(desc) = (unsafe { adapter.GetDesc1() }) else {
            continue;
        };
        if (desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32) != 0 {
            continue;
        }

        let len = desc
            .Description
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(desc.Description.len());
        let name = String::from_utf16_lossy(&desc.Description[..len])
            .trim()
            .to_string();
        let vendor = match desc.VendorId {
            0x10DE => GpuVendor::Nvidia,
            0x1002 => GpuVendor::Amd,
            0x8086 => GpuVendor::Intel,
            _ => GpuVendor::Unknown,
        };
        let vram_mb = (desc.DedicatedVideoMemory as u64) / (1024 * 1024);

        let is_better = match &best {
            None => true,
            Some((_, _, best_vram)) => vram_mb > *best_vram,
        };
        if is_better {
            best = Some((name, vendor, vram_mb));
        }
    }

    match best {
        Some((name, vendor, vram_mb)) => (Some(name), vendor, vram_mb, has_cuda, has_vulkan),
        None => (None, GpuVendor::Unknown, 0, has_cuda, has_vulkan),
    }
}

/// Führt eine reine offline Hardware- und GPU-Erkennung durch (gemeinsam für Diktat & `text_core`).
pub fn detect_hardware_profile() -> HardwareProfile {
    let mut sys = System::new();
    sys.refresh_memory();
    let ram_mb = sys.total_memory() / (1024 * 1024);
    let has_avx2 = detect_avx2();

    #[cfg(target_os = "windows")]
    let (gpu_name, gpu_vendor, vram_mb, has_cuda, has_vulkan) = detect_gpu_windows();

    #[cfg(not(target_os = "windows"))]
    let (gpu_name, gpu_vendor, vram_mb, has_cuda, has_vulkan) =
        (None, GpuVendor::Unknown, 0u64, false, false);

    HardwareProfile {
        gpu_name,
        gpu_vendor,
        vram_mb,
        has_cuda,
        has_vulkan,
        ram_mb,
        has_avx2,
    }
}

/// Berechnet Backend- & Modell-Empfehlungen für Diktat v1.0 (CPU-First) und `text_core` (Spec 021).
pub fn recommend_for_hardware(hw: &HardwareProfile) -> HardwareRecommendations {
    let recommended_speech_ids = vec![
        "onnxruntime-win-x64".to_string(),
        "parakeet-tdt-0.6b-v3-int8".to_string(),
        "silero-vad-v5".to_string(),
    ];

    let speech_note = if hw.has_avx2 {
        "CPU-First-Diktat (Parakeet TDT 0.6B v3 INT8 ONNX + AVX2) — keine dedizierte GPU nötig."
            .to_string()
    } else {
        "CPU-First-Diktat (Parakeet TDT 0.6B v3 INT8 ONNX). Hinweis: CPU ohne AVX2 — etwas höhere Latenz möglich."
            .to_string()
    };

    let (recommended_text_core_backend, text_core_note) =
        if hw.has_cuda && hw.vram_mb >= 4096 {
            (
                "CUDA".to_string(),
                format!(
                    "NVIDIA-GPU mit CUDA erkannt ({:.1} GB VRAM) — geeignet für lokales text_core.",
                    hw.vram_mb as f64 / 1024.0
                ),
            )
        } else if hw.has_vulkan && hw.vram_mb >= 4096 {
            (
                "Vulkan".to_string(),
                format!(
                    "GPU mit Vulkan erkannt ({:.1} GB VRAM) — geeignet für lokales text_core.",
                    hw.vram_mb as f64 / 1024.0
                ),
            )
        } else {
            (
                "CPU".to_string(),
                "CPU-Backend hardwarekompatibel (ONNX INT8-Module T1–T5 laufen lokal ohne GPU; optionale eigene GGUF-Modelle über BYOM).".to_string(),
            )
        };

    let recommended_text_core_ids = vec![
        "text-core-t1-punct".to_string(),
        "text-core-t4-confusables".to_string(),
        "text-core-t2-ner".to_string(),
        "text-core-t5-embed".to_string(),
    ];
    let enable_memory_coordinator = hw.vram_mb <= 8192 || hw.ram_mb <= 16384;

    HardwareRecommendations {
        recommended_speech_ids,
        recommended_text_core_backend,
        recommended_text_core_ids,
        enable_memory_coordinator,
        speech_note,
        text_core_note,
    }
}
