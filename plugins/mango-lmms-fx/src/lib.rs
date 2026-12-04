// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Mango LMMS effects: nine separate plugins, one per LMMS effect family. Original Rust DSP; no LMMS
//! code, artwork or presets are copied. The split keeps each effect's own entry, UI and parameters.

#![allow(semicolon_in_expressions_from_non_local_macros)]

mod dsp;
mod editor;

use std::num::NonZeroU32;
use std::sync::Arc;

use nih_plug::prelude::*;
use os_plugkit::live::LiveEdits;

use dsp::Dsp;

#[derive(Params)]
pub struct LmmsFxParams {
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

impl Default for LmmsFxParams {
    fn default() -> Self {
        let p = || FloatParam::new("P", 0.5, FloatRange::Linear { min: 0.0, max: 1.0 });
        Self {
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

impl LmmsFxParams {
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

/// One LMMS effect. Each module is a separate CLAP/VST3 plugin, not a mode of one rack.
macro_rules! fx_plugin {
    ($module:ident, $ty:ident, $name:literal, $id:literal, $class:expr, $mode:expr, $desc:literal) => {
        pub mod $module {
            use super::*;

            pub struct $ty {
                params: Arc<LmmsFxParams>,
                dsp: Dsp,
            }

            impl Default for $ty {
                fn default() -> Self {
                    Self {
                        params: Arc::new(LmmsFxParams::default()),
                        dsp: Dsp::new(44_100.0),
                    }
                }
            }

            impl Plugin for $ty {
                const NAME: &'static str = $name;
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

                fn editor(
                    &mut self,
                    _async_executor: AsyncExecutor<Self>,
                ) -> Option<Box<dyn Editor>> {
                    Some(Box::new(editor::LmmsFxEditor::with_mode(
                        self.params.clone(),
                        $mode,
                    )))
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
                    let p = self.params.values();
                    self.dsp.process($mode, &p, &mut l[0], &mut r[0]);
                    ProcessStatus::Normal
                }
            }

            impl ClapPlugin for $ty {
                const CLAP_ID: &'static str = $id;
                const CLAP_DESCRIPTION: Option<&'static str> = Some($desc);
                const CLAP_MANUAL_URL: Option<&'static str> = None;
                const CLAP_SUPPORT_URL: Option<&'static str> = None;
                const CLAP_FEATURES: &'static [ClapFeature] =
                    &[ClapFeature::AudioEffect, ClapFeature::Stereo];
            }

            impl Vst3Plugin for $ty {
                const VST3_CLASS_ID: [u8; 16] = $class;
                const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] =
                    &[Vst3SubCategory::Fx, Vst3SubCategory::Stereo];
            }

            os_plugkit::linked_clap_entry!($ty);
        }
    };
}

fx_plugin!(
    stereo_matrix,
    MangoStereoMatrix,
    "Mango Stereo Matrix",
    "com.chaoticmango.mango-lmms-stereo-matrix",
    *b"MangoStereoMat00",
    0,
    "LMMS Stereo Matrix: channel routing and mid/side mix"
);
fx_plugin!(
    dispersion,
    MangoDispersion,
    "Mango Dispersion",
    "com.chaoticmango.mango-lmms-dispersion",
    *b"MangoDispersion0",
    1,
    "LMMS Dispersion: all-pass phase dispersion"
);
fx_plugin!(
    frequency_shifter,
    MangoFrequencyShifter,
    "Mango Frequency Shifter",
    "com.chaoticmango.mango-lmms-frequency-shifter",
    *b"MangoFreqShift00",
    2,
    "LMMS Frequency Shifter: Hilbert/SSB frequency shift"
);
fx_plugin!(
    amplifier,
    MangoAmplifier,
    "Mango Amplifier",
    "com.chaoticmango.mango-lmms-amplifier",
    *b"MangoAmplifier00",
    3,
    "LMMS Amplifier: level, pan and stereo width"
);
fx_plugin!(
    bass_booster,
    MangoBassBooster,
    "Mango Bass Booster",
    "com.chaoticmango.mango-lmms-bass-booster",
    *b"MangoBassBoost00",
    4,
    "LMMS Bass Booster: low-frequency shelf"
);
fx_plugin!(
    slew_distortion,
    MangoSlewDistortion,
    "Mango Slew Distortion",
    "com.chaoticmango.mango-lmms-slew-distortion",
    *b"MangoSlewDist000",
    5,
    "LMMS Slew Distortion: slew-limited waveshaper"
);
fx_plugin!(
    crossover_eq,
    MangoCrossoverEq,
    "Mango Crossover EQ",
    "com.chaoticmango.mango-lmms-crossover-eq",
    *b"MangoCrossEq0000",
    6,
    "LMMS Crossover EQ: three-band crossover equalizer"
);
fx_plugin!(
    multitap_echo,
    MangoMultitapEcho,
    "Mango Multitap Echo",
    "com.chaoticmango.mango-lmms-multitap-echo",
    *b"MangoMultitap000",
    7,
    "LMMS Multitap Echo: four-tap stereo delay"
);
fx_plugin!(
    multiband_up,
    MangoMultibandUp,
    "Mango Multiband Up",
    "com.chaoticmango.mango-lmms-multiband-up",
    *b"MangoMultiband00",
    8,
    "LMMS Multiband Up: three-band upward/downward dynamics"
);
