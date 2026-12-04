// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Vital: the Vital synthesizer's headless engine behind a nih-plug host wrapper. The full JSON state lives in a
//! persistent field, so a project/preset restores the exact Vital patch. The native editor draws Vital's layout.

#![allow(semicolon_in_expressions_from_non_local_macros)]

use nih_plug::prelude::*;
use os_vital_sys::VitalEngine;
use std::sync::mpsc::Receiver;
use std::sync::{Arc, RwLock};

mod editor;
mod shared;

use shared::{Param, ParamCmd, Preview, VitalShared};

#[derive(Params, Default)]
pub struct VitalParams {
    #[persist = "vital-state"]
    pub state: Arc<RwLock<String>>,
    /// Values edited in the browser, as a JSON name→value map; applied over the captured state on load.
    #[persist = "vital-overrides"]
    pub overrides: Arc<RwLock<String>>,
}

pub struct VitalSynth {
    params: Arc<VitalParams>,
    engine: Option<VitalEngine>,
    shared: Arc<VitalShared>,
    edits: Receiver<ParamCmd>,
    previews: Receiver<Preview>,
    controls: Option<Arc<Vec<Param>>>,
}

impl Default for VitalSynth {
    fn default() -> Self {
        let params = Arc::new(VitalParams::default());
        let (shared, edits, previews) = VitalShared::new(params.overrides.clone());
        Self {
            params,
            engine: None,
            shared,
            edits,
            previews,
            controls: None,
        }
    }
}

impl VitalSynth {
    /// Applies browser edits on the audio thread without allocating.
    fn drain_edits(&mut self) {
        let Some(engine) = self.engine.as_mut() else {
            while self.edits.try_recv().is_ok() {}
            return;
        };
        while let Ok(cmd) = self.edits.try_recv() {
            let name = cmd.name();
            if name.is_empty() || !engine.set_control(name, cmd.value) {
                continue;
            }
            if let Some(param) = self
                .controls
                .as_ref()
                .and_then(|p| p.get(cmd.index as usize))
            {
                if let Some(value) = engine.control_value(name) {
                    param.set(value);
                }
            }
        }
    }

    /// Applies the editor keyboard's notes at a block boundary. Fixed-size messages, no allocation.
    fn drain_previews(&mut self) {
        let Some(engine) = self.engine.as_mut() else {
            while self.previews.try_recv().is_ok() {}
            return;
        };
        while let Ok(preview) = self.previews.try_recv() {
            if preview.on {
                engine.note_on(preview.note, 0.8);
            } else {
                engine.note_off(preview.note);
            }
        }
    }

    fn event(&mut self, event: NoteEvent<()>) {
        let Some(engine) = &mut self.engine else {
            return;
        };
        match event {
            NoteEvent::NoteOn { note, velocity, .. } => engine.note_on(note, velocity),
            NoteEvent::NoteOff { note, .. } | NoteEvent::Choke { note, .. } => {
                engine.note_off(note)
            }
            _ => {}
        }
    }
}

impl Plugin for VitalSynth {
    const NAME: &'static str = "Vital";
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
        Some(Box::new(editor::VitalEditor::new(self.shared.clone())))
    }

    fn initialize(
        &mut self,
        _layout: &AudioIOLayout,
        config: &BufferConfig,
        _ctx: &mut impl InitContext<Self>,
    ) -> bool {
        let saved = self
            .params
            .state
            .read()
            .map(|s| s.clone())
            .unwrap_or_default();
        let Some(mut engine) = VitalEngine::new(f64::from(config.sample_rate)) else {
            nih_log!("Vital: the Vital engine could not be created");
            self.engine = None;
            return false;
        };
        if saved.is_empty() {
            let state = engine.state();
            if let Ok(mut slot) = self.params.state.write() {
                *slot = state;
            }
        } else if !engine.set_state(&saved) {
            nih_log!("Vital: the saved state did not load; playing its default patch");
        }
        if let Ok(text) = self.params.overrides.read() {
            if let Ok(map) = serde_json::from_str::<std::collections::BTreeMap<String, f32>>(&text)
            {
                for (name, value) in map {
                    engine.set_control(&name, value);
                }
            }
        }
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
        self.drain_previews();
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
                if let Some(engine) = &mut self.engine {
                    engine.process(&mut left[at..t], &mut right[at..t]);
                } else {
                    left[at..t].fill(0.0);
                    right[at..t].fill(0.0);
                }
                at = t;
            }
            self.event(event);
        }
        if at < len {
            if let Some(engine) = &mut self.engine {
                engine.process(&mut left[at..len], &mut right[at..len]);
            } else {
                left[at..len].fill(0.0);
                right[at..len].fill(0.0);
            }
        }
        ProcessStatus::KeepAlive
    }
}

impl ClapPlugin for VitalSynth {
    const CLAP_ID: &'static str = "com.chaoticmango.mango-spectral";
    const CLAP_DESCRIPTION: Option<&'static str> =
        Some("Vital's synthesis engine with a Mango host");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[
        ClapFeature::Instrument,
        ClapFeature::Synthesizer,
        ClapFeature::Stereo,
    ];
}

impl Vst3Plugin for VitalSynth {
    const VST3_CLASS_ID: [u8; 16] = *b"VitalSynth000001";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = &[
        Vst3SubCategory::Instrument,
        Vst3SubCategory::Synth,
        Vst3SubCategory::Stereo,
    ];
}

#[cfg(not(feature = "linked"))]
nih_export_clap!(VitalSynth);
#[cfg(not(feature = "linked"))]
nih_export_vst3!(VitalSynth);
os_plugkit::linked_clap_entry!(VitalSynth);
