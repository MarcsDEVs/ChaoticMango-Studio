// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Mango Monstro: a native three-oscillator semi-modular synth inspired by LMMS Monstro.
//! Original Rust DSP and UI; no LMMS code, tables or presets are copied.

#![allow(semicolon_in_expressions_from_non_local_macros)]

mod editor;
mod engine;

use std::num::NonZeroU32;
use std::sync::Arc;

use nih_plug::prelude::*;
use os_plugkit::live::LiveEdits;

use engine::{
    Engine, EnvSettings, LFO_WAVES, LfoSettings, MODS, Osc1Settings, Osc2Settings, Osc3Settings,
    Settings, WAVES,
};

#[derive(Params)]
pub struct MonstroParams {
    #[id = "o1vol"]
    pub o1_vol: FloatParam,
    #[id = "o1pan"]
    pub o1_pan: FloatParam,
    #[id = "o1crs"]
    pub o1_coarse: FloatParam,
    #[id = "o1ftl"]
    pub o1_fine_l: FloatParam,
    #[id = "o1ftr"]
    pub o1_fine_r: FloatParam,
    #[id = "o1spo"]
    pub o1_spo: FloatParam,
    #[id = "o1pw"]
    pub o1_pw: FloatParam,
    #[id = "o1ssr"]
    pub o1_sync_rise: BoolParam,
    #[id = "o1ssf"]
    pub o1_sync_fall: BoolParam,

    #[id = "o2vol"]
    pub o2_vol: FloatParam,
    #[id = "o2pan"]
    pub o2_pan: FloatParam,
    #[id = "o2crs"]
    pub o2_coarse: FloatParam,
    #[id = "o2ftl"]
    pub o2_fine_l: FloatParam,
    #[id = "o2ftr"]
    pub o2_fine_r: FloatParam,
    #[id = "o2spo"]
    pub o2_spo: FloatParam,
    #[id = "o2wav"]
    pub o2_wave: IntParam,
    #[id = "o2syn"]
    pub o2_sync_hard: BoolParam,
    #[id = "o2synr"]
    pub o2_sync_reverse: BoolParam,

    #[id = "o3vol"]
    pub o3_vol: FloatParam,
    #[id = "o3pan"]
    pub o3_pan: FloatParam,
    #[id = "o3crs"]
    pub o3_coarse: FloatParam,
    #[id = "o3spo"]
    pub o3_spo: FloatParam,
    #[id = "o3sub"]
    pub o3_sub: FloatParam,
    #[id = "o3wav1"]
    pub o3_wave1: IntParam,
    #[id = "o3wav2"]
    pub o3_wave2: IntParam,
    #[id = "o3syn"]
    pub o3_sync_hard: BoolParam,
    #[id = "o3synr"]
    pub o3_sync_reverse: BoolParam,

    #[id = "l1wav"]
    pub l1_wave: IntParam,
    #[id = "l1att"]
    pub l1_att: FloatParam,
    #[id = "l1rat"]
    pub l1_rate: FloatParam,
    #[id = "l1phs"]
    pub l1_phase: FloatParam,
    #[id = "l2wav"]
    pub l2_wave: IntParam,
    #[id = "l2att"]
    pub l2_att: FloatParam,
    #[id = "l2rat"]
    pub l2_rate: FloatParam,
    #[id = "l2phs"]
    pub l2_phase: FloatParam,

    #[id = "e1pre"]
    pub e1_pre: FloatParam,
    #[id = "e1att"]
    pub e1_att: FloatParam,
    #[id = "e1hol"]
    pub e1_hold: FloatParam,
    #[id = "e1dec"]
    pub e1_dec: FloatParam,
    #[id = "e1sus"]
    pub e1_sus: FloatParam,
    #[id = "e1rel"]
    pub e1_rel: FloatParam,
    #[id = "e1slo"]
    pub e1_slope: FloatParam,
    #[id = "e2pre"]
    pub e2_pre: FloatParam,
    #[id = "e2att"]
    pub e2_att: FloatParam,
    #[id = "e2hol"]
    pub e2_hold: FloatParam,
    #[id = "e2dec"]
    pub e2_dec: FloatParam,
    #[id = "e2sus"]
    pub e2_sus: FloatParam,
    #[id = "e2rel"]
    pub e2_rel: FloatParam,
    #[id = "e2slo"]
    pub e2_slope: FloatParam,

    #[id = "o23mo"]
    pub o23_mod: IntParam,

