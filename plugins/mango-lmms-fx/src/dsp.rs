// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! DSP for the Mango LMMS effect plugins. These are original Rust implementations of effects whose behaviour was studied in LMMS
//! (GPL-2.0-or-later); no LMMS code, artwork or presets are copied.

pub const MODES: usize = 9;
pub const MODE_NAMES: [&str; MODES] = [
    "Stereo Matrix",
    "Dispersion",
    "Frequency Shifter",
    "Amplifier",
    "Bass Booster",
    "Slew Distortion",
    "Crossover EQ",
    "Multitap Echo",
    "Multiband Up",
];

const HILBERT: [f32; 31] = [
    0.0, -0.0317, 0.0, -0.0374, 0.0, -0.0461, 0.0, -0.0599, 0.0, -0.0834, 0.0, -0.1245, 0.0,
    -0.2115, 0.0, 0.6350, 0.0, 0.2115, 0.0, 0.1245, 0.0, 0.0834, 0.0, 0.0599, 0.0, 0.0461, 0.0,
    0.0374, 0.0, 0.0317, 0.0,
];

pub struct Dsp {
    rate: f32,
    // Dispersion
    ap_x0: [[f32; 2]; 64],
    ap_x1: [[f32; 2]; 64],
    ap_y0: [[f32; 2]; 64],
    ap_y1: [[f32; 2]; 64],
    feedback: [f32; 2],
    integrator: [f32; 2],
    // Hilbert shifter
    hilbert: [[f32; 31]; 2],
    hpos: usize,
    phase: f32,
    // Booster/distortion/eq
    low: [f32; 2],
    low2: [f32; 2],
    slew: [f32; 2],
    // Multiband dynamics
    env: [f32; 3],
    gain: [f32; 3],
    // Echo
    echo: Vec<[f32; 2]>,
    echo_pos: usize,
}

impl Default for Dsp {
    fn default() -> Self {
        Self {
            rate: 0.0,
            ap_x0: [[0.0; 2]; 64],
            ap_x1: [[0.0; 2]; 64],
            ap_y0: [[0.0; 2]; 64],
            ap_y1: [[0.0; 2]; 64],
            feedback: [0.0; 2],
            integrator: [0.0; 2],
            hilbert: [[0.0; 31]; 2],
            hpos: 0,
            phase: 0.0,
            low: [0.0; 2],
            low2: [0.0; 2],
            slew: [0.0; 2],
            env: [0.0; 3],
            gain: [1.0; 3],
            echo: Vec::new(),
            echo_pos: 0,
        }
    }
}

impl Dsp {
    pub fn new(rate: f32) -> Self {
        Self {
            rate,
            echo: vec![[0.0; 2]; 96_000],
            ..Default::default()
        }
    }

    pub fn process(&mut self, mode: usize, p: &[f32; 8], l: &mut [f32], r: &mut [f32]) {
        match mode % MODES {
            0 => self.matrix(p, l, r),
            1 => self.dispersion(p, l, r),
            2 => self.shifter(p, l, r),
            3 => self.amplifier(p, l, r),
            4 => self.booster(p, l, r),
            5 => self.slew(p, l, r),
            6 => self.crossover(p, l, r),
            7 => self.echo(p, l, r),
            _ => self.multiband(p, l, r),
        }
    }

    fn matrix(&mut self, p: &[f32; 8], l: &mut [f32], r: &mut [f32]) {
        let (ll, lr, rl, rr) = (p[0], p[1] * 2.0 - 1.0, p[2] * 2.0 - 1.0, p[3]);
        let mix = p[4].clamp(0.0, 1.0);
        for (a, b) in l.iter_mut().zip(r.iter_mut()) {
            let (x, y) = (*a, *b);
            *a = x * (1.0 - mix) + (x * ll + y * rl) * mix;
            *b = y * (1.0 - mix) + (x * lr + y * rr) * mix;
        }
    }

