// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! A plucked-string physical model inspired by LMMS Vibed. Independent Rust implementation: a
//! fractional delay loop excited by a filtered noise burst, with pick/pickup positions, damping,
//! detune, vibrato and release. No LMMS DSP code is copied.

const MAX_VOICES: usize = 12;
const MAX_DELAY: usize = 96_000;

#[derive(Clone, Copy)]
struct Voice {
    note: u8,
    pos: usize,
    len: f32,
    target: f32,
    damp: f32,
    gain: f32,
    release: f32,
    active: bool,
    vib_phase: f32,
    held: bool,
}

impl Default for Voice {
    fn default() -> Self {
        Self {
            note: 0,
            pos: 0,
            len: 0.0,
            target: 0.0,
            damp: 0.999,
            gain: 0.0,
            release: 1.0,
            active: false,
            vib_phase: 0.0,
            held: false,
        }
    }
}

pub struct Engine {
    rate: f32,
    buffers: Vec<Vec<f32>>,
    voices: [Voice; MAX_VOICES],
    pub pick: f32,
    pub pickup: f32,
    pub damping: f32,
    pub detune: f32,
    pub brightness: f32,
    pub release: f32,
    pub volume: f32,
    pub vibrato_rate: f32,
    pub vibrato_depth: f32,
    pub string: usize,
    pub octave: i32,
    pub wave: usize,
    pub impulse: bool,
    pub smooth: bool,
    pub normalize: bool,
    pub power: bool,
    rng: u32,
}

impl Engine {
    pub fn new(rate: f32) -> Self {
        Self {
            rate,
            buffers: (0..MAX_VOICES).map(|_| vec![0.0; MAX_DELAY]).collect(),
            voices: [Voice::default(); MAX_VOICES],
            pick: 0.2,
            pickup: 0.25,
            damping: 0.5,
            detune: 0.0,
            brightness: 0.6,
            release: 0.5,
            volume: 0.8,
            vibrato_rate: 5.0,
            vibrato_depth: 0.0,
            string: 0,
            octave: 2,
            wave: 0,
            impulse: false,
            smooth: false,
            normalize: false,
            power: true,
            rng: 0x9e37_79b9,
        }
    }

    pub fn all_off(&mut self) {
        for v in &mut self.voices {
            v.active = false;
        }
    }

    fn note_hz(note: u8) -> f32 {
        440.0 * 2f32.powf((f32::from(note) - 69.0) / 12.0)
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
        if !self.power {
            return;
        }
        let shift = (self.octave - 2) * 12;
        let played = (i32::from(note) + shift).clamp(0, 127) as u8;
        let hz = Self::note_hz(played);
        let len = (self.rate / hz).clamp(8.0, (MAX_DELAY - 4) as f32);
        let buf = &mut self.buffers[slot];
        let n = (len * 0.999) as usize;
        let pick = (self.pick.clamp(0.02, 0.98) * n as f32) as usize;
        let bright = (1.0 - self.brightness).clamp(0.0, 0.95);
        let cycles = 1.0 + self.string as f32 * 0.15;
        let mut lp = 0.0f32;
        for i in 0..n {
            self.rng = self.rng.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let white = (self.rng >> 9) as f32 / 4_194_304.0 - 1.0;
            let phase = (i as f32 / len * cycles).fract();
            let raw = match self.wave {
                0 => (phase * std::f32::consts::TAU).sin(),
                1 => 1.0 - 4.0 * (phase - 0.5).abs(),
                2 => 2.0 * phase - 1.0,
                3 => {
                    if phase < 0.5 {
                        1.0
                    } else {
                        -1.0
                    }
                }
                4 => white,
                _ => {
                    (phase * std::f32::consts::TAU).sin()
                        + 0.5 * (phase * std::f32::consts::TAU * 2.0).sin()
                        + 0.25 * (phase * std::f32::consts::TAU * 3.0).sin()
                }
            };
            lp += (raw - lp) * (1.0 - bright * 0.85);
            buf[i] = lp;
        }
        if self.impulse {
            buf[..n].fill(0.0);
            buf[pick.min(n - 1)] = 1.0;
        }
        if self.smooth {
            let mut s = 0.0f32;
            for v in buf.iter_mut().take(n) {
                s += (*v - s) * 0.25;
                *v = s;
            }
        }
        let mut peak = 0.0f32;
        if self.normalize {
            for &v in buf.iter().take(n) {
                peak = peak.max(v.abs());
            }
        }
        for i in 0..n {
            let shape = if i < pick {
                i as f32 / pick.max(1) as f32
            } else {
                (n - i) as f32 / (n - pick).max(1) as f32
            };
            buf[i] = if peak > 1e-6 {
                buf[i] / peak * shape
            } else {
                buf[i] * shape
            };
        }
        // Clear the tail so stale audio from a previous note cannot ring in the loop.
        for v in buf.iter_mut().take(MAX_DELAY).skip(n) {
            *v = 0.0;
        }
        let v = &mut self.voices[slot];
        v.note = note;
        // Start the read pointer one loop length ahead so the first read lands on the excitation.
        v.pos = (len as usize) % MAX_DELAY;
        v.len = len;
        v.target = len;
        let string_damp = self.string as f32 / 8.0 * 0.004;
        v.damp = (0.985 + self.damping.clamp(0.0, 1.0) * 0.0145 + string_damp).min(0.9995);
        v.gain = velocity.clamp(0.0, 1.0);
        v.release = 1.0;
        v.active = true;
        v.vib_phase = 0.0;
        v.held = true;
    }

