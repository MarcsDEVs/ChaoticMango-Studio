// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Chaotic Mango Studio: https://github.com/MarcsDEVs/ChaoticMango-Studio

//! Mango Apex Limiter: LYNX SHARE's true-peak mastering limiter as a VST3 / CLAP plugin.
//! Clean-room reimplementation. No LYNX code or presets are copied.
//!
//! spec: plugins/mango-apex-limiter.md

#![allow(semicolon_in_expressions_from_non_local_macros)]

pub mod dsp;
pub mod editor;
pub mod params;

use std::num::NonZeroU32;
use std::sync::Arc;

use nih_plug::prelude::*;
use os_plugkit::vals::Vals;

use params::ApexParams;

pub struct ApexLimiter {
    params: Arc<ApexParams>,
    dsp: dsp::ApexDsp,
    rate: f32,
}

impl Default for ApexLimiter {
    fn default() -> Self {
        Self {
            params: Arc::new(ApexParams::default()),
            dsp: dsp::ApexDsp::new(44_100.0),
            rate: 44_100.0,
        }
    }
}

impl Plugin for ApexLimiter {
    const NAME: &'static str = "Mango Apex Limiter";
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
        Some(Box::new(editor::ApexEditor::new(self.params.clone())))
    }

    fn initialize(
        &mut self,
        _layout: &AudioIOLayout,
        config: &BufferConfig,
        _ctx: &mut impl InitContext<Self>,
    ) -> bool {
        self.rate = config.sample_rate as f32;
        self.dsp.set_rate(self.rate);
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
        let vals = Vals::new(
            &*self.params,
            self.params.live.clone(),
            None,
        );
        self.dsp.process(buffer, &vals, self.rate);
        ProcessStatus::Normal
    }
}

impl ClapPlugin for ApexLimiter {
    const CLAP_ID: &'static str = "com.mangostudio.apex-limiter";
    const CLAP_DESCRIPTION: Option<&'static str> = Some(
        "Mango Apex Limiter: LYNX SHARE's true-peak mastering limiter (clean-room reimplementation).",
    );
    const CLAP_FEATURES: &'static [ClapFeature] = &[
        ClapFeature::AudioEffect,
        ClapFeature::Stereo,
        ClapFeature::Mastering,
    ];
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
}

impl Vst3Plugin for ApexLimiter {
    const VST3_CLASS_ID: [u8; 16] = *b"MApexLimiter0001";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] =
        &[Vst3SubCategory::Fx, Vst3SubCategory::Mastering];
}

#[cfg(not(feature = "linked"))]
nih_export_clap!(ApexLimiter);
#[cfg(not(feature = "linked"))]
nih_export_vst3!(ApexLimiter);
os_plugkit::linked_clap_entry!(ApexLimiter);
