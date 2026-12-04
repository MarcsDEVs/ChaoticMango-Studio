// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Mango LYNX FX: a native rack of engines inspired by LYNX SHARE's effect families. Modes:
//! Distructor-style multiband shaping, Echo Suite, Dynamics Suite and an algorithmic reverb.

#![allow(semicolon_in_expressions_from_non_local_macros)]

mod dsp;
mod editor;

use std::num::NonZeroU32;
use std::sync::Arc;

use nih_plug::prelude::*;
use os_plugkit::live::LiveEdits;

use dsp::{Dsp, MODE_NAMES, MODES};

#[derive(Params)]
pub struct LynxFxParams {
    #[id = "mode"]
    pub mode: IntParam,
    #[id = "p1"]
    pub p1: FloatParam,
    #[id = "p2"]
    pub p2: FloatParam,
    #[id = "p3"]
    pub p3: FloatParam,
    #[id = "p4"]
    pub p4: FloatParam,
    #[id = "p5"]
    pub p5: FloatParam,
    #[id = "p6"]
    pub p6: FloatParam,
    #[id = "p7"]
    pub p7: FloatParam,
    #[id = "p8"]
    pub p8: FloatParam,
    pub live: Arc<LiveEdits>,
}

impl Default for LynxFxParams {
    fn default() -> Self {
        let names: Vec<&'static str> = MODE_NAMES.to_vec();
        let p = || FloatParam::new("P", 0.5, FloatRange::Linear { min: 0.0, max: 1.0 });
        Self {
            mode: IntParam::new(
                "Mode",
                0,
                IntRange::Linear {
                    min: 0,
                    max: MODES as i32 - 1,
                },
            )
            .with_value_to_string(Arc::new(move |v| {
                names
                    .get(v.clamp(0, MODES as i32 - 1) as usize)
                    .unwrap_or(&"?")
                    .to_string()
            })),
            p1: p(),
            p2: p(),
            p3: p(),
            p4: p(),
            p5: p(),
            p6: p(),
            p7: p(),
            p8: p(),
            live: Arc::default(),
        }
    }
}

impl LynxFxParams {
    fn values(&self) -> [f32; 8] {
        [
            self.p1.value(),
            self.p2.value(),
            self.p3.value(),
            self.p4.value(),
            self.p5.value(),
            self.p6.value(),
            self.p7.value(),
            self.p8.value(),
        ]
    }
}

pub struct MangoLynxFx {
    params: Arc<LynxFxParams>,
    dsp: Dsp,
}

impl Default for MangoLynxFx {
    fn default() -> Self {
        Self {
            params: Arc::new(LynxFxParams::default()),
            dsp: Dsp::new(44_100.0),
        }
    }
}

impl Plugin for MangoLynxFx {
    const NAME: &'static str = "Mango LYNX FX";
    const VENDOR: &'static str = "Mango Studio";
    const URL: &'static str = "";
    const EMAIL: &'static str = "";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");
    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[AudioIOLayout {
        main_input_channels: NonZeroU32::new(2),
        main_output_channels: NonZeroU32::new(2),
        ..AudioIOLayout::const_default()
    }];
    const MIDI_INPUT: MidiConfig = MidiConfig::None;
    const SAMPLE_ACCURATE_AUTOMATION: bool = true;
    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        Some(Box::new(editor::LynxEditor::new(self.params.clone())))
    }

    fn initialize(
        &mut self,
        _layout: &AudioIOLayout,
        config: &BufferConfig,
        _ctx: &mut impl InitContext<Self>,
    ) -> bool {
        self.dsp = Dsp::new(config.sample_rate);
        true
    }

    fn reset(&mut self) {
        self.dsp.reset();
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        _ctx: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        let out = buffer.as_slice();
        if out.len() < 2 {
            return ProcessStatus::Normal;
        }
        let (l, r) = out.split_at_mut(1);
        self.dsp.process(
            self.params.mode.value() as usize,
            &self.params.values(),
            &mut l[0],
            &mut r[0],
        );
        ProcessStatus::Normal
    }
}

impl ClapPlugin for MangoLynxFx {
    const CLAP_ID: &'static str = "com.chaoticmango.mango-lynx-fx";
    const CLAP_DESCRIPTION: Option<&'static str> =
        Some("Native engines inspired by LYNX SHARE's distortion, echo, dynamics and reverb");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[ClapFeature::AudioEffect, ClapFeature::Stereo];
}

impl Vst3Plugin for MangoLynxFx {
    const VST3_CLASS_ID: [u8; 16] = *b"MangoLynxFx00000";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] =
        &[Vst3SubCategory::Fx, Vst3SubCategory::Stereo];
}

#[cfg(not(feature = "linked"))]
nih_export_clap!(MangoLynxFx);
#[cfg(not(feature = "linked"))]
nih_export_vst3!(MangoLynxFx);
os_plugkit::linked_clap_entry!(MangoLynxFx);