    #[id = "v1e1"]
    pub v1e1: FloatParam,
    #[id = "v1e2"]
    pub v1e2: FloatParam,
    #[id = "v1l1"]
    pub v1l1: FloatParam,
    #[id = "v1l2"]
    pub v1l2: FloatParam,
    #[id = "v2e1"]
    pub v2e1: FloatParam,
    #[id = "v2e2"]
    pub v2e2: FloatParam,
    #[id = "v2l1"]
    pub v2l1: FloatParam,
    #[id = "v2l2"]
    pub v2l2: FloatParam,
    #[id = "v3e1"]
    pub v3e1: FloatParam,
    #[id = "v3e2"]
    pub v3e2: FloatParam,
    #[id = "v3l1"]
    pub v3l1: FloatParam,
    #[id = "v3l2"]
    pub v3l2: FloatParam,
    #[id = "p1e1"]
    pub p1e1: FloatParam,
    #[id = "p1e2"]
    pub p1e2: FloatParam,
    #[id = "p1l1"]
    pub p1l1: FloatParam,
    #[id = "p1l2"]
    pub p1l2: FloatParam,
    #[id = "p2e1"]
    pub p2e1: FloatParam,
    #[id = "p2e2"]
    pub p2e2: FloatParam,
    #[id = "p2l1"]
    pub p2l1: FloatParam,
    #[id = "p2l2"]
    pub p2l2: FloatParam,
    #[id = "p3e1"]
    pub p3e1: FloatParam,
    #[id = "p3e2"]
    pub p3e2: FloatParam,
    #[id = "p3l1"]
    pub p3l1: FloatParam,
    #[id = "p3l2"]
    pub p3l2: FloatParam,
    #[id = "f1e1"]
    pub f1e1: FloatParam,
    #[id = "f1e2"]
    pub f1e2: FloatParam,
    #[id = "f1l1"]
    pub f1l1: FloatParam,
    #[id = "f1l2"]
    pub f1l2: FloatParam,
    #[id = "f2e1"]
    pub f2e1: FloatParam,
    #[id = "f2e2"]
    pub f2e2: FloatParam,
    #[id = "f2l1"]
    pub f2l1: FloatParam,
    #[id = "f2l2"]
    pub f2l2: FloatParam,
    #[id = "f3e1"]
    pub f3e1: FloatParam,
    #[id = "f3e2"]
    pub f3e2: FloatParam,
    #[id = "f3l1"]
    pub f3l1: FloatParam,
    #[id = "f3l2"]
    pub f3l2: FloatParam,
    #[id = "w1e1"]
    pub w1e1: FloatParam,
    #[id = "w1e2"]
    pub w1e2: FloatParam,
    #[id = "w1l1"]
    pub w1l1: FloatParam,
    #[id = "w1l2"]
    pub w1l2: FloatParam,
    #[id = "s3e1"]
    pub s3e1: FloatParam,
    #[id = "s3e2"]
    pub s3e2: FloatParam,
    #[id = "s3l1"]
    pub s3l1: FloatParam,
    #[id = "s3l2"]
    pub s3l2: FloatParam,

    pub live: Arc<LiveEdits>,
}

fn unit(name: &str, default: f32) -> FloatParam {
    FloatParam::new(name, default, FloatRange::Linear { min: 0.0, max: 1.0 })
}

fn kn(name: &str, default: f32, min: f32, max: f32) -> FloatParam {
    FloatParam::new(name, default, FloatRange::Linear { min, max })
}

fn ms(name: &str, default: f32, max: f32) -> FloatParam {
    FloatParam::new(name, default, FloatRange::Linear { min: 0.0, max }).with_unit(" ms")
}

fn pct(name: &str, default: f32) -> FloatParam {
    kn(name, default, 0.0, 200.0).with_unit("%")
}

fn pan(name: &str) -> FloatParam {
    kn(name, 0.0, -100.0, 100.0)
}

fn semis(name: &str) -> FloatParam {
    kn(name, 0.0, -24.0, 24.0).with_step_size(1.0)
}

fn cents(name: &str) -> FloatParam {
    kn(name, 0.0, -100.0, 100.0).with_step_size(1.0)
}

fn degrees(name: &str) -> FloatParam {
    kn(name, 0.0, -180.0, 180.0)
}

fn wave(name: &str, default: i32) -> IntParam {
    IntParam::new(
        name,
        default,
        IntRange::Linear {
            min: 0,
            max: WAVES.len() as i32 - 1,
        },
    )
    .with_value_to_string(Arc::new(|v: i32| {
        WAVES
            .get(v.clamp(0, WAVES.len() as i32 - 1) as usize)
            .unwrap_or(&"?")
            .to_string()
    }))
}

