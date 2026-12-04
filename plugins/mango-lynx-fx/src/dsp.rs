// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Original Rust DSP for Mango LYNX FX. The four modes are native engines inspired by LYNX SHARE's
//! Distructor, EchoSuite, DynamicsSuite and reverb families. No LYNX code or presets are copied.

pub const MODES: usize = 4;
pub const MODE_NAMES: [&str; MODES] = ["Distructor", "Echo Suite", "Dynamics Suite", "Reverb"];

const MAX_DELAY: usize = 192_000;
const COMB_LEN: [usize; 4] = [1_557, 1_617, 1_491, 1_422];
const ALLPASS_LEN: [usize; 2] = [225, 341];

pub struct Dsp {
    rate: f32,
    // Distructor
    low: [f32; 2],
    mid: [f32; 2],
    // Echo
    echo: Vec<[f32; 2]>,
    echo_pos: usize,
    mod_phase: f32,
    tone_lp: [f32; 2],
    // Dynamics
    env: [f32; 3],
    gain: [f32; 3],
    band_low: [f32; 2],
    band_mid: [f32; 2],
    // Reverb
    comb: Vec<Vec<[f32; 2]>>,
    comb_pos: [usize; 4],
    comb_lp: [[f32; 2]; 4],
    ap: Vec<Vec<[f32; 2]>>,
    ap_pos: [usize; 2],
    pre: Vec<[f32; 2]>,
    pre_pos: usize,
}

impl Dsp {
    pub fn new(rate: f32) -> Self {
        Self {
            rate: rate.max(8_000.0),
            low: [0.0; 2],
            mid: [0.0; 2],
            echo: vec![[0.0; 2]; MAX_DELAY],
            echo_pos: 0,
            mod_phase: 0.0,
            tone_lp: [0.0; 2],
            env: [0.0; 3],
            gain: [1.0; 3],
            band_low: [0.0; 2],
            band_mid: [0.0; 2],
            comb: (0..4).map(|i| vec![[0.0; 2]; COMB_LEN[i] * 3]).collect(),
            comb_pos: [0; 4],
            comb_lp: [[0.0; 2]; 4],
            ap: ALLPASS_LEN.iter().map(|n| vec![[0.0; 2]; n * 3]).collect(),
            ap_pos: [0; 2],
            pre: vec![[0.0; 2]; 8_192],
            pre_pos: 0,
        }
    }

    pub fn reset(&mut self) {
        self.low = [0.0; 2];
        self.mid = [0.0; 2];
        self.echo.fill([0.0; 2]);
        self.echo_pos = 0;
        self.tone_lp = [0.0; 2];
        self.env = [0.0; 3];
        self.gain = [1.0; 3];
        self.band_low = [0.0; 2];
        self.band_mid = [0.0; 2];
        for c in &mut self.comb {
            c.fill([0.0; 2]);
        }
        self.comb_pos = [0; 4];
        self.comb_lp = [[0.0; 2]; 4];
        for a in &mut self.ap {
            a.fill([0.0; 2]);
        }
        self.ap_pos = [0; 2];
        self.pre.fill([0.0; 2]);
        self.pre_pos = 0;
    }

    pub fn process(&mut self, mode: usize, p: &[f32; 8], l: &mut [f32], r: &mut [f32]) {
        match mode % MODES {
            0 => self.distructor(p, l, r),
            1 => self.echoes(p, l, r),
            2 => self.dynamics(p, l, r),
            _ => self.reverb(p, l, r),
        }
    }

    fn distructor(&mut self, p: &[f32; 8], l: &mut [f32], r: &mut [f32]) {
        let drive = 1.0 + p[0] * 31.0;
        let tone = 0.02 + p[1] * 0.9;
        let bias = (p[2] * 2.0 - 1.0) * 0.4;
        let mix = p[3].clamp(0.0, 1.0);
        let gains = [0.25 + p[4] * 1.75, 0.25 + p[5] * 1.75, 0.25 + p[6] * 1.75];
        let character = p[7];
        let a_low = 1.0 - (-std::f32::consts::TAU * 220.0 / self.rate).exp();
        let a_mid = 1.0 - (-std::f32::consts::TAU * 2_400.0 / self.rate).exp();
        let shape = |x: f32| -> f32 {
            if character < 0.34 {
                x.tanh()
            } else if character < 0.67 {
                (x * 1.4).clamp(-1.0, 1.0)
            } else {
                (x * 1.7).sin().clamp(-1.0, 1.0)
            }
        };
        for i in 0..l.len().min(r.len()) {
            let x = [l[i], r[i]];
            for ch in 0..2 {
                self.low[ch] += a_low * (x[ch] - self.low[ch]);
                self.mid[ch] += a_mid * (x[ch] - self.mid[ch]);
            }
            let low = self.low;
            let mid = [self.mid[0] - self.low[0], self.mid[1] - self.low[1]];
            let high = [x[0] - self.mid[0], x[1] - self.mid[1]];
            let mut out = [0.0f32; 2];
            for ch in 0..2 {
                let bands = [low[ch], mid[ch], high[ch]];
                for (b, band) in bands.iter().enumerate() {
                    out[ch] += shape(*band * drive + bias) * gains[b] * 0.5;
                }
                out[ch] = out[ch] * (1.0 - tone) + self.tone_lp[ch] * tone;
                self.tone_lp[ch] = out[ch];
                out[ch] /= (1.0 + p[0] * 3.0).sqrt();
            }
            l[i] = x[0] * (1.0 - mix) + out[0] * mix;
            r[i] = x[1] * (1.0 - mix) + out[1] * mix;
        }
    }

