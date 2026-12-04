// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Mango Amen: an independent break slicer/step instrument combining the workflow studied from AMENBREAK and The
//! Amen. The DSP is original; no proprietary code or samples are used. See docs/AMENBREAK_STUDY.md.

#![allow(semicolon_in_expressions_from_non_local_macros)]

mod editor;
mod engine;

use std::num::NonZeroU32;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, RwLock};

use nih_plug::prelude::*;
use os_engine::sample::Sample;
use os_plugkit::live::LiveEdits;

use engine::{Pattern, Values};

#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub struct Saved {
    pub path: String,
    pub mode: u8,
    pub count: u32,
    pub pattern: Pattern,
}

impl Default for Saved {
    fn default() -> Self {
        Self {
            path: String::new(),
            mode: 0,
            count: 16,
            pattern: Pattern::default(),
        }
    }
}

#[derive(Params)]
pub struct AmenParams {
    #[id = "amen"]
    pub amen: FloatParam,
    #[id = "break"]
    pub break_: FloatParam,
    #[id = "pitch"]
    pub pitch: FloatParam,
    #[id = "stutter"]
    pub stutter: FloatParam,
    /// Whole patch (sample path, mode, slice count and step pattern) as JSON.
    #[persist = "mango-amen-state"]
    pub state: RwLock<String>,
    pub live: Arc<LiveEdits>,
}

impl Default for AmenParams {
    fn default() -> Self {
        let unit = || FloatRange::Linear { min: 0.0, max: 1.0 };
        Self {
            amen: FloatParam::new("AMEN", 0.0, unit()).with_smoother(SmoothingStyle::Linear(20.0)),
            break_: FloatParam::new("BREAK", 0.0, unit())
                .with_smoother(SmoothingStyle::Linear(20.0)),
            pitch: FloatParam::new(
                "Pitch",
                0.0,
                FloatRange::Linear {
                    min: -24.0,
                    max: 24.0,
                },
            )
            .with_unit(" st"),
            stutter: FloatParam::new("Stutter", 0.0, unit())
                .with_smoother(SmoothingStyle::Linear(20.0)),
            state: RwLock::new(String::new()),
            live: Arc::default(),
        }
    }
}

impl AmenParams {
    pub fn saved(&self) -> Saved {
        self.state
            .read()
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, saved: &Saved) {
        if let (Ok(mut s), Ok(json)) = (self.state.write(), serde_json::to_string(saved)) {
            *s = json;
        }
    }

    fn values(&self) -> Values {
        Values {
            amen: self.amen.value(),
            break_: self.break_.value(),
            pitch: self.pitch.value(),
            stutter: self.stutter.value(),
        }
    }
}

/// What the editor and the audio thread share.
pub struct Shared {
    pub sample: Mutex<Option<Arc<Sample>>>,
    pub slices: Mutex<Arc<Vec<(usize, usize)>>>,
    pub pattern: Mutex<Pattern>,
    pub path: Mutex<String>,
    pub mode: Mutex<u8>,
    pub count: Mutex<u32>,
    pub version: AtomicU64,
    /// The sequencer step the audio thread is playing (for the editor's playhead).
    pub playhead: AtomicUsize,
}

impl Default for Shared {
    fn default() -> Self {
        Self {
            sample: Mutex::new(None),
            slices: Mutex::new(Arc::new(Vec::new())),
            pattern: Mutex::new(Pattern::default()),
            path: Mutex::new(String::new()),
            mode: Mutex::new(0),
            count: Mutex::new(16),
            version: AtomicU64::new(1),
            playhead: AtomicUsize::new(0),
        }
    }
}

impl Shared {
    pub fn load(&self, path: &str, mode: u8, count: u32) -> Result<(), String> {
        let sample = os_engine::sample::load_shared(std::path::Path::new(path))
            .map_err(|e| format!("{path}: {e}"))?;
        let slices = engine::Engine::slices_for(&sample, mode, count);
        if let Ok(mut s) = self.sample.lock() {
            *s = Some(sample);
        }
        if let Ok(mut s) = self.slices.lock() {
            *s = Arc::new(slices);
        }
        if let Ok(mut p) = self.path.lock() {
            *p = path.to_string();
        }
        if let Ok(mut m) = self.mode.lock() {
            *m = mode;
        }
        if let Ok(mut c) = self.count.lock() {
            *c = count;
        }
        self.version.fetch_add(1, Ordering::AcqRel);
        Ok(())
    }

    pub fn restore(&self, saved: &Saved) {
        if let Ok(mut p) = self.pattern.lock() {
            *p = saved.pattern.clone();
        }
        if !saved.path.is_empty() {
            let _ = self.load(&saved.path, saved.mode, saved.count);
        }
    }
}

pub struct MangoAmen {
    params: Arc<AmenParams>,
    shared: Arc<Shared>,
    engine: engine::Engine,
    seen: u64,
}

impl Default for MangoAmen {
    fn default() -> Self {
        let params = Arc::new(AmenParams::default());
        let shared = Arc::new(Shared::default());
        Self {
            params,
            shared,
            engine: engine::Engine::new(44_100.0),
            seen: 0,
        }
    }
}

impl Plugin for MangoAmen {
    const NAME: &'static str = "Mango Amen";
    const VENDOR: &'static str = "Mango Studio";
    const URL: &'static str = "";
    const EMAIL: &'static str = "";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");
    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[AudioIOLayout {
        main_input_channels: None,
        main_output_channels: NonZeroU32::new(2),
        ..AudioIOLayout::const_default()
    }];
    const MIDI_INPUT: MidiConfig = MidiConfig::MidiCCs;
    const SAMPLE_ACCURATE_AUTOMATION: bool = true;
    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        Some(Box::new(editor::AmenEditor::new(
            self.params.clone(),
            self.shared.clone(),
        )))
    }

    fn initialize(
        &mut self,
        _layout: &AudioIOLayout,
        config: &BufferConfig,
        _ctx: &mut impl InitContext<Self>,
    ) -> bool {
        self.engine = engine::Engine::new(f64::from(config.sample_rate));
        let saved = self.params.saved();
        self.shared.restore(&saved);
        self.seen = 0;
        true
    }

    fn reset(&mut self) {
        self.engine.reset();
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        ctx: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        self.engine.load_shared(&self.shared, &mut self.seen);
        let tempo = ctx.transport().tempo.unwrap_or(120.0);
        let out = buffer.as_slice();
        if out.len() >= 2 {
            let (l, r) = out.split_at_mut(1);
            self.engine
                .process(&mut l[0], &mut r[0], tempo, self.params.values());
            self.shared
                .playhead
                .store(self.engine.playing_step(), Ordering::Relaxed);
        }
        ProcessStatus::KeepAlive
    }
}

impl ClapPlugin for MangoAmen {
    const CLAP_ID: &'static str = "com.chaoticmango.mango-amen";
    const CLAP_DESCRIPTION: Option<&'static str> =
        Some("Break slicer and step instrument inspired by AMENBREAK");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[
        ClapFeature::Instrument,
        ClapFeature::Sampler,
        ClapFeature::Stereo,
    ];
}

impl Vst3Plugin for MangoAmen {
    const VST3_CLASS_ID: [u8; 16] = *b"MangoAmen0000000";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = &[
        Vst3SubCategory::Instrument,
        Vst3SubCategory::Sampler,
        Vst3SubCategory::Stereo,
    ];
}

#[cfg(not(feature = "linked"))]
nih_export_clap!(MangoAmen);
#[cfg(not(feature = "linked"))]
nih_export_vst3!(MangoAmen);
os_plugkit::linked_clap_entry!(MangoAmen);
