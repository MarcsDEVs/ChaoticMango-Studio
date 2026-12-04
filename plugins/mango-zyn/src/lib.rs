// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Mango Zyn: ZynAddSubFX's upstream DSP behind a Mango/nih-plug host wrapper.
//!
//! The synth runs through `os_zyn_sys` (the C ABI in `third_party/zyn-bridge`); no FLTK, DPF or OSC server is
//! involved. The MIDI stream is split at event offsets so note starts and ends keep sample accuracy. The full XML
//! state is kept in a persistent field, so a project or preset restores the exact patch.
//!
//! The Mango editor and the full parameter browser are the next layer; this wrapper deliberately has no toolkit UI.

#![allow(semicolon_in_expressions_from_non_local_macros)]

use nih_plug::prelude::*;
use os_zyn_sys::ZynEngine;
use std::sync::mpsc::Receiver;
use std::sync::{Arc, RwLock};

mod editor;
mod shared;

use shared::{Param, ParamCmd, ZynShared};

#[derive(Params, Default)]
pub struct ZynParams {
    /// Zyn's full `getalldata` XML. Empty until `initialize` captures the default patch.
    #[persist = "zyn-state"]
    pub state: Arc<RwLock<String>>,
    /// Browser edits as JSON path→{v,i}, applied over the XML on load.
    #[persist = "zyn-overrides"]
    pub overrides: Arc<RwLock<String>>,
}

pub struct MangoZyn {
    params: Arc<ZynParams>,
    engine: Option<ZynEngine>,
    shared: Arc<ZynShared>,
    edits: Receiver<ParamCmd>,
    /// The editor's concrete list; the audio thread updates its atomics from parameter queries.
    controls: Option<Arc<Vec<Param>>>,
}

impl Default for MangoZyn {
    fn default() -> Self {
        let params = Arc::new(ZynParams::default());
        let (shared, edits) = ZynShared::new(params.overrides.clone());
        Self {
            params,
            engine: None,
            shared,
            edits,
            controls: None,
        }
    }
}

impl MangoZyn {
    fn render(&mut self, left: &mut [f32], right: &mut [f32]) {
        match &mut self.engine {
            Some(engine) => engine.process(left, right),
            None => {
                left.fill(0.0);
                right.fill(0.0);
            }
        }
    }

    /// Applies the editor's queued changes. Fixed-size commands, no allocation on this thread.
    fn drain_edits(&mut self) {
        let Some(engine) = self.engine.as_mut() else {
            while self.edits.try_recv().is_ok() {}
            return;
        };
        while let Ok(cmd) = self.edits.try_recv() {
            let path = cmd.path();
            if path.is_empty() {
                continue;
            }
            let ok = if cmd.is_int {
                engine.set_param_int(path, cmd.value.round() as i32)
            } else {
                engine.set_param_float(path, cmd.value)
            };
            if ok {
                if let Some(param) = self
                    .controls
                    .as_ref()
                    .and_then(|p| p.get(cmd.index as usize))
                {
                    if let Some(value) = engine.param(path) {
                        param.set(value);
                    }
                }
            }
        }
    }

    fn event(&mut self, event: NoteEvent<()>) {
        let Some(engine) = &mut self.engine else {
            return;
        };
        match event {
            NoteEvent::NoteOn {
                note,
                velocity,
                channel,
                ..
            } => {
                engine.note_on(
                    channel,
                    note,
                    (velocity * 127.0).round().clamp(0.0, 127.0) as u8,
                );
            }
            NoteEvent::NoteOff { note, channel, .. } => engine.note_off(channel, note),
            NoteEvent::Choke { note, channel, .. } => engine.note_off(channel, note),
            NoteEvent::PolyPressure {
                note,
                pressure,
                channel,
                ..
            } => {
                engine.poly_aftertouch(
                    channel,
                    note,
                    (pressure * 127.0).round().clamp(0.0, 127.0) as u8,
                );
            }
            NoteEvent::MidiCC {
                cc, value, channel, ..
            } => {
                engine.control_change(channel, cc, (value * 127.0).round().clamp(0.0, 127.0) as u8);
            }
            NoteEvent::MidiPitchBend { value, channel, .. } => {
                let value14 = (value.clamp(0.0, 1.0) * 16_383.0).round() as u16;
                engine.pitch_bend(channel, value14);
            }
            // Program changes are part of the parameter/preset layer (the full browser), not the note path yet.
            _ => {}
        }
    }
}

