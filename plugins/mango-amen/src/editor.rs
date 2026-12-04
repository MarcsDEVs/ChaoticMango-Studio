// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Mango Amen's editor: the loaded break with its slice bounds, the four performance macros, a 32-step sequencer
//! with a step inspector, and the break/equal slice modes. Native Mango software renderer; no React and no host UI.

use std::any::Any;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use nih_plug::prelude::*;
use os_plugkit::gui::{self, Button, Input};
use os_plugkit::vals::Vals;
use os_ui::{Canvas, Color, Font, Rect};

use crate::engine::{Pattern, STEPS};
use crate::{AmenParams, Shared};

pub const W: u32 = 1000;
pub const H: u32 = 690;

const BG: Color = Color::rgb(0x141418);
const PANEL: Color = Color::rgb(0x1e1e24);
const PANEL_HI: Color = Color::rgb(0x282830);
const BORDER: Color = Color::rgb(0x383842);
const TEXT: Color = Color::rgb(0xe4e4e8);
const DIM: Color = Color::rgb(0x92929e);
const FAINT: Color = Color::rgb(0x5e5e6a);
const ACCENT: Color = Color::rgb(0xf0a23a);
const ACCENT_DARK: Color = Color::rgb(0x8a571f);
const BREAK: Color = Color::rgb(0x4fc3d9);
const PAD: Color = Color::rgb(0x26262e);
const PAD_ON: Color = Color::rgb(0x8f5a24);
const WAVE_BG: Color = Color::rgb(0x0e0e12);
const WAVE: Color = Color::rgb(0x76c7a0);
const GRID: Color = Color::rgb(0x252530);

const TITLE: Font = Font::new(23).bold();
const LABEL: Font = Font::new(12);
const SMALL: Font = Font::new(10);
const BOLD: Font = Font::new(11).bold();
const TINY: Font = Font::new(8);

const KNOB_R: f32 = 27.0;
const KNOB_Y: f32 = 354.0;
const KNOBS: [(&str, &str, f32); 4] = [
    ("amen", "AMEN", 150.0),
    ("break", "BREAK", 380.0),
    ("pitch", "PITCH", 610.0),
    ("stutter", "STUTTER", 840.0),
];

const WAVE_RECT: Rect = Rect::new(20.0, 64.0, 960.0, 186.0);
const LOAD: Rect = Rect::new(20.0, 260.0, 132.0, 32.0);
const AUTO: Rect = Rect::new(160.0, 260.0, 90.0, 32.0);
const EQUAL: Rect = Rect::new(258.0, 260.0, 90.0, 32.0);
const CLEAR: Rect = Rect::new(356.0, 260.0, 90.0, 32.0);
const EXPORT: Rect = Rect::new(850.0, 260.0, 130.0, 32.0);

const GRID_X: f32 = 20.0;
const GRID_Y: f32 = 476.0;
const PAD_W: f32 = 42.0;
const PAD_H: f32 = 42.0;
const PAD_GAP: f32 = 6.0;
const ROW_GAP: f32 = 8.0;
const INSPECTOR: Rect = Rect::new(810.0, 464.0, 170.0, 112.0);

pub struct AmenEditor {
    params: Arc<AmenParams>,
    shared: Arc<Shared>,
    scale: AtomicU32,
    slot: gui::Slot,
}

impl AmenEditor {
    pub fn new(params: Arc<AmenParams>, shared: Arc<Shared>) -> Self {
        Self {
            params,
            shared,
            scale: AtomicU32::new(1.0f32.to_bits()),
            slot: Default::default(),
        }
    }
}

