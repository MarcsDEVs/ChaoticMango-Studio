// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Mango Facet EQ editor: native LYNX-style faceplate with 8 band rows.

use std::any::Any;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use nih_plug::prelude::*;
use os_plugkit::gui::{self, Button, Input};
use os_plugkit::vals::Vals;
use os_ui::{Canvas, Color, Font, Rect};

use crate::params::{BandType, FacetParams, PhaseMode};

pub const W: u32 = 900;
pub const H: u32 = 520;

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

const BANDS: usize = 8;
const BAND_H: f32 = 48.0;
const BAND_Y0: f32 = 110.0;
const BAND_GAP: f32 = 7.0;

/// Snapshot of one band's parameters for painting.
struct BandView {
    type_idx: usize,
    type_norm: f32,
    freq_norm: f32,
    freq_raw: f32,
    gain_norm: f32,
    gain_raw: f32,
    q_norm: f32,
    q_raw: f32,
    dyn_on: bool,
    thresh_norm: f32,
    thresh_raw: f32,
    range_norm: f32,
    range_raw: f32,
    attack_norm: f32,
    attack_raw: f32,
    release_norm: f32,
    release_raw: f32,
}

impl BandView {
    fn read(params: &FacetParams, band: usize) -> Self {
        let type_raw = params.band_type[band].value();
        let type_idx = type_raw as usize;
        let type_norm = norm_linear(type_raw as f32, 0.0, 15.0);
        let freq_raw = params.frequency[band].value();
        let freq_norm = norm_linear(freq_raw, 20.0, 20_000.0);
        let gain_raw = params.gain[band].value();
        let gain_norm = norm_linear(gain_raw, -24.0, 24.0);
        let q_raw = params.q[band].value();
        let q_norm = norm_linear(q_raw, 0.1, 10.0);
        let dyn_on = params.dynamics_on[band].value();
        let thresh_raw = params.threshold[band].value();
        let thresh_norm = norm_linear(thresh_raw, -60.0, 0.0);
        let range_raw = params.range[band].value();
        let range_norm = norm_linear(range_raw, -24.0, 24.0);
        let attack_raw = params.attack[band].value();
        let attack_norm = norm_linear(attack_raw, 0.1, 1000.0);
        let release_raw = params.release[band].value();
        let release_norm = norm_linear(release_raw, 1.0, 2000.0);
        Self {
            type_idx,
            type_norm,
            freq_norm,
            freq_raw,
            gain_norm,
            gain_raw,
            q_norm,
            q_raw,
            dyn_on,
            thresh_norm,
            thresh_raw,
            range_norm,
            range_raw,
            attack_norm,
            attack_raw,
            release_norm,
            release_raw,
        }
    }

    fn type_norm(&self) -> f32 {
        self.type_norm
    }
}

pub struct FacetEditor {
    params: Arc<FacetParams>,
    scale: AtomicU32,
    slot: gui::Slot,
}

impl FacetEditor {
    pub fn new(params: Arc<FacetParams>) -> Self {
        Self {
            params,
            scale: AtomicU32::new(1.0f32.to_bits()),
            slot: Default::default(),
        }
    }
}

impl Editor for FacetEditor {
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
    band: usize,
    kind: u8, // 0=freq, 1=gain, 2=q, 3=thresh, 4=range, 5=attack, 6=release
    cy: f32,
    r: f32,
}

struct Window {
    window: gui::Window,
    canvas: Canvas,
    buffer: Vec<u32>,
    size: (u32, u32),
    scale: f32,
    params: Arc<FacetParams>,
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
        // Phase mode tabs at the top.
        let tab_y = 60.0;
        let tab_w = 120.0;
        let tab_h = 30.0;
        for i in 0..3 {
            let tab = Rect::new(20.0 + i as f32 * (tab_w + 10.0), tab_y, tab_w, tab_h);
            if tab.contains(x, y) {
                let v = self.vals();
                v.edit_plain("phase mode", i as f32);
                self.dirty = true;
                return;
            }
        }

