// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Native editor for Mango BitInvader, arranged after the LMMS BitInvader panel: a large
//! waveform graph, a sample-length knob, seven small shape buttons and two LED toggles.

use std::any::Any;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use nih_plug::prelude::*;
use os_plugkit::gui::{self, Input};
use os_plugkit::vals::Vals;
use os_ui::{Canvas, Color, Font, Rect};

use crate::BitParams;
use crate::engine::{TABLE, Wave, make_table};

pub const W: u32 = 660;
pub const H: u32 = 420;

const BG: Color = Color::rgb(0x0b0e12);
const METAL: Color = Color::rgb(0x232b35);
const METAL_LIGHT: Color = Color::rgb(0x2b3540);
const METAL_DARK: Color = Color::rgb(0x181e27);
const METAL_EDGE: Color = Color::rgb(0x3d4957);
const INSET: Color = Color::rgb(0x080b0f);
const GRID: Color = Color::rgb(0x1b242d);
const GRID_MID: Color = Color::rgb(0x2b3844);
const TRACE: Color = Color::rgb(0xece6d4);
const TEXT: Color = Color::rgb(0xd8dee6);
const DIM: Color = Color::rgb(0x8793a2);
const LABEL: Color = Color::rgb(0xbac5d1);
const AMBER: Color = Color::rgb(0xd68a36);
const AMBER_DARK: Color = Color::rgb(0x8a531f);
const AMBER_LIGHT: Color = Color::rgb(0xffcf8b);
const PINK: Color = Color::rgb(0xff91d2);
const PINK_DARK: Color = Color::rgb(0x762753);
const PAD: Color = Color::rgb(0x2b333e);
const PAD_ON: Color = Color::rgb(0x4b3720);
const PAD_OFF: Color = Color::rgb(0x212831);
const LED_YELLOW: Color = Color::rgb(0xffcf5c);
const LED_GREEN: Color = Color::rgb(0x8add72);

const F_TITLE: Font = Font::new(26).bold();
const F_SUBTITLE: Font = Font::new(11);
const F_LABEL: Font = Font::new(11).bold();
const F_TINY: Font = Font::new(9);
const F_VALUE: Font = Font::new(10);

const GRAPH_BEZEL: Rect = Rect::new(34.0, 76.0, 592.0, 204.0);
const GRAPH: Rect = Rect::new(40.0, 82.0, 580.0, 192.0);
const LEN_CX: f32 = 92.0;
const LEN_CY: f32 = 342.0;
const LEN_R: f32 = 28.0;
const LEN_HIT: Rect = Rect::new(
    LEN_CX - LEN_R - 8.0,
    LEN_CY - LEN_R - 8.0,
    (LEN_R + 8.0) * 2.0,
    (LEN_R + 8.0) * 2.0,
);
const WAVE_X: f32 = 190.0;
const WAVE_Y: f32 = 306.0;
const WAVE_W: f32 = 48.0;
const WAVE_H: f32 = 44.0;
const WAVE_GAP: f32 = 8.0;
const INTERP_RECT: Rect = Rect::new(190.0, 374.0, 172.0, 22.0);
const NORMALIZE_RECT: Rect = Rect::new(380.0, 374.0, 172.0, 22.0);
const WAVE_NAMES: [&str; 7] = ["SINE", "TRI", "SAW", "SQUARE", "NOISE", "USER", "SMOOTH"];
const INVADER: [&str; 8] = [
    "00100000100",
    "00010001000",
    "00111111100",
    "01101110110",
    "11111111111",
    "10111111101",
    "10100000101",
    "00011011000",
];

pub struct BitEditor {
    params: Arc<BitParams>,
    scale: AtomicU32,
    slot: gui::Slot,
}

impl BitEditor {
    pub fn new(params: Arc<BitParams>) -> Self {
        Self {
            params,
            scale: AtomicU32::new(1.0f32.to_bits()),
            slot: Default::default(),
        }
    }
}

impl Editor for BitEditor {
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
                dragging: false,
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
    params: Arc<BitParams>,
    context: Arc<dyn GuiContext>,
    vals: Option<Vals>,
    dragging: bool,
    dirty: bool,
}

