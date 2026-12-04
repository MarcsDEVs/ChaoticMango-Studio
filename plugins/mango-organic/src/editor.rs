// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Native Mango editor for Mango Organic: the LMMS registration grid, eight harmonic levels,
//! waveform buttons, envelope/detune/volume knobs and a randomise control.

use std::any::Any;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use nih_plug::prelude::*;
use os_plugkit::gui::{self, Button, Input};
use os_plugkit::vals::Vals;
use os_ui::{Canvas, Color, Font, Rect};

use crate::OrganicParams;
use crate::engine::WAVES;

pub const W: u32 = 780;
pub const H: u32 = 580;

const BG: Color = Color::rgb(0x0f1318);
const FACE_TOP: Color = Color::rgb(0x3b4650);
const FACE_BOT: Color = Color::rgb(0x242d35);
const EDGE_LIGHT: Color = Color::rgb(0x5f6b77);
const EDGE_DARK: Color = Color::rgb(0x0c1116);
const PANEL: Color = Color::rgb(0x2a333c);
const INSET: Color = Color::rgb(0x12181d);
const TEXT: Color = Color::rgb(0xd8d5cc);
const DIM: Color = Color::rgb(0x99a3ac);
const FAINT: Color = Color::rgb(0x6d7882);
const AMBER: Color = Color::rgb(0xe4a13e);
const AMBER_HI: Color = Color::rgb(0xf4c36b);
const AMBER_DARK: Color = Color::rgb(0x72501f);
const BTN: Color = Color::rgb(0x2a333b);
const BTN_ON: Color = Color::rgb(0x674821);
const LEAF: Color = Color::rgb(0x7fb83e);
const LEAF_LIGHT: Color = Color::rgb(0xb0d96a);
const LEAF_DARK: Color = Color::rgb(0x456b23);
const STEM: Color = Color::rgb(0x678c34);

const SMALL: Font = Font::new(10);
const TINY: Font = Font::new(9);
const LOGO: Font = Font::new(36).bold();
const HEAD: Font = Font::new(13).bold();
const BOLD: Font = Font::new(11).bold();

const COLUMNS: [&str; 8] = ["1", "2", "3", "4", "5", "6", "7", "8"];
const BARS: [&str; 8] = ["h1", "h2", "h3", "h4", "h5", "h6", "h7", "h8"];
const WAVE_LABELS: [&str; 5] = ["SINE", "SAW", "SQUARE", "TRIANGLE", "MOOG"];

const GRID: Rect = Rect::new(22.0, 88.0, 736.0, 294.0);
const GRID_X: f32 = 92.0;
const GRID_RIGHT: f32 = 758.0;
const GRID_CW: f32 = (GRID_RIGHT - GRID_X) / 8.0;
const BAR_TOP: f32 = 146.0;
const BAR_BOTTOM: f32 = 342.0;
const WAVE_X: f32 = 82.0;
const WAVE_Y: f32 = 398.0;
const WAVE_W: f32 = 88.0;
const WAVE_H: f32 = 30.0;
const WAVE_STEP: f32 = 96.0;
const RANDOMISE: Rect = Rect::new(568.0, 462.0, 178.0, 48.0);

#[derive(Clone, Copy)]
struct Knob {
    id: &'static str,
    label: &'static str,
    x: f32,
    y: f32,
    r: f32,
}

const KNOBS: [Knob; 4] = [
    Knob {
        id: "atk",
        label: "ATTACK",
        x: 90.0,
        y: 500.0,
        r: 27.0,
    },
    Knob {
        id: "rel",
        label: "RELEASE",
        x: 200.0,
        y: 500.0,
        r: 27.0,
    },
    Knob {
        id: "det",
        label: "DETUNE",
        x: 310.0,
        y: 500.0,
        r: 27.0,
    },
    Knob {
        id: "vol",
        label: "VOLUME",
        x: 420.0,
        y: 500.0,
        r: 27.0,
    },
];

pub struct OrganicEditor {
    params: Arc<OrganicParams>,
    scale: AtomicU32,
    slot: gui::Slot,
}

impl OrganicEditor {
    pub fn new(params: Arc<OrganicParams>) -> Self {
        Self {
            params,
            scale: AtomicU32::new(1.0f32.to_bits()),
            slot: Default::default(),
        }
    }
}

