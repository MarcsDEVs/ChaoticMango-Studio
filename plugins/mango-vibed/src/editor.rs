// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Native Mango editor for Mango Vibed: an LMMS-style impulse display, octave and string
//! selectors, waveform buttons and the nine physical-model controls of the plugin.

use std::any::Any;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use nih_plug::prelude::*;
use os_plugkit::gui::{self, Button, Input};
use os_plugkit::vals::Vals;
use os_ui::{Canvas, Color, Font, Rect};

use crate::VibedParams;

pub const W: u32 = 800;
pub const H: u32 = 580;

const BG: Color = Color::rgb(0x0f1318);
const FACE_TOP: Color = Color::rgb(0x3d4854);
const FACE_BOT: Color = Color::rgb(0x252e37);
const EDGE_LIGHT: Color = Color::rgb(0x606c78);
const EDGE_DARK: Color = Color::rgb(0x0c1116);
const DISPLAY: Color = Color::rgb(0x101719);
const TEXT: Color = Color::rgb(0xd8d5cc);
const DIM: Color = Color::rgb(0x99a3ac);
const FAINT: Color = Color::rgb(0x6d7882);
const AMBER: Color = Color::rgb(0xe4a13e);
const AMBER_HI: Color = Color::rgb(0xf4c36b);
const AMBER_DARK: Color = Color::rgb(0x72501f);
const BTN: Color = Color::rgb(0x2a333b);
const BTN_ON: Color = Color::rgb(0x674821);
const LED_OFF: Color = Color::rgb(0x352918);
const GRID: Color = Color::rgb(0x3e6849);
const GRID_HI: Color = Color::rgb(0x6e9d74);
const PICK_COL: Color = Color::rgb(0xd9a245);
const PICKUP_COL: Color = Color::rgb(0x7fb0d9);

const SMALL: Font = Font::new(10);
const TINY: Font = Font::new(9);
const TITLE: Font = Font::new(27).bold();
const BOLD: Font = Font::new(11).bold();
const LOGO: Font = Font::new(12).bold();

const WAVE_NAMES: [&str; 6] = [
    "SINE",
    "TRIANGLE",
    "SAW",
    "SQUARE",
    "WHITE NOISE",
    "USER WAVE",
];
const OCTAVES: [&str; 9] = ["-2", "-1", "F", "2", "3", "4", "5", "6", "7"];
const STRINGS: [&str; 9] = ["1", "2", "3", "4", "5", "6", "7", "8", "9"];

const STR_X: f32 = 32.0;
const STR_Y: f32 = 86.0;
const CELL_W: f32 = 40.0;
const CELL_H: f32 = 24.0;
const CELL_GAP: f32 = 4.0;
const OCT_Y: f32 = 220.0;
const IMPULSE: Rect = Rect::new(32.0, 174.0, 128.0, 24.0);
const GRAPH: Rect = Rect::new(190.0, 64.0, 440.0, 222.0);
const SMOOTH: Rect = Rect::new(190.0, 296.0, 140.0, 26.0);
const NORMALIZE: Rect = Rect::new(340.0, 296.0, 150.0, 26.0);
const WAVE_X: f32 = 644.0;
const WAVE_Y: f32 = 86.0;
const WAVE_W: f32 = 134.0;
const WAVE_H: f32 = 25.0;
const WAVE_GAP: f32 = 4.0;
const POWER: Rect = Rect::new(644.0, 272.0, 134.0, 26.0);
const MODEL_PLATE: Rect = Rect::new(644.0, 326.0, 134.0, 150.0);

#[derive(Clone, Copy)]
struct Knob {
    id: &'static str,
    label: &'static str,
    x: f32,
    y: f32,
    r: f32,
}