    fn dispersion(&mut self, p: &[f32; 8], l: &mut [f32], r: &mut [f32]) {
        let amount = (p[0] * 31.0).round().clamp(0.0, 31.0) as usize;
        let freq = 20.0 * 1000.0f32.powf(p[1]);
        let reso = 0.2 + 9.8 * p[2];
        let feedback = p[3] * 0.95;
        let dc = p[4] > 0.5;
        let mix = p[5].clamp(0.0, 1.0);
        let w0 = std::f32::consts::TAU * freq / self.rate;
        let a0 = 1.0 + w0.sin() / (reso * 2.0);
        let a1 = (1.0 - (a0 - 1.0)) / a0;
        let a2 = -2.0 * w0.cos() / a0;
        let dc_coeff = 0.001 * (44100.0 / self.rate);
        for i in 0..l.len() {
            let mut s = [l[i] + self.feedback[0], r[i] + self.feedback[1]];
            for k in 0..amount * 2 {
                let ch = k % 2;
                let input = s[ch];
                let out = a1 * (input - self.ap_y1[k][ch])
                    + a2 * (self.ap_x0[k][ch] - self.ap_y0[k][ch])
                    + self.ap_x1[k][ch];
                self.ap_x1[k][ch] = self.ap_x0[k][ch];
                self.ap_x0[k][ch] = input;
                self.ap_y1[k][ch] = self.ap_y0[k][ch];
                self.ap_y0[k][ch] = out;
                s[ch] = out;
            }
            self.feedback[0] = s[0] * feedback;
            self.feedback[1] = s[1] * feedback;
            if dc {
                for ch in 0..2 {
                    self.integrator[ch] = self.integrator[ch] * (1.0 - dc_coeff) + s[ch] * dc_coeff;
                    s[ch] -= self.integrator[ch];
                }
            }
            l[i] = l[i] * (1.0 - mix) + s[0] * mix;
            r[i] = r[i] * (1.0 - mix) + s[1] * mix;
        }
    }

    fn shifter(&mut self, p: &[f32; 8], l: &mut [f32], r: &mut [f32]) {
        let freq = (p[0] * 2.0 - 1.0) * 1000.0;
        let mix = p[1].clamp(0.0, 1.0);
        let inc = std::f32::consts::TAU * freq / self.rate;
        for i in 0..l.len() {
            self.phase = (self.phase + inc) % std::f32::consts::TAU;
            let (sin, cos) = self.phase.sin_cos();
            for ch in 0..2 {
                self.hilbert[ch][self.hpos] = if ch == 0 { l[i] } else { r[i] };
                let mut h = 0.0;
                for k in 0..31 {
                    h += HILBERT[k] * self.hilbert[ch][(self.hpos + 31 - k) % 31];
                }
                let dry = if ch == 0 { l[i] } else { r[i] };
                let wet = dry * cos - h * sin;
                if ch == 0 {
                    l[i] = dry * (1.0 - mix) + wet * mix;
                } else {
                    r[i] = dry * (1.0 - mix) + wet * mix;
                }
            }
            self.hpos = (self.hpos + 1) % 31;
        }
    }

    fn amplifier(&mut self, p: &[f32; 8], l: &mut [f32], r: &mut [f32]) {
        let volume = p[0] * 2.0;
        let pan = p[1] * 2.0 - 1.0;
        let left = p[2] * 2.0;
        let right = p[3] * 2.0;
        let mix = p[4].clamp(0.0, 1.0);
        let (pl, pr) = ((1.0 - pan).min(1.0), (1.0 + pan).min(1.0));
        for (a, b) in l.iter_mut().zip(r.iter_mut()) {
            let (x, y) = (*a, *b);
            *a = x * (1.0 - mix) + x * left * pl * volume * mix;
            *b = y * (1.0 - mix) + y * right * pr * volume * mix;
        }
    }

