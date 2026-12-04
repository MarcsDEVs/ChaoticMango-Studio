// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Apex Limiter editor: native editor with knobs and style selector.

use std::any::Any;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use nih_plug::prelude::*;
use os_plugkit::gui::{self, Button, Input};
use os_plugkit::vals::Vals;
use os_ui::{Canvas, Color, Font, Rect};

use crate::params::ApexParams;

pub const W: u32 = 520;
pub const H: u32 = 340;

const BG: Color = Color::rgb(0x0e1115);
const PANEL: Color = Color::rgb(0x1a1f26);
const PANEL_BOT: Color = Color::rgb(0x13171d);
const EDGE: Color = Color::rgb(0x3a414c);
const TEXT: Color = Color::rgb(0xd8dee6);
const DIM: Color = Color::rgb(0x8a92a0);
const ACCENT: Color = Color::rgb(0x5aa3e0);
const DISPLAY_TOP: Color = Color::rgb(0x0c0f14);
const DISPLAY_BOT: Color = Color::rgb(0x07090c);

const LABEL: Font = Font::new(10).bold();
const SMALL: Font = Font::new(9);
const TITLE: Font = Font::new(18).bold();
const VALUE: Font = Font::new(10);

const KNOB_R: f32 = 26.0;
const KNOB_Y: f32 = 130.0;

pub struct ApexEditor {
    params: Arc<ApexParams>,
    scale: AtomicU32,
    slot: gui::Slot,
}

impl ApexEditor {
    pub fn new(params: Arc<ApexParams>) -> Self {
        Self {
            params,
            scale: AtomicU32::new(1.0f32.to_bits()),
            slot: Default::default(),
        }
    }
}

