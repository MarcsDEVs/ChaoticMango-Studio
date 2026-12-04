// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! A monophonic 303-style bass engine: one oscillator, slide/accent, and a three-pole ladder filter.
//! This is an independent implementation written from the behaviour documented in LMMS Lb302.

pub const WAVES: [&str; 5] = ["Saw", "Square", "Triangle", "Sine", "Noise"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wave {
    Saw,
    Square,
    Triangle,
    Sine,
    Noise,
}

impl Wave {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => Wave::Saw,
            1 => Wave::Square,
            2 => Wave::Triangle,
            3 => Wave::Sine,
            _ => Wave::Noise,
        }
    }
}

#[derive(Default)]
struct Noise {
    state: u32,
}

impl Noise {
    fn next(&mut self) -> f32 {
        self.state = self
            .state
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        (self.state >> 9) as f32 / 4_194_304.0 - 1.0
    }
}

pub struct Engine {
    rate: f32,
    phase: f32,
    inc: f32,
    target_inc: f32,
    slide: f32,
    pub slide_on: bool,
    accent: bool,
    velocity: f32,
    held: Vec<u8>,
    gate: bool,
    // VCA
    vca: f32,
    attack: bool,
    release_level: f32,
    // Filter
    ay: [f32; 3],
    last_in: f32,
    env: f32,
    // Parameters, 0..1
    pub cutoff: f32,
    pub resonance: f32,
    pub envmod: f32,
    pub decay: f32,
    pub distortion: f32,
    pub wave: i32,
    pub volume: f32,
    noise: Noise,
}

const ATTACK: f32 = 1.0 - 0.964_060_88;

impl Engine {
    pub fn new(rate: f32) -> Self {
        Self {
            rate,
            phase: 0.0,
            inc: 0.0,
            target_inc: 0.0,
            slide: 0.0,
            slide_on: false,
            accent: false,
            velocity: 1.0,
            held: Vec::with_capacity(8),
            gate: false,
            vca: 0.0,
            attack: false,
            release_level: 0.0,
            ay: [0.0; 3],
            last_in: 0.0,
            env: 0.0,
            cutoff: 0.75,
            resonance: 0.75,
            envmod: 0.1,
            decay: 0.1,
            distortion: 0.0,
            wave: 0,
            volume: 0.8,
            noise: Noise::default(),
        }
    }

    fn note_inc(note: u8) -> f32 {
        let hz = 440.0 * 2f32.powf((f32::from(note) - 69.0) / 12.0);
        hz
    }

    pub fn note_on(&mut self, note: u8, velocity: f32) {
        if self.held.contains(&note) {
            return;
        }
        let first = self.held.is_empty();
        self.held.push(note);
        self.velocity = velocity.clamp(0.0, 1.0);
        let inc = Self::note_inc(note) / self.rate;
        if first {
            self.phase = 0.0;
            if self.slide_on && self.inc > 0.0 {
                self.slide = self.inc - inc;
                self.target_inc = inc;
            } else {
                self.inc = inc;
                self.target_inc = inc;
                self.slide = 0.0;
            }
            self.env = 1.0;
            self.attack = true;
            self.vca = 0.0;
        } else {
            // Legato: retrigger the filter envelope, glide if slide is on.
            self.env = 1.0;
            if self.slide_on {
                self.slide = self.inc - inc;
                self.target_inc = inc;
            } else {
                self.inc = inc;
                self.target_inc = inc;
                self.slide = 0.0;
            }
            self.attack = true;
        }
        self.accent = velocity > 0.85;
        self.gate = true;
    }

    pub fn note_off(&mut self, note: u8) {
        self.held.retain(|n| *n != note);
        if self.held.is_empty() {
            self.gate = false;
            self.release_level = self.vca;
        } else {
            let inc = Self::note_inc(*self.held.last().unwrap()) / self.rate;
            if self.slide_on {
                self.slide = self.inc - inc;
                self.target_inc = inc;
            } else {
                self.inc = inc;
                self.target_inc = inc;
            }
        }
    }

    pub fn all_off(&mut self) {
        self.held.clear();
        self.gate = false;
        self.vca = 0.0;
        self.env = 0.0;
    }

    fn osc(&mut self, inc: f32) -> f32 {
        match Wave::from_i32(self.wave) {
            Wave::Saw => self.phase * 2.0 - 1.0,
            Wave::Square => {
                if self.phase < 0.5 {
                    0.9
                } else {
                    -0.9
                }
            }
            Wave::Triangle => 1.0 - 4.0 * (self.phase - 0.5).abs(),
            Wave::Sine => (std::f32::consts::TAU * self.phase).sin(),
            Wave::Noise => {
                let _ = inc;
                self.noise.next()
            }
        }
    }

