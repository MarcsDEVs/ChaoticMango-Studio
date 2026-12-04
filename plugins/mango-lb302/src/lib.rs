// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Mango LB302: a native monophonic 303-style bass instrument inspired by LMMS Lb302. Original Rust
//! DSP and UI; no LMMS code or artwork.

#![allow(semicolon_in_expressions_from_non_local_macros)]

mod editor;
mod engine;

use std::num::NonZeroU32;
use std::sync::Arc;

use nih_plug::prelude::*;
use os_plugkit::live::LiveEdits;

use engine::{Engine, WAVES};

#[derive(Params)]
pub struct LbParams {
    #[id = "wave"]
    pub wave: IntParam,
    #[id = "cut"]
    pub cutoff: FloatParam,
    #[id = "res"]
    pub resonance: FloatParam,
    #[id = "env"]
    pub envmod: FloatParam,
    #[id = "dec"]
    pub decay: FloatParam,
    #[id = "dist"]
    pub distortion: FloatParam,
    #[id = "vol"]
    pub volume: FloatParam,
    #[id = "slide"]
    pub slide: BoolParam,
    #[id = "accent"]
    pub accent: BoolParam,
    pub live: Arc<LiveEdits>,
}

fn unit(name: &str, default: f32) -> FloatParam {
    FloatParam::new(name, default, FloatRange::Linear { min: 0.0, max: 1.0 })
}

impl Default for LbParams {
    fn default() -> Self {
        let names: Vec<&'static str> = WAVES.to_vec();
        Self {
            wave: IntParam::new(
                "Wave",
                0,
                IntRange::Linear {
                    min: 0,
                    max: WAVES.len() as i32 - 1,
                },
            )
            .with_value_to_string(Arc::new(move |v| {
                names
                    .get(v.clamp(0, WAVES.len() as i32 - 1) as usize)
                    .unwrap_or(&"?")
                    .to_string()
            })),
            cutoff: unit("Cutoff", 0.75),
            resonance: unit("Resonance", 0.75),
            envmod: unit("Env mod", 0.1),
            decay: unit("Env decay", 0.1),
            distortion: unit("Distortion", 0.0),
            volume: unit("Volume", 0.8),
            slide: BoolParam::new("Slide", false),
            accent: BoolParam::new("Accent", false),
            live: Arc::default(),
        }
    }
}

pub struct MangoLb302 {
    params: Arc<LbParams>,
    engine: Engine,
}

impl Default for MangoLb302 {
    fn default() -> Self {
        Self {
            params: Arc::new(LbParams::default()),
            engine: Engine::new(44_100.0),
        }
    }
}

impl MangoLb302 {
    fn sync(&mut self) {
        let e = &mut self.engine;
        e.cutoff = self.params.cutoff.value();
        e.resonance = self.params.resonance.value();
        e.envmod = self.params.envmod.value();
        e.decay = self.params.decay.value();
        e.distortion = self.params.distortion.value();
        e.volume = self.params.volume.value();
        e.wave = self.params.wave.value();
        e.slide_on = self.params.slide.value();
    }
}

impl Plugin for MangoLb302 {
    const NAME: &'static str = "Mango LB302";
    const VENDOR: &'static str = "Mango Studio";
    const URL: &'static str = "";
    const EMAIL: &'static str = "";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");
    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[AudioIOLayout {
        main_input_channels: None,
        main_output_channels: NonZeroU32::new(2),
        ..AudioIOLayout::const_default()
    }];
    const MIDI_INPUT: MidiConfig = MidiConfig::Basic;
    const SAMPLE_ACCURATE_AUTOMATION: bool = true;
    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        Some(Box::new(editor::LbEditor::new(self.params.clone())))
    }

    fn initialize(
        &mut self,
        _layout: &AudioIOLayout,
        config: &BufferConfig,
        _ctx: &mut impl InitContext<Self>,
    ) -> bool {
        self.engine = Engine::new(config.sample_rate);
        self.sync();
        true
    }

    fn reset(&mut self) {
        self.engine.all_off();
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        ctx: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        self.sync();
        let out = buffer.as_slice();
        if out.len() < 2 {
            return ProcessStatus::Normal;
        }
        let (l, r) = out.split_at_mut(1);
        let n = l[0].len().min(r[0].len());
        l[0].fill(0.0);
        r[0].fill(0.0);
        let mut at = 0;
        while let Some(event) = ctx.next_event() {
            let t = (event.timing() as usize).min(n);
            if t > at {
                self.engine.process(&mut l[0][at..t], &mut r[0][at..t]);
                at = t;
            }
            match event {
                NoteEvent::NoteOn { note, velocity, .. } => {
                    let v = if self.params.accent.value() {
                        velocity.max(0.9)
                    } else {
                        velocity
                    };
                    self.engine.note_on(note, v);
                }
                NoteEvent::NoteOff { note, .. } | NoteEvent::Choke { note, .. } => {
                    self.engine.note_off(note)
                }
                _ => {}
            }
        }
        if at < n {
            self.engine.process(&mut l[0][at..n], &mut r[0][at..n]);
        }
        ProcessStatus::KeepAlive
    }
}

impl ClapPlugin for MangoLb302 {
    const CLAP_ID: &'static str = "com.chaoticmango.mango-lb302";
    const CLAP_DESCRIPTION: Option<&'static str> =
        Some("Native monophonic 303-style bass instrument inspired by LMMS Lb302");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[
        ClapFeature::Instrument,
        ClapFeature::Synthesizer,
        ClapFeature::Mono,
        ClapFeature::Stereo,
    ];
}

impl Vst3Plugin for MangoLb302 {
    const VST3_CLASS_ID: [u8; 16] = *b"MangoLb302Synth0";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = &[
        Vst3SubCategory::Instrument,
        Vst3SubCategory::Synth,
        Vst3SubCategory::Mono,
        Vst3SubCategory::Stereo,
    ];
}

#[cfg(not(feature = "linked"))]
nih_export_clap!(MangoLb302);
#[cfg(not(feature = "linked"))]
nih_export_vst3!(MangoLb302);
os_plugkit::linked_clap_entry!(MangoLb302);
