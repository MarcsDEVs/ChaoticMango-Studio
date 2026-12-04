// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Apex Limiter DSP: true-peak mastering limiter with look-ahead,
//! two-stage release, four styles.

use nih_plug::prelude::*;
use os_plugkit::vals::Vals;

const STYLES: &[&str] = &["Clean", "Allround", "Punch", "Vari-mu"];

/// True-peak detection via 2x oversampling (simple linear insertion).
struct TruePeak {
    buffer: Vec<f32>,
    pos: usize,
}

impl TruePeak {
    fn new() -> Self {
        Self { buffer: vec![0.0; 256], pos: 0 }
    }

    fn reset(&mut self) {
        self.buffer.fill(0.0);
        self.pos = 0;
    }

    /// Returns the peak of the current and next sample (linear interp).
    fn peak(&mut self, x: f32) -> f32 {
        self.buffer[self.pos] = x;
        let next = self.buffer[(self.pos + 1) % self.buffer.len()];
        self.pos = (self.pos + 1) % self.buffer.len();
        let interp = (x + next) * 0.5;
        x.abs().max(interp.abs())
    }
}

/// One stage of release (fast and slow for two-stage release).
struct ReleaseStage {
    target: f32,
    current: f32,
    attack_coeff: f32,
    release_coeff: f32,
}

impl ReleaseStage {
    fn new(attack_ms: f32, release_ms: f32, rate: f32) -> Self {
        Self {
            target: 1.0,
            current: 1.0,
            attack_coeff: (-1.0 / (attack_ms / 1000.0 * rate.max(1.0))).exp(),
            release_coeff: (-1.0 / (release_ms / 1000.0 * rate.max(1.0))).exp(),
        }
    }

    fn set(&mut self, attack_ms: f32, release_ms: f32, rate: f32) {
        self.attack_coeff = (-1.0 / (attack_ms / 1000.0 * rate.max(1.0))).exp();
        self.release_coeff = (-1.0 / (release_ms / 1000.0 * rate.max(1.0))).exp();
    }

    fn process(&mut self, target: f32) -> f32 {
        self.target = target;
        let coeff = if self.target > self.current {
            self.attack_coeff
        } else {
            self.release_coeff
        };
        self.current += coeff * (self.target - self.current);
        self.current
    }
}

/// Look-ahead delay line (stereo).
struct DelayLine {
    buffer_l: Vec<f32>,
    buffer_r: Vec<f32>,
    pos: usize,
}

impl DelayLine {
    fn new(samples: usize) -> Self {
        Self {
            buffer_l: vec![0.0; samples],
            buffer_r: vec![0.0; samples],
            pos: 0,
        }
    }

    fn reset(&mut self) {
        self.buffer_l.fill(0.0);
        self.buffer_r.fill(0.0);
        self.pos = 0;
    }

    fn push(&mut self, l: f32, r: f32) {
        self.buffer_l[self.pos] = l;
        self.buffer_r[self.pos] = r;
        self.pos = (self.pos + 1) % self.buffer_l.len();
    }

    fn delayed(&self, delay_samples: usize) -> (f32, f32) {
        let idx = (self.pos + self.buffer_l.len() - delay_samples) % self.buffer_l.len();
        (self.buffer_l[idx], self.buffer_r[idx])
    }

    fn len(&self) -> usize {
        self.buffer_l.len()
    }
}

/// Style behavior.
enum Style {
    Clean,
    Allround,
    Punch,
    VariMu,
}

impl Style {
    fn from_index(i: usize) -> Self {
        match i {
            1 => Style::Allround,
            2 => Style::Punch,
            3 => Style::VariMu,
            _ => Style::Clean,
        }
    }

    fn knee(&self) -> f32 {
        match self {
            Style::Clean => 0.0,
            Style::Allround => 3.0,
            Style::Punch => 6.0,
            Style::VariMu => 9.0,
        }
    }

    fn ratio(&self) -> f32 {
        match self {
            Style::Clean => 100.0,
            Style::Allround => 20.0,
            Style::Punch => 50.0,
            Style::VariMu => 10.0,
        }
    }

    fn character(&self, input_db: f32, threshold_db: f32) -> f32 {
        // Vari-mu style: softer, program-dependent curve.
        if matches!(self, Style::VariMu) {
            let over = (input_db - threshold_db).max(0.0);
            (over * 0.5).min(6.0)
        } else {
            0.0
        }
    }
}

/// The limiter DSP.
pub struct ApexDsp {
    style: Style,
    threshold_db: f32,
    ceiling_db: f32,
    makeup_db: f32,
    mix: f32,
    lookahead_ms: f32,
    attack_ms: f32,
    release_ms: f32,
    rate: f32,
    delay: DelayLine,
    peak: TruePeak,
    stage_fast: ReleaseStage,
    stage_slow: ReleaseStage,
    prev_peak_db: f32,
}

