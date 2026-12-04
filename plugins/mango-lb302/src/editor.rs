// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Native editor for Mango LB302, arranged after the LMMS Lb302 panel: a compact silver
//! 303-style bass panel with a twelve-shape VCO strip, VCF knobs and LED switches.

use std::any::Any;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use nih_plug::prelude::*;
use os_plugkit::gui::{self, Button, Input};
use os_plugkit::vals::Vals;
use os_ui::{Canvas, Color, Font, Rect};

use crate::LbParams;

pub const W: u32 = 660;
pub const H: u32 = 420;

const BG: Color = Color::rgb(0x0a0d11);
const FRAME: Color = Color::rgb(0x171c22);
const FRAME_EDGE: Color = Color::rgb(0x39434d);
const SILVER: Color = Color::rgb(0xc5c8c6);
const SILVER_HI: Color = Color::rgb(0xd8dad7);
const SILVER_LO: Color = Color::rgb(0xaeb3b3);
const SILVER_EDGE: Color = Color::rgb(0x7c8487);
const INK: Color = Color::rgb(0x22282d);
const INK_DIM: Color = Color::rgb(0x4f585e);
const INK_FAINT: Color = Color::rgb(0x7d8589);
const AMBER: Color = Color::rgb(0xcd8434);
const AMBER_DARK: Color = Color::rgb(0x84501e);
const AMBER_LIGHT: Color = Color::rgb(0xffd193);
const AMBER_GREY: Color = Color::rgb(0x8d9293);
const AMBER_GREY_DARK: Color = Color::rgb(0x646b6d);
const PINK_HINT: Color = Color::rgb(0xc4768a);
const LED_SLIDE: Color = Color::rgb(0xffc04f);
const LED_ACCENT: Color = Color::rgb(0xff7a4d);
const LED_GREEN: Color = Color::rgb(0x7fd06a);
const LED_RED: Color = Color::rgb(0xc95c58);

const F_TITLE: Font = Font::new(30).bold();
const F_SUBTITLE: Font = Font::new(11);
const F_LABEL: Font = Font::new(11).bold();
const F_SMALL: Font = Font::new(10);
const F_TINY: Font = Font::new(9);
const F_VALUE: Font = Font::new(10);

const WAVE_Y: f32 = 100.0;
const WAVE_W: f32 = 36.0;
const WAVE_H: f32 = 32.0;
const WAVE_GAP: f32 = 5.0;
const SLIDE_DEC_CX: f32 = 590.0;
const SLIDE_DEC_CY: f32 = 118.0;
const SLIDE_DEC_R: f32 = 22.0;
const SLIDE_LED: Rect = Rect::new(32.0, 236.0, 84.0, 22.0);
const ACCENT_LED: Rect = Rect::new(32.0, 274.0, 84.0, 22.0);
const WAVE_SLOTS: [Option<i32>; 12] = [
    Some(0),
    Some(2),
    Some(1),
    None,
    None,
    Some(3),
    None,
    Some(4),
    None,
    None,
    None,
    None,
];
const KNOBS: [(&str, &str, f32, f32, f32); 6] = [
    ("cut", "CUTOFF FREQ", 148.0, 236.0, 30.0),
    ("res", "RESONANCE", 268.0, 236.0, 30.0),
    ("env", "ENV MOD", 388.0, 236.0, 30.0),
    ("dec", "DECAY", 508.0, 236.0, 30.0),
    ("vol", "VOLUME", 590.0, 214.0, 24.0),
    ("dist", "DIST", 590.0, 308.0, 24.0),
];

pub struct LbEditor {
    params: Arc<LbParams>,
    scale: AtomicU32,
    slot: gui::Slot,
}

impl LbEditor {
    pub fn new(params: Arc<LbParams>) -> Self {
        Self {
            params,
            scale: AtomicU32::new(1.0f32.to_bits()),
            slot: Default::default(),
        }
    }
}

