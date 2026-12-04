// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Mango Xpressive: a native expression synth inspired by LMMS Xpressive. Three wave-table
//! expressions and two output expressions are compiled to bounded postfix programs and evaluated
//! per voice with `t`, `f`, `rel`, `trel`, `A1`…`A3`, `last()`, `integrate()` and deterministic
//! random vectors. Original Rust DSP and UI; no LMMS code, tables or presets are copied.

#![allow(semicolon_in_expressions_from_non_local_macros)]

mod editor;
mod engine;

use std::num::NonZeroU32;
use std::sync::{Arc, Mutex, RwLock};

use nih_plug::prelude::*;
use os_plugkit::live::LiveEdits;

use engine::{CompiledSet, Controls, Engine, Texts};

/// What the editor and the audio thread share beyond the parameters: preview keys and the latest compiled
/// expression set. The editor builds tables and programs; the audio thread only takes the finished set.
#[derive(Default)]
pub struct Shared {
    pub previews: Mutex<Vec<(u8, bool)>>,
    pub compiled: Mutex<Option<CompiledSet>>,
}

#[derive(Params)]
pub struct XpressiveParams {
    /// The five expression texts. Plain strings, persisted with the plugin state.
    #[persist = "xpressive-texts"]
    pub texts: Arc<RwLock<Texts>>,

    #[id = "a1"]
    pub a1: FloatParam,
    #[id = "a2"]
    pub a2: FloatParam,
    #[id = "a3"]
    pub a3: FloatParam,
    #[id = "pan1"]
    pub pan1: FloatParam,
    #[id = "pan2"]
    pub pan2: FloatParam,
    #[id = "rel"]
    pub rel: FloatParam,
    #[id = "s1"]
    pub smooth1: FloatParam,
    #[id = "s2"]
    pub smooth2: FloatParam,
    #[id = "s3"]
    pub smooth3: FloatParam,
    #[id = "i1"]
    pub interp1: BoolParam,
    #[id = "i2"]
    pub interp2: BoolParam,
    #[id = "i3"]
    pub interp3: BoolParam,

    pub live: Arc<LiveEdits>,
}

fn macro_knob(name: &str) -> FloatParam {
    FloatParam::new(
        name,
        1.0,
        FloatRange::Linear {
            min: -1.0,
            max: 1.0,
        },
    )
}

fn pan_knob(name: &str, default: f32) -> FloatParam {
    FloatParam::new(
        name,
        default,
        FloatRange::Linear {
            min: -1.0,
            max: 1.0,
        },
    )
}

fn smooth_knob(name: &str) -> FloatParam {
    FloatParam::new(
        name,
        0.0,
        FloatRange::Linear {
            min: 0.0,
            max: 70.0,
        },
    )
    .with_step_size(1.0)
}

impl Default for XpressiveParams {
    fn default() -> Self {
        Self {
            texts: Arc::new(RwLock::new(Texts::default())),
            a1: macro_knob("A1"),
            a2: macro_knob("A2"),
            a3: macro_knob("A3"),
            pan1: pan_knob("Panning 1", 1.0),
            pan2: pan_knob("Panning 2", -1.0),
            rel: FloatParam::new(
                "Release transition",
                50.0,
                FloatRange::Linear {
                    min: 0.0,
                    max: 500.0,
                },
            )
            .with_unit(" ms")
            .with_step_size(1.0),
            smooth1: smooth_knob("W1 smoothing"),
            smooth2: smooth_knob("W2 smoothing"),
            smooth3: smooth_knob("W3 smoothing"),
            interp1: BoolParam::new("W1 interpolate", false),
            interp2: BoolParam::new("W2 interpolate", false),
            interp3: BoolParam::new("W3 interpolate", false),
            live: Arc::default(),
        }
    }
}

impl XpressiveParams {
    fn controls(&self) -> Controls {
        Controls {
            a1: self.a1.value(),
            a2: self.a2.value(),
            a3: self.a3.value(),
            pan1: self.pan1.value(),
            pan2: self.pan2.value(),
            release_ms: self.rel.value(),
        }
    }

    fn wave_options(&self) -> ([f32; 3], [bool; 3]) {
        (
            [
                self.smooth1.value(),
                self.smooth2.value(),
                self.smooth3.value(),
            ],
            [
                self.interp1.value(),
                self.interp2.value(),
                self.interp3.value(),
            ],
        )
    }
}

pub struct MangoXpressive {
    params: Arc<XpressiveParams>,
    shared: Arc<Shared>,
    engine: Engine,
}

impl Default for MangoXpressive {
    fn default() -> Self {
        Self {
            params: Arc::new(XpressiveParams::default()),
            shared: Arc::default(),
            engine: Engine::new(44_100.0),
        }
    }
}

impl Plugin for MangoXpressive {
    const NAME: &'static str = "Mango Xpressive";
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
        Some(Box::new(editor::XpressiveEditor::new(
            self.params.clone(),
            self.shared.clone(),
        )))
    }

    fn initialize(
        &mut self,
        _layout: &AudioIOLayout,
        config: &BufferConfig,
        _ctx: &mut impl InitContext<Self>,
    ) -> bool {
        self.engine = Engine::new(config.sample_rate);
        if let Ok(texts) = self.params.texts.read() {
            let (smooth, interp) = self.params.wave_options();
            self.engine.refresh(&texts, smooth, interp);
        }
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
        if let Ok(mut slot) = self.shared.compiled.try_lock() {
            if let Some(compiled) = slot.take() {
                self.engine.install(compiled);
            }
        }
        if let Ok(mut q) = self.shared.previews.try_lock() {
            for (note, on) in q.drain(..) {
                if on {
                    self.engine.note_on(note, 1.0);
                } else {
                    self.engine.note_off(note);
                }
            }
        }
        let controls = self.params.controls();
        let tempo = ctx.transport().tempo.filter(|t| *t > 0.0).unwrap_or(120.0) as f32;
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
                self.engine
                    .process(&mut l[0][at..t], &mut r[0][at..t], tempo, &controls);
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
            self.engine
                .process(&mut l[0][at..n], &mut r[0][at..n], tempo, &controls);
        }
        ProcessStatus::KeepAlive
    }
}

impl ClapPlugin for MangoXpressive {
    const CLAP_ID: &'static str = "com.chaoticmango.mango-xpressive";
    const CLAP_DESCRIPTION: Option<&'static str> =
        Some("Expression synth with three wave tables and two output formulas");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[
        ClapFeature::Instrument,
        ClapFeature::Synthesizer,
        ClapFeature::Stereo,
    ];
}

impl Vst3Plugin for MangoXpressive {
    const VST3_CLASS_ID: [u8; 16] = *b"MangoXpressive00";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = &[
        Vst3SubCategory::Instrument,
        Vst3SubCategory::Synth,
        Vst3SubCategory::Stereo,
    ];
}

#[cfg(not(feature = "linked"))]
nih_export_clap!(MangoXpressive);
#[cfg(not(feature = "linked"))]
nih_export_vst3!(MangoXpressive);
os_plugkit::linked_clap_entry!(MangoXpressive);