impl Editor for ApexEditor {
    fn spawn(
        &self,
        parent: ParentWindowHandle,
        context: Arc<dyn GuiContext>,
    ) -> Box<dyn Any + Send> {
        let scale = f32::from_bits(self.scale.load(Ordering::Relaxed));
        let (parent, scale) = match parent {
            #[cfg(target_os = "linux")]
            ParentWindowHandle::X11Window(window) => (window, scale),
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

#[derive(Clone, Copy)]
struct Drag {
    id: &'static str,
    cy: f32,
    r: f32,
}

struct Window {
    window: gui::Window,
    canvas: Canvas,
    buffer: Vec<u32>,
    size: (u32, u32),
    scale: f32,
    params: Arc<ApexParams>,
    context: Arc<dyn GuiContext>,
    vals: Option<Vals>,
    dragging: Option<Drag>,
    dirty: bool,
}

impl Window {
    fn run(mut self) {
        while let Some(input) = self.window.next() {
            match input {
                Input::Expose | Input::Tick => self.dirty = true,
                Input::Down { x, y, btn, .. } => {
                    self.down(x / self.scale, y / self.scale, btn == Button::Right);
                }
                Input::Move { x, y } => self.moved(x / self.scale, y / self.scale),
                Input::Up { .. } => {
                    self.dragging = None;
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

    fn down(&mut self, x: f32, y: f32, _right: bool) {
        // Style buttons at top-right.
        let styles = ["Clean", "Allround", "Punch", "Vari-mu"];
        for (i, name) in styles.iter().enumerate() {
            let br = Rect::new(330.0 + i as f32 * 46.0, 70.0, 40.0, 24.0);
            if br.contains(x, y) {
                let v = self.vals();
                v.edit_plain("style", i as f32);
                self.dirty = true;
                return;
            }
        }

        let knobs = [
            ("threshold", 70.0),
            ("ceiling", 150.0),
            ("attack", 230.0),
            ("release", 310.0),
            ("makeup", 390.0),
            ("mix", 470.0),
            ("lookahead", 550.0),
        ];
        for (id, cx) in knobs {
            let kr = Rect::new(cx - KNOB_R, KNOB_Y - KNOB_R, KNOB_R * 2.0, KNOB_R * 2.0);
            if kr.contains(x, y) {
                let v = self.vals();
                let id = id.to_string();
                v.begin(id.as_str());
                v.set(id.as_str(), knob_norm(y, KNOB_Y, KNOB_R));
                self.dragging = Some(Drag { id: Box::leak(id.into_boxed_str()), cy: KNOB_Y, r: KNOB_R });
                self.dirty = true;
                return;
            }
        }
    }

    fn moved(&mut self, _x: f32, y: f32) {
        if let Some(drag) = &self.dragging {
            if let Some(v) = &mut self.vals {
                v.set(drag.id, knob_norm(y, drag.cy, drag.r));
            }
            self.dirty = true;
        }
    }

    fn paint(&mut self) {
        self.dirty = false;
        let c = &mut self.canvas;
        c.begin_frame(None);
        c.clear(BG);
        paint_chrome(c);
        paint_knobs(c);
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

fn knob_norm(y: f32, cy: f32, r: f32) -> f32 {
    (1.0 - (y - (cy - r)) / (r * 2.0)).clamp(0.0, 1.0)
}

fn paint_chrome(c: &mut Canvas) {
    c.fill_rect_gradient(
        Rect::new(0.0, 0.0, W as f32, H as f32),
        Color::rgb(0x14171c),
        Color::rgb(0x0a0c0f),
        0.0,
    );
    c.fill_rect_gradient(
        Rect::new(8.0, 8.0, W as f32 - 16.0, H as f32 - 16.0),
        Color::rgb(0x23272e),
        Color::rgb(0x14171b),
        5.0,
    );
    c.stroke_rrect(
        Rect::new(8.0, 8.0, W as f32 - 16.0, H as f32 - 16.0),
        5.0,
        1.0,
        EDGE,
    );

    let header = Rect::new(16.0, 12.0, W as f32 - 32.0, 42.0);
    c.fill_rect_gradient(header, PANEL, PANEL_BOT, 3.0);
    c.stroke_rrect(header, 3.0, 1.0, EDGE);
    c.line(
        18.0,
        15.0,
        header.right() - 2.0,
        15.0,
        1.0,
        Color::rgb(0x3e4550),
    );

    let badge = Rect::new(36.0, 19.0, 56.0, 26.0);
    c.fill_rect_gradient(badge, Color::rgb(0x1a1d24), Color::rgb(0x0d0f13), 2.0);
    c.stroke_rrect(badge, 2.0, 1.0, ACCENT.with_alpha(150));
    c.text_center(Font::new(11).bold(), badge, ACCENT, "LYNX");
    c.text(Font::new(15).bold(), 104.0, 17.0, TEXT, "Apex Limiter");
    c.text(SMALL, 104.0, 36.0, DIM, "True-peak mastering limiter");

    // Style buttons.
    c.text(LABEL, 330.0, 58.0, DIM, "STYLE");
    let styles = ["Clean", "Allround", "Punch", "Vari-mu"];
    let style_idx = 0; // read from params would need Vals borrow; default to Clean visually
    for (i, name) in styles.iter().enumerate() {
        let active = i == style_idx;
        let br = Rect::new(330.0 + i as f32 * 46.0, 70.0, 40.0, 24.0);
        c.fill_rrect(br, 4.0, if active { ACCENT } else { Color::rgb(0x2c323a) });
        c.stroke_rrect(br, 4.0, 1.0, if active { ACCENT } else { Color::rgb(0x4a4a56) });
        c.text_center(LABEL, br, TEXT, *name);
    }

    // Column labels.
    let labels = [("THRESHOLD", 70.0), ("CEILING", 150.0), ("ATTACK", 230.0), ("RELEASE", 310.0), ("MAKEUP", 390.0), ("MIX", 470.0), ("LOOKAHEAD", 550.0)];
    for (text, cx) in labels {
        c.text_center(LABEL, Rect::new(cx - 30.0, KNOB_Y + KNOB_R + 6.0, 60.0, 12.0), DIM, text);
    }
    c.line(20.0, 220.0, W as f32 - 20.0, 220.0, 1.0, EDGE);
    c.text(LABEL, 20.0, 230.0, DIM, "TRUE-PEAK");
    c.text(LABEL, 20.0, 244.0, DIM, "LOOK-AHEAD  TWO-STAGE RELEASE");
}

fn paint_knobs(c: &mut Canvas) {
    let knobs = [70.0, 150.0, 230.0, 310.0, 390.0, 470.0, 550.0];
    for cx in knobs {
        draw_knob(c, cx, KNOB_Y, KNOB_R, 0.5, ACCENT);
    }
}

fn draw_knob(c: &mut Canvas, cx: f32, cy: f32, r: f32, n: f32, accent: Color) {
    let v = n.clamp(0.0, 1.0);
    c.fill_circle(cx + 1.0, cy + 2.0, r + 4.0, Color::rgb(0x090b0e));
    c.fill_circle(cx, cy, r, Color::rgb(0x14171c));
    c.stroke_circle(cx, cy, r + 3.0, 1.0, Color::rgb(0x444b57));
    let ticks = 10;
    for i in 0..=ticks {
        let ang = std::f32::consts::PI * (0.75 + 1.5 * i as f32 / ticks as f32);
        let (sin, cos) = ang.sin_cos();
        let lit = i as f32 / ticks as f32 <= v;
        c.line(
            cx + cos * (r + 1.0),
            cy + sin * (r + 1.0),
            cx + cos * (r + 3.5),
            cy + sin * (r + 3.5),
            1.0,
            if lit { accent } else { Color::rgb(0x454b55) },
        );
    }
    c.arc(
        cx,
        cy,
        r + 4.0,
        std::f32::consts::PI * 0.75,
        std::f32::consts::PI * 1.5,
        1.5,
        Color::rgb(0x333842),
    );
    if v > 0.002 {
        c.arc(
            cx,
            cy,
            r + 4.0,
            std::f32::consts::PI * 0.75,
            std::f32::consts::PI * 1.5 * v,
            2.4,
            accent,
        );
    }
    let a = 0.75 + 1.5 * v;
    let (sin, cos) = a.sin_cos();
    c.line(
        cx + cos * 5.0,
        cy + sin * 5.0,
        cx + cos * (r - 2.0),
        cy + sin * (r - 2.0),
        2.0,
        Color::rgb(0xf2eadc),
    );
}