    fn echoes(&mut self, p: &[f32; 8], l: &mut [f32], r: &mut [f32]) {
        let time = (0.03 + p[0] * 0.9) * self.rate;
        let feedback = p[1].clamp(0.0, 0.95);
        let tone = 0.02 + p[2] * 0.9;
        let spread = p[3].clamp(0.0, 1.0);
        let depth = p[4] * 0.004 * self.rate;
        let rate = 0.05 + p[5] * 2.5;
        let mix = p[6].clamp(0.0, 1.0);
        let taps = (0.9 + p[7] * 3.0).round().clamp(1.0, 4.0) as usize;
        let inc = std::f32::consts::TAU * rate / self.rate;
        let tap_gain = [0.85f32, 0.6, 0.45, 0.3];
        for i in 0..l.len().min(r.len()) {
            self.mod_phase = (self.mod_phase + inc) % std::f32::consts::TAU;
            let modulation = self.mod_phase.sin() * depth;
            let mut wet = [0.0f32; 2];
            for t in 0..taps {
                let d = (time * (1.0 + t as f32 * 0.5) + modulation * (t as f32 + 1.0)).max(1.0)
                    as usize;
                let extra = if t == 0 {
                    0
                } else {
                    (spread * self.rate * 0.013 * t as f32) as usize
                };
                let pos = (self.echo_pos + MAX_DELAY - d.min(MAX_DELAY - 1)) % MAX_DELAY;
                let pos2 = (pos + MAX_DELAY - extra.min(MAX_DELAY - 1)) % MAX_DELAY;
                wet[0] += self.echo[pos][0] * tap_gain[t];
                wet[1] += self.echo[pos2][1] * tap_gain[t];
            }
            for ch in 0..2 {
                self.tone_lp[ch] += tone * (wet[ch] - self.tone_lp[ch]);
                wet[ch] = self.tone_lp[ch];
            }
            self.echo[self.echo_pos] = [l[i] + wet[1] * feedback, r[i] + wet[0] * feedback];
            self.echo_pos = (self.echo_pos + 1) % MAX_DELAY;
            l[i] = l[i] * (1.0 - mix) + wet[0] * mix;
            r[i] = r[i] * (1.0 - mix) + wet[1] * mix;
        }
    }

    fn dynamics(&mut self, p: &[f32; 8], l: &mut [f32], r: &mut [f32]) {
        let threshold = -60.0 + p[0] * 60.0;
        let ratio = 1.0 + p[1] * 19.0;
        let attack = (0.0001 + p[2] * 0.05).max(0.000_01);
        let release = (0.01 + p[3] * 1.0).max(0.001);
        let makeup = 10f32.powf((p[4] * 24.0) / 20.0);
        let mix = p[5].clamp(0.0, 1.0);
        let a_low = 1.0 - (-std::f32::consts::TAU * 220.0 / self.rate).exp();
        let a_mid = 1.0 - (-std::f32::consts::TAU * 2_400.0 / self.rate).exp();
        let atk = 1.0 - (-1.0 / (attack * self.rate)).exp();
        let rel = 1.0 - (-1.0 / (release * self.rate)).exp();
        for i in 0..l.len().min(r.len()) {
            let x = [l[i], r[i]];
            for ch in 0..2 {
                self.band_low[ch] += a_low * (x[ch] - self.band_low[ch]);
                self.band_mid[ch] += a_mid * (x[ch] - self.band_mid[ch]);
            }
            let bands = [
                [(self.band_low[0]), (self.band_low[1])],
                [
                    self.band_mid[0] - self.band_low[0],
                    self.band_mid[1] - self.band_low[1],
                ],
                [x[0] - self.band_mid[0], x[1] - self.band_mid[1]],
            ];
            let mut out = [0.0f32; 2];
            for (b, band) in bands.iter().enumerate() {
                let level = band[0].abs().max(band[1].abs());
                let target = if level > 1e-6 {
                    20.0 * level.log10()
                } else {
                    -120.0
                };
                let coeff = if target > self.env[b] { atk } else { rel };
                self.env[b] += coeff * (target - self.env[b]);
                let over = (self.env[b] - threshold).max(0.0);
                let reduction = over * (1.0 - 1.0 / ratio);
                let g = 10f32.powf(-reduction / 20.0);
                self.gain[b] += if g < self.gain[b] { atk } else { rel } * (g - self.gain[b]);
                out[0] += band[0] * self.gain[b];
                out[1] += band[1] * self.gain[b];
            }
            l[i] = x[0] * (1.0 - mix) + out[0] * makeup * mix;
            r[i] = x[1] * (1.0 - mix) + out[1] * makeup * mix;
        }
    }

