// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Physical percussion inspired by the LMMS Mallets instrument. Three genuinely different engines:
//! a struck modal bar, a two-operator tubular bell and a banded waveguide. Original Rust DSP.

const MAX_VOICES: usize = 16;
const MAX_LINE: usize = 8192;
const MAX_MODES: usize = 7;

pub const PRESETS: [&str; 14] = [
    "Marimba",
    "Vibraphone",
    "Agogo",
    "Wood 1",
    "Reso",
    "Wood 2",
    "Beats",
    "Two fixed",
    "Clump",
    "Tubular bells",
    "Uniform bar",
    "Tuned bar",
    "Glass",
    "Tibetan bowl",
];

pub const PRESET_KIND: [u8; 14] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 2, 2, 2];

struct ModalPreset {
    ratios: &'static [f32],
    gains: &'static [f32],
    decays: &'static [f32],
    noise: f32,
    output: f32,
}

const MODAL_PRESETS: [ModalPreset; 9] = [
    ModalPreset {
        ratios: &[1.0, 3.93, 9.24, 15.1],
        gains: &[1.0, 0.52, 0.25, 0.12],
        decays: &[2.2, 1.1, 0.55, 0.28],
        noise: 0.05,
        output: 0.45,
    },
    ModalPreset {
        ratios: &[1.0, 4.0, 10.0, 16.0, 22.0],
        gains: &[1.0, 0.42, 0.2, 0.1, 0.05],
        decays: &[5.0, 2.8, 1.6, 1.0, 0.6],
        noise: 0.03,
        output: 0.4,
    },
    ModalPreset {
        ratios: &[1.0, 2.77, 5.4, 8.9, 13.2],
        gains: &[1.0, 0.6, 0.34, 0.18, 0.1],
        decays: &[1.6, 0.9, 0.55, 0.32, 0.2],
        noise: 0.08,
        output: 0.38,
    },
    ModalPreset {
        ratios: &[1.0, 3.4, 6.8, 11.2, 16.8],
        gains: &[1.0, 0.5, 0.28, 0.13, 0.06],
        decays: &[1.2, 0.65, 0.4, 0.22, 0.12],
        noise: 0.1,
        output: 0.5,
    },
    ModalPreset {
        ratios: &[1.0, 2.0, 4.0, 7.0, 11.0],
        gains: &[1.0, 0.55, 0.3, 0.16, 0.08],
        decays: &[3.0, 1.8, 1.0, 0.6, 0.35],
        noise: 0.04,
        output: 0.35,
    },
    ModalPreset {
        ratios: &[1.0, 5.0, 9.6, 14.2, 20.0],
        gains: &[1.0, 0.45, 0.22, 0.1, 0.05],
        decays: &[1.0, 0.5, 0.3, 0.16, 0.09],
        noise: 0.12,
        output: 0.5,
    },
    ModalPreset {
        ratios: &[1.0, 1.8, 3.1, 4.2, 6.4],
        gains: &[1.0, 0.7, 0.5, 0.35, 0.2],
        decays: &[3.2, 3.0, 2.8, 2.6, 2.4],
        noise: 0.03,
        output: 0.33,
    },
    ModalPreset {
        ratios: &[1.0, 4.0, 8.0],
        gains: &[1.0, 0.35, 0.14],
        decays: &[2.5, 1.2, 0.6],
        noise: 0.02,
        output: 0.42,
    },
    ModalPreset {
        ratios: &[1.0, 1.5, 2.1, 3.3, 5.1],
        gains: &[1.0, 0.75, 0.55, 0.4, 0.22],
        decays: &[1.4, 1.2, 0.9, 0.7, 0.45],
        noise: 0.07,
        output: 0.36,
    },
];

struct BandedPreset {
    ratio: f32,
    q: f32,
    bright: f32,
    output: f32,
    beat: f32,
}

const BANDED_PRESETS: [BandedPreset; 4] = [
    BandedPreset {
        ratio: 1.0,
        q: 3.5,
        bright: 0.55,
        output: 0.32,
        beat: 0.0,
    },
    BandedPreset {
        ratio: 1.5,
        q: 5.0,
        bright: 0.65,
        output: 0.3,
        beat: 0.0,
    },
    BandedPreset {
        ratio: 2.7,
        q: 9.0,
        bright: 0.85,
        output: 0.26,
        beat: 0.0,
    },
    BandedPreset {
        ratio: 1.2,
        q: 4.2,
        bright: 0.5,
        output: 0.3,
        beat: 0.003,
    },
];