const KNOBS: [Knob; 9] = [
    Knob {
        id: "vol",
        label: "VOLUME",
        x: 260.0,
        y: 374.0,
        r: 26.0,
    },
    Knob {
        id: "damp",
        label: "STIFFNESS",
        x: 370.0,
        y: 374.0,
        r: 26.0,
    },
    Knob {
        id: "pick",
        label: "PICK",
        x: 480.0,
        y: 374.0,
        r: 26.0,
    },
    Knob {
        id: "pickup",
        label: "PICKUP",
        x: 590.0,
        y: 374.0,
        r: 26.0,
    },
    Knob {
        id: "detune",
        label: "DETUNE",
        x: 320.0,
        y: 480.0,
        r: 26.0,
    },
    Knob {
        id: "bright",
        label: "BRIGHTNESS",
        x: 430.0,
        y: 480.0,
        r: 26.0,
    },
    Knob {
        id: "rel",
        label: "RELEASE",
        x: 540.0,
        y: 480.0,
        r: 26.0,
    },
    Knob {
        id: "vrate",
        label: "RATE",
        x: 62.0,
        y: 402.0,
        r: 21.0,
    },
    Knob {
        id: "vdepth",
        label: "DEPTH",
        x: 128.0,
        y: 402.0,
        r: 21.0,
    },
];

const K_DAMP: usize = 1;
const K_PICK: usize = 2;
const K_PICKUP: usize = 3;
const K_BRIGHT: usize = 5;
const K_REL: usize = 6;
const K_RATE: usize = 7;
const K_DEPTH: usize = 8;

pub struct VibedEditor {
    params: Arc<VibedParams>,
    scale: AtomicU32,
    slot: gui::Slot,
}

impl VibedEditor {
    pub fn new(params: Arc<VibedParams>) -> Self {
        Self {
            params,
            scale: AtomicU32::new(1.0f32.to_bits()),
            slot: Default::default(),
        }
    }
}