    fn reverb(&mut self, p: &[f32; 8], l: &mut [f32], r: &mut [f32]) {
        let size = 0.35 + p[0] * 1.65;
        let decay = 0.55 + p[1] * 0.43;
        let damping = 0.05 + p[2] * 0.9;
        let width = p[3].clamp(0.0, 1.0);
        let predelay = (p[4] * 0.09 * self.rate) as usize;
        let mix = p[5].clamp(0.0, 1.0);
        let mod_depth = p[6] * 0.0015;
        let mod_rate = 0.05 + p[7] * 1.5;
        let inc = std::f32::consts::TAU * mod_rate / self.rate;
        for i in 0..l.len().min(r.len()) {
            self.mod_phase = (self.mod_phase + inc) % std::f32::consts::TAU;
            let dry = [l[i], r[i]];
            self.pre[self.pre_pos] = dry;
            let pre_pos = (self.pre_pos + 8_192 - predelay.min(8_191)) % 8_192;
            let input = self.pre[pre_pos];
            self.pre_pos = (self.pre_pos + 1) % 8_192;
            let mono = (input[0] + input[1]) * 0.5;
            let mut wet = [0.0f32; 2];
            for c in 0..4 {
                let n = self.comb[c].len();
                let delay =
                    ((COMB_LEN[c] as f32 * size * self.rate / 44_100.0) as usize).clamp(64, n - 2);
                let mod_off = (self.mod_phase.sin() * mod_depth * self.rate) as isize;
                let read = ((self.comb_pos[c] as isize + n as isize - delay as isize + mod_off)
                    as usize)
                    % n;
                let tap = self.comb[c][read];
                self.comb_lp[c][0] += (tap[0] - self.comb_lp[c][0]) * (1.0 - damping);
                self.comb_lp[c][1] += (tap[1] - self.comb_lp[c][1]) * (1.0 - damping);
                self.comb[c][self.comb_pos[c]] = [
                    mono + self.comb_lp[c][0] * decay,
                    mono + self.comb_lp[c][1] * decay,
                ];
                self.comb_pos[c] = (self.comb_pos[c] + 1) % n;
                wet[0] += tap[0];
                wet[1] += tap[1];
            }
            for a in 0..2 {
                let n = self.ap[a].len();
                let delay =
                    ((ALLPASS_LEN[a] as f32 * self.rate / 44_100.0) as usize).clamp(16, n - 2);
                let read = (self.ap_pos[a] + n - delay) % n;
                let buf = self.ap[a][read];
                let input = wet;
                self.ap[a][self.ap_pos[a]] = [input[0] + buf[0] * 0.5, input[1] + buf[1] * 0.5];
                wet[0] = buf[0] - input[0] * 0.5;
                wet[1] = buf[1] - input[1] * 0.5;
                self.ap_pos[a] = (self.ap_pos[a] + 1) % n;
            }
            let mid = (wet[0] + wet[1]) * 0.5;
            wet[0] = mid + (wet[0] - mid) * width;
            wet[1] = mid + (wet[1] - mid) * width;
            l[i] = dry[0] * (1.0 - mix) + wet[0] * 0.22 * mix;
            r[i] = dry[1] * (1.0 - mix) + wet[1] * 0.22 * mix;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_mode_is_finite() {
        for mode in 0..MODES {
            let mut d = Dsp::new(48_000.0);
            let mut l = vec![0.2f32; 512];
            let mut r = vec![-0.15f32; 512];
            d.process(mode, &[0.5; 8], &mut l, &mut r);
            assert!(l.iter().chain(&r).all(|v| v.is_finite()), "mode {mode}");
        }
    }

    #[test]
    fn echo_repeats_an_impulse() {
        let mut d = Dsp::new(48_000.0);
        let mut l = vec![0.0f32; 48_000];
        let mut r = vec![0.0f32; 48_000];
        l[0] = 0.8;
        r[0] = 0.8;
        d.process(
            1,
            &[0.05, 0.8, 0.5, 0.5, 0.0, 0.5, 1.0, 0.0],
            &mut l,
            &mut r,
        );
        assert!(l[1..].iter().any(|v| v.abs() > 0.01));
    }
}
