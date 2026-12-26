//! Reine Rust-DSP-Bausteine für organische Tasten-Variationen, prozedurale Fallbacks
//! und nahtlose Raumton-Loops (ohne PyO3).

use std::f32::consts::PI;

use serde::{Deserialize, Serialize};

use crate::engine::KeySoundKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UiClickStyle {
    Mechanical,
    SciFi,
}

/// Schneller, deterministischer PRNG (Xorshift64*).
#[derive(Clone, Debug)]
pub struct Rng64 {
    state: u64,
}

impl Rng64 {
    pub fn new(seed: u64) -> Self {
        let s = if seed == 0 {
            0x9E37_79B9_7F4A_7C15
        } else {
            seed ^ 0xA076_1D64_78BD_642F
        };
        Self { state: s }
    }

    #[inline]
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    #[inline]
    pub fn next_f32(&mut self) -> f32 {
        ((self.next_u64() >> 40) as f32) * (1.0 / 16_777_216.0)
    }

    #[inline]
    pub fn next_bipolar(&mut self) -> f32 {
        self.next_f32() * 2.0 - 1.0
    }
}

#[inline]
pub fn i16_to_f32(s: i16) -> f32 {
    (s as f32) / 32768.0
}

#[inline]
pub fn soft_limit(x: f32) -> f32 {
    let ax = x.abs();
    if ax <= 0.80 {
        x
    } else {
        let excess = (ax - 0.80) / 0.20;
        x.signum() * (0.80 + 0.19 * excess.tanh())
    }
}

/// Klassischer Biquad-Filter (RBJ Audio EQ Cookbook, Direct Form II Transposed).
#[derive(Clone, Debug)]
pub struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    z1: f32,
    z2: f32,
}

impl Biquad {
    fn from_coeffs(b0: f32, b1: f32, b2: f32, a0: f32, a1: f32, a2: f32) -> Self {
        let inv = 1.0 / a0.max(1e-6);
        Self {
            b0: b0 * inv,
            b1: b1 * inv,
            b2: b2 * inv,
            a1: a1 * inv,
            a2: a2 * inv,
            z1: 0.0,
            z2: 0.0,
        }
    }

    pub fn lowpass(sample_rate: f32, freq_hz: f32, q: f32) -> Self {
        let f = freq_hz.clamp(20.0, sample_rate * 0.46);
        let w0 = 2.0 * PI * f / sample_rate;
        let cos_w0 = w0.cos();
        let alpha = w0.sin() / (2.0 * q.max(0.1));
        Self::from_coeffs(
            (1.0 - cos_w0) * 0.5,
            1.0 - cos_w0,
            (1.0 - cos_w0) * 0.5,
            1.0 + alpha,
            -2.0 * cos_w0,
            1.0 - alpha,
        )
    }

    pub fn highpass(sample_rate: f32, freq_hz: f32, q: f32) -> Self {
        let f = freq_hz.clamp(10.0, sample_rate * 0.45);
        let w0 = 2.0 * PI * f / sample_rate;
        let cos_w0 = w0.cos();
        let alpha = w0.sin() / (2.0 * q.max(0.1));
        Self::from_coeffs(
            (1.0 + cos_w0) * 0.5,
            -(1.0 + cos_w0),
            (1.0 + cos_w0) * 0.5,
            1.0 + alpha,
            -2.0 * cos_w0,
            1.0 - alpha,
        )
    }

    pub fn bandpass(sample_rate: f32, freq_hz: f32, q: f32) -> Self {
        let f = freq_hz.clamp(20.0, sample_rate * 0.45);
        let w0 = 2.0 * PI * f / sample_rate;
        let cos_w0 = w0.cos();
        let alpha = w0.sin() / (2.0 * q.max(0.1));
        Self::from_coeffs(alpha, 0.0, -alpha, 1.0 + alpha, -2.0 * cos_w0, 1.0 - alpha)
    }

    #[inline]
    pub fn process(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.z1;
        self.z1 = self.b1 * x - self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        y
    }
}

