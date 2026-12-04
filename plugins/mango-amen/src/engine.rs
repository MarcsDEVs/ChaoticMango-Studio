// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Mango Amen's audio engine: sample slices, a 32-step pattern and the AMEN/BREAK performance stages. This is an
//! independent implementation written from the behaviour study in docs/AMENBREAK_STUDY.md; no proprietary code or
//! samples are used.

use std::sync::Arc;

use os_engine::sample::Sample;

pub const STEPS: usize = 32;
pub const MAX_SLICES: usize = 32;

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct Step {
    pub on: bool,
    pub slice: u8,
    pub pitch: i8,
    pub reverse: bool,
}

impl Default for Step {
    fn default() -> Self {
        Self {
            on: false,
            slice: 0,
            pitch: 0,
            reverse: false,
        }
    }
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Pattern {
    pub steps: [Step; STEPS],
}

impl Default for Pattern {
    fn default() -> Self {
        let mut p = Pattern {
            steps: [Step::default(); STEPS],
        };
        for i in (0..STEPS).step_by(4) {
            p.steps[i] = Step {
                on: true,
                slice: (i % 16) as u8,
                ..Step::default()
            };
        }
        p
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Values {
    pub amen: f32,
    pub break_: f32,
    pub pitch: f32,
    pub stutter: f32,
}

impl Default for Values {
    fn default() -> Self {
        Self {
            amen: 0.0,
            break_: 0.0,
            pitch: 0.0,
            stutter: 0.0,
        }
    }
}

struct Voice {
    start: usize,
    end: usize,
    pos: f64,
    speed: f64,
    gain: f32,
    reverse: bool,
    repeats: u32,
    repeat_left: u32,
    tape: f32,
    hold: usize,
    hold_value: (f32, f32),
    age: usize,
    filter_l: f32,
    filter_r: f32,
}

pub struct Engine {
    rate: f64,
    sample: Option<Arc<Sample>>,
    slices: Arc<Vec<(usize, usize)>>,
    pub pattern: Pattern,
    phase: f64,
    step: usize,
    voices: Vec<Voice>,
    rng: u32,
    lowpass_l: f32,
    lowpass_r: f32,
    pub loaded_path: String,
    pub mode: u8,
    pub slice_count: u32,
}

impl Engine {
    pub fn new(rate: f64) -> Self {
        Self {
            rate,
            sample: None,
            slices: Arc::new(Vec::new()),
            pattern: Pattern::default(),
            phase: 0.0,
            step: 0,
            voices: Vec::with_capacity(32),
            rng: 0x9e3779b9,
            lowpass_l: 0.0,
            lowpass_r: 0.0,
            loaded_path: String::new(),
            mode: 0,
            slice_count: 16,
        }
    }

    pub fn load(&mut self, path: &str, mode: u8, count: u32) -> Result<(), String> {
        let sample = os_engine::sample::load_shared(std::path::Path::new(path))
            .map_err(|e| format!("{path}: {e}"))?;
        self.sample = Some(sample);
        self.loaded_path = path.to_string();
        self.mode = mode;
        self.slice_count = count.clamp(2, MAX_SLICES as u32);
        self.make_slices();
        Ok(())
    }

    pub fn clear(&mut self) {
        self.sample = None;
        self.slices = Arc::new(Vec::new());
        self.loaded_path.clear();
    }

    fn make_slices(&mut self) {
        if let Some(sample) = self.sample.clone() {
            self.slices = Arc::new(Self::slices_for(&sample, self.mode, self.slice_count));
        }
    }

    /// The slice bounds for a sample: transient starts in Auto mode, equal divisions otherwise.
    pub fn slices_for(sample: &Sample, mode: u8, count: u32) -> Vec<(usize, usize)> {
        let count = count.clamp(2, MAX_SLICES as u32) as usize;
        let mut starts = if mode == 0 {
            let mut d = os_dsp::transients::detect(
                &sample.left,
                &sample.right,
                sample.rate,
                os_dsp::transients::AUTO_DB[1],
            );
            os_dsp::transients::zero_cross(&mut d, &sample.left, &sample.right, sample.rate);
            d
        } else {
            (0..count).map(|i| i * sample.frames() / count).collect()
        };
        if starts.len() < 2 {
            starts = (0..count).map(|i| i * sample.frames() / count).collect();
        }
        starts.sort_unstable();
        starts.dedup();
        starts.truncate(MAX_SLICES);
        let mut slices = Vec::with_capacity(starts.len());
        for i in 0..starts.len() {
            let end = starts.get(i + 1).copied().unwrap_or(sample.frames());
            if end > starts[i] {
                slices.push((starts[i], end));
            }
        }
        slices
    }

    /// Picks up the editor's sample/pattern when it changed. `seen` is the version this engine last copied.
    pub fn load_shared(&mut self, shared: &crate::Shared, seen: &mut u64) {
        let version = shared.version.load(std::sync::atomic::Ordering::Acquire);
        if version == *seen {
            return;
        }
        let Ok(sample) = shared.sample.try_lock() else {
            return;
        };
        let Ok(slices) = shared.slices.try_lock() else {
            return;
        };
        let Ok(pattern) = shared.pattern.try_lock() else {
            return;
        };
        self.sample = sample.clone();
        self.slices = slices.clone();
        self.pattern = pattern.clone();
        *seen = version;
    }

    pub fn reset(&mut self) {
        self.phase = 0.0;
        self.step = 0;
        self.voices.clear();
    }

    /// The step the audio thread most recently started, for the editor's playhead.
    pub fn playing_step(&self) -> usize {
        (self.step + STEPS - 1) % STEPS
    }

    fn rand(&mut self) -> f32 {
        self.rng = self.rng.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.rng >> 8) as f32 / 16_777_216.0
    }

    pub fn process(&mut self, left: &mut [f32], right: &mut [f32], tempo: f64, v: Values) {
        let n = left.len().min(right.len());
        left[..n].fill(0.0);
        right[..n].fill(0.0);
        if self.slices.is_empty() {
            return;
        }
        let step_frames = self.rate * 60.0 / tempo.max(20.0) * 0.5;
        self.phase -= n as f64;
        while self.phase <= 0.0 {
            self.phase += step_frames;
            let s = self.pattern.steps[self.step % STEPS];
            self.step = (self.step + 1) % STEPS;
            if s.on && self.rand() < (0.55 + 0.45 * v.amen) {
                self.trigger(s, v, step_frames as usize);
            }
        }
        self.render(left, right, n, v);
        // Break low-pass/tunnel: the BREAK macro opens a darker filter.
        let cutoff = 12_000.0 * (1.0 - 0.88 * v.break_).powi(2) + 180.0;
        let a = 1.0 - (-2.0 * std::f64::consts::PI * f64::from(cutoff) / self.rate).exp() as f32;
        let a = a.clamp(0.001, 0.999);
        for i in 0..n {
            self.lowpass_l += a * (left[i] - self.lowpass_l);
            self.lowpass_r += a * (right[i] - self.lowpass_r);
            left[i] = self.lowpass_l.tanh();
            right[i] = self.lowpass_r.tanh();
        }
    }

    fn trigger(&mut self, s: Step, v: Values, step_frames: usize) {
        let Some(sample) = self.sample.clone() else {
            return;
        };
        let idx = if self.rand() < v.amen * 0.65 {
            (s.slice as usize + 1 + (self.rand() * self.slices.len() as f32) as usize)
                % self.slices.len()
        } else {
            s.slice as usize % self.slices.len()
        };
        let (start, end) = self.slices[idx];
        if self.voices.len() >= 32 {
            self.voices.remove(0);
        }
        let pitch = 2f64.powf((f64::from(s.pitch) + f64::from(v.pitch)) / 12.0);
        let repeats = if v.stutter > 0.05 && self.rand() < v.stutter * 0.65 {
            2 + (self.rand() * 4.0) as u32
        } else {
            1
        };
        let reverse = s.reverse || (v.break_ > 0.05 && self.rand() < v.break_ * 0.45);
        let gain = (1.0 - 0.7 * v.break_).clamp(0.2, 1.0);
        self.voices.push(Voice {
            start,
            end,
            pos: if reverse {
                (end - start - 1) as f64
            } else {
                0.0
            },
            speed: f64::from(sample.rate) / self.rate * pitch,
            gain,
            reverse,
            repeats,
            repeat_left: repeats,
            tape: 1.0,
            hold: 0,
            hold_value: (0.0, 0.0),
            age: 0,
            filter_l: 0.0,
            filter_r: 0.0,
        });
        let _ = step_frames;
    }

    fn render(&mut self, left: &mut [f32], right: &mut [f32], n: usize, v: Values) {
        let Some(sample) = self.sample.clone() else {
            return;
        };
        for i in 0..n {
            let (mut l, mut r) = (0.0f32, 0.0f32);
            for voice in &mut self.voices {
                let span = voice.end.saturating_sub(voice.start);
                if span == 0 || voice.repeat_left == 0 {
                    continue;
                }
                let p = if voice.reverse {
                    (voice.end as f64 - 1.0 - voice.pos)
                        .clamp(voice.start as f64, voice.end.saturating_sub(1) as f64)
                        as usize
                } else {
                    (voice.start as f64 + voice.pos)
                        .clamp(voice.start as f64, voice.end.saturating_sub(1) as f64)
                        as usize
                };
                let (sl, sr) = (sample.left[p], sample.right[p]);
                // Decimation: hold the sample for a few frames as BREAK rises.
                voice.hold += 1;
                if voice.hold >= 1 + (v.break_ * 7.0) as usize {
                    voice.hold = 0;
                    voice.hold_value = (sl, sr);
                }
                let (sl, sr) = voice.hold_value;
                let env = 1.0 - (voice.age as f32 / span as f32).clamp(0.0, 1.0);
                let (fl, fr) = (
                    voice.filter_l + 0.35 * (sl - voice.filter_l),
                    voice.filter_r + 0.35 * (sr - voice.filter_r),
                );
                voice.filter_l = fl;
                voice.filter_r = fr;
                l += fl * voice.gain * env;
                r += fr * voice.gain * env;
                voice.pos += voice.speed
                    * if v.break_ > 0.5 {
                        f64::from(voice.tape)
                    } else {
                        1.0
                    };
                voice.age += 1;
                if v.break_ > 0.7 && voice.age % 64 == 0 {
                    voice.tape = (voice.tape - 0.08).max(0.15);
                }
                if voice.pos >= span as f64 {
                    voice.repeat_left -= 1;
                    voice.pos = 0.0;
                    voice.age = 0;
                    voice.tape = 1.0;
                }
            }
            left[i] = l;
            right[i] = r;
        }
        self.voices.retain(|v| v.repeat_left > 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_slicing_covers_the_sample() {
        let sample = Sample {
            rate: 48_000,
            left: vec![0.0; 4800],
            right: vec![0.0; 4800],
        };
        let slices = Engine::slices_for(&sample, 1, 4);
        assert_eq!(slices.len(), 4);
        assert_eq!(slices[0].0, 0);
        assert_eq!(slices[3].1, 4800);
        assert!(slices.windows(2).all(|w| w[0].1 == w[1].0));
    }

    #[test]
    fn the_default_pattern_has_four_on_the_floor() {
        let p = Pattern::default();
        assert!(p.steps[0].on && p.steps[4].on && p.steps[8].on && p.steps[12].on);
        assert!(!p.steps[1].on);
    }
}