impl Window {
    fn run(mut self) {
        while let Some(input) = self.window.next() {
            match input {
                Input::Expose | Input::Tick => self.dirty = true,
                Input::Down { x, y, .. } => self.down(x / self.scale, y / self.scale),
                Input::Move { y, .. } => self.moved(y / self.scale),
                Input::Up { .. } => {
                    if self.dragging {
                        self.dragging = false;
                        if let Some(v) = &mut self.vals {
                            v.end("len");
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

    fn down(&mut self, x: f32, y: f32) {
        for (i, _) in WAVE_NAMES.iter().enumerate() {
            if wave_rect(i).contains(x, y) {
                if i < WAVE_NAMES.len() - 1 {
                    self.vals().edit_plain("wave", i as f32);
                    self.dirty = true;
                }
                return;
            }
        }
        if LEN_HIT.contains(x, y) {
            self.dragging = true;
            self.vals().begin("len");
            self.set_length(y);
            self.dirty = true;
            return;
        }
        if INTERP_RECT.contains(x, y) {
            let on = self.params.interp.value();
            self.toggle("interp", on);
            return;
        }
        if NORMALIZE_RECT.contains(x, y) {
            let on = self.params.normalize.value();
            self.toggle("norm", on);
        }
    }

    fn toggle(&mut self, id: &str, on: bool) {
        self.vals().edit_plain(id, if on { 0.0 } else { 1.0 });
        self.dirty = true;
    }

    fn moved(&mut self, y: f32) {
        if self.dragging {
            self.set_length(y);
            self.dirty = true;
        }
    }

    fn set_length(&mut self, y: f32) {
        let n = ((LEN_CY + LEN_R - y) / (LEN_R * 2.0)).clamp(0.0, 1.0);
        let v = 4.0 + n * (TABLE as f32 - 4.0);
        let norm = self.vals().plain_to_norm("len", v);
        self.vals().set("len", norm);
    }

    fn paint(&mut self) {
        self.dirty = false;
        let wave = self.params.wave.value();
        let length = self.vals().plain("len").round().clamp(4.0, TABLE as f32) as usize;
        let interp = self.params.interp.value();
        let normalize = self.params.normalize.value();
        let table = make_table(Wave::from_i32(wave), length, normalize);
        let c = &mut self.canvas;
        c.begin_frame(None);
        c.clear(BG);
        paint_panel(c);
        paint_header(c);
        paint_graph(c, &table, length);
        paint_length(c, length);
        paint_waves(c, wave);
        paint_led(c, INTERP_RECT, interp, LED_YELLOW, "INTERPOLATION");
        paint_led(c, NORMALIZE_RECT, normalize, LED_GREEN, "NORMALIZE");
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
    Rect::new(
        WAVE_X + i as f32 * (WAVE_W + WAVE_GAP),
        WAVE_Y,
        WAVE_W,
        WAVE_H,
    )
}

fn paint_panel(c: &mut Canvas) {
    c.fill_rrect(
        Rect::new(6.0, 6.0, W as f32 - 12.0, H as f32 - 12.0),
        12.0,
        Color::rgb(0x11161d),
    );
    c.fill_rrect(
        Rect::new(10.0, 10.0, W as f32 - 20.0, H as f32 - 20.0),
        10.0,
        METAL,
    );
    c.stroke_rrect(
        Rect::new(10.0, 10.0, W as f32 - 20.0, H as f32 - 20.0),
        10.0,
        1.0,
        METAL_EDGE,
    );
    for i in 0..26 {
        let y = 18.0 + i as f32 * 15.0;
        c.line(
            16.0,
            y,
            W as f32 - 16.0,
            y,
            1.0,
            Color::rgb(0xffffff).with_alpha(6),
        );
        c.line(
            16.0,
            y + 2.0,
            W as f32 - 16.0,
            y + 2.0,
            1.0,
            Color::rgb(0x000000).with_alpha(12),
        );
    }
    c.fill_rrect(
        Rect::new(14.0, 14.0, W as f32 - 28.0, 52.0),
        8.0,
        METAL_LIGHT,
    );
    c.line(
        18.0,
        68.0,
        W as f32 - 18.0,
        68.0,
        1.0,
        METAL_EDGE.with_alpha(180),
    );
    c.line(
        32.0,
        290.0,
        W as f32 - 32.0,
        290.0,
        1.0,
        METAL_EDGE.with_alpha(140),
    );
    for (x, y) in [(24.0, 24.0), (636.0, 24.0), (24.0, 396.0), (636.0, 396.0)] {
        c.fill_rrect(
            Rect::new(x - 4.0, y - 4.0, 8.0, 8.0),
            4.0,
            Color::rgb(0x394350),
        );
        c.stroke_rrect(
            Rect::new(x - 4.0, y - 4.0, 8.0, 8.0),
            4.0,
            1.0,
            Color::rgb(0x11161c),
        );
        c.line(x - 2.0, y, x + 2.0, y, 1.0, Color::rgb(0x1b222b));
    }
}

fn paint_header(c: &mut Canvas) {
    for (row, line) in INVADER.iter().enumerate() {
        for (col, bit) in line.chars().enumerate() {
            if bit == '1' {
                c.fill_rrect(
                    Rect::new(34.0 + col as f32 * 3.0, 26.0 + row as f32 * 3.0, 3.0, 3.0),
                    0.5,
                    PINK,
                );
            }
        }
    }
    c.text(F_TITLE, 78.0, 20.0, PINK_DARK, "BitInvader");
    let bit_w = c.text_width(F_TITLE, "Bit");
    c.text(F_TITLE, 77.0, 18.0, PINK, "Bit");
    c.text(F_TITLE, 77.0 + bit_w, 18.0, TEXT, "Invader");
    c.text(F_SUBTITLE, 80.0, 50.0, DIM, "wavetable instrument");
    let tag = Rect::new(566.0, 18.0, 66.0, 20.0);
    c.fill_rrect(tag, 10.0, METAL_DARK);
    c.stroke_rrect(tag, 10.0, 1.0, METAL_EDGE);
    centered(c, F_TINY, tag, AMBER, "LMMS");
}

fn paint_graph(c: &mut Canvas, table: &[f32; TABLE], length: usize) {
    c.fill_rrect(GRAPH_BEZEL, 8.0, METAL_DARK);
    c.stroke_rrect(GRAPH_BEZEL, 8.0, 1.0, METAL_EDGE);
    c.fill_rrect(GRAPH, 5.0, INSET);
    c.stroke_rrect(GRAPH, 5.0, 1.0, Color::rgb(0x2c3742));
    for i in 1..8 {
        let x = GRAPH.x + GRAPH.w * i as f32 / 8.0;
        c.line(x, GRAPH.y + 6.0, x, GRAPH.bottom() - 6.0, 1.0, GRID);
    }
    for i in 1..4 {
        let y = GRAPH.y + GRAPH.h * i as f32 / 4.0;
        c.line(GRAPH.x + 6.0, y, GRAPH.right() - 6.0, y, 1.0, GRID);
    }
    c.line(
        GRAPH.x + 8.0,
        GRAPH.cy(),
        GRAPH.right() - 8.0,
        GRAPH.cy(),
        1.0,
        GRID_MID,
    );
    let n = length.clamp(4, TABLE);
    let x_at = |i: usize| GRAPH.x + i as f32 / (n - 1) as f32 * GRAPH.w;
    let y_at = |v: f32| GRAPH.cy() - v * GRAPH.h * 0.43;
    for i in 1..n {
        c.line(
            x_at(i - 1),
            y_at(table[i - 1]),
            x_at(i),
            y_at(table[i]),
            3.0,
            AMBER.with_alpha(60),
        );
    }
    for i in 1..n {
        c.line(
            x_at(i - 1),
            y_at(table[i - 1]),
            x_at(i),
            y_at(table[i]),
            1.5,
            TRACE,
        );
    }
    let label = "200 POINT TABLE";
    let tw = c.text_width(F_TINY, label);
    c.text(
        F_TINY,
        GRAPH.right() - tw - 10.0,
        GRAPH.y + 8.0,
        Color::rgb(0x6f7b88),
        label,
    );
}

fn paint_length(c: &mut Canvas, length: usize) {
    centered_w(c, F_LABEL, 32.0, 120.0, 292.0, LABEL, "SAMPLE LENGTH");
    draw_knob(c, LEN_CX, LEN_CY, LEN_R, knob_norm(length));
    centered_w(
        c,
        F_VALUE,
        28.0,
        128.0,
        384.0,
        AMBER_LIGHT,
        &format!("{length} / {TABLE}"),
    );
}

fn paint_waves(c: &mut Canvas, wave: i32) {
    for (i, name) in WAVE_NAMES.iter().enumerate() {
        let r = wave_rect(i);
        let active = i < WAVE_NAMES.len() - 1 && i as i32 == wave;
        let disabled = i == WAVE_NAMES.len() - 1;
        let fill = if active {
            PAD_ON
        } else if disabled {
            PAD_OFF
        } else {
            PAD
        };
        c.fill_rrect(r, 6.0, fill);
        c.stroke_rrect(
            r,
            6.0,
            1.0,
            if active { AMBER } else { Color::rgb(0x46515e) },
        );
        c.line(
            r.x + 8.0,
            r.y + 1.5,
            r.right() - 8.0,
            r.y + 1.5,
            1.0,
            Color::rgb(0xffffff).with_alpha(14),
        );
        let icon = Rect::new(r.x + 9.0, r.y + 8.0, r.w - 18.0, r.h - 16.0);
        let color = if active {
            AMBER_LIGHT
        } else if disabled {
            Color::rgb(0x4a5360)
        } else {
            Color::rgb(0xaab5c1)
        };
        draw_wave_icon(c, i, icon, color, 1.4);
        if active {
            c.fill_rrect(
                Rect::new(r.right() - 8.0, r.y + 5.0, 3.0, 3.0),
                1.5,
                AMBER_LIGHT,
            );
        }
        centered_w(
            c,
            F_TINY,
            r.x,
            r.w,
            r.bottom() + 4.0,
            if active { AMBER_LIGHT } else { DIM },
            name,
        );
    }
}

fn paint_led(c: &mut Canvas, r: Rect, on: bool, color: Color, label: &str) {
    let cx = r.x + 7.0;
    let cy = r.cy();
    c.fill_rrect(
        Rect::new(cx - 5.5, cy - 5.5, 11.0, 11.0),
        5.5,
        Color::rgb(0x0c1015),
    );
    c.fill_rrect(
        Rect::new(cx - 3.5, cy - 3.5, 7.0, 7.0),
        3.5,
        if on { color } else { Color::rgb(0x303945) },
    );
    if on {
        c.fill_rrect(
            Rect::new(cx - 1.5, cy - 1.5, 2.0, 2.0),
            1.0,
            color.mix(Color::rgb(0xffffff), 0.55),
        );
    }
    c.text(
        F_LABEL,
        r.x + 18.0,
        cy - 7.0,
        if on { TEXT } else { DIM },
        label,
    );
}

fn draw_knob(c: &mut Canvas, cx: f32, cy: f32, r: f32, n: f32) {
    let start = std::f32::consts::PI * 0.75;
    let sweep = std::f32::consts::PI * 1.5;
    let circle = |rr: f32| Rect::new(cx - rr, cy - rr, rr * 2.0, rr * 2.0);
    c.fill_rrect(circle(r + 2.0), r + 2.0, Color::rgb(0x11161d));
    c.stroke_rrect(circle(r + 2.0), r + 2.0, 1.0, METAL_EDGE);
    for i in 0..=10 {
        let a = start + sweep * i as f32 / 10.0;
        let (s, co) = a.sin_cos();
        c.line(
            cx + co * (r + 3.0),
            cy + s * (r + 3.0),
            cx + co * (r + 5.0),
            cy + s * (r + 5.0),
            1.0,
            Color::rgb(0x687585),
        );
    }
    c.arc(cx, cy, r + 7.0, start, sweep, 2.5, Color::rgb(0x0b0f14));
    if n > 0.001 {
        c.arc(cx, cy, r + 7.0, start, sweep * n, 2.5, AMBER);
    }
    c.fill_rrect(circle(r), r, AMBER_DARK);
    c.fill_rrect(circle(r - 3.0), r - 3.0, AMBER);
    c.fill_rrect(circle(r - 8.0), r - 8.0, AMBER.mix(AMBER_LIGHT, 0.18));
    c.arc(
        cx,
        cy,
        r - 6.0,
        std::f32::consts::PI * 1.15,
        std::f32::consts::PI * 0.65,
        1.5,
        AMBER_LIGHT.with_alpha(150),
    );
    let a = std::f32::consts::PI * (0.75 + 1.5 * n);
    let (s, co) = a.sin_cos();
    c.line(
        cx + co * 7.0,
        cy + s * 7.0,
        cx + co * (r - 5.0),
        cy + s * (r - 5.0),
        3.0,
        Color::rgb(0x24170a),
    );
    c.fill_rrect(
        Rect::new(cx - 4.0, cy - 4.0, 8.0, 8.0),
        4.0,
        AMBER_LIGHT.with_alpha(210),
    );
}

fn knob_norm(length: usize) -> f32 {
    (length as f32 - 4.0) / (TABLE as f32 - 4.0)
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
        0 => {
            let mut pts = [(0.0f32, 0.0f32); 14];
            for (i, p) in pts.iter_mut().enumerate() {
                let u = i as f32 / 13.0;
                *p = (u, (u * std::f32::consts::TAU).sin());
            }
            plot(c, r, &pts, width, color);
        }
        1 => plot(
            c,
            r,
            &[(0.0, 0.0), (0.25, 1.0), (0.75, -1.0), (1.0, 0.0)],
            width,
            color,
        ),
        2 => plot(
            c,
            r,
            &[(0.0, -1.0), (0.94, 1.0), (0.94, -1.0), (1.0, -1.0)],
            width,
            color,
        ),
        3 => plot(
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
        4 => plot(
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
        5 => plot(
            c,
            r,
            &[
                (0.0, 0.0),
                (0.12, 0.6),
                (0.2, 0.2),
                (0.35, -0.8),
                (0.5, -0.4),
                (0.62, 0.9),
                (0.78, 0.3),
                (0.9, -0.5),
                (1.0, 0.0),
            ],
            width,
            color,
        ),
        _ => plot(
            c,
            r,
            &[
                (0.0, 0.0),
                (0.12, 0.55),
                (0.25, 0.85),
                (0.4, 0.7),
                (0.5, 0.0),
                (0.6, -0.7),
                (0.75, -0.85),
                (0.88, -0.55),
                (1.0, 0.0),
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
