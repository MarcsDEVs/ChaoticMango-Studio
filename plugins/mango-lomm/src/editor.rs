// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Native Mango editor for Mango LOMM: three pages of global dynamics, band routing and per-band
//! thresholds/ratios/times.

use std::any::Any;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use nih_plug::prelude::*;
use os_plugkit::gui::{self, Button, Input};
use os_plugkit::vals::Vals;
use os_ui::{Canvas, Color, Font, Rect};

use crate::LommParams;

pub const W: u32 = 980;
pub const H: u32 = 560;
const BG: Color = Color::rgb(0x17171b);
const PANEL: Color = Color::rgb(0x202026);
const TEXT: Color = Color::rgb(0xdddddd);
const DIM: Color = Color::rgb(0x8a8a96);
const ACCENT: Color = Color::rgb(0xe0a458);
const PAD: Color = Color::rgb(0x303038);
const PAD_ON: Color = Color::rgb(0x6a4a2a);
const LINE: Color = Color::rgb(0x33333c);
const LABEL: Font = Font::new(12);
const SMALL: Font = Font::new(10);
const TITLE: Font = Font::new(20).bold();
const BOLD: Font = Font::new(11).bold();
const KNOB_R: f32 = 24.0;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Knob,
    Toggle,
}

#[derive(Clone, Copy)]
struct Ctl {
    id: &'static str,
    label: &'static str,
    x: f32,
    y: f32,
    kind: Kind,
}

const PAGE_NAMES: [&str; 3] = ["DYNAMICS", "BANDS", "PER BAND"];

const P0: &[Ctl] = &[
    Ctl {
        id: "depth",
        label: "DEPTH",
        x: 110.0,
        y: 160.0,
        kind: Kind::Knob,
    },
    Ctl {
        id: "time",
        label: "TIME",
        x: 280.0,
        y: 160.0,
        kind: Kind::Knob,
    },
    Ctl {
        id: "upward",
        label: "UPWARD",
        x: 450.0,
        y: 160.0,
        kind: Kind::Knob,
    },
    Ctl {
        id: "downward",
        label: "DOWNWARD",
        x: 620.0,
        y: 160.0,
        kind: Kind::Knob,
    },
    Ctl {
        id: "mix",
        label: "MIX",
        x: 790.0,
        y: 160.0,
        kind: Kind::Knob,
    },
    Ctl {
        id: "knee",
        label: "KNEE",
        x: 110.0,
        y: 300.0,
        kind: Kind::Knob,
    },
    Ctl {
        id: "range",
        label: "RANGE",
        x: 280.0,
        y: 300.0,
        kind: Kind::Knob,
    },
    Ctl {
        id: "autotime",
        label: "AUTO TIME",
        x: 450.0,
        y: 300.0,
        kind: Kind::Knob,
    },
    Ctl {
        id: "rms",
        label: "RMS TIME",
        x: 620.0,
        y: 300.0,
        kind: Kind::Knob,
    },
    Ctl {
        id: "lookms",
        label: "LOOKAHEAD",
        x: 790.0,
        y: 300.0,
        kind: Kind::Knob,
    },
    Ctl {
        id: "dscale",
        label: "DEPTH SCALE",
        x: 110.0,
        y: 430.0,
        kind: Kind::Toggle,
    },
    Ctl {
        id: "stlink",
        label: "STEREO LINK",
        x: 250.0,
        y: 430.0,
        kind: Kind::Toggle,
    },
    Ctl {
        id: "feedback",
        label: "FEEDBACK",
        x: 390.0,
        y: 430.0,
        kind: Kind::Toggle,
    },
    Ctl {
        id: "midside",
        label: "MID/SIDE",
        x: 530.0,
        y: 430.0,
        kind: Kind::Toggle,
    },
    Ctl {
        id: "lookon",
        label: "LOOKAHEAD ON",
        x: 670.0,
        y: 430.0,
        kind: Kind::Toggle,
    },
    Ctl {
        id: "lowsupp",
        label: "SUPPRESS SIDE UP",
        x: 810.0,
        y: 430.0,
        kind: Kind::Toggle,
    },
];

