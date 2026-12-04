// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Native LYNX-style engine editor: four family tabs over one dark rack plate. Each family is
//! drawn with its own module/display arrangement and accent. Parameter ids and mappings are
//! unchanged; see `lib.rs` and `dsp.rs`.

use std::any::Any;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use nih_plug::prelude::*;
use os_plugkit::gui::{self, Button, Input};
use os_plugkit::vals::Vals;
use os_ui::{Canvas, Color, Font, Rect};

use crate::LynxFxParams;
use crate::dsp::{MODE_NAMES, MODES};

pub const W: u32 = 720;
pub const H: u32 = 420;

const BG: Color = Color::rgb(0x0d0f13);
const METAL_TOP: Color = Color::rgb(0x272b33);
const METAL_BOT: Color = Color::rgb(0x171a1f);
const SECTION_TOP: Color = Color::rgb(0x22262d);
const SECTION_BOT: Color = Color::rgb(0x171a20);
const EDGE: Color = Color::rgb(0x3f4551);
const TEXT: Color = Color::rgb(0xe3e6eb);
const DIM: Color = Color::rgb(0x8d95a1);
const DISPLAY_TOP: Color = Color::rgb(0x0a0d11);
const DISPLAY_BOT: Color = Color::rgb(0x050608);
const KNOB_EDGE: Color = Color::rgb(0x596170);
const EMBER: Color = Color::rgb(0xe07840);
const AZURE: Color = Color::rgb(0x55a3df);
const AMBER: Color = Color::rgb(0xdfa458);
const VIOLET: Color = Color::rgb(0xa78bfa);

const ACCENTS: [Color; MODES] = [EMBER, AZURE, AMBER, VIOLET];

const LABEL: Font = Font::new(10).bold();
const SMALL: Font = Font::new(9);
const TITLE: Font = Font::new(18).bold();
const VALUE: Font = Font::new(9);
const TAB: Font = Font::new(10).bold();

const IDS: [&str; 8] = ["p1", "p2", "p3", "p4", "p5", "p6", "p7", "p8"];
const LABELS: [[&str; 8]; MODES] = [
    ["DRIVE", "TONE", "BIAS", "MIX", "LOW", "MID", "HIGH", "CHAR"],
    [
        "TIME", "FEEDBACK", "TONE", "SPREAD", "MOD", "RATE", "MIX", "TAPS",
    ],
    [
        "THRESH", "RATIO", "ATTACK", "RELEASE", "MAKEUP", "MIX", "", "",
    ],
    [
        "SIZE",
        "DECAY",
        "DAMP",
        "WIDTH",
        "PREDELAY",
        "MIX",
        "MOD DEPTH",
        "MOD RATE",
    ],
];

const SUBTITLES: [&str; MODES] = [
    "MULTIBAND DISTORTION UNIT",
    "TAP DELAY AND MODULATION",
    "MULTIBAND DYNAMICS",
    "ALGORITHMIC SPACE",
];

const TABS: [&str; MODES] = ["DISTRUCTOR", "ECHO SUITE", "DYNAMICS", "REVERB"];

#[derive(Clone, Copy)]
struct Pos {
    x: f32,
    y: f32,
    r: f32,
}

const fn k(x: f32, y: f32, r: f32) -> Pos {
    Pos { x, y, r }
}

