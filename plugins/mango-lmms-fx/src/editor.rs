// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Native LMMS-style effect rack editor: a dark metal module list on the left and one effect's
//! own controls in the main panel. All DSP and parameter mapping live in `lib.rs`/`dsp.rs`.

use std::any::Any;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use nih_plug::prelude::*;
use os_plugkit::gui::{self, Button, Input};
use os_plugkit::vals::Vals;
use os_ui::{Canvas, Color, Font, Rect};

use crate::LmmsFxParams;
use crate::dsp::{MODE_NAMES, MODES};

pub const W: u32 = 720;
pub const H: u32 = 430;

const BG: Color = Color::rgb(0x0f1319);
const METAL_TOP: Color = Color::rgb(0x2d3540);
const METAL_BOT: Color = Color::rgb(0x1b2129);
const PANEL_TOP: Color = Color::rgb(0x333b46);
const PANEL_BOT: Color = Color::rgb(0x20262e);
const EDGE: Color = Color::rgb(0x4d5866);
const TEXT: Color = Color::rgb(0xd8dee6);
const DIM: Color = Color::rgb(0x8792a0);
const AMBER: Color = Color::rgb(0xe3a04a);
const AMBER_HI: Color = Color::rgb(0xffc46b);
const AMBER_DIM: Color = Color::rgb(0x7b5b2e);
const DISPLAY_TOP: Color = Color::rgb(0x0d1218);
const DISPLAY_BOT: Color = Color::rgb(0x06080b);
const LED_OFF: Color = Color::rgb(0x39332a);
const BLUE: Color = Color::rgb(0x5d93cf);
const RED: Color = Color::rgb(0xc96a58);
const GREEN: Color = Color::rgb(0x66b58b);

const LABEL: Font = Font::new(10).bold();
const SMALL: Font = Font::new(9);
const TITLE: Font = Font::new(18).bold();
const VALUE: Font = Font::new(9);

const IDS: [&str; 8] = ["p1", "p2", "p3", "p4", "p5", "p6", "p7", "p8"];
const LABELS: [[&str; 8]; MODES] = [
    ["LL", "LR", "RL", "RR", "MIX", "", "", ""],
    ["AMOUNT", "FREQ", "RESO", "FEED", "DC", "MIX", "", ""],
    ["SHIFT", "MIX", "", "", "", "", "", ""],
    ["VOL", "PAN", "LEFT", "RIGHT", "MIX", "", "", ""],
    ["BOOST", "FREQ", "MIX", "", "", "", "", ""],
    ["DRIVE", "SLEW", "MIX", "", "", "", "", ""],
    ["LOW", "MID", "HIGH", "LOW HZ", "HIGH HZ", "MIX", "", ""],
    ["TIME", "FEEDBACK", "MIX", "SPACING", "TONE", "", "", ""],
    [
        "THRESH", "RATIO", "UPWARD", "ATTACK", "RELEASE", "MIX", "SPLIT LO", "SPLIT HI",
    ],
];

const SUBTITLES: [&str; MODES] = [
    "4-CHANNEL MATRIX MIXER",
    "ALL-PASS DISPERSION FILTER",
    "SINGLE-SIDEBAND FREQUENCY SHIFT",
    "STEREO LEVEL AND PAN",
    "LOW-FREQUENCY SHELF BOOST",
    "SLEW-RATE DISTORTION",
    "3-BAND CROSSOVER EQUALIZER",
    "MULTI-TAP DELAY",
    "3-BAND UPWARD / DOWNWARD",
];

// Two-line faceplate names for the fixed-effect editor (left identity plate).
const TITLE_LINES: [[&str; 2]; MODES] = [
    ["STEREO", "MATRIX"],
    ["DISPERSION", ""],
    ["FREQUENCY", "SHIFTER"],
    ["AMPLIFIER", ""],
    ["BASS", "BOOSTER"],
    ["SLEW", "DISTORTION"],
    ["CROSSOVER", "EQ"],
    ["MULTITAP", "ECHO"],
    ["MULTIBAND", "UP"],
];

const CATEGORIES: [&str; MODES] = [
    "MATRIX ROUTING",
    "ALL-PASS FILTER",
    "FREQUENCY DOMAIN",
    "LEVEL AND PAN",
    "LOW-FREQ SHELF",
    "SLEW SHAPER",
    "3-BAND X-OVER",
    "TAP DELAY",
    "MULTIBAND DYN",
];

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Knob,
    Fader,
    Led,
}

#[derive(Clone, Copy)]
struct Pos {
    x: f32,
    y: f32,
    r: f32,
    kind: Kind,
}

const fn k(x: f32, y: f32, r: f32) -> Pos {
    Pos {
        x,
        y,
        r,
        kind: Kind::Knob,
    }
}

const fn f(x: f32, y: f32, half: f32) -> Pos {
    Pos {
        x,
        y,
        r: half,
        kind: Kind::Fader,
    }
}

const fn led(x: f32, y: f32, r: f32) -> Pos {
    Pos {
        x,
        y,
        r,
        kind: Kind::Led,
    }
}

