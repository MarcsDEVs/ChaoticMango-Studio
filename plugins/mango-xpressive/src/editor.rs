// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Native editor for Mango Xpressive in the shape of LMMS Xpressive: a large waveform display, the
//! five expression tabs, an inset expression editor, the function palette, a compact silver control
//! rack and a two-octave preview keyboard. Text is edited in place; Enter compiles, Escape reverts.

use std::any::Any;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

use nih_plug::prelude::*;
use os_plugkit::gui::{self, keysym, Button, Input};
use os_plugkit::vals::Vals;
use os_ui::{Canvas, Color, Font, Rect};

use crate::engine::{self, CompileError, CompiledSet, Texts};
use crate::{Shared, XpressiveParams};

pub const W: u32 = 1180;
pub const H: u32 = 820;

const BG_TOP: Color = Color::rgb(0x1d232c);
const BG_BOTTOM: Color = Color::rgb(0x0f1217);
const PANEL_HI: Color = Color::rgb(0x313945);
const PANEL_LO: Color = Color::rgb(0x21262e);
const EDGE_HI: Color = Color::rgb(0x596473);
const EDGE_LO: Color = Color::rgb(0x0b0e13);
const INSET: Color = Color::rgb(0x090c10);
const GRID: Color = Color::rgb(0x18202a);
const GRID_CENTER: Color = Color::rgb(0x2c3743);
const TEXT: Color = Color::rgb(0xd9dde2);
const DIM: Color = Color::rgb(0x8b95a3);
const FAINT: Color = Color::rgb(0x5d6877);
const AMBER: Color = Color::rgb(0xe89a35);
const AMBER_HI: Color = Color::rgb(0xffd48a);
const AMBER_LO: Color = Color::rgb(0xa85a12);
const AMBER_INK: Color = Color::rgb(0xffe2ae);
const OUTPUT_TRACE: Color = Color::rgb(0x7cc4e8);
const LED_GREEN: Color = Color::rgb(0x9ad86b);
const LED_RED: Color = Color::rgb(0xff6152);
const SILVER_HI: Color = Color::rgb(0xdadcd8);
const SILVER_LO: Color = Color::rgb(0x9fa39f);
const SILVER_EDGE: Color = Color::rgb(0x555956);
const SILVER_INK: Color = Color::rgb(0x24272a);
const LINE: Color = Color::rgb(0x39424d);
const ERROR: Color = Color::rgb(0xff8a66);

const TINY: Font = Font::new(9);
const SMALL: Font = Font::new(10);
const BODY: Font = Font::condensed(12, 8);
const LABEL: Font = Font::new(11);
const BOLD: Font = Font::new(11).bold();
const TITLE: Font = Font::new(24).bold();
const KNOB_R: f32 = 20.0;

const TABS: [&str; 5] = ["W1", "W2", "W3", "O1", "O2"];
const TOKENS: [&str; 17] = [
    "sinew(",
    "trianglew(",
    "saww(",
    "squarew(",
    "moogsaww(",
    "expw(",
    "W1(",
    "W2(",
    "W3(",
    "integrate(",
    "last(",
    "randv(",
    "randsv(",
    "cent(",
    "semitone(",
    "2^",
    "pi",
];

const MACROS: [(&str, &str); 3] = [("a1", "A1"), ("a2", "A2"), ("a3", "A3")];
const PANS: [(&str, &str); 2] = [("pan1", "PN 1"), ("pan2", "PN 2")];

const LEFT_X: f32 = 16.0;
const LEFT_W: f32 = 796.0;
const RACK_X: f32 = 824.0;
const RACK_W: f32 = 340.0;
const KNOB_X: f32 = 862.0;
const PLATE_X: f32 = 892.0;
const PLATE_W: f32 = 158.0;
const VALUE_X: f32 = 1058.0;
const VALUE_W: f32 = 90.0;
const WAVE_ROW_W: f32 = 256.0;

const A1_Y: f32 = 148.0;
const A2_Y: f32 = 200.0;
const A3_Y: f32 = 252.0;
const PAN1_Y: f32 = 328.0;
const PAN2_Y: f32 = 380.0;
const REL_Y: f32 = 456.0;
const SMOOTH_Y: f32 = 532.0;

const KB: Rect = Rect::new(20.0, 708.0, 788.0, 76.0);
const KB_WHITE: usize = 14;

pub struct XpressiveEditor {
    params: Arc<XpressiveParams>,
    shared: Arc<Shared>,
    scale: AtomicU32,
    slot: gui::Slot,
}

impl XpressiveEditor {
    pub fn new(params: Arc<XpressiveParams>, shared: Arc<Shared>) -> Self {
        Self {
            params,
            shared,
            scale: AtomicU32::new(1.0f32.to_bits()),
            slot: Default::default(),
        }
    }
}

impl Editor for XpressiveEditor {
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
            let texts = params.texts.read().map(|t| t.clone()).unwrap_or_default();
            let (smooth, interp) = params.wave_options();
            let (compiled, errors) = engine::build(&texts, smooth, interp);
            if let Ok(mut slot) = shared.compiled.lock() {
                *slot = Some(compiled.clone());
            }
            let drafts = std::array::from_fn(|i| texts.get(i).chars().collect());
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
                drafts,
                cursor: 0,
                focus: false,
                selected: 0,
                compiled,
                errors,
                graph: Vec::new(),
                dragging: None,
                held_key: None,
                dirty: true,
                external_hash: 0,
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
    params: Arc<XpressiveParams>,
    shared: Arc<Shared>,
    context: Arc<dyn GuiContext>,
    vals: Option<Vals>,
    drafts: [Vec<char>; 5],
    cursor: usize,
    focus: bool,
    selected: usize,
    compiled: CompiledSet,
    errors: [Option<CompileError>; 5],
    graph: Vec<f32>,
    dragging: Option<&'static str>,
    held_key: Option<u8>,
    dirty: bool,
    external_hash: u64,
}