/// Paul-Kellet-Rosa-Rauschfilter.
#[derive(Default)]
pub(crate) struct PinkNoise {
    b0: f32,
    b1: f32,
    b2: f32,
    b3: f32,
    b4: f32,
    b5: f32,
    b6: f32,
}

impl PinkNoise {
    #[inline]
    pub(crate) fn next(&mut self, white: f32) -> f32 {
        self.b0 = 0.99886 * self.b0 + white * 0.0555179;
        self.b1 = 0.99332 * self.b1 + white * 0.0750759;
        self.b2 = 0.96900 * self.b2 + white * 0.1538520;
        self.b3 = 0.86650 * self.b3 + white * 0.3104856;
        self.b4 = 0.55000 * self.b4 + white * 0.5329522;
        self.b5 = -0.7616 * self.b5 - white * 0.0168980;
        let out = self.b0 + self.b1 + self.b2 + self.b3 + self.b4 + self.b5 + self.b6 + white * 0.5362;
        self.b6 = white * 0.115926;
        out * 0.11
    }
}

/// Sanftes Braunrauschen.
#[derive(Default)]
pub(crate) struct BrownNoise {
    last: f32,
}

impl BrownNoise {
    #[inline]
    pub(crate) fn next(&mut self, white: f32) -> f32 {
        self.last = (self.last * 0.992 + white * 0.045).clamp(-1.0, 1.0);
        self.last
    }
}

/// Kubische Catmull-Rom-Interpolation für organische Tonhöhenvariationen.
pub fn resample_pitch(src: &[f32], rate_ratio: f32) -> Vec<f32> {
    if src.is_empty() {
        return Vec::new();
    }
    let ratio = rate_ratio.clamp(0.5, 2.0) as f64;
    let out_len = (((src.len() as f64) / ratio).round() as usize).max(1);
    let mut out = Vec::with_capacity(out_len);
    let max_idx = (src.len() - 1) as isize;

    let sample_at = |i: isize| -> f32 { src[i.clamp(0, max_idx) as usize] };

    for i in 0..out_len {
        let pos = (i as f64) * ratio;
        let idx = pos.floor() as isize;
        let t = (pos - (idx as f64)) as f32;

        let p0 = sample_at(idx - 1);
        let p1 = sample_at(idx);
        let p2 = sample_at(idx + 1);
        let p3 = sample_at(idx + 2);

        let t2 = t * t;
        let t3 = t2 * t;
        let val = 0.5
            * ((2.0 * p1)
                + (-p0 + p2) * t
                + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
                + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t3);
        out.push(val);
    }
    out
}

/// Führt kanalgetrennte Puffer in einen interleaved Sample-Puffer zusammen.
pub fn interleave_channels(channels: &[Vec<f32>]) -> Vec<f32> {
    if channels.is_empty() {
        return Vec::new();
    }
    if channels.len() == 1 {
        return channels[0].clone();
    }
    let ch_count = channels.len();
    let frame_count = channels.iter().map(Vec::len).min().unwrap_or(0);
    let mut out = Vec::with_capacity(frame_count * ch_count);
    for f in 0..frame_count {
        for ch in channels {
            out.push(ch[f]);
        }
    }
    out
}

