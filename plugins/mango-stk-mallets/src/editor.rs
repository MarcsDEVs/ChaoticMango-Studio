// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Native Mango editor for Mango Stk Mallets: the three Stk instrument groups (ModalBar, TubeBell
//! and BandedWG) laid out with their original control order, plus the preset bank, spread and
//! random performance controls.

use std::any::Any;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use nih_plug::prelude::*;
use os_plugkit::gui::{self, Button, Input};
use os_plugkit::vals::Vals;
use os_ui::{Canvas, Color, Font, Rect};

use crate::MalletsParams;
use crate::engine::{PRESET_KIND, PRESETS};

pub const W: u32 = 1040;
pub const H: u32 = 600;

const BG: Color = Color::rgb(0x11141a);
const SHELL_TOP: Color = Color::rgb(0x2c333f);
const SHELL_BOTTOM: Color = Color::rgb(0x1b2028);
const PANEL_TOP: Color = Color::rgb(0x252c37);
const PANEL_BOTTOM: Color = Color::rgb(0x1d232c);
const CARD_TOP: Color = Color::rgb(0x232a34);
const CARD_BOTTOM: Color = Color::rgb(0x1b2028);
const CARD_ON_TOP: Color = Color::rgb(0x2d3032);
const CARD_ON_BOTTOM: Color = Color::rgb(0x22242a);
const BORDER: Color = Color::rgb(0x434c5c);
const LINE: Color = Color::rgb(0x343c49);
const TEXT: Color = Color::rgb(0xd9dde5);
const DIM: Color = Color::rgb(0x8d95a3);
const AMBER: Color = Color::rgb(0xd89b3f);
const AMBER_HI: Color = Color::rgb(0xffce72);
const AMBER_DIM: Color = Color::rgb(0x7d5c2c);
const LED_ON: Color = Color::rgb(0xffb24a);
const LED_OFF: Color = Color::rgb(0x4c332a);
const PAD: Color = Color::rgb(0x2a303a);
const PAD_ON: Color = Color::rgb(0x4a3820);
const SHADOW: Color = Color::rgb(0x0b0d11);
const WOOD: Color = Color::rgb(0x5a3a22);
const WOOD_HI: Color = Color::rgb(0x7a5530);
const WOOD_EDGE: Color = Color::rgb(0x2e1f14);
const METAL: Color = Color::rgb(0x596375);
const METAL_HI: Color = Color::rgb(0x778396);
const STICK: Color = Color::rgb(0xd8c08a);
const HEAD: Color = Color::rgb(0xc18a42);

const SMALL: Font = Font::new(10);
const BOLD: Font = Font::new(10).bold();
const HDR: Font = Font::new(11).bold();
const CARD_NAME: Font = Font::new(12).bold();
const TITLE: Font = Font::new(22).bold();
const KNOB_R: f32 = 26.0;
const CARD_Y: f32 = 212.0;
const CARD_W: f32 = 320.0;
const CARD_H: f32 = 320.0;

struct Ctl {
    id: &'static str,
    label: &'static str,
    cx: f32,
    cy: f32,
}

const MODAL: [Ctl; 5] = [
    Ctl {
        id: "hard",
        label: "HARDNESS",
        cx: 84.0,
        cy: 368.0,
    },
    Ctl {
        id: "pos",
        label: "POSITION",
        cx: 184.0,
        cy: 368.0,
    },
    Ctl {
        id: "stick",
        label: "STICK MIX",
        cx: 284.0,
        cy: 368.0,
    },
    Ctl {
        id: "vgain",
        label: "VIBRATO GAIN",
        cx: 84.0,
        cy: 468.0,
    },
    Ctl {
        id: "vfreq",
        label: "VIBRATO FREQ",
        cx: 184.0,
        cy: 468.0,
    },
];

const TUBE: [Ctl; 5] = [
    Ctl {
        id: "mod",
        label: "MODULATOR",
        cx: 416.0,
        cy: 368.0,
    },
    Ctl {
        id: "xfade",
        label: "CROSSFADE",
        cx: 516.0,
        cy: 368.0,
    },
    Ctl {
        id: "adsr",
        label: "ADSR",
        cx: 616.0,
        cy: 368.0,
    },
    Ctl {
        id: "lspeed",
        label: "LFO SPEED",
        cx: 416.0,
        cy: 468.0,
    },
    Ctl {
        id: "ldepth",
        label: "LFO DEPTH",
        cx: 516.0,
        cy: 468.0,
    },
];

