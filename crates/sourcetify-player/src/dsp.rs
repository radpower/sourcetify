//! Real-time 10-band stereo Biquad Equalizer, cascaded 24dB/oct Butterworth
//! "Underwater Effect" low-pass filter, and 24-band 1024-pt PCM FFT analyzer.

use std::f64::consts::PI;
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};

pub const EQ_BAND_FREQS: [f64; 10] = [
    32.0, 64.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0,
];
pub const DEFAULT_SAMPLE_RATE: f64 = 44_100.0;
const FFT_SIZE: usize = 1024;

/// Serializable EQ + Underwater DSP configuration shared with the React UI.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EqState {
    pub enabled: bool,
    pub underwater: bool,
    pub underwater_cutoff_hz: f32,
    pub preset: String,
    pub gains_db: [f32; 10],
}

impl Default for EqState {
    fn default() -> Self {
        Self {
            enabled: true,
            underwater: false,
            underwater_cutoff_hz: 420.0,
            preset: String::from("flat"),
            gains_db: [0.0; 10],
        }
    }
}

impl EqState {
    pub fn sanitized(mut self) -> Self {
        for g in &mut self.gains_db {
            *g = g.clamp(-12.0, 12.0);
        }
        self.underwater_cutoff_hz = self.underwater_cutoff_hz.clamp(160.0, 2000.0);
        self
    }
}

#[derive(Debug, Clone, Copy)]
struct BiquadCoeffs {
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
}

impl BiquadCoeffs {
    fn identity() -> Self {
        Self {
            b0: 1.0,
            b1: 0.0,
            b2: 0.0,
            a1: 0.0,
            a2: 0.0,
        }
    }