impl Editor for VibedEditor {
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
        let size = (
            ((W as f32) * scale).round() as u32,
            ((H as f32) * scale).round() as u32,
        );
        let thread = gui::spawn(parent, size, &self.slot, move |window| {
            let Ok(canvas) = Canvas::new(size.0, size.1, scale) else {
                return;
            };
            let string = params.string.value().clamp(0, 8) as usize;
            let octave = params.octave.value().clamp(0, 8) as usize;
            let wave = params.wave.value().clamp(0, 5) as usize;
            let impulse = params.impulse.value();
            let power = params.power.value();
            let smooth = params.smooth.value();
            let normalize = params.normalize.value();
            Window {
                window,
                canvas,
                buffer: vec![0; (size.0 * size.1) as usize],
                size,
                scale,
                params,
                context,
                vals: None,
                dragging: None,
                string,
                octave,
                wave,
                impulse,
                power,
                smooth,
                normalize,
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

struct Window {
    window: gui::Window,
    canvas: Canvas,
    buffer: Vec<u32>,
    size: (u32, u32),
    scale: f32,
    params: Arc<VibedParams>,
    context: Arc<dyn GuiContext>,
    vals: Option<Vals>,
    dragging: Option<String>,
    string: usize,
    octave: usize,
    wave: usize,
    impulse: bool,
    power: bool,
    smooth: bool,
    normalize: bool,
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
                Input::Move { y, .. } => self.moved(y / self.scale),
                Input::Up { .. } => {
                    if let Some(id) = self.dragging.take() {
                        if let Some(v) = &mut self.vals {
                            v.end(&id);
                        }
                    }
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

    fn down(&mut self, x: f32, y: f32, right: bool) {
        for i in 0..9 {
            let r = selector_rect(STR_X, STR_Y, i);
            if r.contains(x, y) {
                self.vals().edit_plain("string", i as f32);
                self.string = i;
                self.dirty = true;
                return;
            }
        }
        for i in 0..9 {
            let r = selector_rect(STR_X, OCT_Y, i);
            if r.contains(x, y) {
                self.vals().edit_plain("octave", i as f32);
                self.octave = i;
                self.dirty = true;
                return;
            }
        }
        for i in 0..WAVE_NAMES.len() {
            if wave_rect(i).contains(x, y) {
                self.vals().edit_plain("wave", i as f32);
                self.wave = i;
                self.dirty = true;
                return;
            }
        }
        if IMPULSE.contains(x, y) {
            self.impulse = !self.impulse;
            let on = self.impulse;
            self.vals()
                .edit_plain("impulse", if on { 1.0 } else { 0.0 });
            self.dirty = true;
            return;
        }
        if SMOOTH.contains(x, y) {
            self.smooth = !self.smooth;
            let on = self.smooth;
            self.vals().edit_plain("smooth", if on { 1.0 } else { 0.0 });
            self.dirty = true;
            return;
        }
        if NORMALIZE.contains(x, y) {
            self.normalize = !self.normalize;
            let on = self.normalize;
            self.vals().edit_plain("norm", if on { 1.0 } else { 0.0 });
            self.dirty = true;
            return;
        }
        if POWER.contains(x, y) {
            self.power = !self.power;
            let on = self.power;
            self.vals().edit_plain("power", if on { 1.0 } else { 0.0 });
            self.dirty = true;
            return;
        }
        for k in &KNOBS {
            let dx = x - k.x;
            let dy = y - k.y;
            if dx * dx + dy * dy > (k.r + 7.0) * (k.r + 7.0) {
                continue;
            }
            if right {
                if let Some(v) = &mut self.vals {
                    v.edit(k.id, v.default_norm(k.id));
                }
            } else {
                let v = self.vals();
                v.begin(k.id);
                v.set(k.id, knob_norm(y, k.y, k.r));
                self.dragging = Some(k.id.to_string());
            }
            self.dirty = true;
            return;
        }
    }

    fn moved(&mut self, y: f32) {
        if let Some(id) = self.dragging.clone() {
            if let Some(k) = KNOBS.iter().find(|k| k.id == id) {
                if let Some(v) = &mut self.vals {
                    v.set(&id, knob_norm(y, k.y, k.r));
                }
                self.dirty = true;
            }
        }
    }

    fn paint(&mut self) {
        self.dirty = false;
        // Host automation and preset loads change the params; the selectors must follow.
        self.string = self.params.string.value().clamp(0, 8) as usize;
        self.octave = self.params.octave.value().clamp(0, 8) as usize;
        self.wave = self.params.wave.value().clamp(0, 5) as usize;
        self.impulse = self.params.impulse.value();
        self.power = self.params.power.value();
        self.smooth = self.params.smooth.value();
        self.normalize = self.params.normalize.value();
        let knobs: Vec<(f32, String)> = KNOBS
            .iter()
            .map(|k| {
                let n = self.vals().norm(k.id);
                let text = self.vals().text(k.id);
                (n, text)
            })
            .collect();
        let string = self.string;
        let octave = self.octave;
        let wave = self.wave;
        let impulse = self.impulse;
        let power = self.power;
        let smooth = self.smooth;
        let normalize = self.normalize;

        let c = &mut self.canvas;
        c.begin_frame(None);
        c.clear(BG);
        metal_face(c);
        paint_header(c);
        paint_selector_group(c, string, octave);
        paint_vibrato_group(c);
        paint_graph(
            c,
            knobs[K_PICK].0,
            knobs[K_PICKUP].0,
            knobs[K_DAMP].0,
            knobs[K_BRIGHT].0,
            knobs[K_REL].0,
            knobs[K_RATE].0,
            knobs[K_DEPTH].0,
            wave,
            smooth,
            normalize,
            power,
            impulse,
        );
        paint_wave_buttons(c, wave);
        paint_toggle(c, IMPULSE, "IMPULSE", impulse);
        paint_toggle(c, SMOOTH, "SMOOTH", smooth);
        paint_toggle(c, NORMALIZE, "NORMALIZE", normalize);
        paint_toggle(c, POWER, "ENABLE STRING", power);
        paint_model_plate(c);
        for (i, k) in KNOBS.iter().enumerate() {
            draw_knob(c, k, knobs[i].0, &knobs[i].1);
        }
        paint_footer(c);
        paint_screws(c);
        self.present();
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

fn knob_norm(y: f32, center: f32, r: f32) -> f32 {
    (1.0 - (y - (center - r)) / (r * 2.0)).clamp(0.0, 1.0)
}

fn selector_rect(x: f32, y: f32, i: usize) -> Rect {
    let col = (i % 3) as f32;
    let row = (i / 3) as f32;
    Rect::new(
        x + col * (CELL_W + CELL_GAP),
        y + row * (CELL_H + CELL_GAP),
        CELL_W,
        CELL_H,
    )
}

fn wave_rect(i: usize) -> Rect {
    Rect::new(
        WAVE_X,
        WAVE_Y + i as f32 * (WAVE_H + WAVE_GAP),
        WAVE_W,
        WAVE_H,
    )
}

fn metal_face(c: &mut Canvas) {
    c.fill_rect_gradient(
        Rect::new(8.0, 8.0, W as f32 - 16.0, H as f32 - 16.0),
        FACE_TOP,
        FACE_BOT,
        8.0,
    );
    c.stroke_rrect(
        Rect::new(8.0, 8.0, W as f32 - 16.0, H as f32 - 16.0),
        8.0,
        1.0,
        EDGE_DARK,
    );
    c.stroke_rrect(
        Rect::new(9.5, 9.5, W as f32 - 19.0, H as f32 - 19.0),
        7.0,
        1.0,
        EDGE_LIGHT,
    );
    c.line(18.0, 10.0, W as f32 - 18.0, 10.0, 1.0, Color::rgb(0x505c68));
}

fn paint_header(c: &mut Canvas) {
    c.text(TITLE, 24.0, 14.0, Color::rgb(0x20262c), "VIBED");
    c.text(TITLE, 23.0, 13.0, AMBER, "VIBED");
    c.text(SMALL, 126.0, 26.0, DIM, "VIBRATING STRING MODELER");
    let tag = Rect::new(W as f32 - 66.0, 19.0, 46.0, 18.0);
    c.fill_rrect(tag, 3.0, Color::rgb(0x232b33));
    c.stroke_rrect(tag, 3.0, 1.0, Color::rgb(0x4c5762));
    c.text_center(TINY, tag, FAINT, "LMMS");
    c.line(22.0, 52.0, W as f32 - 22.0, 52.0, 1.0, EDGE_DARK);
    c.line(22.0, 53.0, W as f32 - 22.0, 53.0, 1.0, Color::rgb(0x4a5560));
}

fn paint_selector_group(c: &mut Canvas, string: usize, octave: usize) {
    let group = Rect::new(22.0, 62.0, 152.0, 252.0);
    c.fill_rrect(group, 5.0, Color::rgb(0x28323a));
    c.stroke_rrect(group, 5.0, 1.0, Color::rgb(0x47525d));
    c.line(
        group.x + 2.0,
        group.y + 1.0,
        group.right() - 2.0,
        group.y + 1.0,
        1.0,
        Color::rgb(0x56616d),
    );
    c.text(LOGO, 32.0, 69.0, AMBER, "STRING");
    for i in 0..9 {
        let r = selector_rect(STR_X, STR_Y, i);
        paint_cell(c, r, STRINGS[i], i == string, false);
    }
    c.text(LOGO, 32.0, 205.0, AMBER, "OCTAVE");
    for i in 0..9 {
        let r = selector_rect(STR_X, OCT_Y, i);
        paint_cell(c, r, OCTAVES[i], i == octave, false);
    }
}

fn paint_cell(c: &mut Canvas, r: Rect, label: &str, on: bool, small: bool) {
    c.fill_rrect(r, 3.0, if on { BTN_ON } else { BTN });
    c.stroke_rrect(r, 3.0, 1.0, if on { AMBER } else { Color::rgb(0x47525d) });
    if on {
        c.line(
            r.x + 4.0,
            r.bottom() - 2.0,
            r.right() - 4.0,
            r.bottom() - 2.0,
            1.5,
            AMBER,
        );
    }
    let font = if small { TINY } else { BOLD };
    c.text_center(font, r, if on { Color::rgb(0xffdfa4) } else { DIM }, label);
}

fn paint_vibrato_group(c: &mut Canvas) {
    let group = Rect::new(22.0, 322.0, 152.0, 148.0);
    c.fill_rrect(group, 5.0, Color::rgb(0x28323a));
    c.stroke_rrect(group, 5.0, 1.0, Color::rgb(0x47525d));
    c.line(
        group.x + 2.0,
        group.y + 1.0,
        group.right() - 2.0,
        group.y + 1.0,
        1.0,
        Color::rgb(0x56616d),
    );
    c.text(LOGO, 32.0, 330.0, AMBER, "VIBRATO");
    c.line(
        32.0,
        346.0,
        group.right() - 10.0,
        346.0,
        1.0,
        Color::rgb(0x3d4751),
    );
}

fn paint_graph(
    c: &mut Canvas,
    pick: f32,
    pickup: f32,
    damping: f32,
    brightness: f32,
    release: f32,
    vib_rate: f32,
    vib_depth: f32,
    wave: usize,
    smooth: bool,
    normalize: bool,
    power: bool,
    impulse: bool,
) {
    let head = Rect::new(GRAPH.x, GRAPH.y, GRAPH.w, 18.0);
    c.fill_rrect(
        Rect::new(GRAPH.x, GRAPH.y, GRAPH.w, GRAPH.h),
        4.0,
        Color::rgb(0x2a333c),
    );
    c.fill_rrect(head, 4.0, Color::rgb(0x333d47));
    c.line(
        GRAPH.x + 2.0,
        GRAPH.y + 17.0,
        GRAPH.right() - 2.0,
        GRAPH.y + 17.0,
        1.0,
        Color::rgb(0x1a2127),
    );
    c.text(TINY, GRAPH.x + 8.0, GRAPH.y + 4.0, DIM, "IMPULSE EDITOR");
    let info = format!("PICK {pick:.2}    PICKUP {pickup:.2}");
    c.text_right(TINY, GRAPH.right() - 8.0, GRAPH.y + 4.0, FAINT, &info);

    let inner = Rect::new(GRAPH.x + 3.0, GRAPH.y + 20.0, GRAPH.w - 6.0, GRAPH.h - 23.0);
    c.fill_rect(inner, DISPLAY);
    c.stroke_rrect(inner, 0.0, 1.0, Color::rgb(0x27452f));
    for i in 0..=10 {
        let x = inner.x + inner.w * i as f32 / 10.0;
        c.line(x, inner.y, x, inner.bottom(), 1.0, GRID);
    }
    for i in 0..=8 {
        let y = inner.y + inner.h * i as f32 / 8.0;
        c.line(inner.x, y, inner.right(), y, 1.0, GRID);
    }
    c.stroke_rrect(inner, 0.0, 1.0, GRID_HI);

    let n = 128;
    let mut samples: Vec<f32> = (0..n)
        .map(|i| wave_value(wave, i as f32 / n as f32, vib_rate, vib_depth))
        .collect();
    if smooth {
        for _ in 0..2 {
            for i in 1..samples.len() {
                samples[i] = samples[i] * 0.55 + samples[i - 1] * 0.45;
            }
        }
    }
    if normalize {
        let peak = samples.iter().fold(0.0_f32, |a, s| a.max(s.abs()));
        if peak > 0.001 {
            for s in &mut samples {
                *s /= peak;
            }
        }
    }
    let amp = inner.h
        * 0.30
        * (0.52 + brightness * 0.48)
        * (1.0 - damping * 0.45)
        * (0.55 + release * 0.45);
    let mid = inner.cy();
    let col = if power {
        Color::rgb(0xd9a441)
    } else {
        Color::rgb(0x655333)
    };
    let mut prev = (inner.x, mid);
    for (i, s) in samples.iter().enumerate() {
        let t = i as f32 / (n - 1) as f32;
        let x = inner.x + t * inner.w;
        let env = 1.0 - 0.30 * t;
        let y = (mid + s * amp * env).clamp(inner.y + 2.0, inner.bottom() - 2.0);
        c.line(prev.0, prev.1, x, y, 1.4, col);
        prev = (x, y);
    }
    if impulse {
        let x = inner.x + pick * inner.w;
        c.line(
            x,
            inner.y + 2.0,
            x,
            inner.bottom() - 2.0,
            1.0,
            Color::rgb(0x8a6a2c),
        );
    }
    let base = inner.bottom() - 3.0;
    let px = inner.x + pick * inner.w;
    let rx = inner.x + pickup * inner.w;
    c.fill_polygon(
        &[(px, base - 8.0), (px - 4.0, base), (px + 4.0, base)],
        PICK_COL,
    );
    c.fill_polygon(
        &[(rx, base - 8.0), (rx - 4.0, base), (rx + 4.0, base)],
        PICKUP_COL,
    );
    c.text(TINY, inner.x + 4.0, inner.y + 3.0, FAINT, "P");
    c.text(TINY, inner.x + 14.0, inner.y + 3.0, FAINT, "PU");
}

fn paint_wave_buttons(c: &mut Canvas, wave: usize) {
    c.text(LOGO, WAVE_X, 66.0, AMBER, "WAVEFORM");
    for (i, name) in WAVE_NAMES.iter().enumerate() {
        let r = wave_rect(i);
        let on = i == wave;
        c.fill_rrect(r, 3.0, if on { BTN_ON } else { BTN });
        c.stroke_rrect(r, 3.0, 1.0, if on { AMBER } else { Color::rgb(0x47525d) });
        let icon_col = if on { AMBER_HI } else { DIM };
        draw_wave_icon(c, r.x + 8.0, r.y + 6.0, 28.0, r.h - 12.0, i, icon_col);
        c.text(
            SMALL,
            r.x + 44.0,
            r.y + 7.0,
            if on { Color::rgb(0xffdfa4) } else { DIM },
            name,
        );
        if on {
            c.line(
                r.x + 4.0,
                r.bottom() - 2.0,
                r.right() - 4.0,
                r.bottom() - 2.0,
                1.5,
                AMBER,
            );
        }
    }
}

fn paint_toggle(c: &mut Canvas, r: Rect, label: &str, on: bool) {
    c.fill_rrect(r, 3.0, if on { BTN_ON } else { BTN });
    c.stroke_rrect(r, 3.0, 1.0, if on { AMBER } else { Color::rgb(0x47525d) });
    let led = if on { AMBER_HI } else { LED_OFF };
    c.fill_circle(r.x + 11.0, r.cy(), 4.0, led);
    if on {
        c.fill_circle(r.x + 11.0, r.cy(), 1.7, Color::rgb(0xffe8ba));
    }
    c.text_center(
        SMALL,
        Rect::new(r.x + 18.0, r.y, r.w - 22.0, r.h),
        if on { TEXT } else { DIM },
        label,
    );
}

fn paint_model_plate(c: &mut Canvas) {
    c.fill_rrect(MODEL_PLATE, 5.0, Color::rgb(0x28323a));
    c.stroke_rrect(MODEL_PLATE, 5.0, 1.0, Color::rgb(0x47525d));
    c.text(
        LOGO,
        MODEL_PLATE.x + 10.0,
        MODEL_PLATE.y + 8.0,
        AMBER,
        "MODEL",
    );
    for (i, y) in [360.0, 380.0, 400.0].iter().enumerate() {
        let x0 = MODEL_PLATE.x + 10.0;
        let x1 = MODEL_PLATE.right() - 10.0;
        c.line(x0, *y, x1, *y, 1.0, Color::rgb(0x66727e));
        c.fill_circle(x0, *y, 1.5, if i == 0 { PICK_COL } else { DIM });
    }
    c.text(TINY, MODEL_PLATE.x + 10.0, 414.0, DIM, "9-STRING");
    c.text(TINY, MODEL_PLATE.x + 10.0, 430.0, DIM, "PHYSICAL");
    c.text(TINY, MODEL_PLATE.x + 10.0, 446.0, DIM, "PLUCKED");
}

fn paint_footer(c: &mut Canvas) {
    c.line(
        22.0,
        538.0,
        W as f32 - 22.0,
        538.0,
        1.0,
        Color::rgb(0x1a2026),
    );
    c.text(TINY, 24.0, 548.0, FAINT, "DRAG KNOBS - RIGHT-CLICK RESETS");
}

fn paint_screws(c: &mut Canvas) {
    for (x, y) in [
        (18.0, 18.0),
        (W as f32 - 18.0, 18.0),
        (18.0, H as f32 - 18.0),
        (W as f32 - 18.0, H as f32 - 18.0),
    ] {
        c.fill_circle(x, y, 4.0, Color::rgb(0x202830));
        c.stroke_circle(x, y, 4.0, 1.0, Color::rgb(0x59646f));
        c.line(x - 2.0, y, x + 2.0, y, 1.0, Color::rgb(0x0d1115));
    }
}

fn draw_knob(c: &mut Canvas, k: &Knob, n: f32, text: &str) {
    let start = std::f32::consts::PI * 0.75;
    let sweep = std::f32::consts::PI * 1.5;
    for i in 0..=10 {
        let a = start + sweep * i as f32 / 10.0;
        let (sin, cos) = a.sin_cos();
        c.line(
            k.x + cos * (k.r + 3.5),
            k.y + sin * (k.r + 3.5),
            k.x + cos * (k.r + 6.5),
            k.y + sin * (k.r + 6.5),
            1.0,
            FAINT,
        );
    }
    c.fill_circle(k.x, k.y, k.r + 3.0, Color::rgb(0x1a2026));
    c.stroke_circle(k.x, k.y, k.r + 3.0, 1.0, Color::rgb(0x4b5661));
    c.fill_circle(k.x, k.y, k.r, Color::rgb(0x2d353d));
    c.fill_circle(k.x, k.y - 1.0, k.r * 0.82, Color::rgb(0x38424c));
    c.stroke_circle(k.x, k.y, k.r, 1.2, Color::rgb(0x5a6570));
    c.arc(k.x, k.y, k.r - 1.5, start, sweep, 2.0, AMBER_DARK);
    if n > 0.004 {
        c.arc(k.x, k.y, k.r - 1.5, start, sweep * n, 2.5, AMBER);
    }
    let a = start + sweep * n;
    let (sin, cos) = a.sin_cos();
    c.line(
        k.x + cos * k.r * 0.22,
        k.y + sin * k.r * 0.22,
        k.x + cos * (k.r - 5.0),
        k.y + sin * (k.r - 5.0),
        2.5,
        AMBER_HI,
    );
    c.fill_circle(k.x, k.y, 3.0, Color::rgb(0x1e252b));
    c.text_center(
        BOLD,
        Rect::new(k.x - 55.0, k.y - k.r - 15.0, 110.0, 14.0),
        TEXT,
        k.label,
    );
    c.text_center(
        TINY,
        Rect::new(k.x - 55.0, k.y + k.r + 5.0, 110.0, 12.0),
        DIM,
        text,
    );
}

fn wave_value(kind: usize, t: f32, rate: f32, depth: f32) -> f32 {
    let t = t + (std::f32::consts::TAU * rate * t).sin() * depth * 0.02;
    match kind {
        0 => (std::f32::consts::TAU * t).sin(),
        1 => 1.0 - 4.0 * (t - 0.5).abs(),
        2 => 2.0 * (t - t.floor()) - 1.0,
        3 => {
            if t - t.floor() < 0.5 {
                0.85
            } else {
                -0.85
            }
        }
        4 => {
            let n = (t * 91.7).sin() * 12.9898 + (t * 37.1).cos() * 78.233;
            (n.fract() * 2.0 - 1.0).clamp(-1.0, 1.0)
        }
        _ => {
            (std::f32::consts::TAU * t).sin() * 0.58
                + (std::f32::consts::TAU * t * 3.0).sin() * 0.28
                + (std::f32::consts::TAU * t * 7.0).sin() * 0.14
        }
    }
}

fn draw_wave_icon(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, kind: usize, col: Color) {
    let mid = y + h * 0.5;
    let mut prev = (x, mid);
    for i in 1..=24 {
        let t = i as f32 / 24.0;
        let s = wave_value(kind, t, 1.0, 0.0);
        let p = (x + t * w, (mid - s * h * 0.38).clamp(y, y + h));
        c.line(prev.0, prev.1, p.0, p.1, 1.0, col);
        prev = p;
    }
}
