// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Full-range upwards/downwards multiband dynamics inspired by LMMS LOMM. Original Rust DSP; no LMMS
//! code or presets are copied. The topology is three stereo bands split by Linkwitz-Riley filters,
//! with independent above/below threshold, ratio, attack and release per band, optional lookahead,
//! feedback, mid/side operation, stereo linking, auto timing and crest-aware release.

const MIN_FLOOR: f32 = 0.000_125_89; // -72 dBFS
const MAX_LOOKAHEAD_MS: f32 = 20.0;
const AUTO_TIME_ADJUST: f32 = 5.0;

#[derive(Clone, Copy, Debug)]
pub struct Settings {
    pub depth: f32,
    pub time: f32,
    pub in_vol: f32,
    pub out_vol: f32,
    pub upward: f32,
    pub downward: f32,
    pub split1: f32,
    pub split2: f32,
    pub split1_on: bool,
    pub split2_on: bool,
    pub band_on: [bool; 3],
    pub in_band: [f32; 3],
    pub out_band: [f32; 3],
    pub a_thresh: [f32; 3],
    pub a_ratio: [f32; 3],
    pub b_thresh: [f32; 3],
    pub b_ratio: [f32; 3],
    pub attack: [f32; 3],
    pub release: [f32; 3],
    pub rms_time: f32,
    pub knee: f32,
    pub range: f32,
    pub balance: f32,
    pub depth_scaling: bool,
    pub stereo_link: bool,
    pub auto_time: f32,
    pub mix: f32,
    pub feedback: bool,
    pub midside: bool,
    pub lookahead: bool,
    pub lookahead_ms: f32,
    pub low_side_upward_suppress: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            depth: 0.4,
            time: 1.0,
            in_vol: 0.0,
            out_vol: 8.0,
            upward: 1.0,
            downward: 1.0,
            split1: 2500.0,
            split2: 88.3,
            split1_on: true,
            split2_on: true,
            band_on: [true; 3],
            in_band: [0.0; 3],
            out_band: [4.6, 0.0, 4.6],
            a_thresh: [-30.3, -25.0, -28.6],
            a_ratio: [99.99, 66.7, 66.7],
            b_thresh: [-35.6, -36.6, -35.6],
            b_ratio: [4.17; 3],
            attack: [13.5, 22.4, 47.8],
            release: [132.0, 282.0, 282.0],
            rms_time: 10.0,
            knee: 6.0,
            range: 36.0,
            balance: 0.0,
            depth_scaling: true,
            stereo_link: false,
            auto_time: 0.0,
            mix: 1.0,
            feedback: false,
            midside: false,
            lookahead: false,
            lookahead_ms: 0.0,
            low_side_upward_suppress: false,
        }
    }
}

#[derive(Clone, Copy, Default)]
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
    fn process(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.z1;
        self.z1 = self.b1 * x - self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        y
    }

    fn set_lowpass(&mut self, rate: f32, freq: f32, q: f32) {
        let w = std::f32::consts::TAU * freq.clamp(10.0, rate * 0.49) / rate;
        let (sin, cos) = w.sin_cos();
        let alpha = sin / (2.0 * q);
        let a0 = 1.0 + alpha;
        self.b0 = (1.0 - cos) * 0.5 / a0;
        self.b1 = (1.0 - cos) / a0;
        self.b2 = self.b0;
        self.a1 = -2.0 * cos / a0;
        self.a2 = (1.0 - alpha) / a0;
    }

    fn set_highpass(&mut self, rate: f32, freq: f32, q: f32) {
        let w = std::f32::consts::TAU * freq.clamp(10.0, rate * 0.49) / rate;
        let (sin, cos) = w.sin_cos();
        let alpha = sin / (2.0 * q);
        let a0 = 1.0 + alpha;
        self.b0 = (1.0 + cos) * 0.5 / a0;
        self.b1 = -(1.0 + cos) / a0;
        self.b2 = self.b0;
        self.a1 = -2.0 * cos / a0;
        self.a2 = (1.0 - alpha) / a0;
    }

    fn set_allpass(&mut self, rate: f32, freq: f32, q: f32) {
        let w = std::f32::consts::TAU * freq.clamp(10.0, rate * 0.49) / rate;
        let (sin, cos) = w.sin_cos();
        let alpha = sin / (2.0 * q);
        let a0 = 1.0 + alpha;
        self.b0 = (1.0 - alpha) / a0;
        self.b1 = -2.0 * cos / a0;
        self.b2 = 1.0;
        self.a1 = -2.0 * cos / a0;
        self.a2 = (1.0 - alpha) / a0;
    }
}

