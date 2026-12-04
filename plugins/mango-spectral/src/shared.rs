// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Vital's flat control map as a Mango browser model: values the editor reads atomically and a fixed-size edit queue.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use std::sync::{Arc, RwLock};

use os_vital_sys::VitalEngine;

pub const NAME_MAX: usize = 128;

pub struct Param {
    pub name: String,
    pub min: f32,
    pub max: f32,
    value: AtomicU32,
}

impl Param {
    pub fn value(&self) -> f32 {
        f32::from_bits(self.value.load(Ordering::Relaxed))
    }

    pub fn set(&self, value: f32) {
        self.value
            .store(value.clamp(self.min, self.max).to_bits(), Ordering::Relaxed);
    }

    pub fn normalized(&self) -> f32 {
        if self.max > self.min {
            ((self.value() - self.min) / (self.max - self.min)).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    pub fn plain(&self, normalized: f32) -> f32 {
        self.min + normalized.clamp(0.0, 1.0) * (self.max - self.min)
    }
}

#[derive(Clone, Copy)]
pub struct ParamCmd {
    pub name: [u8; NAME_MAX],
    pub len: u16,
    pub value: f32,
    pub index: u32,
}

/// A note from the editor's keyboard; the audio thread turns it into an engine note without allocating.
#[derive(Clone, Copy)]
pub struct Preview {
    pub note: u8,
    pub on: bool,
}

impl ParamCmd {
    pub fn name(&self) -> &str {
        std::str::from_utf8(&self.name[..usize::from(self.len)]).unwrap_or("")
    }
}

pub struct VitalShared {
    pub params: RwLock<Arc<Vec<Param>>>,
    /// A JSON object of the values the editor changed, so a project save keeps them even though the full Vital state
    /// is only captured on the control thread.
    overrides: Arc<RwLock<String>>,
    tx: SyncSender<ParamCmd>,
    preview_tx: SyncSender<Preview>,
}

impl VitalShared {
    pub fn new(
        overrides: Arc<RwLock<String>>,
    ) -> (Arc<VitalShared>, Receiver<ParamCmd>, Receiver<Preview>) {
        let (tx, rx) = sync_channel(256);
        let (preview_tx, preview_rx) = sync_channel(32);
        (
            Arc::new(VitalShared {
                params: RwLock::new(Arc::new(Vec::new())),
                overrides,
                tx,
                preview_tx,
            }),
            rx,
            preview_rx,
        )
    }

    /// Queues a keyboard note for the audio thread.
    pub fn preview(&self, note: u8, on: bool) {
        let _ = self.preview_tx.try_send(Preview { note, on });
    }

    pub fn set(&self, index: usize, value: f32) {
        let Ok(params) = self.params.read() else {
            return;
        };
        let Some(param) = params.get(index) else {
            return;
        };
        let name = param.name.as_bytes();
        if name.len() > NAME_MAX {
            return;
        }
        let mut cmd = ParamCmd {
            name: [0; NAME_MAX],
            len: name.len() as u16,
            value,
            index: index as u32,
        };
        cmd.name[..name.len()].copy_from_slice(name);
        let _ = self.tx.try_send(cmd);
        if let Ok(mut text) = self.overrides.write() {
            let mut map: std::collections::BTreeMap<String, f32> =
                serde_json::from_str(&text).unwrap_or_default();
            map.insert(param.name.clone(), value);
            if let Ok(json) = serde_json::to_string(&map) {
                *text = json;
            }
        }
    }

    pub fn params(&self) -> Arc<Vec<Param>> {
        self.params.read().map(|p| p.clone()).unwrap_or_default()
    }
}

/// Reads Vital's control map into the shared browser model. Control thread.
pub fn build(engine: &mut VitalEngine, shared: &VitalShared) -> Arc<Vec<Param>> {
    let count = engine.control_count();
    let mut params = Vec::with_capacity(count);
    for i in 0..count {
        let Some(control) = engine.control(i) else {
            continue;
        };
        let param = Param {
            name: control.name,
            min: control.min,
            max: if control.max > control.min {
                control.max
            } else {
                control.min + 1.0
            },
            value: AtomicU32::new(control.value.to_bits()),
        };
        param.set(control.value);
        params.push(param);
    }
    let params = Arc::new(params);
    if let Ok(mut slot) = shared.params.write() {
        *slot = params.clone();
    }
    params
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_control_map() {
        let mut engine = VitalEngine::new(48_000.0).expect("engine");
        let (shared, _rx, _previews) = VitalShared::new(Arc::new(RwLock::new(String::new())));
        let params = build(&mut engine, &shared);
        assert!(params.len() > 700, "Vital's control map is exposed");
        assert!(params.iter().any(|p| p.name == "volume"));
    }
}