const P1: &[Ctl] = &[
    Ctl {
        id: "split1",
        label: "HIGH/MID SPLIT",
        x: 110.0,
        y: 160.0,
        kind: Kind::Knob,
    },
    Ctl {
        id: "split2",
        label: "MID/LOW SPLIT",
        x: 280.0,
        y: 160.0,
        kind: Kind::Knob,
    },
    Ctl {
        id: "inhigh",
        label: "HIGH INPUT",
        x: 450.0,
        y: 160.0,
        kind: Kind::Knob,
    },
    Ctl {
        id: "inmid",
        label: "MID INPUT",
        x: 620.0,
        y: 160.0,
        kind: Kind::Knob,
    },
    Ctl {
        id: "inlow",
        label: "LOW INPUT",
        x: 790.0,
        y: 160.0,
        kind: Kind::Knob,
    },
    Ctl {
        id: "outhigh",
        label: "HIGH OUTPUT",
        x: 110.0,
        y: 300.0,
        kind: Kind::Knob,
    },
    Ctl {
        id: "outmid",
        label: "MID OUTPUT",
        x: 280.0,
        y: 300.0,
        kind: Kind::Knob,
    },
    Ctl {
        id: "outlow",
        label: "LOW OUTPUT",
        x: 450.0,
        y: 300.0,
        kind: Kind::Knob,
    },
    Ctl {
        id: "split1on",
        label: "HIGH/MID SPLIT ON",
        x: 110.0,
        y: 430.0,
        kind: Kind::Toggle,
    },
    Ctl {
        id: "split2on",
        label: "MID/LOW SPLIT ON",
        x: 250.0,
        y: 430.0,
        kind: Kind::Toggle,
    },
    Ctl {
        id: "band1",
        label: "HIGH BAND",
        x: 450.0,
        y: 430.0,
        kind: Kind::Toggle,
    },
    Ctl {
        id: "band2",
        label: "MID BAND",
        x: 590.0,
        y: 430.0,
        kind: Kind::Toggle,
    },
    Ctl {
        id: "band3",
        label: "LOW BAND",
        x: 730.0,
        y: 430.0,
        kind: Kind::Toggle,
    },
];

const P2: &[Ctl] = &[
    Ctl {
        id: "athreshh",
        label: "A THRESH",
        x: 110.0,
        y: 150.0,
        kind: Kind::Knob,
    },
    Ctl {
        id: "aratioh",
        label: "A RATIO",
        x: 250.0,
        y: 150.0,
        kind: Kind::Knob,
    },
    Ctl {
        id: "bthreshh",
        label: "B THRESH",
        x: 390.0,
        y: 150.0,
        kind: Kind::Knob,
    },
    Ctl {
        id: "bratioh",
        label: "B RATIO",
        x: 530.0,
        y: 150.0,
        kind: Kind::Knob,
    },
    Ctl {
        id: "atkh",
        label: "ATTACK",
        x: 670.0,
        y: 150.0,
        kind: Kind::Knob,
    },
    Ctl {
        id: "relh",
        label: "RELEASE",
        x: 810.0,
        y: 150.0,
        kind: Kind::Knob,
    },
    Ctl {
        id: "athreshm",
        label: "A THRESH",
        x: 110.0,
        y: 280.0,
        kind: Kind::Knob,
    },
    Ctl {
        id: "aratiom",
        label: "A RATIO",
        x: 250.0,
        y: 280.0,
        kind: Kind::Knob,
    },
    Ctl {
        id: "bthreshm",
        label: "B THRESH",
        x: 390.0,
        y: 280.0,
        kind: Kind::Knob,
    },
    Ctl {
        id: "bratiom",
        label: "B RATIO",
        x: 530.0,
        y: 280.0,
        kind: Kind::Knob,
    },
    Ctl {
        id: "atkm",
        label: "ATTACK",
        x: 670.0,
        y: 280.0,
        kind: Kind::Knob,
    },
    Ctl {
        id: "relm",
        label: "RELEASE",
        x: 810.0,
        y: 280.0,
        kind: Kind::Knob,
    },
    Ctl {
        id: "athreshl",
        label: "A THRESH",
        x: 110.0,
        y: 410.0,
        kind: Kind::Knob,
    },
    Ctl {
        id: "aratiol",
        label: "A RATIO",
        x: 250.0,
        y: 410.0,
        kind: Kind::Knob,
    },
    Ctl {
        id: "bthreshl",
        label: "B THRESH",
        x: 390.0,
        y: 410.0,
        kind: Kind::Knob,
    },
    Ctl {
        id: "bratiol",
        label: "B RATIO",
        x: 530.0,
        y: 410.0,
        kind: Kind::Knob,
    },
    Ctl {
        id: "atkl",
        label: "ATTACK",
        x: 670.0,
        y: 410.0,
        kind: Kind::Knob,
    },
    Ctl {
        id: "rell",
        label: "RELEASE",
        x: 810.0,
        y: 410.0,
        kind: Kind::Knob,
    },
];

const PAGES: [&[Ctl]; 3] = [P0, P1, P2];

pub struct LommEditor {
    params: Arc<LommParams>,
    scale: AtomicU32,
    slot: gui::Slot,
}

impl LommEditor {
    pub fn new(params: Arc<LommParams>) -> Self {
        Self {
            params,
            scale: AtomicU32::new(1.0f32.to_bits()),
            slot: Default::default(),
        }
    }
}

impl Editor for LommEditor {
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
    params: Arc<LommParams>,
    context: Arc<dyn GuiContext>,
    vals: Option<Vals>,
    dragging: Option<String>,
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