    fn peaking(sample_rate: f64, freq: f64, q: f64, gain_db: f64) -> Self {
        if gain_db.abs() < 0.05 {
            return Self::identity();
        }
        let a = 10.0_f64.powf(gain_db / 40.0);
        let w0 = 2.0 * PI * freq.clamp(16.0, sample_rate * 0.46) / sample_rate;
        let alpha = w0.sin() / (2.0 * q);
        let cos_w0 = w0.cos();

        let b0 = 1.0 + alpha * a;
        let b1 = -2.0 * cos_w0;
        let b2 = 1.0 - alpha * a;
        let a0 = 1.0 + alpha / a;
        let a1 = -2.0 * cos_w0;
        let a2 = 1.0 - alpha / a;

        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
        }
    }

    fn lowpass(sample_rate: f64, cutoff_hz: f64, q: f64) -> Self {
        let w0 = 2.0 * PI * cutoff_hz.clamp(80.0, sample_rate * 0.45) / sample_rate;
        let alpha = w0.sin() / (2.0 * q);
        let cos_w0 = w0.cos();

        let b0 = (1.0 - cos_w0) * 0.5;
        let b1 = 1.0 - cos_w0;
        let b2 = (1.0 - cos_w0) * 0.5;
        let a0 = 1.0 + alpha;
        let a1 = -2.0 * cos_w0;
        let a2 = 1.0 - alpha;

        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct BiquadChannel {
    z1: f64,
    z2: f64,
}

impl BiquadChannel {
    #[inline]
    fn process(&mut self, x: f64, c: BiquadCoeffs) -> f64 {
        let y = c.b0 * x + self.z1;
        self.z1 = c.b1 * x - c.a1 * y + self.z2;
        self.z2 = c.b2 * x - c.a2 * y;
        y
    }
}

struct SharedDspState {
    eq: EqState,
    eq_version: u64,
    bars24: [f32; 24],
}

/// Thread-safe handle shared between the Tauri IPC layer and the `librespot` audio sink thread.
#[derive(Clone)]
pub struct DspHandle {
    shared: Arc<Mutex<SharedDspState>>,
}

impl Default for DspHandle {
    fn default() -> Self {
        Self::new()
    }
}

impl DspHandle {
    pub fn new() -> Self {
        Self {
            shared: Arc::new(Mutex::new(SharedDspState {
                eq: EqState::default(),
                eq_version: 1,
                bars24: [0.0; 24],
            })),
        }
    }

    pub fn get_eq(&self) -> EqState {
        self.shared.lock().map(|s| s.eq.clone()).unwrap_or_default()
    }

    pub fn set_eq(&self, eq: EqState) -> EqState {
        let clean = eq.sanitized();
        if let Ok(mut s) = self.shared.lock() {
            s.eq = clean.clone();
            s.eq_version = s.eq_version.wrapping_add(1);
        }
        clean
    }

    pub fn latest_bars24(&self) -> [f32; 24] {
        self.shared.lock().map(|s| s.bars24).unwrap_or([0.0; 24])
    }

    fn snapshot_eq(&self, last_version: u64) -> Option<(u64, EqState)> {
        let guard = self.shared.lock().ok()?;
        if guard.eq_version != last_version {
            Some((guard.eq_version, guard.eq.clone()))
        } else {
            None
        }
    }

    fn publish_bars24(&self, bars: [f32; 24]) {
        if let Ok(mut guard) = self.shared.lock() {
            guard.bars24 = bars;
        }
    }
}

/// Audio-thread stateful DSP processor (10-band peaking EQ + 2-stage low-pass + PCM FFT).
pub struct DspProcessor {
    handle: DspHandle,
    sample_rate: f64,
    last_version: u64,
    eq_enabled: bool,
    underwater: bool,
    peaking: [BiquadCoeffs; 10],
    band_state_l: [BiquadChannel; 10],
    band_state_r: [BiquadChannel; 10],
    // 2 cascaded 2nd-order Butterworth stages = 4th-order (24 dB/oct) low-pass underwater filter
    lp_stage1: BiquadCoeffs,
    lp_stage2: BiquadCoeffs,
    lp_l: [BiquadChannel; 2],
    lp_r: [BiquadChannel; 2],
    // FFT ring buffer
    mono_buf: Vec<f32>,
    hann: Vec<f64>,
    agc_peak: f64,
    smooth_bars: [f32; 24],
}

impl DspProcessor {
    pub fn new(handle: DspHandle, sample_rate: f64) -> Self {
        let hann: Vec<f64> = (0..FFT_SIZE)
            .map(|i| 0.5 * (1.0 - (2.0 * PI * i as f64 / (FFT_SIZE - 1) as f64).cos()))
            .collect();
        let mut proc = Self {
            handle,
            sample_rate: sample_rate.max(8_000.0),
            last_version: 0,
            eq_enabled: true,
            underwater: false,
            peaking: [BiquadCoeffs::identity(); 10],
            band_state_l: [BiquadChannel::default(); 10],
            band_state_r: [BiquadChannel::default(); 10],
            lp_stage1: BiquadCoeffs::identity(),
            lp_stage2: BiquadCoeffs::identity(),
            lp_l: [BiquadChannel::default(); 2],
            lp_r: [BiquadChannel::default(); 2],
            mono_buf: Vec::with_capacity(FFT_SIZE * 2),
            hann,
            agc_peak: 0.25,
            smooth_bars: [0.0; 24],
        };
        proc.refresh_coeffs();
        proc
    }

    fn refresh_coeffs(&mut self) {
        if let Some((ver, eq)) = self.handle.snapshot_eq(self.last_version) {
            self.last_version = ver;
            self.eq_enabled = eq.enabled;
            self.underwater = eq.underwater;
            for (i, &freq) in EQ_BAND_FREQS.iter().enumerate() {
                self.peaking[i] =
                    BiquadCoeffs::peaking(self.sample_rate, freq, 1.41, f64::from(eq.gains_db[i]));
            }
            let cutoff = f64::from(eq.underwater_cutoff_hz);
            // Butterworth 4th-order Q factors for cascaded biquad stages
            self.lp_stage1 = BiquadCoeffs::lowpass(self.sample_rate, cutoff, 0.541_196_1);
            self.lp_stage2 = BiquadCoeffs::lowpass(self.sample_rate, cutoff, 1.306_563_0);
        }
    }

    /// Processes interleaved stereo `f64` PCM samples in-place and updates the 24-band FFT spectrum.
    pub fn process_stereo_f64(&mut self, samples: &mut [f64]) {
        self.refresh_coeffs();

        let frames = samples.len() / 2;
        for f in 0..frames {
            let mut l = samples[f * 2];
            let mut r = samples[f * 2 + 1];

            if self.eq_enabled {
                for b in 0..10 {
                    l = self.band_state_l[b].process(l, self.peaking[b]);
                    r = self.band_state_r[b].process(r, self.peaking[b]);
                }
            }

            if self.underwater {
                l = self.lp_l[0].process(l, self.lp_stage1);
                l = self.lp_l[1].process(l, self.lp_stage2);
                r = self.lp_r[0].process(r, self.lp_stage1);
                r = self.lp_r[1].process(r, self.lp_stage2);
            }

            // Soft clamp to avoid harsh digital clipping on heavy boosts
            l = l.clamp(-1.0, 1.0);
            r = r.clamp(-1.0, 1.0);
            samples[f * 2] = l;
            samples[f * 2 + 1] = r;

            self.mono_buf.push(((l + r) * 0.5) as f32);
        }

        if self.mono_buf.len() >= FFT_SIZE {
            let start = self.mono_buf.len() - FFT_SIZE;
            let mut re = [0.0_f64; FFT_SIZE];
            let mut im = [0.0_f64; FFT_SIZE];
            for (i, &w) in self.hann.iter().enumerate() {
                re[i] = f64::from(self.mono_buf[start + i]) * w;
            }
            self.mono_buf.drain(0..start.max(FFT_SIZE / 2));

            fft_radix2(&mut re, &mut im);

            let mut raw = [0.0_f64; 24];
            let half = FFT_SIZE / 2;
            let min_freq = 32.0_f64;
            let max_freq = (self.sample_rate * 0.44).min(16_000.0);
            let ratio = max_freq / min_freq;

            let mut frame_max = 0.0_f64;
            for (band, slot) in raw.iter_mut().enumerate() {
                let f0 = min_freq * ratio.powf(band as f64 / 24.0);
                let f1 = min_freq * ratio.powf((band + 1) as f64 / 24.0);
                let b0 =
                    ((f0 * FFT_SIZE as f64 / self.sample_rate).floor() as usize).clamp(1, half - 1);
                let b1 =
                    ((f1 * FFT_SIZE as f64 / self.sample_rate).ceil() as usize).clamp(b0 + 1, half);
                let mut sum = 0.0_f64;
                for k in b0..b1 {
                    sum += (re[k] * re[k] + im[k] * im[k]).sqrt();
                }
                let mag = sum / (b1 - b0) as f64;
                *slot = mag;
                if mag > frame_max {
                    frame_max = mag;
                }
            }

            if frame_max > self.agc_peak {
                self.agc_peak = self.agc_peak * 0.4 + frame_max * 0.6;
            } else {
                self.agc_peak = (self.agc_peak * 0.96).max(0.15);
            }

            for i in 0..24 {
                let norm = (raw[i] / self.agc_peak).clamp(0.0, 1.0) as f32;
                let alpha = if norm > self.smooth_bars[i] {
                    0.55
                } else {
                    0.18
                };
                self.smooth_bars[i] += (norm - self.smooth_bars[i]) * alpha;
            }
            self.handle.publish_bars24(self.smooth_bars);
        }
    }
}

fn fft_radix2(re: &mut [f64; FFT_SIZE], im: &mut [f64; FFT_SIZE]) {
    let n = FFT_SIZE;
    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }

    let mut len = 2;
    while len <= n {
        let ang = -2.0 * PI / len as f64;
        let wlen_re = ang.cos();
        let wlen_im = ang.sin();
        let half = len / 2;
        let mut i = 0;
        while i < n {
            let mut w_re = 1.0;
            let mut w_im = 0.0;
            for k in 0..half {
                let u_re = re[i + k];
                let u_im = im[i + k];
                let v_re = re[i + k + half] * w_re - im[i + k + half] * w_im;
                let v_im = re[i + k + half] * w_im + im[i + k + half] * w_re;
                re[i + k] = u_re + v_re;
                im[i + k] = u_im + v_im;
                re[i + k + half] = u_re - v_re;
                im[i + k + half] = u_im - v_im;
                let next_re = w_re * wlen_re - w_im * wlen_im;
                w_im = w_re * wlen_im + w_im * wlen_re;
                w_re = next_re;
            }
            i += len;
        }
        len <<= 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sine_stereo(freq: f64, frames: usize, amp: f64) -> Vec<f64> {
        let mut out = Vec::with_capacity(frames * 2);
        for i in 0..frames {
            let s = (2.0 * PI * freq * i as f64 / DEFAULT_SAMPLE_RATE).sin() * amp;
            out.push(s);
            out.push(s);
        }
        out
    }

    fn rms(samples: &[f64]) -> f64 {
        let skip = samples.len() / 4;
        let slice = &samples[skip..];
        let sum: f64 = slice.iter().map(|v| v * v).sum();
        (sum / slice.len() as f64).sqrt()
    }

    #[test]
    fn flat_eq_preserves_unity_gain() {
        let handle = DspHandle::new();
        let mut proc = DspProcessor::new(handle, DEFAULT_SAMPLE_RATE);
        let original = sine_stereo(440.0, 2048, 0.5);
        let mut buf = original.clone();
        proc.process_stereo_f64(&mut buf);
        assert!((rms(&buf) - rms(&original)).abs() < 0.001);
    }

    #[test]
    fn underwater_filter_attenuates_highs_and_keeps_bass() {
        let handle = DspHandle::new();
        handle.set_eq(EqState {
            enabled: true,
            underwater: true,
            underwater_cutoff_hz: 420.0,
            preset: String::from("underwater"),
            gains_db: [0.0; 10],
        });

        let mut proc_low = DspProcessor::new(handle.clone(), DEFAULT_SAMPLE_RATE);
        let mut low = sine_stereo(120.0, 4096, 0.5);
        let low_in = rms(&low);
        proc_low.process_stereo_f64(&mut low);
        let low_out = rms(&low);

        let mut proc_high = DspProcessor::new(handle, DEFAULT_SAMPLE_RATE);
        let mut high = sine_stereo(4000.0, 4096, 0.5);
        let high_in = rms(&high);
        proc_high.process_stereo_f64(&mut high);
        let high_out = rms(&high);

        assert!(low_out / low_in > 0.85, "bass should remain strong");
        assert!(high_out / high_in < 0.05, "4 kHz should drop > 26 dB");
    }

    #[test]
    fn pcm_fft_detects_bass_sine_in_low_bands() {
        let handle = DspHandle::new();
        let mut proc = DspProcessor::new(handle.clone(), DEFAULT_SAMPLE_RATE);
        let mut buf = sine_stereo(100.0, 2048, 0.6);
        proc.process_stereo_f64(&mut buf);
        let bars = handle.latest_bars24();
        let low_peak = bars[..8].iter().copied().fold(0.0_f32, f32::max);
        let high_peak = bars[16..].iter().copied().fold(0.0_f32, f32::max);
        assert!(low_peak > 0.4, "low_peak={low_peak}");
        assert!(low_peak > high_peak * 4.0, "high_peak={high_peak}");
    }
}
