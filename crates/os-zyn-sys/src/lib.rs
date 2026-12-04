// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Safe Rust face of ZynAddSubFX's C ABI (`third_party/zyn-bridge`).
//!
//! Create and load state on a control thread; note and process calls happen on the audio thread. The C wrapper keeps
//! its buffers and Zyn allocation out of `process`; this Rust layer adds no allocation either.

use std::ffi::{CString, c_char};
use std::ptr::NonNull;

#[repr(C)]
struct RawEngine {
    _private: [u8; 0],
}

unsafe extern "C" {
    fn zyn_create(sample_rate: f64, max_block: i32) -> *mut RawEngine;
    fn zyn_destroy(engine: *mut RawEngine);
    fn zyn_note_on(engine: *mut RawEngine, channel: i32, note: i32, velocity: i32);
    fn zyn_note_off(engine: *mut RawEngine, channel: i32, note: i32);
    fn zyn_poly_aftertouch(engine: *mut RawEngine, channel: i32, note: i32, pressure: i32);
    fn zyn_control_change(engine: *mut RawEngine, channel: i32, control: i32, value: i32);
    fn zyn_pitch_bend(engine: *mut RawEngine, channel: i32, value14: i32);
    fn zyn_all_notes_off(engine: *mut RawEngine);
    fn zyn_process(engine: *mut RawEngine, left: *mut f32, right: *mut f32, frames: i32);
    fn zyn_state_size(engine: *mut RawEngine) -> i32;
    fn zyn_get_state(engine: *mut RawEngine, out: *mut c_char, capacity: i32) -> i32;
    fn zyn_set_state(engine: *mut RawEngine, xml: *const c_char) -> i32;
    fn zyn_schema_size(engine: *mut RawEngine) -> i32;
    fn zyn_get_schema(engine: *mut RawEngine, out: *mut c_char, capacity: i32) -> i32;
    fn zyn_param_set_float(
        engine: *mut RawEngine,
        path: *const c_char,
        len: i32,
        value: f32,
    ) -> i32;
    fn zyn_param_set_int(engine: *mut RawEngine, path: *const c_char, len: i32, value: i32) -> i32;
    fn zyn_param_get(engine: *mut RawEngine, path: *const c_char, len: i32, value: *mut f32)
    -> i32;
    fn zyn_apply_osc(engine: *mut RawEngine, message: *const c_char) -> i32;
}

/// One ZynAddSubFX instance. `Send` because the host moves it to its audio thread after `initialize`; it is not
/// `Sync`: never call it from two threads at once.
pub struct ZynEngine {
    raw: NonNull<RawEngine>,
}

// The C ABI owns no thread-affine handles after creation; the host serializes control and process calls.
unsafe impl Send for ZynEngine {}

impl ZynEngine {
    /// Creates an engine. This is the expensive call (banks, effects, PADsynth tables): use it from `initialize`.
    pub fn new(sample_rate: f64, max_block: usize) -> Option<Self> {
        let max_block = i32::try_from(max_block).ok()?.max(1);
        let raw = unsafe { zyn_create(sample_rate, max_block) };
        NonNull::new(raw).map(|raw| Self { raw })
    }

    pub fn note_on(&mut self, channel: u8, note: u8, velocity: u8) {
        unsafe {
            zyn_note_on(
                self.raw.as_ptr(),
                i32::from(channel),
                i32::from(note),
                i32::from(velocity),
            )
        }
    }

    pub fn note_off(&mut self, channel: u8, note: u8) {
        unsafe { zyn_note_off(self.raw.as_ptr(), i32::from(channel), i32::from(note)) }
    }

    pub fn poly_aftertouch(&mut self, channel: u8, note: u8, pressure: u8) {
        unsafe {
            zyn_poly_aftertouch(
                self.raw.as_ptr(),
                i32::from(channel),
                i32::from(note),
                i32::from(pressure),
            )
        }
    }

    pub fn control_change(&mut self, channel: u8, control: u8, value: u8) {
        unsafe {
            zyn_control_change(
                self.raw.as_ptr(),
                i32::from(channel),
                i32::from(control),
                i32::from(value),
            )
        }
    }

    pub fn pitch_bend(&mut self, channel: u8, value14: u16) {
        unsafe {
            zyn_pitch_bend(
                self.raw.as_ptr(),
                i32::from(channel),
                i32::from(value14.min(16383)),
            )
        }
    }

    /// Stops every voice and clears the effect tails (Zyn's `Master::ShutUp`).
    pub fn all_notes_off(&mut self) {
        unsafe { zyn_all_notes_off(self.raw.as_ptr()) }
    }

    /// Renders one block into `left` and `right`; both slices must be the same length.
    pub fn process(&mut self, left: &mut [f32], right: &mut [f32]) {
        assert_eq!(left.len(), right.len(), "Zyn gets equal stereo slices");
        let Ok(frames) = i32::try_from(left.len()) else {
            return;
        };
        if frames > 0 {
            unsafe {
                zyn_process(
                    self.raw.as_ptr(),
                    left.as_mut_ptr(),
                    right.as_mut_ptr(),
                    frames,
                )
            }
        }
    }