    pub fn note_off(&mut self, note: u8) {
        for v in &mut self.voices {
            if v.active && v.note == note {
                v.held = false;
            }
        }
    }

    fn read(buf: &[f32], pos: usize, delay: f32) -> f32 {
        let d = delay.max(2.0);
        let whole = d as usize;
        let frac = d - whole as f32;
        let a = buf[(pos + MAX_DELAY - whole) % MAX_DELAY];
        let b = buf[(pos + MAX_DELAY - whole - 1) % MAX_DELAY];
        a + (b - a) * frac
    }

    pub fn process(&mut self, l: &mut [f32], r: &mut [f32]) {
        let vib_inc = std::f32::consts::TAU * self.vibrato_rate / self.rate;
        let rel = (0.001f32).powf(1.0 / (0.05 + self.release * 2.5) / self.rate);
        for s in 0..l.len().min(r.len()) {
            let mut out = 0.0;
            for (i, v) in self.voices.iter_mut().enumerate() {
                if !v.active {
                    continue;
                }
                let buf = &mut self.buffers[i];
                v.vib_phase += vib_inc;
                let detune = self.detune * ((v.note as f32 * 1.7).sin() * 0.004);
                let vib = if self.vibrato_depth > 0.0 {
                    (v.vib_phase.sin() * self.vibrato_depth * 0.008)
                } else {
                    0.0
                };
                let delay = (v.len * (1.0 + detune + vib)).clamp(4.0, (MAX_DELAY - 2) as f32);
                let a = Self::read(buf, v.pos, delay);
                let b = Self::read(buf, v.pos, delay * (1.0 - 0.45 * self.pickup));
                let pickup = (a - b * 0.65) * 0.8;
                // One-pole damping in the loop.
                buf[v.pos] = pickup * v.damp;
                v.pos = (v.pos + 1) % MAX_DELAY;
                if !v.held {
                    v.release *= rel;
                    if v.release < 0.0005 {
                        v.active = false;
                    }
                }
                out += pickup * v.gain * v.release;
            }
            let out = (out * 0.35 * self.volume).tanh();
            l[s] = out;
            r[s] = out;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pluck_rings_then_decays() {
        let mut e = Engine::new(48_000.0);
        e.note_on(45, 1.0);
        let (mut l, mut r) = (vec![0.0; 4096], vec![0.0; 4096]);
        e.process(&mut l, &mut r);
        assert!(l.iter().any(|v| v.abs() > 0.005));
        e.note_off(45);
        for _ in 0..400 {
            e.process(&mut l, &mut r);
        }
        assert!(e.voices.iter().all(|v| !v.active));
    }

    #[test]
    fn every_voice_slot_is_preallocated() {
        let e = Engine::new(48_000.0);
        assert_eq!(e.buffers.len(), MAX_VOICES);
        assert!(e.buffers.iter().all(|b| b.len() == MAX_DELAY));
    }

    #[test]
    fn power_off_is_silent() {
        let mut e = Engine::new(48_000.0);
        e.power = false;
        e.note_on(60, 1.0);
        let (mut l, mut r) = (vec![0.0; 1024], vec![0.0; 1024]);
        e.process(&mut l, &mut r);
        assert!(l.iter().all(|v| *v == 0.0));
        assert!(r.iter().all(|v| *v == 0.0));
    }

    #[test]
    fn every_excitation_wave_is_finite() {
        for wave in 0..6 {
            let mut e = Engine::new(48_000.0);
            e.wave = wave;
            e.note_on(60, 1.0);
            let (mut l, mut r) = (vec![0.0; 1024], vec![0.0; 1024]);
            e.process(&mut l, &mut r);
            assert!(l.iter().all(|v| v.is_finite()), "wave {wave}");
            assert!(l.iter().any(|v| v.abs() > 1e-6), "wave {wave} is silent");
        }
    }
}