    pub fn process(&mut self, l: &mut [f32], r: &mut [f32]) {
        if !self.gate && self.vca < 1e-5 {
            l.fill(0.0);
            r.fill(0.0);
            return;
        }
        // Envelope decay per sample: about 250 ms to silence at the default.
        let decay = (0.1f32).powf(1.0 / (0.02 + self.decay * 0.6) / self.rate);
        let slide_coef = 0.0002 + (1.0 - self.decay) * 0.002;
        let vol = (self.velocity * 0.55 + 0.25).min(1.0) * self.volume;
        for i in 0..l.len().min(r.len()) {
            // Slide towards the new pitch.
            if self.slide.abs() > 1e-9 {
                let step = self.slide.abs() * slide_coef + 1e-12;
                if self.slide > 0.0 {
                    self.slide = (self.slide - step).max(0.0);
                } else {
                    self.slide = (self.slide + step).min(0.0);
                }
            }
            self.inc = (self.target_inc - self.slide).clamp(0.0, 0.49);
            self.phase += self.inc;
            if self.phase >= 1.0 {
                self.phase -= 1.0;
            }
            let raw = self.osc(self.inc);

            // Filter envelope: e0 + env * e1 scaled to cycles per sample.
            let e0 = (6.0f32 + 2.1553 * self.cutoff * 4.5 - 0.7696 * (1.0 - self.resonance)).exp()
                * std::f32::consts::PI
                / self.rate;
            let e1 = (6.109 + 1.5876 * self.envmod + 2.1553 * self.cutoff * 4.5
                - 1.2 * (1.0 - self.resonance))
                .exp()
                * std::f32::consts::PI
                / self.rate
                - e0;
            let accent = if self.accent { 1.35 } else { 1.0 };
            let w = (e0 + e1 * self.env * accent).clamp(0.000_01, 0.45);
            let kp = ((-2.7528 * w + 3.0429) * w + 1.718) * w - 0.9984;
            let kp1h = 0.5 * (kp + 1.0);
            let kres = self.resonance
                * (((-2.7079 * (kp + 1.0) + 10.963) * (kp + 1.0) - 14.934) * (kp + 1.0) + 8.4974);
            let value = 1.0 + self.distortion * (1.5 + 2.0 * kres * (1.0 - w));
            let ax1 = self.last_in;
            let ay1 = self.ay;
            self.last_in = raw - (kres * self.ay[2]).tanh();
            self.ay[0] = kp1h * (self.last_in + ax1) - kp * self.ay[0];
            self.ay[1] = kp1h * (self.ay[0] + ay1[0]) - kp * self.ay[1];
            self.ay[2] = kp1h * (self.ay[1] + ay1[1]) - kp * self.ay[2];
            let mut out = (self.ay[2] * value).tanh() * 1.4;

            // VCA: fast attack while gated, exponential decay after release.
            if self.attack {
                self.vca += (1.0 - self.vca) * ATTACK;
                if self.vca > 0.999 {
                    self.attack = false;
                }
            } else if !self.gate {
                self.vca *= decay;
                if self.vca < 1.0 / 65_536.0 {
                    self.vca = 0.0;
                }
            } else {
                // Slight fade while held, as on the original's decaying amplifier.
                self.vca *= 0.999_995;
            }
            out *= self.vca * vol;
            l[i] = out;
            r[i] = out;
            // Filter envelope decays once per 64 samples on the original; per sample here is smoother.
            self.env *= decay.powf(1.0 / 8.0);
            if self.env < 1e-5 {
                self.env = 0.0;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_note_produces_finite_bass_audio() {
        let mut e = Engine::new(48_000.0);
        e.note_on(36, 0.9);
        let (mut l, mut r) = (vec![0.0; 4096], vec![0.0; 4096]);
        e.process(&mut l, &mut r);
        assert!(l.iter().any(|v| v.abs() > 0.01));
        assert!(l.iter().chain(&r).all(|v| v.is_finite()));
    }

    #[test]
    fn release_silences_the_voice() {
        let mut e = Engine::new(48_000.0);
        e.note_on(48, 1.0);
        let (mut l, mut r) = (vec![0.0; 128], vec![0.0; 128]);
        e.process(&mut l, &mut r);
        e.note_off(48);
        for _ in 0..600 {
            e.process(&mut l, &mut r);
        }
        assert!(l.iter().all(|v| *v == 0.0));
    }
}