/// Erzeugt leichte organische Variationen (Tonhöhe, brillanter Tiefpass, Pegel, 2-ms-End-Fade)
/// unter Erhalt der Kanalanzahl. Gibt pro Variation einen fertig interleaved Puffer zurück.
pub fn build_channel_variations(
    channels: &[Vec<f32>],
    sample_rate: u32,
    count: usize,
    pitch_center: f32,
    pitch_jitter: f32,
    gain: f32,
    seed: u64,
) -> Vec<Vec<f32>> {
    if channels.is_empty() || channels[0].is_empty() {
        return Vec::new();
    }
    let mut rng = Rng64::new(seed);
    let sr = sample_rate.max(8000) as f32;
    let jitter = pitch_jitter.clamp(0.0, 0.25);
    let mut variants = Vec::with_capacity(count.max(1));

    for _ in 0..count.max(1) {
        let pitch = pitch_center * (1.0 + rng.next_bipolar() * jitter);
        let cutoff = (sr * (0.32 + rng.next_f32() * 0.14)).clamp(3200.0, sr * 0.46);
        let v_gain = gain * (0.92 + rng.next_f32() * 0.13);

        let mut processed_ch: Vec<Vec<f32>> = Vec::with_capacity(channels.len());
        for ch in channels {
            let mut resampled = resample_pitch(ch, pitch);
            let mut lp = Biquad::lowpass(sr, cutoff, 0.7071);
            for s in &mut resampled {
                *s = soft_limit(lp.process(*s) * v_gain);
            }
            let fade = ((sr * 0.002) as usize).min(resampled.len());
            let len = resampled.len();
            for i in 0..fade {
                let k = 1.0 - (i as f32 / fade as f32);
                resampled[len - fade + i] *= k;
            }
            processed_ch.push(resampled);
        }
        variants.push(interleave_channels(&processed_ch));
    }
    variants
}

/// Erzeugt leichte organische Variationen (Tonhöhe, Filter, Pegel) eines Mono-Samples.
pub fn build_variations(
    base: &[f32],
    sample_rate: u32,
    count: usize,
    pitch_center: f32,
    gain: f32,
    seed: u64,
) -> Vec<Vec<f32>> {
    build_channel_variations(&[base.to_vec()], sample_rate, count, pitch_center, 0.03, gain, seed)
}

/// Erzeugt eine dezente Doppel-Anschlag-Variante kanalweise (z. B. für `Enter` aus `key.wav`).
pub fn build_double_tap_channels(
    channels: &[Vec<f32>],
    sample_rate: u32,
    delay_ms: f32,
    gain: f32,
) -> Vec<Vec<f32>> {
    channels
        .iter()
        .map(|ch| build_double_tap(ch, sample_rate, delay_ms, gain))
        .collect()
}

/// Erzeugt eine dezente Doppel-Anschlag-Variante (z. B. für `Enter` aus `key.wav`).
pub fn build_double_tap(base: &[f32], sample_rate: u32, delay_ms: f32, gain: f32) -> Vec<f32> {
    let delay = ((sample_rate as f32) * (delay_ms / 1000.0)).round() as usize;
    let first = resample_pitch(base, 0.90);
    let second = resample_pitch(base, 0.78);
    let total = (delay + second.len()).max(first.len());
    let mut out = vec![0.0; total];
    for (i, s) in first.iter().enumerate() {
        out[i] += s * gain * 0.85;
    }
    for (i, s) in second.iter().enumerate() {
        out[delay + i] += s * gain;
    }
    for s in &mut out {
        *s = soft_limit(*s);
    }
    out
}

/// Prozeduraler Taktil-Fallback, falls keine WAV-Dateien vorhanden sind.
pub fn synthesize_fallback_key(kind: KeySoundKind, sample_rate: u32, seed: u64) -> Vec<f32> {
    let sr = sample_rate.max(8000) as f32;
    let mut rng = Rng64::new(seed);

    match kind {
        KeySoundKind::Bell => {
            let len = (sr * 0.75) as usize;
            let mut out = Vec::with_capacity(len);
            for i in 0..len {
                let t = (i as f32) / sr;
                let env = (-t * 6.5).exp() * (1.0 - (-t * 800.0).exp());
                let s = (2.0 * PI * 1980.0 * t).sin() * 0.48
                    + (2.0 * PI * 3992.0 * t).sin() * 0.22 * (-t * 9.0).exp()
                    + (2.0 * PI * 5910.0 * t).sin() * 0.08 * (-t * 14.0).exp();
                out.push(soft_limit(s * env * 0.52));
            }
            out
        }
        _ => {
            let (dur, freq, q, gain) = match kind {
                KeySoundKind::Space => (0.060, 780.0, 1.3, 0.58),
                KeySoundKind::Enter => (0.085, 620.0, 1.1, 0.72),
                KeySoundKind::Backspace => (0.042, 1650.0, 1.9, 0.42),
                _ => (0.048, 1280.0, 1.6, 0.54),
            };
            let len = (sr * dur) as usize;
            let mut bp = Biquad::bandpass(sr, freq + rng.next_bipolar() * 90.0, q);
            let mut hp = Biquad::highpass(sr, 180.0, 0.7);
            let mut out = Vec::with_capacity(len);
            for i in 0..len {
                let t = (i as f32) / sr;
                let noise = rng.next_bipolar();
                let body_env = (-t * 95.0).exp();
                let click_env = (-t * 420.0).exp();
                let body = (2.0 * PI * (180.0 + freq * 0.1) * t).sin() * body_env * 0.28;
                let click = bp.process(hp.process(noise)) * (click_env * 1.15 + body_env * 0.35);
                out.push(soft_limit((click + body) * gain));
            }
            out
        }
    }
}