impl Plugin for MangoZyn {
    const NAME: &'static str = "Mango Zyn";
    const VENDOR: &'static str = "Mango Studio";
    const URL: &'static str = "";
    const EMAIL: &'static str = "";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[AudioIOLayout {
        main_input_channels: None,
        main_output_channels: std::num::NonZeroU32::new(2),
        ..AudioIOLayout::const_default()
    }];
    const MIDI_INPUT: MidiConfig = MidiConfig::MidiCCs;
    const SAMPLE_ACCURATE_AUTOMATION: bool = true;

    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        Some(Box::new(editor::ZynEditor::new(self.shared.clone())))
    }

    fn initialize(
        &mut self,
        _layout: &AudioIOLayout,
        config: &BufferConfig,
        _ctx: &mut impl InitContext<Self>,
    ) -> bool {
        let rate = f64::from(config.sample_rate);
        let max_block = (config.max_buffer_size as usize).max(1);

        let saved = self
            .params
            .state
            .read()
            .map(|s| s.clone())
            .unwrap_or_default();
        let Some(mut engine) = ZynEngine::new(rate, max_block) else {
            nih_log!("Mango Zyn: the engine could not be created");
            self.engine = None;
            return false;
        };
        if saved.is_empty() {
            // Capture the default patch once so a project keeps it even if the user never touches a parameter.
            let state = engine.state();
            if let Ok(mut slot) = self.params.state.write() {
                *slot = String::from_utf8_lossy(&state).into_owned();
            }
        } else if !engine.set_state(saved.as_bytes()) {
            nih_log!("Mango Zyn: the saved state did not load; playing the default patch");
        }
        if let Ok(text) = self.params.overrides.read() {
            if let Ok(map) =
                serde_json::from_str::<std::collections::BTreeMap<String, serde_json::Value>>(&text)
            {
                for (path, value) in map {
                    let v = value.get("v").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                    let int = value.get("i").and_then(|v| v.as_bool()).unwrap_or(false);
                    if int {
                        engine.set_param_int(&path, v.round() as i32);
                    } else {
                        engine.set_param_float(&path, v);
                    }
                }
            }
        }
        // The editor's browser: expand Zyn's schema to part 0/kit 0 and read every current value once.
        self.controls = Some(shared::build(&mut engine, &self.shared));
        self.engine = Some(engine);
        true
    }

    fn reset(&mut self) {
        if let Some(engine) = &mut self.engine {
            engine.all_notes_off();
        }
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        ctx: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        self.drain_edits();
        let len = buffer.samples();
        let out = buffer.as_slice();
        if out.len() < 2 {
            return ProcessStatus::Normal;
        }
        let (left, right) = out.split_at_mut(1);
        let (left, right) = (&mut left[0], &mut right[0]);
        let mut at = 0;
        while let Some(event) = ctx.next_event() {
            let t = (event.timing() as usize).min(len);
            if t > at {
                self.render(&mut left[at..t], &mut right[at..t]);
                at = t;
            }
            self.event(event);
        }
        if at < len {
            self.render(&mut left[at..len], &mut right[at..len]);
        }
        ProcessStatus::KeepAlive
    }
}

impl ClapPlugin for MangoZyn {
    const CLAP_ID: &'static str = "com.chaoticmango.mango-zyn";
    const CLAP_DESCRIPTION: Option<&'static str> =
        Some("ZynAddSubFX's synthesis engine with a Mango host");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[
        ClapFeature::Instrument,
        ClapFeature::Synthesizer,
        ClapFeature::Stereo,
    ];
}

impl Vst3Plugin for MangoZyn {
    const VST3_CLASS_ID: [u8; 16] = *b"MangoZyn00000000";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = &[
        Vst3SubCategory::Instrument,
        Vst3SubCategory::Synth,
        Vst3SubCategory::Stereo,
    ];
}

#[cfg(not(feature = "linked"))]
nih_export_clap!(MangoZyn);
#[cfg(not(feature = "linked"))]
nih_export_vst3!(MangoZyn);
os_plugkit::linked_clap_entry!(MangoZyn);
