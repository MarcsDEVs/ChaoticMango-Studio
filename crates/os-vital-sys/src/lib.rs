// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Safe Rust face of Vital's headless C ABI (`third_party/vital-bridge`).
//!
//! The C wrapper owns the JUCE/Vital engine; this layer adds no allocation in `process`. Preset/control calls are
//! control-thread operations.

use std::ffi::{CStr, CString, c_char};
use std::ptr::NonNull;

#[repr(C)]
struct RawEngine {
    _private: [u8; 0],
}

unsafe extern "C" {
    fn vital_create(sample_rate: f64) -> *mut RawEngine;
    fn vital_destroy(engine: *mut RawEngine);
    fn vital_note_on(engine: *mut RawEngine, note: i32, velocity: f32);
    fn vital_note_off(engine: *mut RawEngine, note: i32);
    fn vital_all_notes_off(engine: *mut RawEngine);
    fn vital_process(engine: *mut RawEngine, left: *mut f32, right: *mut f32, frames: i32);
    fn vital_load_preset(engine: *mut RawEngine, path: *const c_char) -> i32;
    fn vital_save_preset(engine: *mut RawEngine, path: *const c_char) -> i32;
    fn vital_state_size(engine: *mut RawEngine) -> i32;
    fn vital_get_state(engine: *mut RawEngine, out: *mut c_char, capacity: i32) -> i32;
    fn vital_set_state(engine: *mut RawEngine, json: *const c_char) -> i32;
    fn vital_control_count(engine: *mut RawEngine) -> i32;
    fn vital_control_at(
        engine: *mut RawEngine,
        index: i32,
        name: *mut c_char,
        capacity: i32,
        value: *mut f32,
        min: *mut f32,
        max: *mut f32,
    ) -> i32;
    fn vital_control_get(engine: *mut RawEngine, name: *const c_char, value: *mut f32) -> i32;
    fn vital_control_set(engine: *mut RawEngine, name: *const c_char, value: f32) -> i32;
}

/// One Vital control from the headless engine.
pub struct Control {
    pub name: String,
    pub value: f32,
    pub min: f32,
    pub max: f32,
}

pub struct VitalEngine {
    raw: NonNull<RawEngine>,
}

// Vital's C ABI has no thread-affine handles after creation; the host serializes calls.
unsafe impl Send for VitalEngine {}

impl VitalEngine {
    pub fn new(sample_rate: f64) -> Option<Self> {
        NonNull::new(unsafe { vital_create(sample_rate) }).map(|raw| Self { raw })
    }

    pub fn note_on(&mut self, note: u8, velocity: f32) {
        unsafe { vital_note_on(self.raw.as_ptr(), i32::from(note), velocity.clamp(0.0, 1.0)) }
    }

    pub fn note_off(&mut self, note: u8) {
        unsafe { vital_note_off(self.raw.as_ptr(), i32::from(note)) }
    }

    pub fn all_notes_off(&mut self) {
        unsafe { vital_all_notes_off(self.raw.as_ptr()) }
    }

    /// Vital's C ABI chunks oversized blocks internally at its 64-frame engine size.
    pub fn process(&mut self, left: &mut [f32], right: &mut [f32]) {
        assert_eq!(left.len(), right.len(), "Vital gets equal stereo slices");
        let Ok(frames) = i32::try_from(left.len()) else {
            return;
        };
        if frames > 0 {
            unsafe {
                vital_process(
                    self.raw.as_ptr(),
                    left.as_mut_ptr(),
                    right.as_mut_ptr(),
                    frames,
                )
            }
        }
    }

    pub fn load_preset(&mut self, path: &str) -> bool {
        let Ok(path) = CString::new(path) else {
            return false;
        };
        unsafe { vital_load_preset(self.raw.as_ptr(), path.as_ptr()) == 0 }
    }

    pub fn save_preset(&mut self, path: &str) -> bool {
        let Ok(path) = CString::new(path) else {
            return false;
        };
        unsafe { vital_save_preset(self.raw.as_ptr(), path.as_ptr()) == 0 }
    }

    /// Vital's full JSON state, without the C NUL. Control thread.
    pub fn state(&mut self) -> String {
        let size = unsafe { vital_state_size(self.raw.as_ptr()) };
        let Ok(size) = usize::try_from(size) else {
            return String::new();
        };
        if size == 0 {
            return String::new();
        }
        let mut json = vec![0u8; size];
        let got =
            unsafe { vital_get_state(self.raw.as_ptr(), json.as_mut_ptr().cast(), size as i32) };
        json.truncate(usize::try_from(got.max(0)).unwrap_or(0));
        while json.last() == Some(&0) {
            json.pop();
        }
        String::from_utf8_lossy(&json).into_owned()
    }

    /// Replaces the full JSON state. Control thread.
    pub fn set_state(&mut self, json: &str) -> bool {
        let Ok(json) = CString::new(json) else {
            return false;
        };
        unsafe { vital_set_state(self.raw.as_ptr(), json.as_ptr()) == 0 }
    }

    pub fn control_count(&mut self) -> usize {
        usize::try_from(unsafe { vital_control_count(self.raw.as_ptr()) }).unwrap_or(0)
    }

    pub fn control(&mut self, index: usize) -> Option<Control> {
        let mut name = [0u8; 256];
        let (mut value, mut min, mut max) = (0.0f32, 0.0f32, 1.0f32);
        let ok = unsafe {
            vital_control_at(
                self.raw.as_ptr(),
                i32::try_from(index).ok()?,
                name.as_mut_ptr().cast(),
                name.len() as i32,
                &mut value,
                &mut min,
                &mut max,
            )
        };
        (ok == 0).then(|| Control {
            name: CStr::from_bytes_until_nul(&name)
                .ok()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default(),
            value,
            min,
            max,
        })
    }

    pub fn control_value(&mut self, name: &str) -> Option<f32> {
        let name = CString::new(name).ok()?;
        let mut value = 0.0f32;
        (unsafe { vital_control_get(self.raw.as_ptr(), name.as_ptr(), &mut value) } == 0)
            .then_some(value)
    }

    pub fn set_control(&mut self, name: &str, value: f32) -> bool {
        let Ok(name) = CString::new(name) else {
            return false;
        };
        unsafe { vital_control_set(self.raw.as_ptr(), name.as_ptr(), value) == 0 }
    }
}

impl Drop for VitalEngine {
    fn drop(&mut self) {
        unsafe { vital_destroy(self.raw.as_ptr()) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_and_lists_controls() {
        let mut engine = VitalEngine::new(48_000.0).expect("Vital engine");
        assert!(
            engine.control_count() > 700,
            "Vital exposes its control map"
        );
        let mut left = vec![0.0f32; 256];
        let mut right = vec![0.0f32; 256];
        engine.note_on(60, 0.8);
        let mut peak = 0.0f32;
        for _ in 0..32 {
            engine.process(&mut left, &mut right);
            peak = left.iter().chain(&right).fold(peak, |p, s| p.max(s.abs()));
        }
        engine.note_off(60);
        assert!(peak > 0.0001, "Vital sounds, peak {peak}");
        let state = engine.state();
        assert!(
            state.starts_with('{'),
            "Vital's state is JSON, got {} bytes",
            state.len()
        );
        assert!(engine.set_state(&state), "Vital state restores");
    }
}