    fn down(&mut self, x: f32, y: f32, right: bool) {
        if (560.0..W as f32 - 20.0).contains(&x) && (18.0..54.0).contains(&y) {
            let p = ((x - 560.0) / 130.0) as usize;
            if p < PAGES.len() && 560.0 + p as f32 * 130.0 <= x {
                self.page = p;
                self.dirty = true;
                return;
            }
        }
        let ctls = PAGES[self.page];
        for c in ctls {
            let hit = if c.kind == Kind::Knob {
                Rect::new(
                    c.x - KNOB_R - 8.0,
                    c.y - KNOB_R - 8.0,
                    KNOB_R * 2.0 + 16.0,
                    KNOB_R * 2.0 + 26.0,
                )
                .contains(x, y)
            } else {
                Rect::new(c.x, c.y, 130.0, 28.0).contains(x, y)
            };
            if !hit {
                continue;
            }
            if c.kind == Kind::Toggle {
                let v = self.vals().plain(c.id);
                self.vals()
                    .edit_plain(c.id, if v > 0.5 { 0.0 } else { 1.0 });
            } else if right {
                if let Some(v) = &mut self.vals {
                    v.edit(c.id, v.default_norm(c.id));
                }
            } else {
                let v = self.vals();
                v.begin(c.id);
                v.set(c.id, knob_norm(c.y, y));
                self.dragging = Some(c.id.to_string());
            }
            self.dirty = true;
            return;
        }
    }

    fn moved(&mut self, y: f32) {
        if let Some(id) = self.dragging.clone() {
            if let Some(c) = PAGES[self.page].iter().find(|c| c.id == id) {
                if let Some(v) = &mut self.vals {
                    v.set(&id, knob_norm(c.y, y));
                }
                self.dirty = true;
            }
        }
    }

    fn paint(&mut self) {
        self.dirty = false;
        let page = self.page;
        let ctls = PAGES[page];
        let vals: Vec<(f32, String, f32)> = ctls
            .iter()
            .map(|c| {
                let n = self.vals().norm(c.id);
                let text = self.vals().text(c.id);
                let plain = self.vals().plain(c.id);
                (n, text, plain)
            })
            .collect();
        let c = &mut self.canvas;
        c.begin_frame(None);
        c.clear(BG);
        c.fill_rrect(
            Rect::new(12.0, 12.0, W as f32 - 24.0, H as f32 - 24.0),
            8.0,
            PANEL,
        );
        c.stroke_rrect(
            Rect::new(12.0, 12.0, W as f32 - 24.0, H as f32 - 24.0),
            8.0,
            1.0,
            Color::rgb(0x3a3a44),
        );
        c.text(TITLE, 24.0, 24.0, ACCENT, "LOMM");
        c.text(
            SMALL,
            24.0,
            46.0,
            DIM,
            "full-range multiband up/down dynamics",
        );
        c.text(SMALL, 24.0, 58.0, DIM, "native implementation");
        for (i, name) in PAGE_NAMES.iter().enumerate() {
            let r = Rect::new(560.0 + i as f32 * 130.0, 18.0, 122.0, 34.0);
            c.fill_rrect(r, 5.0, if i == page { PAD_ON } else { PAD });
            c.stroke_rrect(r, 5.0, 1.0, Color::rgb(0x50505c));
            c.text_center(LABEL, r, if i == page { TEXT } else { DIM }, name);
        }
        c.line(24.0, 66.0, W as f32 - 24.0, 66.0, 1.0, LINE);
        if page == 2 {
            for (i, name) in ["HIGH BAND", "MID BAND", "LOW BAND"].iter().enumerate() {
                c.text(BOLD, 28.0, 122.0 + i as f32 * 130.0, ACCENT, name);
            }
            c.line(160.0, 78.0, 160.0, H as f32 - 24.0, 1.0, LINE);
        }
        for (i, ctl) in ctls.iter().enumerate() {
            let (n, text, plain) = &vals[i];
            if ctl.kind == Kind::Toggle {
                let r = Rect::new(ctl.x, ctl.y, 130.0, 28.0);
                c.fill_rrect(r, 5.0, if *plain > 0.5 { PAD_ON } else { PAD });
                c.stroke_rrect(r, 5.0, 1.0, Color::rgb(0x50505c));
                c.text_center(SMALL, r, if *plain > 0.5 { TEXT } else { DIM }, ctl.label);
                continue;
            }
            c.fill_circle(ctl.x, ctl.y, KNOB_R, Color::rgb(0x2b2b33));
            c.stroke_circle(ctl.x, ctl.y, KNOB_R, 1.5, Color::rgb(0x4a4a56));
            let angle = std::f32::consts::PI * (0.75 + 1.5 * n);
            let (sin, cos) = angle.sin_cos();
            c.line(
                ctl.x + cos * 5.0,
                ctl.y + sin * 5.0,
                ctl.x + cos * (KNOB_R - 4.0),
                ctl.y + sin * (KNOB_R - 4.0),
                2.0,
                ACCENT,
            );
            c.text_center(
                BOLD,
                Rect::new(ctl.x - 70.0, ctl.y - KNOB_R - 22.0, 140.0, 14.0),
                TEXT,
                ctl.label,
            );
            c.text_center(
                SMALL,
                Rect::new(ctl.x - 70.0, ctl.y + KNOB_R + 6.0, 140.0, 14.0),
                DIM,
                text,
            );
        }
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

fn knob_norm(center: f32, y: f32) -> f32 {
    (1.0 - (y - (center - KNOB_R)) / (KNOB_R * 2.0)).clamp(0.0, 1.0)
}