#[derive(Clone, Copy, Default)]
struct Lr4 {
    stage: [Biquad; 2],
}

impl Lr4 {
    fn set(&mut self, rate: f32, freq: f32, highpass: bool) {
        // Two cascaded Butterworth sections make a fourth-order Linkwitz-Riley split.
        let q = std::f32::consts::FRAC_1_SQRT_2;
        for s in &mut self.stage {
            if highpass {
                s.set_highpass(rate, freq, q);
            } else {
                s.set_lowpass(rate, freq, q);
            }
        }
    }

    fn process(&mut self, x: f32) -> f32 {
        let x = self.stage[0].process(x);
        self.stage[1].process(x)
    }

    fn reset(&mut self) {
        for s in &mut self.stage {
            s.z1 = 0.0;
            s.z2 = 0.0;
        }
    }
}

pub struct Dsp {
    rate: f32,
    split1: f32,
    split2: f32,
    lp1: [Lr4; 2],
    hp1: [Lr4; 2],
    lp2: [Lr4; 2],
    hp2: [Lr4; 2],
    ap: [Biquad; 2],
    y: [[f32; 2]; 3],
    rms: [[f32; 2]; 3],
    gain: [[f32; 2]; 3],
    prev_out: [[f32; 2]; 3],
    crest_peak: [f32; 2],
    crest_rms: [f32; 2],
    crest_decay: f32,
    look_buf: Vec<[[f32; 2]; 3]>,
    sc_buf: Vec<[[f32; 2]; 3]>,
    look_write: usize,
    look_len: usize,
}

impl Dsp {
    pub fn new(rate: f32) -> Self {
        let mut dsp = Self {
            rate: rate.max(1.0),
            split1: 0.0,
            split2: 0.0,
            lp1: [Lr4::default(); 2],
            hp1: [Lr4::default(); 2],
            lp2: [Lr4::default(); 2],
            hp2: [Lr4::default(); 2],
            ap: [Biquad::default(); 2],
            y: [[MIN_FLOOR; 2]; 3],
            rms: [[MIN_FLOOR; 2]; 3],
            gain: [[1.0; 2]; 3],
            prev_out: [[0.0; 2]; 3],
            crest_peak: [MIN_FLOOR; 2],
            crest_rms: [MIN_FLOOR; 2],
            crest_decay: 0.0,
            look_buf: Vec::new(),
            sc_buf: Vec::new(),
            look_write: 0,
            look_len: 1,
        };
        dsp.set_rate(rate);
        dsp
    }

    pub fn set_rate(&mut self, rate: f32) {
        self.rate = rate.max(1.0);
        let max = (MAX_LOOKAHEAD_MS / 1000.0 * self.rate).ceil() as usize + 2;
        self.look_buf = vec![[[0.0; 2]; 3]; max];
        self.sc_buf = vec![[[MIN_FLOOR; 2]; 3]; max];
        self.look_len = max;
        self.look_write = 0;
        self.crest_decay = (-1.0 / (0.2 * self.rate)).exp();
        self.split1 = 0.0;
        self.split2 = 0.0;
        for ch in 0..2 {
            for b in 0..3 {
                self.y[b][ch] = MIN_FLOOR;
                self.rms[b][ch] = MIN_FLOOR;
                self.gain[b][ch] = 1.0;
            }
            self.crest_peak[ch] = MIN_FLOOR;
            self.crest_rms[ch] = MIN_FLOOR;
        }
    }

