// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Mango Organic: a native additive organ inspired by LMMS Organic. Original Rust DSP and UI.

#![allow(semicolon_in_expressions_from_non_local_macros)]

mod editor;
mod engine;

use std::num::NonZeroU32;
use std::sync::Arc;

use nih_plug::prelude::*;
use os_plugkit::live::LiveEdits;

use engine::{Engine, WAVES};

#[derive(Params)]
pub struct OrganicParams {
    #[id = "h1"]
    pub h1: FloatParam,
    #[id = "h2"]
    pub h2: FloatParam,
    #[id = "h3"]
    pub h3: FloatParam,
    #[id = "h4"]
    pub h4: FloatParam,
    #[id = "h5"]
    pub h5: FloatParam,
    #[id = "h6"]
    pub h6: FloatParam,
    #[id = "h7"]
    pub h7: FloatParam,
    #[id = "h8"]
    pub h8: FloatParam,
    #[id = "wave"]
    pub wave: IntParam,
    #[id = "atk"]
    pub attack: FloatParam,
    #[id = "rel"]
    pub release: FloatParam,
    #[id = "det"]
    pub detune: FloatParam,
    #[id = "vol"]
    pub volume: FloatParam,
    pub live: Arc<LiveEdits>,
}

fn unit(name: &str, default: f32) -> FloatParam {
    FloatParam::new(name, default, FloatRange::Linear { min: 0.0, max: 1.0 })
}

impl Default for OrganicParams {
    fn default() -> Self {
        let names: Vec<&'static str> = WAVES.to_vec();
        Self {
            h1: unit("1st harmonic", 0.9),
            h2: unit("2nd harmonic", 0.5),
            h3: unit("3rd harmonic", 0.25),
            h4: unit("4th harmonic", 0.0),
            h5: unit("5th harmonic", 0.0),
            h6: unit("6th harmonic", 0.0),
            h7: unit("7th harmonic", 0.0),
            h8: unit("8th harmonic", 0.0),
            wave: IntParam::new(
                "Waveform",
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
            attack: unit("Attack", 0.01),
            release: unit("Release", 0.4),
            detune: unit("Detune", 0.15),
            volume: unit("Volume", 0.8),
            live: Arc::default(),
        }
    }
}

pub struct MangoOrganic {
    params: Arc<OrganicParams>,
    engine: Engine,
}

impl Default for MangoOrganic {
    fn default() -> Self {
        Self {
            params: Arc::new(OrganicParams::default()),
            engine: Engine::new(44_100.0),
        }
    }
}

impl MangoOrganic {
    fn sync(&mut self) {
        let e = &mut self.engine;
        e.harmonics = [
            self.params.h1.value(),
            self.params.h2.value(),
            self.params.h3.value(),
            self.params.h4.value(),
            self.params.h5.value(),
            self.params.h6.value(),
            self.params.h7.value(),
            self.params.h8.value(),
        ];
        e.wave = self.params.wave.value();
        e.attack = self.params.attack.value();
        e.release = self.params.release.value();
        e.detune = self.params.detune.value();
        e.volume = self.params.volume.value();
    }
}

impl Plugin for MangoOrganic {
    const NAME: &'static str = "Mango Organic";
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
        Some(Box::new(editor::OrganicEditor::new(self.params.clone())))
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

impl ClapPlugin for MangoOrganic {
    const CLAP_ID: &'static str = "com.chaoticmango.mango-organic";
    const CLAP_DESCRIPTION: Option<&'static str> =
        Some("Native additive organ inspired by LMMS Organic");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[
        ClapFeature::Instrument,
        ClapFeature::Synthesizer,
        ClapFeature::Stereo,
    ];
}

impl Vst3Plugin for MangoOrganic {
    const VST3_CLASS_ID: [u8; 16] = *b"MangoOrganic0000";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = &[
        Vst3SubCategory::Instrument,
        Vst3SubCategory::Synth,
        Vst3SubCategory::Stereo,
    ];
}

#[cfg(not(feature = "linked"))]
nih_export_clap!(MangoOrganic);
#[cfg(not(feature = "linked"))]
nih_export_vst3!(MangoOrganic);
os_plugkit::linked_clap_entry!(MangoOrganic);