#[derive(Clone, Copy, Default)]
struct Mode {
    ratio: f32,
    gain: f32,
    phase: f32,
    decay: f32,
    inc: f32,
}

struct ModalVoice {
    modes: [Mode; MAX_MODES],
    count: usize,
    hz: f32,
    vibrato_phase: f32,
    noise_phase: f32,
    noise_gain: f32,
    noise_lp: f32,
    attack: f32,
    age: u64,
    held: bool,
    output: f32,
}

impl Default for ModalVoice {
    fn default() -> Self {
        Self {
            modes: [Mode::default(); MAX_MODES],
            count: 0,
            hz: 0.0,
            vibrato_phase: 0.0,
            noise_phase: 0.0,
            noise_gain: 0.0,
            noise_lp: 0.0,
            attack: 0.0,
            age: 0,
            held: false,
            output: 0.0,
        }
    }
}

struct BellVoice {
    hz: f32,
    carrier_phase: f32,
    mod_phase: f32,
    ratio: f32,
    index: f32,
    crossfade: f32,
    env: f32,
    stage: u8,
    attack_inc: f32,
    decay_coeff: f32,
    release_coeff: f32,
    lfo_phase: f32,
    lfo_depth: f32,
    lfo_inc: f32,
    held: bool,
    output: f32,
}

impl Default for BellVoice {
    fn default() -> Self {
        Self {
            hz: 0.0,
            carrier_phase: 0.0,
            mod_phase: 0.0,
            ratio: 1.414,
            index: 2.0,
            crossfade: 0.5,
            env: 0.0,
            stage: 0,
            attack_inc: 0.001,
            decay_coeff: 0.9999,
            release_coeff: 0.999,
            lfo_phase: 0.0,
            lfo_depth: 0.0,
            lfo_inc: 0.0,
            held: false,
            output: 0.0,
        }
    }
}

struct BandedVoice {
    hz: f32,
    ratio: f32,
    delay: usize,
    loop_gain: f32,
    filter_q: f32,
    filter_f: f32,
    low: f32,
    band: f32,
    high: f32,
    excitation: usize,
    excitation_level: f32,
    bow: bool,
    bow_level: f32,
    held: bool,
    lfo_phase: f32,
    motion: f32,
    vibrato: f32,
    beat: f32,
    output: f32,
    rng: u32,
}

impl Default for BandedVoice {
    fn default() -> Self {
        Self {
            hz: 0.0,
            ratio: 1.0,
            delay: 64,
            loop_gain: 0.995,
            filter_q: 4.0,
            filter_f: 0.05,
            low: 0.0,
            band: 0.0,
            high: 0.0,
            excitation: 0,
            excitation_level: 0.0,
            bow: false,
            bow_level: 0.0,
            held: false,
            lfo_phase: 0.0,
            motion: 0.0,
            vibrato: 0.0,
            beat: 0.0,
            output: 0.0,
            rng: 0x9e37_79b9,
        }
    }
}

enum Kind {
    Modal(ModalVoice),
    Bell(BellVoice),
    Banded(BandedVoice),
}

struct Voice {
    kind: Kind,
    note: u8,
    velocity: f32,
    spread: usize,
    ring: [f32; 256],
    ring_write: usize,
    ring_read: usize,
}

impl Voice {
    fn new() -> Self {
        Self {
            kind: Kind::Modal(ModalVoice::default()),
            note: 0,
            velocity: 0.0,
            spread: 0,
            ring: [0.0; 256],
            ring_write: 0,
            ring_read: 0,
        }
    }

    fn active(&self) -> bool {
        match &self.kind {
            Kind::Modal(v) => {
                v.age > 0
                    && v.age < 20_000_000
                    && v.modes[..v.count].iter().any(|m| m.gain.abs() > 1e-5)
            }
            Kind::Bell(v) => v.held || v.env > 1e-4,
            Kind::Banded(v) => v.held || v.output.abs() > 1e-6 || v.excitation > 0,
        }
    }
}

