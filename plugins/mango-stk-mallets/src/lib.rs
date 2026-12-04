// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Mango Stk Mallets: a native percussion instrument covering the LMMS Mallets preset families
//! (modal bars, tubular bells, banded waveguides). Original Rust DSP and UI.

#![allow(semicolon_in_expressions_from_non_local_macros)]

mod editor;
mod engine;

use std::num::NonZeroU32;
use std::sync::Arc;

use nih_plug::prelude::*;
use os_plugkit::live::LiveEdits;

use engine::{Engine, PRESETS};

#[derive(Params)]
pub struct MalletsParams {
    #[id = "preset"]
    pub preset: IntParam,
    #[id = "hard"]
    pub hardness: FloatParam,
    #[id = "pos"]
    pub position: FloatParam,
    #[id = "vgain"]
    pub vibrato_gain: FloatParam,
    #[id = "vfreq"]
    pub vibrato_freq: FloatParam,
    #[id = "stick"]
    pub stick: FloatParam,
    #[id = "mod"]
    pub modulator: FloatParam,
    #[id = "xfade"]
    pub crossfade: FloatParam,
    #[id = "lspeed"]
    pub lfo_speed: FloatParam,
    #[id = "ldepth"]
    pub lfo_depth: FloatParam,
    #[id = "adsr"]
    pub adsr: FloatParam,
    #[id = "press"]
    pub pressure: FloatParam,
    #[id = "motion"]
    pub motion: FloatParam,
    #[id = "vib"]
    pub vibrato: FloatParam,
    #[id = "bow"]
    pub bow: BoolParam,
    #[id = "speed"]
    pub speed: FloatParam,
    #[id = "spread"]
    pub spread: FloatParam,
    #[id = "random"]
    pub randomness: FloatParam,
    pub live: Arc<LiveEdits>,
}

fn unit(name: &str, default: f32) -> FloatParam {
    FloatParam::new(name, default, FloatRange::Linear { min: 0.0, max: 1.0 })
}

impl Default for MalletsParams {
    fn default() -> Self {
        let names: Vec<&'static str> = PRESETS.to_vec();
        Self {
            preset: IntParam::new(
                "Instrument",
                0,
                IntRange::Linear {
                    min: 0,
                    max: PRESETS.len() as i32 - 1,
                },
            )
            .with_value_to_string(Arc::new(move |v| {
                names
                    .get(v.clamp(0, PRESETS.len() as i32 - 1) as usize)
                    .unwrap_or(&"?")
                    .to_string()
            })),
            hardness: unit("Hardness", 0.5),
            position: unit("Position", 0.5),
            vibrato_gain: unit("Vibrato gain", 0.0),
            vibrato_freq: unit("Vibrato frequency", 0.0),
            stick: unit("Stick mix", 0.0),
            modulator: unit("Modulator", 0.5),
            crossfade: unit("Crossfade", 0.5),
            lfo_speed: unit("LFO speed", 0.5),
            lfo_depth: unit("LFO depth", 0.0),
            adsr: unit("ADSR", 0.5),
            pressure: unit("Pressure", 0.5),
            motion: unit("Motion", 0.5),
            vibrato: unit("Vibrato", 0.5),
            bow: BoolParam::new("Bowed", false),
            speed: unit("Speed", 0.5),
            spread: unit("Spread", 0.0),
            randomness: unit("Randomness", 0.0),
            live: Arc::default(),
        }
    }
}

pub struct MangoStkMallets {
    params: Arc<MalletsParams>,
    engine: Engine,
}

impl Default for MangoStkMallets {
    fn default() -> Self {
        Self {
            params: Arc::new(MalletsParams::default()),
            engine: Engine::new(44_100.0),
        }
    }
}

impl MangoStkMallets {
    fn sync(&mut self) {
        let e = &mut self.engine;
        e.preset = self
            .params
            .preset
            .value()
            .clamp(0, PRESETS.len() as i32 - 1) as usize;
        e.hardness = self.params.hardness.value();
        e.position = self.params.position.value();
        e.vibrato_gain = self.params.vibrato_gain.value();
        e.vibrato_freq = self.params.vibrato_freq.value();
        e.stick = self.params.stick.value();
        e.modulator = self.params.modulator.value();
        e.crossfade = self.params.crossfade.value();
        e.lfo_speed = self.params.lfo_speed.value();
        e.lfo_depth = self.params.lfo_depth.value();
        e.adsr = self.params.adsr.value();
        e.pressure = self.params.pressure.value();
        e.motion = self.params.motion.value();
        e.vibrato = self.params.vibrato.value();
        e.bow = self.params.bow.value();
        e.speed = self.params.speed.value();
        e.spread = self.params.spread.value() * 255.0;
        e.randomness = self.params.randomness.value();
    }
}

impl Plugin for MangoStkMallets {
    const NAME: &'static str = "Mango Stk Mallets";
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
        Some(Box::new(editor::MalletsEditor::new(self.params.clone())))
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
                NoteEvent::NoteOn { note, velocity, .. } => self.engine.note_on(note, velocity),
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

impl ClapPlugin for MangoStkMallets {
    const CLAP_ID: &'static str = "com.chaoticmango.mango-stk-mallets";
    const CLAP_DESCRIPTION: Option<&'static str> =
        Some("Physical percussion inspired by the LMMS Mallets instrument");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[
        ClapFeature::Instrument,
        ClapFeature::Synthesizer,
        ClapFeature::Stereo,
    ];
}

impl Vst3Plugin for MangoStkMallets {
    const VST3_CLASS_ID: [u8; 16] = *b"MangoStkMallets0";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = &[
        Vst3SubCategory::Instrument,
        Vst3SubCategory::Synth,
        Vst3SubCategory::Stereo,
    ];
}

#[cfg(not(feature = "linked"))]
nih_export_clap!(MangoStkMallets);
#[cfg(not(feature = "linked"))]
nih_export_vst3!(MangoStkMallets);
os_plugkit::linked_clap_entry!(MangoStkMallets);
