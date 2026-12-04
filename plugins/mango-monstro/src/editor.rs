// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Native Mango editor for Mango Monstro, arranged like the LMMS Monstro panel: three operator
//! rows on the left, the oscillator 2+3 mode selector at the right, then the two LFOs, the two
//! envelopes and the 6x8 grouped modulation matrix on its own view.

use std::any::Any;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use nih_plug::prelude::*;
use os_plugkit::gui::{self, Button, Input};
use os_plugkit::vals::Vals;
use os_ui::{Canvas, Color, Font, Rect};

use crate::MonstroParams;
use crate::engine::{DEST_NAMES, LFO_WAVES, MODS, SRC_NAMES, WAVES};

pub const W: u32 = 1180;
pub const H: u32 = 820;

const BG: Color = Color::rgb(0x090c10);
const METAL_HI: Color = Color::rgb(0x303a45);
const METAL_LO: Color = Color::rgb(0x171d24);
const CARD_HI: Color = Color::rgb(0x252e38);
const CARD_LO: Color = Color::rgb(0x1a2129);
const CARD_EDGE: Color = Color::rgb(0x090d11);
const CARD_TOP: Color = Color::rgb(0x3b4652);
const WELL: Color = Color::rgb(0x0b0f14);
const WELL_EDGE: Color = Color::rgb(0x333e49);
const TEXT: Color = Color::rgb(0xdbe1e8);
const DIM: Color = Color::rgb(0x808b99);
const FAINT: Color = Color::rgb(0x56616e);
const AMBER: Color = Color::rgb(0xe2a04b);
const AMBER_HI: Color = Color::rgb(0xffc46e);
const AMBER_DIM: Color = Color::rgb(0x8f6330);
const LED_OFF: Color = Color::rgb(0x403226);
const LINE: Color = Color::rgb(0x303a45);

const TINY: Font = Font::new(8);
const TINY_BOLD: Font = Font::new(8).bold();
const SMALL: Font = Font::new(9);
const LABEL: Font = Font::new(9).bold();
const BODY: Font = Font::new(10);
const BOLD: Font = Font::new(10).bold();
const SUB: Font = Font::new(11).bold();
const RAIL: Font = Font::new(11).bold().italic();
const HEAD: Font = Font::new(13).bold();
const BIG: Font = Font::new(18).bold();
const TITLE: Font = Font::new(26).bold();

/// The drag span of a knob. Kept from the original editor so the gesture mapping is unchanged.
const KNOB_R: f32 = 22.0;
const KNOB_VIS: f32 = 18.0;
const KNOB_X0: f32 = 112.0;
const KNOB_PITCH: f32 = 100.0;
const STEP_H: f32 = 36.0;
const TOGGLE_H: f32 = 24.0;
const RAIL_W: f32 = 64.0;

const TAB_OSC: Rect = Rect::new(18.0, 20.0, 132.0, 34.0);
const TAB_MAT: Rect = Rect::new(158.0, 20.0, 132.0, 34.0);

const OSC_X: f32 = 16.0;
const OSC_W: f32 = 904.0;
const OSC_H: f32 = 112.0;
const OSC1_Y: f32 = 84.0;
const OSC2_Y: f32 = 204.0;
const OSC3_Y: f32 = 324.0;
const WAVE_X: f32 = 744.0;
const WAVE_W: f32 = 164.0;

const MODE_PANEL: Rect = Rect::new(928.0, 84.0, 236.0, 352.0);
const MODE_HIT: Rect = Rect::new(940.0, 132.0, 212.0, 244.0);

const LFO_Y: f32 = 444.0;
const LFO_H: f32 = 114.0;
const LFO_W: f32 = 570.0;
const LFO1_X: f32 = 16.0;
const LFO2_X: f32 = 594.0;

const ENV_X: f32 = 16.0;
const ENV_W: f32 = 1148.0;
const ENV_H: f32 = 88.0;
const ENV1_Y: f32 = 566.0;
const ENV2_Y: f32 = 662.0;
const ENV_GRAPH_X: f32 = 744.0;
const ENV_GRAPH_W: f32 = 404.0;

const MAT_LEFT_X: f32 = 16.0;
const MAT_RIGHT_X: f32 = 598.0;
const MAT_HALF_W: f32 = 566.0;
const MAT_LABEL_W: f32 = 112.0;
const MAT_COL_OFF: [f32; 4] = [66.0, 173.0, 280.0, 387.0];
const MAT_CARD: Rect = Rect::new(16.0, 126.0, 1148.0, 620.0);
const MAT_Y: f32 = 154.0;
const MAT_ROW_H: f32 = 96.0;
const MAT_KNOB_CY: f32 = 42.0;

const fn kx(i: usize) -> f32 {
    KNOB_X0 + i as f32 * KNOB_PITCH
}

#[derive(Clone, Copy)]
enum Kind {
    Knob,
    Toggle,
    Step(&'static [&'static str]),
}

#[derive(Clone, Copy)]
struct Ctl {
    id: &'static str,
    label: &'static str,
    x: f32,
    y: f32,
    w: f32,
    kind: Kind,
    bipolar: bool,
}

const fn k(id: &'static str, label: &'static str, x: f32, y: f32) -> Ctl {
    Ctl {
        id,
        label,
        x,
        y,
        w: 0.0,
        kind: Kind::Knob,
        bipolar: false,
    }
}

const fn kb(id: &'static str, label: &'static str, x: f32, y: f32) -> Ctl {
    Ctl {
        bipolar: true,
        ..k(id, label, x, y)
    }
}