impl ModalVoice {
    fn next(&mut self, rate: f32, vibrato_gain: f32, vibrato_freq: f32, hardness: f32) -> f32 {
        self.age = self.age.saturating_add(1);
        if self.age > 20_000_000 {
            return 0.0;
        }
        let vib = if vibrato_gain > 0.0 {
            self.vibrato_phase += std::f32::consts::TAU * (0.2 + vibrato_freq * 12.0) / rate;
            (self.vibrato_phase.sin() * vibrato_gain * 0.015).clamp(-0.08, 0.08)
        } else {
            0.0
        };
        let f = self.hz * (1.0 + vib);
        let mut out = 0.0;
        let attack = if self.age < 64 {
            self.age as f32 / 64.0
        } else {
            1.0
        };
        for m in &mut self.modes[..self.count] {
            out += m.phase.sin() * m.gain;
            m.phase =
                (m.phase + std::f32::consts::TAU * f * m.ratio / rate) % std::f32::consts::TAU;
            m.gain *= m.decay;
        }
        if self.noise_gain > 0.0 {
            self.noise_phase += 0.37;
            let n = (self.noise_phase.sin() * 12_989.0).fract() * 2.0 - 1.0;
            self.noise_lp += (n - self.noise_lp) * (0.05 + hardness * 0.5);
            out += self.noise_lp * self.noise_gain;
            self.noise_gain *= 0.9995;
            if self.noise_gain < 1e-4 {
                self.noise_gain = 0.0;
            }
        }
        self.output = out * attack;
        self.output
    }
}

impl BellVoice {
    fn next(&mut self, rate: f32) -> f32 {
        if self.env <= 1e-5 && self.stage != 0 {
            self.output = 0.0;
            return 0.0;
        }
        match self.stage {
            0 => {
                self.env += self.attack_inc;
                if self.env >= 1.0 {
                    self.env = 1.0;
                    self.stage = 1;
                }
            }
            1 => {
                self.env *= self.decay_coeff;
                if self.env < 1e-4 {
                    self.env = 0.0;
                }
            }
            _ => {
                self.env *= self.release_coeff;
                if self.env < 1e-5 {
                    self.env = 0.0;
                }
            }
        }
        self.lfo_phase = (self.lfo_phase + self.lfo_inc) % std::f32::consts::TAU;
        let lfo = self.lfo_phase.sin() * self.lfo_depth;
        let f = self.hz * (1.0 + lfo);
        self.mod_phase = (self.mod_phase + std::f32::consts::TAU * f * self.ratio / rate)
            % std::f32::consts::TAU;
        let modulator = self.mod_phase.sin() * self.index;
        self.carrier_phase =
            (self.carrier_phase + std::f32::consts::TAU * f / rate) % std::f32::consts::TAU;
        let a = (self.carrier_phase + modulator).sin();
        let b = (self.carrier_phase * 4.07 + modulator * 0.5).sin();
        let out = a * (1.0 - self.crossfade) + b * self.crossfade;
        self.output = out * self.env;
        self.output
    }
}

pub struct Engine {
    rate: f32,
    voices: [Voice; MAX_VOICES],
    pub preset: usize,
    pub hardness: f32,
    pub position: f32,
    pub vibrato_gain: f32,
    pub vibrato_freq: f32,
    pub stick: f32,
    pub modulator: f32,
    pub crossfade: f32,
    pub lfo_speed: f32,
    pub lfo_depth: f32,
    pub adsr: f32,
    pub pressure: f32,
    pub motion: f32,
    pub vibrato: f32,
    pub bow: bool,
    pub speed: f32,
    pub spread: f32,
    pub randomness: f32,
    rng: u32,
    lines: Vec<[f32; MAX_LINE]>,
    line_len: [usize; MAX_VOICES],
    line_write: [usize; MAX_VOICES],
    line_read: [usize; MAX_VOICES],
}

