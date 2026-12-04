// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Mango LOMM: a native full-range upwards/downwards multiband compressor inspired by LMMS LOMM.
//! Original Rust DSP and UI; no LMMS code or artwork.

#![allow(semicolon_in_expressions_from_non_local_macros)]

mod editor;
mod engine;

use std::num::NonZeroU32;
use std::sync::Arc;

use nih_plug::prelude::*;
use os_plugkit::live::LiveEdits;

use engine::{Dsp, Settings};

#[derive(Params)]
pub struct LommParams {
    #[id = "depth"]
    pub depth: FloatParam,
    #[id = "time"]
    pub time: FloatParam,
    #[id = "invol"]
    pub in_vol: FloatParam,
    #[id = "outvol"]
    pub out_vol: FloatParam,
    #[id = "upward"]
    pub upward: FloatParam,
    #[id = "downward"]
    pub downward: FloatParam,
    #[id = "split1"]
    pub split1: FloatParam,
    #[id = "split2"]
    pub split2: FloatParam,
    #[id = "split1on"]
    pub split1_on: BoolParam,
    #[id = "split2on"]
    pub split2_on: BoolParam,
    #[id = "band1"]
    pub band1: BoolParam,
    #[id = "band2"]
    pub band2: BoolParam,
    #[id = "band3"]
    pub band3: BoolParam,
    #[id = "inhigh"]
    pub in_high: FloatParam,
    #[id = "inmid"]
    pub in_mid: FloatParam,
    #[id = "inlow"]
    pub in_low: FloatParam,
    #[id = "outhigh"]
    pub out_high: FloatParam,
    #[id = "outmid"]
    pub out_mid: FloatParam,
    #[id = "outlow"]
    pub out_low: FloatParam,
    #[id = "athreshh"]
    pub a_thresh_high: FloatParam,
    #[id = "athreshm"]
    pub a_thresh_mid: FloatParam,
    #[id = "athreshl"]
    pub a_thresh_low: FloatParam,
    #[id = "aratioh"]
    pub a_ratio_high: FloatParam,
    #[id = "aratiom"]
    pub a_ratio_mid: FloatParam,
    #[id = "aratiol"]
    pub a_ratio_low: FloatParam,
    #[id = "bthreshh"]
    pub b_thresh_high: FloatParam,
    #[id = "bthreshm"]
    pub b_thresh_mid: FloatParam,
    #[id = "bthreshl"]
    pub b_thresh_low: FloatParam,
    #[id = "bratioh"]
    pub b_ratio_high: FloatParam,
    #[id = "bratiom"]
    pub b_ratio_mid: FloatParam,
    #[id = "bratiol"]
    pub b_ratio_low: FloatParam,
    #[id = "atkh"]
    pub atk_high: FloatParam,
    #[id = "atkm"]
    pub atk_mid: FloatParam,
    #[id = "atkl"]
    pub atk_low: FloatParam,
    #[id = "relh"]
    pub rel_high: FloatParam,
    #[id = "relm"]
    pub rel_mid: FloatParam,
    #[id = "rell"]
    pub rel_low: FloatParam,
    #[id = "rms"]
    pub rms_time: FloatParam,
    #[id = "knee"]
    pub knee: FloatParam,
    #[id = "range"]
    pub range: FloatParam,
    #[id = "balance"]
    pub balance: FloatParam,
    #[id = "dscale"]
    pub depth_scaling: BoolParam,
    #[id = "stlink"]
    pub stereo_link: BoolParam,
    #[id = "autotime"]
    pub auto_time: FloatParam,
    #[id = "mix"]
    pub mix: FloatParam,
    #[id = "feedback"]
    pub feedback: BoolParam,
    #[id = "midside"]
    pub midside: BoolParam,
    #[id = "lookon"]
    pub lookahead: BoolParam,
    #[id = "lookms"]
    pub lookahead_ms: FloatParam,
    #[id = "lowsupp"]
    pub low_side_upward_suppress: BoolParam,
    pub live: Arc<LiveEdits>,
}

fn unit(name: &str, default: f32) -> FloatParam {
    FloatParam::new(name, default, FloatRange::Linear { min: 0.0, max: 1.0 })
}

fn db(name: &str, default: f32, min: f32, max: f32) -> FloatParam {
    FloatParam::new(name, default, FloatRange::Linear { min, max }).with_unit(" dB")
}