const BANDED: [Ctl; 4] = [
    Ctl {
        id: "press",
        label: "PRESSURE",
        cx: 748.0,
        cy: 368.0,
    },
    Ctl {
        id: "motion",
        label: "MOTION",
        cx: 848.0,
        cy: 368.0,
    },
    Ctl {
        id: "speed",
        label: "SPEED",
        cx: 748.0,
        cy: 468.0,
    },
    Ctl {
        id: "vib",
        label: "VIBRATO",
        cx: 848.0,
        cy: 468.0,
    },
];

const PERF: [Ctl; 2] = [
    Ctl {
        id: "spread",
        label: "SPREAD",
        cx: 830.0,
        cy: 136.0,
    },
    Ctl {
        id: "random",
        label: "RANDOM",
        cx: 952.0,
        cy: 136.0,
    },
];

pub struct MalletsEditor {
    params: Arc<MalletsParams>,
    scale: AtomicU32,
    slot: gui::Slot,
}

impl MalletsEditor {
    pub fn new(params: Arc<MalletsParams>) -> Self {
        Self {
            params,
            scale: AtomicU32::new(1.0f32.to_bits()),
            slot: Default::default(),
        }
    }
}

impl Editor for MalletsEditor {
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
    params: Arc<MalletsParams>,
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

    fn read_vals(&mut self, ctls: &[Ctl]) -> Vec<(f32, String)> {
        ctls.iter()
            .map(|ctl| {
                let n = self.vals().norm(ctl.id);
                let text = self.vals().text(ctl.id);
                (n, text)
            })
            .collect()
    }

    fn down(&mut self, x: f32, y: f32, right: bool) {
        for i in 0..PRESETS.len() {
            if preset_rect(i).contains(x, y) {
                self.vals().edit_plain("preset", i as f32);
                self.dirty = true;
                return;
            }
        }
        if bow_rect().contains(x, y) {
            let v = self.vals().plain("bow");
            self.vals()
                .edit_plain("bow", if v > 0.5 { 0.0 } else { 1.0 });
            self.dirty = true;
            return;
        }
        for ctl in MODAL
            .iter()
            .chain(TUBE.iter())
            .chain(BANDED.iter())
            .chain(PERF.iter())
        {
            if knob_cell(ctl.cx, ctl.cy).contains(x, y) {
                if right {
                    if let Some(v) = &mut self.vals {
                        v.edit(ctl.id, v.default_norm(ctl.id));
                    }
                } else {
                    let v = self.vals();
                    v.begin(ctl.id);
                    v.set(ctl.id, knob_norm(ctl.cy, y));
                    self.dragging = Some(ctl.id.to_string());
                }
                self.dirty = true;
                return;
            }
        }
    }

    fn moved(&mut self, y: f32) {
        if let Some(id) = self.dragging.clone() {
            if let Some(ctl) = MODAL
                .iter()
                .chain(TUBE.iter())
                .chain(BANDED.iter())
                .chain(PERF.iter())
                .find(|c| c.id == id)
            {
                if let Some(v) = &mut self.vals {
                    v.set(&id, knob_norm(ctl.cy, y));
                }
                self.dirty = true;
            }
        }
    }