impl Engine {
    pub fn new(rate: f32) -> Self {
        Self {
            rate,
            voices: std::array::from_fn(|_| Voice::new()),
            preset: 0,
            hardness: 0.5,
            position: 0.5,
            vibrato_gain: 0.0,
            vibrato_freq: 0.0,
            stick: 0.0,
            modulator: 0.5,
            crossfade: 0.5,
            lfo_speed: 0.5,
            lfo_depth: 0.0,
            adsr: 0.5,
            pressure: 0.5,
            motion: 0.5,
            vibrato: 0.5,
            bow: false,
            speed: 0.5,
            spread: 0.0,
            randomness: 0.0,
            rng: 0x1357_9bdf,
            lines: vec![[0.0; MAX_LINE]; MAX_VOICES],
            line_len: [0; MAX_VOICES],
            line_write: [0; MAX_VOICES],
            line_read: [0; MAX_VOICES],
        }
    }

    pub fn all_off(&mut self) {
        for v in &mut self.voices {
            v.kind = Kind::Modal(ModalVoice::default());
            v.ring.fill(0.0);
        }
        for l in &mut self.lines {
            l.fill(0.0);
        }
    }

    fn next_random(&mut self) -> f32 {
        self.rng = self.rng.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.rng >> 8) as f32 / 8_388_608.0 - 1.0
    }

    fn slot(&self) -> Option<usize> {
        if let Some(i) = self.voices.iter().position(|v| !v.active()) {
            return Some(i);
        }
        // Steal the oldest voice.
        self.voices
            .iter()
            .enumerate()
            .min_by_key(|(_, v)| match &v.kind {
                Kind::Modal(m) => m.age,
                _ => u64::MAX,
            })
            .map(|(i, _)| i)
    }

    fn note_hz(note: u8) -> f32 {
        440.0 * 2f32.powf((f32::from(note) - 69.0) / 12.0)
    }

    pub fn note_on(&mut self, note: u8, velocity: f32) {
        let Some(slot) = self.slot() else { return };
        let hz = Self::note_hz(note);
        let vel = velocity.clamp(0.02, 1.0);
        let p = self.preset.min(PRESETS.len() - 1);
        let kind = PRESET_KIND[p];
        let spread = self.spread.clamp(0.0, 255.0) as usize;
        let rand = self.randomness.clamp(0.0, 1.0) * self.next_random();
        let mut phases = [0.0f32; MAX_MODES];
        for p in &mut phases {
            *p = self.next_random() * std::f32::consts::TAU;
        }
        let voice = &mut self.voices[slot];
        voice.note = note;
        voice.velocity = vel;
        voice.spread = spread;
        voice.ring.fill(0.0);
        voice.ring_write = 0;
        voice.ring_read = (256usize.wrapping_sub(spread)) & 255;
        match kind {
            0 => {
                let preset = &MODAL_PRESETS[p];
                let mut mv = ModalVoice::default();
                mv.hz = hz * (1.0 + rand * 0.002);
                mv.count = preset.ratios.len().min(MAX_MODES);
                let hard = (self.hardness + rand * 0.15).clamp(0.0, 1.0);
                let pos = (self.position + rand * 0.1).clamp(0.0, 1.0);
                for (i, mode) in mv.modes[..mv.count].iter_mut().enumerate() {
                    mode.ratio = preset.ratios[i];
                    let position_gain = (std::f32::consts::PI * pos.clamp(0.02, 0.98) * mode.ratio)
                        .sin()
                        .abs()
                        .max(0.18);
                    mode.gain = preset.gains[i] * position_gain * vel * (0.65 + hard * 0.7);
                    let high = (i as f32 / mv.count as f32).powi(2);
                    let decay_s =
                        preset.decays[i] * (1.15 - hard * 0.55) / (1.0 + high * self.stick * 1.5);
                    mode.decay = (-1.0 / (decay_s.max(0.02) * self.rate)).exp();
                    mode.phase = phases[i];
                    mode.inc = 0.0;
                }
                mv.noise_gain = self.stick * preset.noise * vel * 3.0;
                mv.attack = 1.0;
                mv.output = preset.output * (1.0 + self.stick * 0.4);
                mv.age = 1;
                mv.held = true;
                voice.kind = Kind::Modal(mv);
            }
            1 => {
                let mut bv = BellVoice::default();
                bv.hz = hz * (1.0 + rand * 0.0015);
                bv.ratio = 1.414 + self.modulator * 0.9;
                bv.index = self.modulator * 9.0;
                bv.crossfade = self.crossfade.clamp(0.0, 1.0);
                bv.lfo_depth = self.lfo_depth * 0.012;
                bv.lfo_inc = std::f32::consts::TAU * (0.1 + self.lfo_speed * 11.0) / self.rate;
                bv.attack_inc = 1.0 / ((0.004 + (1.0 - self.adsr) * 0.12) * self.rate);
                let decay_s = 0.4 + self.adsr * 7.5;
                bv.decay_coeff = (-1.0 / (decay_s * self.rate)).exp();
                bv.release_coeff = (-1.0 / (0.15 * self.rate)).exp();
                bv.env = 0.0;
                bv.stage = 0;
                bv.held = true;
                bv.output = 0.0;
                voice.kind = Kind::Bell(bv);
            }
            _ => {
                let preset = &BANDED_PRESETS[p - 10];
                let mut bv = BandedVoice::default();
                bv.hz = hz * (1.0 + rand * 0.001);
                bv.ratio = preset.ratio;
                bv.delay =
                    ((self.rate / (hz * preset.ratio)).round() as usize).clamp(8, MAX_LINE - 2);
                bv.loop_gain = 0.94 + self.pressure * 0.059;
                bv.filter_q = preset.q * (0.5 + self.pressure);
                bv.filter_f = (hz * preset.ratio / self.rate).clamp(0.0005, 0.45);
                bv.motion = self.motion;
                bv.vibrato = self.vibrato;
                bv.bow = self.bow;
                bv.bow_level = 0.2 + self.speed * 0.8;
                bv.beat = preset.beat * (0.5 + self.motion);
                bv.excitation = ((0.002 + self.speed * 0.018) * self.rate) as usize;
                bv.excitation_level = (0.35 + self.hardness * 0.5) * vel * preset.bright;
                bv.held = true;
                bv.output = preset.output;
                bv.rng = (self.rng ^ (slot as u32).wrapping_mul(2_654_435_761)).max(1);
                // Fill the delay line with an initial excitation burst.
                let line = &mut self.lines[slot];
                line.fill(0.0);
                let n = bv.delay.min(line.len());
                for s in &mut line[..n] {
                    bv.rng = bv.rng.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    *s = ((bv.rng >> 9) as f32 / 4_194_304.0 - 1.0) * bv.excitation_level;
                }
                self.line_len[slot] = bv.delay;
                self.line_write[slot] = bv.delay;
                self.line_read[slot] = 0;
                voice.kind = Kind::Banded(bv);
            }
        }
    }

    pub fn note_off(&mut self, note: u8) {
        for v in &mut self.voices {
            if v.note != note {
                continue;
            }
            match &mut v.kind {
                Kind::Modal(m) => {
                    m.held = false;
                    for mode in &mut m.modes[..m.count] {
                        mode.decay = mode.decay.powf(1.02);
                    }
                }
                Kind::Bell(b) => {
                    b.held = false;
                    if b.stage < 2 {
                        b.stage = 2;
                    }
                }
                Kind::Banded(b) => {
                    b.held = false;
                    b.bow = false;
                    b.loop_gain *= 0.97;
                }
            }
        }
    }

    pub fn process(&mut self, l: &mut [f32], r: &mut [f32]) {
        let n = l.len().min(r.len());
        for i in 0..n {
            let mut left = 0.0;
            let mut right = 0.0;
            for slot in 0..MAX_VOICES {
                if !self.voices[slot].active() {
                    continue;
                }
                let vg = self.vibrato_gain;
                let vf = self.vibrato_freq;
                let hard = self.hardness;
                let s = match &mut self.voices[slot].kind {
                    Kind::Modal(v) => v.next(self.rate, vg, vf, hard),
                    Kind::Bell(v) => v.next(self.rate),
                    Kind::Banded(v) => {
                        // Read and write the engine-owned delay line.
                        let line = &mut self.lines[slot];
                        let read = self.line_read[slot] % MAX_LINE;
                        let a = line[read];
                        let b = line[(read + 1) % MAX_LINE];
                        let frac = (v.delay as f32
                            * (1.0 + v.lfo_phase.sin() * (v.motion * 0.012 + v.vibrato * 0.02)))
                            .fract();
                        let sample = a + (b - a) * frac;
                        let f =
                            (2.0 * (std::f32::consts::PI * v.filter_f).sin()).clamp(0.0001, 0.99);
                        let damp = (1.0 / v.filter_q).clamp(0.02, 1.0);
                        v.low += f * v.band;
                        v.high = sample - v.low - damp * v.band;
                        v.band += f * v.high;
                        let filtered = v.band;
                        let mut input = 0.0;
                        if v.excitation > 0 {
                            v.rng = v.rng.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                            let noise = (v.rng >> 9) as f32 / 4_194_304.0 - 1.0;
                            input += noise * v.excitation_level;
                            v.excitation -= 1;
                        }
                        if v.bow && v.held {
                            v.rng = v.rng.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                            let noise = (v.rng >> 9) as f32 / 4_194_304.0 - 1.0;
                            input += noise * v.bow_level * 0.15;
                        }
                        let write = (filtered * v.loop_gain + input).clamp(-8.0, 8.0);
                        let wi = self.line_write[slot] % MAX_LINE;
                        line[wi] = write;
                        self.line_write[slot] = (wi + 1) % MAX_LINE;
                        self.line_read[slot] = (read + 1) % MAX_LINE;
                        v.output = sample * if v.held { 1.0 } else { 0.999 };
                        v.output
                    }
                };
                let v = &mut self.voices[slot];
                v.ring[v.ring_write] = s;
                v.ring_write = (v.ring_write + 1) & 255;
                let right_s = v.ring[v.ring_read];
                v.ring_read = (v.ring_read + 1) & 255;
                left += s;
                right += if v.spread == 0 { s } else { right_s };
            }
            let g = 0.7;
            l[i] = (left * g).tanh();
            r[i] = (right * g).tanh();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_preset(preset: usize) -> f32 {
        let mut e = Engine::new(48_000.0);
        e.preset = preset;
        e.note_on(60, 1.0);
        let mut l = vec![0.0; 48_000];
        let mut r = vec![0.0; 48_000];
        e.process(&mut l, &mut r);
        assert!(l.iter().chain(&r).all(|v| v.is_finite()));
        l.iter().map(|v| v.abs()).fold(0.0, f32::max)
    }

    #[test]
    fn all_fourteen_presets_make_finite_sound() {
        for p in 0..PRESETS.len() {
            let peak = run_preset(p);
            assert!(peak > 1e-4, "preset {p} {} produced no sound", PRESETS[p]);
            assert!(peak < 2.0, "preset {p} is too loud: {peak}");
        }
    }

    #[test]
    fn each_engine_family_has_a_distinct_decay_shape() {
        let mut e = Engine::new(48_000.0);
        let mut rings = Vec::new();
        for p in [0usize, 9, 12] {
            e.preset = p;
            e.adsr = 0.4;
            e.all_off();
            e.note_on(60, 1.0);
            let mut l = vec![0.0; 96_000];
            let mut r = vec![0.0; 96_000];
            e.process(&mut l, &mut r);
            let early = l[..24_000].iter().map(|v| v * v).sum::<f32>();
            let late = l[72_000..].iter().map(|v| v * v).sum::<f32>();
            rings.push((early, late));
        }
        assert!(rings[0].0 > rings[0].1, "modal bar should decay");
        assert!(rings[1].0 > rings[1].1, "bell should decay {:?}", rings[1]);
        assert!(
            rings[2].0 > 0.0 && rings[2].1 > 0.0,
            "waveguide should keep ringing"
        );
    }

    #[test]
    fn spread_delays_the_right_channel() {
        let mut e = Engine::new(48_000.0);
        e.preset = 0;
        e.spread = 40.0;
        e.note_on(60, 1.0);
        let mut l = vec![0.0; 2048];
        let mut r = vec![0.0; 2048];
        e.process(&mut l, &mut r);
        let left_early = l[..40].iter().map(|v| v.abs()).sum::<f32>();
        let right_early = r[..40].iter().map(|v| v.abs()).sum::<f32>();
        assert!(
            left_early > right_early,
            "spread should delay the right channel"
        );
    }
}