const fn t(id: &'static str, label: &'static str, x: f32, y: f32, w: f32) -> Ctl {
    Ctl {
        id,
        label,
        x,
        y,
        w,
        kind: Kind::Toggle,
        bipolar: false,
    }
}

const fn s(
    id: &'static str,
    label: &'static str,
    x: f32,
    y: f32,
    w: f32,
    options: &'static [&'static str],
) -> Ctl {
    Ctl {
        id,
        label,
        x,
        y,
        w,
        kind: Kind::Step(options),
        bipolar: false,
    }
}

const OP: &[Ctl] = &[
    // Oscillator 1: pulse with fine left/right and sync send.
    k("o1vol", "VOL", kx(0), 128.0),
    kb("o1pan", "PAN", kx(1), 128.0),
    kb("o1crs", "COARSE", kx(2), 128.0),
    kb("o1ftl", "FINE L", kx(3), 128.0),
    kb("o1ftr", "FINE R", kx(4), 128.0),
    kb("o1spo", "ST PHASE", kx(5), 128.0),
    k("o1pw", "PULSE W", kx(6), 128.0),
    t("o1ssr", "RISE", WAVE_X, 148.0, 78.0),
    t("o1ssf", "FALL", WAVE_X + 86.0, 148.0, 78.0),
    // Oscillator 2: selectable wave with reverse and hard sync.
    k("o2vol", "VOL", kx(0), 248.0),
    kb("o2pan", "PAN", kx(1), 248.0),
    kb("o2crs", "COARSE", kx(2), 248.0),
    kb("o2ftl", "FINE L", kx(3), 248.0),
    kb("o2ftr", "FINE R", kx(4), 248.0),
    kb("o2spo", "ST PHASE", kx(5), 248.0),
    s("o2wav", "WAVE", WAVE_X, 220.0, WAVE_W, &WAVES),
    t("o2synr", "SYNC R", WAVE_X, 276.0, 78.0),
    t("o2syn", "SYNC H", WAVE_X + 86.0, 276.0, 78.0),
    // Oscillator 3: two waves and sub-oscillator mix.
    k("o3vol", "VOL", kx(0), 368.0),
    kb("o3pan", "PAN", kx(1), 368.0),
    kb("o3crs", "COARSE", kx(2), 368.0),
    kb("o3spo", "ST PHASE", kx(3), 368.0),
    kb("o3sub", "SUB MIX", kx(4), 368.0),
    s("o3wav1", "WAVE 1", WAVE_X, 328.0, WAVE_W, &WAVES),
    s("o3wav2", "WAVE 2", WAVE_X, 368.0, WAVE_W, &WAVES),
    t("o3synr", "SYNC R", WAVE_X, 407.0, 78.0),
    t("o3syn", "SYNC H", WAVE_X + 86.0, 407.0, 78.0),
    // LFO 1.
    s("l1wav", "WAVE", 88.0, 468.0, 168.0, &LFO_WAVES),
    k("l1att", "ATTACK", 328.0, 500.0),
    k("l1rat", "RATE", 428.0, 500.0),
    kb("l1phs", "PHASE", 528.0, 500.0),
    // LFO 2.
    s("l2wav", "WAVE", 666.0, 468.0, 168.0, &LFO_WAVES),
    k("l2att", "ATTACK", 906.0, 500.0),
    k("l2rat", "RATE", 1006.0, 500.0),
    kb("l2phs", "PHASE", 1106.0, 500.0),
    // Envelope 1.
    k("e1pre", "PRE", kx(0), 600.0),
    k("e1att", "ATTACK", kx(1), 600.0),
    k("e1hol", "HOLD", kx(2), 600.0),
    k("e1dec", "DECAY", kx(3), 600.0),
    k("e1sus", "SUSTAIN", kx(4), 600.0),
    k("e1rel", "RELEASE", kx(5), 600.0),
    kb("e1slo", "SLOPE", kx(6), 600.0),
    // Envelope 2.
    k("e2pre", "PRE", kx(0), 696.0),
    k("e2att", "ATTACK", kx(1), 696.0),
    k("e2hol", "HOLD", kx(2), 696.0),
    k("e2dec", "DECAY", kx(3), 696.0),
    k("e2sus", "SUSTAIN", kx(4), 696.0),
    k("e2rel", "RELEASE", kx(5), 696.0),
    kb("e2slo", "SLOPE", kx(6), 696.0),
];