    pub fn reset(&mut self) {
        for ch in 0..2 {
            for f in [&mut self.lp1, &mut self.hp1, &mut self.lp2, &mut self.hp2] {
                f[ch].reset();
            }
            self.ap[ch] = Biquad::default();
        }
        self.prev_out = [[0.0; 2]; 3];
        self.gain = [[1.0; 2]; 3];
        self.y = [[MIN_FLOOR; 2]; 3];
        self.rms = [[MIN_FLOOR; 2]; 3];
        self.look_buf.fill([[0.0; 2]; 3]);
        self.sc_buf.fill([[MIN_FLOOR; 2]; 3]);
    }

    fn update_splits(&mut self, s: &Settings) {
        if (s.split1 - self.split1).abs() > 0.01 {
            self.split1 = s.split1;
            for ch in 0..2 {
                self.lp1[ch].set(self.rate, s.split1, false);
                self.hp1[ch].set(self.rate, s.split1, true);
                self.ap[ch].set_allpass(self.rate, s.split1, std::f32::consts::FRAC_1_SQRT_2);
            }
        }
        if (s.split2 - self.split2).abs() > 0.01 {
            self.split2 = s.split2;
            for ch in 0..2 {
                self.lp2[ch].set(self.rate, s.split2, false);
                self.hp2[ch].set(self.rate, s.split2, true);
            }
        }
    }

