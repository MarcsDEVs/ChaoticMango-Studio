// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Facet EQ DSP: 8-band dynamic parametric EQ.
//!
//! Filters are biquad-based (bell, shelf, notch, band pass, tilt). Steeper cut slopes cascade the
//! biquad. Every band can run a small envelope follower when dynamics are on, so its gain reacts
//! around its threshold.

use nih_plug::prelude::*;
use os_plugkit::vals::Vals;

use crate::params::{BandType, FacetParams};

pub const BANDS: usize = 8;

/// One biquad (Direct Form II transposed).
#[derive(Clone, Copy, Debug)]
struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    z1: f32,
    z2: f32,
}

impl Biquad {
    fn new() -> Self {
        Self { b0: 1.0, b1: 0.0, b2: 0.0, a1: 0.0, a2: 0.0, z1: 0.0, z2: 0.0 }
    }

    fn reset(&mut self) {
        self.z1 = 0.0;
        self.z2 = 0.0;
    }

    fn bell(rate: f32, fc: f32, gain_db: f32, q: f32) -> Self {
        let a = 10.0f32.powf(gain_db / 40.0);
        let w0 = 2.0 * std::f32::consts::PI * fc / rate;
        let alpha = w0.sin() / (2.0 * q);
        let cos = w0.cos();
        let b0 = 1.0 + alpha * a;
        let b1 = -2.0 * cos;
        let b2 = 1.0 - alpha * a;
        let a0 = 1.0 + alpha / a;
        let a1 = -2.0 * cos;
        let a2 = 1.0 - alpha / a;
        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
            z1: 0.0,
            z2: 0.0,
        }
    }

    fn low_shelf(rate: f32, fc: f32, gain_db: f32) -> Self {
        let a = 10.0f32.powf(gain_db / 40.0);
        let w0 = 2.0 * std::f32::consts::PI * fc / rate;
        let alpha = w0.sin() / 2.0 * ((a + 1.0 / a) * (1.0 / 0.7 - 1.0) + 2.0).sqrt();
        let cos = w0.cos();
        let b0 = a * ((a + 1.0) - (a - 1.0) * cos + 2.0 * alpha.sqrt());
        let b1 = 2.0 * a * ((a - 1.0) - (a + 1.0) * cos);
        let b2 = a * ((a + 1.0) - (a - 1.0) * cos - 2.0 * alpha.sqrt());
        let a0 = (a + 1.0) + (a - 1.0) * cos + 2.0 * alpha.sqrt();
        let a1 = -2.0 * ((a - 1.0) + (a + 1.0) * cos);
        let a2 = (a + 1.0) + (a - 1.0) * cos - 2.0 * alpha.sqrt();
        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
            z1: 0.0,
            z2: 0.0,
        }
    }

    fn high_shelf(rate: f32, fc: f32, gain_db: f32) -> Self {
        let a = 10.0f32.powf(gain_db / 40.0);
        let w0 = 2.0 * std::f32::consts::PI * fc / rate;
        let alpha = w0.sin() / 2.0 * ((a + 1.0 / a) * (1.0 / 0.7 - 1.0) + 2.0).sqrt();
        let cos = w0.cos();
        let b0 = a * ((a + 1.0) + (a - 1.0) * cos + 2.0 * alpha.sqrt());
        let b1 = -2.0 * a * ((a + 1.0) + (a - 1.0) * cos);
        let b2 = a * ((a + 1.0) - (a - 1.0) * cos + 2.0 * alpha.sqrt());
        let a0 = (a + 1.0) - (a - 1.0) * cos + 2.0 * alpha.sqrt();
        let a1 = 2.0 * ((a - 1.0) - (a + 1.0) * cos);
        let a2 = (a + 1.0) - (a - 1.0) * cos - 2.0 * alpha.sqrt();
        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
            z1: 0.0,
            z2: 0.0,
        }
    }

    fn highpass(rate: f32, fc: f32, q: f32) -> Self {
        let c = 1.0 / (fc / rate).tan();
        let a1 = 2.0 * (c * c - 1.0) / (c * c + c / q + 1.0);
        let a2 = (c * c - c / q + 1.0) / (c * c + c / q + 1.0);
        let b0 = c * c / (c * c + c / q + 1.0);
        let b1 = -2.0 * b0;
        let b2 = b0;
        Self { b0, b1, b2, a1, a2, z1: 0.0, z2: 0.0 }
    }

    fn lowpass(rate: f32, fc: f32, q: f32) -> Self {
        let c = 1.0 / (fc / rate).tan();
        let a1 = 2.0 * (c * c - 1.0) / (c * c + c / q + 1.0);
        let a2 = (c * c - c / q + 1.0) / (c * c + c / q + 1.0);
        let b0 = 1.0 / (c * c + c / q + 1.0);
        let b1 = 2.0 * b0;
        let b2 = b0;
        Self { b0, b1, b2, a1, a2, z1: 0.0, z2: 0.0 }
    }

    fn notch(rate: f32, fc: f32, q: f32) -> Self {
        let w0 = 2.0 * std::f32::consts::PI * fc / rate;
        let alpha = w0.sin() / (2.0 * q);
        let cos = w0.cos();
        Self {
            b0: 1.0,
            b1: -2.0 * cos,
            b2: 1.0,
            a1: -2.0 * cos,
            a2: 1.0 - alpha,
            z1: 0.0,
            z2: 0.0,
        }
    }

    fn band_pass(rate: f32, fc: f32, q: f32) -> Self {
        let w0 = 2.0 * std::f32::consts::PI * fc / rate;
        let alpha = w0.sin() / (2.0 * q);
        let cos = w0.cos();
        Self {
            b0: w0.sin() * alpha,
            b1: 0.0,
            b2: -w0.sin() * alpha,
            a1: -2.0 * cos,
            a2: 1.0 - alpha,
            z1: 0.0,
            z2: 0.0,
        }
    }

    #[inline]
    fn process(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.z1;
        self.z1 = self.b1 * x - self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        y
    }
}