// One layout per effect family. The first knobs follow the native LMMS window's grouping;
// the remaining small trims keep every parameter reachable in every mode.
const LAYOUTS: [[Pos; 8]; MODES] = [
    [
        k(280.0, 304.0, 26.0),
        k(380.0, 304.0, 26.0),
        k(480.0, 304.0, 26.0),
        k(580.0, 304.0, 26.0),
        k(655.0, 190.0, 20.0),
        k(646.0, 362.0, 9.0),
        k(670.0, 362.0, 9.0),
        k(658.0, 386.0, 9.0),
    ],
    [
        k(252.0, 300.0, 20.0),
        k(356.0, 300.0, 28.0),
        k(458.0, 300.0, 28.0),
        k(560.0, 300.0, 28.0),
        led(626.0, 300.0, 15.0),
        k(668.0, 300.0, 18.0),
        k(646.0, 382.0, 8.0),
        k(674.0, 382.0, 8.0),
    ],
    [
        k(330.0, 318.0, 44.0),
        k(500.0, 318.0, 40.0),
        k(480.0, 388.0, 9.0),
        k(520.0, 388.0, 9.0),
        k(560.0, 388.0, 9.0),
        k(600.0, 388.0, 9.0),
        k(640.0, 388.0, 9.0),
        k(680.0, 388.0, 9.0),
    ],
    [
        k(300.0, 264.0, 28.0),
        k(450.0, 264.0, 28.0),
        k(300.0, 358.0, 22.0),
        k(450.0, 358.0, 22.0),
        k(620.0, 264.0, 20.0),
        k(612.0, 352.0, 8.0),
        k(638.0, 352.0, 8.0),
        k(625.0, 376.0, 8.0),
    ],
    [
        k(310.0, 318.0, 34.0),
        k(460.0, 318.0, 34.0),
        k(600.0, 318.0, 28.0),
        k(390.0, 388.0, 8.0),
        k(430.0, 388.0, 8.0),
        k(470.0, 388.0, 8.0),
        k(510.0, 388.0, 8.0),
        k(550.0, 388.0, 8.0),
    ],
    [
        k(320.0, 318.0, 34.0),
        k(470.0, 318.0, 34.0),
        k(610.0, 318.0, 28.0),
        k(400.0, 388.0, 8.0),
        k(440.0, 388.0, 8.0),
        k(480.0, 388.0, 8.0),
        k(520.0, 388.0, 8.0),
        k(560.0, 388.0, 8.0),
    ],
    [
        f(270.0, 318.0, 62.0),
        f(350.0, 318.0, 62.0),
        f(430.0, 318.0, 62.0),
        k(540.0, 314.0, 24.0),
        k(625.0, 314.0, 24.0),
        k(670.0, 314.0, 14.0),
        k(540.0, 384.0, 8.0),
        k(568.0, 384.0, 8.0),
    ],
    [
        k(255.0, 310.0, 26.0),
        k(350.0, 310.0, 26.0),
        k(445.0, 310.0, 26.0),
        k(540.0, 310.0, 26.0),
        k(635.0, 310.0, 26.0),
        k(620.0, 384.0, 8.0),
        k(648.0, 384.0, 8.0),
        k(676.0, 384.0, 8.0),
    ],
    [
        k(270.0, 264.0, 24.0),
        k(370.0, 264.0, 24.0),
        k(470.0, 264.0, 24.0),
        k(270.0, 356.0, 22.0),
        k(370.0, 356.0, 22.0),
        k(650.0, 264.0, 22.0),
        k(470.0, 356.0, 22.0),
        k(570.0, 356.0, 22.0),
    ],
];

pub struct LmmsFxEditor {
    params: Arc<LmmsFxParams>,
    mode: usize,
    scale: AtomicU32,
    slot: gui::Slot,
}

impl LmmsFxEditor {
    /// Fixed-mode constructor for the nine single-effect wrappers.
    pub fn with_mode(params: Arc<LmmsFxParams>, mode: usize) -> Self {
        Self {
            params,
            mode: mode.min(MODES - 1),
            scale: AtomicU32::new(1.0f32.to_bits()),
            slot: Default::default(),
        }
    }
}

