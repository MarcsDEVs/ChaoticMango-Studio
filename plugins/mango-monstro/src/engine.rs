// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Monstro-style semi-modular synth engine. Three oscillators, two envelopes, two LFOs and an
//! 11-destination modulation matrix. Original Rust implementation based on the documented LMMS
//! Monstro topology; no LMMS code, tables or presets are copied.

pub const WAVES: [&str; 15] = [
    "Sine",
    "BL Triangle",
    "BL Saw",
    "BL Ramp",
    "BL Square",
    "BL Moog Saw",
    "Soft Square",
    "Absolute Sine",
    "Exponential",
    "Noise",
    "Digital Triangle",
    "Digital Saw",
    "Digital Ramp",
    "Digital Square",
    "Digital Moog Saw",
];

pub const LFO_WAVES: [&str; 11] = [
    "Sine",
    "Triangle",
    "Saw",
    "Ramp",
    "Square",
    "Moog Saw",
    "Soft Square",
    "Absolute Sine",
    "Exponential",
    "Random",
    "Random Smooth",
];

pub const MODS: [&str; 4] = ["Mix", "AM", "FM", "PM"];

pub const DEST_NAMES: [&str; 11] = [
    "Osc 1 volume",
    "Osc 2 volume",
    "Osc 3 volume",
    "Osc 1 phase",
    "Osc 2 phase",
    "Osc 3 phase",
    "Osc 1 pitch",
    "Osc 2 pitch",
    "Osc 3 pitch",
    "Osc 1 pulse width",
    "Osc 3 sub mix",
];

pub const SRC_NAMES: [&str; 4] = ["Env 1", "Env 2", "LFO 1", "LFO 2"];

pub const D_VOL1: usize = 0;
pub const D_VOL2: usize = 1;
pub const D_VOL3: usize = 2;
pub const D_PHS1: usize = 3;
pub const D_PHS2: usize = 4;
pub const D_PHS3: usize = 5;
pub const D_PIT1: usize = 6;
pub const D_PIT2: usize = 7;
pub const D_PIT3: usize = 8;
pub const D_PW1: usize = 9;
pub const D_SUB3: usize = 10;

const MAX_VOICES: usize = 16;
const MOD_CLIP: f32 = 2.0;
const PW_MIN: f32 = 0.25;
const PW_MAX: f32 = 0.9975;
const INTEGRATOR: f32 = 3.0 / 7.0;
const FM_AMOUNT: f32 = 0.25;
const MIN_FREQ: f32 = 18.0;
const MAX_FREQ: f32 = 48_000.0;

#[derive(Clone, Copy, Debug)]
pub struct EnvSettings {
    pub pre: f32,
    pub att: f32,
    pub hold: f32,
    pub dec: f32,
    pub sus: f32,
    pub rel: f32,
    pub slope: f32,
}