/// How many times to cascade a cut biquad to approximate its slope.
fn cut_passes(band_type: BandType) -> usize {
    match band_type {
        BandType::LowCut6 | BandType::HighCut6 => 1,
        BandType::LowCut12 | BandType::HighCut12 => 2,
        BandType::LowCut24 | BandType::HighCut24 => 3,
        BandType::LowCut48 | BandType::HighCut48 => 4,
        BandType::LowCut96 | BandType::HighCut96 => 6,
        _ => 1,
    }
}

/// One EQ band: filter + optional dynamics envelope.
struct Band {
    filter: Biquad,
    dyn_env: f32,
    dyn_gain: f32,
}

impl Band {
    fn new() -> Self {
        Self { filter: Biquad::new(), dyn_env: 0.0, dyn_gain: 1.0 }
    }

    fn reset(&mut self) {
        self.filter.reset();
        self.dyn_env = 0.0;
        self.dyn_gain = 1.0;
    }

    fn set(&mut self, rate: f32, band_type: BandType, fc: f32, gain_db: f32, q: f32) {
        self.filter = match band_type {
            BandType::Bell => Biquad::bell(rate, fc, gain_db, q),
            BandType::LowShelf => Biquad::low_shelf(rate, fc, gain_db),
            BandType::HighShelf => Biquad::high_shelf(rate, fc, gain_db),
            BandType::LowCut6 | BandType::LowCut12 | BandType::LowCut24
            | BandType::LowCut48 | BandType::LowCut96 => Biquad::highpass(rate, fc, q),
            BandType::HighCut6 | BandType::HighCut12 | BandType::HighCut24
            | BandType::HighCut48 | BandType::HighCut96 => Biquad::lowpass(rate, fc, q),
            BandType::Notch => Biquad::notch(rate, fc, q),
            BandType::BandPass => Biquad::band_pass(rate, fc, q),
            BandType::Tilt => Biquad::bell(rate, fc, gain_db, q),
        };
    }

    /// Dynamics envelope around threshold; returns the gain multiplier to apply.
    fn dynamics(
        &mut self,
        input: f32,
        threshold_db: f32,
        range_db: f32,
        attack_ms: f32,
        release_ms: f32,
        rate: f32,
    ) -> f32 {
        let threshold = 10.0f32.powf(threshold_db / 20.0);
        let input_abs = input.abs();
        let coeff_a = (-1.0 / (attack_ms / 1000.0 * rate.max(1.0))).exp();
        let coeff_r = (-1.0 / (release_ms / 1000.0 * rate.max(1.0))).exp();
        self.dyn_env = if input_abs > self.dyn_env {
            self.dyn_env + coeff_a * (input_abs - self.dyn_env)
        } else {
            self.dyn_env + coeff_r * (input_abs - self.dyn_env)
        };
        let over = (self.dyn_env / threshold).max(1e-6);
        let target_gain = if range_db >= 0.0 {
            if over > 1.0 { 1.0 + (over - 1.0) * 10.0f32.powf(range_db / 20.0) } else { 1.0 }
        } else {
            if over > 1.0 { 1.0 + (over - 1.0) * 0.5 } else { 1.0 }
        };
        let gc = (-1.0 / (attack_ms / 1000.0 * rate.max(1.0))).exp();
        let gr = (-1.0 / (release_ms / 1000.0 * rate.max(1.0))).exp();
        self.dyn_gain = if target_gain > self.dyn_gain {
            self.dyn_gain + gc * (target_gain - self.dyn_gain)
        } else {
            self.dyn_gain + gr * (target_gain - self.dyn_gain)
        };
        self.dyn_gain
    }