const LAYOUTS: [[Pos; 8]; MODES] = [
    [
        k(80.0, 318.0, 25.0),
        k(247.0, 318.0, 25.0),
        k(140.0, 318.0, 25.0),
        k(641.0, 318.0, 25.0),
        k(414.0, 318.0, 25.0),
        k(474.0, 318.0, 25.0),
        k(581.0, 318.0, 25.0),
        k(307.0, 318.0, 25.0),
    ],
    [
        k(100.0, 310.0, 32.0),
        k(205.0, 310.0, 26.0),
        k(535.0, 310.0, 16.0),
        k(375.0, 310.0, 20.0),
        k(430.0, 310.0, 18.0),
        k(485.0, 310.0, 18.0),
        k(633.0, 310.0, 30.0),
        k(275.0, 310.0, 18.0),
    ],
    [
        k(110.0, 304.0, 34.0),
        k(230.0, 304.0, 32.0),
        k(345.0, 304.0, 26.0),
        k(442.0, 304.0, 24.0),
        k(560.0, 290.0, 26.0),
        k(645.0, 290.0, 22.0),
        k(560.0, 360.0, 8.0),
        k(645.0, 360.0, 8.0),
    ],
    [
        k(90.0, 310.0, 28.0),
        k(180.0, 310.0, 28.0),
        k(265.0, 310.0, 22.0),
        k(340.0, 310.0, 22.0),
        k(426.0, 310.0, 24.0),
        k(637.0, 310.0, 34.0),
        k(487.0, 310.0, 18.0),
        k(543.0, 310.0, 16.0),
    ],
];

const TAB_X: f32 = 254.0;
const TAB_Y: f32 = 14.0;
const TAB_W: f32 = 106.0;
const TAB_H: f32 = 28.0;
const TAB_GAP: f32 = 6.0;

fn tab_rect(i: usize) -> Rect {
    Rect::new(TAB_X + i as f32 * (TAB_W + TAB_GAP), TAB_Y, TAB_W, TAB_H)
}

pub struct LynxEditor {
    params: Arc<LynxFxParams>,
    scale: AtomicU32,
    slot: gui::Slot,
}

impl LynxEditor {
    pub fn new(params: Arc<LynxFxParams>) -> Self {
        Self {
            params,
            scale: AtomicU32::new(1.0f32.to_bits()),
            slot: Default::default(),
        }
    }
}

impl Editor for LynxEditor {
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
                pointer: (-1.0, -1.0),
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
    params: Arc<LynxFxParams>,
    context: Arc<dyn GuiContext>,
    vals: Option<Vals>,
    dragging: Option<Drag>,
    pointer: (f32, f32),
    dirty: bool,
}