    fn booster(&mut self, p: &[f32; 8], l: &mut [f32], r: &mut [f32]) {
        let boost = 10.0f32.powf(p[0] * 24.0 / 20.0);
        let freq = 20.0 * 1000.0f32.powf(p[1]);
        let mix = p[2].clamp(0.0, 1.0);
        let a = 1.0 - (-std::f32::consts::TAU * freq / self.rate).exp();
        for i in 0..l.len() {
            self.low[0] += a * (l[i] - self.low[0]);
            self.low[1] += a * (r[i] - self.low[1]);
            let (wl, wr) = (
                l[i] + (boost - 1.0) * self.low[0],
                r[i] + (boost - 1.0) * self.low[1],
            );
            l[i] = l[i] * (1.0 - mix) + wl.tanh() * mix;
            r[i] = r[i] * (1.0 - mix) + wr.tanh() * mix;
        }
    }

    fn slew(&mut self, p: &[f32; 8], l: &mut [f32], r: &mut [f32]) {
        let drive = 10.0f32.powf(p[0] * 30.0 / 20.0);
        let slew = (1.0 - p[1]).powi(3) * 0.45 + 0.005;
        let mix = p[2].clamp(0.0, 1.0);
        for i in 0..l.len() {
            let (tl, tr) = ((l[i] * drive).tanh(), (r[i] * drive).tanh());
            self.slew[0] += (tl - self.slew[0]) * slew;
            self.slew[1] += (tr - self.slew[1]) * slew;
            l[i] = l[i] * (1.0 - mix) + self.slew[0] * mix;
            r[i] = r[i] * (1.0 - mix) + self.slew[1] * mix;
        }
    }

    fn crossover(&mut self, p: &[f32; 8], l: &mut [f32], r: &mut [f32]) {
        let low_gain = p[0] * 2.0;
        let mid_gain = p[1] * 2.0;
        let high_gain = p[2] * 2.0;
        let low_hz = 40.0 * 1000.0f32.powf(p[3]);
        let high_hz = 200.0 * 1000.0f32.powf(p[4] * 0.7);
        let mix = p[5].clamp(0.0, 1.0);
        let a = 1.0 - (-std::f32::consts::TAU * low_hz / self.rate).exp();
        let b = 1.0 - (-std::f32::consts::TAU * high_hz / self.rate).exp();
        for i in 0..l.len() {
            self.low[0] += a * (l[i] - self.low[0]);
            self.low[1] += a * (r[i] - self.low[1]);
            self.low2[0] += b * (l[i] - self.low2[0]);
            self.low2[1] += b * (r[i] - self.low2[1]);
            let low = (self.low[0], self.low[1]);
            let mid = (self.low2[0] - self.low[0], self.low2[1] - self.low[1]);
            let high = (l[i] - self.low2[0], r[i] - self.low2[1]);
            let wl = low.0 * low_gain + mid.0 * mid_gain + high.0 * high_gain;
            let wr = low.1 * low_gain + mid.1 * mid_gain + high.1 * high_gain;
            l[i] = l[i] * (1.0 - mix) + wl * mix;
            r[i] = r[i] * (1.0 - mix) + wr * mix;
        }
    }

