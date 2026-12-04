// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Facet EQ parameters: 8 bands, each with type/frequency/gain/Q and optional dynamics.

use std::collections::BTreeMap;
use std::sync::Arc;

use nih_plug::prelude::*;
use os_plugkit::live::LiveEdits;

use crate::dsp::BANDS;

/// Filter type per band.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Enum)]
pub enum BandType {
    Bell = 0,
    LowShelf = 1,
    HighShelf = 2,
    LowCut6 = 3,
    LowCut12 = 4,
    LowCut24 = 5,
    LowCut48 = 6,
    LowCut96 = 7,
    HighCut6 = 8,
    HighCut12 = 9,
    HighCut24 = 10,
    HighCut48 = 11,
    HighCut96 = 12,
    Notch = 13,
    BandPass = 14,
    Tilt = 15,
}

/// Phase mode for the whole EQ.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Enum)]
pub enum PhaseMode {
    ZeroLatency = 0,
    NaturalPhase = 1,
    LinearPhase = 2,
}

/// Dynamics detector source.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Enum)]
pub enum DetectSource {
    Input = 0,
    Sidechain = 1,
}

pub struct FacetParams {
    pub phase_mode: IntParam,

    pub band_type: [IntParam; BANDS],
    pub frequency: [FloatParam; BANDS],
    pub gain: [FloatParam; BANDS],
    pub q: [FloatParam; BANDS],

    pub dynamics_on: [BoolParam; BANDS],
    pub threshold: [FloatParam; BANDS],
    pub range: [FloatParam; BANDS],
    pub attack: [FloatParam; BANDS],
    pub release: [FloatParam; BANDS],
    pub detector: [IntParam; BANDS],

    pub live: Arc<LiveEdits>,
}

impl FacetParams {
    fn band_id(i: usize, kind: &str) -> String {
        format!("band{} {}", i + 1, kind)
    }
}

impl Default for FacetParams {
    fn default() -> Self {
        let mut band_type: [IntParam; BANDS] = std::array::from_fn(|_| {
            IntParam::new("band1 type", 0, IntRange::Linear { min: 0, max: 15 })
        });
        let mut frequency: [FloatParam; BANDS] = std::array::from_fn(|_| {
            FloatParam::new(
                "band1 freq",
                1000.0,
                FloatRange::Skewed {
                    min: 20.0,
                    max: 20_000.0,
                    factor: 0.5,
                },
            )
        });
        let mut gain: [FloatParam; BANDS] = std::array::from_fn(|_| {
            FloatParam::new("band1 gain", 0.0, FloatRange::Linear { min: -24.0, max: 24.0 })
        });
        let mut q: [FloatParam; BANDS] = std::array::from_fn(|_| {
            FloatParam::new("band1 Q", 1.0, FloatRange::Linear { min: 0.1, max: 10.0 })
        });
        let mut dynamics_on: [BoolParam; BANDS] =
            std::array::from_fn(|_| BoolParam::new("band1 dyn", false));
        let mut threshold: [FloatParam; BANDS] = std::array::from_fn(|_| {
            FloatParam::new("band1 thresh", 0.0, FloatRange::Linear { min: -60.0, max: 0.0 })
        });
        let mut range: [FloatParam; BANDS] = std::array::from_fn(|_| {
            FloatParam::new("band1 range", 0.0, FloatRange::Linear { min: -24.0, max: 24.0 })
        });
        let mut attack: [FloatParam; BANDS] = std::array::from_fn(|_| {
            FloatParam::new("band1 attack", 10.0, FloatRange::Linear { min: 0.1, max: 1000.0 })
        });
        let mut release: [FloatParam; BANDS] = std::array::from_fn(|_| {
            FloatParam::new("band1 release", 100.0, FloatRange::Linear { min: 1.0, max: 2000.0 })
        });
        let mut detector: [IntParam; BANDS] = std::array::from_fn(|_| {
            IntParam::new("band1 detect", 0, IntRange::Linear { min: 0, max: 1 })
        });

        // Override each param's name with its band number.
        for i in 0..BANDS {
            let pre = FacetParams::band_id(i, "type");
            band_type[i] = IntParam::new(pre, 0, IntRange::Linear { min: 0, max: 15 });
            let pre = FacetParams::band_id(i, "freq");
            frequency[i] = FloatParam::new(
                pre,
                1000.0 * (i as f32 + 1.0),
                FloatRange::Skewed {
                    min: 20.0,
                    max: 20_000.0,
                    factor: 0.5,
                },
            );
            let pre = FacetParams::band_id(i, "gain");
            gain[i] = FloatParam::new(pre, 0.0, FloatRange::Linear { min: -24.0, max: 24.0 });
            let pre = FacetParams::band_id(i, "q");
            q[i] = FloatParam::new(pre, 1.0, FloatRange::Linear { min: 0.1, max: 10.0 });
            let pre = FacetParams::band_id(i, "dyn");
            dynamics_on[i] = BoolParam::new(pre, false);
            let pre = FacetParams::band_id(i, "thresh");
            threshold[i] =
                FloatParam::new(pre, 0.0, FloatRange::Linear { min: -60.0, max: 0.0 });
            let pre = FacetParams::band_id(i, "range");
            range[i] =
                FloatParam::new(pre, 0.0, FloatRange::Linear { min: -24.0, max: 24.0 });
            let pre = FacetParams::band_id(i, "attack");
            attack[i] =
                FloatParam::new(pre, 10.0, FloatRange::Linear { min: 0.1, max: 1000.0 });
            let pre = FacetParams::band_id(i, "release");
            release[i] =
                FloatParam::new(pre, 100.0, FloatRange::Linear { min: 1.0, max: 2000.0 });
            let pre = FacetParams::band_id(i, "detect");
            detector[i] = IntParam::new(pre, 0, IntRange::Linear { min: 0, max: 1 });
        }

        Self {
            phase_mode: IntParam::new("phase mode", 0, IntRange::Linear { min: 0, max: 2 }),
            band_type,
            frequency,
            gain,
            q,
            dynamics_on,
            threshold,
            range,
            attack,
            release,
            detector,
            live: Arc::default(),
        }
    }
}