        for band in 0..BANDS {
            let by = BAND_Y0 + band as f32 * (BAND_H + BAND_GAP);
            let id = |kind: &str| format!("band{} {}", band + 1, kind);

            // Type knob.
            let tr = Rect::new(20.0, by + 8.0, 26.0, 26.0);
            if tr.contains(x, y) {
                let v = self.vals();
                let id = id("type");
                v.begin(id.as_str());
                v.set(id.as_str(), knob_norm(y, by + 21.0, 13.0));
                self.dragging = Some(Drag { band, kind: 0, cy: by + 21.0, r: 13.0 });
                self.dirty = true;
                return;
            }

            // Frequency knob.
            let fr = Rect::new(70.0, by + 8.0, 40.0, 40.0);
            if fr.contains(x, y) {
                let v = self.vals();
                let id = id("freq");
                v.begin(id.as_str());
                v.set(id.as_str(), knob_norm(y, by + 28.0, 20.0));
                self.dragging = Some(Drag { band, kind: 1, cy: by + 28.0, r: 20.0 });
                self.dirty = true;
                return;
            }

            // Gain knob.
            let gr = Rect::new(130.0, by + 8.0, 40.0, 40.0);
            if gr.contains(x, y) {
                let v = self.vals();
                let id = id("gain");
                v.begin(id.as_str());
                v.set(id.as_str(), knob_norm(y, by + 28.0, 20.0));
                self.dragging = Some(Drag { band, kind: 2, cy: by + 28.0, r: 20.0 });
                self.dirty = true;
                return;
            }

            // Q knob.
            let qr = Rect::new(190.0, by + 8.0, 40.0, 40.0);
            if qr.contains(x, y) {
                let v = self.vals();
                let id = id("q");
                v.begin(id.as_str());
                v.set(id.as_str(), knob_norm(y, by + 28.0, 20.0));
                self.dragging = Some(Drag { band, kind: 3, cy: by + 28.0, r: 20.0 });
                self.dirty = true;
                return;
            }

            // Dynamics toggle button.
            let dr = Rect::new(250.0, by + 8.0, 60.0, 24.0);
            if dr.contains(x, y) {
                let v = self.vals();
                let id = id("dyn");
                let on = v.norm(id.as_str()) > 0.5;
                v.edit_plain(id.as_str(), if on { 0.0 } else { 1.0 });
                self.dirty = true;
                return;
            }

            // Dynamics small knobs.
            let dk = [330.0, 410.0, 490.0, 570.0];
            for (k, dx) in dk.iter().enumerate() {
                let kr = Rect::new(*dx, by + 8.0, 32.0, 32.0);
                if kr.contains(x, y) {
                    let field = match k {
                        0 => "thresh",
                        1 => "range",
                        2 => "attack",
                        _ => "release",
                    };
                    let v = self.vals();
                    let id = id(field);
                    v.begin(id.as_str());
                    v.set(id.as_str(), knob_norm(y, by + 24.0, 16.0));
                    self.dragging = Some(Drag {
                        band,
                        kind: 4 + k as u8,
                        cy: by + 24.0,
                        r: 16.0,
                    });
                    self.dirty = true;
                    return;
                }
            }
        }
    }

    fn moved(&mut self, _x: f32, y: f32) {
        if let Some(drag) = &self.dragging {
            if let Some(v) = &mut self.vals {
                let id = match drag.kind {
                    0 => format!("band{} type", drag.band + 1),
                    1 => format!("band{} freq", drag.band + 1),
                    2 => format!("band{} gain", drag.band + 1),
                    3 => format!("band{} Q", drag.band + 1),
                    4 => format!("band{} thresh", drag.band + 1),
                    5 => format!("band{} range", drag.band + 1),
                    6 => format!("band{} attack", drag.band + 1),
                    _ => format!("band{} release", drag.band + 1),
                };
                v.set(id.as_str(), knob_norm(y, drag.cy, drag.r));
            }
            self.dirty = true;
        }
    }

    fn paint(&mut self) {
        self.dirty = false;
        let mode = match self.params.phase_mode.value() {
            1 => PhaseMode::NaturalPhase,
            2 => PhaseMode::LinearPhase,
            _ => PhaseMode::ZeroLatency,
        };
        // Read every band's values once per frame so the editor never blocks the audio thread.
        let bands: Vec<BandView> = (0..BANDS).map(|i| BandView::read(&self.params, i)).collect();
        let c = &mut self.canvas;
        c.begin_frame(None);
        c.clear(BG);
        paint_chrome(c, mode);
        paint_bands(c, &bands);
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

fn paint_chrome(c: &mut Canvas, mode: PhaseMode) {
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
    c.text(Font::new(15).bold(), 104.0, 17.0, TEXT, "Facet EQ");
    c.text(SMALL, 104.0, 36.0, DIM, "8-band dynamic parametric EQ");

    // Phase mode tabs.
    let names = ["Zero", "Natural", "Linear"];
    for i in 0..3 {
        let active = i as u8 == mode as u8;
        let t = Rect::new(20.0 + i as f32 * 130.0, 60.0, 120.0, 30.0);
        let (top, bottom) = if active {
            (ACCENT.shade(-0.58), ACCENT.shade(-0.76))
        } else {
            (Color::rgb(0x262a31), Color::rgb(0x181b20))
        };
        c.fill_rect_gradient(t, top, bottom, 2.0);
        c.stroke_rrect(t, 2.0, 1.0, if active { ACCENT.with_alpha(190) } else { EDGE });
        if active {
            c.fill_rect(Rect::new(t.x + 2.0, t.y + 1.0, t.w - 4.0, 2.0), ACCENT);
        }
        c.text_center(
            LABEL,
            Rect::new(t.x + 10.0, t.y, t.w - 20.0, t.h),
            if active { ACCENT } else { DIM },
            names[i],
        );
    }

    // Column labels.
    c.text(LABEL, 70.0, 84.0, DIM, "FREQ");
    c.text(LABEL, 130.0, 84.0, DIM, "GAIN");
    c.text(LABEL, 190.0, 84.0, DIM, "Q");
    c.text(LABEL, 250.0, 84.0, DIM, "DYN");
    c.text(LABEL, 330.0, 84.0, DIM, "THRESH");
    c.text(LABEL, 410.0, 84.0, DIM, "RANGE");
    c.text(LABEL, 490.0, 84.0, DIM, "ATTACK");
    c.text(LABEL, 570.0, 84.0, DIM, "RELEASE");
    c.line(20.0, 96.0, W as f32 - 20.0, 96.0, 1.0, EDGE);
}

fn paint_bands(c: &mut Canvas, bands: &[BandView]) {
    let type_names = [
        "Bell", "LShelf", "HShelf", "LC6", "LC12", "LC24", "LC48", "LC96",
        "HC6", "HC12", "HC24", "HC48", "HC96", "Notch", "BandPass", "Tilt",
    ];

    for (band, bv) in bands.iter().enumerate() {
        let by = BAND_Y0 + band as f32 * (BAND_H + BAND_GAP);
        let band_rect = Rect::new(16.0, by - 4.0, W as f32 - 32.0, BAND_H);
        c.fill_rect_gradient(band_rect, PANEL, PANEL_BOT, 3.0);
        c.stroke_rrect(band_rect, 3.0, 1.0, EDGE);

        // Band number.
        c.text_center(
            VALUE,
            Rect::new(20.0, by + 12.0, 30.0, 14.0),
            ACCENT,
            &format!("{}", band + 1),
        );

        // Type knob + label.
        let type_label = type_names.get(bv.type_idx.min(15)).copied().unwrap_or("Bell");
        draw_knob(c, 46.0, by + 21.0, 13.0, bv.type_norm(), ACCENT);
        c.text_center(
            SMALL,
            Rect::new(20.0, by + 36.0, 52.0, 10.0),
            DIM,
            type_label,
        );

        // Freq knob + label.
        draw_knob(c, 90.0, by + 28.0, 20.0, bv.freq_norm, ACCENT);
        c.text_center(
            VALUE,
            Rect::new(70.0, by + 50.0, 60.0, 12.0),
            TEXT,
            &format!("{:.0} Hz", bv.freq_raw),
        );

        // Gain knob + label.
        draw_knob(c, 150.0, by + 28.0, 20.0, bv.gain_norm, ACCENT);
        c.text_center(
            VALUE,
            Rect::new(130.0, by + 50.0, 60.0, 12.0),
            TEXT,
            &format!("{:.0} dB", bv.gain_raw),
        );

        // Q knob + label.
        draw_knob(c, 210.0, by + 28.0, 20.0, bv.q_norm, ACCENT);
        c.text_center(
            VALUE,
            Rect::new(190.0, by + 50.0, 60.0, 12.0),
            TEXT,
            &format!("{:.1}", bv.q_raw),
        );

        // Dynamics toggle.
        let dr = Rect::new(250.0, by + 8.0, 60.0, 24.0);
        c.fill_rrect(dr, 4.0, if bv.dyn_on { ACCENT } else { Color::rgb(0x2c323a) });
        c.stroke_rrect(dr, 4.0, 1.0, if bv.dyn_on { ACCENT } else { Color::rgb(0x4a4a56) });
        c.text_center(LABEL, dr, TEXT, if bv.dyn_on { "DYN ON" } else { "DYN OFF" });

        // Dynamics knobs (small).
        let dyn_x = [330.0, 410.0, 490.0, 570.0];
        let dyn_labels = ["THRESH", "RANGE", "ATTACK", "RELEASE"];
        let dyn_values = [
            bv.thresh_norm, bv.range_norm, bv.attack_norm, bv.release_norm,
        ];
        let dyn_raw = [
            bv.thresh_raw, bv.range_raw, bv.attack_raw, bv.release_raw,
        ];
        for (k, dx) in dyn_x.iter().enumerate() {
            draw_knob(
                c,
                *dx,
                by + 24.0,
                16.0,
                dyn_values[k],
                if bv.dyn_on { ACCENT } else { Color::rgb(0x5a6b7c) },
            );
            c.text_center(
                SMALL,
                Rect::new(*dx - 16.0, by + 42.0, 64.0, 10.0),
                DIM,
                dyn_labels[k],
            );
            // small value under label
            c.text_center(
                VALUE,
                Rect::new(*dx - 16.0, by + 52.0, 64.0, 10.0),
                DIM,
                &format!("{:.0}", dyn_raw[k]),
            );
        }
    }
}

fn norm_linear(value: f32, min: f32, max: f32) -> f32 {
    ((value - min) / (max - min)).clamp(0.0, 1.0)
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
