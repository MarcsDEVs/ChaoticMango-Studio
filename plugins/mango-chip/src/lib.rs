// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Mango Chip: three separate chiptune instruments inspired by LMMS Nes, Sid and FreeBoy. Original
//! Rust DSP and UI; no LMMS or emulator code is copied. Each family is its own plugin entry.

#![allow(semicolon_in_expressions_from_non_local_macros)]

mod editor;
mod engine;

use std::num::NonZeroU32;
use std::sync::Arc;

use nih_plug::prelude::*;
use os_plugkit::live::LiveEdits;

use engine::{CHANNELS, Engine};

#[derive(Params)]
pub struct ChipParams {
    #[id = "chan"]
    pub channel: IntParam,
    #[id = "duty"]
    pub duty: FloatParam,
    #[id = "arp"]
    pub arp: FloatParam,
    #[id = "vib"]
    pub vibrato: FloatParam,
    #[id = "dec"]
    pub decay: FloatParam,
    #[id = "vol"]
    pub volume: FloatParam,
    pub live: Arc<LiveEdits>,
}

fn unit(name: &str, default: f32) -> FloatParam {
    FloatParam::new(name, default, FloatRange::Linear { min: 0.0, max: 1.0 })
}

impl Default for ChipParams {
    fn default() -> Self {
        let channels: Vec<&'static str> = CHANNELS.to_vec();
        Self {
            channel: IntParam::new(
                "Channel",
                0,
                IntRange::Linear {
                    min: 0,
                    max: CHANNELS.len() as i32 - 1,
                },
            )
            .with_value_to_string(Arc::new(move |v| {
                channels
                    .get(v.clamp(0, CHANNELS.len() as i32 - 1) as usize)
                    .unwrap_or(&"?")
                    .to_string()
            })),
            duty: unit("Duty", 0.5),
            arp: unit("Arpeggio", 0.0),
            vibrato: unit("Vibrato", 0.0),
            decay: unit("Decay", 0.5),
            volume: unit("Volume", 0.8),
            live: Arc::default(),
        }
    }
}

impl ChipParams {
    /// Copies the live controls into the engine, with the fixed chip family of this plugin.
    fn apply(&self, engine: &mut Engine, family: i32) {
        engine.chip = family;
        engine.channel = self.channel.value();
        engine.duty = self.duty.value();
        engine.arp_amount = self.arp.value() * 12.0;
        engine.vibrato = self.vibrato.value();
        engine.decay = self.decay.value();
        engine.volume = self.volume.value();
    }
}

/// One chiptune family. The three modules are separate CLAP/VST3 plugins, not modes of one rack.
macro_rules! chip_plugin {
    ($module:ident, $ty:ident, $name:literal, $id:literal, $class:expr, $family:expr, $desc:literal) => {
        pub mod $module {
            use super::*;

            pub struct $ty {
                params: Arc<ChipParams>,
                engine: Engine,
            }

            impl Default for $ty {
                fn default() -> Self {
                    Self {
                        params: Arc::new(ChipParams::default()),
                        engine: Engine::new(44_100.0),
                    }
                }
            }

            impl $ty {
                fn sync(&mut self) {
                    let params = self.params.clone();
                    params.apply(&mut self.engine, $family);
                }
            }

            impl Plugin for $ty {
                const NAME: &'static str = $name;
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

                fn editor(
                    &mut self,
                    _async_executor: AsyncExecutor<Self>,
                ) -> Option<Box<dyn Editor>> {
                    Some(Box::new(editor::ChipEditor::new(
                        self.params.clone(),
                        $family,
                    )))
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
                                self.engine.note_on(note, velocity)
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

            impl ClapPlugin for $ty {
                const CLAP_ID: &'static str = $id;
                const CLAP_DESCRIPTION: Option<&'static str> = Some($desc);
                const CLAP_MANUAL_URL: Option<&'static str> = None;
                const CLAP_SUPPORT_URL: Option<&'static str> = None;
                const CLAP_FEATURES: &'static [ClapFeature] = &[
                    ClapFeature::Instrument,
                    ClapFeature::Synthesizer,
                    ClapFeature::Stereo,
                ];
            }

            impl Vst3Plugin for $ty {
                const VST3_CLASS_ID: [u8; 16] = $class;
                const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = &[
                    Vst3SubCategory::Instrument,
                    Vst3SubCategory::Synth,
                    Vst3SubCategory::Stereo,
                ];
            }

            os_plugkit::linked_clap_entry!($ty);
        }
    };
}

chip_plugin!(
    nes,
    MangoNes,
    "Mango NES",
    "com.chaoticmango.mango-nes",
    *b"MangoNes00000000",
    0,
    "Native NES-style chiptune instrument inspired by LMMS Nes"
);
chip_plugin!(
    gameboy,
    MangoGameBoy,
    "Mango Game Boy",
    "com.chaoticmango.mango-gameboy",
    *b"MangoGameBoy0000",
    1,
    "Native Game Boy-style chiptune instrument inspired by LMMS FreeBoy"
);
chip_plugin!(
    sid,
    MangoSid,
    "Mango SID",
    "com.chaoticmango.mango-sid",
    *b"MangoSid00000000",
    2,
    "Native SID-style chiptune instrument inspired by LMMS Sid"
);