impl Editor for AmenEditor {
    fn spawn(
        &self,
        parent: ParentWindowHandle,
        context: Arc<dyn GuiContext>,
    ) -> Box<dyn Any + Send> {
        let scale = f32::from_bits(self.scale.load(Ordering::Relaxed));
        let (parent, scale) = match parent {
            #[cfg(target_os = "linux")]
            ParentWindowHandle::X11Window(window) => (window, scale),
            #[cfg(target_os = "macos")]
            ParentWindowHandle::AppKitNsView(view) => {
                (view as usize, gui::backing_scale(view as usize))
            }
            _ => return Box::new(()),
        };
        let params = self.params.clone();
        let shared = self.shared.clone();
        let size = (
            ((W as f32) * scale).round() as u32,
            ((H as f32) * scale).round() as u32,
        );
        let thread = gui::spawn(parent, size, &self.slot, move |window| {
            let Ok(canvas) = Canvas::new(size.0, size.1, scale) else {
                return;
            };
            Window {
                window,
                canvas,
                buffer: vec![0; (size.0 * size.1) as usize],
                size,
                scale,
                params,
                shared,
                context,
                vals: None,
                dragging: None,
                selected: 0,
                zones: Vec::new(),
                dirty: true,
            }
            .run();
        });
        Box::new(thread)
    }

    fn size(&self) -> (u32, u32) {
        (W, H)
    }

    fn set_scale_factor(&self, factor: f32) -> bool {
        if !factor.is_finite() || !(0.5..=4.0).contains(&factor) {
            return false;
        }
        self.scale.store(factor.to_bits(), Ordering::Relaxed);
        true
    }