/// Erzeugt eine warme, nahtlos loopbare Raumton-Ambience (Mono).
pub fn synthesize_ambience_loop(sample_rate: u32, seconds: f32) -> Vec<f32> {
    let sr = sample_rate.max(8000) as f32;
    let total = (sr * seconds.clamp(2.0, 12.0)).round() as usize;
    let fade = (sr * 0.6).round() as usize;
    let raw_len = total + fade;

    let mut rng = Rng64::new(0x5A17_9C31);
    let mut pink = PinkNoise::default();
    let mut brown = BrownNoise::default();
    let mut lp = Biquad::lowpass(sr, 680.0, 0.65);

    let mut raw = Vec::with_capacity(raw_len);
    for _ in 0..raw_len {
        let w = rng.next_bipolar();
        let p = pink.next(w);
        let b = brown.next(w);
        let sample = lp.process(p * 0.35 + b * 0.65) * 0.18;
        raw.push(soft_limit(sample));
    }

    let mut out = raw[..total].to_vec();
    for i in 0..fade {
        let alpha = (i as f32) / (fade as f32);
        let tail = raw[total + i];
        out[i] = out[i] * alpha + tail * (1.0 - alpha);
    }
    out
}

/// Erzeugt einen winzigen, gedämpften UI-Mikro-Klick für Drawer und Kippschalter.
pub fn synthesize_ui_click(style: UiClickStyle, sample_rate: u32) -> Vec<f32> {
    let sr = sample_rate.max(8000) as f32;
    match style {
        UiClickStyle::Mechanical => {
            let len = (sr * 0.028) as usize;
            let mut rng = Rng64::new(0xC11C_0001);
            let mut bp = Biquad::bandpass(sr, 1850.0, 2.4);
            let mut out = Vec::with_capacity(len);
            for i in 0..len {
                let t = (i as f32) / sr;
                let env = (-t * 240.0).exp();
                let click = bp.process(rng.next_bipolar()) * 0.65;
                let thock = (2.0 * PI * 310.0 * t).sin() * (-t * 170.0).exp() * 0.35;
                out.push(soft_limit((click * env + thock) * 0.42));
            }
            out
        }
        UiClickStyle::SciFi => {
            let len = (sr * 0.036) as usize;
            let mut out = Vec::with_capacity(len);
            for i in 0..len {
                let t = (i as f32) / sr;
                let env = (1.0 - (-t * 1400.0).exp()) * (-t * 135.0).exp();
                let f = 1480.0 - 520.0 * (t / 0.036).min(1.0);
                let s = (2.0 * PI * f * t).sin() * 0.72 + (2.0 * PI * f * 2.0 * t).sin() * 0.16;
                out.push(soft_limit(s * env * 0.24));
            }
            out
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synthesizes_ui_clicks() {
        for style in [UiClickStyle::Mechanical, UiClickStyle::SciFi] {
            let buf = synthesize_ui_click(style, 44_100);
            assert!(!buf.is_empty());
            assert!(buf.iter().all(|s| s.is_finite() && s.abs() <= 1.0));
            let peak = buf.iter().map(|s| s.abs()).fold(0.0f32, f32::max);
            assert!(peak > 0.01);
        }
    }
}