impl Editor for OrganicEditor {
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
    params: Arc<OrganicParams>,
    context: Arc<dyn GuiContext>,
    vals: Option<Vals>,
    dragging: Option<String>,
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
        for i in 0..WAVES.len() {
            if wave_rect(i).contains(x, y) {
                self.vals().edit_plain("wave", i as f32);
                self.dirty = true;
                return;
            }
        }
        if RANDOMISE.contains(x, y) {
            self.randomise();
            self.dirty = true;
            return;
        }
        for i in 0..BARS.len() {
            if bar_rect(i).contains(x, y) {
                if right {
                    if let Some(v) = &mut self.vals {
                        v.edit(BARS[i], v.default_norm(BARS[i]));
                    }
                } else {
                    self.set_bar(i, y);
                    self.dragging = Some(BARS[i].to_string());
                }
                self.dirty = true;
                return;
            }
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

    fn set_bar(&mut self, i: usize, y: f32) {
        let n = ((BAR_BOTTOM - y) / (BAR_BOTTOM - BAR_TOP)).clamp(0.0, 1.0);
        let id = BARS[i];
        if let Some(v) = &mut self.vals {
            v.set(id, n);
        }
    }

    fn moved(&mut self, y: f32) {
        if let Some(id) = self.dragging.clone() {
            if let Some(i) = BARS.iter().position(|x| *x == id) {
                self.set_bar(i, y);
            } else if let Some(k) = KNOBS.iter().find(|k| k.id == id) {
                if let Some(v) = &mut self.vals {
                    v.set(&id, knob_norm(y, k.y, k.r));
                }
            }
            self.dirty = true;
        }
    }

    fn randomise(&mut self) {
        let mut state = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0x9e37_79b9, |d| d.subsec_nanos())
            | 1;
        for id in BARS {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let n = ((state >> 8) & 0xffff) as f32 / 65535.0;
            self.vals().edit(id, n);
        }
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let wave = (state as usize % WAVES.len()) as f32;
        self.vals().edit_plain("wave", wave);
    }