impl Editor for LmmsFxEditor {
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
        let mode = self.mode;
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
                mode,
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
    params: Arc<LmmsFxParams>,
    mode: usize,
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
                    self.down(x / self.scale, y / self.scale, btn == Button::Right)
                }
                Input::Move { y, .. } => self.moved(y / self.scale),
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
        let mode = self.mode;
        for (i, pos) in LAYOUTS[mode].iter().enumerate() {
            // Empty slots are the plate's SPARE positions, not controls.
            if LABELS[mode][i].is_empty() {
                continue;
            }
            let hit = match pos.kind {
                Kind::Fader => {
                    Rect::new(pos.x - 18.0, pos.y - pos.r - 5.0, 36.0, pos.r * 2.0 + 10.0)
                        .contains(x, y)
                }
                Kind::Led => Rect::new(
                    pos.x - pos.r - 5.0,
                    pos.y - pos.r - 5.0,
                    (pos.r + 5.0) * 2.0,
                    (pos.r + 5.0) * 2.0,
                )
                .contains(x, y),
                Kind::Knob => {
                    let (dx, dy) = (x - pos.x, y - pos.y);
                    dx * dx + dy * dy <= (pos.r + 7.0) * (pos.r + 7.0)
                }
            };
            if !hit {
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
                let n = if pos.kind == Kind::Led {
                    if v.norm(id) > 0.5 { 0.0 } else { 1.0 }
                } else {
                    knob_norm(y, pos.y, pos.r)
                };
                v.set(id, n);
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

    fn moved(&mut self, y: f32) {
        if let Some(drag) = self.dragging {
            if let Some(v) = &mut self.vals {
                v.set(drag.id, knob_norm(y, drag.cy, drag.r));
            }
            self.dirty = true;
        }
    }

    fn paint(&mut self) {
        self.dirty = false;
        let mode = self.mode;
        let mut readouts: Vec<(f32, String)> = Vec::with_capacity(8);
        for id in IDS {
            let v = self.vals();
            readouts.push((v.norm(id), v.text(id)));
        }
        let c = &mut self.canvas;
        c.begin_frame(None);
        c.clear(BG);
        paint_chrome(c, mode);
        paint_display(c, mode, &readouts);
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
/// same row. The previous fixed 140 px width made dense rows draw one label over another.
fn label_width(mode: usize, i: usize) -> f32 {
    let p = LAYOUTS[mode][i];
    let mut nearest = 140.0f32;
    for (j, q) in LAYOUTS[mode].iter().enumerate() {
        if j == i || (q.y - p.y).abs() > 40.0 {
            continue;
        }
        nearest = nearest.min((q.x - p.x).abs() - 8.0);
    }
    nearest.clamp(48.0, 140.0)
}

fn paint_chrome(c: &mut Canvas, mode: usize) {
    c.fill_rect_gradient(
        Rect::new(0.0, 0.0, W as f32, H as f32),
        Color::rgb(0x161b22),
        Color::rgb(0x0b0e13),
        0.0,
    );
    c.fill_rect_gradient(
        Rect::new(8.0, 8.0, W as f32 - 16.0, H as f32 - 16.0),
        Color::rgb(0x252c35),
        Color::rgb(0x171c23),
        6.0,
    );
    c.stroke_rrect(
        Rect::new(8.0, 8.0, W as f32 - 16.0, H as f32 - 16.0),
        6.0,
        1.0,
        EDGE,
    );

    let header = Rect::new(16.0, 12.0, W as f32 - 32.0, 44.0);
    c.fill_rect_gradient(header, PANEL_TOP, PANEL_BOT, 4.0);
    c.stroke_rrect(header, 4.0, 1.0, EDGE);
    c.line(
        18.0,
        15.0,
        header.right() - 2.0,
        15.0,
        1.0,
        Color::rgb(0x4a5563),
    );
    screw(c, 27.0, 22.0);
    screw(c, 27.0, 46.0);

    let badge = Rect::new(36.0, 20.0, 48.0, 27.0);
    c.fill_rect_gradient(badge, Color::rgb(0x221f18), Color::rgb(0x12141a), 2.0);
    c.stroke_rrect(badge, 2.0, 1.0, AMBER_DIM);
    c.text_center(Font::new(11).bold(), badge, AMBER_HI, "LMMS");
    c.text(Font::new(15).bold(), 96.0, 18.0, TEXT, MODE_NAMES[mode]);
    c.text(SMALL, 96.0, 37.0, DIM, CATEGORIES[mode]);
    c.text_right(
        SMALL,
        header.right() - 16.0,
        29.0,
        DIM,
        &format!("FX {:02} / {:02}", mode + 1, MODES),
    );
    screw(c, header.right() - 18.0, 22.0);
    screw(c, header.right() - 18.0, 46.0);

    let rack = Rect::new(16.0, 64.0, 170.0, 350.0);
    c.fill_rect_gradient(rack, METAL_TOP, METAL_BOT, 4.0);
    c.stroke_rrect(rack, 4.0, 1.0, EDGE);
    c.text(SMALL, 26.0, 70.0, DIM, "LMMS MODULE");
    let id_plate = Rect::new(126.0, 68.0, 50.0, 19.0);
    c.fill_rect_gradient(id_plate, DISPLAY_TOP, DISPLAY_BOT, 2.0);
    c.stroke_rrect(id_plate, 2.0, 1.0, Color::rgb(0x3c4653));
    c.text_center(VALUE, id_plate, AMBER, &format!("FX {:02}", mode + 1));

    c.text(
        Font::new(19).bold(),
        26.0,
        94.0,
        AMBER_HI,
        TITLE_LINES[mode][0],
    );
    if !TITLE_LINES[mode][1].is_empty() {
        c.text(
            Font::new(19).bold(),
            26.0,
            119.0,
            AMBER_HI,
            TITLE_LINES[mode][1],
        );
    }
    c.text(SMALL, 26.0, 153.0, DIM, "TYPE");
    c.text(Font::new(10).bold(), 26.0, 164.0, TEXT, CATEGORIES[mode]);
    c.line(26.0, 183.0, 176.0, 183.0, 1.0, Color::rgb(0x3b4551));
    c.text(SMALL, 26.0, 191.0, DIM, "PARAMETERS");

    for i in 0..8 {
        let col = i / 4;
        let row = i % 4;
        let x = 28.0 + col as f32 * 76.0;
        let y = 207.0 + row as f32 * 26.0;
        let label = LABELS[mode][i];
        if label.is_empty() {
            c.fill_circle(x + 3.0, y + 6.0, 2.2, LED_OFF);
            c.text(SMALL, x + 11.0, y, Color::rgb(0x5f6873), "SPARE");
        } else {
            c.fill_circle(x + 3.0, y + 6.0, 5.0, AMBER.with_alpha(26));
            c.fill_circle(x + 3.0, y + 6.0, 2.4, AMBER_HI);
            c.text(SMALL, x + 11.0, y, TEXT, label);
        }
    }

    c.line(26.0, 321.0, 176.0, 321.0, 1.0, Color::rgb(0x3b4551));
    c.text(SMALL, 26.0, 330.0, DIM, "NATIVE DSP MODULE");
    c.text(
        SMALL,
        26.0,
        344.0,
        Color::rgb(0x5f6873),
        "SINGLE EFFECT PANEL",
    );
    screw(c, 27.0, 407.0);
    screw(c, 175.0, 407.0);

    let main = Rect::new(194.0, 64.0, 510.0, 350.0);
    c.fill_rect_gradient(main, METAL_TOP, METAL_BOT, 4.0);
    c.stroke_rrect(main, 4.0, 1.0, EDGE);
    c.line(
        196.0,
        67.0,
        main.right() - 2.0,
        67.0,
        1.0,
        Color::rgb(0x4a5563),
    );

    c.text(TITLE, 208.0, 72.0, TEXT, MODE_NAMES[mode]);
    c.text(SMALL, 208.0, 96.0, DIM, SUBTITLES[mode]);
    let plate = Rect::new(620.0, 77.0, 72.0, 21.0);
    c.fill_rect_gradient(plate, DISPLAY_TOP, DISPLAY_BOT, 2.0);
    c.stroke_rrect(plate, 2.0, 1.0, Color::rgb(0x3c4653));
    c.text_center(VALUE, plate, AMBER, &format!("FX {:02}", mode + 1));
    c.line(206.0, 114.0, 692.0, 114.0, 1.0, Color::rgb(0x3b4551));
    c.line(206.0, 114.0, 286.0, 114.0, 2.0, AMBER_DIM);
    screw(c, 205.0, 404.0);
    screw(c, 693.0, 404.0);
}

fn paint_controls(c: &mut Canvas, mode: usize, readouts: &[(f32, String)]) {
    for (i, pos) in LAYOUTS[mode].iter().enumerate() {
        let label = LABELS[mode][i];
        if label.is_empty() {
            draw_spare(c, *pos, readouts[i].0);
            continue;
        }
        match pos.kind {
            Kind::Knob => draw_knob(c, pos.x, pos.y, pos.r, readouts[i].0, false),
            Kind::Fader => draw_fader(c, pos.x, pos.y, pos.r, readouts[i].0),
            Kind::Led => draw_led_control(c, pos.x, pos.y, pos.r, readouts[i].0),
        }
        let lw = label_width(mode, i);
        let lx = (pos.x - lw / 2.0).clamp(18.0, W as f32 - 18.0 - lw);
        let lr = Rect::new(lx, pos.y - pos.r - 16.0, lw, 12.0);
        c.text_center(LABEL, lr, Color::rgb(0xcbd3dc), label);
        let vw = lw.min(72.0);
        let vx = (pos.x - vw / 2.0).clamp(18.0, W as f32 - 18.0 - vw);
        let vr = Rect::new(vx, pos.y + pos.r + 5.0, vw, 14.0);
        c.fill_rect_gradient(vr, DISPLAY_TOP, DISPLAY_BOT, 2.0);
        c.stroke_rrect(vr, 2.0, 1.0, Color::rgb(0x333c47));
        c.text_center(VALUE, vr, AMBER, &readouts[i].1);
    }
}

fn draw_knob(c: &mut Canvas, cx: f32, cy: f32, r: f32, n: f32, spare: bool) {
    let accent = if spare { AMBER_DIM } else { AMBER };
    c.fill_circle(cx + 1.0, cy + 2.0, r + 5.0, Color::rgb(0x0b0e12));
    c.fill_circle(cx, cy, r + 5.0, Color::rgb(0x171c22));
    c.stroke_circle(cx, cy, r + 4.0, 1.0, Color::rgb(0x485361));
    c.fill_radial(
        Rect::new(cx - r, cy - r, r * 2.0, r * 2.0),
        if spare {
            Color::rgb(0x3a3226)
        } else {
            Color::rgb(0x73552e)
        },
        Color::rgb(0x15171b),
    );
    c.stroke_circle(cx, cy, r, 1.0, Color::rgb(0x242b33));
    let ticks = if spare { 5 } else { 10 };
    for i in 0..=ticks {
        let a = std::f32::consts::PI * (0.75 + 1.5 * i as f32 / ticks as f32);
        let (sin, cos) = a.sin_cos();
        let lit = i as f32 / ticks as f32 <= n;
        c.line(
            cx + cos * (r + 1.0),
            cy + sin * (r + 1.0),
            cx + cos * (r + 3.5),
            cy + sin * (r + 3.5),
            1.0,
            if lit { accent } else { Color::rgb(0x4a4a42) },
        );
    }
    c.arc(
        cx,
        cy,
        r + 5.0,
        std::f32::consts::PI * 0.75,
        std::f32::consts::PI * 1.5,
        1.5,
        Color::rgb(0x3c3a32),
    );
    if n > 0.002 {
        c.arc(
            cx,
            cy,
            r + 5.0,
            std::f32::consts::PI * 0.75,
            std::f32::consts::PI * 1.5 * n,
            2.6,
            if spare { AMBER_DIM } else { AMBER_HI },
        );
    }
    let a = std::f32::consts::PI * (0.75 + 1.5 * n);
    let (sin, cos) = a.sin_cos();
    c.line(
        cx + cos * (r * 0.32),
        cy + sin * (r * 0.32),
        cx + cos * (r * 0.82),
        cy + sin * (r * 0.82),
        (r * 0.08).max(1.5),
        if spare { AMBER_DIM } else { AMBER_HI },
    );
    c.fill_circle(cx, cy, (r * 0.16).max(1.5), Color::rgb(0x111419));
    c.stroke_circle(cx, cy, (r * 0.16).max(1.5), 1.0, accent);
}

fn draw_spare(c: &mut Canvas, pos: Pos, n: f32) {
    draw_knob(c, pos.x, pos.y, pos.r, n, true);
}

fn draw_fader(c: &mut Canvas, cx: f32, cy: f32, half: f32, n: f32) {
    let top = cy - half;
    let h = half * 2.0;
    c.fill_rrect(
        Rect::new(cx - 12.0, top - 2.0, 24.0, h + 4.0),
        3.0,
        Color::rgb(0x10151b),
    );
    c.fill_rect_gradient(
        Rect::new(cx - 9.0, top, 18.0, h),
        Color::rgb(0x080b0f),
        Color::rgb(0x171d24),
        2.0,
    );
    c.stroke_rrect(
        Rect::new(cx - 9.0, top, 18.0, h),
        2.0,
        1.0,
        Color::rgb(0x39434f),
    );
    let cap_y = cy + (1.0 - 2.0 * n) * half;
    if cap_y > top {
        c.fill_rect(
            Rect::new(cx - 7.0, top, 14.0, (cap_y - top).max(0.0)),
            AMBER.with_alpha(72),
        );
    }
    for i in 0..=8 {
        let y = top + h * i as f32 / 8.0;
        c.line(cx - 17.0, y, cx - 13.0, y, 1.0, Color::rgb(0x505b68));
    }
    c.line(cx, top, cx, cy + half, 1.0, Color::rgb(0x2b333d));
    c.fill_rrect(
        Rect::new(cx - 14.0, cap_y - 5.0, 28.0, 10.0),
        2.0,
        Color::rgb(0x3a4450),
    );
    c.stroke_rrect(
        Rect::new(cx - 14.0, cap_y - 5.0, 28.0, 10.0),
        2.0,
        1.0,
        Color::rgb(0x6a7685),
    );
    c.line(cx - 8.0, cap_y, cx + 8.0, cap_y, 2.0, AMBER_HI);
}

fn draw_led_control(c: &mut Canvas, cx: f32, cy: f32, r: f32, n: f32) {
    let plate = Rect::new(cx - r - 2.0, cy - r - 2.0, (r + 2.0) * 2.0, (r + 2.0) * 2.0);
    c.fill_rect_gradient(plate, Color::rgb(0x313945), Color::rgb(0x191f26), 3.0);
    c.stroke_rrect(plate, 3.0, 1.0, Color::rgb(0x4b5664));
    let on = n > 0.5;
    if on {
        c.fill_circle(cx, cy, r + 3.0, AMBER.with_alpha(36));
        c.fill_circle(cx, cy, r * 0.55, AMBER_HI);
    } else {
        c.fill_circle(cx, cy, r * 0.55, LED_OFF);
    }
    c.stroke_circle(
        cx,
        cy,
        r * 0.55,
        1.0,
        if on { AMBER_DIM } else { Color::rgb(0x403a31) },
    );
    c.line(
        cx - r,
        cy + r + 2.0,
        cx + r,
        cy + r + 2.0,
        1.0,
        Color::rgb(0x3e4854),
    );
}

fn paint_display(c: &mut Canvas, mode: usize, readouts: &[(f32, String)]) {
    match mode {
        0 => display_matrix(c, readouts),
        1 => display_dispersion(c, readouts),
        2 => display_shifter(c, readouts),
        3 => display_amplifier(c, readouts),
        4 => display_booster(c, readouts),
        5 => display_slew(c, readouts),
        6 => display_crossover(c, readouts),
        7 => display_echo(c, readouts),
        _ => display_multiband(c, readouts),
    }
}

fn frame(c: &mut Canvas, r: Rect) {
    c.fill_rrect(r, 3.0, Color::rgb(0x05070a));
    c.fill_rect_gradient(r.inset(1.0), DISPLAY_TOP, DISPLAY_BOT, 2.0);
    c.stroke_rrect(r, 3.0, 1.0, Color::rgb(0x3b4552));
    c.line(
        r.x + 2.0,
        r.y + 1.0,
        r.right() - 2.0,
        r.y + 1.0,
        1.0,
        Color::rgb(0x020305),
    );
}

fn screw(c: &mut Canvas, x: f32, y: f32) {
    c.fill_circle(x, y, 2.6, Color::rgb(0x161b21));
    c.stroke_circle(x, y, 2.6, 1.0, Color::rgb(0x4a5461));
    c.line(
        x - 1.6,
        y - 1.6,
        x + 1.6,
        y + 1.6,
        1.0,
        Color::rgb(0x6b7685),
    );
}

fn disp_text(c: &mut Canvas, r: Rect, s: &str) {
    c.text(SMALL, r.x + 9.0, r.y + 7.0, Color::rgb(0x7e8a99), s);
}

fn display_matrix(c: &mut Canvas, v: &[(f32, String)]) {
    let r = Rect::new(206.0, 118.0, 410.0, 130.0);
    frame(c, r);
    disp_text(c, r, "4-CHANNEL MATRIX");
    let in_l = (r.x + 30.0, r.y + 42.0);
    let in_r = (r.x + 30.0, r.y + 88.0);
    let out_l = (r.right() - 32.0, r.y + 42.0);
    let out_r = (r.right() - 32.0, r.y + 88.0);
    for (p, q, amt, color) in [
        (in_l, out_l, v[0].0, BLUE),
        (in_l, out_r, v[1].0, RED),
        (in_r, out_l, v[2].0, RED),
        (in_r, out_r, v[3].0, BLUE),
    ] {
        c.line(
            p.0,
            p.1,
            q.0,
            q.1,
            1.0 + amt * 3.0,
            color.with_alpha((45.0 + amt * 195.0) as u8),
        );
    }
    for (x, y, label, color) in [
        (in_l.0, in_l.1, "L", BLUE),
        (in_r.0, in_r.1, "R", RED),
        (out_l.0, out_l.1, "L", BLUE),
        (out_r.0, out_r.1, "R", RED),
    ] {
        c.fill_circle(x, y, 7.0, Color::rgb(0x11161c));
        c.stroke_circle(x, y, 7.0, 1.0, color);
        c.text_center(VALUE, Rect::new(x - 6.0, y - 5.0, 12.0, 10.0), color, label);
    }
    c.text_center(
        VALUE,
        Rect::new(r.x + 120.0, r.y + 54.0, 90.0, 12.0),
        Color::rgb(0x687483),
        "CROSS",
    );
    c.text_right(
        SMALL,
        r.right() - 10.0,
        r.bottom() - 15.0,
        AMBER,
        &format!("MIX {:>3.0}%", v[4].0 * 100.0),
    );
}

fn display_dispersion(c: &mut Canvas, v: &[(f32, String)]) {
    let r = Rect::new(206.0, 118.0, 486.0, 122.0);
    frame(c, r);
    disp_text(c, r, "ALL-PASS DISPERSION");
    let amount = (v[0].0 * 31.0).round() as usize;
    for i in 0..8 {
        let x = r.x + 22.0 + i as f32 * 23.0;
        let y = r.y + 48.0;
        let lit = i * 4 < amount;
        if i > 0 {
            c.line(
                x - 23.0,
                y,
                x,
                y,
                1.0,
                if lit { AMBER_DIM } else { Color::rgb(0x30363e) },
            );
        }
        c.fill_circle(x, y, 6.0, if lit { AMBER_HI } else { Color::rgb(0x21262d) });
        c.stroke_circle(
            x,
            y,
            6.0,
            1.0,
            if lit { AMBER } else { Color::rgb(0x46505b) },
        );
    }
    c.text(
        VALUE,
        r.x + 22.0,
        r.y + 66.0,
        Color::rgb(0x7d8998),
        &format!("STAGES {}", amount),
    );
    let curve = Rect::new(r.x + 238.0, r.y + 24.0, r.right() - r.x - 252.0, 74.0);
    c.line(
        curve.x,
        curve.bottom(),
        curve.right(),
        curve.bottom(),
        1.0,
        Color::rgb(0x2c333c),
    );
    c.line(
        curve.x,
        curve.y,
        curve.x,
        curve.bottom(),
        1.0,
        Color::rgb(0x2c333c),
    );
    let mut pts: Vec<(f32, f32)> = Vec::with_capacity(65);
    for i in 0..65 {
        let t = i as f32 / 64.0;
        let f = 0.12 + v[1].0 * 0.72;
        let d = (t - f) * 3.2;
        let q = 0.35 + v[2].0 * 3.5;
        let a = (1.0 / (1.0 + d * d * q)).powf(0.65);
        pts.push((
            curve.x + t * curve.w,
            curve.bottom() - a * (curve.h - 8.0) * (0.35 + v[3].0 * 0.65),
        ));
    }
    c.polyline(&pts, 2.0, AMBER);
    c.text_right(
        VALUE,
        r.right() - 10.0,
        r.bottom() - 15.0,
        Color::rgb(0x7d8998),
        "RESONANT",
    );
}

fn display_shifter(c: &mut Canvas, v: &[(f32, String)]) {
    let r = Rect::new(206.0, 118.0, 486.0, 128.0);
    frame(c, r);
    disp_text(c, r, "SINGLE SIDEBAND");
    let hz = (v[0].0 * 2.0 - 1.0) * 1000.0;
    c.text(
        Font::new(20).bold(),
        r.x + 14.0,
        r.y + 22.0,
        AMBER_HI,
        &format!("{hz:+.1} Hz"),
    );
    c.line(
        r.x + 14.0,
        r.bottom() - 20.0,
        r.right() - 14.0,
        r.bottom() - 20.0,
        1.0,
        Color::rgb(0x2e353e),
    );
    let center = r.cx() + (v[0].0 * 2.0 - 1.0) * 90.0;
    for i in 0..31 {
        let x = r.x + 16.0 + i as f32 * ((r.w - 32.0) / 30.0);
        let d = (i as f32 - 15.0) - (v[0].0 * 2.0 - 1.0) * 8.0;
        let a = (1.0 / (1.0 + d * d * 0.11)).max(0.0);
        let h = 4.0 + a * 54.0;
        c.fill_rect(
            Rect::new(x - 1.5, r.bottom() - 22.0 - h, 3.0, h),
            if (x - center).abs() < 4.0 {
                AMBER_HI
            } else {
                AMBER.with_alpha(150)
            },
        );
    }
    c.text_right(
        SMALL,
        r.right() - 10.0,
        r.y + 26.0,
        Color::rgb(0x7d8998),
        "HILBERT",
    );
}

fn display_amplifier(c: &mut Canvas, v: &[(f32, String)]) {
    let r = Rect::new(206.0, 118.0, 486.0, 96.0);
    frame(c, r);
    disp_text(c, r, "STEREO OUTPUT");
    let pan = v[1].0 * 2.0 - 1.0;
    let l = (v[0].0 * v[2].0 * (1.0 - pan.max(0.0))).clamp(0.0, 1.0);
    let rr = (v[0].0 * v[3].0 * (1.0 + pan.min(0.0))).clamp(0.0, 1.0);
    for (y, level, label) in [(r.y + 32.0, l, "L"), (r.y + 58.0, rr, "R")] {
        c.text(SMALL, r.x + 12.0, y - 3.0, DIM, label);
        let track = Rect::new(r.x + 30.0, y, r.w - 52.0, 10.0);
        c.fill_rrect(track, 2.0, Color::rgb(0x070a0d));
        c.stroke_rrect(track, 2.0, 1.0, Color::rgb(0x333c47));
        for s in 0..24 {
            if s as f32 / 24.0 >= level {
                break;
            }
            let x = track.x + 2.0 + s as f32 * (track.w - 4.0) / 24.0;
            c.fill_cell(
                Rect::new(
                    x,
                    track.y + 2.0,
                    (track.w - 4.0) / 24.0 - 1.0,
                    track.h - 4.0,
                ),
                if s > 19 {
                    AMBER_HI
                } else {
                    GREEN.with_alpha(190)
                },
            );
        }
    }
    let ruler = Rect::new(r.x + 30.0, r.y + 76.0, r.w - 52.0, 8.0);
    c.line(
        ruler.x,
        ruler.cy(),
        ruler.right(),
        ruler.cy(),
        1.0,
        Color::rgb(0x3a444f),
    );
    let px = ruler.cx() + pan * ruler.w * 0.5;
    c.fill_circle(px, ruler.cy(), 3.2, AMBER_HI);
    c.text_right(SMALL, r.right() - 10.0, r.bottom() - 14.0, DIM, "PAN");
}

fn display_booster(c: &mut Canvas, v: &[(f32, String)]) {
    let r = Rect::new(206.0, 118.0, 486.0, 128.0);
    frame(c, r);
    disp_text(c, r, "LOW-FREQUENCY SHELF");
    let graph = Rect::new(r.x + 12.0, r.y + 22.0, r.w - 24.0, r.h - 36.0);
    for hz in [50.0f32, 100.0, 200.0, 500.0, 1000.0] {
        let x = graph.x
            + (hz.log10() - 20.0f32.log10()) / (1000.0f32.log10() - 20.0f32.log10()) * graph.w;
        c.line(x, graph.y, x, graph.bottom(), 1.0, Color::rgb(0x20262d));
        c.text_center(
            VALUE,
            Rect::new(x - 16.0, graph.bottom() - 11.0, 32.0, 10.0),
            DIM,
            &format!("{hz:.0}"),
        );
    }
    c.line(
        graph.x,
        graph.bottom(),
        graph.right(),
        graph.bottom(),
        1.0,
        Color::rgb(0x39434e),
    );
    let corner = 20.0 * 1000.0f32.powf(v[1].0);
    let boost = v[0].0 * 12.0;
    let mut pts: Vec<(f32, f32)> = Vec::with_capacity(65);
    for i in 0..65 {
        let t = i as f32 / 64.0;
        let f = 20.0 * 1000.0f32.powf(t);
        let shelf = 1.0 / (1.0 + (f / corner).powf(3.0));
        let y = graph.bottom() - shelf * (boost / 12.0) * (graph.h - 12.0);
        pts.push((graph.x + t * graph.w, y));
    }
    let mut fill = pts.clone();
    fill.push((graph.right(), graph.bottom()));
    fill.push((graph.x, graph.bottom()));
    c.fill_polygon(&fill, AMBER.with_alpha(34));
    c.polyline(&pts, 2.0, AMBER);
    c.text_right(
        SMALL,
        r.right() - 10.0,
        r.y + 8.0,
        AMBER,
        &format!("+{:.1} dB", boost),
    );
}

fn display_slew(c: &mut Canvas, v: &[(f32, String)]) {
    let r = Rect::new(206.0, 118.0, 486.0, 124.0);
    frame(c, r);
    disp_text(c, r, "SLEW LIMIT");
    let graph = Rect::new(r.x + 14.0, r.y + 22.0, r.w - 28.0, r.h - 40.0);
    c.line(
        graph.x,
        graph.cy(),
        graph.right(),
        graph.cy(),
        1.0,
        Color::rgb(0x2c333c),
    );
    let drive = 1.0 + v[0].0 * 18.0;
    let step = 0.012 + (1.0 - v[1].0).powi(2) * 0.42;
    let mut input = Vec::with_capacity(160);
    let mut output = Vec::with_capacity(160);
    let mut held = 0.0f32;
    for i in 0..160 {
        let t = i as f32 / 159.0;
        let x = graph.x + t * graph.w;
        let raw = (t * std::f32::consts::TAU * 1.6).sin();
        let shaped = (raw * drive).tanh();
        if i == 0 {
            held = shaped;
        } else {
            held += (shaped - held).clamp(-step, step);
        }
        input.push((x, graph.cy() - raw * graph.h * 0.44));
        output.push((x, graph.cy() - held * graph.h * 0.44));
    }
    c.polyline(&input, 1.2, BLUE.with_alpha(150));
    c.polyline(&output, 2.0, AMBER);
    c.text(SMALL, graph.x + 2.0, graph.y - 2.0, BLUE, "IN");
    c.text(SMALL, graph.x + 26.0, graph.y - 2.0, AMBER, "OUT");
}

fn display_crossover(c: &mut Canvas, v: &[(f32, String)]) {
    let r = Rect::new(206.0, 118.0, 486.0, 100.0);
    frame(c, r);
    disp_text(c, r, "CROSSOVER RESPONSE");
    let graph = Rect::new(r.x + 12.0, r.y + 22.0, r.w - 24.0, r.h - 36.0);
    for i in 0..=4 {
        let x = graph.x + graph.w * i as f32 / 4.0;
        c.line(x, graph.y, x, graph.bottom(), 1.0, Color::rgb(0x1f252c));
    }
    c.line(
        graph.x,
        graph.bottom(),
        graph.right(),
        graph.bottom(),
        1.0,
        Color::rgb(0x39434e),
    );
    let lo = 40.0 * 1000.0f32.powf(v[3].0);
    let hi = 200.0 * 1000.0f32.powf(v[4].0 * 0.7);
    let mut pts: Vec<(f32, f32)> = Vec::with_capacity(65);
    for i in 0..65 {
        let t = i as f32 / 64.0;
        let f = 20.0 * 1000.0f32.powf(t);
        let low = 1.0 / (1.0 + (f / lo).powf(4.0));
        let high = 1.0 / (1.0 + (hi / f).powf(4.0));
        let mid = (1.0 - low - high).max(0.0);
        let sum = low * v[0].0 * 2.0 + mid * v[1].0 * 2.0 + high * v[2].0 * 2.0;
        pts.push((
            graph.x + t * graph.w,
            graph.bottom() - (sum / 2.0).clamp(0.0, 1.0) * graph.h,
        ));
    }
    c.polyline(&pts, 2.0, AMBER);
    for (hz, color) in [(lo, BLUE), (hi, RED)] {
        let x = graph.x + (hz.log10() - 20.0f32.log10()) / 3.0 * graph.w;
        c.line(x, graph.y, x, graph.bottom(), 1.0, color.with_alpha(140));
    }
    c.text_right(
        SMALL,
        r.right() - 10.0,
        r.y + 7.0,
        DIM,
        &format!("{:.0} / {:.0} Hz", lo, hi),
    );
}

fn display_echo(c: &mut Canvas, v: &[(f32, String)]) {
    let amp = Rect::new(206.0, 118.0, 236.0, 116.0);
    frame(c, amp);
    disp_text(c, amp, "TAP LEVELS");
    let feedback = v[1].0;
    let spacing = 1.0 + v[3].0 * 3.0;
    for i in 0..6 {
        let x = amp.x + 22.0 + i as f32 * ((amp.w - 40.0) / 5.0);
        let a = (feedback.powi(i) * (0.65 + 0.35 * (1.0 - i as f32 / 6.0))).clamp(0.0, 1.0);
        let h = 8.0 + a * (amp.h - 42.0);
        c.fill_rect(
            Rect::new(x - 5.0, amp.bottom() - 12.0 - h, 10.0, h),
            AMBER.with_alpha(120 + (i as u8) * 20),
        );
        c.text_center(
            VALUE,
            Rect::new(x - 14.0, amp.bottom() - 11.0, 28.0, 10.0),
            DIM,
            &format!("{}", i + 1),
        );
    }
    c.text_right(
        SMALL,
        amp.right() - 8.0,
        amp.y + 7.0,
        DIM,
        &format!("x{spacing:.1}"),
    );

    let tone = Rect::new(456.0, 118.0, 236.0, 116.0);
    frame(c, tone);
    disp_text(c, tone, "TONE");
    let graph = Rect::new(tone.x + 12.0, tone.y + 24.0, tone.w - 24.0, tone.h - 38.0);
    c.line(
        graph.x,
        graph.bottom(),
        graph.right(),
        graph.bottom(),
        1.0,
        Color::rgb(0x2c333c),
    );
    let cut = 300.0 * 30.0f32.powf(v[4].0);
    let mut pts: Vec<(f32, f32)> = Vec::with_capacity(65);
    for i in 0..65 {
        let t = i as f32 / 64.0;
        let f = 40.0 * 1000.0f32.powf(t);
        let a = 1.0 / (1.0 + (f / cut).powf(2.0));
        pts.push((graph.x + t * graph.w, graph.bottom() - a * graph.h));
    }
    c.polyline(&pts, 2.0, GREEN);
    c.text_right(
        VALUE,
        tone.right() - 8.0,
        tone.bottom() - 13.0,
        DIM,
        &format!("{:.0} Hz", cut),
    );
}

fn display_multiband(c: &mut Canvas, v: &[(f32, String)]) {
    let r = Rect::new(206.0, 118.0, 486.0, 86.0);
    frame(c, r);
    disp_text(c, r, "3-BAND DYNAMICS");
    let names = ["HIGH", "MID", "LOW"];
    for b in 0..3 {
        let cx = r.x + 100.0 + b as f32 * 140.0;
        let top = r.y + 26.0;
        let h = 42.0;
        let amount = ((1.0 - v[0].0) * 0.55 + v[1].0 * 0.3 + v[2].0 * 0.15 + b as f32 * 0.05)
            .clamp(0.0, 1.0);
        c.text_center(
            VALUE,
            Rect::new(cx - 30.0, top - 12.0, 60.0, 10.0),
            DIM,
            names[b],
        );
        c.fill_rrect(Rect::new(cx - 8.0, top, 16.0, h), 2.0, Color::rgb(0x080b0e));
        c.stroke_rrect(
            Rect::new(cx - 8.0, top, 16.0, h),
            2.0,
            1.0,
            Color::rgb(0x343d48),
        );
        let lit = h * amount;
        c.fill_rect(
            Rect::new(cx - 6.0, top + 2.0, 12.0, lit.max(1.0)),
            if b == 0 {
                RED
            } else if b == 1 {
                AMBER
            } else {
                GREEN
            },
        );
        for t in 0..5 {
            let y = top + 2.0 + t as f32 * (h - 4.0) / 4.0;
            c.line(cx - 10.0, y, cx - 8.0, y, 1.0, Color::rgb(0x4c5662));
        }
    }
    c.text_right(
        SMALL,
        r.right() - 10.0,
        r.bottom() - 12.0,
        DIM,
        &format!(
            "{:.0} / {:.0} Hz",
            100.0 + v[6].0 * 900.0,
            1000.0 + v[7].0 * 9000.0
        ),
    );
}
