// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Native editor for the three Mango Chip plugins: a FreeBoy-style channel strip, LED routing selectors and a
//! Game Boy style LCD showing the pulse waveform and decay envelope.

use std::any::Any;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use nih_plug::prelude::*;
use os_plugkit::gui::{self, Button, Input};
use os_plugkit::vals::Vals;
use os_ui::{Canvas, Color, Font, Rect};

use crate::ChipParams;
use crate::engine::{CHANNELS, CHIPS};

pub const W: u32 = 660;
pub const H: u32 = 400;

const BG: Color = Color::rgb(0x11141a);
const SHELL_TOP: Color = Color::rgb(0x2c333f);
const SHELL_BOTTOM: Color = Color::rgb(0x1c2129);
const PANEL_TOP: Color = Color::rgb(0x242b36);
const PANEL_BOTTOM: Color = Color::rgb(0x1d232c);
const BORDER: Color = Color::rgb(0x434c5c);
const LINE: Color = Color::rgb(0x343c49);
const TEXT: Color = Color::rgb(0xd9dde5);
const DIM: Color = Color::rgb(0x8d95a3);
const GREEN: Color = Color::rgb(0xb6d95c);
const AMBER: Color = Color::rgb(0xd89b3f);
const AMBER_HI: Color = Color::rgb(0xffce72);
const AMBER_DIM: Color = Color::rgb(0x7d5c2c);
const LED_ON: Color = Color::rgb(0xffb24a);
const LED_OFF: Color = Color::rgb(0x4c332a);
const PAD: Color = Color::rgb(0x2a303a);
const PAD_ON: Color = Color::rgb(0x4a3820);
const LCD_BG: Color = Color::rgb(0x08110a);
const LCD_GRID: Color = Color::rgb(0x18301a);
const LCD_DIM: Color = Color::rgb(0x4d6d22);
const LCD: Color = Color::rgb(0x9bbc0f);
const SHADOW: Color = Color::rgb(0x0b0d11);

const SMALL: Font = Font::new(10);
const BOLD: Font = Font::new(10).bold();
const HDR: Font = Font::new(11).bold();
const TITLE: Font = Font::new(22).bold();
const KNOB_R: f32 = 26.0;
const KNOB_Y: f32 = 202.0;

// Native FreeBoy rows put the channel volume first and the wave-pattern control in the middle.
// The remaining knobs follow in the same compact left-to-right channel-strip order.
const KNOBS: [(&str, &str); 5] = [
    ("vol", "VOLUME"),
    ("duty", "WAVE DUTY"),
    ("arp", "ARPEGGIO"),
    ("vib", "VIBRATO"),
    ("dec", "DECAY"),
];

pub struct ChipEditor {
    params: Arc<ChipParams>,
    family: i32,
    scale: AtomicU32,
    slot: gui::Slot,
}

impl ChipEditor {
    pub fn new(params: Arc<ChipParams>, family: i32) -> Self {
        Self {
            params,
            family,
            scale: AtomicU32::new(1.0f32.to_bits()),
            slot: Default::default(),
        }
    }
}

impl Editor for ChipEditor {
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
        let family = self.family;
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
                family,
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
    params: Arc<ChipParams>,
    family: i32,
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

    fn down(&mut self, x: f32, y: f32, right: bool) {
        for i in 0..CHANNELS.len() {
            if channel_rect(i).contains(x, y) {
                self.vals().edit_plain("chan", i as f32);
                self.dirty = true;
                return;
            }
        }
        for (i, (id, _)) in KNOBS.iter().enumerate() {
            if knob_cell(i).contains(x, y) {
                if right {
                    if let Some(v) = &mut self.vals {
                        v.edit(id, v.default_norm(id));
                    }
                } else {
                    let v = self.vals();
                    v.begin(id);
                    v.set(id, knob_norm(y));
                    self.dragging = Some((*id).to_string());
                }
                self.dirty = true;
                return;
            }
        }
    }

    fn moved(&mut self, y: f32) {
        if let Some(id) = self.dragging.clone() {
            if let Some(v) = &mut self.vals {
                v.set(&id, knob_norm(y));
            }
            self.dirty = true;
        }
    }