impl Default for EnvSettings {
    fn default() -> Self {
        Self {
            pre: 0.0,
            att: 0.0,
            hold: 0.0,
            dec: 0.0,
            sus: 1.0,
            rel: 0.0,
            slope: 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct LfoSettings {
    pub wave: usize,
    pub att: f32,
    pub rate: f32,
    pub phase: f32,
}

impl Default for LfoSettings {
    fn default() -> Self {
        Self {
            wave: 0,
            att: 0.0,
            rate: 1.0,
            phase: 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Osc1Settings {
    pub vol: f32,
    pub pan: f32,
    pub coarse: f32,
    pub fine_l: f32,
    pub fine_r: f32,
    pub stereo_phase: f32,
    pub pw: f32,
    pub sync_rise: bool,
    pub sync_fall: bool,
}

impl Default for Osc1Settings {
    fn default() -> Self {
        Self {
            vol: 33.0,
            pan: 0.0,
            coarse: 0.0,
            fine_l: 0.0,
            fine_r: 0.0,
            stereo_phase: 0.0,
            pw: 50.0,
            sync_rise: false,
            sync_fall: false,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Osc2Settings {
    pub vol: f32,
    pub pan: f32,
    pub coarse: f32,
    pub fine_l: f32,
    pub fine_r: f32,
    pub stereo_phase: f32,
    pub wave: usize,
    pub sync_hard: bool,
    pub sync_reverse: bool,
}

impl Default for Osc2Settings {
    fn default() -> Self {
        Self {
            vol: 33.0,
            pan: 0.0,
            coarse: 0.0,
            fine_l: 0.0,
            fine_r: 0.0,
            stereo_phase: 0.0,
            wave: 0,
            sync_hard: false,
            sync_reverse: false,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Osc3Settings {
    pub vol: f32,
    pub pan: f32,
    pub coarse: f32,
    pub stereo_phase: f32,
    pub sub: f32,
    pub wave1: usize,
    pub wave2: usize,
    pub sync_hard: bool,
    pub sync_reverse: bool,
}

impl Default for Osc3Settings {
    fn default() -> Self {
        Self {
            vol: 33.0,
            pan: 0.0,
            coarse: 0.0,
            stereo_phase: 0.0,
            sub: 0.0,
            wave1: 0,
            wave2: 0,
            sync_hard: false,
            sync_reverse: false,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Settings {
    pub o1: Osc1Settings,
    pub o2: Osc2Settings,
    pub o3: Osc3Settings,
    pub lfo: [LfoSettings; 2],
    pub env: [EnvSettings; 2],
    pub o23_mod: usize,
    /// Destination-major matrix: dest x [env1, env2, lfo1, lfo2].
    pub matrix: [[f32; 4]; 11],
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            o1: Osc1Settings::default(),
            o2: Osc2Settings::default(),
            o3: Osc3Settings::default(),
            lfo: [LfoSettings::default(); 2],
            env: [EnvSettings::default(); 2],
            o23_mod: 0,
            matrix: [[0.0; 4]; 11],
        }
    }
}

#[derive(Clone, Copy)]
struct Voice {
    note: u8,
    hz: f32,
    velocity: f32,
    active: bool,
    released: bool,
    age: u64,
    rng: u32,
    o1l_phase: f32,
    o1r_phase: f32,
    o2l_phase: f32,
    o2r_phase: f32,
    o3l_phase: f32,
    o3r_phase: f32,
    o1l_last: f32,
    o1r_last: f32,
    ph2l_last: f32,
    ph2r_last: f32,
    ph3l_last: f32,
    ph3r_last: f32,
    inv2l: bool,
    inv2r: bool,
    inv3l: bool,
    inv3r: bool,
    counter2l: i32,
    counter2r: i32,
    counter3l: i32,
    counter3r: i32,
    env_phase: [f32; 2],
    lfo_phase: [f32; 2],
    lfo_last: [f32; 2],
    lfo_next: [f32; 2],
    l_last: f32,
    r_last: f32,
}

impl Voice {
    fn new() -> Self {
        Self {
            note: 0,
            hz: 0.0,
            velocity: 1.0,
            active: false,
            released: false,
            age: 0,
            rng: 0x9e37_79b9,
            o1l_phase: 0.0,
            o1r_phase: 0.0,
            o2l_phase: 0.0,
            o2r_phase: 0.0,
            o3l_phase: 0.0,
            o3r_phase: 0.0,
            o1l_last: 0.0,
            o1r_last: 0.0,
            ph2l_last: 0.0,
            ph2r_last: 0.0,
            ph3l_last: 0.0,
            ph3r_last: 0.0,
            inv2l: false,
            inv2r: false,
            inv3l: false,
            inv3r: false,
            counter2l: 0,
            counter2r: 0,
            counter3l: 0,
            counter3r: 0,
            env_phase: [0.0; 2],
            lfo_phase: [0.0; 2],
            lfo_last: [0.0; 2],
            lfo_next: [0.0; 2],
            l_last: 0.0,
            r_last: 0.0,
        }
    }
}

pub struct Engine {
    rate: f32,
    pub settings: Settings,
    voices: [Voice; MAX_VOICES],
    integrator: f32,
    fm_correction: f32,
    counter_max: i32,
    rng: u32,
    gain: f32,
}

impl Engine {
    pub fn new(rate: f32) -> Self {
        let rate = rate.max(8_000.0);
        Self {
            rate,
            settings: Settings::default(),
            voices: [Voice::new(); MAX_VOICES],
            integrator: 0.5 - (0.5 - INTEGRATOR) * 44_100.0 / rate,
            fm_correction: 44_100.0 / rate * FM_AMOUNT,
            counter_max: (rate * 5.0 / 44_100.0) as i32,
            rng: 0x1357_9bdf,
            gain: 0.62,
        }
    }

    pub fn set_rate(&mut self, rate: f32) {
        let rate = rate.max(8_000.0);
        self.rate = rate;
        self.integrator = 0.5 - (0.5 - INTEGRATOR) * 44_100.0 / rate;
        self.fm_correction = 44_100.0 / rate * FM_AMOUNT;
        self.counter_max = (rate * 5.0 / 44_100.0) as i32;
    }

    pub fn all_off(&mut self) {
        for v in &mut self.voices {
            v.active = false;
            v.released = false;
            v.age = 0;
        }
    }

    fn next_random(&mut self) -> f32 {
        self.rng = self.rng.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.rng >> 8) as f32 / 8_388_608.0 - 1.0
    }

    fn next_voice_rng(rng: &mut u32) -> f32 {
        *rng = rng.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (*rng >> 8) as f32 / 8_388_608.0 - 1.0
    }

    pub fn note_on(&mut self, note: u8, velocity: f32) {
        let slot = self
            .voices
            .iter()
            .position(|v| !v.active)
            .unwrap_or_else(|| {
                self.voices
                    .iter()
                    .enumerate()
                    .min_by_key(|(_, v)| v.age)
                    .map(|(i, _)| i)
                    .unwrap_or(0)
            });
        let mut v = Voice::new();
        v.note = note;
        v.hz = 440.0 * 2f32.powf((f32::from(note) - 69.0) / 12.0);
        v.velocity = velocity.clamp(0.02, 1.0);
        v.active = true;
        v.age = 0;
        v.rng = self.rng ^ (u32::from(note) << 16) ^ (slot as u32).wrapping_mul(2_654_435_761) | 1;
        v.o1l_phase = 0.0;
        v.o1r_phase = 0.0;
        v.o2l_phase = 0.0;
        v.o2r_phase = 0.0;
        v.o3l_phase = 0.0;
        v.o3r_phase = 0.0;
        v.lfo_phase[0] = abs_frac(self.settings.lfo[0].phase / 360.0);
        v.lfo_phase[1] = abs_frac(self.settings.lfo[1].phase / 360.0);
        v.lfo_last[0] = Self::next_voice_rng(&mut v.rng);
        v.lfo_next[0] = Self::next_voice_rng(&mut v.rng);
        v.lfo_last[1] = Self::next_voice_rng(&mut v.rng);
        v.lfo_next[1] = Self::next_voice_rng(&mut v.rng);
        self.voices[slot] = v;
    }

    pub fn note_off(&mut self, note: u8) {
        for v in &mut self.voices {
            if v.note != note || !v.active || v.released {
                continue;
            }
            v.released = true;
            for i in 0..2 {
                let p = v.env_phase[i];
                v.env_phase[i] = if p < 1.0 {
                    5.0
                } else if p < 2.0 {
                    5.0 - frac(p)
                } else if p < 3.0 {
                    4.0
                } else if p < 4.0 {
                    4.0 + frac(p)
                } else {
                    p
                };
            }
        }
    }

    pub fn process(&mut self, l: &mut [f32], r: &mut [f32]) {
        let n = l.len().min(r.len());
        let s = self.settings;
        let rate = self.rate;
        let env_inc: [[f32; 5]; 2] = std::array::from_fn(|i| {
            let e = &s.env[i];
            [
                time_inc(e.pre, rate),
                time_inc(e.att, rate),
                time_inc(e.hold, rate),
                time_inc(e.dec, rate),
                time_inc(e.rel, rate),
            ]
        });
        let slope_exp: [f32; 2] = std::array::from_fn(|i| 10f32.powf(-s.env[i].slope));
        let lfo_inc: [f32; 2] =
            std::array::from_fn(|i| 1.0 / ((s.lfo[i].rate.max(0.05) * 0.001 * rate).max(1.0)));
        let lfo_att: [f32; 2] = std::array::from_fn(|i| (s.lfo[i].att * 0.001 * rate).max(0.0));
        let lfo_rate_samples: [f32; 2] =
            std::array::from_fn(|i| (s.lfo[i].rate.max(0.05) * 0.001 * rate).max(1.0));
        let o1lv = left_ch(s.o1.vol, s.o1.pan);
        let o1rv = right_ch(s.o1.vol, s.o1.pan);
        let o2lv = left_ch(s.o2.vol, s.o2.pan);
        let o2rv = right_ch(s.o2.vol, s.o2.pan);
        let o3lv = left_ch(s.o3.vol, s.o3.pan);
        let o3rv = right_ch(s.o3.vol, s.o3.pan);
        let o1lbase = 2f32.powf(s.o1.coarse / 12.0) * 2f32.powf(s.o1.fine_l / 1200.0);
        let o1rbase = 2f32.powf(s.o1.coarse / 12.0) * 2f32.powf(s.o1.fine_r / 1200.0);
        let o2lbase = 2f32.powf(s.o2.coarse / 12.0) * 2f32.powf(s.o2.fine_l / 1200.0);
        let o2rbase = 2f32.powf(s.o2.coarse / 12.0) * 2f32.powf(s.o2.fine_r / 1200.0);
        let o3base = 2f32.powf(s.o3.coarse / 12.0);
        let o1lpo = s.o1.stereo_phase / 720.0;
        let o1rpo = -s.o1.stereo_phase / 720.0;
        let o2lpo = s.o2.stereo_phase / 720.0;
        let o2rpo = -s.o2.stereo_phase / 720.0;
        let o3lpo = s.o3.stereo_phase / 720.0;
        let o3rpo = -s.o3.stereo_phase / 720.0;
        let pw_base = s.o1.pw * 0.01;
        let sub_base = (s.o3.sub + 100.0) / 200.0;
        let m = s.matrix;

        for sample in 0..n {
            let mut left = 0.0;
            let mut right = 0.0;
            for voice in &mut self.voices {
                if !voice.active {
                    continue;
                }
                voice.age = voice.age.saturating_add(1);
                let age = voice.age as f32;

                // Envelopes.
                let mut env = [0.0f32; 2];
                for i in 0..2 {
                    let inc = &env_inc[i];
                    let p = &mut voice.env_phase[i];
                    if *p < 1.0 {
                        env[i] = 0.0;
                        *p = (*p + inc[0]).min(1.0);
                    } else if *p < 2.0 {
                        env[i] = calc_slope(frac(*p), slope_exp[i]);
                        *p = (*p + inc[1]).min(2.0);
                    } else if *p < 3.0 {
                        env[i] = 1.0;
                        *p = (*p + inc[2]).min(3.0);
                    } else if *p < 4.0 {
                        let v = calc_slope(1.0 - frac(*p), slope_exp[i]);
                        if v <= s.env[i].sus {
                            env[i] = s.env[i].sus;
                        } else {
                            env[i] = v;
                            *p = (*p + inc[3]).min(4.0 - s.env[i].sus);
                            if *p >= 4.0 {
                                *p = 5.0;
                            }
                        }
                    } else if *p < 5.0 {
                        env[i] = calc_slope(1.0 - frac(*p), slope_exp[i]);
                        *p += inc[4];
                    } else {
                        env[i] = 0.0;
                    }
                }

                // LFOs.
                let mut lfo = [0.0f32; 2];
                for i in 0..2 {
                    let wave = s.lfo[i].wave.min(LFO_WAVES.len() - 1);
                    let ph = abs_frac(voice.lfo_phase[i]);
                    let value = match wave {
                        0 => (ph * std::f32::consts::TAU).sin(),
                        1 => tri(ph),
                        2 => -1.0 + ph * 2.0,
                        3 => 1.0 - ph * 2.0,
                        4 => {
                            if ph > 0.5 {
                                -1.0
                            } else {
                                1.0
                            }
                        }
                        5 => moog_saw(ph),
                        6 => soft_square(ph),
                        7 => ((ph * std::f32::consts::TAU).sin()).abs(),
                        8 => exp_wave(ph),
                        9 => {
                            let step = lfo_rate_samples[i].max(1.0) as u64;
                            if voice.age % step == 0 {
                                voice.lfo_last[i] = Self::next_voice_rng(&mut voice.rng);
                            }
                            voice.lfo_last[i]
                        }
                        _ => {
                            let step = lfo_rate_samples[i].max(1.0) as u64;
                            let tm = voice.age % step;
                            if tm == 0 {
                                voice.lfo_last[i] = voice.lfo_next[i];
                                voice.lfo_next[i] = Self::next_voice_rng(&mut voice.rng);
                            }
                            let t = tm as f32 / step as f32;
                            let a = voice.lfo_last[i];
                            let b = voice.lfo_next[i];
                            let c = (1.0 - (t * std::f32::consts::PI).cos()) * 0.5;
                            a + (b - a) * c
                        }
                    };
                    let att = lfo_att[i];
                    let value = if att > 0.0 && age < att {
                        value * (age / att)
                    } else {
                        value
                    };
                    lfo[i] = value;
                    voice.lfo_phase[i] = abs_frac(voice.lfo_phase[i] + lfo_inc[i]);
                }

                let fm = |dest: usize| -> f32 {
                    m[dest][0] * env[0]
                        + m[dest][1] * env[1]
                        + m[dest][2] * lfo[0]
                        + m[dest][3] * lfo[1]
                };
                let phase_mod = |dest: usize| -> f32 {
                    m[dest][0] * env[0]
                        + m[dest][1] * env[1]
                        + 0.5 * (m[dest][2] * lfo[0] + m[dest][3] * lfo[1])
                };
                let pitch_mod = |dest: usize| -> f32 {
                    2.0 * (m[dest][0] * env[0] + m[dest][1] * env[1])
                        + m[dest][2] * lfo[0]
                        + m[dest][3] * lfo[1]
                };

                // Osc 1: pulse with width and phase modulation.
                let o1l_f =
                    (voice.hz * o1lbase * pitch_mod(D_PIT1).exp2()).clamp(MIN_FREQ, MAX_FREQ);
                let o1r_f =
                    (voice.hz * o1rbase * pitch_mod(D_PIT1).exp2()).clamp(MIN_FREQ, MAX_FREQ);
                let o1pw = (pw_base + fm(D_PW1)).clamp(PW_MIN, PW_MAX);
                let o1l_ph = voice.o1l_phase + o1lpo + phase_mod(D_PHS1);
                let o1r_ph = voice.o1r_phase + o1rpo + phase_mod(D_PHS1);
                let o1l_raw = if abs_frac(o1l_ph) < o1pw { 1.0 } else { -1.0 };
                let o1r_raw = if abs_frac(o1r_ph) < o1pw { 1.0 } else { -1.0 };

                // Sync send from osc 1.
                let rise_l = o1l_raw > voice.o1l_last;
                let rise_r = o1r_raw > voice.o1r_last;
                let fall_l = o1l_raw < voice.o1l_last;
                let fall_r = o1r_raw < voice.o1r_last;
                if (s.o1.sync_rise && rise_l) || (s.o1.sync_fall && fall_l) {
                    if s.o2.sync_hard {
                        voice.o2l_phase = o2lpo;
                        voice.counter2l = self.counter_max;
                    }
                    if s.o3.sync_hard {
                        voice.o3l_phase = o3lpo;
                        voice.counter3l = self.counter_max;
                    }
                    if s.o2.sync_reverse {
                        voice.inv2l = !voice.inv2l;
                        voice.counter2l = self.counter_max;
                    }
                    if s.o3.sync_reverse {
                        voice.inv3l = !voice.inv3l;
                        voice.counter3l = self.counter_max;
                    }
                }
                if (s.o1.sync_rise && rise_r) || (s.o1.sync_fall && fall_r) {
                    if s.o2.sync_hard {
                        voice.o2r_phase = o2rpo;
                        voice.counter2r = self.counter_max;
                    }
                    if s.o3.sync_hard {
                        voice.o3r_phase = o3rpo;
                        voice.counter3r = self.counter_max;
                    }
                    if s.o2.sync_reverse {
                        voice.inv2r = !voice.inv2r;
                        voice.counter2r = self.counter_max;
                    }
                    if s.o3.sync_reverse {
                        voice.inv3r = !voice.inv3r;
                        voice.counter3r = self.counter_max;
                    }
                }
                let prev_l = voice.o1l_last;
                let prev_r = voice.o1r_last;
                voice.o1l_last = o1l_raw;
                voice.o1r_last = o1r_raw;
                let o1l = if o1l_raw != prev_l { 0.0 } else { o1l_raw };
                let o1r = if o1r_raw != prev_r { 0.0 } else { o1r_raw };
                let mut o1l = o1l * o1lv * voice.velocity;
                let mut o1r = o1r * o1rv * voice.velocity;
                if m[D_VOL1] != [0.0; 4] {
                    o1l = modulate_vol(o1l, m[D_VOL1], env, lfo);
                    o1r = modulate_vol(o1r, m[D_VOL1], env, lfo);
                }
                voice.o1l_phase = abs_frac(voice.o1l_phase + o1l_f / rate);
                voice.o1r_phase = abs_frac(voice.o1r_phase + o1r_f / rate);

                // Osc 2.
                let o2l_f =
                    (voice.hz * o2lbase * pitch_mod(D_PIT2).exp2()).clamp(MIN_FREQ, MAX_FREQ);
                let o2r_f =
                    (voice.hz * o2rbase * pitch_mod(D_PIT2).exp2()).clamp(MIN_FREQ, MAX_FREQ);
                let o2l_ph = abs_frac(voice.o2l_phase + o2lpo + phase_mod(D_PHS2));
                let o2r_ph = abs_frac(voice.o2r_phase + o2rpo + phase_mod(D_PHS2));
                let mut o2l = 0.0;
                let mut o2r = 0.0;
                if o2l_ph != voice.ph2l_last {
                    let mut dt = (o2l_f / rate).abs().min(0.49);
                    if voice.counter2l > 0 {
                        dt /= voice.counter2l as f32;
                        voice.counter2l -= 1;
                    }
                    o2l = wave(s.o2.wave, o2l_ph, dt, &mut voice.rng);
                }
                if o2r_ph != voice.ph2r_last {
                    let mut dt = (o2r_f / rate).abs().min(0.49);
                    if voice.counter2r > 0 {
                        dt /= voice.counter2r as f32;
                        voice.counter2r -= 1;
                    }
                    o2r = wave(s.o2.wave, o2r_ph, dt, &mut voice.rng);
                }
                o2l *= o2lv * voice.velocity;
                o2r *= o2rv * voice.velocity;
                if m[D_VOL2] != [0.0; 4] {
                    o2l = modulate_vol(o2l, m[D_VOL2], env, lfo);
                    o2r = modulate_vol(o2r, m[D_VOL2], env, lfo);
                }
                if voice.inv2l {
                    o2l = -o2l;
                }
                if voice.inv2r {
                    o2r = -o2r;
                }
                voice.ph2l_last = o2l_ph;
                voice.ph2r_last = o2r_ph;
                voice.o2l_phase = abs_frac(voice.o2l_phase + o2l_f / rate);
                voice.o2r_phase = abs_frac(voice.o2r_phase + o2r_f / rate);

                // Osc 3.
                let o3l_f =
                    (voice.hz * o3base * pitch_mod(D_PIT3).exp2()).clamp(MIN_FREQ, MAX_FREQ);
                let o3r_f =
                    (voice.hz * o3base * pitch_mod(D_PIT3).exp2()).clamp(MIN_FREQ, MAX_FREQ);
                let mut o3l_ph = voice.o3l_phase + o3lpo + phase_mod(D_PHS3);
                let mut o3r_ph = voice.o3r_phase + o3rpo + phase_mod(D_PHS3);
                if s.o23_mod == 3 {
                    o3l_ph += o2l * 0.5;
                    o3r_ph += o2r * 0.5;
                }
                o3l_ph = abs_frac(o3l_ph);
                o3r_ph = abs_frac(o3r_ph);
                let (mut o3al, mut o3bl, mut o3ar, mut o3br) = (0.0, 0.0, 0.0, 0.0);
                if o3l_ph != voice.ph3l_last {
                    let mut dt = (o3l_f / rate).abs().min(0.49);
                    if voice.counter3l > 0 {
                        dt /= voice.counter3l as f32;
                        voice.counter3l -= 1;
                    }
                    o3al = wave(s.o3.wave1, o3l_ph, dt, &mut voice.rng);
                    o3bl = wave(s.o3.wave2, o3l_ph, dt, &mut voice.rng);
                }
                if o3r_ph != voice.ph3r_last {
                    let mut dt = (o3r_f / rate).abs().min(0.49);
                    if voice.counter3r > 0 {
                        dt /= voice.counter3r as f32;
                        voice.counter3r -= 1;
                    }
                    o3ar = wave(s.o3.wave1, o3r_ph, dt, &mut voice.rng);
                    o3br = wave(s.o3.wave2, o3r_ph, dt, &mut voice.rng);
                }
                let sub = (sub_base
                    + m[D_SUB3][0] * env[0]
                    + m[D_SUB3][1] * env[1]
                    + 0.5 * (m[D_SUB3][2] * lfo[0] + m[D_SUB3][3] * lfo[1]))
                    .clamp(0.0, 1.0);
                let mut o3l = o3al + (o3bl - o3al) * sub;
                let mut o3r = o3ar + (o3br - o3ar) * sub;
                o3l *= o3lv * voice.velocity;
                o3r *= o3rv * voice.velocity;
                if m[D_VOL3] != [0.0; 4] {
                    o3l = modulate_vol(o3l, m[D_VOL3], env, lfo);
                    o3r = modulate_vol(o3r, m[D_VOL3], env, lfo);
                }
                if s.o23_mod == 1 {
                    o3l = (o3l * (1.0 + o2l).max(0.0)).clamp(-MOD_CLIP, MOD_CLIP);
                    o3r = (o3r * (1.0 + o2r).max(0.0)).clamp(-MOD_CLIP, MOD_CLIP);
                }
                if voice.inv3l {
                    o3l = -o3l;
                }
                if voice.inv3r {
                    o3r = -o3r;
                }
                voice.ph3l_last = o3l_ph;
                voice.ph3r_last = o3r_ph;
                let mut o3l_step = o3l_f / rate;
                let mut o3r_step = o3r_f / rate;
                if s.o23_mod == 2 {
                    o3l_step += o2l * self.fm_correction;
                    o3r_step += o2r * self.fm_correction;
                }
                voice.o3l_phase = abs_frac(voice.o3l_phase + o3l_step);
                voice.o3r_phase = abs_frac(voice.o3r_phase + o3r_step);

                let l_raw = o1l + o3l + if s.o23_mod == 0 { o2l } else { 0.0 };
                let r_raw = o1r + o3r + if s.o23_mod == 0 { o2r } else { 0.0 };
                let l_out = l_raw + (voice.l_last - l_raw) * self.integrator;
                let r_out = r_raw + (voice.r_last - r_raw) * self.integrator;
                voice.l_last = l_raw;
                voice.r_last = r_raw;
                left += l_out;
                right += r_out;

                if voice.env_phase[0] >= 5.0 && voice.env_phase[1] >= 5.0 {
                    voice.active = false;
                }
            }
            let g = self.gain;
            l[sample] = (left * g).clamp(-8.0, 8.0);
            r[sample] = (right * g).clamp(-8.0, 8.0);
        }
        self.rng = self.rng.wrapping_add(1);
    }
}

fn modulate_vol(car: f32, m: [f32; 4], env: [f32; 2], lfo: [f32; 2]) -> f32 {
    let mut out = car;
    if m[0] > 0.0 {
        out *= 1.0 - m[0] + m[0] * env[0];
    } else if m[0] < 0.0 {
        out *= 1.0 + m[0] * env[0];
    }
    if m[1] > 0.0 {
        out *= 1.0 - m[1] + m[1] * env[1];
    } else if m[1] < 0.0 {
        out *= 1.0 + m[1] * env[1];
    }
    if m[2] != 0.0 {
        out *= 1.0 + m[2] * lfo[0];
    }
    if m[3] != 0.0 {
        out *= 1.0 + m[3] * lfo[1];
    }
    out.clamp(-MOD_CLIP, MOD_CLIP)
}

fn wave(kind: usize, ph: f32, dt: f32, rng: &mut u32) -> f32 {
    let t = abs_frac(ph);
    match kind {
        0 => (t * std::f32::consts::TAU).sin(),
        1 => tri(t),
        2 => saw_bl(t, dt),
        3 => -saw_bl(t, dt),
        4 => square_bl(t, dt),
        5 => moog_saw(t) + poly_blep(abs_frac(t + 0.5), dt),
        6 => soft_square(t),
        7 => ((t * std::f32::consts::TAU).sin()).abs(),
        8 => exp_wave(t),
        9 => {
            *rng = rng.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (*rng >> 8) as f32 / 8_388_608.0 - 1.0
        }
        10 => tri(t),
        11 => -1.0 + t * 2.0,
        12 => 1.0 - t * 2.0,
        13 => {
            if t > 0.5 {
                -1.0
            } else {
                1.0
            }
        }
        14 => moog_saw(t),
        _ => 0.0,
    }
}

fn poly_blep(t: f32, dt: f32) -> f32 {
    if dt <= 0.0 {
        return 0.0;
    }
    if t < dt {
        let x = t / dt;
        x + x - x * x - 1.0
    } else if t > 1.0 - dt {
        let x = (t - 1.0) / dt;
        x * x + x + x + 1.0
    } else {
        0.0
    }
}

fn saw_bl(t: f32, dt: f32) -> f32 {
    -1.0 + t * 2.0 - poly_blep(t, dt)
}

fn square_bl(t: f32, dt: f32) -> f32 {
    let naive = if t > 0.5 { -1.0 } else { 1.0 };
    naive + poly_blep(t, dt) - poly_blep(abs_frac(t + 0.5), dt)
}

fn tri(t: f32) -> f32 {
    if t <= 0.25 {
        t * 4.0
    } else if t <= 0.75 {
        2.0 - t * 4.0
    } else {
        t * 4.0 - 4.0
    }
}

fn moog_saw(t: f32) -> f32 {
    if t < 0.5 {
        -1.0 + t * 4.0
    } else {
        1.0 - 2.0 * t
    }
}

fn soft_square(t: f32) -> f32 {
    if t < 0.1 {
        ((t * 5.0 + 0.75) * std::f32::consts::TAU).sin()
    } else if t < 0.5 {
        1.0
    } else if t < 0.6 {
        ((t * 5.0 + 0.75) * std::f32::consts::TAU).sin()
    } else {
        -1.0
    }
}

fn exp_wave(t: f32) -> f32 {
    let t = if t > 0.5 { 1.0 - t } else { t };
    -1.0 + 8.0 * t * t
}

fn left_ch(vol: f32, pan: f32) -> f32 {
    (if pan <= 0.0 { 1.0 } else { 1.0 - pan / 100.0 }) * vol / 100.0
}

fn right_ch(vol: f32, pan: f32) -> f32 {
    (if pan >= 0.0 { 1.0 } else { 1.0 + pan / 100.0 }) * vol / 100.0
}

fn abs_frac(x: f32) -> f32 {
    let f = x.fract();
    if f < 0.0 { f + 1.0 } else { f }
}

fn frac(x: f32) -> f32 {
    x - x.floor()
}

fn time_inc(ms: f32, rate: f32) -> f32 {
    if ms <= 0.0 {
        1.0
    } else {
        (1.0 / ((ms * 0.001) * rate)).min(1.0)
    }
}

fn calc_slope(s: f32, exp: f32) -> f32 {
    if s == 0.0 || exp == 1.0 {
        s
    } else {
        s.powf(exp)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(settings: &Settings, seconds: f32) -> (Vec<f32>, Vec<f32>) {
        let mut e = Engine::new(48_000.0);
        e.settings = *settings;
        e.note_on(60, 1.0);
        let n = (48_000.0 * seconds) as usize;
        let mut l = vec![0.0; n];
        let mut r = vec![0.0; n];
        e.process(&mut l, &mut r);
        (l, r)
    }

    #[test]
    fn default_patch_makes_sound_and_stays_finite() {
        let (l, r) = render(&Settings::default(), 1.0);
        assert!(l.iter().chain(&r).all(|v| v.is_finite() && v.abs() < 8.0));
        let rms = (l.iter().map(|v| v * v).sum::<f32>() / l.len() as f32).sqrt();
        assert!(rms > 1e-3, "default patch should sound, rms {rms}");
    }

    #[test]
    fn release_ends_the_voice() {
        let mut e = Engine::new(48_000.0);
        let mut s = Settings::default();
        s.env[0].rel = 30.0;
        s.env[1].rel = 30.0;
        e.settings = s;
        e.note_on(60, 1.0);
        let mut l = vec![0.0; 2048];
        let mut r = vec![0.0; 2048];
        e.process(&mut l, &mut r);
        e.note_off(60);
        let mut l = vec![0.0; 96_000];
        let mut r = vec![0.0; 96_000];
        e.process(&mut l, &mut r);
        assert!(
            e.voices.iter().all(|v| !v.active),
            "release should free the voice"
        );
    }

    #[test]
    fn matrix_pitch_modulation_changes_the_pitch() {
        let mut base = Settings::default();
        base.o2.vol = 0.0;
        base.o3.vol = 0.0;
        base.o1.vol = 100.0;
        base.o1.pw = 50.0;
        base.env[0].att = 0.0;
        base.env[0].dec = 0.0;
        base.env[0].sus = 1.0;
        let flat = render(&base, 0.25).0;
        let mut modded = base;
        modded.matrix[D_PIT1][0] = 1.0;
        modded.env[0].pre = 0.0;
        modded.env[0].att = 100.0;
        let pitched = render(&modded, 0.25).0;
        let zero_cross = |x: &[f32]| x.windows(2).filter(|w| w[0] <= 0.0 && w[1] > 0.0).count();
        assert_ne!(
            zero_cross(&flat),
            zero_cross(&pitched),
            "pitch modulation should alter the cycle count"
        );
    }

    #[test]
    fn all_waveforms_are_finite() {
        for w in 0..WAVES.len() {
            let mut s = Settings::default();
            s.o2.vol = 100.0;
            s.o2.wave = w;
            s.o1.vol = 0.0;
            s.o3.vol = 0.0;
            let (l, r) = render(&s, 0.2);
            assert!(
                l.iter().chain(&r).all(|v| v.is_finite() && v.abs() < 8.0),
                "wave {w} is not finite"
            );
        }
    }

    #[test]
    fn hard_sync_resets_osc2() {
        let mut s = Settings::default();
        s.o1.vol = 0.0;
        s.o2.vol = 100.0;
        s.o3.vol = 0.0;
        s.o1.sync_rise = true;
        s.o2.sync_hard = true;
        s.o1.coarse = 12.0;
        s.o2.wave = 2;
        s.o2.coarse = 7.0;
        let (l, _) = render(&s, 0.3);
        assert!(l.iter().all(|v| v.is_finite()));
        // Without sync the waveform is periodic; with sync it is forced to restart on osc1 edges.
        let mut t = s;
        t.o1.sync_rise = false;
        let (l2, _) = render(&t, 0.3);
        let diff = l.iter().zip(&l2).map(|(a, b)| (a - b).abs()).sum::<f32>();
        assert!(
            diff > 1.0,
            "sync should change the output, diff {diff}, first {}",
            l.iter().map(|v| v.abs()).sum::<f32>()
        );
    }

    #[test]
    fn sub_mix_crossfades_the_two_osc3_waves() {
        let mut s = Settings::default();
        s.o1.vol = 0.0;
        s.o2.vol = 0.0;
        s.o3.vol = 100.0;
        s.o3.wave1 = 0;
        s.o3.wave2 = 4;
        s.o3.sub = -100.0;
        let a = render(&s, 0.2).0;
        s.o3.sub = 100.0;
        let b = render(&s, 0.2).0;
        let diff = a.iter().zip(&b).map(|(x, y)| (x - y).abs()).sum::<f32>();
        assert!(diff > 10.0, "sub mix should select a different wave");
    }
}