fn ratio(name: &str, default: f32) -> FloatParam {
    FloatParam::new(
        name,
        default,
        FloatRange::Linear {
            min: 1.0,
            max: 99.99,
        },
    )
    .with_unit(":1")
}

fn ms(name: &str, default: f32, max: f32) -> FloatParam {
    FloatParam::new(name, default, FloatRange::Linear { min: 0.0, max }).with_unit(" ms")
}

fn freq(name: &str, default: f32) -> FloatParam {
    let (min, max) = (20.0f32, 20_000.0f32);
    let mid = (min * max).sqrt();
    let factor = 0.5f32.log((mid - min) / (max - min));
    FloatParam::new(name, default, FloatRange::Skewed { min, max, factor }).with_unit(" Hz")
}

fn on(name: &str, default: bool) -> BoolParam {
    BoolParam::new(name, default)
}

impl Default for LommParams {
    fn default() -> Self {
        Self {
            depth: unit("Depth", 0.4),
            time: FloatParam::new(
                "Time",
                1.0,
                FloatRange::Linear {
                    min: 0.0,
                    max: 10.0,
                },
            )
            .with_unit("x"),
            in_vol: db("Input volume", 0.0, -48.0, 48.0),
            out_vol: db("Output volume", 8.0, -48.0, 48.0),
            upward: FloatParam::new(
                "Upward depth",
                1.0,
                FloatRange::Linear { min: 0.0, max: 2.0 },
            ),
            downward: FloatParam::new(
                "Downward depth",
                1.0,
                FloatRange::Linear { min: 0.0, max: 2.0 },
            ),
            split1: freq("High/mid split", 2500.0),
            split2: freq("Mid/low split", 88.3),
            split1_on: on("High/mid split on", true),
            split2_on: on("Mid/low split on", true),
            band1: on("High band on", true),
            band2: on("Mid band on", true),
            band3: on("Low band on", true),
            in_high: db("High input", 0.0, -48.0, 48.0),
            in_mid: db("Mid input", 0.0, -48.0, 48.0),
            in_low: db("Low input", 0.0, -48.0, 48.0),
            out_high: db("High output", 4.6, -48.0, 48.0),
            out_mid: db("Mid output", 0.0, -48.0, 48.0),
            out_low: db("Low output", 4.6, -48.0, 48.0),
            a_thresh_high: db("Above threshold high", -30.3, -72.0, 0.0),
            a_thresh_mid: db("Above threshold mid", -25.0, -72.0, 0.0),
            a_thresh_low: db("Above threshold low", -28.6, -72.0, 0.0),
            a_ratio_high: ratio("Above ratio high", 99.99),
            a_ratio_mid: ratio("Above ratio mid", 66.7),
            a_ratio_low: ratio("Above ratio low", 66.7),
            b_thresh_high: db("Below threshold high", -35.6, -72.0, 0.0),
            b_thresh_mid: db("Below threshold mid", -36.6, -72.0, 0.0),
            b_thresh_low: db("Below threshold low", -35.6, -72.0, 0.0),
            b_ratio_high: ratio("Below ratio high", 4.17),
            b_ratio_mid: ratio("Below ratio mid", 4.17),
            b_ratio_low: ratio("Below ratio low", 4.17),
            atk_high: ms("Attack high", 13.5, 1000.0),
            atk_mid: ms("Attack mid", 22.4, 1000.0),
            atk_low: ms("Attack low", 47.8, 1000.0),
            rel_high: ms("Release high", 132.0, 1000.0),
            rel_mid: ms("Release mid", 282.0, 1000.0),
            rel_low: ms("Release low", 282.0, 1000.0),
            rms_time: ms("RMS time", 10.0, 500.0),
            knee: FloatParam::new(
                "Knee",
                6.0,
                FloatRange::Linear {
                    min: 0.0,
                    max: 36.0,
                },
            )
            .with_unit(" dB"),
            range: FloatParam::new(
                "Range",
                36.0,
                FloatRange::Linear {
                    min: 0.0,
                    max: 96.0,
                },
            )
            .with_unit(" dB"),
            balance: db("Balance", 0.0, -18.0, 18.0),
            depth_scaling: on("Depth scaling", true),
            stereo_link: on("Stereo link", false),
            auto_time: unit("Auto time", 0.0),
            mix: unit("Mix", 1.0),
            feedback: on("Feedback", false),
            midside: on("Mid/side", false),
            lookahead: on("Lookahead", false),
            lookahead_ms: FloatParam::new(
                "Lookahead length",
                0.0,
                FloatRange::Linear {
                    min: 0.0,
                    max: 20.0,
                },
            )
            .with_unit(" ms"),
            low_side_upward_suppress: on("Suppress side upward", false),
            live: Arc::default(),
        }
    }
}

