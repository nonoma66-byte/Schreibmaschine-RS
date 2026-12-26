//! Prozedurale, nahtlos loopbare Stereo-Ambience-Presets (portiert aus SchreibmaschinePY `synth.rs`).

use std::f32::consts::PI;

use serde::Serialize;

use crate::dsp::{soft_limit, Biquad, BrownNoise, PinkNoise, Rng64};

#[derive(Debug, Clone, Serialize)]
pub struct AmbiencePresetInfo {
    pub id: String,
    pub name: String,
    pub description: String,
}

const VALID_PRESETS: &[&str] = &[
    "soft_room",
    "rain",
    "fireplace",
    "clock_room",
    "clockwork_steam",
    "scifi_hum",
    "ocean",
    "night_train",
    "window_wind",
];

/// Liefert die 9 verfügbaren Stereo-Ambience-Presets mit Beschreibung.
pub fn list_ambience_presets() -> Vec<AmbiencePresetInfo> {
    vec![
        AmbiencePresetInfo {
            id: "soft_room".to_string(),
            name: "Sanfte Raumruhe".to_string(),
            description: "Warmes, ruhiges Grundrauschen wie in einem stillen Arbeitszimmer."
                .to_string(),
        },
        AmbiencePresetInfo {
            id: "rain".to_string(),
            name: "Regen (Krimi / Noir)".to_string(),
            description: "Gleichmäßiger Regen mit feinen Stereo-Tropfen und sanftem Wind."
                .to_string(),
        },
        AmbiencePresetInfo {
            id: "fireplace".to_string(),
            name: "Kaminfeuer".to_string(),
            description: "Ruhige Kamin-Glut mit gelegentlichem Holzknistern im Stereo-Panorama."
                .to_string(),
        },
        AmbiencePresetInfo {
            id: "clock_room".to_string(),
            name: "Standuhr & Archiv (Historiker)".to_string(),
            description: "Stiller Lesesaal mit tiefem, gemächlichem 2-Sekunden-Pendel.".to_string(),
        },
        AmbiencePresetInfo {
            id: "clockwork_steam".to_string(),
            name: "Uhrwerk & Dampf (Steampunk)".to_string(),
            description: "Metallisches Pendel-Ticken mit sporadischem, weichem Dampfzischen."
                .to_string(),
        },
        AmbiencePresetInfo {
            id: "scifi_hum".to_string(),
            name: "Orbital-Brummen (Sci-Fi)".to_string(),
            description: "Tiefer Raumschiff-Bordton mit sanfter Luftzirkulation.".to_string(),
        },
        AmbiencePresetInfo {
            id: "ocean".to_string(),
            name: "Meeresrauschen".to_string(),
            description: "Organisch an- und abschwellende Brandung durch zwei verschobene Wellen."
                .to_string(),
        },
        AmbiencePresetInfo {
            id: "night_train".to_string(),
            name: "Nachtzug".to_string(),
            description: "Tiefes, weiches Rollgeräusch mit dezentem Schienenstoß-Rhythmus."
                .to_string(),
        },
        AmbiencePresetInfo {
            id: "window_wind".to_string(),
            name: "Wind am Fenster".to_string(),
            description: "Sanfte, unregelmäßige Böen vor der geschlossenen Fensterscheibe."
                .to_string(),
        },
    ]
}

/// Prüft, ob eine Ambience-Preset-ID bekannt ist.
pub fn is_valid_ambience_preset(id: &str) -> bool {
    let key = id.trim().to_ascii_lowercase();
    VALID_PRESETS.contains(&key.as_str())
}

/// Normalisiert eine Ambience-Preset-ID und fällt bei unbekanntem/leerem Wert auf `"soft_room"` zurück.
pub fn normalize_ambience_preset(id: &str) -> &'static str {
    match id.trim().to_ascii_lowercase().as_str() {
        "rain" => "rain",
        "fireplace" => "fireplace",
        "scifi_hum" => "scifi_hum",
        "clock_room" => "clock_room",
        "clockwork_steam" => "clockwork_steam",
        "ocean" => "ocean",
        "night_train" => "night_train",
        "window_wind" => "window_wind",
        "soft_room" => "soft_room",
        _ => "soft_room",
    }
}

/// Schneller Quadratur-Oszillator (erzeugt Sinus ohne `sin()`-Aufruf pro Sample).
struct FastOsc {
    c: f32,
    s: f32,
    dc: f32,
    ds: f32,
    step: u32,
}