    fn paint(&mut self) {
        self.dirty = false;
        let chip = self.family;
        let channel = self.params.channel.value();
        let duty = 0.0625 + self.params.duty.value() * 0.4375;
        let decay = self.params.decay.value();
        let vals: Vec<(f32, String)> = KNOBS
            .iter()
            .map(|(id, _)| {
                let n = self.vals().norm(id);
                let text = self.vals().text(id);
                (n, text)
            })
            .collect();
        let c = &mut self.canvas;
        paint_editor(c, chip, channel, duty, decay, &vals);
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
    chip: i32,
    channel: i32,
    duty: f32,
    decay: f32,
    vals: &[(f32, String)],
) {
    let channel_name = CHANNELS
        .get(channel.clamp(0, CHANNELS.len() as i32 - 1) as usize)
        .copied()
        .unwrap_or("?");

    c.begin_frame(None);
    c.clear(BG);
    let shell = Rect::new(8.0, 8.0, W as f32 - 16.0, H as f32 - 16.0);
    c.fill_rect_gradient(shell, SHELL_TOP, SHELL_BOTTOM, 7.0);
    c.stroke_rrect(shell, 7.0, 1.0, BORDER);
    c.line(24.0, 8.5, W as f32 - 24.0, 8.5, 1.0, Color::rgb(0x4b5566));

    // Native logo area, one fixed family per plugin.
    let (family_name, family_subtitle) = match chip {
        0 => ("NES", "NES APU / 2A03 SYNTHESIS"),
        1 => ("FreeBoy", "GAME BOY APU / 8-BIT SYNTHESIS"),
        _ => ("SID", "SID 6581 / 8-BIT SYNTHESIS"),
    };
    c.text(TITLE, 24.0, 15.0, GREEN, family_name);
    c.text(SMALL, 24.0, 43.0, DIM, family_subtitle);
    let tag = Rect::new(594.0, 20.0, 42.0, 16.0);
    c.fill_rrect(tag, 3.0, Color::rgb(0x1a1f26));
    c.stroke_rrect(tag, 3.0, 1.0, BORDER);
    c.text_center(SMALL, tag, DIM, "LMMS");
    c.line(24.0, 64.0, W as f32 - 24.0, 64.0, 1.0, LINE);

    // This plugin is one fixed chip family; the other families are separate entries.
    c.text(HDR, 24.0, 70.0, DIM, "SYSTEM");
    let r = Rect::new(24.0, 84.0, 154.0, 24.0);
    c.fill_rrect(r, 4.0, PAD_ON);
    c.stroke_rrect(r, 4.0, 1.0, AMBER_DIM);
    c.fill_circle(r.x + 9.0, r.cy(), 3.0, LED_ON);
    let name = CHIPS
        .get(chip.clamp(0, CHIPS.len() as i32 - 1) as usize)
        .unwrap_or(&"?");
    c.text(
        SMALL,
        r.x + 18.0,
        r.y + 7.0,
        TEXT,
        &format!("{name} · FIXED"),
    );
    c.text_right(SMALL, 400.0, 84.0, DIM, "4 CHANNEL");
    c.text_right(SMALL, 400.0, 98.0, DIM, "8-BIT APU");

    // Channel routing block, like the ch1-ch4 LED pairs on the native artwork.
    c.text(HDR, 430.0, 70.0, DIM, "CHANNEL");
    for (i, name) in CHANNELS.iter().enumerate() {
        let r = channel_rect(i);
        let on = i as i32 == channel;
        c.fill_rrect(r, 3.0, if on { PAD_ON } else { PAD });
        c.stroke_rrect(r, 3.0, 1.0, if on { AMBER_DIM } else { LINE });
        c.fill_circle(r.x + 8.0, r.cy(), 3.0, if on { LED_ON } else { LED_OFF });
        c.text(
            SMALL,
            r.x + 17.0,
            r.y + 4.0,
            if on { TEXT } else { DIM },
            name,
        );
    }

    // Five native-style knobs in one channel strip.
    let strip = Rect::new(18.0, 132.0, W as f32 - 36.0, 144.0);
    c.fill_rect_gradient(strip, PANEL_TOP, PANEL_BOTTOM, 5.0);
    c.stroke_rrect(strip, 5.0, 1.0, BORDER);
    c.line(
        28.0,
        132.5,
        W as f32 - 28.0,
        132.5,
        1.0,
        Color::rgb(0x38414f),
    );
    c.text(HDR, 30.0, 140.0, DIM, "CHANNEL CONTROL");
    c.text_right(BOLD, W as f32 - 30.0, 141.0, AMBER, channel_name);
    for (i, (_, label)) in KNOBS.iter().enumerate() {
        let cx = knob_x(i);
        c.text_center(BOLD, Rect::new(cx - 55.0, 156.0, 110.0, 14.0), TEXT, label);
        draw_knob(c, cx, KNOB_Y, vals[i].0);
        c.text_center(
            SMALL,
            Rect::new(cx - 55.0, KNOB_Y + 34.0, 110.0, 14.0),
            DIM,
            &vals[i].1,
        );
    }

    // Game Boy LCD: pulse duty on the left, decay envelope on the right.
    let bezel = Rect::new(18.0, 286.0, W as f32 - 36.0, 90.0);
    c.fill_rrect(bezel, 5.0, SHADOW);
    c.stroke_rrect(bezel, 5.0, 1.0, BORDER);
    let screen = Rect::new(24.0, 292.0, W as f32 - 48.0, 78.0);
    c.fill_rrect(screen, 3.0, LCD_BG);
    c.stroke_rrect(screen, 3.0, 1.0, LCD_GRID);
    for gx in 0..=49 {
        let x = 36.0 + gx as f32 * 12.0;
        if x <= 630.0 {
            c.line(x, 312.0, x, 364.0, 1.0, LCD_GRID);
        }
    }
    for gy in 0..=4 {
        let y = 312.0 + gy as f32 * 13.0;
        c.line(36.0, y, 630.0, y, 1.0, LCD_GRID);
    }
    c.line(414.0, 298.0, 414.0, 364.0, 1.0, LCD_GRID);
    c.line(36.0, 310.0, 630.0, 310.0, 1.0, LCD_GRID);
    c.text(SMALL, 36.0, 297.0, LCD_DIM, "WAVE PATTERN");
    c.text_right(
        SMALL,
        404.0,
        297.0,
        LCD,
        &format!("{:>2}%", (duty * 100.0).round() as i32),
    );
    let wave_x0 = 40.0;
    let wave_x1 = 404.0;
    let wave_hi = 320.0;
    let wave_lo = 354.0;
    let edge = (wave_x0 + duty * (wave_x1 - wave_x0)) / 4.0;
    let edge = edge.round() * 4.0;
    c.line(wave_x0, wave_lo, edge, wave_lo, 5.0, LCD_DIM);
    c.line(edge, wave_lo, edge, wave_hi, 5.0, LCD_DIM);
    c.line(edge, wave_hi, wave_x1, wave_hi, 5.0, LCD_DIM);
    c.line(wave_x0, wave_lo, edge, wave_lo, 2.0, LCD);
    c.line(edge, wave_lo, edge, wave_hi, 2.0, LCD);
    c.line(edge, wave_hi, wave_x1, wave_hi, 2.0, LCD);

    c.text(SMALL, 424.0, 297.0, LCD_DIM, "ENVELOPE");
    c.text_right(SMALL, 628.0, 297.0, LCD_DIM, "LENGTH");
    let env_x = 428.0;
    let env_w = 200.0;
    let env_top = 318.0;
    let env_bottom = 356.0;
    let mut prev = (env_x, env_top);
    for i in 0..=25 {
        let t = i as f32 / 25.0;
        let amp = (-t * (1.4 + decay * 6.0)).exp();
        let x = (env_x + t * env_w) / 4.0;
        let x = x.round() * 4.0;
        let y = env_bottom - amp * (env_bottom - env_top);
        c.line(x, env_bottom, x, y, 1.0, LCD_GRID);
        if i > 0 {
            c.line(prev.0, prev.1, x, y, 2.0, LCD);
        }
        prev = (x, y);
    }
    c.line(env_x, env_bottom, env_x + env_w, env_bottom, 1.0, LCD_DIM);
}

fn channel_rect(i: usize) -> Rect {
    let col = i % 2;
    let row = i / 2;
    Rect::new(
        430.0 + col as f32 * 104.0,
        84.0 + row as f32 * 22.0,
        98.0,
        19.0,
    )
}

fn knob_x(i: usize) -> f32 {
    90.0 + i as f32 * 120.0
}

fn knob_cell(i: usize) -> Rect {
    Rect::new(knob_x(i) - 52.0, 154.0, 104.0, 100.0)
}

fn knob_norm(y: f32) -> f32 {
    (1.0 - (y - (KNOB_Y - KNOB_R)) / (KNOB_R * 2.0)).clamp(0.0, 1.0)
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
