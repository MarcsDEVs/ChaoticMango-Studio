// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Vital's standard editor layout over the headless control map: oscillator, sample, filter, envelope, LFO,
//! effects, modulation and voice pages, with the familiar dark wavetable panel and keyboard. Every control is one
//! of Vital's own controls; the editor only groups and draws them.

use std::any::Any;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use nih_plug::prelude::*;
use os_plugkit::gui::{self, Button, Input};
use os_ui::{Canvas, Color, Font, Rect};

use crate::shared::VitalShared;

pub const W: u32 = 1180;
pub const H: u32 = 760;

const BG: Color = Color::rgb(0x0c0e13);
const TOP: Color = Color::rgb(0x12151c);
const PANEL: Color = Color::rgb(0x151922);
const PANEL_HI: Color = Color::rgb(0x1b202b);
const BORDER: Color = Color::rgb(0x2a3140);
const TEXT: Color = Color::rgb(0xd8dde6);
const DIM: Color = Color::rgb(0x7d8797);
const FAINT: Color = Color::rgb(0x555f70);
const ACCENT: Color = Color::rgb(0x59c7e8);
const ACCENT_DARK: Color = Color::rgb(0x2f7f96);
const ORANGE: Color = Color::rgb(0xf0a33c);

const TITLE: Font = Font::new(22).bold();
const LABEL: Font = Font::new(11);
const SMALL: Font = Font::new(9);
const BOLD: Font = Font::new(10).bold();
const TAB_FONT: Font = Font::new(10).bold();

const TOP_H: f32 = 48.0;
const TABS_Y: f32 = 50.0;
const TABS_H: f32 = 28.0;
const CONTENT_Y: f32 = 86.0;
const KEYBOARD_H: f32 = 62.0;
const CONTENT_BOTTOM: f32 = H as f32 - KEYBOARD_H - 8.0;
const WAVE_H: f32 = 132.0;
const KNOB_R: f32 = 22.0;
const COLS: usize = 6;
const CELL_H: f32 = 86.0;
const SECTION_HEAD: f32 = 24.0;
const SECTION_PAD: f32 = 10.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Osc(usize),
    Sample,
    Filter(usize),
    Env,
    Lfo,
    Fx,
    Mod,
    Voice,
    All,
}

const TABS: [(&str, Page); 13] = [
    ("OSC 1", Page::Osc(1)),
    ("OSC 2", Page::Osc(2)),
    ("OSC 3", Page::Osc(3)),
    ("SAMPLE", Page::Sample),
    ("FILTER 1", Page::Filter(1)),
    ("FILTER 2", Page::Filter(2)),
    ("FILTER FX", Page::Filter(3)),
    ("ENV", Page::Env),
    ("LFO", Page::Lfo),
    ("FX", Page::Fx),
    ("MOD", Page::Mod),
    ("VOICE", Page::Voice),
    ("ALL", Page::All),
];

pub struct VitalEditor {
    shared: Arc<VitalShared>,
    scale: AtomicU32,
    slot: gui::Slot,
}

impl VitalEditor {
    pub fn new(shared: Arc<VitalShared>) -> Self {
        Self {
            shared,
            scale: AtomicU32::new(1.0f32.to_bits()),
            slot: Default::default(),
        }
    }
}