    #[inline]
    fn process(&mut self, x: f32) -> f32 {
        self.filter.process(x)
    }

    fn tilt(&mut self, rate: f32, fc: f32, gain_db: f32, x: f32) -> f32 {
        let ls = Biquad::low_shelf(rate, fc, -gain_db);
        let hs = Biquad::high_shelf(rate, fc, gain_db);
        let mut ls_filter = ls;
        let mut hs_filter = hs;
        let y1 = ls_filter.process(x);
        let y2 = hs_filter.process(x);
        y1 + y2 - x
    }
}

/// The whole EQ: BANDS + phase mode.
pub struct FacetDsp {
    bands: [Band; BANDS],
    rate: f32,
}

impl FacetDsp {
    pub fn new(rate: f32) -> Self {
        Self {
            bands: std::array::from_fn(|_| Band::new()),
            rate,
        }
    }

    pub fn set_rate(&mut self, rate: f32) {
        self.rate = rate;
    }

    pub fn reset(&mut self) {
        for b in &mut self.bands {
            b.reset();
        }
    }

    pub fn process(&mut self, buffer: &mut Buffer, vals: &Vals, rate: f32) {
        // Read all parameter values once per block.
        let mut band_type = [BandType::Bell; BANDS];
        let mut fc = [1000.0f32; BANDS];
        let mut gain = [0.0f32; BANDS];
        let mut q = [1.0f32; BANDS];
        let mut dyn_on = [false; BANDS];
        let mut thresh = [0.0f32; BANDS];
        let mut range = [0.0f32; BANDS];
        let mut attack = [10.0f32; BANDS];
        let mut release = [100.0f32; BANDS];

        for i in 0..BANDS {
            let pre = format!("band{}", i + 1);
            band_type[i] = match vals.norm(format!("{} type", pre).as_str()).round() as i32 {
                1 => BandType::LowShelf,
                2 => BandType::HighShelf,
                3 => BandType::LowCut6,
                4 => BandType::LowCut12,
                5 => BandType::LowCut24,
                6 => BandType::LowCut48,
                7 => BandType::LowCut96,
                8 => BandType::HighCut6,
                9 => BandType::HighCut12,
                10 => BandType::HighCut24,
                11 => BandType::HighCut48,
                12 => BandType::HighCut96,
                13 => BandType::Notch,
                14 => BandType::BandPass,
                15 => BandType::Tilt,
                _ => BandType::Bell,
            };
            fc[i] = vals.norm(format!("{} freq", pre).as_str());
            gain[i] = vals.norm(format!("{} gain", pre).as_str());
            q[i] = vals.norm(format!("{} Q", pre).as_str());
            dyn_on[i] = vals.norm(format!("{} dyn", pre).as_str()) > 0.5;
            thresh[i] = vals.norm(format!("{} thresh", pre).as_str());
            range[i] = vals.norm(format!("{} range", pre).as_str());
            attack[i] = vals.norm(format!("{} attack", pre).as_str());
            release[i] = vals.norm(format!("{} release", pre).as_str());
            self.bands[i].set(rate, band_type[i], fc[i], gain[i], q[i]);
        }

        let channels = buffer.as_slice();
        let ch_count = channels.len();
        let len = channels.iter().map(|c| c.len()).min().unwrap_or(0);
        // Use the left channel (ch 0) as the dynamics detector for all bands.
        for i in 0..len {
            let det = if ch_count > 0 && i < channels[0].len() {
                channels[0][i]
            } else {
                0.0
            };

            // Run dynamics envelopes on the detector channel.
            let mut dyn_gains = [1.0f32; BANDS];
            for b in 0..BANDS {
                if dyn_on[b] {
                    dyn_gains[b] = self.bands[b].dynamics(
                        det,
                        thresh[b],
                        range[b],
                        attack[b],
                        release[b],
                        rate,
                    );
                }
            }

            for ch in 0..ch_count {
                let x = channels[ch][i];
                let mut y = x;
                for b in 0..BANDS {
                    let band_type = band_type[b];
                    let mut filtered = self.bands[b].process(x);
                    // Cascade steeper cuts.
                    let passes = cut_passes(band_type);
                    for _ in 1..passes {
                        // Re-apply with the same coefficients (approx steeper slope).
                        filtered = self.bands[b].process(filtered);
                    }
                    if band_type == BandType::Tilt {
                        y += self.bands[b].tilt(rate, fc[b], gain[b], x) * dyn_gains[b];
                    } else {
                        y += (filtered - x) * dyn_gains[b];
                    }
                }
                channels[ch][i] = y.tanh();
            }
        }
    }
}
