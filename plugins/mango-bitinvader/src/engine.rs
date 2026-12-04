// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! A small wavetable voice engine inspired by LMMS BitInvader. The table has 200 points; `length` uses its first N.

pub const TABLE: usize = 200;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wave {
    Sine,
    Triangle,
    Saw,
    Square,
    Noise,
    User,
}

impl Wave {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => Wave::Sine,
            1 => Wave::Triangle,
            2 => Wave::Saw,
            3 => Wave::Square,
            4 => Wave::Noise,
            _ => Wave::User,
        }
    }
}

pub fn make_table(wave: Wave, length: usize, normalize: bool) -> [f32; TABLE] {
    let n = length.clamp(4, TABLE);
    let mut table = [0.0f32; TABLE];
    let mut rng = 0x1234_5678u32;
    for i in 0..n {
        let phase = i as f32 / n as f32;
        table[i] = match wave {
            Wave::Sine => (std::f32::consts::TAU * phase).sin(),
            Wave::Triangle => 1.0 - 4.0 * (phase - 0.5).abs(),
            Wave::Saw => 2.0 * phase - 1.0,
            Wave::Square => {
                if phase < 0.5 {
                    1.0
                } else {
                    -1.0
                }
            }
            Wave::Noise => {
                rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
                (rng >> 8) as f32 / 8_388_608.0 - 1.0
            }
            Wave::User => (std::f32::consts::TAU * phase).sin(),
        };
    }
    if normalize {
        let peak = table.iter().fold(0.0f32, |a, v| a.max(v.abs()));
        if peak > 0.0 {
            for v in &mut table {
                *v /= peak;
            }
        }
    }
    table
}

struct Voice {
    phase: f32,
    step: f32,
    gain: f32,
    release: bool,
    active: bool,
}

pub struct Engine {
    rate: f32,
    table: [f32; TABLE],
    length: usize,
    interp: bool,
    voices: Vec<Voice>,
}

impl Engine {
    pub fn new(rate: f32) -> Self {
        Self {
            rate,
            table: make_table(Wave::Sine, TABLE, false),
            length: TABLE,
            interp: true,
            voices: Vec::with_capacity(16),
        }
    }

    pub fn set_wave(&mut self, wave: Wave, length: usize, normalize: bool) {
        self.length = length.clamp(4, TABLE);
        self.table = make_table(wave, self.length, normalize);
    }

    pub fn set_interp(&mut self, on: bool) {
        self.interp = on;
    }

    pub fn note_on(&mut self, note: u8, velocity: f32) {
        if self.voices.len() >= 16 {
            self.voices.remove(0);
        }
        let freq = 440.0 * 2f32.powf((f32::from(note) - 69.0) / 12.0);
        self.voices.push(Voice {
            phase: 0.0,
            step: freq / self.rate,
            gain: velocity.clamp(0.0, 1.0),
            release: false,
            active: true,
        });
    }

    pub fn note_off(&mut self, note: u8) {
        let freq = 440.0 * 2f32.powf((f32::from(note) - 69.0) / 12.0);
        if let Some(v) = self
            .voices
            .iter_mut()
            .rev()
            .find(|v| (v.step - freq / self.rate).abs() < 1e-6)
        {
            v.release = true;
        }
    }

    pub fn all_off(&mut self) {
        self.voices.clear();
    }

    pub fn process(&mut self, l: &mut [f32], r: &mut [f32]) {
        for s in 0..l.len() {
            let mut out = 0.0;
            for v in &mut self.voices {
                if !v.active {
                    continue;
                }
                let phase = v.phase * self.length as f32;
                let i = phase as usize % self.length;
                let fract = phase - phase.floor();
                let a = self.table[i];
                let b = self.table[(i + 1) % self.length];
                out += if self.interp { a + (b - a) * fract } else { a } * v.gain;
                v.phase = (v.phase + v.step) % 1.0;
                if v.release {
                    v.gain -= 0.0005;
                    if v.gain <= 0.0 {
                        v.active = false;
                    }
                }
            }
            self.voices.retain(|v| v.active);
            let v = out * 0.2;
            l[s] = v;
            r[s] = v;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn built_in_waves_have_the_requested_length() {
        for wave in [
            Wave::Sine,
            Wave::Triangle,
            Wave::Saw,
            Wave::Square,
            Wave::Noise,
        ] {
            let table = make_table(wave, 64, true);
            assert!(table[..64].iter().any(|v| v.abs() > 0.5));
        }
    }

    #[test]
    fn a_note_makes_sound_and_stops() {
        let mut e = Engine::new(48_000.0);
        e.set_wave(Wave::Sine, TABLE, false);
        e.note_on(60, 1.0);
        let (mut l, mut r) = (vec![0.0; 512], vec![0.0; 512]);
        e.process(&mut l, &mut r);
        assert!(l.iter().any(|v| v.abs() > 0.01));
        e.note_off(60);
        for _ in 0..2000 {
            e.process(&mut l, &mut r);
        }
        assert!(e.voices.is_empty());
    }
}