    /// The full XML state (Zyn's `getalldata`), without its trailing NUL. Control thread.
    pub fn state(&mut self) -> Vec<u8> {
        let size = unsafe { zyn_state_size(self.raw.as_ptr()) };
        let Ok(size) = usize::try_from(size) else {
            return Vec::new();
        };
        if size == 0 {
            return Vec::new();
        }
        let mut xml = vec![0u8; size];
        let got = unsafe { zyn_get_state(self.raw.as_ptr(), xml.as_mut_ptr().cast(), size as i32) };
        xml.truncate(usize::try_from(got.max(0)).unwrap_or(0));
        while xml.last() == Some(&0) {
            xml.pop();
        }
        xml
    }

    /// Replaces the state: defaults, the XML, PADsynth parameters, then the realtime layer. Control thread.
    pub fn set_state(&mut self, xml: &[u8]) -> bool {
        let xml = xml.strip_suffix(&[0]).unwrap_or(xml);
        let Ok(xml) = CString::new(xml) else {
            return false;
        };
        unsafe { zyn_set_state(self.raw.as_ptr(), xml.as_ptr()) == 0 }
    }

    /// The rtosc parameter schema as JSON (`path`, `name`, `type`, `range`, `default`, `options`).
    pub fn schema(&mut self) -> String {
        let size = unsafe { zyn_schema_size(self.raw.as_ptr()) };
        let Ok(size) = usize::try_from(size) else {
            return String::new();
        };
        if size == 0 {
            return String::new();
        }
        let mut json = vec![0u8; size];
        let got =
            unsafe { zyn_get_schema(self.raw.as_ptr(), json.as_mut_ptr().cast(), size as i32) };
        json.truncate(usize::try_from(got.max(0)).unwrap_or(0));
        while json.last() == Some(&0) {
            json.pop();
        }
        String::from_utf8_lossy(&json).into_owned()
    }

    /// Sets a float parameter by its schema path, for example `/Pvolume`. Control thread.
    pub fn set_param_float(&mut self, path: &str, value: f32) -> bool {
        let Ok(len) = i32::try_from(path.len()) else {
            return false;
        };
        unsafe { zyn_param_set_float(self.raw.as_ptr(), path.as_ptr().cast(), len, value) == 0 }
    }

    /// Sets an integer/enum parameter by its schema path. Control thread.
    pub fn set_param_int(&mut self, path: &str, value: i32) -> bool {
        let Ok(len) = i32::try_from(path.len()) else {
            return false;
        };
        unsafe { zyn_param_set_int(self.raw.as_ptr(), path.as_ptr().cast(), len, value) == 0 }
    }

    /// Reads a numeric parameter by its schema path. Control thread.
    pub fn param(&mut self, path: &str) -> Option<f32> {
        let len = i32::try_from(path.len()).ok()?;
        let mut value = 0.0f32;
        (unsafe { zyn_param_get(self.raw.as_ptr(), path.as_ptr().cast(), len, &mut value) } == 0)
            .then_some(value)
    }

    /// One rtosc message (for example `/part0/Pvolume f 0.5`). Control thread.
    pub fn apply_osc(&mut self, message: &str) -> bool {
        let Ok(message) = CString::new(message) else {
            return false;
        };
        unsafe { zyn_apply_osc(self.raw.as_ptr(), message.as_ptr()) == 0 }
    }
}

impl Drop for ZynEngine {
    fn drop(&mut self) {
        unsafe { zyn_destroy(self.raw.as_ptr()) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_and_round_trips_state() {
        let mut engine = ZynEngine::new(48_000.0, 256).expect("Zyn engine");
        let state = engine.state();
        assert!(
            state.windows(5).any(|w| w == b"<?xml"),
            "the state is Zyn's XML, got {} bytes: {:?}",
            state.len(),
            String::from_utf8_lossy(&state[..state.len().min(80)])
        );
        assert!(
            state.len() > 1_000,
            "the state carries the patch, got {} bytes",
            state.len()
        );

        let mut left = vec![0.0f32; 256];
        let mut right = vec![0.0f32; 256];
        engine.note_on(0, 60, 100);
        let mut peak = 0.0f32;
        for _ in 0..16 {
            engine.process(&mut left, &mut right);
            peak = left.iter().chain(&right).fold(peak, |p, s| p.max(s.abs()));
        }
        engine.note_off(0, 60);
        assert!(peak > 0.0001, "the default patch sounds, peak {peak}");

        assert!(engine.set_state(&state), "state loads");
        let again = engine.state();
        assert_eq!(again, state, "state round-trips byte for byte");

        let schema = engine.schema();
        assert!(
            schema.contains("\"path\"") && schema.contains("\"Pvolume\""),
            "the schema describes the ports"
        );
        let volume = engine.param("/Pvolume").expect("master volume");
        assert!((0.0..=127.0).contains(&volume), "master volume {volume}");
        assert!(engine.set_param_int("/Pvolume", 100), "master volume sets");
        let volume = engine.param("/Pvolume").expect("master volume after set");
        assert!(
            (volume - 100.0).abs() < 0.5,
            "master volume reads back {volume}"
        );

        let part = engine
            .param("/part0/Pvolume")
            .expect("part 0 volume is queryable");
        assert!((0.0..=127.0).contains(&part), "part 0 volume {part}");
        assert!(
            engine.set_param_int("/part0/Pvolume", 90),
            "part 0 volume sets"
        );
        let part = engine
            .param("/part0/Pvolume")
            .expect("part 0 volume after set");
        assert!((part - 90.0).abs() < 0.5, "part 0 volume reads back {part}");
    }
}