    fn param_value_changed(&self, _id: &str, _value: f32) {
        gui::notify(&self.slot);
    }
    fn param_modulation_changed(&self, _id: &str, _offset: f32) {
        gui::notify(&self.slot);
    }
    fn param_values_changed(&self) {
        gui::notify(&self.slot);
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Hit {
    Load,
    Auto,
    Equal,
    Clear,
    Export,
    Knob(&'static str),
    Step(usize),
    StepOn,
    StepReverse,
    SliceDown,
    SliceUp,
    PitchDown,
    PitchUp,
}

struct Window {
    window: gui::Window,
    canvas: Canvas,
    buffer: Vec<u32>,
    size: (u32, u32),
    scale: f32,
    params: Arc<AmenParams>,
    shared: Arc<Shared>,
    context: Arc<dyn GuiContext>,
    vals: Option<Vals>,
    dragging: Option<String>,
    selected: usize,
    zones: Vec<(Rect, Hit)>,
    dirty: bool,
}

impl Window {
    fn run(mut self) {
        while let Some(input) = self.window.next() {
            match input {
                Input::Expose | Input::Tick => self.dirty = true,
                Input::Down { x, y, btn, .. } => {
                    self.down(x / self.scale, y / self.scale, btn == Button::Right)
                }
                Input::Move { x, y } => self.moved(x / self.scale, y / self.scale),
                Input::Up { .. } => {
                    if let Some(id) = self.dragging.take() {
                        if let Some(v) = &mut self.vals {
                            v.end(&id);
                        }
                    }
                }
                Input::Wheel { x, y, notches } => {
                    // The wheel over the sequencer walks the selected step's slice. Input
                    // coordinates are device pixels; the grid constants are logical.
                    let (x, y) = (x / self.scale, y / self.scale);
                    let grid_right = GRID_X + 16.0 * (PAD_W + PAD_GAP);
                    if x >= GRID_X
                        && x <= grid_right
                        && y >= GRID_Y - 12.0
                        && y <= GRID_Y + 2.0 * (PAD_H + ROW_GAP)
                    {
                        let step = notches.round() as i32;
                        if step != 0 {
                            self.adjust_slice(step.signum());
                        }
                    }
                }
                Input::Drop { path } => {
                    self.load_path(&path);
                }
                _ => {}
            }
            if self.dirty && self.window.idle() {
                self.paint();
            }
        }
    }

    fn vals(&mut self) -> &mut Vals {
        if self.vals.is_none() {
            self.vals = Some(Vals::new(
                &*self.params,
                self.params.live.clone(),
                Some(self.context.clone()),
            ));
        }
        self.vals.as_mut().unwrap()
    }

    fn load(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Audio", &["wav", "aif", "aiff", "flac", "mp3", "ogg"])
            .pick_file()
        {
            let path = path.to_string_lossy().into_owned();
            self.load_path(&path);
        }
        self.dirty = true;
    }

    fn load_path(&mut self, path: &str) {
        let mode = *self.shared.mode.lock().unwrap_or_else(|e| e.into_inner());
        let count = *self.shared.count.lock().unwrap_or_else(|e| e.into_inner());
        if self.shared.load(path, mode, count).is_ok() {
            self.store();
        }
        self.dirty = true;
    }

    /// Reloads the same sample in Auto or Equal mode, or forgets it.
    fn reslice(&mut self, mode: u8) {
        let path = self
            .shared
            .path
            .lock()
            .map(|p| p.clone())
            .unwrap_or_default();
        let count = *self.shared.count.lock().unwrap_or_else(|e| e.into_inner());
        if !path.is_empty() {
            let _ = self.shared.load(&path, mode, count);
        }
        self.store();
        self.dirty = true;
    }

    fn clear(&mut self) {
        if let Ok(mut sample) = self.shared.sample.lock() {
            *sample = None;
        }
        if let Ok(mut slices) = self.shared.slices.lock() {
            *slices = Arc::new(Vec::new());
        }
        if let Ok(mut path) = self.shared.path.lock() {
            path.clear();
        }
        self.shared.version.fetch_add(1, Ordering::AcqRel);
        self.store();
        self.dirty = true;
    }

    fn adjust_slice(&mut self, delta: i32) {
        if let Ok(mut pattern) = self.shared.pattern.lock() {
            let step = &mut pattern.steps[self.selected.min(STEPS - 1)];
            step.slice = (i32::from(step.slice) + delta).rem_euclid(32) as u8;
        }
        self.shared.version.fetch_add(1, Ordering::AcqRel);
        self.store();
        self.dirty = true;
    }

    fn adjust_pitch(&mut self, delta: i32) {
        if let Ok(mut pattern) = self.shared.pattern.lock() {
            let step = &mut pattern.steps[self.selected.min(STEPS - 1)];
            step.pitch = (i32::from(step.pitch) + delta).clamp(-24, 24) as i8;
        }
        self.shared.version.fetch_add(1, Ordering::AcqRel);
        self.store();
        self.dirty = true;
    }

    fn toggle_reverse(&mut self) {
        if let Ok(mut pattern) = self.shared.pattern.lock() {
            let step = &mut pattern.steps[self.selected.min(STEPS - 1)];
            step.reverse = !step.reverse;
        }
        self.shared.version.fetch_add(1, Ordering::AcqRel);
        self.store();
        self.dirty = true;
    }

    fn toggle_step(&mut self) {
        if let Ok(mut pattern) = self.shared.pattern.lock() {
            let step = &mut pattern.steps[self.selected.min(STEPS - 1)];
            step.on = !step.on;
        }
        self.shared.version.fetch_add(1, Ordering::AcqRel);
        self.store();
        self.dirty = true;
    }

    fn down(&mut self, x: f32, y: f32, right: bool) {
        let hit = self
            .zones
            .iter()
            .rev()
            .find(|(rect, _)| rect.contains(x, y))
            .map(|(_, hit)| *hit);
        let Some(hit) = hit else { return };
        match hit {
            Hit::Load => self.load(),
            Hit::Auto => self.reslice(0),
            Hit::Equal => self.reslice(1),
            Hit::Clear => self.clear(),
            Hit::Export => {
                self.export_midi();
                self.dirty = true;
            }
            Hit::Knob(id) => {
                if right {
                    if let Some(v) = &mut self.vals {
                        v.edit(id, v.default_norm(id));
                    }
                } else {
                    let v = self.vals();
                    v.begin(id);
                    v.set(id, knob_norm(y));
                    self.dragging = Some(id.to_string());
                }
                self.dirty = true;
            }
            Hit::Step(index) => {
                self.selected = index.min(STEPS - 1);
                if right {
                    self.adjust_slice(1);
                } else {
                    self.toggle_step();
                }
                self.dirty = true;
            }
            Hit::StepOn => self.toggle_step(),
            Hit::StepReverse => self.toggle_reverse(),
            Hit::SliceDown => self.adjust_slice(-1),
            Hit::SliceUp => self.adjust_slice(1),
            Hit::PitchDown => self.adjust_pitch(-1),
            Hit::PitchUp => self.adjust_pitch(1),
        }
    }

    fn moved(&mut self, _x: f32, y: f32) {
        if let Some(id) = self.dragging.clone() {
            if let Some(v) = &mut self.vals {
                v.set(&id, knob_norm(y));
            }
            self.dirty = true;
        }
    }

    fn export_midi(&self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("MIDI", &["mid", "midi"])
            .set_file_name("mango-amen.mid")
            .save_file()
        else {
            return;
        };
        let pattern = self
            .shared
            .pattern
            .lock()
            .map(|p| p.clone())
            .unwrap_or_default();
        let mut events = vec![os_smf::Event {
            tick: 0,
            kind: os_smf::Kind::TrackName("Mango Amen".into()),
        }];
        events.push(os_smf::Event {
            tick: 0,
            kind: os_smf::Kind::Tempo(os_smf::tempo_of_bpm(120.0)),
        });
        for (i, step) in pattern.steps.iter().enumerate() {
            if !step.on {
                continue;
            }
            let tick = (i as u32 * 48).min(u32::MAX);
            let key = (36 + u32::from(step.slice)).min(127) as u8;
            events.push(os_smf::Event {
                tick,
                kind: os_smf::Kind::NoteOn {
                    channel: 0,
                    key,
                    velocity: 100,
                },
            });
            events.push(os_smf::Event {
                tick: tick + 24,
                kind: os_smf::Kind::NoteOff {
                    channel: 0,
                    key,
                    velocity: 0,
                },
            });
        }
        events.sort_by_key(|e| e.tick);
        let smf = os_smf::Smf {
            format: 0,
            ppq: 96,
            tracks: vec![os_smf::Track { events }],
        };
        let _ = std::fs::write(path, os_smf::write(&smf));
    }

    fn store(&self) {
        let mut saved = self.params.saved();
        saved.path = self
            .shared
            .path
            .lock()
            .map(|p| p.clone())
            .unwrap_or_default();
        saved.mode = *self.shared.mode.lock().unwrap_or_else(|e| e.into_inner());
        saved.count = *self.shared.count.lock().unwrap_or_else(|e| e.into_inner());
        if let Ok(p) = self.shared.pattern.lock() {
            saved.pattern = p.clone();
        }
        self.params.save(&saved);
    }

    fn paint(&mut self) {
        self.dirty = false;
        self.zones.clear();
        let sample = self.shared.sample.lock().ok().and_then(|s| s.clone());
        let slices = self
            .shared
            .slices
            .lock()
            .map(|s| s.clone())
            .unwrap_or_default();
        let pattern = self
            .shared
            .pattern
            .lock()
            .map(|p| p.clone())
            .unwrap_or_default();
        let mode = *self.shared.mode.lock().unwrap_or_else(|e| e.into_inner());
        let path = self
            .shared
            .path
            .lock()
            .map(|p| p.clone())
            .unwrap_or_default();
        let playhead = self.shared.playhead.load(Ordering::Relaxed);
        let knob_values: Vec<(f32, String)> = KNOBS
            .iter()
            .map(|(id, _, _)| {
                let n = self.vals().norm(id);
                // Pitch keeps its "st" unit; the other macros are 0..1 and the host's default
                // text exposed all the float digits ("0.037037015"). Two decimals is enough.
                let text = if *id == "pitch" {
                    self.vals().text(id)
                } else {
                    let v = self.vals().plain(id);
                    let s = format!("{v:.2}");
                    s.trim_end_matches('0').trim_end_matches('.').to_string()
                };
                (n, text)
            })
            .collect();
        {
            let c = &mut self.canvas;
            c.begin_frame(None);
            c.clear(BG);
            c.fill_rrect(
                Rect::new(10.0, 10.0, W as f32 - 20.0, H as f32 - 20.0),
                9.0,
                PANEL,
            );
            c.stroke_rrect(
                Rect::new(10.0, 10.0, W as f32 - 20.0, H as f32 - 20.0),
                9.0,
                1.0,
                BORDER,
            );

            // Header.
            c.text(TITLE, 24.0, 24.0, ACCENT, "MANGO AMEN");
            c.text(SMALL, 184.0, 32.0, DIM, "break slicer / step instrument");
            if sample.is_some() {
                let name = path.rsplit('/').next().unwrap_or(&path);
                c.text_right(SMALL, W as f32 - 26.0, 30.0, DIM, name);
            }
        }

        self.paint_wave(&sample, &slices, &path);
        self.paint_toolbar(mode);
        self.paint_knobs(&knob_values);
        self.paint_sequencer(&pattern, playhead);
        {
            let c = &mut self.canvas;
            c.text(
                TINY,
                22.0,
                H as f32 - 20.0,
                FAINT,
                "click a step to toggle · right-click or wheel to change its slice · LOAD BREAK opens an audio file",
            );
            c.text_right(
                TINY,
                W as f32 - 22.0,
                H as f32 - 20.0,
                FAINT,
                "AUTO = transient slices · EQUAL = fixed divisions",
            );
        }
        self.present();
    }

    fn paint_wave(
        &mut self,
        sample: &Option<Arc<os_engine::sample::Sample>>,
        slices: &[(usize, usize)],
        path: &str,
    ) {
        let c = &mut self.canvas;
        c.fill_rrect(WAVE_RECT, 6.0, WAVE_BG);
        c.stroke_rrect(WAVE_RECT, 6.0, 1.0, BORDER);
        let inner = Rect::new(
            WAVE_RECT.x + 10.0,
            WAVE_RECT.y + 26.0,
            WAVE_RECT.w - 20.0,
            WAVE_RECT.h - 36.0,
        );
        c.line(inner.x, inner.cy(), inner.right(), inner.cy(), 1.0, GRID);
        for i in 1..8 {
            let x = inner.x + inner.w * i as f32 / 8.0;
            c.line(x, inner.y, x, inner.bottom(), 1.0, Color::rgb(0x18181e));
        }
        match sample {
            Some(sample) => {
                let frames = sample.frames().max(1);
                for px in 0..inner.w as usize {
                    let a = px * frames / inner.w as usize;
                    let b = ((px + 1) * frames / inner.w as usize)
                        .max(a + 1)
                        .min(frames);
                    let mut lo = 0.0f32;
                    let mut hi = 0.0f32;
                    for i in a..b {
                        let v = (sample.left[i] + sample.right[i]) * 0.5;
                        lo = lo.min(v);
                        hi = hi.max(v);
                    }
                    let x = inner.x + px as f32;
                    let y0 = inner.cy() - hi * inner.h * 0.46;
                    let y1 = inner.cy() - lo * inner.h * 0.46;
                    c.line(x, y0, x, y1.max(y0 + 0.5), 1.0, WAVE);
                }
                for (n, &(start, _)) in slices.iter().take(64).enumerate() {
                    let x = inner.x + start as f32 / frames as f32 * inner.w;
                    let beat = n % 4 == 0;
                    c.line(
                        x,
                        inner.y,
                        x,
                        inner.bottom(),
                        1.0,
                        if beat { BREAK } else { Color::rgb(0x3d5a62) },
                    );
                    if beat && slices.len() <= 32 {
                        c.text(TINY, x + 2.0, inner.y + 1.0, BREAK, &format!("{}", n + 1));
                    }
                }
                let name = path.rsplit('/').next().unwrap_or(path);
                c.text(SMALL, WAVE_RECT.x + 12.0, WAVE_RECT.y + 7.0, TEXT, name);
                let seconds = frames as f64 / f64::from(sample.rate.max(1));
                c.text_right(
                    SMALL,
                    WAVE_RECT.right() - 12.0,
                    WAVE_RECT.y + 7.0,
                    DIM,
                    &format!(
                        "{:.2} s · {} Hz · {} slices",
                        seconds,
                        sample.rate as u32,
                        slices.len()
                    ),
                );
            }
            None => {
                // A dim placeholder break: four decaying hits, so the empty editor still reads as a slicer.
                for hit in 0..4 {
                    let start = 0.08 + hit as f32 * 0.24;
                    let x0 = inner.x + inner.w * start;
                    let width = inner.w * 0.16;
                    for i in 0..40 {
                        let t = i as f32 / 40.0;
                        let x = x0 + width * t;
                        let amp = (1.0 - t) * (1.0 - t) * inner.h * 0.36;
                        let v = (t * 42.0 + hit as f32 * 2.0).sin() * amp;
                        c.line(x, inner.cy(), x, inner.cy() - v, 1.0, Color::rgb(0x263238));
                    }
                }
                c.text_center(
                    LABEL,
                    Rect::new(inner.x, inner.cy() - 8.0, inner.w, 18.0),
                    DIM,
                    "LOAD A BREAK TO BEGIN",
                );
                c.text_center(
                    SMALL,
                    Rect::new(inner.x, inner.cy() + 12.0, inner.w, 14.0),
                    FAINT,
                    "WAV · AIFF · FLAC · MP3 · OGG",
                );
            }
        }
    }

    fn paint_toolbar(&mut self, mode: u8) {
        let mut zones = Vec::new();
        {
            let c = &mut self.canvas;
            for (r, label, on, hit) in [
                (LOAD, "LOAD BREAK", false, Hit::Load),
                (AUTO, "AUTO", mode == 0, Hit::Auto),
                (EQUAL, "EQUAL", mode == 1, Hit::Equal),
                (CLEAR, "CLEAR", false, Hit::Clear),
                (EXPORT, "EXPORT MIDI", false, Hit::Export),
            ] {
                button(c, r, label, on);
                zones.push((r, hit));
            }
            c.text(
                SMALL,
                468.0,
                271.0,
                FAINT,
                if mode == 0 {
                    "transient detection builds the slice map"
                } else {
                    "equal divisions build the slice map"
                },
            );
        }
        self.zones.extend(zones);
    }

    fn paint_knobs(&mut self, values: &[(f32, String)]) {
        let mut zones = Vec::new();
        {
            let c = &mut self.canvas;
            let panel = Rect::new(20.0, 296.0, 960.0, 116.0);
            c.fill_rrect(panel, 6.0, Color::rgb(0x1a1a20));
            c.stroke_rrect(panel, 6.0, 1.0, BORDER);
            c.text(TINY, 30.0, 302.0, FAINT, "PERFORMANCE MACROS");
            for (slot, (id, label, cx)) in KNOBS.iter().enumerate() {
                let (n, text) = &values[slot];
                let accent = if *id == "break" { BREAK } else { ACCENT };
                c.text_center(BOLD, Rect::new(cx - 90.0, 310.0, 180.0, 14.0), TEXT, label);
                paint_knob(c, *cx, KNOB_Y, KNOB_R, *n, text, accent);
                c.text_center(
                    SMALL,
                    Rect::new(cx - 90.0, KNOB_Y + KNOB_R + 8.0, 180.0, 12.0),
                    DIM,
                    text,
                );
                zones.push((
                    Rect::new(
                        cx - KNOB_R - 8.0,
                        310.0,
                        (KNOB_R + 8.0) * 2.0,
                        KNOB_R * 2.0 + 40.0,
                    ),
                    Hit::Knob(id),
                ));
            }
        }
        self.zones.extend(zones);
    }

    fn paint_sequencer(&mut self, pattern: &Pattern, playhead: usize) {
        let mut zones = Vec::new();
        let c = &mut self.canvas;
        c.line(20.0, 438.0, W as f32 - 20.0, 438.0, 1.0, BORDER);
        c.text(BOLD, 20.0, 447.0, TEXT, "STEP SEQUENCER");
        c.text(
            SMALL,
            166.0,
            449.0,
            DIM,
            "32 steps · 1/8 notes · each step plays one slice",
        );
        c.text_right(
            SMALL,
            W as f32 - 20.0,
            449.0,
            FAINT,
            "right-click: slice +1 · wheel: slice ±1",
        );
        for i in 0..STEPS {
            let row = i / 16;
            let col = i % 16;
            let r = Rect::new(
                GRID_X + col as f32 * (PAD_W + PAD_GAP),
                GRID_Y + row as f32 * (PAD_H + ROW_GAP),
                PAD_W,
                PAD_H,
            );
            let step = pattern.steps[i];
            let playing = i == playhead;
            let selected = i == self.selected;
            let fill = if step.on { PAD_ON } else { PAD };
            c.fill_rrect(r, 4.0, fill);
            if playing {
                c.fill_rect(Rect::new(r.x, r.bottom() - 3.0, r.w, 3.0), BREAK);
            }
            c.stroke_rrect(
                r,
                4.0,
                1.0,
                if selected {
                    BREAK
                } else if i % 4 == 0 {
                    Color::rgb(0x62626e)
                } else {
                    Color::rgb(0x36363e)
                },
            );
            if selected {
                c.stroke_rrect(r.outset(1.0), 5.0, 1.0, Color::rgb(0x9fe4f0));
            }
            c.text_center(
                SMALL,
                Rect::new(r.x, r.y + 4.0, r.w, 12.0),
                if step.on { TEXT } else { DIM },
                &format!("{}", i + 1),
            );
            c.text_center(
                SMALL,
                Rect::new(r.x, r.y + 20.0, r.w, 12.0),
                if step.on { Color::rgb(0xf2d2ac) } else { DIM },
                &format!("S{}", step.slice + 1),
            );
            if step.pitch != 0 {
                c.text_right(
                    TINY,
                    r.right() - 3.0,
                    r.bottom() - 11.0,
                    Color::rgb(0xf0c88c),
                    &format!("{:+}", step.pitch),
                );
            }
            if step.reverse {
                c.text(TINY, r.x + 3.0, r.bottom() - 11.0, BREAK, "R");
            }
            zones.push((r, Hit::Step(i)));
        }

        // Selected-step inspector.
        let step = pattern.steps[self.selected.min(STEPS - 1)];
        let c = &mut self.canvas;
        c.fill_rrect(INSPECTOR, 6.0, Color::rgb(0x1a1a20));
        c.stroke_rrect(INSPECTOR, 6.0, 1.0, BORDER);
        c.text(
            TINY,
            INSPECTOR.x + 10.0,
            INSPECTOR.y + 8.0,
            FAINT,
            "SELECTED STEP",
        );
        c.text(
            BOLD,
            INSPECTOR.x + 10.0,
            INSPECTOR.y + 20.0,
            TEXT,
            &format!("STEP {:02}", self.selected + 1),
        );
        let on = Rect::new(INSPECTOR.x + 10.0, INSPECTOR.y + 30.0, 70.0, 22.0);
        button(c, on, if step.on { "ON" } else { "OFF" }, step.on);
        zones.push((on, Hit::StepOn));
        let rev = Rect::new(INSPECTOR.x + 88.0, INSPECTOR.y + 30.0, 72.0, 22.0);
        button(c, rev, "REVERSE", step.reverse);
        zones.push((rev, Hit::StepReverse));

        let row = INSPECTOR.y + 60.0;
        c.text(SMALL, INSPECTOR.x + 10.0, row + 7.0, DIM, "SLICE");
        let minus = Rect::new(INSPECTOR.x + 54.0, row, 22.0, 22.0);
        button(c, minus, "-", false);
        zones.push((minus, Hit::SliceDown));
        c.text_center(
            BOLD,
            Rect::new(INSPECTOR.x + 78.0, row + 5.0, 40.0, 14.0),
            TEXT,
            &format!("S{}", step.slice + 1),
        );
        let plus = Rect::new(INSPECTOR.x + 120.0, row, 22.0, 22.0);
        button(c, plus, "+", false);
        zones.push((plus, Hit::SliceUp));

        let row = INSPECTOR.y + 88.0;
        c.text(SMALL, INSPECTOR.x + 10.0, row + 7.0, DIM, "PITCH");
        let minus = Rect::new(INSPECTOR.x + 54.0, row, 22.0, 22.0);
        button(c, minus, "-", false);
        zones.push((minus, Hit::PitchDown));
        c.text_center(
            BOLD,
            Rect::new(INSPECTOR.x + 78.0, row + 5.0, 40.0, 14.0),
            TEXT,
            &format!("{:+}", step.pitch),
        );
        let plus = Rect::new(INSPECTOR.x + 120.0, row, 22.0, 22.0);
        button(c, plus, "+", false);
        zones.push((plus, Hit::PitchUp));
        self.zones.extend(zones);
    }

    fn present(&mut self) {
        let len = (self.size.0 * self.size.1) as usize;
        if self.buffer.len() != len {
            self.buffer.resize(len, 0);
        }
        self.canvas.copy_to_xrgb(&mut self.buffer);
        self.window.blit(&self.buffer, self.size.0, self.size.1);
    }
}

fn button(c: &mut Canvas, r: Rect, text: &str, on: bool) {
    c.fill_rrect(r, 4.0, if on { ACCENT_DARK } else { PANEL_HI });
    c.stroke_rrect(r, 4.0, 1.0, if on { ACCENT } else { Color::rgb(0x4a4a56) });
    c.text_center(LABEL, r, if on { TEXT } else { DIM }, text);
}

fn paint_knob(c: &mut Canvas, cx: f32, cy: f32, r: f32, value: f32, text: &str, accent: Color) {
    let v = value.clamp(0.0, 1.0);
    c.fill_circle(cx, cy + 1.5, r + 1.0, Color::rgb(0x0c0c10));
    c.fill_circle(cx, cy, r, Color::rgb(0x2b2b33));
    c.stroke_circle(cx, cy, r, 1.0, Color::rgb(0x4a4a56));
    let start = std::f32::consts::PI * 0.75;
    let sweep = std::f32::consts::PI * 1.5;
    c.arc(cx, cy, r - 2.0, start, sweep, 2.0, Color::rgb(0x3a3a44));
    c.arc(cx, cy, r - 2.0, start, sweep * v, 2.5, accent);
    let a = start + sweep * v;
    let (sin, cos) = a.sin_cos();
    c.line(
        cx + cos * 5.0,
        cy + sin * 5.0,
        cx + cos * (r - 4.0),
        cy + sin * (r - 4.0),
        2.0,
        Color::rgb(0xf2eadc),
    );
    c.text_center(
        TINY,
        Rect::new(cx - 40.0, cy + 1.0, 80.0, 9.0),
        Color::rgb(0xc8c8cf),
        text,
    );
}

fn knob_norm(y: f32) -> f32 {
    (1.0 - (y - (KNOB_Y - KNOB_R)) / (KNOB_R * 2.0)).clamp(0.0, 1.0)
}