fn lfo_wave(name: &str) -> IntParam {
    IntParam::new(
        name,
        0,
        IntRange::Linear {
            min: 0,
            max: LFO_WAVES.len() as i32 - 1,
        },
    )
    .with_value_to_string(Arc::new(|v: i32| {
        LFO_WAVES
            .get(v.clamp(0, LFO_WAVES.len() as i32 - 1) as usize)
            .unwrap_or(&"?")
            .to_string()
    }))
}

fn matrix(name: &str) -> FloatParam {
    kn(name, 0.0, -1.0, 1.0)
}

fn on(name: &str) -> BoolParam {
    BoolParam::new(name, false)
}

impl Default for MonstroParams {
    fn default() -> Self {
        Self {
            o1_vol: pct("Osc 1 volume", 33.0),
            o1_pan: pan("Osc 1 panning"),
            o1_coarse: semis("Osc 1 coarse"),
            o1_fine_l: cents("Osc 1 fine left"),
            o1_fine_r: cents("Osc 1 fine right"),
            o1_spo: degrees("Osc 1 stereo phase"),
            o1_pw: kn("Osc 1 pulse width", 50.0, 0.25, 99.75).with_unit("%"),
            o1_sync_rise: on("Osc 1 sync send on rise"),
            o1_sync_fall: on("Osc 1 sync send on fall"),

            o2_vol: pct("Osc 2 volume", 33.0),
            o2_pan: pan("Osc 2 panning"),
            o2_coarse: semis("Osc 2 coarse"),
            o2_fine_l: cents("Osc 2 fine left"),
            o2_fine_r: cents("Osc 2 fine right"),
            o2_spo: degrees("Osc 2 stereo phase"),
            o2_wave: wave("Osc 2 waveform", 0),
            o2_sync_hard: on("Osc 2 sync hard"),
            o2_sync_reverse: on("Osc 2 sync reverse"),

            o3_vol: pct("Osc 3 volume", 33.0),
            o3_pan: pan("Osc 3 panning"),
            o3_coarse: semis("Osc 3 coarse"),
            o3_spo: degrees("Osc 3 stereo phase"),
            o3_sub: kn("Osc 3 sub mix", 0.0, -100.0, 100.0),
            o3_wave1: wave("Osc 3 waveform 1", 0),
            o3_wave2: wave("Osc 3 waveform 2", 0),
            o3_sync_hard: on("Osc 3 sync hard"),
            o3_sync_reverse: on("Osc 3 sync reverse"),

            l1_wave: lfo_wave("LFO 1 waveform"),
            l1_att: ms("LFO 1 attack", 0.0, 2000.0),
            l1_rate: ms("LFO 1 rate", 1.0, 10_000.0),
            l1_phase: degrees("LFO 1 phase"),
            l2_wave: lfo_wave("LFO 2 waveform"),
            l2_att: ms("LFO 2 attack", 0.0, 2000.0),
            l2_rate: ms("LFO 2 rate", 1.0, 10_000.0),
            l2_phase: degrees("LFO 2 phase"),

            e1_pre: ms("Env 1 pre-delay", 0.0, 2000.0),
            e1_att: ms("Env 1 attack", 0.0, 2000.0),
            e1_hold: ms("Env 1 hold", 0.0, 4000.0),
            e1_dec: ms("Env 1 decay", 0.0, 4000.0),
            e1_sus: unit("Env 1 sustain", 1.0),
            e1_rel: ms("Env 1 release", 0.0, 4000.0),
            e1_slope: kn("Env 1 slope", 0.0, -1.0, 1.0),
            e2_pre: ms("Env 2 pre-delay", 0.0, 2000.0),
            e2_att: ms("Env 2 attack", 0.0, 2000.0),
            e2_hold: ms("Env 2 hold", 0.0, 4000.0),
            e2_dec: ms("Env 2 decay", 0.0, 4000.0),
            e2_sus: unit("Env 2 sustain", 1.0),
            e2_rel: ms("Env 2 release", 0.0, 4000.0),
            e2_slope: kn("Env 2 slope", 0.0, -1.0, 1.0),

            o23_mod: IntParam::new("Osc 2+3 modulation", 0, IntRange::Linear { min: 0, max: 3 })
                .with_value_to_string(Arc::new(|v: i32| {
                    MODS.get(v.clamp(0, 3) as usize).unwrap_or(&"?").to_string()
                })),

            v1e1: matrix("Osc 1 volume env 1"),
            v1e2: matrix("Osc 1 volume env 2"),
            v1l1: matrix("Osc 1 volume LFO 1"),
            v1l2: matrix("Osc 1 volume LFO 2"),
            v2e1: matrix("Osc 2 volume env 1"),
            v2e2: matrix("Osc 2 volume env 2"),
            v2l1: matrix("Osc 2 volume LFO 1"),
            v2l2: matrix("Osc 2 volume LFO 2"),
            v3e1: matrix("Osc 3 volume env 1"),
            v3e2: matrix("Osc 3 volume env 2"),
            v3l1: matrix("Osc 3 volume LFO 1"),
            v3l2: matrix("Osc 3 volume LFO 2"),
            p1e1: matrix("Osc 1 phase env 1"),
            p1e2: matrix("Osc 1 phase env 2"),
            p1l1: matrix("Osc 1 phase LFO 1"),
            p1l2: matrix("Osc 1 phase LFO 2"),
            p2e1: matrix("Osc 2 phase env 1"),
            p2e2: matrix("Osc 2 phase env 2"),
            p2l1: matrix("Osc 2 phase LFO 1"),
            p2l2: matrix("Osc 2 phase LFO 2"),
            p3e1: matrix("Osc 3 phase env 1"),
            p3e2: matrix("Osc 3 phase env 2"),
            p3l1: matrix("Osc 3 phase LFO 1"),
            p3l2: matrix("Osc 3 phase LFO 2"),
            f1e1: matrix("Osc 1 pitch env 1"),
            f1e2: matrix("Osc 1 pitch env 2"),
            f1l1: matrix("Osc 1 pitch LFO 1"),
            f1l2: matrix("Osc 1 pitch LFO 2"),
            f2e1: matrix("Osc 2 pitch env 1"),
            f2e2: matrix("Osc 2 pitch env 2"),
            f2l1: matrix("Osc 2 pitch LFO 1"),
            f2l2: matrix("Osc 2 pitch LFO 2"),
            f3e1: matrix("Osc 3 pitch env 1"),
            f3e2: matrix("Osc 3 pitch env 2"),
            f3l1: matrix("Osc 3 pitch LFO 1"),
            f3l2: matrix("Osc 3 pitch LFO 2"),
            w1e1: matrix("Osc 1 pulse width env 1"),
            w1e2: matrix("Osc 1 pulse width env 2"),
            w1l1: matrix("Osc 1 pulse width LFO 1"),
            w1l2: matrix("Osc 1 pulse width LFO 2"),
            s3e1: matrix("Osc 3 sub env 1"),
            s3e2: matrix("Osc 3 sub env 2"),
            s3l1: matrix("Osc 3 sub LFO 1"),
            s3l2: matrix("Osc 3 sub LFO 2"),

            live: Arc::default(),
        }
    }
}