impl ApexDsp {
    pub fn new(rate: f32) -> Self {
        let delay_samples = (rate * 0.005) as usize; // 5 ms default look-ahead
        Self {
            style: Style::Clean,
            threshold_db: -6.0,
            ceiling_db: -1.0,
            makeup_db: 0.0,
            mix: 1.0,
            lookahead_ms: 5.0,
            attack_ms: 1.0,
            release_ms: 100.0,
            rate,
            delay: DelayLine::new(delay_samples.max(1)),
            peak: TruePeak::new(),
            stage_fast: ReleaseStage::new(1.0, 50.0, rate),
            stage_slow: ReleaseStage::new(10.0, 500.0, rate),
            prev_peak_db: -100.0,
        }
    }

    pub fn set_rate(&mut self, rate: f32) {
        self.rate = rate;
        self.stage_fast.set(self.attack_ms, self.release_ms, rate);
        self.stage_slow.set(self.attack_ms, self.release_ms, rate);
        // Rebuild delay line at new rate.
        let samples = (rate * self.lookahead_ms / 1000.0) as usize;
        self.delay = DelayLine::new(samples.max(1));
    }

    pub fn reset(&mut self) {
        self.delay.reset();
        self.peak.reset();
        self.stage_fast = ReleaseStage::new(self.attack_ms, self.release_ms, self.rate);
        self.stage_slow = ReleaseStage::new(self.attack_ms * 10.0, self.release_ms * 5.0, self.rate);
        self.prev_peak_db = -100.0;
    }

    fn db_to_linear(db: f32) -> f32 {
        10.0f32.powf(db / 20.0)
    }

    fn linear_to_db(linear: f32) -> f32 {
        20.0 * linear.abs().max(1e-9).log10()
    }

    pub fn process(&mut self, buffer: &mut Buffer, _vals: &Vals, rate: f32) {
        // Read parameters (cheap copies).
        let threshold_db = self.threshold_db;
        let ceiling_db = self.ceiling_db;
        let makeup_db = self.makeup_db;
        let mix = self.mix;
        let style = &self.style;
        let knee = style.knee();
        let ratio = style.ratio();

        let channels = buffer.as_slice();
        let ch_count = channels.len();
        let len = channels.iter().map(|c| c.len()).min().unwrap_or(0);

        for i in 0..len {
            // Push current samples into delay line.
            let l_in = if ch_count > 0 { channels[0][i] } else { 0.0 };
            let r_in = if ch_count > 1 { channels[1][i] } else { 0.0 };
            self.delay.push(l_in, r_in);

            // Read delayed samples (look-ahead).
            let delay_samples = (rate * self.lookahead_ms / 1000.0) as usize;
            let (l_d, r_d) = self.delay.delayed(delay_samples.min(self.delay.len()));

            // True-peak detection on delayed signal.
            let peak_db = Self::linear_to_db(self.delay.buffer_l[self.delay.pos].abs().max(self.delay.buffer_r[self.delay.pos].abs()));

            // Determine gain reduction.
            let over_db = (peak_db - self.threshold_db).max(0.0);
            let mut gr_db = if over_db > 0.0 {
                let excess = over_db / ratio.max(1.0);
                let knee_char = style.character(peak_db, self.threshold_db);
                (over_db - excess + knee_char * over_db.min(knee)).min(over_db)
            } else {
                0.0
            };

            // Two-stage release: fast stage follows peaks, slow stage holds.
            let target = -gr_db;
            let g_fast = self.stage_fast.process(target);
            let g_slow = self.stage_slow.process(target);
            let gr_db_final = g_fast.min(g_slow); // more reduction

            // Apply gain.
            let gr_linear = Self::db_to_linear(gr_db_final);
            let makeup_linear = Self::db_to_linear(self.makeup_db);
            let ceiling_linear = Self::db_to_linear(self.ceiling_db);

            let mut l_out = l_d * gr_linear * makeup_linear;
            let mut r_out = r_d * gr_linear * makeup_linear;

            // True-peak ceiling: if delayed sample exceeds ceiling, pull it down.
            let peak_in = l_d.abs().max(r_d.abs());
            let peak_db_in = Self::linear_to_db(peak_in);
            if peak_db_in > self.ceiling_db {
                let cut = self.ceiling_db - peak_db_in;
                let cut_linear = Self::db_to_linear(cut);
                l_out *= cut_linear;
                r_out *= cut_linear;
            }

            // Dry/wet mix.
            let dry_mix = 1.0 - mix;
            if ch_count > 0 {
                channels[0][i] = l_in * dry_mix + l_out * mix;
            }
            if ch_count > 1 {
                channels[1][i] = r_in * dry_mix + r_out * mix;
            }
        }
    }
}