unsafe impl Params for FacetParams {
    fn param_map(&self) -> Vec<(String, ParamPtr, String)> {
        let mut out = Vec::new();
        out.push(("phase mode".to_string(), self.phase_mode.as_ptr(), String::new()));
        for i in 0..BANDS {
            let pre = FacetParams::band_id(i, "type");
            out.push((pre, self.band_type[i].as_ptr(), String::new()));
            let pre = FacetParams::band_id(i, "freq");
            out.push((pre, self.frequency[i].as_ptr(), String::new()));
            let pre = FacetParams::band_id(i, "gain");
            out.push((pre, self.gain[i].as_ptr(), String::new()));
            let pre = FacetParams::band_id(i, "q");
            out.push((pre, self.q[i].as_ptr(), String::new()));
            let pre = FacetParams::band_id(i, "dyn");
            out.push((pre, self.dynamics_on[i].as_ptr(), String::new()));
            let pre = FacetParams::band_id(i, "thresh");
            out.push((pre, self.threshold[i].as_ptr(), String::new()));
            let pre = FacetParams::band_id(i, "range");
            out.push((pre, self.range[i].as_ptr(), String::new()));
            let pre = FacetParams::band_id(i, "attack");
            out.push((pre, self.attack[i].as_ptr(), String::new()));
            let pre = FacetParams::band_id(i, "release");
            out.push((pre, self.release[i].as_ptr(), String::new()));
            let pre = FacetParams::band_id(i, "detect");
            out.push((pre, self.detector[i].as_ptr(), String::new()));
        }
        out
    }

    fn serialize_fields(&self) -> BTreeMap<String, String> {
        let mut out = BTreeMap::new();
        out.insert(
            "phase mode".to_string(),
            self.phase_mode.value().to_string(),
        );
        for i in 0..BANDS {
            let pre = FacetParams::band_id(i, "type");
            out.insert(pre, self.band_type[i].value().to_string());
            let pre = FacetParams::band_id(i, "freq");
            out.insert(pre, self.frequency[i].value().to_string());
            let pre = FacetParams::band_id(i, "gain");
            out.insert(pre, self.gain[i].value().to_string());
            let pre = FacetParams::band_id(i, "q");
            out.insert(pre, self.q[i].value().to_string());
            let pre = FacetParams::band_id(i, "dyn");
            out.insert(pre, self.dynamics_on[i].value().to_string());
            let pre = FacetParams::band_id(i, "thresh");
            out.insert(pre, self.threshold[i].value().to_string());
            let pre = FacetParams::band_id(i, "range");
            out.insert(pre, self.range[i].value().to_string());
            let pre = FacetParams::band_id(i, "attack");
            out.insert(pre, self.attack[i].value().to_string());
            let pre = FacetParams::band_id(i, "release");
            out.insert(pre, self.release[i].value().to_string());
            let pre = FacetParams::band_id(i, "detect");
            out.insert(pre, self.detector[i].value().to_string());
        }
        out
    }

    fn deserialize_fields(&self, _fields: &BTreeMap<String, String>) {
        // nih-plug's Param types in this version expose no public `set_value`, so individual field
        // restore is not implemented yet. The defaults load; per-field preset restore can be added
        // once a setter API is available. serialize_fields still writes the current values.
    }
}