impl MonstroParams {
    fn settings(&self) -> Settings {
        Settings {
            o1: Osc1Settings {
                vol: self.o1_vol.value(),
                pan: self.o1_pan.value(),
                coarse: self.o1_coarse.value(),
                fine_l: self.o1_fine_l.value(),
                fine_r: self.o1_fine_r.value(),
                stereo_phase: self.o1_spo.value(),
                pw: self.o1_pw.value(),
                sync_rise: self.o1_sync_rise.value(),
                sync_fall: self.o1_sync_fall.value(),
            },
            o2: Osc2Settings {
                vol: self.o2_vol.value(),
                pan: self.o2_pan.value(),
                coarse: self.o2_coarse.value(),
                fine_l: self.o2_fine_l.value(),
                fine_r: self.o2_fine_r.value(),
                stereo_phase: self.o2_spo.value(),
                wave: self.o2_wave.value().clamp(0, WAVES.len() as i32 - 1) as usize,
                sync_hard: self.o2_sync_hard.value(),
                sync_reverse: self.o2_sync_reverse.value(),
            },
            o3: Osc3Settings {
                vol: self.o3_vol.value(),
                pan: self.o3_pan.value(),
                coarse: self.o3_coarse.value(),
                stereo_phase: self.o3_spo.value(),
                sub: self.o3_sub.value(),
                wave1: self.o3_wave1.value().clamp(0, WAVES.len() as i32 - 1) as usize,
                wave2: self.o3_wave2.value().clamp(0, WAVES.len() as i32 - 1) as usize,
                sync_hard: self.o3_sync_hard.value(),
                sync_reverse: self.o3_sync_reverse.value(),
            },
            lfo: [
                LfoSettings {
                    wave: self.l1_wave.value().clamp(0, LFO_WAVES.len() as i32 - 1) as usize,
                    att: self.l1_att.value(),
                    rate: self.l1_rate.value(),
                    phase: self.l1_phase.value(),
                },
                LfoSettings {
                    wave: self.l2_wave.value().clamp(0, LFO_WAVES.len() as i32 - 1) as usize,
                    att: self.l2_att.value(),
                    rate: self.l2_rate.value(),
                    phase: self.l2_phase.value(),
                },
            ],
            env: [
                EnvSettings {
                    pre: self.e1_pre.value(),
                    att: self.e1_att.value(),
                    hold: self.e1_hold.value(),
                    dec: self.e1_dec.value(),
                    sus: self.e1_sus.value(),
                    rel: self.e1_rel.value(),
                    slope: self.e1_slope.value(),
                },
                EnvSettings {
                    pre: self.e2_pre.value(),
                    att: self.e2_att.value(),
                    hold: self.e2_hold.value(),
                    dec: self.e2_dec.value(),
                    sus: self.e2_sus.value(),
                    rel: self.e2_rel.value(),
                    slope: self.e2_slope.value(),
                },
            ],
            o23_mod: self.o23_mod.value().clamp(0, MODS.len() as i32 - 1) as usize,
            matrix: [
                [
                    self.v1e1.value(),
                    self.v1e2.value(),
                    self.v1l1.value(),
                    self.v1l2.value(),
                ],
                [
                    self.v2e1.value(),
                    self.v2e2.value(),
                    self.v2l1.value(),
                    self.v2l2.value(),
                ],
                [
                    self.v3e1.value(),
                    self.v3e2.value(),
                    self.v3l1.value(),
                    self.v3l2.value(),
                ],
                [
                    self.p1e1.value(),
                    self.p1e2.value(),
                    self.p1l1.value(),
                    self.p1l2.value(),
                ],
                [
                    self.p2e1.value(),
                    self.p2e2.value(),
                    self.p2l1.value(),
                    self.p2l2.value(),
                ],
                [
                    self.p3e1.value(),
                    self.p3e2.value(),
                    self.p3l1.value(),
                    self.p3l2.value(),
                ],
                [
                    self.f1e1.value(),
                    self.f1e2.value(),
                    self.f1l1.value(),
                    self.f1l2.value(),
                ],
                [
                    self.f2e1.value(),
                    self.f2e2.value(),
                    self.f2l1.value(),
                    self.f2l2.value(),
                ],
                [
                    self.f3e1.value(),
                    self.f3e2.value(),
                    self.f3l1.value(),
                    self.f3l2.value(),
                ],
                [
                    self.w1e1.value(),
                    self.w1e2.value(),
                    self.w1l1.value(),
                    self.w1l2.value(),
                ],
                [
                    self.s3e1.value(),
                    self.s3e2.value(),
                    self.s3l1.value(),
                    self.s3l2.value(),
                ],
            ],
        }
    }
}