struct MatRow {
    /// Index into `DEST_NAMES`, then the four source amounts.
    left: (usize, [&'static str; 4]),
    right: Option<(usize, [&'static str; 4])>,
}

/// The native Monstro 6x8 matrix: volume and phase on the left, pitch, pulse width and sub mix on
/// the right. Row 4 has no second destination, exactly like the LMMS panel.
const MAT_ROWS: [MatRow; 6] = [
    MatRow {
        left: (0, ["v1e1", "v1e2", "v1l1", "v1l2"]),
        right: Some((6, ["f1e1", "f1e2", "f1l1", "f1l2"])),
    },
    MatRow {
        left: (3, ["p1e1", "p1e2", "p1l1", "p1l2"]),
        right: Some((9, ["w1e1", "w1e2", "w1l1", "w1l2"])),
    },
    MatRow {
        left: (1, ["v2e1", "v2e2", "v2l1", "v2l2"]),
        right: Some((7, ["f2e1", "f2e2", "f2l1", "f2l2"])),
    },
    MatRow {
        left: (4, ["p2e1", "p2e2", "p2l1", "p2l2"]),
        right: None,
    },
    MatRow {
        left: (2, ["v3e1", "v3e2", "v3l1", "v3l2"]),
        right: Some((8, ["f3e1", "f3e2", "f3l1", "f3l2"])),
    },
    MatRow {
        left: (5, ["p3e1", "p3e2", "p3l1", "p3l2"]),
        right: Some((10, ["s3e1", "s3e2", "s3l1", "s3l2"])),
    },
];

const ENV_IDS: [&str; 14] = [
    "e1pre", "e1att", "e1hol", "e1dec", "e1sus", "e1rel", "e1slo", "e2pre", "e2att", "e2hol",
    "e2dec", "e2sus", "e2rel", "e2slo",
];

#[derive(Clone)]
struct Val {
    norm: f32,
    text: String,
    plain: f32,
}

impl Val {
    fn empty() -> Self {
        Self {
            norm: 0.0,
            text: String::new(),
            plain: 0.0,
        }
    }
}

pub struct MonstroEditor {
    params: Arc<MonstroParams>,
    scale: AtomicU32,
    slot: gui::Slot,
}

impl MonstroEditor {
    pub fn new(params: Arc<MonstroParams>) -> Self {
        Self {
            params,
            scale: AtomicU32::new(1.0f32.to_bits()),
            slot: Default::default(),
        }
    }
}

impl Editor for MonstroEditor {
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
                drag_center: 0.0,
                page: 0,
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
    params: Arc<MonstroParams>,
    context: Arc<dyn GuiContext>,
    vals: Option<Vals>,
    dragging: Option<String>,
    drag_center: f32,
    page: usize,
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

    fn read_val(&mut self, id: &str) -> Val {
        let v = self.vals();
        Val {
            norm: v.norm(id),
            text: v.text(id),
            plain: v.plain(id),
        }
    }

    fn grab(&mut self, id: &str, center: f32, y: f32) {
        let v = self.vals();
        v.begin(id);
        v.set(id, knob_norm(center, y));
        self.drag_center = center;
        self.dragging = Some(id.to_string());
    }

    fn reset_knob(&mut self, id: &str) {
        let v = self.vals();
        let default = v.default_norm(id);
        v.edit(id, default);
    }

    fn toggle(&mut self, id: &str) {
        let on = self.vals().plain(id) > 0.5;
        self.vals().edit_plain(id, if on { 0.0 } else { 1.0 });
    }

    fn cycle(&mut self, id: &str, options: usize, right: bool) {
        let value = self.vals().plain(id) as i32;
        let count = options as i32;
        let next = if right {
            (value - 1).rem_euclid(count)
        } else {
            (value + 1) % count
        };
        self.vals().edit_plain(id, next as f32);
    }

    fn down(&mut self, x: f32, y: f32, right: bool) {
        if TAB_OSC.contains(x, y) {
            self.page = 0;
            self.dirty = true;
            return;
        }
        if TAB_MAT.contains(x, y) {
            self.page = 1;
            self.dirty = true;
            return;
        }
        if self.page == 1 {
            for (row, data) in MAT_ROWS.iter().enumerate() {
                let top = MAT_Y + row as f32 * MAT_ROW_H;
                for (col, id) in data.left.1.iter().enumerate() {
                    if mat_cell(MAT_LEFT_X, top, col).contains(x, y) {
                        self.matrix_press(id, top + MAT_KNOB_CY, y, right);
                        return;
                    }
                }
                if let Some(right_row) = &data.right {
                    for (col, id) in right_row.1.iter().enumerate() {
                        if mat_cell(MAT_RIGHT_X, top, col).contains(x, y) {
                            self.matrix_press(id, top + MAT_KNOB_CY, y, right);
                            return;
                        }
                    }
                }
            }
            return;
        }
        for i in 0..MODS.len() {
            let option = Rect::new(
                MODE_PANEL.x + 12.0,
                MODE_PANEL.y + 126.0 + i as f32 * 42.0,
                MODE_PANEL.w - 24.0,
                36.0,
            );
            if option.contains(x, y) {
                self.vals().edit_plain("o23mo", i as f32);
                self.dirty = true;
                return;
            }
        }
        if MODE_HIT.contains(x, y) {
            self.cycle("o23mo", MODS.len(), right);
            self.dirty = true;
            return;
        }
        for ctl in OP {
            match ctl.kind {
                Kind::Knob => {
                    let hit = Rect::new(
                        ctl.x - KNOB_R - 10.0,
                        ctl.y - KNOB_R - 10.0,
                        KNOB_R * 2.0 + 20.0,
                        KNOB_R * 2.0 + 34.0,
                    );
                    if hit.contains(x, y) {
                        if right {
                            self.reset_knob(ctl.id);
                        } else {
                            self.grab(ctl.id, ctl.y, y);
                        }
                        self.dirty = true;
                        return;
                    }
                }
                Kind::Toggle => {
                    if Rect::new(ctl.x, ctl.y, ctl.w, TOGGLE_H).contains(x, y) {
                        self.toggle(ctl.id);
                        self.dirty = true;
                        return;
                    }
                }
                Kind::Step(options) => {
                    if Rect::new(ctl.x, ctl.y, ctl.w, STEP_H).contains(x, y) {
                        self.cycle(ctl.id, options.len(), right);
                        self.dirty = true;
                        return;
                    }
                }
            }
        }
    }

    fn matrix_press(&mut self, id: &str, center: f32, y: f32, right: bool) {
        if right {
            self.reset_knob(id);
        } else {
            self.grab(id, center, y);
        }
        self.dirty = true;
    }

    fn moved(&mut self, y: f32) {
        if let Some(id) = self.dragging.clone() {
            if let Some(v) = &mut self.vals {
                v.set(&id, knob_norm(self.drag_center, y));
            }
            self.dirty = true;
        }
    }

    fn paint(&mut self) {
        self.dirty = false;
        let page = self.page;
        let mut op_vals = Vec::new();
        let mut env_vals = Vec::new();
        let mut mat_vals = Vec::new();
        let mut pulse = 0.0;
        let mut mode = Val::empty();
        if page == 0 {
            op_vals = OP
                .iter()
                .map(|ctl| self.read_val(ctl.id))
                .collect::<Vec<_>>();
            env_vals = ENV_IDS
                .iter()
                .map(|id| self.read_val(id))
                .collect::<Vec<_>>();
            pulse = self.vals().norm("o1pw");
            mode = self.read_val("o23mo");
        } else {
            for row in &MAT_ROWS {
                for id in row.left.1 {
                    mat_vals.push(self.read_val(id));
                }
                if let Some(right) = &row.right {
                    for id in right.1 {
                        mat_vals.push(self.read_val(id));
                    }
                }
            }
        }

        let c = &mut self.canvas;
        c.begin_frame(None);
        paint_chrome(c, page);
        if page == 0 {
            paint_operators(c, &op_vals, &mode, pulse, &env_vals);
        } else {
            paint_matrix(c, &mat_vals);
        }
        paint_footer(c, page);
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

fn paint_chrome(c: &mut Canvas, page: usize) {
    c.clear(BG);
    c.fill_rect_gradient(
        Rect::new(8.0, 8.0, W as f32 - 16.0, H as f32 - 16.0),
        METAL_HI,
        METAL_LO,
        9.0,
    );
    c.stroke_rrect(
        Rect::new(8.0, 8.0, W as f32 - 16.0, H as f32 - 16.0),
        9.0,
        1.0,
        Color::rgb(0x4c5865),
    );
    c.stroke_rrect(
        Rect::new(9.5, 9.5, W as f32 - 19.0, H as f32 - 19.0),
        8.0,
        1.0,
        Color::rgb(0x080b0e),
    );
    c.line(20.0, 9.5, W as f32 - 20.0, 9.5, 1.0, Color::rgb(0x4a5663));

    let header = Rect::new(12.0, 12.0, W as f32 - 24.0, 60.0);
    c.fill_rect_gradient(header, Color::rgb(0x2d3742), Color::rgb(0x1c232b), 5.0);
    c.stroke_rrect(header, 5.0, 1.0, Color::rgb(0x11161c));
    c.line(
        header.x + 6.0,
        header.y + 1.0,
        header.right() - 6.0,
        header.y + 1.0,
        1.0,
        Color::rgb(0x424e5b),
    );

    draw_tab(c, TAB_OSC, page == 0, 0, "OSCILLATORS");
    draw_tab(c, TAB_MAT, page == 1, 1, "MATRIX");

    c.fill_rect(Rect::new(306.0, 17.0, 3.0, 27.0), AMBER);
    let title_w = c.text_width(TITLE, "Monstro");
    c.text(TITLE, 318.0, 13.0, TEXT, "Monstro");
    let badge = Rect::new(318.0 + title_w + 12.0, 23.0, 46.0, 17.0);
    c.fill_rrect(badge, 3.0, Color::rgb(0x151b21));
    c.stroke_rrect(badge, 3.0, 1.0, AMBER_DIM);
    c.text_center(TINY_BOLD, badge, AMBER, "LMMS");
    c.text(SMALL, 318.0, 46.0, DIM, "3-OSCILLATOR SEMI-MODULAR SYNTH");

    c.text_right(SMALL, W as f32 - 26.0, 18.0, DIM, "3 OSC / 2 ENV / 2 LFO");
    c.text_right(
        TINY,
        W as f32 - 26.0,
        39.0,
        FAINT,
        "11 DESTINATIONS x 4 SOURCES",
    );
}

fn draw_tab(c: &mut Canvas, r: Rect, active: bool, icon: usize, label: &str) {
    let (top, bot) = if active {
        (Color::rgb(0x3c4854), Color::rgb(0x242c35))
    } else {
        (Color::rgb(0x202832), Color::rgb(0x171d24))
    };
    c.fill_rect_gradient(r, top, bot, 5.0);
    c.stroke_rrect(
        r,
        5.0,
        1.0,
        if active {
            AMBER_DIM
        } else {
            Color::rgb(0x3a4550)
        },
    );
    if active {
        c.fill_rect(
            Rect::new(r.x + 10.0, r.bottom() - 2.0, r.w - 20.0, 2.0),
            AMBER,
        );
    }
    let icon_col = if active { AMBER } else { FAINT };
    let cx = r.x + 17.0;
    let cy = r.cy();
    if icon == 0 {
        for i in 0..3 {
            let h = 5.0 + i as f32 * 2.0;
            c.fill_rect(
                Rect::new(cx - 6.0 + i as f32 * 5.0, cy - h / 2.0, 3.0, h),
                icon_col,
            );
        }
    } else {
        for row in 0..2 {
            for col in 0..2 {
                c.fill_rect(
                    Rect::new(
                        cx - 6.0 + col as f32 * 6.0,
                        cy - 6.0 + row as f32 * 6.0,
                        4.0,
                        4.0,
                    ),
                    icon_col,
                );
            }
        }
    }
    c.text_center(
        BOLD,
        Rect::new(r.x + 26.0, r.y, r.w - 30.0, r.h),
        if active { AMBER_HI } else { DIM },
        label,
    );
}

fn draw_card(c: &mut Canvas, r: Rect) {
    c.fill_rrect(
        Rect::new(r.x + 1.0, r.y + 2.0, r.w, r.h),
        6.0,
        Color::rgb(0x070a0d).with_alpha(150),
    );
    c.fill_rect_gradient(r, CARD_HI, CARD_LO, 6.0);
    c.stroke_rrect(r, 6.0, 1.0, CARD_EDGE);
    c.line(
        r.x + 6.0,
        r.y + 1.0,
        r.right() - 6.0,
        r.y + 1.0,
        1.0,
        CARD_TOP,
    );
}

fn draw_inset(c: &mut Canvas, r: Rect, radius: f32) {
    c.fill_rrect(r, radius, WELL);
    c.stroke_rrect(r, radius, 1.0, Color::rgb(0x05080b));
    c.line(
        r.x + radius,
        r.y + 1.0,
        r.right() - radius,
        r.y + 1.0,
        1.0,
        Color::rgb(0x000000),
    );
    c.line(
        r.x + radius,
        r.bottom() - 1.0,
        r.right() - radius,
        r.bottom() - 1.0,
        1.0,
        WELL_EDGE,
    );
}

fn draw_rail(c: &mut Canvas, card: Rect, label: &str) {
    c.fill_rect(
        Rect::new(card.x + 16.0, card.y + 12.0, 28.0, 2.0),
        AMBER_DIM,
    );
    c.line(
        card.x + RAIL_W,
        card.y + 10.0,
        card.x + RAIL_W,
        card.bottom() - 10.0,
        1.0,
        Color::rgb(0x11161c),
    );
    c.text_vertical(
        RAIL,
        card.x + 24.0,
        card.bottom() - 15.0,
        Color::rgb(0xb47b3c),
        label,
    );
}

fn paint_operators(c: &mut Canvas, vals: &[Val], mode: &Val, pulse: f32, env: &[Val]) {
    for (label, y) in [("OSC 1", OSC1_Y), ("OSC 2", OSC2_Y), ("OSC 3", OSC3_Y)] {
        let card = Rect::new(OSC_X, y, OSC_W, OSC_H);
        draw_card(c, card);
        draw_rail(c, card, label);
    }

    let pulse_well = Rect::new(WAVE_X, OSC1_Y + 12.0, WAVE_W, 46.0);
    draw_inset(c, pulse_well, 4.0);
    c.text(
        TINY,
        pulse_well.x + 8.0,
        pulse_well.y + 4.0,
        DIM,
        "SYNC SEND",
    );
    draw_pulse(
        c,
        Rect::new(
            pulse_well.x + 8.0,
            pulse_well.y + 14.0,
            pulse_well.w - 16.0,
            pulse_well.h - 20.0,
        ),
        pulse,
    );

    draw_mode_panel(c, MODE_PANEL, mode);

    for (x, label) in [(LFO1_X, "LFO 1"), (LFO2_X, "LFO 2")] {
        let card = Rect::new(x, LFO_Y, LFO_W, LFO_H);
        draw_card(c, card);
        draw_rail(c, card, label);
    }

    for (i, label) in [(ENV1_Y, "ENV 1"), (ENV2_Y, "ENV 2")] {
        let card = Rect::new(ENV_X, i, ENV_W, ENV_H);
        draw_card(c, card);
        draw_rail(c, card, label);
    }

    for (ctl, val) in OP.iter().zip(vals) {
        match ctl.kind {
            Kind::Knob => draw_knob(
                c,
                ctl.x,
                ctl.y,
                val.norm,
                ctl.label,
                &val.text,
                ctl.bipolar,
                AMBER,
            ),
            Kind::Toggle => draw_toggle(
                c,
                Rect::new(ctl.x, ctl.y, ctl.w, TOGGLE_H),
                val.plain > 0.5,
                ctl.label,
            ),
            Kind::Step(options) => {
                let idx = val.plain.round().clamp(0.0, (options.len() - 1) as f32) as usize;
                draw_step(
                    c,
                    Rect::new(ctl.x, ctl.y, ctl.w, STEP_H),
                    ctl.label,
                    options[idx],
                );
            }
        }
    }

    if env.len() >= 14 {
        draw_env(
            c,
            Rect::new(ENV_GRAPH_X, ENV1_Y + 10.0, ENV_GRAPH_W, ENV_H - 20.0),
            &env[0..7],
            AMBER,
        );
        draw_env(
            c,
            Rect::new(ENV_GRAPH_X, ENV2_Y + 10.0, ENV_GRAPH_W, ENV_H - 20.0),
            &env[7..14],
            AMBER,
        );
    }
}

fn draw_mode_panel(c: &mut Canvas, r: Rect, mode: &Val) {
    draw_card(c, r);
    c.text(HEAD, r.x + 14.0, r.y + 13.0, AMBER, "OSC 2+3");
    c.text(TINY, r.x + 14.0, r.y + 31.0, DIM, "MODULATION MODE");

    let display = Rect::new(r.x + 12.0, r.y + 48.0, r.w - 24.0, 66.0);
    draw_inset(c, display, 4.0);
    c.text(TINY, display.x + 8.0, display.y + 5.0, DIM, "ACTIVE");
    let index = mode.plain.round().clamp(0.0, (MODS.len() - 1) as f32) as usize;
    let name = mode.text.to_uppercase();
    c.text(BIG, display.x + 8.0, display.y + 19.0, AMBER_HI, &name);
    c.text(
        TINY,
        display.x + 8.0,
        display.y + 45.0,
        FAINT,
        MODE_HINTS[index],
    );

    for (i, name) in MODS.iter().enumerate() {
        let option = Rect::new(r.x + 12.0, r.y + 126.0 + i as f32 * 42.0, r.w - 24.0, 36.0);
        let active = i == index;
        if active {
            c.fill_rrect(option, 4.0, Color::rgb(0x342a1b));
            c.stroke_rrect(option, 4.0, 1.0, AMBER_DIM);
            c.fill_rect(Rect::new(option.x + 4.0, option.y + 8.0, 2.0, 20.0), AMBER);
        } else {
            c.fill_rrect(option, 4.0, Color::rgb(0x1a2129));
            c.stroke_rrect(option, 4.0, 1.0, Color::rgb(0x2c3640));
        }
        draw_led(c, option.x + 16.0, option.cy(), active, 3.2);
        let label = name.to_uppercase();
        c.text(
            BOLD,
            option.x + 29.0,
            option.cy() - 6.0,
            if active { AMBER_HI } else { DIM },
            &label,
        );
        if active {
            c.text_right(
                TINY,
                option.right() - 9.0,
                option.cy() - 4.0,
                AMBER_DIM,
                "ON",
            );
        }
    }

    c.text_center(
        TINY,
        Rect::new(r.x + 8.0, r.y + 300.0, r.w - 16.0, 12.0),
        FAINT,
        "CLICK TO CYCLE - RIGHT-CLICK STEPS BACK",
    );
}

const MODE_HINTS: [&str; 4] = [
    "OSC 2 + OSC 3 MIXED",
    "OSC 2 AM OSC 3",
    "OSC 2 FM OSC 3",
    "OSC 2 PM OSC 3",
];

fn draw_pulse(c: &mut Canvas, r: Rect, pulse: f32) {
    let frac = (0.02 + 0.96 * pulse.clamp(0.0, 1.0)).clamp(0.04, 0.98);
    let hi = r.y + 2.0;
    let lo = r.bottom() - 2.0;
    let half = r.w / 2.0;
    for cycle in 0..2 {
        let x = r.x + cycle as f32 * half;
        let edge = x + half * frac;
        let color = if cycle == 0 { AMBER } else { AMBER_DIM };
        c.polyline(
            &[(x, lo), (x, hi), (edge, hi), (edge, lo), (x + half, lo)],
            1.4,
            color,
        );
    }
}

fn paint_matrix(c: &mut Canvas, vals: &[Val]) {
    c.text(BIG, 26.0, 84.0, TEXT, "MODULATION ");
    let prefix = c.text_width(BIG, "MODULATION ");
    c.text(BIG, 26.0 + prefix, 84.0, AMBER, "MATRIX");
    c.text(
        SMALL,
        26.0,
        108.0,
        DIM,
        "DESTINATION ROWS / SOURCE COLUMNS / BIPOLAR AMOUNT",
    );
    c.text_right(SMALL, W as f32 - 26.0, 88.0, AMBER, "44 ROUTES");
    c.text_right(
        TINY,
        W as f32 - 26.0,
        106.0,
        FAINT,
        "11 DESTINATIONS / 4 SOURCES",
    );

    draw_card(c, MAT_CARD);

    for x in [MAT_LEFT_X, MAT_RIGHT_X] {
        c.line(
            x + MAT_LABEL_W,
            MAT_CARD.y + 4.0,
            x + MAT_LABEL_W,
            MAT_CARD.bottom() - 4.0,
            1.0,
            Color::rgb(0x232b34),
        );
        for (col, name) in SRC_NAMES.iter().enumerate() {
            let cx = x + MAT_LABEL_W + MAT_COL_OFF[col];
            c.text_center(
                BOLD,
                Rect::new(cx - 50.0, MAT_CARD.y + 6.0, 100.0, 14.0),
                if col < 2 { AMBER } else { Color::rgb(0xd7b07a) },
                &name.to_uppercase(),
            );
        }
    }
    c.line(
        MAT_LEFT_X + MAT_HALF_W + 8.0,
        MAT_CARD.y + 4.0,
        MAT_LEFT_X + MAT_HALF_W + 8.0,
        MAT_CARD.bottom() - 4.0,
        1.0,
        Color::rgb(0x232b34),
    );

    let mut n = 0;
    for (row, data) in MAT_ROWS.iter().enumerate() {
        let top = MAT_Y + row as f32 * MAT_ROW_H;
        if row % 2 == 0 {
            c.fill_rect(
                Rect::new(MAT_CARD.x + 1.0, top, MAT_CARD.w - 2.0, MAT_ROW_H),
                Color::rgb(0xffffff).with_alpha(4),
            );
        }
        if row > 0 {
            c.line(
                MAT_CARD.x + 8.0,
                top,
                MAT_CARD.right() - 8.0,
                top,
                1.0,
                Color::rgb(0x2a333d),
            );
        }
        draw_matrix_labels(c, MAT_LEFT_X, top, data.left.0);
        for col in 0..4 {
            draw_knob(
                c,
                MAT_LEFT_X + MAT_LABEL_W + MAT_COL_OFF[col],
                top + MAT_KNOB_CY,
                vals[n].norm,
                "",
                &vals[n].text,
                true,
                AMBER,
            );
            n += 1;
        }
        if let Some(right_row) = &data.right {
            draw_matrix_labels(c, MAT_RIGHT_X, top, right_row.0);
            for col in 0..4 {
                draw_knob(
                    c,
                    MAT_RIGHT_X + MAT_LABEL_W + MAT_COL_OFF[col],
                    top + MAT_KNOB_CY,
                    vals[n].norm,
                    "",
                    &vals[n].text,
                    true,
                    AMBER,
                );
                n += 1;
            }
        }
    }
}

fn draw_matrix_labels(c: &mut Canvas, x: f32, top: f32, dest: usize) {
    let name = DEST_NAMES[dest];
    let mut words = name.splitn(3, ' ');
    let osc = format!(
        "{} {}",
        words.next().unwrap_or(""),
        words.next().unwrap_or("")
    )
    .to_uppercase();
    let target = words.next().unwrap_or(name).to_uppercase();
    c.fill_rect(Rect::new(x + 10.0, top + 24.0, 3.0, 44.0), AMBER_DIM);
    c.text(SMALL, x + 22.0, top + 24.0, DIM, &osc);
    let font = c.fit_font(SUB, &target, MAT_LABEL_W - 30.0);
    c.text(font, x + 22.0, top + 39.0, TEXT, &target);
}

fn draw_env(c: &mut Canvas, r: Rect, env: &[Val], color: Color) {
    draw_inset(c, r, 4.0);
    c.text(TINY, r.x + 8.0, r.y + 4.0, FAINT, "ENVELOPE");

    let inner = Rect::new(r.x + 10.0, r.y + 16.0, r.w - 20.0, r.h - 24.0);
    let x0 = inner.x;
    let x1 = inner.right();
    let y0 = inner.bottom();
    let y1 = inner.y;
    let height = y0 - y1;

    let pre_w = 0.05 + 0.24 * ms_weight(env[0].plain, 2000.0);
    let att_w = 0.10 + 0.28 * ms_weight(env[1].plain, 2000.0);
    let hold_w = 0.03 + 0.15 * ms_weight(env[2].plain, 4000.0);
    let dec_w = 0.11 + 0.26 * ms_weight(env[3].plain, 4000.0);
    let sus_w = 0.18;
    let rel_w = 0.10 + 0.25 * ms_weight(env[5].plain, 4000.0);
    let total = pre_w + att_w + hold_w + dec_w + sus_w + rel_w;
    let span = (x1 - x0) / total;

    let pre_end = x0 + pre_w * span;
    let att_end = pre_end + att_w * span;
    let hold_end = att_end + hold_w * span;
    let dec_end = hold_end + dec_w * span;
    let sus_end = dec_end + sus_w * span;
    let sustain = env[4].plain.clamp(0.0, 1.0);
    let exp = 10f32.powf(-env[6].plain);

    for i in 1..4 {
        let y = y0 - height * i as f32 / 4.0;
        c.line(x0, y, x1, y, 1.0, Color::rgb(0x182028));
    }
    for x in [pre_end, att_end, hold_end, dec_end, sus_end] {
        c.line(x, y1, x, y0, 1.0, Color::rgb(0x182028));
    }

    let mut pts = vec![(x0, y0), (pre_end, y0)];
    for i in 1..=12 {
        let t = i as f32 / 12.0;
        let v = t.powf(exp);
        pts.push((pre_end + (att_end - pre_end) * t, y0 - height * v));
    }
    pts.push((hold_end, y1));
    for i in 1..=12 {
        let t = i as f32 / 12.0;
        let v = ((1.0 - t).powf(exp)).max(sustain);
        pts.push((hold_end + (dec_end - hold_end) * t, y0 - height * v));
    }
    pts.push((sus_end, y0 - height * sustain));
    for i in 1..=12 {
        let t = i as f32 / 12.0;
        let v = sustain * (1.0 - t).powf(exp);
        pts.push((sus_end + (x1 - sus_end) * t, y0 - height * v));
    }

    let mut fill = pts.clone();
    fill.push((x1, y0));
    fill.push((x0, y0));
    c.fill_polygon(&fill, color.with_alpha(22));
    c.polyline(&pts, 1.6, color);
    for point in [
        (pre_end, y0),
        (att_end, y1),
        (hold_end, y1),
        (dec_end, y0 - height * sustain),
    ] {
        c.fill_circle(point.0, point.1, 2.0, color);
    }
}

fn ms_weight(ms: f32, max: f32) -> f32 {
    ((ms.max(0.0) + 1.0).ln() / (max + 1.0).ln()).clamp(0.0, 1.0)
}

fn draw_knob(
    c: &mut Canvas,
    x: f32,
    y: f32,
    norm: f32,
    label: &str,
    text: &str,
    bipolar: bool,
    color: Color,
) {
    let n = norm.clamp(0.0, 1.0);
    let start = std::f32::consts::PI * 0.75;
    let sweep = std::f32::consts::PI * 1.5;
    let mid = start + sweep * 0.5;

    c.fill_circle(
        x + 1.0,
        y + 2.0,
        KNOB_VIS + 3.0,
        Color::rgb(0x05080b).with_alpha(120),
    );
    c.arc(
        x,
        y,
        KNOB_VIS + 4.5,
        start,
        sweep,
        1.4,
        Color::rgb(0x0b1015),
    );
    let angle = start + sweep * n;
    if bipolar {
        if (angle - mid).abs() > 0.01 {
            c.arc(
                x,
                y,
                KNOB_VIS + 4.5,
                mid.min(angle),
                (angle - mid).abs(),
                2.2,
                color,
            );
        }
        c.line(
            x + (KNOB_VIS + 2.0) * mid.cos(),
            y + (KNOB_VIS + 2.0) * mid.sin(),
            x + (KNOB_VIS + 6.5) * mid.cos(),
            y + (KNOB_VIS + 6.5) * mid.sin(),
            1.0,
            Color::rgb(0x9aa4af),
        );
    } else if n > 0.004 {
        c.arc(x, y, KNOB_VIS + 4.5, start, sweep * n, 2.2, color);
    }

    c.fill_circle(x, y, KNOB_VIS + 1.0, Color::rgb(0x070a0e));
    c.fill_rect_gradient(
        Rect::new(x - KNOB_VIS, y - KNOB_VIS, KNOB_VIS * 2.0, KNOB_VIS * 2.0),
        Color::rgb(0x46515d),
        Color::rgb(0x1a2027),
        KNOB_VIS,
    );
    c.stroke_circle(x, y, KNOB_VIS, 1.0, Color::rgb(0x0b0f14));
    c.fill_circle(x, y + 0.5, KNOB_VIS - 3.0, Color::rgb(0x242c35));
    c.arc(
        x,
        y,
        KNOB_VIS - 3.5,
        std::f32::consts::PI * 1.08,
        std::f32::consts::PI * 0.84,
        1.0,
        Color::rgb(0x5b6672).with_alpha(130),
    );
    c.fill_circle(x, y, 2.3, Color::rgb(0x11161c));
    c.line(
        x + 4.0 * angle.cos(),
        y + 4.0 * angle.sin(),
        x + (KNOB_VIS - 4.0) * angle.cos(),
        y + (KNOB_VIS - 4.0) * angle.sin(),
        2.4,
        AMBER_HI,
    );

    if !label.is_empty() {
        c.text_center(
            LABEL,
            Rect::new(x - 58.0, y + 27.0, 116.0, 12.0),
            DIM,
            label,
        );
    }
    c.text_center(
        SMALL,
        Rect::new(x - 58.0, y + 40.0, 116.0, 12.0),
        DIM.mix(color, 0.55),
        text,
    );
}

fn draw_toggle(c: &mut Canvas, r: Rect, on: bool, label: &str) {
    if on {
        c.fill_rect_gradient(r, Color::rgb(0x3c301f), Color::rgb(0x231c13), 3.0);
        c.stroke_rrect(r, 3.0, 1.0, AMBER_DIM);
    } else {
        c.fill_rect_gradient(r, Color::rgb(0x222a33), Color::rgb(0x161c23), 3.0);
        c.stroke_rrect(r, 3.0, 1.0, Color::rgb(0x39434e));
    }
    draw_led(c, r.x + 12.0, r.cy(), on, 3.2);
    let font = c.fit_font(LABEL, label, r.w - 24.0);
    c.text(
        font,
        r.x + 23.0,
        r.cy() - 6.0,
        if on { TEXT } else { DIM },
        label,
    );
}

fn draw_led(c: &mut Canvas, x: f32, y: f32, on: bool, radius: f32) {
    if on {
        c.fill_circle(x, y, radius + 4.0, AMBER.with_alpha(38));
        c.fill_circle(x, y, radius + 1.0, AMBER_DIM);
        c.fill_circle(x, y, radius, AMBER_HI);
        c.fill_circle(
            x - 1.0,
            y - 1.0,
            (radius * 0.35).max(1.0),
            Color::rgb(0xffefd0).with_alpha(190),
        );
    } else {
        c.fill_circle(x, y, radius, Color::rgb(0x0c1014));
        c.stroke_circle(x, y, radius, 1.0, LED_OFF);
        c.fill_circle(
            x - 0.8,
            y - 0.8,
            (radius * 0.30).max(1.0),
            Color::rgb(0x2b2319),
        );
    }
}

fn draw_step(c: &mut Canvas, r: Rect, label: &str, value: &str) {
    draw_inset(c, r, 4.0);
    c.text(TINY, r.x + 8.0, r.y + 4.0, DIM, label);
    let font = c.fit_font(BODY, value, r.w - 28.0);
    c.text(font, r.x + 8.0, r.y + 18.0, TEXT, value);
    let x = r.right() - 13.0;
    let y = r.cy();
    c.line(x - 3.0, y - 5.0, x, y - 2.0, 1.2, FAINT);
    c.line(x, y - 2.0, x + 3.0, y - 5.0, 1.2, FAINT);
    c.line(x - 3.0, y + 2.0, x, y + 5.0, 1.2, FAINT);
    c.line(x, y + 5.0, x + 3.0, y + 2.0, 1.2, FAINT);
}

fn paint_footer(c: &mut Canvas, page: usize) {
    c.line(26.0, 764.0, W as f32 - 26.0, 764.0, 1.0, LINE);
    let hint = if page == 0 {
        "DRAG KNOBS TO EDIT / RIGHT-CLICK RESETS / CLICK SELECTORS TO CYCLE"
    } else {
        "DRAG A MATRIX KNOB VERTICALLY / RIGHT-CLICK RESETS TO ZERO"
    };
    c.text(SMALL, 26.0, 773.0, DIM, hint);
    let info = if page == 0 {
        "16-VOICE POLY / STEREO OUT"
    } else {
        "AMOUNT RANGE -1.00 TO +1.00"
    };
    c.text_right(TINY, W as f32 - 26.0, 776.0, FAINT, info);
}

fn mat_cell(half_x: f32, top: f32, col: usize) -> Rect {
    let cx = half_x + MAT_LABEL_W + MAT_COL_OFF[col];
    Rect::new(cx - 53.5, top, 107.0, MAT_ROW_H)
}

fn knob_norm(center: f32, y: f32) -> f32 {
    (1.0 - (y - (center - KNOB_R)) / (KNOB_R * 2.0)).clamp(0.0, 1.0)
}