    fn paint(&mut self) {
        self.dirty = false;
        let preset = self
            .params
            .preset
            .value()
            .clamp(0, PRESETS.len() as i32 - 1) as usize;
        let kind = PRESET_KIND[preset] as usize;
        let bow = self.params.bow.value();
        let modal_vals = self.read_vals(&MODAL);
        let tube_vals = self.read_vals(&TUBE);
        let banded_vals = self.read_vals(&BANDED);
        let perf_vals = self.read_vals(&PERF);

        let c = &mut self.canvas;
        paint_editor(
            c,
            preset,
            kind,
            bow,
            &modal_vals,
            &tube_vals,
            &banded_vals,
            &perf_vals,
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

fn paint_editor(
    c: &mut Canvas,
    preset: usize,
    kind: usize,
    bow: bool,
    modal_vals: &[(f32, String)],
    tube_vals: &[(f32, String)],
    banded_vals: &[(f32, String)],
    perf_vals: &[(f32, String)],
) {
    c.begin_frame(None);
    c.clear(BG);
    let shell = Rect::new(8.0, 8.0, W as f32 - 16.0, H as f32 - 16.0);
    c.fill_rect_gradient(shell, SHELL_TOP, SHELL_BOTTOM, 7.0);
    c.stroke_rrect(shell, 7.0, 1.0, BORDER);
    c.line(24.0, 8.5, W as f32 - 24.0, 8.5, 1.0, Color::rgb(0x4b5566));

    // Native instrument identity, no generic product strip.
    c.text(TITLE, 24.0, 15.0, AMBER_HI, "Mallets");
    c.text(
        SMALL,
        24.0,
        43.0,
        DIM,
        "STK PHYSICAL MODELS / MODAL BAR - TUBE BELL - BANDED WG",
    );
    let tag = Rect::new(964.0, 20.0, 42.0, 16.0);
    c.fill_rrect(tag, 3.0, Color::rgb(0x1a1f26));
    c.stroke_rrect(tag, 3.0, 1.0, BORDER);
    c.text_center(SMALL, tag, DIM, "LMMS");
    c.line(24.0, 64.0, W as f32 - 24.0, 64.0, 1.0, LINE);

    // Native patch selector, expanded into a visible two-row preset bank.
    let bank = Rect::new(24.0, 72.0, 740.0, 128.0);
    c.fill_rect_gradient(bank, PANEL_TOP, PANEL_BOTTOM, 5.0);
    c.stroke_rrect(bank, 5.0, 1.0, BORDER);
    c.line(34.0, 72.5, 754.0, 72.5, 1.0, Color::rgb(0x38414f));
    c.text(HDR, 32.0, 77.0, DIM, "INSTRUMENT");
    c.text_right(SMALL, 754.0, 80.0, AMBER, PRESETS[preset]);
    for (i, name) in PRESETS.iter().enumerate() {
        let r = preset_rect(i);
        let on = i == preset;
        c.fill_rrect(r, 4.0, if on { PAD_ON } else { PAD });
        c.stroke_rrect(r, 4.0, 1.0, if on { AMBER_DIM } else { LINE });
        c.text_center(SMALL, r, if on { TEXT } else { DIM }, name);
    }
    c.text(SMALL, 32.0, 170.0, DIM, "STK PRESET BANK / CLICK TO SELECT");

    // Spread and random keep their native position to the right of the model controls.
    let perf = Rect::new(776.0, 72.0, 232.0, 128.0);
    c.fill_rect_gradient(perf, PANEL_TOP, PANEL_BOTTOM, 5.0);
    c.stroke_rrect(perf, 5.0, 1.0, BORDER);
    c.line(786.0, 72.5, 998.0, 72.5, 1.0, Color::rgb(0x38414f));
    c.text(HDR, 788.0, 77.0, DIM, "PERFORMANCE");
    for (i, ctl) in PERF.iter().enumerate() {
        c.text_center(
            BOLD,
            Rect::new(ctl.cx - 50.0, 96.0, 100.0, 14.0),
            TEXT,
            ctl.label,
        );
        draw_knob(c, ctl.cx, ctl.cy, perf_vals[i].0);
        c.text_center(
            SMALL,
            Rect::new(ctl.cx - 50.0, ctl.cy + 32.0, 100.0, 14.0),
            DIM,
            &perf_vals[i].1,
        );
    }

    // The three native model pages are all visible; the active one is LED-marked.
    let cards = [
        (
            card_rect(0),
            "MODAL BAR",
            "STK MODALBAR",
            &MODAL[..],
            &modal_vals,
        ),
        (
            card_rect(1),
            "TUBULAR BELL",
            "STK TUBEBELL",
            &TUBE[..],
            &tube_vals,
        ),
        (
            card_rect(2),
            "BANDED WG",
            "STK BANDEDWG",
            &BANDED[..],
            &banded_vals,
        ),
    ];
    for (i, (rect, title, sub, ctls, vals)) in cards.iter().enumerate() {
        let on = i == kind;
        c.fill_rect_gradient(
            *rect,
            if on { CARD_ON_TOP } else { CARD_TOP },
            if on { CARD_ON_BOTTOM } else { CARD_BOTTOM },
            6.0,
        );
        c.stroke_rrect(*rect, 6.0, 1.0, if on { AMBER_DIM } else { BORDER });
        c.text(
            CARD_NAME,
            rect.x + 14.0,
            rect.y + 10.0,
            if on { AMBER_HI } else { TEXT },
            title,
        );
        c.text(SMALL, rect.x + 14.0, rect.y + 27.0, DIM, sub);
        c.fill_circle(rect.right() - 20.0, rect.y + 18.0, 7.0, SHADOW);
        c.fill_circle(
            rect.right() - 20.0,
            rect.y + 18.0,
            4.5,
            if on { LED_ON } else { LED_OFF },
        );
        c.line(
            rect.x + 12.0,
            rect.y + 42.0,
            rect.right() - 12.0,
            rect.y + 42.0,
            1.0,
            LINE,
        );
        paint_art(c, i, *rect);
        for (j, ctl) in ctls.iter().enumerate() {
            c.text_center(
                BOLD,
                Rect::new(ctl.cx - 50.0, ctl.cy - 39.0, 100.0, 14.0),
                TEXT,
                ctl.label,
            );
            draw_knob(c, ctl.cx, ctl.cy, vals[j].0);
            c.text_center(
                SMALL,
                Rect::new(ctl.cx - 50.0, ctl.cy + 32.0, 100.0, 14.0),
                DIM,
                &vals[j].1,
            );
        }
        if i == 2 {
            let br = bow_button();
            c.text_center(
                BOLD,
                Rect::new(br.x - 4.0, 328.0, 80.0, 14.0),
                TEXT,
                "BOWED",
            );
            c.fill_rrect(br, 3.0, if bow { PAD_ON } else { PAD });
            c.stroke_rrect(br, 3.0, 1.0, if bow { AMBER_DIM } else { LINE });
            c.fill_circle(
                br.x + 12.0,
                br.cy(),
                4.0,
                if bow { LED_ON } else { LED_OFF },
            );
            c.text(
                SMALL,
                br.x + 22.0,
                br.y + 6.0,
                if bow { TEXT } else { DIM },
                if bow { "ON" } else { "OFF" },
            );
        }
    }

    c.text(
        SMALL,
        24.0,
        552.0,
        DIM,
        "STK PHYSICAL MODELS - CLICK A PRESET, DRAG KNOBS, RIGHT-CLICK RESETS",
    );
}

fn card_rect(i: usize) -> Rect {
    Rect::new(24.0 + i as f32 * 332.0, CARD_Y, CARD_W, CARD_H)
}

fn preset_rect(i: usize) -> Rect {
    let col = i % 7;
    let row = i / 7;
    Rect::new(
        28.0 + col as f32 * 106.0,
        94.0 + row as f32 * 34.0,
        100.0,
        28.0,
    )
}

fn knob_cell(cx: f32, cy: f32) -> Rect {
    Rect::new(cx - 50.0, cy - 41.0, 100.0, 92.0)
}

fn bow_button() -> Rect {
    Rect::new(912.0, 355.0, 72.0, 26.0)
}

fn bow_rect() -> Rect {
    Rect::new(904.0, 326.0, 88.0, 62.0)
}

fn knob_norm(center: f32, y: f32) -> f32 {
    (1.0 - (y - (center - KNOB_R)) / (KNOB_R * 2.0)).clamp(0.0, 1.0)
}

fn draw_knob(c: &mut Canvas, cx: f32, cy: f32, n: f32) {
    c.fill_circle(cx, cy + 2.0, KNOB_R + 1.0, SHADOW);
    c.fill_circle(cx, cy, KNOB_R, Color::rgb(0x3c2c19));
    c.stroke_circle(cx, cy, KNOB_R, 1.5, AMBER_DIM);
    c.stroke_circle(cx, cy, KNOB_R - 5.0, 1.0, Color::rgb(0x584126));
    for t in 0..=10 {
        let a = std::f32::consts::PI * (0.75 + 1.5 * t as f32 / 10.0);
        let (s, co) = a.sin_cos();
        let r1 = KNOB_R + if t == 5 { 8.0 } else { 6.0 };
        c.line(
            cx + co * (KNOB_R + 3.0),
            cy + s * (KNOB_R + 3.0),
            cx + co * r1,
            cy + s * r1,
            1.0,
            Color::rgb(0x6e5838),
        );
    }
    let angle = std::f32::consts::PI * (0.75 + 1.5 * n);
    let (sin, cos) = angle.sin_cos();
    c.line(
        cx + cos * 6.0,
        cy + sin * 6.0,
        cx + cos * (KNOB_R - 6.0),
        cy + sin * (KNOB_R - 6.0),
        2.5,
        AMBER_HI,
    );
    c.fill_circle(cx, cy, 3.0, Color::rgb(0xffe1a6));
}

fn paint_art(c: &mut Canvas, kind: usize, r: Rect) {
    match kind {
        0 => {
            // Modal bar with two mallets.
            c.fill_rrect(Rect::new(r.x + 62.0, r.y + 78.0, 196.0, 24.0), 8.0, WOOD);
            c.stroke_rrect(
                Rect::new(r.x + 62.0, r.y + 78.0, 196.0, 24.0),
                8.0,
                1.0,
                WOOD_EDGE,
            );
            c.line(
                r.x + 70.0,
                r.y + 82.0,
                r.x + 250.0,
                r.y + 82.0,
                1.0,
                WOOD_HI,
            );
            c.fill_rrect(Rect::new(r.x + 84.0, r.y + 102.0, 32.0, 7.0), 2.0, METAL);
            c.fill_rrect(Rect::new(r.x + 204.0, r.y + 102.0, 32.0, 7.0), 2.0, METAL);
            c.line(r.x + 94.0, r.y + 50.0, r.x + 120.0, r.y + 68.0, 3.0, STICK);
            c.fill_circle(r.x + 120.0, r.y + 68.0, 8.0, HEAD);
            c.line(r.x + 228.0, r.y + 46.0, r.x + 198.0, r.y + 64.0, 3.0, STICK);
            c.fill_circle(r.x + 198.0, r.y + 64.0, 8.0, HEAD);
        }
        1 => {
            // Three tubular bells hanging from a rail.
            c.fill_rrect(Rect::new(r.x + 88.0, r.y + 52.0, 144.0, 7.0), 2.0, METAL);
            c.line(
                r.x + 96.0,
                r.y + 54.0,
                r.x + 224.0,
                r.y + 60.0,
                1.0,
                METAL_HI,
            );
            for (i, x) in [104.0, 151.0, 198.0].iter().enumerate() {
                let tube = Rect::new(r.x + x, r.y + 61.0, 18.0, 48.0);
                c.fill_rect_gradient(
                    tube,
                    if i == 1 { METAL_HI } else { METAL },
                    Color::rgb(0x333a46),
                    3.0,
                );
                c.stroke_rrect(tube, 3.0, 1.0, Color::rgb(0x2a303a));
                c.line(
                    tube.x + 4.0,
                    tube.y + 6.0,
                    tube.x + 4.0,
                    tube.bottom() - 6.0,
                    1.0,
                    Color::rgb(0x8d99ac),
                );
                c.line(
                    tube.x + 2.0,
                    tube.bottom() - 9.0,
                    tube.right() - 2.0,
                    tube.bottom() - 9.0,
                    1.0,
                    AMBER_DIM,
                );
            }
        }
        _ => {
            // Banded waveguide bowl.
            let cx = r.x + 160.0;
            let cy = r.y + 76.0;
            c.fill_circle(cx, cy, 32.0, Color::rgb(0x1a2028));
            c.stroke_circle(cx, cy, 30.0, 2.0, AMBER);
            c.stroke_circle(cx, cy, 22.0, 1.5, AMBER_DIM);
            c.stroke_circle(cx, cy, 13.0, 1.0, METAL_HI);
            c.line(cx - 28.0, cy - 9.0, cx + 28.0, cy - 9.0, 1.0, WOOD_HI);
            c.line(cx - 28.0, cy + 9.0, cx + 28.0, cy + 9.0, 1.0, WOOD_HI);
            c.line(r.x + 220.0, r.y + 46.0, r.x + 192.0, r.y + 66.0, 3.0, STICK);
            c.fill_circle(r.x + 192.0, r.y + 66.0, 8.0, HEAD);
        }
    }
}