    fn paint(&mut self) {
        self.dirty = false;
        let wave = self.vals().plain("wave").round() as i32;
        let levels: Vec<(f32, String)> = BARS
            .iter()
            .map(|id| {
                let n = self.vals().norm(id);
                let text = self.vals().text(id);
                (n, text)
            })
            .collect();
        let knobs: Vec<(f32, String)> = KNOBS
            .iter()
            .map(|k| {
                let n = self.vals().norm(k.id);
                let text = self.vals().text(k.id);
                (n, text)
            })
            .collect();
        let c = &mut self.canvas;
        c.begin_frame(None);
        c.clear(BG);
        metal_face(c);
        paint_header(c);
        paint_grid(c, &levels);
        paint_wave_buttons(c, wave);
        paint_randomise(c);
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

fn column_center(i: usize) -> f32 {
    GRID_X + (i as f32 + 0.5) * GRID_CW
}

fn bar_rect(i: usize) -> Rect {
    Rect::new(column_center(i) - 18.0, BAR_TOP, 36.0, BAR_BOTTOM - BAR_TOP)
}

fn wave_rect(i: usize) -> Rect {
    Rect::new(WAVE_X + i as f32 * WAVE_STEP, WAVE_Y, WAVE_W, WAVE_H)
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
    let x = 24.0;
    let y = 12.0;
    let logo = "ORGANIC";
    c.text(LOGO, x + 2.0, y + 2.0, Color::rgb(0x151d12), logo);
    for (dx, dy) in [
        (-1.0, 0.0),
        (1.0, 0.0),
        (0.0, -1.0),
        (0.0, 1.0),
        (-1.0, -1.0),
        (1.0, -1.0),
        (-1.0, 1.0),
        (1.0, 1.0),
    ] {
        c.text(LOGO, x + dx, y + dy, Color::rgb(0xe2edd4), logo);
    }
    c.text(LOGO, x, y, Color::rgb(0x8dc547), logo);
    c.text(SMALL, 222.0, 43.0, DIM, "ADDITIVE ORGAN");
    paint_leaves(c);
    c.line(22.0, 82.0, W as f32 - 22.0, 82.0, 1.0, EDGE_DARK);
    c.line(22.0, 83.0, W as f32 - 22.0, 83.0, 1.0, Color::rgb(0x4a5560));
}

fn paint_leaves(c: &mut Canvas) {
    c.polyline(
        &[(704.0, 76.0), (714.0, 56.0), (724.0, 40.0), (734.0, 28.0)],
        2.0,
        STEM,
    );
    leaf(c, 712.0, 58.0, 666.0, 43.0, 10.0, LEAF, LEAF_DARK);
    leaf(c, 721.0, 44.0, 704.0, 20.0, 9.0, LEAF_LIGHT, LEAF_DARK);
    leaf(c, 727.0, 36.0, 752.0, 24.0, 8.0, LEAF, LEAF_DARK);
    leaf(
        c,
        710.0,
        66.0,
        676.0,
        71.0,
        7.0,
        Color::rgb(0x699d34),
        LEAF_DARK,
    );
    c.fill_circle(703.0, 78.0, 3.0, STEM);
}

fn leaf(c: &mut Canvas, x0: f32, y0: f32, x1: f32, y1: f32, width: f32, fill: Color, rib: Color) {
    let dx = x1 - x0;
    let dy = y1 - y0;
    let len = (dx * dx + dy * dy).sqrt().max(1.0);
    let nx = -dy / len * width;
    let ny = dx / len * width;
    let pts = [
        (x0, y0),
        (x0 + dx * 0.30 + nx, y0 + dy * 0.30 + ny),
        (x0 + dx * 0.68 + nx * 0.72, y0 + dy * 0.68 + ny * 0.72),
        (x1, y1),
        (x0 + dx * 0.68 - nx * 0.72, y0 + dy * 0.68 - ny * 0.72),
        (x0 + dx * 0.30 - nx, y0 + dy * 0.30 - ny),
    ];
    c.fill_polygon(&pts, fill);
    c.line(x0, y0, x1, y1, 1.0, rib);
}

fn paint_grid(c: &mut Canvas, levels: &[(f32, String)]) {
    c.fill_rrect(GRID, 5.0, PANEL);
    c.stroke_rrect(GRID, 5.0, 1.0, Color::rgb(0x47525d));
    c.line(
        GRID.x + 2.0,
        GRID.y + 1.0,
        GRID.right() - 2.0,
        GRID.y + 1.0,
        1.0,
        Color::rgb(0x56616d),
    );
    c.fill_rrect(
        Rect::new(GRID.x + 3.0, GRID.y + 3.0, GRID.w - 6.0, 32.0),
        4.0,
        Color::rgb(0x333d47),
    );
    c.line(
        GRID_X,
        GRID.y + 35.0,
        GRID_RIGHT,
        GRID.y + 35.0,
        1.0,
        Color::rgb(0x1a2127),
    );
    c.line(
        GRID_X,
        GRID.y + 4.0,
        GRID_X,
        GRID.bottom() - 4.0,
        1.0,
        Color::rgb(0x46525d),
    );
    c.text_vertical(BOLD, 42.0, 330.0, AMBER, "HARMONIC");
    c.text(TINY, 30.0, 348.0, FAINT, "LEVEL");

    for i in 0..8 {
        let cx = column_center(i);
        c.text_center(
            HEAD,
            Rect::new(cx - 20.0, GRID.y + 8.0, 40.0, 20.0),
            TEXT,
            COLUMNS[i],
        );
        if i > 0 {
            let x = GRID_X + i as f32 * GRID_CW;
            c.line(
                x,
                GRID.y + 36.0,
                x,
                GRID.bottom() - 5.0,
                1.0,
                Color::rgb(0x1c2329),
            );
            c.line(
                x + 1.0,
                GRID.y + 36.0,
                x + 1.0,
                GRID.bottom() - 5.0,
                1.0,
                Color::rgb(0x39434d),
            );
        }
        let track = Rect::new(cx - 16.0, BAR_TOP, 32.0, BAR_BOTTOM - BAR_TOP);
        c.fill_rrect(track, 4.0, INSET);
        c.stroke_rrect(track, 4.0, 1.0, Color::rgb(0x0a0e12));
        c.line(
            track.x + 3.0,
            track.y + 1.0,
            track.right() - 3.0,
            track.y + 1.0,
            1.0,
            Color::rgb(0x05080a),
        );
        for t in [0.25, 0.5, 0.75] {
            let y = BAR_BOTTOM - (BAR_BOTTOM - BAR_TOP) * t;
            c.line(
                track.x + 5.0,
                y,
                track.right() - 5.0,
                y,
                1.0,
                Color::rgb(0x283038),
            );
        }
        let n = levels[i].0;
        let h = (BAR_BOTTOM - BAR_TOP) * n;
        if h > 1.0 {
            let fill = Rect::new(cx - 10.0, BAR_BOTTOM - h, 20.0, h);
            c.fill_rect_gradient(fill, AMBER_HI, Color::rgb(0xa86a24), 2.0);
            c.line(
                cx - 10.0,
                BAR_BOTTOM - h,
                cx + 10.0,
                BAR_BOTTOM - h,
                1.0,
                Color::rgb(0xffd891),
            );
        }
        let cap_y = BAR_BOTTOM - h;
        let cap = Rect::new(cx - 19.0, cap_y - 6.0, 38.0, 12.0);
        c.fill_rect_gradient(cap, Color::rgb(0x69747e), Color::rgb(0x39434c), 2.0);
        c.stroke_rrect(
            cap,
            2.0,
            1.0,
            if n > 0.004 {
                AMBER
            } else {
                Color::rgb(0x1c2329)
            },
        );
        c.line(cx - 8.0, cap_y, cx + 8.0, cap_y, 1.0, AMBER_HI);
        c.text_center(
            SMALL,
            Rect::new(cx - 34.0, 350.0, 68.0, 14.0),
            DIM,
            &levels[i].1,
        );
    }
}

fn paint_wave_buttons(c: &mut Canvas, wave: i32) {
    c.text(HEAD, 24.0, 405.0, AMBER, "WAVE");
    for (i, name) in WAVE_LABELS.iter().enumerate() {
        let r = wave_rect(i);
        let on = i as i32 == wave;
        c.fill_rrect(r, 3.0, if on { BTN_ON } else { BTN });
        c.stroke_rrect(r, 3.0, 1.0, if on { AMBER } else { Color::rgb(0x47525d) });
        draw_wave_icon(
            c,
            r.x + 8.0,
            r.y + 8.0,
            24.0,
            r.h - 16.0,
            i,
            if on { AMBER_HI } else { DIM },
        );
        c.text(
            SMALL,
            r.x + 40.0,
            r.y + 9.0,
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

fn paint_randomise(c: &mut Canvas) {
    c.fill_rect_gradient(RANDOMISE, Color::rgb(0x404b55), Color::rgb(0x29323a), 5.0);
    c.stroke_rrect(RANDOMISE, 5.0, 1.0, Color::rgb(0x5b6671));
    c.line(
        RANDOMISE.x + 3.0,
        RANDOMISE.bottom() - 2.0,
        RANDOMISE.right() - 3.0,
        RANDOMISE.bottom() - 2.0,
        1.0,
        Color::rgb(0x161c22),
    );
    let die = Rect::new(RANDOMISE.x + 18.0, RANDOMISE.cy() - 9.0, 18.0, 18.0);
    c.fill_rrect(die, 3.0, Color::rgb(0x1b2228));
    c.stroke_rrect(die, 3.0, 1.0, AMBER);
    for (dx, dy) in [
        (5.0, 5.0),
        (13.0, 5.0),
        (9.0, 9.0),
        (5.0, 13.0),
        (13.0, 13.0),
    ] {
        c.fill_circle(die.x + dx, die.y + dy, 1.5, AMBER_HI);
    }
    c.text(
        HEAD,
        RANDOMISE.x + 46.0,
        RANDOMISE.y + 9.0,
        TEXT,
        "RANDOMISE",
    );
    c.text(
        TINY,
        RANDOMISE.x + 46.0,
        RANDOMISE.y + 28.0,
        FAINT,
        "NEW REGISTRATION",
    );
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

fn paint_footer(c: &mut Canvas) {
    c.line(
        22.0,
        544.0,
        W as f32 - 22.0,
        544.0,
        1.0,
        Color::rgb(0x1a2026),
    );
    c.text(
        TINY,
        24.0,
        552.0,
        FAINT,
        "DRAG DRAWBARS AND KNOBS - RIGHT-CLICK RESETS",
    );
    c.text_right(TINY, W as f32 - 30.0, 552.0, FAINT, "LMMS");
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

fn organic_wave(kind: usize, t: f32) -> f32 {
    let p = t - t.floor();
    match kind {
        0 => (std::f32::consts::TAU * p).sin(),
        1 => 2.0 * p - 1.0,
        2 => {
            if p < 0.5 {
                0.8
            } else {
                -0.8
            }
        }
        3 => 1.0 - 4.0 * (p - 0.5).abs(),
        _ => {
            let s = if p < 0.9 {
                p / 0.9 * 2.0 - 1.0
            } else {
                -1.0 + (p - 0.9) / 0.1 * 2.0
            };
            s.tanh()
        }
    }
}

fn draw_wave_icon(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, kind: usize, col: Color) {
    let mid = y + h * 0.5;
    let mut prev = (x, mid);
    for i in 1..=24 {
        let t = i as f32 / 24.0;
        let s = organic_wave(kind, t);
        let p = (x + t * w, (mid - s * h * 0.38).clamp(y, y + h));
        c.line(prev.0, prev.1, p.0, p.1, 1.0, col);
        prev = p;
    }
}
