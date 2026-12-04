// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Mango BitInvader: a native wavetable instrument inspired by LMMS BitInvader. Original Rust DSP and UI.

#![allow(semicolon_in_expressions_from_non_local_macros)]

mod editor;
mod engine;

use std::num::NonZeroU32;
use std::sync::Arc;

use nih_plug::prelude::*;
use os_plugkit::live::LiveEdits;

use engine::{Engine, TABLE, Wave};

#[derive(Params)]
pub struct BitParams {
    #[id = "wave"]
    pub wave: IntParam,
    #[id = "len"]
    pub length: IntParam,
    #[id = "interp"]
    pub interp: BoolParam,
    #[id = "norm"]
    pub normalize: BoolParam,
    pub live: Arc<LiveEdits>,
}

impl Default for BitParams {
    fn default() -> Self {
        let names = ["Sine", "Triangle", "Saw", "Square", "Noise", "User"];
        Self {
            wave: IntParam::new("Wave", 0, IntRange::Linear { min: 0, max: 5 })
                .with_value_to_string(Arc::new(move |v| names[v.clamp(0, 5) as usize].to_string())),
            length: IntParam::new(
                "Sample length",
                TABLE as i32,
                IntRange::Linear {
                    min: 4,
                    max: TABLE as i32,
                },
            ),
            interp: BoolParam::new("Interpolation", true),
            normalize: BoolParam::new("Normalize", false),
            live: Arc::default(),
        }
    }
}

pub struct MangoBitInvader {
    params: Arc<BitParams>,
    engine: Engine,
    seen: (i32, i32, bool, bool),
}

impl Default for MangoBitInvader {
    fn default() -> Self {
        Self {
            params: Arc::new(BitParams::default()),
            engine: Engine::new(44_100.0),
            seen: (-1, 0, false, false),
        }
    }
}

impl MangoBitInvader {
    fn sync(&mut self) {
        let now = (
            self.params.wave.value(),
            self.params.length.value(),
            self.params.interp.value(),
            self.params.normalize.value(),
        );
        if now != self.seen {
            self.engine
                .set_wave(Wave::from_i32(now.0), now.1 as usize, now.3);
            self.engine.set_interp(now.2);
            self.seen = now;
        }
    }
}

impl Plugin for MangoBitInvader {
    const NAME: &'static str = "Mango BitInvader";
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
        Some(Box::new(editor::BitEditor::new(self.params.clone())))
    }

    fn initialize(
        &mut self,
        _layout: &AudioIOLayout,
        config: &BufferConfig,
        _ctx: &mut impl InitContext<Self>,
    ) -> bool {
        self.engine = Engine::new(config.sample_rate);
        self.seen = (-1, 0, false, false);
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
        for s in 0..n {
            l[0][s] = 0.0;
            r[0][s] = 0.0;
        }
        // Events split the block, as in the other Mango instruments.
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

impl ClapPlugin for MangoBitInvader {
    const CLAP_ID: &'static str = "com.chaoticmango.mango-bitinvader";
    const CLAP_DESCRIPTION: Option<&'static str> =
        Some("Native wavetable instrument inspired by LMMS BitInvader");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[
        ClapFeature::Instrument,
        ClapFeature::Synthesizer,
        ClapFeature::Stereo,
    ];
}

impl Vst3Plugin for MangoBitInvader {
    const VST3_CLASS_ID: [u8; 16] = *b"MangoBitInvadr00";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = &[
        Vst3SubCategory::Instrument,
        Vst3SubCategory::Synth,
        Vst3SubCategory::Stereo,
    ];
}

#[cfg(not(feature = "linked"))]
nih_export_clap!(MangoBitInvader);
#[cfg(not(feature = "linked"))]
nih_export_vst3!(MangoBitInvader);
os_plugkit::linked_clap_entry!(MangoBitInvader);
