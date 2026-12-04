// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Mango Vibed: a native plucked-string physical model inspired by LMMS Vibed. Original Rust DSP
//! and UI; no LMMS code or artwork.

#![allow(semicolon_in_expressions_from_non_local_macros)]

mod editor;
mod engine;

use std::num::NonZeroU32;
use std::sync::Arc;

use nih_plug::prelude::*;
use os_plugkit::live::LiveEdits;

use engine::Engine;

#[derive(Params)]
pub struct VibedParams {
    #[id = "pick"]
    pub pick: FloatParam,
    #[id = "pickup"]
    pub pickup: FloatParam,
    #[id = "damp"]
    pub damping: FloatParam,
    #[id = "detune"]
    pub detune: FloatParam,
    #[id = "bright"]
    pub brightness: FloatParam,
    #[id = "rel"]
    pub release: FloatParam,
    #[id = "vrate"]
    pub vibrato_rate: FloatParam,
    #[id = "vdepth"]
    pub vibrato_depth: FloatParam,
    #[id = "vol"]
    pub volume: FloatParam,
    #[id = "string"]
    pub string: IntParam,
    #[id = "octave"]
    pub octave: IntParam,
    #[id = "wave"]
    pub wave: IntParam,
    #[id = "impulse"]
    pub impulse: BoolParam,
    #[id = "smooth"]
    pub smooth: BoolParam,
    #[id = "norm"]
    pub normalize: BoolParam,
    #[id = "power"]
    pub power: BoolParam,
    pub live: Arc<LiveEdits>,
}

fn unit(name: &str, default: f32) -> FloatParam {
    FloatParam::new(name, default, FloatRange::Linear { min: 0.0, max: 1.0 })
}

impl Default for VibedParams {
    fn default() -> Self {
        Self {
            pick: unit("Pick position", 0.2),
            pickup: unit("Pickup position", 0.25),
            damping: unit("Damping", 0.5),
            detune: unit("Detune", 0.0),
            brightness: unit("Brightness", 0.6),
            release: unit("Release", 0.5),
            vibrato_rate: FloatParam::new(
                "Vibrato rate",
                5.0,
                FloatRange::Linear {
                    min: 0.1,
                    max: 14.0,
                },
            ),
            vibrato_depth: unit("Vibrato depth", 0.0),
            volume: unit("Volume", 0.8),
            string: IntParam::new("String", 0, IntRange::Linear { min: 0, max: 8 }),
            octave: IntParam::new("Octave", 2, IntRange::Linear { min: 0, max: 8 }),
            wave: IntParam::new("Excitation", 0, IntRange::Linear { min: 0, max: 5 }),
            impulse: BoolParam::new("Impulse", false),
            smooth: BoolParam::new("Smooth", false),
            normalize: BoolParam::new("Normalize", false),
            power: BoolParam::new("Enable string", true),
            live: Arc::default(),
        }
    }
}

pub struct MangoVibed {
    params: Arc<VibedParams>,
    engine: Engine,
}

impl Default for MangoVibed {
    fn default() -> Self {
        Self {
            params: Arc::new(VibedParams::default()),
            engine: Engine::new(44_100.0),
        }
    }
}

impl MangoVibed {
    fn sync(&mut self) {
        let e = &mut self.engine;
        e.pick = self.params.pick.value();
        e.pickup = self.params.pickup.value();
        e.damping = self.params.damping.value();
        e.detune = self.params.detune.value();
        e.brightness = self.params.brightness.value();
        e.release = self.params.release.value();
        e.vibrato_rate = self.params.vibrato_rate.value();
        e.vibrato_depth = self.params.vibrato_depth.value();
        e.volume = self.params.volume.value();
        e.string = self.params.string.value().clamp(0, 8) as usize;
        e.octave = self.params.octave.value().clamp(0, 8);
        e.wave = self.params.wave.value().clamp(0, 5) as usize;
        e.impulse = self.params.impulse.value();
        e.smooth = self.params.smooth.value();
        e.normalize = self.params.normalize.value();
        e.power = self.params.power.value();
    }
}

impl Plugin for MangoVibed {
    const NAME: &'static str = "Mango Vibed";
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
        Some(Box::new(editor::VibedEditor::new(self.params.clone())))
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

impl ClapPlugin for MangoVibed {
    const CLAP_ID: &'static str = "com.chaoticmango.mango-vibed";
    const CLAP_DESCRIPTION: Option<&'static str> =
        Some("Native plucked-string physical model inspired by LMMS Vibed");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[
        ClapFeature::Instrument,
        ClapFeature::Synthesizer,
        ClapFeature::Stereo,
    ];
}

impl Vst3Plugin for MangoVibed {
    const VST3_CLASS_ID: [u8; 16] = *b"MangoVibed000000";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = &[
        Vst3SubCategory::Instrument,
        Vst3SubCategory::Synth,
        Vst3SubCategory::Stereo,
    ];
}

#[cfg(not(feature = "linked"))]
nih_export_clap!(MangoVibed);
#[cfg(not(feature = "linked"))]
nih_export_vst3!(MangoVibed);
os_plugkit::linked_clap_entry!(MangoVibed);