impl Window {
    fn run(mut self) {
        while let Some(input) = self.window.next() {
            match input {
                Input::Expose | Input::Tick => self.dirty = true,
                Input::Down { x, y, btn, .. } => {
                    let (x, y) = (x / self.scale, y / self.scale);
                    self.pointer = (x, y);
                    self.down(x, y, btn == Button::Right)
                }
                Input::Move { x, y } => self.moved(x / self.scale, y / self.scale),
                Input::Leave => {
                    self.pointer = (-1.0, -1.0);
                    self.dirty = true;
                }
                Input::Up { .. } => {
                    if let Some(drag) = self.dragging.take() {
                        if let Some(v) = &mut self.vals {
                            v.end(drag.id);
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
        for i in 0..MODES {
            let tab = tab_rect(i);
            if tab.contains(x, y) {
                self.vals().edit_plain("mode", i as f32);
                self.dirty = true;
                return;
            }
        }

        let mode = self.params.mode.value().clamp(0, MODES as i32 - 1) as usize;
        for (i, pos) in LAYOUTS[mode].iter().enumerate() {
            let (dx, dy) = (x - pos.x, y - pos.y);
            if dx * dx + dy * dy > (pos.r + 7.0) * (pos.r + 7.0) {
                continue;
            }
            let id = IDS[i];
            if right {
                if let Some(v) = &mut self.vals {
                    v.edit(id, v.default_norm(id));
                }
            } else {
                let v = self.vals();
                v.begin(id);
                v.set(id, knob_norm(y, pos.y, pos.r));
                self.dragging = Some(Drag {
                    id,
                    cy: pos.y,
                    r: pos.r,
                });
            }
            self.dirty = true;
            return;
        }
    }

    fn moved(&mut self, x: f32, y: f32) {
        if self.pointer != (x, y) {
            self.pointer = (x, y);
            self.dirty = true;
        }
        if let Some(drag) = self.dragging {
            if let Some(v) = &mut self.vals {
                v.set(drag.id, knob_norm(y, drag.cy, drag.r));
            }
            self.dirty = true;
        }
    }

    fn paint(&mut self) {
        self.dirty = false;
        let mode = self.params.mode.value().clamp(0, MODES as i32 - 1) as usize;
        let mut readouts: Vec<(f32, String)> = Vec::with_capacity(8);
        for id in IDS {
            let v = self.vals();
            readouts.push((v.norm(id), v.text(id)));
        }
        let hover_tab = (0..MODES).find(|&i| tab_rect(i).contains(self.pointer.0, self.pointer.1));
        let c = &mut self.canvas;
        c.begin_frame(None);
        c.clear(BG);
        paint_chrome(c, mode, hover_tab);
        paint_mode(c, mode, &readouts);
        paint_controls(c, mode, &readouts);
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

/// Label width for knob `i`: narrow enough that it cannot run into the next knob in the
/// same row. Dense rows used to draw a fixed-width label over the neighbouring control.
fn label_width(mode: usize, i: usize) -> f32 {
    let p = LAYOUTS[mode][i];
    let mut nearest = 136.0f32;
    for (j, q) in LAYOUTS[mode].iter().enumerate() {
        if j == i || (q.y - p.y).abs() > 46.0 {
            continue;
        }
        nearest = nearest.min((q.x - p.x).abs() - 8.0);
    }
    nearest.clamp(48.0, 136.0)
}

fn paint_chrome(c: &mut Canvas, mode: usize, hover_tab: Option<usize>) {
    let accent = ACCENTS[mode];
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
    c.fill_rect_gradient(header, METAL_TOP, METAL_BOT, 3.0);
    c.stroke_rrect(header, 3.0, 1.0, EDGE);
    c.line(
        18.0,
        15.0,
        header.right() - 2.0,
        15.0,
        1.0,
        Color::rgb(0x3e4550),
    );
    screw(c, 28.0, 20.0);
    screw(c, 28.0, 46.0);

    let badge = Rect::new(36.0, 19.0, 48.0, 27.0);
    c.fill_rect_gradient(badge, Color::rgb(0x1a1d24), Color::rgb(0x0d0f13), 2.0);
    c.stroke_rrect(badge, 2.0, 1.0, accent.with_alpha(150));
    c.text_center(Font::new(11).bold(), badge, accent, "LYNX");
    c.text(Font::new(15).bold(), 96.0, 17.0, TEXT, MODE_NAMES[mode]);
    c.text(SMALL, 96.0, 36.0, DIM, "LYNX SHARE / NATIVE EFFECT");
    screw(c, 238.0, 20.0);
    screw(c, 238.0, 46.0);

    for i in 0..MODES {
        let t = tab_rect(i);
        let active = i == mode;
        let hovered = hover_tab == Some(i);
        let a = ACCENTS[i];
        let (top, bottom) = if active {
            (a.shade(-0.58), a.shade(-0.76))
        } else if hovered {
            (a.with_alpha(46), a.with_alpha(20))
        } else {
            (Color::rgb(0x262a31), Color::rgb(0x181b20))
        };
        c.fill_rect_gradient(t, top, bottom, 2.0);
        c.stroke_rrect(
            t,
            2.0,
            1.0,
            if active {
                a.with_alpha(190)
            } else if hovered {
                a.with_alpha(110)
            } else {
                EDGE
            },
        );
        if active {
            c.fill_rect(Rect::new(t.x + 2.0, t.y + 1.0, t.w - 4.0, 2.0), a);
            c.fill_circle(t.x + 11.0, t.cy(), 3.0, a);
            c.fill_circle(t.x + 11.0, t.cy(), 6.0, a.with_alpha(34));
        } else {
            c.fill_circle(
                t.x + 11.0,
                t.cy(),
                2.4,
                if hovered {
                    a.with_alpha(150)
                } else {
                    Color::rgb(0x3b4048)
                },
            );
        }
        c.text_center(
            TAB,
            Rect::new(t.x + 18.0, t.y, t.w - 20.0, t.h),
            if active || hovered { a } else { DIM },
            TABS[i],
        );
    }

    let main = Rect::new(16.0, 58.0, 688.0, 346.0);
    c.fill_rect_gradient(main, METAL_TOP, METAL_BOT, 4.0);
    c.stroke_rrect(main, 4.0, 1.0, EDGE);
    c.line(
        18.0,
        61.0,
        main.right() - 2.0,
        61.0,
        1.0,
        Color::rgb(0x3e4550),
    );

    c.text(TITLE, 30.0, 67.0, accent, MODE_NAMES[mode]);
    c.text(SMALL, 30.0, 89.0, DIM, SUBTITLES[mode]);
    let plate = Rect::new(626.0, 73.0, 66.0, 20.0);
    c.fill_rect_gradient(plate, DISPLAY_TOP, DISPLAY_BOT, 2.0);
    c.stroke_rrect(plate, 2.0, 1.0, Color::rgb(0x39404a));
    c.text_center(
        VALUE,
        plate,
        accent,
        &format!("{:02} / {:02}", mode + 1, MODES),
    );
    c.line(28.0, 102.0, 692.0, 102.0, 1.0, Color::rgb(0x343a44));
    c.line(28.0, 102.0, 128.0, 102.0, 2.0, accent.with_alpha(120));
    screw(c, 27.0, 395.0);
    screw(c, 693.0, 395.0);
}

fn paint_controls(c: &mut Canvas, mode: usize, readouts: &[(f32, String)]) {
    let accent = ACCENTS[mode];
    for (i, pos) in LAYOUTS[mode].iter().enumerate() {
        let label = LABELS[mode][i];
        if label.is_empty() {
            draw_knob(c, pos.x, pos.y, pos.r, readouts[i].0, accent, true);
            continue;
        }
        draw_knob(c, pos.x, pos.y, pos.r, readouts[i].0, accent, false);
        let lw = label_width(mode, i);
        let lx = (pos.x - lw / 2.0).clamp(16.0, W as f32 - 16.0 - lw);
        let lr = Rect::new(lx, pos.y - pos.r - 16.0, lw, 12.0);
        c.text_center(LABEL, lr, Color::rgb(0xb7bec9), label);
        let vw = (pos.r * 2.0 + 8.0).clamp(44.0, 80.0).min(lw);
        let vx = (pos.x - vw * 0.5).clamp(16.0, W as f32 - 16.0 - vw);
        let vr = Rect::new(vx, pos.y + pos.r + 5.0, vw, 14.0);
        c.fill_rect_gradient(vr, DISPLAY_TOP, DISPLAY_BOT, 2.0);
        c.stroke_rrect(vr, 2.0, 1.0, Color::rgb(0x323842));
        c.text_center(VALUE, vr, accent, &readouts[i].1);
    }
}

fn draw_knob(c: &mut Canvas, cx: f32, cy: f32, r: f32, n: f32, accent: Color, spare: bool) {
    let a = if spare { accent.with_alpha(90) } else { accent };
    c.fill_circle(cx + 1.0, cy + 2.0, r + 5.0, Color::rgb(0x090b0e));
    c.fill_circle(cx, cy, r + 5.0, Color::rgb(0x14171c));
    c.stroke_circle(cx, cy, r + 4.0, 1.0, Color::rgb(0x444b57));
    c.fill_radial(
        Rect::new(cx - r, cy - r, r * 2.0, r * 2.0),
        Color::rgb(0x59606c),
        Color::rgb(0x14171c),
    );
    c.stroke_circle(cx, cy, r, 1.0, KNOB_EDGE);
    let ticks = if spare { 5 } else { 10 };
    for i in 0..=ticks {
        let ang = std::f32::consts::PI * (0.75 + 1.5 * i as f32 / ticks as f32);
        let (sin, cos) = ang.sin_cos();
        let lit = i as f32 / ticks as f32 <= n;
        c.line(
            cx + cos * (r + 1.0),
            cy + sin * (r + 1.0),
            cx + cos * (r + 3.5),
            cy + sin * (r + 3.5),
            1.0,
            if lit { a } else { Color::rgb(0x454b55) },
        );
    }
    c.arc(
        cx,
        cy,
        r + 5.0,
        std::f32::consts::PI * 0.75,
        std::f32::consts::PI * 1.5,
        1.5,
        Color::rgb(0x333842),
    );
    if n > 0.002 {
        c.arc(
            cx,
            cy,
            r + 5.0,
            std::f32::consts::PI * 0.75,
            std::f32::consts::PI * 1.5 * n,
            2.4,
            a,
        );
    }
    let ang = std::f32::consts::PI * (0.75 + 1.5 * n);
    let (sin, cos) = ang.sin_cos();
    c.line(
        cx + cos * (r * 0.3),
        cy + sin * (r * 0.3),
        cx + cos * (r * 0.82),
        cy + sin * (r * 0.82),
        (r * 0.075).max(1.4),
        a,
    );
    c.fill_circle(cx, cy, (r * 0.17).max(1.4), Color::rgb(0x0d0f13));
    c.stroke_circle(cx, cy, (r * 0.17).max(1.4), 1.0, a.with_alpha(170));
}

fn frame(c: &mut Canvas, r: Rect, accent: Color) {
    c.fill_rrect(r, 2.0, Color::rgb(0x040506));
    c.fill_rect_gradient(r.inset(1.0), DISPLAY_TOP, DISPLAY_BOT, 1.5);
    c.stroke_rrect(r, 2.0, 1.0, Color::rgb(0x3b414b));
    c.line(
        r.x + 2.0,
        r.y + 1.0,
        r.right() - 2.0,
        r.y + 1.0,
        1.0,
        accent.with_alpha(70),
    );
}

fn section(c: &mut Canvas, r: Rect, title: &str, accent: Color) {
    c.fill_rect_gradient(r, SECTION_TOP, SECTION_BOT, 3.0);
    c.stroke_rrect(r, 3.0, 1.0, EDGE);
    c.line(
        r.x + 2.0,
        r.y + 1.0,
        r.right() - 2.0,
        r.y + 1.0,
        1.0,
        Color::rgb(0x3d444f),
    );
    c.text(VALUE, r.x + 8.0, r.y + 6.0, accent, title);
    c.line(
        r.x + 8.0,
        r.y + 18.0,
        r.right() - 8.0,
        r.y + 18.0,
        1.0,
        accent.with_alpha(55),
    );
}

fn disp_text(c: &mut Canvas, r: Rect, s: &str) {
    c.text(SMALL, r.x + 9.0, r.y + 6.0, Color::rgb(0x848d9a), s);
}

fn screw(c: &mut Canvas, x: f32, y: f32) {
    c.fill_circle(x, y, 2.6, Color::rgb(0x12151a));
    c.stroke_circle(x, y, 2.6, 1.0, Color::rgb(0x49515d));
    c.line(
        x - 1.6,
        y - 1.6,
        x + 1.6,
        y + 1.6,
        1.0,
        Color::rgb(0x68717e),
    );
}

fn paint_mode(c: &mut Canvas, mode: usize, v: &[(f32, String)]) {
    let accent = ACCENTS[mode];
    match mode {
        0 => paint_distructor(c, v, accent),
        1 => paint_echo(c, v, accent),
        2 => paint_dynamics(c, v, accent),
        _ => paint_reverb(c, v, accent),
    }
}

fn paint_distructor(c: &mut Canvas, v: &[(f32, String)], accent: Color) {
    let xs = [30.0f32, 197.0, 364.0, 531.0];
    let titles = ["MODULE 1", "MODULE 2", "MODULE 3", "MODULE 4"];
    let subs = [
        "INPUT DRIVE",
        "SHAPE / CHARACTER",
        "3-BAND SPLIT",
        "OUTPUT / CLIP",
    ];
    for (m, x) in xs.iter().enumerate() {
        let card = Rect::new(*x, 108.0, 159.0, 280.0);
        c.fill_rect_gradient(card, SECTION_TOP, SECTION_BOT, 3.0);
        c.stroke_rrect(card, 3.0, 1.0, EDGE);
        c.line(
            card.x + 2.0,
            card.y + 1.0,
            card.right() - 2.0,
            card.y + 1.0,
            1.0,
            Color::rgb(0x3d444f),
        );
        c.text(VALUE, card.x + 8.0, card.y + 6.0, accent, titles[m]);
        c.text(
            VALUE,
            card.x + 8.0,
            card.y + 18.0,
            Color::rgb(0x7f8794),
            subs[m],
        );
        let on = m != 3 || v[3].0 > 0.5;
        c.fill_circle(
            card.right() - 11.0,
            card.y + 10.0,
            if on { 5.0 } else { 3.2 },
            accent.with_alpha(if on { 40 } else { 0 }),
        );
        c.fill_circle(
            card.right() - 11.0,
            card.y + 10.0,
            2.4,
            if on { accent } else { Color::rgb(0x3a3f47) },
        );
        c.line(
            card.x + 8.0,
            card.y + 29.0,
            card.right() - 8.0,
            card.y + 29.0,
            1.0,
            accent.with_alpha(55),
        );
        let display = Rect::new(card.x + 8.0, card.y + 36.0, card.w - 16.0, 92.0);
        frame(c, display, accent);
        paint_module_display(c, m, display, v, accent);
    }
}

fn paint_module_display(
    c: &mut Canvas,
    module: usize,
    r: Rect,
    v: &[(f32, String)],
    accent: Color,
) {
    let graph = r.inset(8.0);
    c.line(
        graph.x,
        graph.bottom(),
        graph.right(),
        graph.bottom(),
        1.0,
        Color::rgb(0x262c34),
    );
    c.line(
        graph.cx(),
        graph.y,
        graph.cx(),
        graph.bottom(),
        1.0,
        Color::rgb(0x20262d),
    );
    match module {
        0 => {
            let drive = 1.0 + v[0].0 * 6.0;
            let bias = (v[2].0 * 2.0 - 1.0) * 0.4;
            let mut pts = Vec::with_capacity(33);
            for i in 0..33 {
                let t = i as f32 / 32.0;
                let x = (t * 2.0 - 1.0) * drive + bias;
                let y = x.tanh();
                pts.push((graph.x + t * graph.w, graph.cy() - y * graph.h * 0.44));
            }
            c.polyline(&pts, 1.8, accent);
            c.text(
                SMALL,
                graph.x + 2.0,
                graph.y - 3.0,
                Color::rgb(0x77808c),
                "IN",
            );
            c.text_right(
                SMALL,
                graph.right() - 2.0,
                graph.y - 3.0,
                Color::rgb(0x77808c),
                "OUT",
            );
        }
        1 => {
            let tilt = v[1].0 * 2.0 - 1.0;
            let char = v[7].0;
            let mut pts = Vec::with_capacity(33);
            for i in 0..33 {
                let t = i as f32 / 32.0;
                let a = 0.5 + tilt * (t - 0.5) * 0.9 + char * (t - 0.5) * 0.35;
                pts.push((
                    graph.x + t * graph.w,
                    graph.bottom() - a.clamp(0.08, 0.92) * graph.h,
                ));
            }
            c.polyline(&pts, 1.8, accent);
        }
        2 => {
            let bands = [v[4].0, v[5].0, v[6].0];
            for (b, level) in bands.iter().enumerate() {
                let x = graph.x + graph.w * (0.2 + b as f32 * 0.3);
                let h = 4.0 + level * (graph.h - 8.0);
                c.fill_rect(
                    Rect::new(x - 8.0, graph.bottom() - h, 16.0, h),
                    accent.with_alpha(130 + (b as u8) * 30),
                );
                c.text_center(
                    VALUE,
                    Rect::new(x - 16.0, graph.bottom() - 10.0, 32.0, 9.0),
                    Color::rgb(0x8a929e),
                    ["L", "M", "H"][b],
                );
            }
        }
        _ => {
            let mix = v[3].0;
            let character = v[7].0;
            let mut pts = Vec::with_capacity(49);
            for i in 0..49 {
                let t = i as f32 / 48.0;
                let raw = (t * std::f32::consts::TAU * 1.4).sin();
                let shaped = (raw * (1.0 + mix * 6.0)).clamp(-1.0, 1.0) * character;
                pts.push((graph.x + t * graph.w, graph.cy() - shaped * graph.h * 0.42));
            }
            c.polyline(&pts, 1.8, accent);
            c.text_right(
                SMALL,
                graph.right() - 2.0,
                graph.y - 3.0,
                Color::rgb(0x77808c),
                "SOFT CLIP",
            );
        }
    }
}

fn paint_echo(c: &mut Canvas, v: &[(f32, String)], accent: Color) {
    let r = Rect::new(30.0, 106.0, 660.0, 104.0);
    frame(c, r, accent);
    disp_text(c, r, "TAP DELAY");
    let time_ms = (0.03 + v[0].0 * 0.9) * 1000.0;
    c.text_right(
        SMALL,
        r.right() - 10.0,
        r.y + 6.0,
        accent,
        &format!("{time_ms:.0} ms"),
    );
    let taps = (0.9 + v[7].0 * 3.0).round().clamp(1.0, 4.0) as usize;
    let spread = v[3].0;
    for t in 0..4 {
        let x = r.x + 34.0 + t as f32 * ((r.w - 68.0) / 3.0);
        let a = v[1].0.powi(t as i32) * (1.0 - t as f32 * 0.14);
        c.line(
            x,
            r.y + 26.0,
            x,
            r.bottom() - 18.0,
            1.0,
            Color::rgb(0x242a31),
        );
        if t < taps {
            let h = 6.0 + a * (r.h - 44.0);
            let off = spread * 7.0 * t as f32;
            c.fill_rect(
                Rect::new(x - 7.0 - off, r.bottom() - 18.0 - h, 5.0, h),
                accent.with_alpha(180),
            );
            c.fill_rect(
                Rect::new(x + 2.0 + off, r.bottom() - 18.0 - h, 5.0, h),
                accent.with_alpha(120),
            );
        }
        c.text_center(
            VALUE,
            Rect::new(x - 20.0, r.bottom() - 15.0, 40.0, 10.0),
            Color::rgb(0x7f8794),
            &format!("{}", t + 1),
        );
    }

    section(c, Rect::new(30.0, 218.0, 300.0, 170.0), "DELAY", accent);
    section(
        c,
        Rect::new(338.0, 218.0, 230.0, 170.0),
        "TONE / MOD",
        accent,
    );
    section(c, Rect::new(576.0, 218.0, 114.0, 170.0), "OUTPUT", accent);
}

fn paint_dynamics(c: &mut Canvas, v: &[(f32, String)], accent: Color) {
    let history = Rect::new(30.0, 106.0, 440.0, 108.0);
    frame(c, history, accent);
    disp_text(c, history, "GAIN REDUCTION");
    let threshold = -60.0 + v[0].0 * 60.0;
    let ratio = 1.0 + v[1].0 * 19.0;
    let strength = (1.0 - (threshold + 60.0) / 60.0).clamp(0.0, 1.0) * (0.3 + ratio / 20.0);
    for i in 0..22 {
        let x = history.x + 14.0 + i as f32 * ((history.w - 28.0) / 21.0);
        let wobble = ((i as f32 * 0.7).sin() * 0.5 + 0.5) * 0.18;
        let h = (0.12 + strength * (0.55 + wobble)) * (history.h - 34.0);
        c.fill_rect(
            Rect::new(x - 3.0, history.y + 24.0, 6.0, h),
            accent.with_alpha(105 + (i as u8 % 4) * 22),
        );
    }
    let ty = history.y + 24.0 + (1.0 - v[0].0) * (history.h - 40.0);
    c.line(
        history.x + 10.0,
        ty,
        history.right() - 10.0,
        ty,
        1.0,
        Color::rgb(0xd06a58),
    );
    c.text_right(
        SMALL,
        history.right() - 10.0,
        history.y + 6.0,
        Color::rgb(0xd06a58),
        &format!("{threshold:.0} dB"),
    );

    let curve = Rect::new(480.0, 106.0, 210.0, 108.0);
    frame(c, curve, accent);
    disp_text(c, curve, "TRANSFER");
    let g = curve.inset(12.0);
    c.line(
        g.x,
        g.bottom(),
        g.right(),
        g.bottom(),
        1.0,
        Color::rgb(0x262c34),
    );
    c.line(g.x, g.y, g.x, g.bottom(), 1.0, Color::rgb(0x262c34));
    c.line(g.x, g.bottom(), g.right(), g.y, 1.0, Color::rgb(0x39414b));
    let mut pts = Vec::with_capacity(33);
    for i in 0..33 {
        let t = i as f32 / 32.0;
        let db = -60.0 + t * 60.0;
        let out = if db > threshold {
            threshold + (db - threshold) / ratio
        } else {
            db
        };
        pts.push((
            g.x + t * g.w,
            g.bottom() - ((out + 60.0) / 60.0).clamp(0.0, 1.0) * g.h,
        ));
    }
    c.polyline(&pts, 1.8, accent);

    section(
        c,
        Rect::new(30.0, 224.0, 450.0, 164.0),
        "COMPRESSOR",
        accent,
    );
    section(c, Rect::new(492.0, 224.0, 198.0, 164.0), "OUTPUT", accent);
}

fn paint_reverb(c: &mut Canvas, v: &[(f32, String)], accent: Color) {
    let r = Rect::new(30.0, 106.0, 660.0, 108.0);
    frame(c, r, accent);
    disp_text(c, r, "REVERB SPACE");
    let cx = r.x + r.w * 0.5;
    let base = r.bottom() - 14.0;
    for k in 0..6 {
        let radius = 18.0 + k as f32 * 17.0;
        let a = (1.0 - v[1].0 * 0.35) * (1.0 - k as f32 * 0.12);
        c.arc(
            cx,
            base,
            radius,
            std::f32::consts::PI,
            std::f32::consts::PI,
            (1.6 + v[0].0 * 1.6).max(1.0),
            accent.with_alpha((40.0 + a * 150.0).clamp(20.0, 220.0) as u8),
        );
    }
    let width = v[3].0;
    for k in 0..7 {
        let t = k as f32 / 6.0;
        let x = cx + (t - 0.5) * r.w * (0.32 + width * 0.5);
        let y = base - 26.0 - (t * 5.0).sin().abs() * 34.0;
        c.fill_circle(x, y, 1.6 + v[2].0 * 2.2, accent.with_alpha(120));
    }
    let damping = 400.0 * 40.0f32.powf(1.0 - v[2].0);
    c.text_right(
        SMALL,
        r.right() - 10.0,
        r.y + 6.0,
        accent,
        &format!("DAMP {damping:.0} Hz"),
    );

    section(c, Rect::new(30.0, 224.0, 352.0, 164.0), "SPACE", accent);
    section(
        c,
        Rect::new(392.0, 224.0, 180.0, 164.0),
        "PRE-DELAY / MOD",
        accent,
    );
    section(c, Rect::new(584.0, 224.0, 106.0, 164.0), "MIX", accent);
}