    fn multiband(&mut self, p: &[f32; 8], l: &mut [f32], r: &mut [f32]) {
        // LOMM-inspired: three bands with downward compression and a gentle upward stage.
        let threshold = -60.0 + p[0] * 60.0;
        let ratio = 1.0 + p[1] * 19.0;
        let upward = p[2].clamp(0.0, 1.0);
        let attack = (0.0001 + p[3] * 0.05).max(0.000_01);
        let release = (0.01 + p[4] * 1.0).max(0.001);
        let mix = p[5].clamp(0.0, 1.0);
        let split_lo = 100.0 + p[6] * 900.0;
        let split_hi = 1_000.0 + p[7] * 9_000.0;
        let a_low = 1.0 - (-std::f32::consts::TAU * split_lo / self.rate).exp();
        let a_mid = 1.0 - (-std::f32::consts::TAU * split_hi / self.rate).exp();
        let atk = 1.0 - (-1.0 / (attack * self.rate)).exp();
        let rel = 1.0 - (-1.0 / (release * self.rate)).exp();
        for i in 0..l.len().min(r.len()) {
            let x = [l[i], r[i]];
            for ch in 0..2 {
                self.low[ch] += a_low * (x[ch] - self.low[ch]);
                self.low2[ch] += a_mid * (x[ch] - self.low2[ch]);
            }
            let bands = [
                self.low,
                [self.low2[0] - self.low[0], self.low2[1] - self.low[1]],
                [x[0] - self.low2[0], x[1] - self.low2[1]],
            ];
            let mut out = [0.0f32; 2];
            for (b, band) in bands.iter().enumerate() {
                let level = band[0].abs().max(band[1].abs());
                let db = if level > 1e-6 {
                    20.0 * level.log10()
                } else {
                    -120.0
                };
                let coeff = if db > self.env[b] { atk } else { rel };
                self.env[b] += coeff * (db - self.env[b]);
                let mut db_gain = 0.0;
                if self.env[b] > threshold {
                    let over = self.env[b] - threshold;
                    db_gain -= over * (1.0 - 1.0 / ratio);
                } else if upward > 0.0 {
                    // Lift quiet material toward the threshold; capped at +18 dB.
                    db_gain += ((threshold - self.env[b]) * upward * 0.75).min(18.0);
                }
                let target = 10f32.powf(db_gain / 20.0);
                self.gain[b] +=
                    if target < self.gain[b] { atk } else { rel } * (target - self.gain[b]);
                out[0] += band[0] * self.gain[b];
                out[1] += band[1] * self.gain[b];
            }
            l[i] = x[0] * (1.0 - mix) + out[0] * mix;
            r[i] = x[1] * (1.0 - mix) + out[1] * mix;
        }
    }

    fn echo(&mut self, p: &[f32; 8], l: &mut [f32], r: &mut [f32]) {
        if self.echo.is_empty() {
            return;
        }
        let time = (0.02 + p[0] * 0.8) * self.rate;
        let feedback = p[1] * 0.9;
        let mix = p[2].clamp(0.0, 1.0);
        let spacing = 1.0 + p[3] * 3.0;
        let tone = p[4];
        for i in 0..l.len() {
            let tap = |k: f32| {
                let d = ((time * k).round() as usize).min(self.echo.len() - 1);
                let pos = (self.echo_pos + self.echo.len() - d) % self.echo.len();
                (self.echo[pos][0], self.echo[pos][1])
            };
            let (a, b) = tap(1.0);
            let (c, d) = tap(spacing);
            let (e, f) = tap(1.0 + spacing * 2.0);
            self.low[0] += tone * (a - self.low[0]);
            self.low[1] += tone * (b - self.low[1]);
            let wl = self.low[0] * 0.5 + c * 0.3 + e * 0.2;
            let wr = self.low[1] * 0.5 + d * 0.3 + f * 0.2;
            let inl = l[i] + wl * feedback;
            let inr = r[i] + wr * feedback;
            self.echo[self.echo_pos] = [inl, inr];
            self.echo_pos = (self.echo_pos + 1) % self.echo.len();
            l[i] = l[i] * (1.0 - mix) + wl * mix;
            r[i] = r[i] * (1.0 - mix) + wr * mix;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_mode_processes_finite_audio() {
        for mode in 0..MODES {
            let mut dsp = Dsp::new(48_000.0);
            let mut l = vec![0.1f32; 256];
            let mut r = vec![-0.1f32; 256];
            let p = [0.5f32; 8];
            dsp.process(mode, &p, &mut l, &mut r);
            assert!(l.iter().chain(&r).all(|v| v.is_finite()), "mode {mode}");
        }
    }

    #[test]
    fn the_stereo_matrix_can_swap_channels() {
        let mut dsp = Dsp::new(48_000.0);
        let mut l = vec![0.25f32; 64];
        let mut r = vec![-0.5f32; 64];
        // ll=0, lr=1, rl=1, rr=0, mix=1
        dsp.process(0, &[0.0, 1.0, 1.0, 0.0, 1.0, 0.0, 0.0, 0.0], &mut l, &mut r);
        assert!((l[0] + 0.5).abs() < 1e-6 && (r[0] - 0.25).abs() < 1e-6);
    }
}