impl FastOsc {
    fn new(freq_hz: f32, sample_rate: f32, phase_rad: f32) -> Self {
        let w = 2.0 * PI * freq_hz / sample_rate;
        Self {
            c: phase_rad.cos(),
            s: phase_rad.sin(),
            dc: w.cos(),
            ds: w.sin(),
            step: 0,
        }
    }

    #[inline]
    fn next_sin(&mut self) -> f32 {
        let out = self.s;
        let nc = self.c * self.dc - self.s * self.ds;
        let ns = self.s * self.dc + self.c * self.ds;
        self.c = nc;
        self.s = ns;
        self.step = self.step.wrapping_add(1);
        if (self.step & 4095) == 0 {
            let inv = 1.0 / (self.c * self.c + self.s * self.s).sqrt().max(1e-6);
            self.c *= inv;
            self.s *= inv;
        }
        out
    }
}

/// Überblendet einen Stereo-Puffer der Länge `n + cf` per Equal-Power-Crossfade nahtlos auf `n`.
fn crossfade_stereo_loop(left: &mut Vec<f32>, right: &mut Vec<f32>, n: usize, cf: usize) {
    let cf = cf.min(n).min(left.len().saturating_sub(n));
    for i in 0..cf {
        let t = (i as f32) / (cf as f32);
        // Equal-Power-Kurve: sin^2 + cos^2 = 1 -> konstanter Lautheitseindruck am Loop-Übergang
        let fade_in = (t * PI * 0.5).sin();
        let fade_out = (t * PI * 0.5).cos();
        left[i] = soft_limit(left[i] * fade_in + left[n + i] * fade_out);
        right[i] = soft_limit(right[i] * fade_in + right[n + i] * fade_out);
    }
    left.truncate(n);
    right.truncate(n);
}