impl LommParams {
    fn settings(&self) -> Settings {
        Settings {
            depth: self.depth.value(),
            time: self.time.value(),
            in_vol: self.in_vol.value(),
            out_vol: self.out_vol.value(),
            upward: self.upward.value(),
            downward: self.downward.value(),
            split1: self.split1.value(),
            split2: self.split2.value(),
            split1_on: self.split1_on.value(),
            split2_on: self.split2_on.value(),
            band_on: [self.band1.value(), self.band2.value(), self.band3.value()],
            in_band: [
                self.in_high.value(),
                self.in_mid.value(),
                self.in_low.value(),
            ],
            out_band: [
                self.out_high.value(),
                self.out_mid.value(),
                self.out_low.value(),
            ],
            a_thresh: [
                self.a_thresh_high.value(),
                self.a_thresh_mid.value(),
                self.a_thresh_low.value(),
            ],
            a_ratio: [
                self.a_ratio_high.value(),
                self.a_ratio_mid.value(),
                self.a_ratio_low.value(),
            ],
            b_thresh: [
                self.b_thresh_high.value(),
                self.b_thresh_mid.value(),
                self.b_thresh_low.value(),
            ],
            b_ratio: [
                self.b_ratio_high.value(),
                self.b_ratio_mid.value(),
                self.b_ratio_low.value(),
            ],
            attack: [
                self.atk_high.value(),
                self.atk_mid.value(),
                self.atk_low.value(),
            ],
            release: [
                self.rel_high.value(),
                self.rel_mid.value(),
                self.rel_low.value(),
            ],
            rms_time: self.rms_time.value(),
            knee: self.knee.value(),
            range: self.range.value(),
            balance: self.balance.value(),
            depth_scaling: self.depth_scaling.value(),
            stereo_link: self.stereo_link.value(),
            auto_time: self.auto_time.value(),
            mix: self.mix.value(),
            feedback: self.feedback.value(),
            midside: self.midside.value(),
            lookahead: self.lookahead.value(),
            lookahead_ms: self.lookahead_ms.value(),
            low_side_upward_suppress: self.low_side_upward_suppress.value(),
        }
    }
}

pub struct MangoLomm {
    params: Arc<LommParams>,
    dsp: Dsp,
}

impl Default for MangoLomm {
    fn default() -> Self {
        Self {
            params: Arc::new(LommParams::default()),
            dsp: Dsp::new(44_100.0),
        }
    }
}

impl Plugin for MangoLomm {
    const NAME: &'static str = "Mango LOMM";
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
        Some(Box::new(editor::LommEditor::new(self.params.clone())))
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
        self.dsp
            .process(&self.params.settings(), &mut l[0], &mut r[0]);
        ProcessStatus::Normal
    }
}

impl ClapPlugin for MangoLomm {
    const CLAP_ID: &'static str = "com.chaoticmango.mango-lomm";
    const CLAP_DESCRIPTION: Option<&'static str> =
        Some("Full-range upwards/downwards multiband dynamics inspired by LMMS LOMM");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[
        ClapFeature::AudioEffect,
        ClapFeature::Compressor,
        ClapFeature::Stereo,
    ];
}

impl Vst3Plugin for MangoLomm {
    const VST3_CLASS_ID: [u8; 16] = *b"MangoLomm0000000";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = &[
        Vst3SubCategory::Fx,
        Vst3SubCategory::Dynamics,
        Vst3SubCategory::Stereo,
    ];
}

#[cfg(not(feature = "linked"))]
nih_export_clap!(MangoLomm);
#[cfg(not(feature = "linked"))]
nih_export_vst3!(MangoLomm);
os_plugkit::linked_clap_entry!(MangoLomm);