impl Editor for LbEditor {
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
    params: Arc<LbParams>,
    context: Arc<dyn GuiContext>,
    vals: Option<Vals>,
    dragging: Option<(&'static str, f32, f32)>,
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
                    if let Some((id, _, _)) = self.dragging.take() {
                        if let Some(v) = &mut self.vals {
                            v.end(id);
                        }
                        self.dirty = true;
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
        for i in 0..12 {
            if wave_rect(i).contains(x, y) {
                if let Some(wave) = WAVE_SLOTS[i] {
                    self.vals().edit_plain("wave", wave as f32);
                    self.dirty = true;
                    return;
                }
                // A disabled slot: no parameter, so let the click do nothing (and do not
                // swallow a later control that happens to overlap the same point).
            }
        }
        for &(id, _, cx, cy, r) in &KNOBS {
            if Rect::new(cx - r - 5.0, cy - r - 5.0, (r + 5.0) * 2.0, (r + 5.0) * 2.0)
                .contains(x, y)
            {
                if right {
                    let d = self.vals().default_norm(id);
                    self.vals().edit(id, d);
                } else {
                    let n = knob_norm(cy, r, y);
                    self.vals().begin(id);
                    self.vals().set(id, n);
                    self.dragging = Some((id, cy, r));
                }
                self.dirty = true;
                return;
            }
        }
        if SLIDE_LED.contains(x, y) {
            self.toggle("slide");
            return;
        }
        if ACCENT_LED.contains(x, y) {
            self.toggle("accent");
        }
    }

    fn toggle(&mut self, id: &str) {
        let now = match id {
            "slide" => self.params.slide.value(),
            _ => self.params.accent.value(),
        };
        self.vals().edit_plain(id, if now { 0.0 } else { 1.0 });
        self.dirty = true;
    }

    fn moved(&mut self, y: f32) {
        if let Some((id, cy, r)) = self.dragging {
            if let Some(v) = &mut self.vals {
                v.set(id, knob_norm(cy, r, y));
            }
            self.dirty = true;
        }
    }

    fn paint(&mut self) {
        self.dirty = false;
        let wave = self.params.wave.value();
        let slide = self.params.slide.value();
        let accent = self.params.accent.value();
        let mut values = Vec::with_capacity(KNOBS.len());
        for &(id, _, _, _, _) in &KNOBS {
            let n = self.vals().norm(id);
            let text = self.vals().text(id);
            values.push((n, text));
        }
        let c = &mut self.canvas;
        c.begin_frame(None);
        c.clear(BG);
        paint_panel(c);
        paint_header(c);
        c.text(F_LABEL, 36.0, 80.0, INK, "VCO");
        c.line(36.0, 96.0, 66.0, 96.0, 2.0, AMBER);
        paint_waves(c, wave);
        paint_slide_decay(c);
        c.line(32.0, 160.0, W as f32 - 32.0, 160.0, 1.0, SILVER_EDGE);
        c.text(F_LABEL, 36.0, 168.0, INK, "VCF");
        c.line(36.0, 184.0, 66.0, 184.0, 2.0, AMBER);
        paint_knobs(c, &values);
        paint_led(
            c,
            Rect::new(32.0, 198.0, 84.0, 22.0),
            false,
            LED_GREEN,
            "24 dB",
            false,
        );
        paint_led(c, SLIDE_LED, slide, LED_SLIDE, "SLIDE", true);
        paint_led(c, ACCENT_LED, accent, LED_ACCENT, "ACCENT", true);
        paint_led(
            c,
            Rect::new(32.0, 312.0, 84.0, 22.0),
            false,
            LED_RED,
            "DEAD",
            false,
        );
        c.line(32.0, 354.0, W as f32 - 32.0, 354.0, 1.0, SILVER_EDGE);
        c.text(
            F_SMALL,
            36.0,
            366.0,
            INK_DIM,
            "monophonic 303-style bass / 3-pole ladder / slide glides legato",
        );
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

fn wave_rect(i: usize) -> Rect {
    let x = if i < 8 {
        36.0 + i as f32 * (WAVE_W + WAVE_GAP)
    } else {
        372.0 + (i - 8) as f32 * (WAVE_W + WAVE_GAP)
    };
    Rect::new(x, WAVE_Y, WAVE_W, WAVE_H)
}

fn knob_norm(cy: f32, r: f32, y: f32) -> f32 {
    ((cy + r - y) / (r * 2.0)).clamp(0.0, 1.0)
}

fn paint_panel(c: &mut Canvas) {
    c.fill_rrect(
        Rect::new(6.0, 6.0, W as f32 - 12.0, H as f32 - 12.0),
        12.0,
        FRAME,
    );
    c.stroke_rrect(
        Rect::new(6.0, 6.0, W as f32 - 12.0, H as f32 - 12.0),
        12.0,
        1.0,
        FRAME_EDGE,
    );
    c.fill_rrect(
        Rect::new(12.0, 12.0, W as f32 - 24.0, H as f32 - 24.0),
        8.0,
        SILVER,
    );
    c.stroke_rrect(
        Rect::new(12.0, 12.0, W as f32 - 24.0, H as f32 - 24.0),
        8.0,
        1.0,
        SILVER_EDGE,
    );
    for i in 0..64 {
        let y = 18.0 + i as f32 * 6.0;
        c.line(
            18.0,
            y,
            W as f32 - 18.0,
            y,
            1.0,
            Color::rgb(0xffffff).with_alpha(7),
        );
        c.line(
            18.0,
            y + 2.0,
            W as f32 - 18.0,
            y + 2.0,
            1.0,
            Color::rgb(0x000000).with_alpha(6),
        );
    }
    c.line(430.0, 16.0, 250.0, 404.0, 26.0, PINK_HINT.with_alpha(14));
    c.line(472.0, 16.0, 292.0, 404.0, 12.0, PINK_HINT.with_alpha(12));
    c.line(620.0, 58.0, 520.0, 404.0, 18.0, PINK_HINT.with_alpha(9));
    c.fill_rrect(Rect::new(14.0, 14.0, W as f32 - 28.0, 58.0), 7.0, SILVER_HI);
    c.line(
        28.0,
        74.0,
        W as f32 - 28.0,
        74.0,
        1.0,
        SILVER_EDGE.with_alpha(190),
    );
}

fn paint_header(c: &mut Canvas) {
    c.text(F_TITLE, 37.0, 18.0, SILVER_HI, "LB302");
    c.text(F_TITLE, 36.0, 16.0, INK, "LB302");
    c.text(F_SUBTITLE, 38.0, 50.0, INK_DIM, "bass synth");
    let tag = Rect::new(552.0, 20.0, 80.0, 24.0);
    c.fill_rrect(tag, 12.0, FRAME);
    c.stroke_rrect(tag, 12.0, 1.0, FRAME_EDGE);
    centered(c, F_TINY, tag, AMBER, "LMMS");
}

fn paint_waves(c: &mut Canvas, wave: i32) {
    for i in 0..12 {
        let r = wave_rect(i);
        let slot = WAVE_SLOTS[i];
        let active = slot == Some(wave);
        let enabled = slot.is_some();
        let fill = if active {
            INK
        } else if enabled {
            SILVER_HI
        } else {
            SILVER_LO.mix(SILVER, 0.35)
        };
        c.fill_rrect(r, 5.0, fill);
        c.stroke_rrect(
            r,
            5.0,
            if active { 2.0 } else { 1.0 },
            if active { AMBER } else { SILVER_EDGE },
        );
        c.line(
            r.x + 5.0,
            r.y + 2.0,
            r.right() - 5.0,
            r.y + 2.0,
            1.0,
            if active {
                AMBER_LIGHT.with_alpha(40)
            } else {
                Color::rgb(0xffffff).with_alpha(150)
            },
        );
        let icon = Rect::new(r.x + 7.0, r.y + 7.0, r.w - 14.0, r.h - 14.0);
        let color = if active {
            AMBER_LIGHT
        } else if enabled {
            INK
        } else {
            INK_FAINT
        };
        draw_wave_icon(c, i, icon, color, 1.4);
        if active {
            c.fill_rrect(
                Rect::new(r.cx() - 4.0, r.bottom() - 4.0, 8.0, 2.0),
                1.0,
                AMBER,
            );
        }
    }
}

fn paint_slide_decay(c: &mut Canvas) {
    draw_knob(c, SLIDE_DEC_CX, SLIDE_DEC_CY, SLIDE_DEC_R, 0.55, false);
    centered_w(
        c,
        F_TINY,
        SLIDE_DEC_CX - 50.0,
        100.0,
        78.0,
        INK_FAINT,
        "SLIDE DECAY",
    );
    centered_w(
        c,
        F_VALUE,
        SLIDE_DEC_CX - 40.0,
        80.0,
        SLIDE_DEC_CY + SLIDE_DEC_R + 9.0,
        INK_FAINT,
        "N/A",
    );
}

fn paint_knobs(c: &mut Canvas, values: &[(f32, String)]) {
    for (i, &(_, label, cx, cy, r)) in KNOBS.iter().enumerate() {
        draw_knob(c, cx, cy, r, values[i].0, true);
        centered_w(c, F_LABEL, cx - 65.0, 130.0, cy - r - 22.0, INK, label);
        centered_w(
            c,
            F_VALUE,
            cx - 50.0,
            100.0,
            cy + r + 9.0,
            INK_DIM,
            &values[i].1,
        );
    }
}

fn paint_led(c: &mut Canvas, r: Rect, on: bool, color: Color, label: &str, enabled: bool) {
    let cx = r.x + 8.0;
    let cy = r.cy();
    c.fill_rrect(
        Rect::new(cx - 5.5, cy - 5.5, 11.0, 11.0),
        5.5,
        Color::rgb(0x2c3236),
    );
    c.fill_rrect(
        Rect::new(cx - 3.5, cy - 3.5, 7.0, 7.0),
        3.5,
        if on { color } else { Color::rgb(0x646b6d) },
    );
    if on {
        c.fill_rrect(
            Rect::new(cx - 1.5, cy - 1.5, 2.0, 2.0),
            1.0,
            color.mix(Color::rgb(0xffffff), 0.55),
        );
    }
    c.text(
        F_SMALL,
        r.x + 18.0,
        cy - 6.0,
        if !enabled {
            INK_FAINT
        } else if on {
            INK
        } else {
            INK_DIM
        },
        label,
    );
}

fn draw_knob(c: &mut Canvas, cx: f32, cy: f32, r: f32, n: f32, enabled: bool) {
    let start = std::f32::consts::PI * 0.75;
    let sweep = std::f32::consts::PI * 1.5;
    let circle = |rr: f32| Rect::new(cx - rr, cy - rr, rr * 2.0, rr * 2.0);
    let (dark, base, light) = if enabled {
        (AMBER_DARK, AMBER, AMBER_LIGHT)
    } else {
        (AMBER_GREY_DARK, AMBER_GREY, SILVER_HI)
    };
    c.fill_rrect(
        Rect::new(cx - r - 3.0, cy - r - 1.0, (r + 3.0) * 2.0, (r + 3.0) * 2.0),
        r + 3.0,
        Color::rgb(0x6f7779).with_alpha(55),
    );
    c.fill_rrect(circle(r + 1.5), r + 1.5, Color::rgb(0x6f7779));
    c.stroke_rrect(circle(r + 1.5), r + 1.5, 1.0, SILVER_EDGE);
    for i in 0..=10 {
        let a = start + sweep * i as f32 / 10.0;
        let (s, co) = a.sin_cos();
        c.line(
            cx + co * (r + 3.0),
            cy + s * (r + 3.0),
            cx + co * (r + 5.0),
            cy + s * (r + 5.0),
            1.0,
            INK.with_alpha(120),
        );
    }
    c.arc(cx, cy, r + 7.0, start, sweep, 2.5, INK.with_alpha(45));
    if enabled && n > 0.001 {
        c.arc(cx, cy, r + 7.0, start, sweep * n, 2.5, AMBER);
    }
    c.fill_rrect(circle(r), r, dark);
    c.fill_rrect(circle(r - 3.0), r - 3.0, base);
    c.fill_rrect(circle(r - 8.0), r - 8.0, base.mix(light, 0.16));
    if enabled {
        c.arc(
            cx,
            cy,
            r - 6.0,
            std::f32::consts::PI * 1.15,
            std::f32::consts::PI * 0.65,
            1.5,
            light.with_alpha(150),
        );
    }
    let a = std::f32::consts::PI * (0.75 + 1.5 * n);
    let (s, co) = a.sin_cos();
    c.line(
        cx + co * 6.0,
        cy + s * 6.0,
        cx + co * (r - 5.0),
        cy + s * (r - 5.0),
        3.0,
        if enabled {
            Color::rgb(0x251709)
        } else {
            Color::rgb(0x3b4042)
        },
    );
    c.fill_rrect(
        Rect::new(cx - 3.5, cy - 3.5, 7.0, 7.0),
        3.5,
        if enabled {
            light.with_alpha(210)
        } else {
            SILVER_HI
        },
    );
}

fn x_at(r: Rect, u: f32) -> f32 {
    r.x + 2.0 + u * (r.w - 4.0)
}

fn y_at(r: Rect, v: f32) -> f32 {
    r.cy() - v * (r.h * 0.34)
}

fn plot(c: &mut Canvas, r: Rect, pts: &[(f32, f32)], width: f32, color: Color) {
    for pair in pts.windows(2) {
        c.line(
            x_at(r, pair[0].0),
            y_at(r, pair[0].1),
            x_at(r, pair[1].0),
            y_at(r, pair[1].1),
            width,
            color,
        );
    }
}

fn draw_wave_icon(c: &mut Canvas, kind: usize, r: Rect, color: Color, width: f32) {
    match kind {
        0 | 8 => plot(
            c,
            r,
            &[(0.0, -1.0), (0.94, 1.0), (0.94, -1.0), (1.0, -1.0)],
            width,
            color,
        ),
        1 | 10 => plot(
            c,
            r,
            &[(0.0, 0.0), (0.25, 1.0), (0.75, -1.0), (1.0, 0.0)],
            width,
            color,
        ),
        2 | 9 => plot(
            c,
            r,
            &[
                (0.0, 1.0),
                (0.46, 1.0),
                (0.46, -1.0),
                (0.94, -1.0),
                (0.94, 1.0),
                (1.0, 1.0),
            ],
            width,
            color,
        ),
        3 => plot(
            c,
            r,
            &[
                (0.0, 1.0),
                (0.34, 1.0),
                (0.46, 0.65),
                (0.5, 0.25),
                (0.5, -0.25),
                (0.54, -0.65),
                (0.66, -1.0),
                (1.0, -1.0),
            ],
            width,
            color,
        ),
        4 | 11 => plot(
            c,
            r,
            &[
                (0.0, -1.0),
                (0.3, -0.2),
                (0.56, 0.5),
                (0.72, 0.85),
                (0.8, 0.58),
                (0.88, 0.95),
                (1.0, -1.0),
            ],
            width,
            color,
        ),
        5 => {
            let mut pts = [(0.0f32, 0.0f32); 14];
            for (i, p) in pts.iter_mut().enumerate() {
                let u = i as f32 / 13.0;
                *p = (u, (u * std::f32::consts::TAU).sin());
            }
            plot(c, r, &pts, width, color);
        }
        6 => plot(
            c,
            r,
            &[
                (0.0, -1.0),
                (0.08, 0.2),
                (0.18, 0.6),
                (0.3, 0.8),
                (0.45, 0.92),
                (0.6, 0.98),
                (0.8, 1.0),
                (1.0, -1.0),
            ],
            width,
            color,
        ),
        _ => plot(
            c,
            r,
            &[
                (0.0, 0.2),
                (0.08, -0.7),
                (0.16, 0.9),
                (0.25, -0.3),
                (0.34, 0.6),
                (0.43, -0.9),
                (0.52, 0.4),
                (0.61, -0.6),
                (0.7, 0.8),
                (0.79, -0.2),
                (0.88, 0.5),
                (1.0, -0.5),
            ],
            width,
            color,
        ),
    }
}

fn centered(c: &mut Canvas, f: Font, r: Rect, color: Color, s: &str) {
    let y = r.cy() - c.line_height(f) / 2.0;
    centered_w(c, f, r.x, r.w, y, color, s);
}

fn centered_w(c: &mut Canvas, f: Font, x: f32, w: f32, y: f32, color: Color, s: &str) {
    let tw = c.text_width(f, s);
    if tw > w {
        c.text_clip(f, x, y, w, color, s);
    } else {
        c.text(f, x + (w - tw) / 2.0, y, color, s);
    }
}
