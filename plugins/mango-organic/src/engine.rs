// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! A native additive organ inspired by LMMS Organic. Eight drawbars set the levels of the first eight
//! harmonics; a shared phase keeps the partials locked, with a small per-partial detune for movement.
//! Independent Rust implementation; no LMMS code is copied.

pub const WAVES: [&str; 5] = ["Sine", "Saw", "Square", "Triangle", "Moog"];
const MAX_VOICES: usize = 8;
const PARTIALS: usize = 8;

#[derive(Clone, Copy, Default)]
struct Voice {
    phase: f32,
    inc: f32,
    gain: f32,
    attack: f32,
    release: f32,
    active: bool,
    held: bool,
    note: u8,
}

pub struct Engine {
    rate: f32,
    voices: [Voice; MAX_VOICES],
    pub harmonics: [f32; PARTIALS],
    pub wave: i32,
    pub attack: f32,
    pub release: f32,
    pub detune: f32,
    pub volume: f32,
}

fn wave(kind: i32, phase: f32) -> f32 {
    let p = phase - phase.floor();
    match kind {
        0 => (std::f32::consts::TAU * p).sin(),
        1 => 2.0 * p - 1.0,
        2 => {
            if p < 0.5 {
                0.8
            } else {
                -0.8
            }
        }
        3 => 1.0 - 4.0 * (p - 0.5).abs(),
        _ => {
            // Rounded saw: a soft ramp with a short reset.
            let t = if p < 0.9 {
                p / 0.9 * 2.0 - 1.0
            } else {
                -1.0 + (p - 0.9) / 0.1 * 2.0
            };
            t.tanh()
        }
    }
}

impl Engine {
    pub fn new(rate: f32) -> Self {
        let mut harmonics = [0.0; PARTIALS];
        harmonics[0] = 0.9;
        harmonics[1] = 0.5;
        harmonics[2] = 0.25;
        Self {
            rate,
            voices: [Voice::default(); MAX_VOICES],
            harmonics,
            wave: 0,
            attack: 0.01,
            release: 0.4,
            detune: 0.15,
            volume: 0.8,
        }
    }

    pub fn all_off(&mut self) {
        for v in &mut self.voices {
            v.active = false;
        }
    }

    pub fn note_on(&mut self, note: u8, velocity: f32) {
        if let Some(v) = self.voices.iter_mut().find(|v| v.active && v.note == note) {
            v.held = true;
            v.gain = velocity.clamp(0.0, 1.0);
            return;
        }
        let Some(slot) = self.voices.iter().position(|v| !v.active) else {
            return;
        };
        let hz = 440.0 * 2f32.powf((f32::from(note) - 69.0) / 12.0);
        let v = &mut self.voices[slot];
        v.phase = 0.0;
        v.inc = hz / self.rate;
        v.gain = 0.0;
        v.attack = 0.0;
        v.release = 1.0;
        v.active = true;
        v.held = true;
        v.note = note;
        // Attack time as a per-sample coefficient.
        let _ = velocity;
    }

    pub fn note_off(&mut self, note: u8) {
        for v in &mut self.voices {
            if v.active && v.note == note {
                v.held = false;
            }
        }
    }

    pub fn process(&mut self, l: &mut [f32], r: &mut [f32]) {
        let atk = 1.0 - (-1.0 / ((0.002 + self.attack * 1.2) * self.rate)).exp();
        let rel = (0.001f32).powf(1.0 / (0.01 + self.release * 3.0) / self.rate);
        for s in 0..l.len().min(r.len()) {
            let mut out = 0.0;
            for v in &mut self.voices {
                if !v.active {
                    continue;
                }
                if v.held {
                    v.gain += (1.0 - v.gain) * atk;
                } else {
                    v.gain *= rel;
                    if v.gain < 0.0005 {
                        v.active = false;
                        continue;
                    }
                }
                v.phase += v.inc;
                if v.phase >= 1.0 {
                    v.phase -= 1.0;
                }
                let mut sum = 0.0;
                for n in 0..PARTIALS {
                    let level = self.harmonics[n];
                    if level <= 0.0001 {
                        continue;
                    }
                    let detune = (n as f32 + 1.0) * self.detune * 0.0015;
                    sum += wave(self.wave, v.phase * (n as f32 + 1.0) + detune) * level;
                }
                out += sum * v.gain;
            }
            let out = (out * 0.28 * self.volume).tanh();
            l[s] = out;
            r[s] = out;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drawbars_make_a_harmonic_mix() {
        let mut e = Engine::new(48_000.0);
        e.note_on(57, 1.0);
        let (mut l, mut r) = (vec![0.0; 2048], vec![0.0; 2048]);
        e.process(&mut l, &mut r);
        assert!(l.iter().any(|v| v.abs() > 0.01));
        assert!(l.iter().chain(&r).all(|v| v.is_finite()));
    }

    #[test]
    fn release_ends_the_voice() {
        let mut e = Engine::new(48_000.0);
        e.release = 0.0;
        e.note_on(60, 1.0);
        let (mut l, mut r) = (vec![0.0; 256], vec![0.0; 256]);
        e.process(&mut l, &mut r);
        e.note_off(60);
        for _ in 0..1200 {
            e.process(&mut l, &mut r);
        }
        assert!(e.voices.iter().all(|v| !v.active));
    }
}