impl Editor for VitalEditor {
    fn spawn(
        &self,
        parent: ParentWindowHandle,
        _context: Arc<dyn GuiContext>,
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
        let shared = self.shared.clone();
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
                shared,
                page: Page::Osc(1),
                scroll: 0.0,
                list_scroll: 0,
                query: String::new(),
                search_focus: false,
                hits: Vec::new(),
                tabs: Vec::new(),
                keys: Vec::new(),
                dragging: None,
                held: None,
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

struct Section {
    title: String,
    params: Vec<String>,
}

fn sec(title: &str, prefix: &str, names: &[&str]) -> Section {
    Section {
        title: title.to_string(),
        params: names.iter().map(|name| format!("{prefix}{name}")).collect(),
    }
}

fn sections(page: Page) -> Vec<Section> {
    match page {
        Page::Osc(n) => {
            let p = format!("osc_{n}_");
            vec![
                sec(
                    "OSCILLATOR",
                    &p,
                    &[
                        "on",
                        "level",
                        "pan",
                        "transpose",
                        "tune",
                        "wave_frame",
                        "frame_spread",
                        "phase",
                        "random_phase",
                        "destination",
                        "midi_track",
                        "transpose_quantize",
                    ],
                ),
                sec(
                    "UNISON",
                    &p,
                    &[
                        "unison_voices",
                        "unison_detune",
                        "unison_blend",
                        "stereo_spread",
                        "detune_range",
                        "detune_power",
                        "stack_style",
                        "smooth_interpolation",
                    ],
                ),
                sec(
                    "SPECTRAL / DISTORTION",
                    &p,
                    &[
                        "spectral_morph_amount",
                        "spectral_morph_type",
                        "spectral_morph_spread",
                        "spectral_unison",
                        "distortion_type",
                        "distortion_amount",
                        "distortion_phase",
                        "distortion_spread",
                        "view_2d",
                    ],
                ),
            ]
        }
        Page::Sample => vec![sec(
            "SAMPLE",
            "sample_",
            &[
                "on",
                "level",
                "pan",
                "transpose",
                "tune",
                "loop",
                "bounce",
                "keytrack",
                "random_phase",
                "destination",
                "transpose_quantize",
            ],
        )],
        Page::Filter(n) => {
            let p = if n == 3 {
                "filter_fx_".to_string()
            } else {
                format!("filter_{n}_")
            };
            vec![
                sec(
                    "FILTER",
                    &p,
                    &[
                        "on",
                        "model",
                        "style",
                        "cutoff",
                        "resonance",
                        "drive",
                        "mix",
                        "keytrack",
                        "blend",
                        "blend_transpose",
                        "filter_input",
                    ],
                ),
                sec(
                    "FORMANT",
                    &p,
                    &[
                        "formant_x",
                        "formant_y",
                        "formant_resonance",
                        "formant_spread",
                        "formant_transpose",
                    ],
                ),
            ]
        }
        Page::Env => {
            let mut out = Vec::new();
            for i in 1..=6 {
                let p = format!("env_{i}_");
                out.push(sec(
                    &format!("ENVELOPE {i}"),
                    &p,
                    &[
                        "attack",
                        "decay",
                        "sustain",
                        "release",
                        "delay",
                        "hold",
                        "attack_power",
                        "decay_power",
                        "release_power",
                    ],
                ));
            }
            out
        }
        Page::Lfo => {
            let mut out = Vec::new();
            for i in 1..=8 {
                let p = format!("lfo_{i}_");
                out.push(sec(
                    &format!("LFO {i}"),
                    &p,
                    &[
                        "frequency",
                        "phase",
                        "sync",
                        "sync_type",
                        "tempo",
                        "delay_time",
                        "fade_time",
                        "stereo",
                        "smooth_mode",
                        "smooth_time",
                        "keytrack_transpose",
                        "keytrack_tune",
                    ],
                ));
            }
            out
        }
        Page::Fx => vec![
            sec(
                "REVERB",
                "reverb_",
                &[
                    "on",
                    "size",
                    "decay_time",
                    "delay",
                    "dry_wet",
                    "pre_low_cutoff",
                    "pre_high_cutoff",
                    "low_shelf_cutoff",
                    "low_shelf_gain",
                    "high_shelf_cutoff",
                    "high_shelf_gain",
                    "chorus_amount",
                    "chorus_frequency",
                ],
            ),
            sec(
                "DELAY",
                "delay_",
                &[
                    "on",
                    "style",
                    "frequency",
                    "feedback",
                    "dry_wet",
                    "sync",
                    "tempo",
                    "filter_cutoff",
                    "filter_spread",
                    "aux_frequency",
                    "aux_sync",
                    "aux_tempo",
                ],
            ),
            sec(
                "CHORUS",
                "chorus_",
                &[
                    "on",
                    "voices",
                    "frequency",
                    "feedback",
                    "dry_wet",
                    "delay_1",
                    "delay_2",
                    "mod_depth",
                    "spread",
                    "cutoff",
                    "sync",
                    "tempo",
                ],
            ),
            sec(
                "DISTORTION",
                "distortion_",
                &[
                    "on",
                    "type",
                    "drive",
                    "mix",
                    "filter_cutoff",
                    "filter_resonance",
                    "filter_blend",
                    "filter_order",
                ],
            ),
            sec(
                "EQ",
                "eq_",
                &[
                    "on",
                    "low_cutoff",
                    "low_gain",
                    "low_resonance",
                    "low_mode",
                    "band_cutoff",
                    "band_gain",
                    "band_resonance",
                    "band_mode",
                    "high_cutoff",
                    "high_gain",
                    "high_resonance",
                    "high_mode",
                ],
            ),
            sec(
                "COMPRESSOR",
                "compressor_",
                &[
                    "on",
                    "attack",
                    "release",
                    "mix",
                    "enabled_bands",
                    "low_gain",
                    "low_lower_threshold",
                    "low_upper_threshold",
                    "low_lower_ratio",
                    "low_upper_ratio",
                    "band_gain",
                    "band_lower_threshold",
                    "band_upper_threshold",
                    "band_lower_ratio",
                    "band_upper_ratio",
                    "high_gain",
                    "high_lower_threshold",
                    "high_upper_threshold",
                    "high_lower_ratio",
                    "high_upper_ratio",
                ],
            ),
            sec(
                "PHASER",
                "phaser_",
                &[
                    "on",
                    "center",
                    "mod_depth",
                    "frequency",
                    "feedback",
                    "dry_wet",
                    "phase_offset",
                    "blend",
                    "sync",
                    "tempo",
                ],
            ),
            sec(
                "FLANGER",
                "flanger_",
                &[
                    "on",
                    "center",
                    "mod_depth",
                    "frequency",
                    "feedback",
                    "dry_wet",
                    "phase_offset",
                    "sync",
                    "tempo",
                ],
            ),
            sec("EFFECT CHAIN", "", &["effect_chain_order", "bypass"]),
        ],
        Page::Mod => {
            let mut out = vec![
                sec("MACROS", "macro_control_", &["1", "2", "3", "4"]),
                sec("MOD WHEEL", "", &["mod_wheel"]),
            ];
            for group in 0..8 {
                let mut params = Vec::new();
                for slot in 1..=8 {
                    let n = group * 8 + slot;
                    for field in ["amount", "bipolar", "bypass", "power", "stereo"] {
                        params.push(format!("modulation_{n}_{field}"));
                    }
                }
                out.push(Section {
                    title: format!("MODULATION {}–{}", group * 8 + 1, group * 8 + 8),
                    params,
                });
            }
            out
        }
        Page::Voice => vec![sec(
            "VOICE",
            "",
            &[
                "volume",
                "polyphony",
                "legato",
                "portamento_time",
                "portamento_slope",
                "portamento_scale",
                "portamento_force",
                "voice_priority",
                "voice_override",
                "voice_amplitude",
                "voice_transpose",
                "voice_tune",
                "mpe_enabled",
                "oversampling",
                "beats_per_minute",
                "stereo_mode",
                "stereo_routing",
            ],
        )],
        Page::All => Vec::new(),
    }
}

fn pretty(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let mut upper = true;
    for c in name.chars() {
        if c == '_' {
            out.push(' ');
            upper = true;
        } else if upper {
            out.extend(c.to_uppercase());
            upper = false;
        } else {
            out.push(c);
        }
    }
    out
}

fn value_text(p: &crate::shared::Param) -> String {
    let span = p.max - p.min;
    if p.name.ends_with("_on") || p.name == "bypass" {
        if p.value() >= 0.5 {
            "ON".into()
        } else {
            "OFF".into()
        }
    } else if span >= 5.0 {
        format!("{:.0}", p.value())
    } else if span >= 1.0 {
        format!("{:.1}", p.value())
    } else {
        format!("{:.2}", p.value())
    }
}

#[derive(Clone, Copy)]
enum Drag {
    Knob { index: usize, cy: f32, r: f32 },
    Slider { index: usize, x: f32, w: f32 },
    Volume { cy: f32, r: f32 },
}

struct Window {
    window: gui::Window,
    canvas: Canvas,
    buffer: Vec<u32>,
    size: (u32, u32),
    scale: f32,
    shared: Arc<VitalShared>,
    page: Page,
    scroll: f32,
    list_scroll: usize,
    query: String,
    search_focus: bool,
    hits: Vec<(Rect, usize)>,
    tabs: Vec<(Rect, Page)>,
    keys: Vec<(Rect, u8)>,
    dragging: Option<Drag>,
    held: Option<u8>,
    dirty: bool,
}

impl Window {
    fn run(mut self) {
        while let Some(input) = self.window.next() {
            match input {
                Input::Expose | Input::Tick => self.dirty = true,
                Input::Move { x, y } => self.moved(x / self.scale, y / self.scale),
                Input::Down { x, y, btn, .. } => {
                    self.down(x / self.scale, y / self.scale, btn == Button::Right)
                }
                Input::Up { .. } => {
                    if let Some(note) = self.held.take() {
                        self.shared.preview(note, false);
                    }
                    self.dragging = None;
                    self.dirty = true;
                }
                Input::Wheel { y, notches, .. } => self.wheel(y / self.scale, notches),
                Input::Key { sym, text } => self.key(sym, text),
                _ => {}
            }
            if self.dirty && self.window.idle() {
                self.paint();
            }
        }
    }

    fn params(&self) -> Arc<Vec<crate::shared::Param>> {
        self.shared.params()
    }

    fn content_top(&self) -> f32 {
        match self.page {
            Page::Osc(_) => CONTENT_Y + WAVE_H + 8.0,
            _ => CONTENT_Y,
        }
    }

    fn max_scroll(&self) -> f32 {
        if self.page == Page::All {
            return 0.0;
        }
        let params = self.params();
        let map = index_map(&params);
        let mut height = 0.0;
        for section in sections(self.page) {
            let count = section
                .params
                .iter()
                .filter(|name| map.contains_key(name.as_str()))
                .count();
            let rows = count.div_ceil(COLS).max(1);
            height += SECTION_HEAD + SECTION_PAD * 2.0 + rows as f32 * CELL_H;
        }
        (height - (CONTENT_BOTTOM - self.content_top())).max(0.0)
    }

    fn down(&mut self, x: f32, y: f32, reset: bool) {
        // Keyboard.
        if y >= H as f32 - KEYBOARD_H {
            if let Some(&(_, note)) = self.keys.iter().rev().find(|(r, _)| r.contains(x, y)) {
                if let Some(old) = self.held.take() {
                    self.shared.preview(old, false);
                }
                self.held = Some(note);
                self.shared.preview(note, true);
                self.dirty = true;
            }
            return;
        }
        // Master volume.
        if x >= W as f32 - 78.0 && y <= TOP_H {
            self.dragging = Some(Drag::Volume { cy: 24.0, r: 16.0 });
            let norm = knob_value(y, 24.0, 16.0);
            self.set_name("volume", norm);
            self.dirty = true;
            return;
        }
        // Tabs.
        if let Some(&(_, page)) = self.tabs.iter().find(|(r, _)| r.contains(x, y)) {
            self.page = page;
            self.scroll = 0.0;
            self.list_scroll = 0;
            self.search_focus = false;
            self.dirty = true;
            return;
        }
        if self.page == Page::All {
            if x >= 32.0 && x <= 430.0 && y >= CONTENT_Y + 8.0 && y <= CONTENT_Y + 32.0 {
                self.search_focus = true;
                self.dirty = true;
                return;
            }
            self.search_focus = false;
            if y >= CONTENT_Y + 52.0 {
                let row = ((y - (CONTENT_Y + 52.0)) / 21.0) as usize;
                let params = self.params();
                let visible = self.visible(&params);
                if let Some(&index) = visible.get(self.list_scroll + row) {
                    self.dragging = Some(Drag::Slider {
                        index,
                        x: 760.0,
                        w: 360.0,
                    });
                    if reset {
                        self.set_param(&params, index, 0.5);
                    } else if x >= 760.0 {
                        self.set_param(&params, index, ((x - 760.0) / 360.0).clamp(0.0, 1.0));
                    }
                    self.dirty = true;
                }
            }
            return;
        }
        // Knobs and switches in the scrolled section area. Hit rects outside the viewport
        // must not react: they belong to rows that are scrolled out of sight.
        let (top, bottom) = (self.content_top(), CONTENT_BOTTOM);
        let list: Vec<(Rect, usize)> = self.hits.clone();
        if let Some(&(rect, index)) = list
            .iter()
            .find(|(r, _)| r.contains(x, y) && r.bottom() > top && r.y < bottom)
        {
            let params = self.params();
            let Some(p) = params.get(index) else { return };
            if p.name.ends_with("_on") || p.name == "bypass" {
                let value = if p.value() >= 0.5 { 0.0 } else { 1.0 };
                self.set_param(&params, index, value);
                self.dirty = true;
                return;
            }
            if reset {
                self.set_param(&params, index, 0.5);
            } else {
                let cy = rect.cy();
                let norm = knob_value(y, cy, KNOB_R);
                self.set_param(&params, index, norm);
                self.dragging = Some(Drag::Knob {
                    index,
                    cy,
                    r: KNOB_R,
                });
            }
            self.dirty = true;
        }
    }

    fn moved(&mut self, x: f32, y: f32) {
        let Some(drag) = self.dragging else { return };
        let params = self.params();
        match drag {
            Drag::Knob { index, cy, r } => self.set_param(&params, index, knob_value(y, cy, r)),
            Drag::Slider { index, x: left, w } => {
                self.set_param(&params, index, ((x - left) / w).clamp(0.0, 1.0))
            }
            Drag::Volume { cy, r } => self.set_name("volume", knob_value(y, cy, r)),
        }
        self.dirty = true;
    }

    fn wheel(&mut self, y: f32, notches: f32) {
        if self.page == Page::All {
            if y >= CONTENT_Y + 52.0 {
                let step = (notches.abs().ceil() as usize).max(1) * 3;
                if notches > 0.0 {
                    self.list_scroll = self.list_scroll.saturating_sub(step);
                } else {
                    self.list_scroll += step;
                }
                self.dirty = true;
            }
            return;
        }
        if y >= self.content_top() && y <= CONTENT_BOTTOM {
            let max = self.max_scroll();
            self.scroll = (self.scroll - notches * 38.0).clamp(0.0, max);
            self.dirty = true;
        }
    }

    fn key(&mut self, sym: u32, text: Option<char>) {
        if !self.search_focus {
            return;
        }
        match sym {
            8 | 65288 => {
                self.query.pop();
            }
            13 | 65293 | 27 | 65307 => {
                self.search_focus = false;
                if sym == 27 || sym == 65307 {
                    self.query.clear();
                }
            }
            _ => {
                if let Some(c) = text {
                    if !c.is_control() {
                        self.query.push(c);
                    }
                }
            }
        }
        self.list_scroll = 0;
        self.dirty = true;
    }

    fn set_param(&self, params: &[crate::shared::Param], index: usize, normalized: f32) {
        let Some(param) = params.get(index) else {
            return;
        };
        let value = param.plain(normalized);
        param.set(value);
        self.shared.set(index, value);
    }

    fn set_name(&self, name: &str, normalized: f32) {
        let params = self.params();
        if let Some(index) = params.iter().position(|p| p.name == name) {
            self.set_param(&params, index, normalized);
        }
    }

    fn visible(&self, params: &[crate::shared::Param]) -> Vec<usize> {
        let q = self.query.trim().to_ascii_lowercase();
        if q.is_empty() {
            return (0..params.len()).collect();
        }
        params
            .iter()
            .enumerate()
            .filter(|(_, p)| p.name.to_ascii_lowercase().contains(&q))
            .map(|(i, _)| i)
            .collect()
    }

    fn paint(&mut self) {
        self.dirty = false;
        let params = self.params();
        self.hits.clear();
        self.tabs.clear();
        self.keys.clear();
        self.canvas.begin_frame(None);
        self.canvas.clear(BG);
        self.paint_top(&params);
        self.paint_tabs();
        if params.is_empty() {
            self.canvas.text(
                LABEL,
                30.0,
                CONTENT_Y + 20.0,
                DIM,
                "Preparing Vital's control map…",
            );
            self.paint_keyboard(&params);
            self.present();
            return;
        }
        if self.page == Page::All {
            self.paint_all(&params);
        } else {
            if matches!(self.page, Page::Osc(_)) {
                self.paint_wave(&params);
            }
            self.paint_sections(&params);
        }
        self.paint_keyboard(&params);
        self.present();
    }

    fn paint_top(&mut self, params: &[crate::shared::Param]) {
        let c = &mut self.canvas;
        c.fill_rect(Rect::new(0.0, 0.0, W as f32, TOP_H), TOP);
        c.line(0.0, TOP_H - 1.0, W as f32, TOP_H - 1.0, 1.0, BORDER);
        c.text(TITLE, 18.0, 18.0, ACCENT, "VITAL");
        c.text(SMALL, 82.0, 29.0, DIM, "WAVETABLE SYNTHESIZER");
        c.text(SMALL, 18.0, 40.0, FAINT, "OFFLINE ENGINE");

        if let Some(p) = params.iter().find(|p| p.name == "volume") {
            c.text_right(BOLD, W as f32 - 92.0, 20.0, DIM, "MASTER");
            paint_knob(
                c,
                W as f32 - 54.0,
                24.0,
                16.0,
                p.normalized(),
                &format!("{:.0}%", p.normalized() * 100.0),
                ORANGE,
            );
        }
        if let Some(p) = params.iter().find(|p| p.name == "beats_per_minute") {
            c.text_right(
                SMALL,
                W as f32 - 92.0,
                38.0,
                DIM,
                &format!("{:.1} BPM", p.value()),
            );
        }
    }

    fn paint_tabs(&mut self) {
        let c = &mut self.canvas;
        c.fill_rect(
            Rect::new(0.0, TABS_Y, W as f32, TABS_H),
            Color::rgb(0x0f1218),
        );
        let x0 = 14.0;
        let usable = W as f32 - x0 * 2.0;
        let tw = usable / TABS.len() as f32;
        for (i, (label, page)) in TABS.iter().enumerate() {
            let r = Rect::new(x0 + i as f32 * tw, TABS_Y + 2.0, tw - 2.0, TABS_H - 4.0);
            let active = *page == self.page;
            if active {
                c.fill_rrect(r, 4.0, PANEL_HI);
                c.fill_rect(
                    Rect::new(r.x + 8.0, r.bottom() - 2.0, r.w - 16.0, 2.0),
                    ACCENT,
                );
            }
            c.text_center(
                TAB_FONT,
                Rect::new(r.x, r.y + 8.0, r.w, 12.0),
                if active { ACCENT } else { DIM },
                label,
            );
            self.tabs.push((r, *page));
        }
    }

    fn paint_wave(&mut self, params: &[crate::shared::Param]) {
        let c = &mut self.canvas;
        let panel = Rect::new(20.0, CONTENT_Y, W as f32 - 40.0, WAVE_H - 8.0);
        c.fill_rrect(panel, 6.0, Color::rgb(0x0a0d12));
        c.stroke_rrect(panel, 6.0, 1.0, BORDER);
        // A subtle grid.
        for i in 1..6 {
            let x = panel.x + panel.w * i as f32 / 6.0;
            c.line(
                x,
                panel.y + 22.0,
                x,
                panel.bottom() - 8.0,
                1.0,
                Color::rgb(0x151b24),
            );
        }
        for i in 1..4 {
            let y = panel.y + 22.0 + (panel.h - 30.0) * i as f32 / 4.0;
            c.line(
                panel.x + 8.0,
                y,
                panel.right() - 8.0,
                y,
                1.0,
                Color::rgb(0x151b24),
            );
        }
        let n = match self.page {
            Page::Osc(n) => n,
            _ => 1,
        };
        let frame = params
            .iter()
            .find(|p| p.name == format!("osc_{n}_wave_frame"))
            .map(|p| p.normalized())
            .unwrap_or(0.0);
        let dest = params
            .iter()
            .find(|p| p.name == format!("osc_{n}_destination"))
            .map(|p| p.value() as usize)
            .unwrap_or(0);
        c.text(BOLD, panel.x + 12.0, panel.y + 9.0, TEXT, "WAVETABLE");
        c.text(
            SMALL,
            panel.x + 94.0,
            panel.y + 11.0,
            DIM,
            &format!("OSC {n} · FRAME {:.0}", frame * 256.0),
        );
        // A stack of frames, the front one bright.
        let cx0 = panel.x + 18.0;
        let cx1 = panel.right() - 18.0;
        for layer in (0..9).rev() {
            let t = layer as f32 / 8.0;
            let y0 = panel.y + 36.0 + t * 54.0;
            let amp = 12.0 + (1.0 - t) * 18.0;
            let col = if layer == 0 {
                ACCENT
            } else {
                Color::rgb(0x2c5a68).with_alpha((60.0 + (1.0 - t) * 80.0) as u8)
            };
            let width = if layer == 0 { 2.0 } else { 1.0 };
            let pts: Vec<(f32, f32)> = (0..=160)
                .map(|i| {
                    let x = cx0 + (cx1 - cx0) * i as f32 / 160.0;
                    let phase = i as f32 / 160.0 * std::f32::consts::TAU;
                    let v = wave(dest, phase + frame * 4.0 + t * 0.35);
                    (x, y0 - v * amp)
                })
                .collect();
            c.polyline(&pts, width, col);
        }
        c.text_right(
            SMALL,
            panel.right() - 12.0,
            panel.y + 9.0,
            DIM,
            "WAVETABLE ENGINE",
        );
    }

    fn paint_sections(&mut self, params: &[crate::shared::Param]) {
        let map = index_map(params);
        let top = self.content_top();
        let viewport = Rect::new(0.0, top, W as f32, CONTENT_BOTTOM - top);
        let max = self.max_scroll();
        self.scroll = self.scroll.clamp(0.0, max);
        self.canvas.push_clip(viewport);
        let mut y = top - self.scroll;
        let panel_w = W as f32 - 40.0;
        let cell_w = (panel_w - SECTION_PAD * 2.0) / COLS as f32;
        for section in sections(self.page) {
            let members: Vec<usize> = section
                .params
                .iter()
                .filter_map(|name| map.get(name.as_str()).copied())
                .collect();
            let rows = members.len().div_ceil(COLS).max(1);
            let h = SECTION_HEAD + SECTION_PAD * 2.0 + rows as f32 * CELL_H;
            if y + h >= viewport.y && y <= viewport.bottom() {
                let panel = Rect::new(20.0, y, panel_w, h);
                let c = &mut self.canvas;
                c.fill_rrect(panel, 6.0, PANEL);
                c.stroke_rrect(panel, 6.0, 1.0, BORDER);
                c.text(BOLD, panel.x + 12.0, panel.y + 8.0, ACCENT, &section.title);
                c.line(
                    panel.x + 10.0,
                    panel.y + SECTION_HEAD - 2.0,
                    panel.right() - 10.0,
                    panel.y + SECTION_HEAD - 2.0,
                    1.0,
                    Color::rgb(0x222936),
                );
                for (slot, &index) in members.iter().enumerate() {
                    let col = slot % COLS;
                    let row = slot / COLS;
                    let cell_x = panel.x + SECTION_PAD + col as f32 * cell_w;
                    let cell_y = panel.y + SECTION_HEAD + SECTION_PAD + row as f32 * CELL_H;
                    let p = &params[index];
                    self.paint_param(cell_x, cell_y, cell_w, p, index);
                }
            }
            y += h;
        }
        self.canvas.pop_clip();
        // Scroll indicator.
        if max > 1.0 {
            let c = &mut self.canvas;
            let track = Rect::new(W as f32 - 10.0, top + 2.0, 3.0, CONTENT_BOTTOM - top - 4.0);
            c.fill_rrect(track, 2.0, Color::rgb(0x1a202a));
            let frac = (CONTENT_BOTTOM - top) / (CONTENT_BOTTOM - top + max);
            let thumb_h = (track.h * frac).max(24.0);
            let t = if max > 0.0 { self.scroll / max } else { 0.0 };
            c.fill_rrect(
                Rect::new(track.x, track.y + t * (track.h - thumb_h), track.w, thumb_h),
                2.0,
                ACCENT_DARK,
            );
        }
    }

    fn paint_param(&mut self, x: f32, y: f32, w: f32, p: &crate::shared::Param, index: usize) {
        let cx = x + w * 0.5;
        let cy = y + 38.0;
        let c = &mut self.canvas;
        let name = pretty(&p.name);
        let label = clip(&name, 24);
        c.text_center(BOLD, Rect::new(x, y + 2.0, w, 12.0), TEXT, &label);
        if p.name.ends_with("_on") || p.name == "bypass" {
            let on = p.value() >= 0.5;
            let r = Rect::new(cx - 24.0, cy - 9.0, 48.0, 18.0);
            c.fill_rrect(
                r,
                9.0,
                if on {
                    ACCENT_DARK
                } else {
                    Color::rgb(0x252c38)
                },
            );
            c.stroke_rrect(r, 9.0, 1.0, if on { ACCENT } else { BORDER });
            c.fill_circle(
                cx + if on { 13.0 } else { -13.0 },
                cy,
                6.5,
                if on { ACCENT } else { FAINT },
            );
            c.text_center(
                SMALL,
                Rect::new(x, cy + 14.0, w, 12.0),
                DIM,
                if on { "ON" } else { "OFF" },
            );
            self.hits
                .push((Rect::new(cx - 28.0, cy - 14.0, 56.0, 28.0), index));
            return;
        }
        paint_knob(c, cx, cy, KNOB_R, p.normalized(), &value_text(p), ACCENT);
        c.text_center(
            SMALL,
            Rect::new(x, cy + KNOB_R + 12.0, w, 12.0),
            DIM,
            &value_text(p),
        );
        self.hits.push((
            Rect::new(
                cx - KNOB_R - 8.0,
                cy - KNOB_R - 4.0,
                (KNOB_R + 8.0) * 2.0,
                (KNOB_R + 10.0) * 2.0,
            ),
            index,
        ));
    }

    fn paint_all(&mut self, params: &[crate::shared::Param]) {
        let visible = self.visible(params);
        let rows = ((CONTENT_BOTTOM - (CONTENT_Y + 52.0)) / 21.0) as usize;
        let max = visible.len().saturating_sub(rows);
        self.list_scroll = self.list_scroll.min(max);
        let empty = self.query.is_empty();
        let text = if empty {
            "search Vital controls…".to_string()
        } else {
            self.query.clone()
        };
        let c = &mut self.canvas;
        let search = Rect::new(32.0, CONTENT_Y + 8.0, 398.0, 24.0);
        c.fill_rrect(search, 4.0, Color::rgb(0x0a0d12));
        c.stroke_rrect(
            search,
            4.0,
            1.0,
            if self.search_focus { ACCENT } else { BORDER },
        );
        c.text_clip(
            LABEL,
            search.x + 8.0,
            search.y + 5.0,
            search.w - 12.0,
            if empty { DIM } else { TEXT },
            &text,
        );
        c.text_right(
            SMALL,
            W as f32 - 24.0,
            CONTENT_Y + 14.0,
            DIM,
            &format!("{} of {} controls", visible.len(), params.len()),
        );
        for row in 0..rows {
            let Some(&index) = visible.get(self.list_scroll + row) else {
                break;
            };
            let p = &params[index];
            let y = CONTENT_Y + 52.0 + row as f32 * 21.0;
            if row % 2 == 1 {
                c.fill_rect(
                    Rect::new(24.0, y, W as f32 - 48.0, 21.0),
                    Color::rgb(0x10141b),
                );
            }
            c.text_clip(LABEL, 32.0, y + 5.0, 560.0, TEXT, &pretty(&p.name));
            let bar = Rect::new(760.0, y + 7.0, 360.0, 8.0);
            c.fill_rrect(bar, 3.0, Color::rgb(0x252c38));
            c.fill_rrect(
                Rect::new(bar.x, bar.y, bar.w * p.normalized(), bar.h),
                3.0,
                ACCENT,
            );
            c.text_right(SMALL, W as f32 - 32.0, y + 5.0, DIM, &value_text(p));
        }
        if max > 0 {
            c.text(SMALL, W as f32 - 44.0, CONTENT_BOTTOM - 14.0, DIM, "▼");
        }
    }

    fn paint_keyboard(&mut self, params: &[crate::shared::Param]) {
        let c = &mut self.canvas;
        let y = H as f32 - KEYBOARD_H + 4.0;
        c.fill_rect(
            Rect::new(0.0, y - 4.0, W as f32, KEYBOARD_H + 4.0),
            Color::rgb(0x090b10),
        );
        c.line(0.0, y - 4.0, W as f32, y - 4.0, 1.0, BORDER);
        let white_w = (W as f32 - 40.0) / 21.0;
        let white_h = 44.0;
        let mut white = Vec::new();
        let mut black = Vec::new();
        let mut note = 48u8;
        let mut wi = 0;
        while wi < 21 {
            let x = 20.0 + wi as f32 * white_w;
            white.push((Rect::new(x, y, white_w - 1.0, white_h), note));
            let pc = note % 12;
            if matches!(pc, 0 | 2 | 4 | 5 | 7 | 9 | 11) && wi < 20 {
                let bx = x + white_w * 0.68;
                black.push((Rect::new(bx, y, white_w * 0.62, 28.0), note + 1));
            }
            note += 1;
            wi += 1;
            // Every 7 white keys the octave label restarts; keep the MIDI note continuous.
            if note >= 84 {
                break;
            }
        }
        for (r, n) in &white {
            let held = self.held == Some(*n);
            c.fill_rrect(
                *r,
                3.0,
                if held {
                    Color::rgb(0x9ad8e8)
                } else {
                    Color::rgb(0xe6e9ee)
                },
            );
            c.stroke_rrect(*r, 3.0, 1.0, Color::rgb(0x11151c));
            if n % 12 == 0 {
                c.text_center(
                    SMALL,
                    Rect::new(r.x, r.bottom() - 13.0, r.w, 10.0),
                    Color::rgb(0x3a4250),
                    &format!("C{}", n / 12 - 1),
                );
            }
            self.keys.push((*r, *n));
        }
        for (r, n) in &black {
            let held = self.held == Some(*n);
            c.fill_rrect(
                *r,
                2.0,
                if held {
                    ACCENT_DARK
                } else {
                    Color::rgb(0x151922)
                },
            );
            c.stroke_rrect(*r, 2.0, 1.0, Color::rgb(0x05070a));
            self.keys.push((*r, *n));
        }
        c.text(SMALL, 20.0, y - 10.0, FAINT, "KEYBOARD · click to audition");
        if let Some(p) = params.iter().find(|p| p.name == "volume") {
            c.text_right(
                SMALL,
                W as f32 - 20.0,
                y - 10.0,
                FAINT,
                &format!("OUT {:.0}%", p.normalized() * 100.0),
            );
        }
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

fn index_map(params: &[crate::shared::Param]) -> HashMap<&str, usize> {
    params
        .iter()
        .enumerate()
        .map(|(i, p)| (p.name.as_str(), i))
        .collect()
}

fn knob_value(y: f32, center: f32, r: f32) -> f32 {
    (1.0 - (y - (center - r)) / (r * 2.0)).clamp(0.0, 1.0)
}

fn paint_knob(
    c: &mut Canvas,
    cx: f32,
    cy: f32,
    r: f32,
    value: f32,
    value_text: &str,
    accent: Color,
) {
    let v = value.clamp(0.0, 1.0);
    c.fill_circle(cx, cy + 1.5, r + 1.0, Color::rgb(0x07090d));
    c.fill_circle(cx, cy, r, Color::rgb(0x1b222d));
    c.stroke_circle(cx, cy, r, 1.0, Color::rgb(0x364153));
    let start = std::f32::consts::PI * 0.75;
    let sweep = std::f32::consts::PI * 1.5;
    c.arc(cx, cy, r - 2.0, start, sweep, 2.0, Color::rgb(0x293240));
    c.arc(cx, cy, r - 2.0, start, sweep * v, 2.6, accent);
    let a = start + sweep * v;
    let (sin, cos) = a.sin_cos();
    c.line(
        cx + cos * 5.0,
        cy + sin * 5.0,
        cx + cos * (r - 4.0),
        cy + sin * (r - 4.0),
        2.2,
        Color::rgb(0xeef7fb),
    );
    c.text_center(
        Font::new(8),
        Rect::new(cx - 40.0, cy + 1.0, 80.0, 10.0),
        Color::rgb(0xb9c7d4),
        value_text,
    );
}

fn clip(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        text.to_string()
    } else {
        text.chars().take(max.saturating_sub(1)).collect::<String>() + "…"
    }
}

fn wave(destination: usize, phase: f32) -> f32 {
    let x = phase.rem_euclid(std::f32::consts::TAU) / std::f32::consts::TAU;
    match destination % 8 {
        1 => 1.0 - 4.0 * (x - 0.5).abs(),
        2 => {
            if x < 0.5 {
                1.0
            } else {
                -1.0
            }
        }
        3 => 4.0 * x - 1.0,
        4 => (x * std::f32::consts::TAU).sin() * (1.0 - x),
        5 => {
            (x * std::f32::consts::TAU * 2.0).sin() * 0.7 + (x * std::f32::consts::TAU).sin() * 0.3
        }
        6 => ((x * 7.0).fract() * 2.0 - 1.0) * 0.6,
        _ => (phase).sin(),
    }
}
