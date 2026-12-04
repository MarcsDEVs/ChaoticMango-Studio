// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Chaotic Mango Studio: https://github.com/MarcsDEVs/ChaoticMango-Studio

//! Mango Facet EQ: LYNX SHARE's 8-band dynamic parametric EQ as a VST3 / CLAP plugin (nih-plug).
//! Clean-room reimplementation of LYNX's Facet EQ engine. No LYNX code or presets are copied.
//!
//! spec: plugins/mango-facet-eq.md

#![allow(semicolon_in_expressions_from_non_local_macros)]

pub mod dsp;
pub mod editor;
pub mod params;

use std::num::NonZeroU32;
use std::sync::Arc;

use nih_plug::prelude::*;

use os_plugkit::vals::Vals;

use params::FacetParams;

const BANDS: usize = 8;

pub struct FacetEq {
    params: Arc<FacetParams>,
    dsp: dsp::FacetDsp,
    rate: f32,
}

impl Default for FacetEq {
    fn default() -> Self {
        Self {
            params: Arc::new(FacetParams::default()),
            dsp: dsp::FacetDsp::new(44_100.0),
            rate: 44_100.0,
        }
    }
}

impl Plugin for FacetEq {
    const NAME: &'static str = "Mango Facet EQ";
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
        Some(Box::new(editor::FacetEditor::new(self.params.clone())))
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

impl ClapPlugin for FacetEq {
    const CLAP_ID: &'static str = "com.mangostudio.facet-eq";
    const CLAP_DESCRIPTION: Option<&'static str> = Some(
        "Mango Facet EQ: LYNX SHARE's 8-band dynamic parametric EQ (clean-room reimplementation).",
    );
    const CLAP_FEATURES: &'static [ClapFeature] = &[
        ClapFeature::AudioEffect,
        ClapFeature::Stereo,
        ClapFeature::Utility,
    ];
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
}

impl Vst3Plugin for FacetEq {
    const VST3_CLASS_ID: [u8; 16] = *b"MFacetEQPlugin01";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] =
        &[Vst3SubCategory::Fx, Vst3SubCategory::Eq];
}

// Built as a plugin module: the C entry points hosts look for. Linked into Mango Studio (`linked`
// feature): only the symbol-free table, so several Mango plugins fit in one program (spec:
// plugins/plugin-formats.md).
#[cfg(not(feature = "linked"))]
nih_export_clap!(FacetEq);
#[cfg(not(feature = "linked"))]
nih_export_vst3!(FacetEq);
os_plugkit::linked_clap_entry!(FacetEq);