/// Erzeugt eine nahtlose, interleaved Stereo-Ambience-Loop (`[L0, R0, L1, R1, ...]`).
pub fn synthesize_ambience_stereo(
    preset: &str,
    sample_rate: u32,
    duration_sec: f64,
    seed: u64,
) -> Vec<f32> {
    let preset_key = normalize_ambience_preset(preset);
    let sr_u32 = sample_rate.clamp(8000, 96_000);
    let dur = duration_sec.clamp(2.0, 60.0);

    let sr = sr_u32 as f32;
    let n = (dur * (sr_u32 as f64)).round() as usize;
    let cf_sec = 2.0_f64.min(dur * 0.25);
    let cf = (cf_sec * (sr_u32 as f64)).round() as usize;
    let total = n + cf;

    let mut left = vec![0.0f32; total];
    let mut right = vec![0.0f32; total];
    let mut rng = Rng64::new(seed);

    match preset_key {
        "rain" => {
            let mut pink_l = PinkNoise::default();
            let mut pink_r = PinkNoise::default();
            let mut brown_l = BrownNoise::default();
            let mut brown_r = BrownNoise::default();
            let mut lp_l = Biquad::lowpass(sr, 2600.0, 0.6);
            let mut lp_r = Biquad::lowpass(sr, 2400.0, 0.6);
            let mut hp_l = Biquad::highpass(sr, 140.0, 0.7);
            let mut hp_r = Biquad::highpass(sr, 140.0, 0.7);

            let mut swell_osc = FastOsc::new(0.14, sr, 0.0);
            for i in 0..total {
                let swell = 0.88 + 0.12 * swell_osc.next_sin();
                let wl = rng.next_bipolar();
                let wr = rng.next_bipolar();
                let base_l = pink_l.next(wl) * 0.30 + brown_l.next(wl) * 0.12;
                let base_r = pink_r.next(wr) * 0.30 + brown_r.next(wr) * 0.12;
                left[i] = hp_l.process(lp_l.process(base_l)) * swell * 0.55;
                right[i] = hp_r.process(lp_r.process(base_r)) * swell * 0.55;
            }

            // Zufällige weiche Tropfen-Impulse im Stereo-Panorama
            let drop_count = ((dur + cf_sec) * 24.0) as usize;
            for _ in 0..drop_count {
                let start = (rng.next_f32() * ((total.saturating_sub(800)) as f32)) as usize;
                let freq = 750.0 + rng.next_f32() * 1900.0;
                let amp = 0.02 + rng.next_f32() * 0.06;
                let pan = rng.next_f32();
                let decay = 120.0 + rng.next_f32() * 160.0;
                let len = ((sr * 0.035) as usize).min(total - start);
                for k in 0..len {
                    let kt = (k as f32) / sr;
                    let env = (-kt * decay).exp() * (1.0 - (-kt * 1800.0).exp());
                    let s = (2.0 * PI * freq * kt).sin() * env * amp;
                    left[start + k] += s * (1.0 - pan * 0.7);
                    right[start + k] += s * (0.3 + pan * 0.7);
                }
            }
        }

        "fireplace" => {
            let mut brown_l = BrownNoise::default();
            let mut brown_r = BrownNoise::default();
            let mut lp_l = Biquad::lowpass(sr, 250.0, 0.7);
            let mut lp_r = Biquad::lowpass(sr, 235.0, 0.7);

            // Ganz ruhige, langsame Kamin-Glut-Bewegung (8–11 s pro Welle, nur ±10 %)
            let mut mod_l1 = FastOsc::new(0.09, sr, 0.0);
            let mut mod_r1 = FastOsc::new(0.13, sr, 1.3);
            for i in 0..total {
                let mod_l = 0.88 + 0.10 * mod_l1.next_sin();
                let mod_r = 0.88 + 0.10 * mod_r1.next_sin();
                let bl = brown_l.next(rng.next_bipolar());
                let br = brown_r.next(rng.next_bipolar());
                left[i] = lp_l.process(bl) * mod_l * 0.42;
                right[i] = lp_r.process(br) * mod_r * 0.42;
            }

            // Unregelmäßige Knister- & Knack-Impulse
            let crackle_count = ((dur + cf_sec) * 14.0) as usize;
            for _ in 0..crackle_count {
                let start = (rng.next_f32() * ((total.saturating_sub(400)) as f32)) as usize;
                let amp = 0.04 + rng.next_f32() * 0.14;
                let pan = rng.next_f32();
                let len = ((sr * (0.004 + rng.next_f32() * 0.014)) as usize).min(total - start);
                let mut bp = Biquad::bandpass(sr, 1800.0 + rng.next_f32() * 3400.0, 2.2);
                for k in 0..len {
                    let kt = (k as f32) / sr;
                    let env = (-kt * 420.0).exp();
                    let s = bp.process(rng.next_bipolar()) * env * amp;
                    left[start + k] += s * (1.0 - pan * 0.75);
                    right[start + k] += s * (0.25 + pan * 0.75);
                }
            }
        }

        "scifi_hum" => {
            let mut pink_l = PinkNoise::default();
            let mut pink_r = PinkNoise::default();
            let mut lp_l = Biquad::lowpass(sr, 520.0, 0.7);
            let mut lp_r = Biquad::lowpass(sr, 480.0, 0.7);
            let mut lfo_l_osc = FastOsc::new(0.16, sr, 0.0);
            let mut lfo_r_osc = FastOsc::new(0.16, sr, 1.4);
            let mut osc1 = FastOsc::new(55.0, sr, 0.0);
            let mut osc2 = FastOsc::new(82.41, sr, 0.3);
            let mut osc3 = FastOsc::new(110.0, sr, 0.7);
            let tri_inc = 55.0 / sr;
            let mut tri_phase = 0.0f32;
            for i in 0..total {
                let lfo_l = 0.80 + 0.20 * lfo_l_osc.next_sin();
                let lfo_r = 0.80 + 0.20 * lfo_r_osc.next_sin();

                let f1 = osc1.next_sin();
                let f2 = osc2.next_sin() * 0.45;
                let f3 = osc3.next_sin() * 0.25;
                let tri = (4.0 * (tri_phase - 0.5).abs() - 1.0) * 0.18;
                tri_phase += tri_inc;
                if tri_phase >= 1.0 {
                    tri_phase -= 1.0;
                }

                let air_l = lp_l.process(pink_l.next(rng.next_bipolar())) * 0.08;
                let air_r = lp_r.process(pink_r.next(rng.next_bipolar())) * 0.08;

                left[i] = ((f1 + f2 + f3 + tri) * 0.095 * lfo_l) + air_l;
                right[i] = ((f1 + f2 * 0.95 + f3 * 1.05 + tri) * 0.095 * lfo_r) + air_r;
            }
        }

        "clock_room" => {
            let mut brown_l = BrownNoise::default();
            let mut brown_r = BrownNoise::default();
            let mut lp_l = Biquad::lowpass(sr, 340.0, 0.7);
            let mut lp_r = Biquad::lowpass(sr, 320.0, 0.7);

            for i in 0..total {
                left[i] = lp_l.process(brown_l.next(rng.next_bipolar())) * 0.05;
                right[i] = lp_r.process(brown_r.next(rng.next_bipolar())) * 0.05;
            }

            // Gemächliche, tiefe Archiv-Standuhr: 1 Schlag pro Sekunde (2-s-Pendelzyklus)
            let total_secs = (dur + cf_sec).ceil() as usize;
            for step in 0..total_secs {
                let start = ((step as f64) * (sr_u32 as f64)).round() as usize;
                if start >= total {
                    break;
                }
                let is_tick = step % 2 == 0;
                let f_low = if is_tick { 195.0 } else { 160.0 };
                let f_mid = if is_tick { 540.0 } else { 425.0 };
                let f_hi = if is_tick { 860.0 } else { 675.0 };
                let amp = if is_tick { 0.17 } else { 0.13 };
                let len = ((sr * 0.048) as usize).min(total - start);
                let mut tick_lp = Biquad::lowpass(sr, 1550.0, 0.7);
                for k in 0..len {
                    let kt = (k as f32) / sr;
                    let atk = (kt * 900.0).min(1.0);
                    let env_body = atk * (-kt * 115.0).exp();
                    let env_click = atk * (-kt * 320.0).exp();
                    let body = (2.0 * PI * f_low * kt).sin() * 0.42
                        + (2.0 * PI * f_mid * kt).sin() * 0.43
                        + (2.0 * PI * f_hi * kt).sin() * 0.15;
                    let wood_click = rng.next_bipolar() * env_click * 0.30;
                    let s = tick_lp.process(body * env_body + wood_click) * amp;
                    left[start + k] += s * 0.94;
                    right[start + k] += s * 1.00;
                }
            }
        }

        "clockwork_steam" => {
            let mut pink_l = PinkNoise::default();
            let mut pink_r = PinkNoise::default();
            let mut lp_l = Biquad::lowpass(sr, 650.0, 0.7);
            let mut lp_r = Biquad::lowpass(sr, 620.0, 0.7);

            let mut hum_osc = FastOsc::new(72.0, sr, 0.0);
            for i in 0..total {
                let mech_hum = hum_osc.next_sin() * 0.025;
                left[i] = lp_l.process(pink_l.next(rng.next_bipolar())) * 0.09 + mech_hum;
                right[i] = lp_r.process(pink_r.next(rng.next_bipolar())) * 0.09 + mech_hum;
            }

            // Metallisches Pendel-Ticken (alle 0,5 s)
            let total_half_secs = ((dur + cf_sec) * 2.0).ceil() as usize;
            for step in 0..total_half_secs {
                let start = ((step as f64) * 0.5 * (sr_u32 as f64)).round() as usize;
                if start >= total {
                    break;
                }
                let is_tick = step % 2 == 0;
                let f1 = if is_tick { 1480.0 } else { 1260.0 };
                let f2 = if is_tick { 3120.0 } else { 2690.0 };
                let len = ((sr * 0.055) as usize).min(total - start);
                for k in 0..len {
                    let kt = (k as f32) / sr;
                    let env = (-kt * 95.0).exp();
                    let s = ((2.0 * PI * f1 * kt).sin() * 0.65 + (2.0 * PI * f2 * kt).sin() * 0.35)
                        * env
                        * 0.11;
                    left[start + k] += s * 1.0;
                    right[start + k] += s * 0.85;
                }
            }

            // Sporadisches, weiches Dampf-Zischen (Bandpass-gefiltert)
            let hiss_count = ((dur + cf_sec) / 4.5).max(2.0) as usize;
            for h in 0..hiss_count {
                let center_sec = ((h as f64) + 0.35 + 0.3 * (rng.next_f32() as f64)) * 4.5;
                let start = (center_sec * (sr_u32 as f64)).round() as usize;
                if start >= total.saturating_sub(1000) {
                    continue;
                }
                let hiss_dur = 0.65 + (rng.next_f32() as f64) * 0.65;
                let len = ((hiss_dur * (sr_u32 as f64)) as usize).min(total - start);
                let pan = rng.next_f32();
                let mut bp = Biquad::bandpass(sr, 2600.0 + rng.next_f32() * 900.0, 1.4);
                for k in 0..len {
                    let frac = (k as f32) / (len as f32);
                    let env = (frac * PI).sin().powi(2);
                    let s = bp.process(rng.next_bipolar()) * env * 0.085;
                    left[start + k] += s * (1.0 - pan * 0.6);
                    right[start + k] += s * (0.4 + pan * 0.6);
                }
            }
        }

        "ocean" => {
            let mut pink_l = PinkNoise::default();
            let mut pink_r = PinkNoise::default();
            let mut brown_l = BrownNoise::default();
            let mut brown_r = BrownNoise::default();
            let mut lp_warm_l = Biquad::lowpass(sr, 260.0, 0.65);
            let mut lp_warm_r = Biquad::lowpass(sr, 245.0, 0.65);
            let mut lp_air_l = Biquad::lowpass(sr, 1150.0, 0.6);
            let mut lp_air_r = Biquad::lowpass(sr, 1080.0, 0.6);

            // Zwei gegeneinander verschobene langsame LFOs (~7 s und ~11 s)
            let mut lfo1_l = FastOsc::new(1.0 / 7.0, sr, 0.0);
            let mut lfo2_l = FastOsc::new(1.0 / 11.0, sr, 0.9);
            let mut lfo1_r = FastOsc::new(1.0 / 7.0, sr, 0.45);
            let mut lfo2_r = FastOsc::new(1.0 / 11.0, sr, 1.45);

            for i in 0..total {
                let wave_l = (0.5 + 0.30 * lfo1_l.next_sin() + 0.20 * lfo2_l.next_sin()).clamp(0.08, 1.0);
                let wave_r = (0.5 + 0.30 * lfo1_r.next_sin() + 0.20 * lfo2_r.next_sin()).clamp(0.08, 1.0);
                let wl = rng.next_bipolar();
                let wr = rng.next_bipolar();
                let src_l = pink_l.next(wl) * 0.28 + brown_l.next(wl) * 0.22;
                let src_r = pink_r.next(wr) * 0.28 + brown_r.next(wr) * 0.22;
                let warm_l = lp_warm_l.process(src_l);
                let warm_r = lp_warm_r.process(src_r);
                let air_l = lp_air_l.process(src_l);
                let air_r = lp_air_r.process(src_r);
                left[i] = (warm_l * (1.0 - wave_l * 0.65) + air_l * (wave_l * 0.65)) * (0.38 + 0.56 * wave_l);
                right[i] = (warm_r * (1.0 - wave_r * 0.65) + air_r * (wave_r * 0.65)) * (0.38 + 0.56 * wave_r);
            }
        }

        "night_train" => {
            let mut brown_l = BrownNoise::default();
            let mut brown_r = BrownNoise::default();
            let mut pink_l = PinkNoise::default();
            let mut pink_r = PinkNoise::default();
            let mut lp_l = Biquad::lowpass(sr, 210.0, 0.72);
            let mut lp_r = Biquad::lowpass(sr, 195.0, 0.72);
            let mut hum_osc = FastOsc::new(48.0, sr, 0.0);
            let mut sway_osc = FastOsc::new(0.22, sr, 0.3);

            for i in 0..total {
                let sway = 0.88 + 0.12 * sway_osc.next_sin();
                let bed_l = lp_l.process(brown_l.next(rng.next_bipolar()) * 0.42 + pink_l.next(rng.next_bipolar()) * 0.06);
                let bed_r = lp_r.process(brown_r.next(rng.next_bipolar()) * 0.42 + pink_r.next(rng.next_bipolar()) * 0.06);
                let hum = hum_osc.next_sin() * 0.025;
                left[i] = (bed_l + hum) * sway * 0.85;
                right[i] = (bed_r + hum) * (1.9 - sway) * 0.82;
            }

            // Dezente rhythmische Schienenstöße (Doppelschlag alle ~1,2 s)
            let cadence_sec = 1.2_f64;
            let count = ((dur + cf_sec) / cadence_sec).ceil() as usize;
            for step in 0..count {
                let base_start = ((step as f64) * cadence_sec * (sr_u32 as f64)).round() as usize;
                for (offset_ms, gain) in [(0.0f32, 0.11f32), (165.0f32, 0.085f32)] {
                    let start = base_start + ((sr * offset_ms / 1000.0) as usize);
                    if start >= total {
                        continue;
                    }
                    let len = ((sr * 0.065) as usize).min(total - start);
                    let mut thud_lp = Biquad::lowpass(sr, 290.0, 0.9);
                    for k in 0..len {
                        let kt = (k as f32) / sr;
                        let env = (kt * 450.0).min(1.0) * (-kt * 55.0).exp();
                        let s = thud_lp.process(
                            rng.next_bipolar() * 0.45 + (2.0 * PI * 68.0 * kt).sin() * 0.55,
                        ) * env
                            * gain;
                        left[start + k] += s * 0.96;
                        right[start + k] += s * 1.00;
                    }
                }
            }
        }

        "window_wind" => {
            let mut pink_l = PinkNoise::default();
            let mut pink_r = PinkNoise::default();
            let mut bp_low_l = Biquad::bandpass(sr, 280.0, 1.35);
            let mut bp_low_r = Biquad::bandpass(sr, 265.0, 1.35);
            let mut bp_hi_l = Biquad::bandpass(sr, 620.0, 1.9);
            let mut bp_hi_r = Biquad::bandpass(sr, 590.0, 1.9);

            let mut gust1 = FastOsc::new(0.08, sr, 0.0);
            let mut gust2 = FastOsc::new(0.13, sr, 1.1);
            let mut gust3 = FastOsc::new(0.21, sr, 2.4);

            for i in 0..total {
                let g1 = gust1.next_sin();
                let g2 = gust2.next_sin();
                let g3 = gust3.next_sin();
                let gust_l = (0.45 + 0.28 * g1 + 0.17 * g2 + 0.10 * g3).clamp(0.08, 1.0);
                let gust_r = (0.45 + 0.24 * g1 + 0.21 * g2 - 0.08 * g3).clamp(0.08, 1.0);

                let pl = pink_l.next(rng.next_bipolar());
                let pr = pink_r.next(rng.next_bipolar());
                let low_l = bp_low_l.process(pl);
                let low_r = bp_low_r.process(pr);
                let hi_l = bp_hi_l.process(pl) * gust_l * 0.55;
                let hi_r = bp_hi_r.process(pr) * gust_r * 0.55;
                left[i] = (low_l * 0.42 + hi_l) * (0.35 + 0.65 * gust_l);
                right[i] = (low_r * 0.42 + hi_r) * (0.35 + 0.65 * gust_r);
            }
        }

        // "soft_room"
        _ => {
            let mut pink_l = PinkNoise::default();
            let mut pink_r = PinkNoise::default();
            let mut brown_l = BrownNoise::default();
            let mut brown_r = BrownNoise::default();
            let mut lp_l = Biquad::lowpass(sr, 480.0, 0.6);
            let mut lp_r = Biquad::lowpass(sr, 460.0, 0.6);

            let mut breath_osc = FastOsc::new(0.08, sr, 0.0);
            for i in 0..total {
                let breath = 0.92 + 0.08 * breath_osc.next_sin();
                let wl = rng.next_bipolar();
                let wr = rng.next_bipolar();
                let sl = pink_l.next(wl) * 0.08 + brown_l.next(wl) * 0.10;
                let sr_v = pink_r.next(wr) * 0.08 + brown_r.next(wr) * 0.10;
                left[i] = lp_l.process(sl) * breath * 0.45;
                right[i] = lp_r.process(sr_v) * breath * 0.45;
            }
        }
    }

    crossfade_stereo_loop(&mut left, &mut right, n, cf);

    let mut interleaved = Vec::with_capacity(n * 2);
    for i in 0..n {
        interleaved.push(soft_limit(left[i]));
        interleaved.push(soft_limit(right[i]));
    }
    interleaved
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synthesizes_spec009_ambience_presets_cleanly() {
        let presets = list_ambience_presets();
        for id in ["ocean", "night_train", "window_wind"] {
            assert!(is_valid_ambience_preset(id));
            assert_eq!(normalize_ambience_preset(id), id);
            assert!(presets.iter().any(|p| p.id == id));

            let buf = synthesize_ambience_stereo(id, 44_100, 4.0, 42);
            assert_eq!(buf.len(), 4 * 44_100 * 2);
            assert!(buf.iter().all(|s| s.is_finite() && s.abs() <= 1.0));
            let energy: f32 = buf.iter().map(|s| s * s).sum();
            assert!(energy > 1.0, "Preset {id} darf nicht stumm sein");
        }
    }
}