    pub fn process(&mut self, s: &Settings, l: &mut [f32], r: &mut [f32]) {
        self.update_splits(s);
        let n = l.len().min(r.len());
        if n == 0 {
            return;
        }
        let depth = s.depth.clamp(0.0, 1.0);
        let time = s.time.max(0.0);
        let in_vol = db_to_amp(s.in_vol);
        let out_vol = db_to_amp(s.out_vol);
        let range_amp = db_to_amp(s.range);
        let balance_amp = db_to_amp(s.balance);
        let balance = [1.0 / balance_amp.max(1e-6), balance_amp];
        let knee = s.knee.clamp(0.0, 36.0) * 0.5;
        let rms_const = if s.rms_time > 0.0 {
            (-1.0 / (s.rms_time * 0.001 * self.rate)).exp()
        } else {
            0.0
        };
        let auto_time = s.auto_time.clamp(0.0, 1.0).powi(2);
        let mix = s.mix.clamp(0.0, 1.0);
        let lookahead_on = s.lookahead;
        let feedback = s.feedback && !lookahead_on;
        let lookahead =
            ((s.lookahead_ms.clamp(0.0, MAX_LOOKAHEAD_MS) / 1000.0) * self.rate).ceil() as usize;
        let lookahead = lookahead.min(self.look_len.saturating_sub(2));
        let low_side_suppress = s.low_side_upward_suppress && s.midside;

        let atk = s
            .attack
            .map(|ms| attack_coeff((ms * time).max(0.0), self.rate));
        let rel = s
            .release
            .map(|ms| attack_coeff((ms * time).max(0.0), self.rate));
        let a_ratio = s.a_ratio.map(|v| 1.0 / v.max(1.0));
        let b_ratio = s.b_ratio.map(|v| 1.0 / v.max(1.0));

        for i in 0..n {
            let mut x = [l[i], r[i]];
            if s.midside {
                let m = (x[0] + x[1]) * 0.5;
                let side = x[0] - x[1];
                x = [m, side];
            }

            let mut bands = [[0.0f32; 2]; 3];
            let mut dry = [[0.0f32; 2]; 3];
            let mut crest_factor = [1.0f32; 2];

            for ch in 0..2 {
                let v = x[ch];
                let sq = v * v;
                self.crest_peak[ch] = (sq.max(MIN_FLOOR))
                    .max(self.crest_decay * self.crest_peak[ch] + (1.0 - self.crest_decay) * sq);
                self.crest_rms[ch] = (self.crest_decay * self.crest_rms[ch]
                    + (1.0 - self.crest_decay) * sq)
                    .max(MIN_FLOOR);
                crest_factor[ch] = self.crest_peak[ch] / self.crest_rms[ch];

                let low = self.lp2[ch].process(v);
                let mid_high = self.hp2[ch].process(v);
                let mut high = self.hp1[ch].process(mid_high);
                let mut mid = self.lp1[ch].process(mid_high);
                let mut low = self.ap[ch].process(low);
                let mut bands_ch = [high, mid, low];
                if !s.split1_on {
                    bands_ch[1] += bands_ch[0];
                    bands_ch[0] = 0.0;
                }
                if !s.split2_on {
                    bands_ch[1] += bands_ch[2];
                    bands_ch[2] = 0.0;
                }
                for b in 0..3 {
                    bands_ch[b] *= if s.band_on[b] { 1.0 } else { 0.0 };
                    dry[b][ch] = bands_ch[b];
                }
                high = bands_ch[0];
                mid = bands_ch[1];
                low = bands_ch[2];
                bands[0][ch] = high;
                bands[1][ch] = mid;
                bands[2][ch] = low;
            }

            // Sidechain detection, gain computation and stereo link.
            let mut gain = [[1.0f32; 2]; 3];
            for b in 0..3 {
                for ch in 0..2 {
                    let mut band = bands[b][ch];
                    if feedback {
                        band = self.prev_out[b][ch];
                    }
                    band *= db_to_amp(s.in_band[b]) * in_vol * balance[ch];
                    let detect = if s.rms_time > 0.0 {
                        self.rms[b][ch] =
                            rms_const * self.rms[b][ch] + (1.0 - rms_const) * band * band;
                        self.rms[b][ch].max(0.0).sqrt().max(MIN_FLOOR)
                    } else {
                        band.abs().max(MIN_FLOOR)
                    };
                    let coeff_up = atk[b];
                    let coeff_down = rel[b];
                    let auto =
                        ((crest_factor[ch] - AUTO_TIME_ADJUST) * auto_time) + AUTO_TIME_ADJUST;
                    if detect > self.y[b][ch] {
                        let c = if auto_time > 0.0 {
                            attack_coeff_by_ms(
                                AUTO_TIME_ADJUST * s.attack[b] * time / auto.max(0.1),
                                self.rate,
                            )
                        } else {
                            coeff_up
                        };
                        self.y[b][ch] = self.y[b][ch] * c + (1.0 - c) * detect;
                    } else {
                        let c = if auto_time > 0.0 {
                            attack_coeff_by_ms(
                                AUTO_TIME_ADJUST * s.release[b] * time / auto.max(0.1),
                                self.rate,
                            )
                        } else {
                            coeff_down
                        };
                        self.y[b][ch] = self.y[b][ch] * c + (1.0 - c) * detect;
                    }
                    self.y[b][ch] = self.y[b][ch].max(MIN_FLOOR);

                    let mut level = self.y[b][ch];
                    if lookahead_on {
                        let delayed = self.sc_buf
                            [(self.look_write + self.look_len - lookahead) % self.look_len][b][ch];
                        level = level.max(delayed);
                    }
                    let db = amp_to_db(level);
                    let mut above;
                    if db - s.a_thresh[b] < -knee {
                        above = db;
                    } else if db - s.a_thresh[b] < knee && knee > 0.0 {
                        let t = db - s.a_thresh[b] + knee;
                        above = db + (a_ratio[b] - 1.0) * t * t / (4.0 * knee);
                    } else {
                        above = s.a_thresh[b] + (db - s.a_thresh[b]) * a_ratio[b];
                    }
                    if above < db {
                        if s.downward * depth <= 1.0 {
                            above = lerp(db, above, s.downward * depth);
                        } else {
                            above = lerp(above, s.a_thresh[b], s.downward * depth - 1.0);
                        }
                    }

                    let mut below;
                    if db - s.b_thresh[b] > knee {
                        below = db;
                    } else if s.b_thresh[b] - db < knee && knee > 0.0 {
                        let t = s.b_thresh[b] - db + knee;
                        below = db + (1.0 - b_ratio[b]) * t * t / (4.0 * knee);
                    } else {
                        below = s.b_thresh[b] + (db - s.b_thresh[b]) * b_ratio[b];
                    }
                    if below > db {
                        if s.upward * depth <= 1.0 {
                            below = lerp(db, below, s.upward * depth);
                        } else {
                            below = lerp(below, s.b_thresh[b], s.upward * depth - 1.0);
                        }
                    }
                    let mut g = (db_to_amp(above) / level) * (db_to_amp(below) / level);
                    if low_side_suppress && g > 1.0 && b == 2 && ch == 1 {
                        g = 1.0;
                    }
                    gain[b][ch] = g.min(range_amp);
                }
                if s.stereo_link {
                    if gain[b][1] < gain[b][0] {
                        gain[b][0] = gain[b][1];
                    } else {
                        gain[b][1] = gain[b][0];
                    }
                }
            }

            // Delay the audio path for lookahead (and the sidechain values used above).
            for ch in 0..2 {
                for b in 0..3 {
                    if lookahead_on {
                        let q = self.look_buf[self.look_write][b][ch];
                        self.look_buf[self.look_write][b][ch] = bands[b][ch];
                        bands[b][ch] = q;
                        self.sc_buf[self.look_write][b][ch] = self.y[b][ch];
                    } else if feedback {
                        bands[b][ch] = dry[b][ch] * db_to_amp(s.in_band[b]) * in_vol * balance[ch];
                    }
                }
            }

            let mut out = [0.0f32; 2];
            for ch in 0..2 {
                for b in 0..3 {
                    bands[b][ch] *= gain[b][ch];
                    self.prev_out[b][ch] = bands[b][ch];
                    bands[b][ch] *= db_to_amp(s.out_band[b]);
                    bands[b][ch] = lerp(dry[b][ch], bands[b][ch], mix);
                }
                out[ch] = bands[0][ch] + bands[1][ch] + bands[2][ch];
                out[ch] *= lerp(
                    1.0,
                    out_vol,
                    mix * if s.depth_scaling { depth } else { 1.0 },
                );
            }

            if s.midside {
                let m = out[0];
                let side = out[1];
                out = [m + side * 0.5, m - side * 0.5];
            }

            l[i] = out[0];
            r[i] = out[1];

            self.look_write = (self.look_write + 1) % self.look_len;
        }
    }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn db_to_amp(db: f32) -> f32 {
    10f32.powf(db / 20.0)
}

fn amp_to_db(amp: f32) -> f32 {
    if amp <= 1e-12 {
        -240.0
    } else {
        20.0 * amp.log10()
    }
}

fn attack_coeff(ms: f32, rate: f32) -> f32 {
    if ms <= 0.0 {
        0.0
    } else {
        (-2.2 / (ms * 0.001 * rate)).exp()
    }
}

fn attack_coeff_by_ms(ms: f32, rate: f32) -> f32 {
    attack_coeff(ms, rate)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings() -> Settings {
        Settings {
            mix: 1.0,
            ..Settings::default()
        }
    }

    #[test]
    fn silence_stays_finite_and_quiet() {
        let mut dsp = Dsp::new(48_000.0);
        let mut l = vec![0.0; 4096];
        let mut r = vec![0.0; 4096];
        dsp.process(&settings(), &mut l, &mut r);
        assert!(l.iter().chain(&r).all(|v| v.is_finite()));
        assert!(l.iter().chain(&r).all(|v| v.abs() < 1e-3));
    }

    #[test]
    fn upward_compression_lifts_a_quiet_tone() {
        let mut s = settings();
        s.a_thresh = [0.0; 3];
        s.a_ratio = [1.0; 3];
        s.b_thresh = [-30.0; 3];
        s.b_ratio = [8.0; 3];
        s.upward = 1.0;
        s.downward = 0.0;
        s.in_band = [0.0; 3];
        s.out_band = [0.0; 3];
        s.out_vol = 0.0;
        s.rms_time = 0.0;
        s.knee = 0.0;
        s.depth = 1.0;
        s.depth_scaling = false;
        let mut dsp = Dsp::new(48_000.0);
        let mut l = vec![0.001f32; 4096];
        let mut r = vec![0.001f32; 4096];
        dsp.process(&s, &mut l, &mut r);
        let rms = (l[2048..].iter().map(|v| v * v).sum::<f32>() / 2048.0).sqrt();
        assert!(
            rms > 0.001 * 1.5,
            "upward gain should lift a quiet signal, rms {rms}"
        );
    }

    #[test]
    fn downward_compression_reduces_a_loud_tone() {
        let mut s = settings();
        s.a_thresh = [-40.0; 3];
        s.a_ratio = [10.0; 3];
        s.b_thresh = [-72.0; 3];
        s.b_ratio = [1.0; 3];
        s.upward = 0.0;
        s.downward = 1.0;
        s.out_band = [0.0; 3];
        s.out_vol = 0.0;
        s.knee = 0.0;
        s.depth = 1.0;
        s.depth_scaling = false;
        s.rms_time = 0.0;
        let mut dsp = Dsp::new(48_000.0);
        let mut l = vec![0.1f32; 8192];
        let mut r = vec![0.1f32; 8192];
        dsp.process(&s, &mut l, &mut r);
        let rms = (l[4096..].iter().map(|v| v * v).sum::<f32>() / 4096.0).sqrt();
        assert!(
            rms < 0.1 * 0.75,
            "downward gain should reduce a loud signal, rms {rms}"
        );
    }

    #[test]
    fn lookahead_delays_the_audio_path() {
        let mut s = settings();
        s.lookahead = true;
        s.lookahead_ms = 5.0;
        s.a_thresh = [0.0; 3];
        s.a_ratio = [1.0; 3];
        s.b_thresh = [-72.0; 3];
        s.b_ratio = [1.0; 3];
        s.upward = 0.0;
        s.downward = 0.0;
        s.in_band = [0.0; 3];
        s.out_band = [0.0; 3];
        s.out_vol = 0.0;
        s.mix = 1.0;
        s.depth_scaling = false;
        let mut dsp = Dsp::new(48_000.0);
        for _ in 0..4 {
            let mut l = vec![0.0f32; 64];
            let mut r = vec![0.0f32; 64];
            dsp.process(&s, &mut l, &mut r);
        }
        let mut l = vec![0.0f32; 512];
        let mut r = vec![0.0f32; 512];
        l[0] = 1.0;
        r[0] = 1.0;
        dsp.process(&s, &mut l, &mut r);
        let peak = l.iter().cloned().fold(0.0, f32::max);
        assert!(
            peak < 0.9,
            "the delayed impulse must not appear at t=0, peak {peak}"
        );
        let mut l = vec![0.0f32; 512];
        let mut r = vec![0.0f32; 512];
        dsp.process(&s, &mut l, &mut r);
        let peak = l.iter().cloned().fold(0.0, f32::max);
        assert!(
            peak > 0.01,
            "the delayed impulse should arrive later, peak {peak}"
        );
    }

    #[test]
    fn mid_side_mode_is_finite_and_recovers_stereo() {
        let mut s = settings();
        s.midside = true;
        s.split1 = 20_000.0;
        s.split2 = 20_000.0;
        s.a_thresh = [0.0; 3];
        s.a_ratio = [1.0; 3];
        s.b_thresh = [-72.0; 3];
        s.b_ratio = [1.0; 3];
        s.upward = 0.0;
        s.downward = 0.0;
        s.depth = 0.0;
        s.mix = 0.0;
        let mut dsp = Dsp::new(48_000.0);
        let mut l = vec![0.25f32; 16384];
        let mut r = vec![-0.125f32; 16384];
        dsp.process(&s, &mut l, &mut r);
        assert!(l.iter().chain(&r).all(|v| v.is_finite()));
        assert!((l[16000] - 0.25).abs() < 2e-3, "left {}", l[16000]);
        assert!((r[16000] + 0.125).abs() < 2e-3, "right {}", r[16000]);
    }

    #[test]
    fn feedback_path_stays_bounded() {
        let mut s = settings();
        s.feedback = true;
        s.a_thresh = [-12.0; 3];
        s.a_ratio = [20.0; 3];
        s.b_thresh = [-72.0; 3];
        s.b_ratio = [1.0; 3];
        s.upward = 0.0;
        s.downward = 1.0;
        s.knee = 0.0;
        s.depth = 1.0;
        s.out_band = [0.0; 3];
        s.out_vol = 8.0;
        let mut dsp = Dsp::new(48_000.0);
        let mut l = vec![0.6f32; 8192];
        let mut r = vec![-0.6f32; 8192];
        dsp.process(&s, &mut l, &mut r);
        assert!(l.iter().chain(&r).all(|v| v.is_finite() && v.abs() < 20.0));
    }
}
