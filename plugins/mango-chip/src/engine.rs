// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! A native chiptune voice engine inspired by LMMS's Nes, Sid and FreeBoy. Independent Rust code:
//! pulse/triangle/noise channels, duty cycles, arpeggio and vibrato, with a simple per-voice decay.

pub const CHIPS: [&str; 3] = ["NES", "Game Boy", "SID"];
pub const CHANNELS: [&str; 4] = ["Pulse", "Triangle", "Noise", "Mix"];
const MAX_VOICES: usize = 10;

#[derive(Clone, Copy, Default)]
struct Voice {
    note: f32,
    phase: f32,
    lfsr: u32,
    gain: f32,
    decay: f32,
    active: bool,
    held: bool,
    arp_phase: f32,
    vib_phase: f32,
}

pub struct Engine {
    rate: f32,
    voices: [Voice; MAX_VOICES],
    pub chip: i32,
    pub channel: i32,
    pub duty: f32,
    pub arp_amount: f32,
    pub vibrato: f32,
    pub decay: f32,
    pub volume: f32,
}

fn hz(note: f32) -> f32 {
    440.0 * 2f32.powf((note - 69.0) / 12.0)
}

impl Engine {
    pub fn new(rate: f32) -> Self {
        Self {
            rate,
            voices: [Voice::default(); MAX_VOICES],
            chip: 0,
            channel: 0,
            duty: 0.5,
            arp_amount: 0.0,
            vibrato: 0.0,
            decay: 0.5,
            volume: 0.8,
        }
    }

    pub fn all_off(&mut self) {
        for v in &mut self.voices {
            v.active = false;
        }
    }

    pub fn note_on(&mut self, note: u8, velocity: f32) {
        let Some(slot) = self.voices.iter().position(|v| !v.active) else {
            return;
        };
        let v = &mut self.voices[slot];
        v.note = f32::from(note);
        v.phase = 0.0;
        v.lfsr = 0x7fff;
        v.gain = velocity.clamp(0.0, 1.0);
        v.active = true;
        v.held = true;
        v.arp_phase = 0.0;
        v.vib_phase = 0.0;
        v.decay = 0.0;
    }

    pub fn note_off(&mut self, note: u8) {
        for v in &mut self.voices {
            if v.active && v.note.round() as i32 == i32::from(note) {
                v.held = false;
            }
        }
    }

    fn pulse(phase: f32, duty: f32) -> f32 {
        if phase < duty { 0.7 } else { -0.7 }
    }

    fn triangle(phase: f32) -> f32 {
        // NES-style 4-bit staircase triangle.
        let t = 1.0 - 4.0 * (phase - 0.5).abs();
        (t * 7.5).round() / 7.5
    }

    fn noise_rate(note: f32) -> f32 {
        (hz(note) * 3.0).clamp(30.0, 220_000.0)
    }

    pub fn process(&mut self, l: &mut [f32], r: &mut [f32]) {
        let decay_per_sample = (0.01f32).powf(1.0 / (0.05 + self.decay * 2.5) / self.rate);
        for s in 0..l.len().min(r.len()) {
            let mut out = 0.0;
            for v in &mut self.voices {
                if !v.active {
                    continue;
                }
                if !v.held {
                    v.gain *= decay_per_sample;
                    if v.gain < 0.0005 {
                        v.active = false;
                        continue;
                    }
                }
                // Arpeggio cycles root / root+amount / root+2*amount at ~30 Hz.
                v.arp_phase += 30.0 / self.rate;
                if v.arp_phase >= 1.0 {
                    v.arp_phase -= 1.0;
                }
                let arp_step = (v.arp_phase * 3.0) as i32;
                let arp = match arp_step {
                    0 => 0.0,
                    1 => self.arp_amount,
                    _ => self.arp_amount * 2.0,
                };
                v.vib_phase += std::f32::consts::TAU * 6.0 / self.rate;
                let vib = v.vib_phase.sin() * self.vibrato * 0.6;
                let note = v.note + arp + vib;
                let f = hz(note);
                let inc = (f / self.rate).clamp(0.0, 0.49);
                v.phase += inc;
                if v.phase >= 1.0 {
                    v.phase -= 1.0;
                }
                let pulse = Self::pulse(v.phase, 0.0625 + self.duty * 0.4375);
                let tri = Self::triangle(v.phase);
                // 15-bit LFSR, clocked at a note-dependent rate.
                let lfsr_inc = Self::noise_rate(note) / self.rate;
                if lfsr_inc >= 1.0
                    || (s as f32 * lfsr_inc) as u32 != ((s + 1) as f32 * lfsr_inc) as u32
                {
                    let bit = (v.lfsr ^ (v.lfsr >> 1)) & 1;
                    v.lfsr = (v.lfsr >> 1) | (bit << 14);
                }
                let noise = if v.lfsr & 1 == 0 { 0.7 } else { -0.7 };
                let sample = match self.chip.clamp(0, 2) {
                    0 => match self.channel.clamp(0, 3) {
                        0 | 1 => pulse,
                        2 => tri,
                        3 => {
                            if v.lfsr & 1 == 0 {
                                noise
                            } else {
                                0.0
                            }
                        }
                        _ => pulse * 0.6 + tri * 0.25 + noise * 0.15,
                    },
                    1 => match self.channel.clamp(0, 3) {
                        0 | 1 => pulse * 0.8,
                        2 => (tri * 3.0).clamp(-1.0, 1.0) * 0.5,
                        3 => noise * 0.8,
                        _ => pulse * 0.5 + tri * 0.25 + noise * 0.15,
                    },
                    _ => {
                        // SID: a mixable waveform; the channel pick chooses the dominant one.
                        let wave = match self.channel.clamp(0, 3) {
                            0 | 1 => pulse,
                            2 => tri,
                            3 => noise,
                            _ => pulse * 0.4 + tri * 0.4 + noise * 0.2,
                        };
                        (wave + tri * 0.25 * self.duty).clamp(-1.0, 1.0) * 0.8
                    }
                };
                out += sample * v.gain;
            }
            let out = (out * 0.22 * self.volume).tanh();
            l[s] = out;
            r[s] = out;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_chip_and_channel_makes_finite_sound() {
        for chip in 0..3 {
            for channel in 0..4 {
                let mut e = Engine::new(44_100.0);
                e.chip = chip;
                e.channel = channel;
                e.note_on(60, 0.9);
                let (mut l, mut r) = (vec![0.0; 1024], vec![0.0; 1024]);
                e.process(&mut l, &mut r);
                assert!(
                    l.iter().chain(&r).all(|v| v.is_finite()),
                    "chip {chip} channel {channel}"
                );
                assert!(
                    l.iter().any(|v| v.abs() > 0.001),
                    "chip {chip} channel {channel}"
                );
            }
        }
    }

    #[test]
    fn release_stops_the_voice() {
        let mut e = Engine::new(44_100.0);
        e.decay = 0.0;
        e.note_on(48, 1.0);
        let (mut l, mut r) = (vec![0.0; 256], vec![0.0; 256]);
        e.process(&mut l, &mut r);
        e.note_off(48);
        for _ in 0..1500 {
            e.process(&mut l, &mut r);
        }
        assert!(e.voices.iter().all(|v| !v.active));
    }
}