pub struct MangoMonstro {
    params: Arc<MonstroParams>,
    engine: Engine,
}

impl Default for MangoMonstro {
    fn default() -> Self {
        Self {
            params: Arc::new(MonstroParams::default()),
            engine: Engine::new(44_100.0),
        }
    }
}

impl Plugin for MangoMonstro {
    const NAME: &'static str = "Mango Monstro";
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
        Some(Box::new(editor::MonstroEditor::new(self.params.clone())))
    }

    fn initialize(
        &mut self,
        _layout: &AudioIOLayout,
        config: &BufferConfig,
        _ctx: &mut impl InitContext<Self>,
    ) -> bool {
        self.engine = Engine::new(config.sample_rate);
        self.engine.settings = self.params.settings();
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
        self.engine.settings = self.params.settings();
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

impl ClapPlugin for MangoMonstro {
    const CLAP_ID: &'static str = "com.chaoticmango.mango-monstro";
    const CLAP_DESCRIPTION: Option<&'static str> =
        Some("Three-oscillator semi-modular synth inspired by LMMS Monstro");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[
        ClapFeature::Instrument,
        ClapFeature::Synthesizer,
        ClapFeature::Stereo,
    ];
}

impl Vst3Plugin for MangoMonstro {
    const VST3_CLASS_ID: [u8; 16] = *b"MangoMonstro0000";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = &[
        Vst3SubCategory::Instrument,
        Vst3SubCategory::Synth,
        Vst3SubCategory::Stereo,
    ];
}

#[cfg(not(feature = "linked"))]
nih_export_clap!(MangoMonstro);
#[cfg(not(feature = "linked"))]
nih_export_vst3!(MangoMonstro);
os_plugkit::linked_clap_entry!(MangoMonstro);
