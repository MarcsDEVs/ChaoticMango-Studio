// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Apex Limiter parameters.

use std::collections::BTreeMap;
use std::sync::Arc;

use nih_plug::prelude::*;
use os_plugkit::live::LiveEdits;

const STYLES: &[&str] = &["Clean", "Allround", "Punch", "Vari-mu"];

pub struct ApexParams {
    pub threshold: FloatParam,
    pub ceiling: FloatParam,
    pub attack: FloatParam,
    pub release: FloatParam,
    pub makeup: FloatParam,
    pub mix: FloatParam,
    pub lookahead: FloatParam,
    pub style: IntParam,
    pub live: Arc<LiveEdits>,
}

impl Default for ApexParams {
    fn default() -> Self {
        Self {
            threshold: FloatParam::new("threshold", -6.0, FloatRange::Linear { min: -60.0, max: 0.0 }),
            ceiling: FloatParam::new("ceiling", -1.0, FloatRange::Linear { min: -24.0, max: 0.0 }),
            attack: FloatParam::new("attack", 1.0, FloatRange::Linear { min: 0.01, max: 10.0 }),
            release: FloatParam::new("release", 100.0, FloatRange::Linear { min: 1.0, max: 2000.0 }),
            makeup: FloatParam::new("makeup", 0.0, FloatRange::Linear { min: 0.0, max: 24.0 }),
            mix: FloatParam::new("mix", 100.0, FloatRange::Linear { min: 0.0, max: 100.0 }),
            lookahead: FloatParam::new("lookahead", 5.0, FloatRange::Linear { min: 0.0, max: 20.0 }),
            style: IntParam::new("style", 0, IntRange::Linear { min: 0, max: 3 }),
            live: Arc::default(),
        }
    }
}

unsafe impl Params for ApexParams {
    fn param_map(&self) -> Vec<(String, ParamPtr, String)> {
        vec![
            ("threshold".to_string(), self.threshold.as_ptr(), String::new()),
            ("ceiling".to_string(), self.ceiling.as_ptr(), String::new()),
            ("attack".to_string(), self.attack.as_ptr(), String::new()),
            ("release".to_string(), self.release.as_ptr(), String::new()),
            ("makeup".to_string(), self.makeup.as_ptr(), String::new()),
            ("mix".to_string(), self.mix.as_ptr(), String::new()),
            ("lookahead".to_string(), self.lookahead.as_ptr(), String::new()),
            ("style".to_string(), self.style.as_ptr(), String::new()),
        ]
    }

    fn serialize_fields(&self) -> BTreeMap<String, String> {
        let mut out = BTreeMap::new();
        out.insert("threshold".to_string(), self.threshold.value().to_string());
        out.insert("ceiling".to_string(), self.ceiling.value().to_string());
        out.insert("attack".to_string(), self.attack.value().to_string());
        out.insert("release".to_string(), self.release.value().to_string());
        out.insert("makeup".to_string(), self.makeup.value().to_string());
        out.insert("mix".to_string(), self.mix.value().to_string());
        out.insert("lookahead".to_string(), self.lookahead.value().to_string());
        out.insert("style".to_string(), self.style.value().to_string());
        out
    }

    fn deserialize_fields(&self, _fields: &BTreeMap<String, String>) {
        // Field restore via setter API not yet available in this nih-plug version.
    }
}