struct Row {
    label: &'static str,
    y: f32,
    norm: f32,
    text: String,
}

impl Window {
    fn run(mut self) {
        self.external_hash = self.current_hash();
        while let Some(input) = self.window.next() {
            match input {
                Input::Expose => self.dirty = true,
                Input::Tick => {
                    self.poll();
                    self.dirty = true;
                }
                Input::Down { x, y, btn, .. } => {
                    self.down(x / self.scale, y / self.scale, btn == Button::Right)
                }
                Input::Move { y, .. } => self.moved(y / self.scale),
                Input::Up { .. } => {
                    if let Some(id) = self.dragging.take() {
                        if let Some(v) = &mut self.vals {
                            v.end(id);
                        }
                    }
                    if let Some(note) = self.held_key.take() {
                        if let Ok(mut q) = self.shared.previews.lock() {
                            q.push((note, false));
                        }
                    }
                }
                Input::Key { sym, text } => self.key(sym, text),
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

    fn texts(&self) -> Texts {
        let s = |i: usize| self.drafts[i].iter().collect::<String>();
        Texts {
            w1: s(0),
            w2: s(1),
            w3: s(2),
            o1: s(3),
            o2: s(4),
        }
    }

    fn current_hash(&self) -> u64 {
        self.params
            .texts
            .read()
            .map(|t| texts_hash(&t))
            .unwrap_or(0)
    }

    fn load_drafts(&mut self, texts: &Texts) {
        for i in 0..5 {
            self.drafts[i] = texts.get(i).chars().collect();
        }
        self.cursor = self.cursor.min(self.drafts[self.selected].len());
    }

    fn rebuild(&mut self) {
        let texts = self.texts();
        let (smooth, interp) = self.params.wave_options();
        let (compiled, errors) = engine::build(&texts, smooth, interp);
        if let Ok(mut slot) = self.shared.compiled.lock() {
            *slot = Some(compiled.clone());
        }
        self.compiled = compiled;
        self.errors = errors;
        self.graph.clear();
    }

    fn commit(&mut self) {
        let texts = self.texts();
        if let Ok(mut t) = self.params.texts.write() {
            *t = texts;
        }
        self.external_hash = self.current_hash();
        self.rebuild();
        self.dirty = true;
    }

    fn poll(&mut self) {
        let changed = if let Ok(t) = self.params.texts.try_read() {
            let h = texts_hash(&t);
            if h != self.external_hash {
                self.external_hash = h;
                (!self.focus).then(|| t.clone())
            } else {
                None
            }
        } else {
            None
        };
        if let Some(t) = changed {
            self.load_drafts(&t);
            self.rebuild();
        }
    }

    fn select(&mut self, index: usize) {
        if self.selected != index {
            self.selected = index;
            self.cursor = self.drafts[index].len();
            self.graph.clear();
            self.dirty = true;
        }
    }

    fn key(&mut self, sym: u32, text: Option<char>) {
        if !self.focus {
            return;
        }
        let len = self.drafts[self.selected].len();
        self.cursor = self.cursor.min(len);
        match sym {
            keysym::BACKSPACE => {
                if self.cursor > 0 {
                    self.cursor -= 1;
                    self.drafts[self.selected].remove(self.cursor);
                }
            }
            keysym::DELETE => {
                if self.cursor < len {
                    self.drafts[self.selected].remove(self.cursor);
                }
            }
            keysym::LEFT => self.cursor = self.cursor.saturating_sub(1),
            keysym::RIGHT => self.cursor = (self.cursor + 1).min(len),
            keysym::HOME => self.cursor = 0,
            keysym::END => self.cursor = len,
            keysym::RETURN | keysym::KP_ENTER => {
                self.commit();
                self.focus = false;
            }
            keysym::ESCAPE => {
                if let Ok(t) = self.params.texts.read() {
                    self.drafts[self.selected] = t.get(self.selected).chars().collect();
                }
                self.cursor = self.drafts[self.selected].len();
                self.focus = false;
            }
            _ => {
                if let Some(c) = text {
                    if !c.is_control() && self.drafts[self.selected].len() < engine::MAX_TEXT {
                        self.drafts[self.selected].insert(self.cursor, c);
                        self.cursor += 1;
                    }
                }
            }
        }
        self.dirty = true;
    }

    fn down(&mut self, x: f32, y: f32, _right: bool) {
        for i in 0..5 {
            if tab_rect(i).contains(x, y) {
                self.focus = false;
                self.select(i);
                return;
            }
        }
        if rect_compile().contains(x, y) {
            self.commit();
            return;
        }
        if rect_reset().contains(x, y) {
            let defaults = Texts::default();
            self.drafts[self.selected] = defaults.get(self.selected).chars().collect();
            self.cursor = self.drafts[self.selected].len();
            self.commit();
            return;
        }
        if rect_expr().contains(x, y) {
            self.focus = true;
            self.cursor = self.cursor_at(x);
            self.dirty = true;
            return;
        }
        self.focus = false;
        if self.selected < 3 && rect_interp().contains(x, y) {
            let id = ["i1", "i2", "i3"][self.selected];
            let v = {
                let vals = self.vals();
                vals.plain(id)
            };
            self.vals().edit_plain(id, if v > 0.5 { 0.0 } else { 1.0 });
            self.rebuild();
            self.dirty = true;
            return;
        }
        if let Some(id) = self.knob_at(x, y) {
            self.begin_knob(id, y);
            return;
        }
        for (i, token) in TOKENS.iter().enumerate() {
            let r = token_rect(i);
            if r.contains(x, y) {
                for c in token.chars() {
                    if self.drafts[self.selected].len() < engine::MAX_TEXT {
                        self.drafts[self.selected].insert(self.cursor, c);
                        self.cursor += 1;
                    }
                }
                self.dirty = true;
                return;
            }
        }
        if KB.contains(x, y) {
            if let Some(note) = keyboard_note(x, y) {
                if let Some(old) = self.held_key.take() {
                    if let Ok(mut q) = self.shared.previews.lock() {
                        q.push((old, false));
                    }
                }
                if let Ok(mut q) = self.shared.previews.lock() {
                    q.push((note, true));
                }
                self.held_key = Some(note);
                self.dirty = true;
            }
        }
    }

    fn begin_knob(&mut self, id: &'static str, y: f32) {
        let center = self.knob_center(id).unwrap_or(y);
        let v = self.vals();
        v.begin(id);
        v.set(id, knob_norm(center, y));
        self.dragging = Some(id);
        self.dirty = true;
    }

    fn moved(&mut self, y: f32) {
        if let Some(id) = self.dragging {
            if let Some(center) = self.knob_center(id) {
                if let Some(v) = &mut self.vals {
                    v.set(id, knob_norm(center, y));
                }
                if matches!(id, "s1" | "s2" | "s3") {
                    self.rebuild();
                }
                self.dirty = true;
            }
        }
    }

    fn knob_center(&self, id: &str) -> Option<f32> {
        match id {
            "a1" => Some(A1_Y),
            "a2" => Some(A2_Y),
            "a3" => Some(A3_Y),
            "pan1" => Some(PAN1_Y),
            "pan2" => Some(PAN2_Y),
            "rel" => Some(REL_Y),
            "s1" | "s2" | "s3" => Some(SMOOTH_Y),
            _ => None,
        }
    }

    fn knob_at(&mut self, x: f32, y: f32) -> Option<&'static str> {
        if self.selected < 3 && row_hit(SMOOTH_Y).contains(x, y) {
            return Some(["s1", "s2", "s3"][self.selected]);
        }
        for (i, (id, _)) in MACROS.iter().enumerate() {
            if row_hit(macro_y(i)).contains(x, y) {
                return Some(id);
            }
        }
        for (i, (id, _)) in PANS.iter().enumerate() {
            if row_hit(pan_y(i)).contains(x, y) {
                return Some(id);
            }
        }
        if row_hit(REL_Y).contains(x, y) {
            return Some("rel");
        }
        None
    }

    fn cursor_at(&mut self, x: f32) -> usize {
        let start = rect_expr().x + 12.0;
        let mut best = 0;
        let mut best_d = f32::MAX;
        let mut prefix = String::new();
        for (i, c) in self.drafts[self.selected].iter().enumerate() {
            let w = self.canvas.text_width(BODY, &prefix);
            let d = (start + w - x).abs();
            if d < best_d {
                best_d = d;
                best = i;
            }
            prefix.push(*c);
        }
        if (start + self.canvas.text_width(BODY, &prefix) - x).abs() < best_d {
            best = self.drafts[self.selected].len();
        }
        best
    }

    fn paint(&mut self) {
        self.dirty = false;
        if self.graph.len() != 400 {
            self.graph = engine::preview(&self.compiled, self.selected, 400);
        }
        let selected = self.selected;
        let text: String = self.drafts[selected].iter().collect();
        let cursor_text: String = self.drafts[selected]
            [..self.cursor.min(self.drafts[selected].len())]
            .iter()
            .collect();
        let error = self.errors[selected].map(|e| format!("{} at byte {}", e.message, e.pos));

        let mut rows = Vec::new();
        for (i, (id, label)) in MACROS.iter().enumerate() {
            let (norm, text) = {
                let v = self.vals();
                (v.norm(id), v.text(id))
            };
            rows.push(Row {
                label,
                y: macro_y(i),
                norm,
                text,
            });
        }
        for (i, (id, label)) in PANS.iter().enumerate() {
            let (norm, text) = {
                let v = self.vals();
                (v.norm(id), v.text(id))
            };
            rows.push(Row {
                label,
                y: pan_y(i),
                norm,
                text,
            });
        }
        let (norm, value) = {
            let v = self.vals();
            (v.norm("rel"), v.text("rel"))
        };
        rows.push(Row {
            label: "REL",
            y: REL_Y,
            norm,
            text: value,
        });

        let smooth = (selected < 3).then(|| {
            let id = ["s1", "s2", "s3"][selected];
            let (norm, text) = {
                let v = self.vals();
                (v.norm(id), v.text(id))
            };
            Row {
                label: "SMOOTH",
                y: SMOOTH_Y,
                norm,
                text,
            }
        });
        let interp = if selected < 3 {
            let id = ["i1", "i2", "i3"][selected];
            let v = self.vals();
            v.plain(id) > 0.5
        } else {
            false
        };

        let c = &mut self.canvas;
        c.begin_frame(None);
        c.clear(BG_BOTTOM);
        paint_backdrop(c);
        paint_header(c);
        paint_oscillator(c, selected, &self.graph);
        paint_expr(
            c,
            selected,
            self.focus,
            &text,
            &cursor_text,
            error.as_deref(),
        );
        paint_tokens(c);
        paint_keyboard(c, self.held_key);
        paint_rack(c, selected, &rows, smooth.as_ref(), interp, &self.errors);
        c.text(
            TINY,
            18.0,
            802.0,
            FAINT,
            "Enter compiles  |  Esc reverts  |  drag knobs  |  click keys to audition",
        );
        c.text_right(
            TINY,
            1162.0,
            802.0,
            FAINT,
            "LMMS-style expression synthesizer",
        );
        self.present();
    }
}

impl Window {
    fn present(&mut self) {
        let len = (self.size.0 * self.size.1) as usize;
        if self.buffer.len() != len {
            self.buffer.resize(len, 0);
        }
        self.canvas.copy_to_xrgb(&mut self.buffer);
        self.window.blit(&self.buffer, self.size.0, self.size.1);
    }
}

fn paint_backdrop(c: &mut Canvas) {
    c.fill_rect_gradient(
        Rect::new(0.0, 0.0, W as f32, H as f32),
        BG_TOP,
        BG_BOTTOM,
        0.0,
    );
    c.stroke_rrect(
        Rect::new(0.5, 0.5, W as f32 - 1.0, H as f32 - 1.0),
        0.0,
        2.0,
        EDGE_LO,
    );
    c.line(1.0, 1.0, W as f32 - 1.0, 1.0, 1.0, EDGE_HI.with_alpha(90));
}

fn paint_panel(c: &mut Canvas, r: Rect) {
    c.fill_rrect(
        Rect::new(r.x + 1.0, r.y + 2.0, r.w, r.h),
        5.0,
        Color::rgb(0x07090d).with_alpha(130),
    );
    c.fill_rect_gradient(r, PANEL_HI, PANEL_LO, 5.0);
    c.stroke_rrect(r, 5.0, 1.0, EDGE_LO);
    c.line(
        r.x + 5.0,
        r.y + 0.5,
        r.right() - 5.0,
        r.y + 0.5,
        1.0,
        EDGE_HI.with_alpha(150),
    );
}

fn paint_inset(c: &mut Canvas, r: Rect) {
    c.fill_rrect(r, 4.0, Color::rgb(0x05070a));
    c.fill_rrect(r.inset(2.0), 3.0, INSET);
    c.stroke_rrect(r, 4.0, 2.0, EDGE_LO);
    c.line(
        r.x + 4.0,
        r.bottom() - 1.0,
        r.right() - 4.0,
        r.bottom() - 1.0,
        1.0,
        EDGE_HI.with_alpha(65),
    );
}

fn paint_header(c: &mut Canvas) {
    let r = Rect::new(16.0, 12.0, W as f32 - 32.0, 48.0);
    paint_panel(c, r);
    let title_w = c.text_width(TITLE, "Xpressive");
    c.text(TITLE, 28.0, 18.0, TEXT, "Xpressive");
    c.line(28.0, 44.0, 28.0 + title_w, 44.0, 2.0, AMBER);

    let tag = Rect::new(34.0 + title_w, 25.0, 46.0, 18.0);
    paint_silver(c, tag);
    c.text_center(TINY, tag, SILVER_INK, "LMMS");
    c.text(
        SMALL,
        tag.right() + 12.0,
        25.0,
        DIM,
        "expression synthesizer",
    );

    c.text_right(TINY, 1072.0, 25.0, FAINT, "THREE WAVE TABLES / TWO OUTPUTS");
    let wave = [
        (1084.0, 39.0),
        (1094.0, 24.0),
        (1104.0, 35.0),
        (1114.0, 19.0),
        (1124.0, 33.0),
        (1134.0, 27.0),
        (1144.0, 36.0),
    ];
    c.line(1084.0, 45.0, 1146.0, 45.0, 1.0, LINE);
    c.polyline(&wave, 1.8, AMBER);
}

fn paint_silver(c: &mut Canvas, r: Rect) {
    c.fill_rrect(
        Rect::new(r.x + 1.0, r.y + 1.0, r.w, r.h),
        3.0,
        Color::rgb(0x0b0e12).with_alpha(110),
    );
    c.fill_rect_gradient(r, SILVER_HI, SILVER_LO, 3.0);
    c.stroke_rrect(r, 3.0, 1.0, SILVER_EDGE);
    c.line(
        r.x + 3.0,
        r.y + 1.0,
        r.right() - 3.0,
        r.y + 1.0,
        1.0,
        Color::rgb(0xf4f5f1),
    );
}

fn paint_oscillator(c: &mut Canvas, selected: usize, graph: &[f32]) {
    paint_panel(c, Rect::new(LEFT_X, 68.0, LEFT_W, 300.0));
    c.text(BOLD, 28.0, 80.0, AMBER, "OSCILLATOR");
    c.text_right(TINY, 804.0, 82.0, FAINT, "SIGNAL DISPLAY");

    for (i, name) in TABS.iter().enumerate() {
        paint_tab(c, tab_rect(i), name, i == selected);
    }
    let scope = if selected < 3 {
        format!("{} WAVE TABLE - 4096 SAMPLES", TABS[selected])
    } else {
        format!("{} OUTPUT EXPRESSION - FIRST SECOND AT A4", TABS[selected])
    };
    c.text_right(SMALL, 804.0, 100.0, DIM, &scope);
    paint_graph(c, selected, graph);
}

fn paint_tab(c: &mut Canvas, r: Rect, label: &str, selected: bool) {
    if selected {
        c.fill_rect_gradient(r, Color::rgb(0x55411d), Color::rgb(0x2b2313), 3.0);
        c.stroke_rrect(r, 3.0, 1.0, AMBER);
        c.line(
            r.x + 4.0,
            r.bottom() - 2.0,
            r.right() - 4.0,
            r.bottom() - 2.0,
            2.0,
            AMBER,
        );
    } else {
        c.fill_rect_gradient(r, Color::rgb(0x3a424d), Color::rgb(0x242a32), 3.0);
        c.stroke_rrect(r, 3.0, 1.0, EDGE_LO);
        c.line(
            r.x + 4.0,
            r.y + 0.5,
            r.right() - 4.0,
            r.y + 0.5,
            1.0,
            EDGE_HI.with_alpha(110),
        );
    }
    paint_led(
        c,
        r.x + 11.0,
        r.cy(),
        selected,
        if selected { AMBER } else { FAINT },
    );
    let color = if selected { AMBER_INK } else { DIM };
    c.text_center(
        BOLD,
        Rect::new(r.x + 16.0, r.y, r.w - 18.0, r.h),
        color,
        label,
    );
}

fn paint_graph(c: &mut Canvas, selected: usize, graph: &[f32]) {
    let r = Rect::new(24.0, 124.0, LEFT_W - 16.0, 236.0);
    paint_inset(c, r);
    let inner = Rect::new(r.x + 10.0, r.y + 8.0, r.w - 20.0, r.h - 16.0);
    let color = if selected < 3 { AMBER } else { OUTPUT_TRACE };

    c.push_clip(inner);
    for i in 1..8 {
        let x = inner.x + inner.w * i as f32 / 8.0;
        c.line(x, inner.y, x, inner.bottom(), 1.0, GRID);
    }
    for i in 1..4 {
        let y = inner.y + inner.h * i as f32 / 4.0;
        c.line(inner.x, y, inner.right(), y, 1.0, GRID);
    }
    c.line(
        inner.x,
        inner.cy(),
        inner.right(),
        inner.cy(),
        1.0,
        GRID_CENTER,
    );

    let n = graph.len().max(2);
    let mut pts = Vec::with_capacity(n);
    for (i, v) in graph.iter().enumerate() {
        let v = if v.is_finite() { *v } else { 0.0 };
        let x = inner.x + i as f32 / (n - 1) as f32 * inner.w;
        let y = inner.cy() - v.clamp(-1.0, 1.0) * (inner.h * 0.40);
        pts.push((x, y));
    }
    if pts.len() > 1 {
        let mut fill = pts.clone();
        fill.push((inner.right(), inner.cy()));
        fill.push((inner.x, inner.cy()));
        c.fill_polygon(&fill, color.with_alpha(24));
        c.polyline(&pts, 5.0, color.with_alpha(34));
        c.polyline(&pts, 1.8, color);
    }
    c.pop_clip();

    let right = r.right() - 8.0;
    c.text_right(TINY, right, r.y + 8.0, FAINT, "+1");
    c.text_right(TINY, right, r.cy() - 5.0, FAINT, "0");
    c.text_right(TINY, right, r.bottom() - 18.0, FAINT, "-1");
    let corner = if selected < 3 {
        "4096 SAMPLES"
    } else {
        "1 SECOND @ A4"
    };
    c.text(TINY, r.x + 8.0, r.bottom() - 18.0, FAINT, corner);
}

fn paint_expr(
    c: &mut Canvas,
    selected: usize,
    focus: bool,
    text: &str,
    cursor_text: &str,
    error: Option<&str>,
) {
    paint_panel(c, Rect::new(LEFT_X, 376.0, LEFT_W, 214.0));
    c.text(BOLD, 28.0, 384.0, AMBER, "EXPRESSION");
    let ok = error.is_none();
    paint_led(c, 136.0, 390.0, true, if ok { LED_GREEN } else { LED_RED });
    c.text(
        TINY,
        148.0,
        384.0,
        if ok { LED_GREEN } else { ERROR },
        if ok { "VALID" } else { "ERROR" },
    );
    let scope = format!(
        "{} - {}",
        TABS[selected],
        if selected < 3 {
            "WAVE TABLE"
        } else {
            "OUTPUT FORMULA"
        }
    );
    c.text_right(SMALL, 592.0, 385.0, DIM, &scope);

    paint_button(c, rect_compile(), "COMPILE", true);
    paint_button(c, rect_reset(), "DEFAULT", false);

    let r = rect_expr();
    c.fill_rrect(r, 4.0, Color::rgb(0x05070a));
    c.fill_rrect(r.inset(2.0), 3.0, INSET);
    c.stroke_rrect(r, 4.0, 1.0, if focus { AMBER } else { EDGE_LO });
    if focus {
        c.stroke_rrect(r.inset(2.0), 3.0, 1.0, AMBER.with_alpha(70));
    }

    let cursor_x = c.text_width(BODY, cursor_text);
    let avail = r.w - 24.0;
    let scroll = (cursor_x - avail + 12.0).max(0.0);
    c.push_clip(Rect::new(r.x + 6.0, r.y + 20.0, r.w - 12.0, 34.0));
    c.text(BODY, r.x + 12.0 - scroll, r.y + 26.0, TEXT, text);
    if focus {
        let x = r.x + 12.0 + cursor_x - scroll;
        c.line(x, r.y + 23.0, x, r.y + 43.0, 1.5, AMBER);
    }
    c.pop_clip();

    if let Some(e) = error {
        c.text(TINY, r.x + 12.0, r.y + 78.0, ERROR, e);
    } else {
        c.text(
            TINY,
            r.x + 12.0,
            r.y + 88.0,
            FAINT,
            "t  f  rel  trel  key  bnote  srate  v  tempo  A1 A2 A3",
        );
    }

    c.text(
        TINY,
        28.0,
        548.0,
        DIM,
        "wave expressions use t and srate; output expressions get every variable and the three tables",
    );
    c.text(
        TINY,
        28.0,
        562.0,
        FAINT,
        "functions: W1() W2() W3() integrate() last() randv() randsv() cent() semitone()",
    );
}

fn paint_tokens(c: &mut Canvas) {
    paint_panel(c, Rect::new(LEFT_X, 596.0, LEFT_W, 82.0));
    c.text(BOLD, 24.0, 604.0, AMBER, "FUNCTION PALETTE");
    c.text_right(TINY, 804.0, 606.0, FAINT, "click to insert at the cursor");
    for (i, token) in TOKENS.iter().enumerate() {
        let r = token_rect(i);
        c.fill_rect_gradient(r, Color::rgb(0x3a424d), Color::rgb(0x252b33), 2.0);
        c.stroke_rrect(r, 2.0, 1.0, EDGE_LO);
        c.line(
            r.x + 2.0,
            r.y + 0.5,
            r.right() - 2.0,
            r.y + 0.5,
            1.0,
            EDGE_HI.with_alpha(95),
        );
        c.text_center(TINY, r, TEXT, token);
    }
}

fn paint_keyboard(c: &mut Canvas, held_key: Option<u8>) {
    paint_panel(c, Rect::new(LEFT_X, 686.0, LEFT_W, 106.0));
    c.text(BOLD, 24.0, 692.0, AMBER, "PREVIEW");
    c.text_right(TINY, 804.0, 694.0, FAINT, "C3 - B4");
    c.fill_rrect(
        Rect::new(18.0, 704.0, 792.0, 84.0),
        2.0,
        Color::rgb(0x070a0e),
    );

    let ww = KB.w / KB_WHITE as f32;
    for i in 0..KB_WHITE {
        let x = KB.x + i as f32 * ww;
        let pressed = held_key == Some(white_note(i));
        let r = Rect::new(x + 0.5, KB.y, ww - 1.0, KB.h);
        if pressed {
            c.fill_rect_gradient(r, Color::rgb(0xffd48a), Color::rgb(0xd99a43), 1.0);
        } else {
            c.fill_rect_gradient(r, Color::rgb(0xe7e5da), Color::rgb(0xb9b8ae), 1.0);
        }
        c.stroke_rrect(r, 1.0, 1.0, Color::rgb(0x282d33));
        c.line(
            r.x + 1.0,
            r.bottom() - 1.0,
            r.right() - 1.0,
            r.bottom() - 1.0,
            1.0,
            Color::rgb(0x7d7c74),
        );
        if i % 7 == 0 {
            let name = format!("C{}", 3 + i / 7);
            c.text(
                TINY,
                x + 5.0,
                KB.bottom() - 14.0,
                Color::rgb(0x4a4d50),
                &name,
            );
        }
    }
    for i in 0..KB_WHITE {
        if let Some(note) = black_after(i) {
            let bx = KB.x + (i + 1) as f32 * ww - ww * 0.30;
            let pressed = held_key == Some(note);
            let r = Rect::new(bx, KB.y, ww * 0.60, KB.h * 0.62);
            c.fill_rrect(
                Rect::new(r.x + 1.0, r.y + 2.0, r.w, r.h),
                2.0,
                Color::rgb(0x04060a).with_alpha(150),
            );
            if pressed {
                c.fill_rect_gradient(r, Color::rgb(0xbc7c2b), Color::rgb(0x6e4313), 2.0);
            } else {
                c.fill_rect_gradient(r, Color::rgb(0x2c333c), Color::rgb(0x10141a), 2.0);
            }
            c.stroke_rrect(r, 2.0, 1.0, Color::rgb(0x05070a));
            c.line(
                r.x + 2.0,
                r.y + 1.0,
                r.right() - 2.0,
                r.y + 1.0,
                1.0,
                EDGE_HI.with_alpha(75),
            );
        }
    }
}

fn paint_rack(
    c: &mut Canvas,
    selected: usize,
    rows: &[Row],
    smooth: Option<&Row>,
    interp: bool,
    errors: &[Option<CompileError>; 5],
) {
    paint_panel(c, Rect::new(RACK_X, 68.0, RACK_W, 724.0));
    c.text(BOLD, 840.0, 80.0, AMBER, "CONTROLS");
    c.text_right(TINY, 1150.0, 82.0, FAINT, "XPRESSIVE");

    section(c, 838.0, 108.0, 1150.0, "GENERAL PURPOSE");
    for row in rows.iter().take(3) {
        control_row(c, row);
    }

    section(c, 838.0, 288.0, 1150.0, "EFFECTS");
    for row in rows.iter().skip(3).take(2) {
        control_row(c, row);
    }

    section(c, 838.0, 416.0, 1150.0, "AMP ENVELOPE");
    if let Some(row) = rows.get(5) {
        control_row(c, row);
    }

    section(c, 838.0, 492.0, 1150.0, "FILTER / SHAPING");
    if let Some(row) = smooth {
        control_row(c, row);
        let r = rect_interp();
        c.fill_rrect(r, 3.0, Color::rgb(0x171c23));
        c.stroke_rrect(r, 3.0, 1.0, EDGE_LO);
        paint_led(c, r.x + 15.0, r.cy(), interp, LED_GREEN);
        c.text(
            BOLD,
            r.x + 28.0,
            r.y + 8.0,
            if interp { TEXT } else { DIM },
            "INTERPOLATE",
        );
        c.text_right(
            TINY,
            r.right() - 10.0,
            r.y + 10.0,
            if interp { LED_GREEN } else { FAINT },
            if interp { "ON" } else { "OFF" },
        );
    } else {
        let r = Rect::new(838.0, 514.0, 312.0, 70.0);
        c.fill_rrect(r, 3.0, Color::rgb(0x171c23));
        c.stroke_rrect(r, 3.0, 1.0, EDGE_LO);
        c.text(
            TINY,
            r.x + 12.0,
            r.y + 10.0,
            DIM,
            "Smoothness and interpolation",
        );
        c.text(TINY, r.x + 12.0, r.y + 28.0, DIM, "apply to W1, W2 and W3.");
        c.text(
            TINY,
            r.x + 12.0,
            r.y + 48.0,
            FAINT,
            "Select a wave table to edit.",
        );
    }

    section(c, 838.0, 600.0, 1150.0, "EXPRESSION STATUS");
    for (i, name) in TABS.iter().enumerate() {
        let y = 624.0 + i as f32 * 22.0;
        let row = Rect::new(838.0, y - 2.0, 312.0, 18.0);
        if i == selected {
            c.fill_rrect(row, 2.0, Color::rgb(0x1a2027));
            c.fill_rect(Rect::new(row.x, row.y, 2.0, row.h), AMBER);
        }
        let error = errors[i].is_some();
        paint_led(
            c,
            row.x + 12.0,
            row.cy(),
            true,
            if error { LED_RED } else { LED_GREEN },
        );
        let kind = if i < 3 { "WAVE" } else { "OUT" };
        let label = format!("{} {}", name, kind);
        c.text(
            SMALL,
            row.x + 24.0,
            row.y + 3.0,
            if i == selected { TEXT } else { DIM },
            &label,
        );
        c.text_right(
            TINY,
            row.right() - 8.0,
            row.y + 5.0,
            if error { ERROR } else { FAINT },
            if error { "ERROR" } else { "OK" },
        );
    }
    c.text(
        TINY,
        840.0,
        748.0,
        FAINT,
        "A1-A3 are live variables in O1/O2.",
    );
    c.text(
        TINY,
        840.0,
        762.0,
        FAINT,
        "Edits rebuild the tables when compiled.",
    );
}

fn section(c: &mut Canvas, x: f32, y: f32, right: f32, text: &str) {
    let cy = y + 5.0;
    c.fill_polygon(
        &[
            (x, cy),
            (x + 3.0, cy - 3.0),
            (x + 6.0, cy),
            (x + 3.0, cy + 3.0),
        ],
        AMBER,
    );
    c.text(SMALL, x + 10.0, y, AMBER, text);
    let w = c.text_width(SMALL, text);
    c.line(x + 18.0 + w, y + 6.0, right, y + 6.0, 1.0, LINE);
}

fn control_row(c: &mut Canvas, row: &Row) {
    draw_knob(c, KNOB_X, row.y, row.norm);
    let plate = Rect::new(PLATE_X, row.y - 13.0, PLATE_W, 26.0);
    paint_silver(c, plate);
    let label_y = plate.y + (plate.h - c.line_height(LABEL)) / 2.0;
    c.text(LABEL, plate.x + 12.0, label_y, SILVER_INK, row.label);
    let value = Rect::new(VALUE_X, row.y - 12.0, VALUE_W, 24.0);
    c.fill_rrect(value, 3.0, Color::rgb(0x0b0f14));
    c.stroke_rrect(value, 3.0, 1.0, EDGE_LO);
    let ty = value.y + (value.h - c.line_height(SMALL)) / 2.0;
    c.text_right(SMALL, value.right() - 8.0, ty, TEXT, &row.text);
}

fn paint_button(c: &mut Canvas, r: Rect, label: &str, accent: bool) {
    let (top, bottom, edge) = if accent {
        (Color::rgb(0x6b4a1d), Color::rgb(0x45300f), AMBER)
    } else {
        (Color::rgb(0x3a424d), Color::rgb(0x242a32), EDGE_HI)
    };
    c.fill_rect_gradient(r, top, bottom, 3.0);
    c.stroke_rrect(r, 3.0, 1.0, edge);
    c.line(
        r.x + 3.0,
        r.y + 0.5,
        r.right() - 3.0,
        r.y + 0.5,
        1.0,
        if accent {
            AMBER_HI.with_alpha(150)
        } else {
            EDGE_HI.with_alpha(110)
        },
    );
    c.text_center(BOLD, r, if accent { AMBER_INK } else { TEXT }, label);
}

fn paint_led(c: &mut Canvas, x: f32, y: f32, on: bool, color: Color) {
    if on {
        c.fill_circle(x, y, 7.0, color.with_alpha(26));
        c.fill_circle(x, y, 5.0, color.with_alpha(58));
    }
    c.fill_circle(x, y, 4.0, if on { color } else { Color::rgb(0x2a323b) });
    c.stroke_circle(x, y, 4.0, 1.0, Color::rgb(0x07090d));
    if on {
        c.fill_circle(x - 1.0, y - 1.0, 1.5, Color::rgb(0xffffff).with_alpha(140));
    } else {
        c.fill_circle(x - 1.0, y - 1.0, 1.0, Color::rgb(0x5c6674).with_alpha(90));
    }
}

fn draw_knob(c: &mut Canvas, x: f32, y: f32, n: f32) {
    let n = n.clamp(0.0, 1.0);
    c.fill_circle(
        x + 1.5,
        y + 2.0,
        KNOB_R + 1.0,
        Color::rgb(0x04060a).with_alpha(150),
    );
    c.fill_circle(x, y, KNOB_R, Color::rgb(0x11161c));
    c.fill_circle(x, y, KNOB_R - 1.5, AMBER_LO);
    c.fill_circle(x - 1.5, y - 2.0, KNOB_R - 4.0, AMBER);
    c.fill_circle(x - 3.0, y - 4.5, KNOB_R - 9.0, AMBER_HI.with_alpha(125));
    c.stroke_circle(x, y, KNOB_R, 1.0, Color::rgb(0x080a0e));

    let start = std::f32::consts::PI * 0.75;
    let sweep = std::f32::consts::PI * 1.5;
    c.arc(x, y, KNOB_R + 4.5, start, sweep, 1.5, Color::rgb(0x333b45));
    if n > 0.0 {
        c.arc(x, y, KNOB_R + 4.5, start, sweep * n, 1.5, AMBER);
    }
    for i in 0..11 {
        let a = start + sweep * i as f32 / 10.0;
        let (sin, cos) = a.sin_cos();
        c.line(
            x + cos * (KNOB_R + 3.0),
            y + sin * (KNOB_R + 3.0),
            x + cos * (KNOB_R + 6.0),
            y + sin * (KNOB_R + 6.0),
            1.0,
            Color::rgb(0x525c68),
        );
    }

    let a = start + sweep * n;
    let (sin, cos) = a.sin_cos();
    c.line(
        x + cos * 4.0 + 1.0,
        y + sin * 4.0 + 1.0,
        x + cos * (KNOB_R - 5.0) + 1.0,
        y + sin * (KNOB_R - 5.0) + 1.0,
        2.5,
        Color::rgb(0x4a2a08).with_alpha(170),
    );
    c.line(
        x + cos * 2.0,
        y + sin * 2.0,
        x + cos * (KNOB_R - 5.0),
        y + sin * (KNOB_R - 5.0),
        1.8,
        AMBER_INK,
    );
    c.fill_circle(x, y, 2.5, Color::rgb(0x6b3b0e));
}

fn rect_expr() -> Rect {
    Rect::new(24.0, 416.0, LEFT_W - 16.0, 120.0)
}

fn rect_compile() -> Rect {
    Rect::new(606.0, 380.0, 94.0, 28.0)
}

fn rect_reset() -> Rect {
    Rect::new(708.0, 380.0, 94.0, 28.0)
}

fn rect_interp() -> Rect {
    Rect::new(PLATE_X, 558.0, WAVE_ROW_W, 28.0)
}

fn tab_rect(i: usize) -> Rect {
    Rect::new(28.0 + i as f32 * 76.0, 96.0, 70.0, 24.0)
}

fn token_rect(i: usize) -> Rect {
    let col = i % 5;
    let row = i / 5;
    Rect::new(
        24.0 + col as f32 * 157.0,
        620.0 + row as f32 * 14.0,
        153.0,
        12.0,
    )
}

fn macro_y(i: usize) -> f32 {
    [A1_Y, A2_Y, A3_Y][i]
}

fn pan_y(i: usize) -> f32 {
    [PAN1_Y, PAN2_Y][i]
}

fn row_hit(cy: f32) -> Rect {
    Rect::new(836.0, cy - KNOB_R - 2.0, 312.0, KNOB_R * 2.0 + 4.0)
}

fn knob_norm(center: f32, y: f32) -> f32 {
    (1.0 - (y - (center - KNOB_R)) / (KNOB_R * 2.0)).clamp(0.0, 1.0)
}

fn white_note(i: usize) -> u8 {
    const OFFSETS: [u8; 7] = [0, 2, 4, 5, 7, 9, 11];
    48 + (i / 7) as u8 * 12 + OFFSETS[i % 7]
}

fn black_after(i: usize) -> Option<u8> {
    let semitone = match i % 7 {
        0 => 1,
        1 => 3,
        3 => 6,
        4 => 8,
        5 => 10,
        _ => return None,
    };
    Some(48 + (i / 7) as u8 * 12 + semitone)
}

fn keyboard_note(x: f32, y: f32) -> Option<u8> {
    let ww = KB.w / KB_WHITE as f32;
    if y < KB.y + KB.h * 0.62 {
        for i in 0..KB_WHITE {
            if let Some(note) = black_after(i) {
                let bx = KB.x + (i + 1) as f32 * ww - ww * 0.30;
                if x >= bx && x <= bx + ww * 0.60 {
                    return Some(note);
                }
            }
        }
    }
    let i = ((x - KB.x) / ww).floor() as usize;
    (i < KB_WHITE).then(|| white_note(i))
}

fn texts_hash(texts: &Texts) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for i in 0..5 {
        for b in texts.get(i).bytes() {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
        h ^= 0xff;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}
