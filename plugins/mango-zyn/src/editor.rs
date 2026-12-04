// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Mango Zyn's native editor in ZynAddSubFX's standard shape: a master panel, a kit page, the three instrument
//! engines (ADsynth, SSynth, PADsynth) with their oscillator/envelope/filter/LFO/voice pages, and the effect racks.
//! Every control is a real path in Zyn's part-0/kit-0 schema; edits go through `ZynShared`'s fixed-size queue, so the
//! audio thread never allocates. The "All" page keeps the complete searchable parameter browser.

use std::any::Any;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use nih_plug::prelude::*;
use os_plugkit::gui::{self, Button, Input};
use os_ui::{Canvas, Color, Font, Rect};

use crate::shared::ZynShared;

pub const W: u32 = 1120;
pub const H: u32 = 760;

const BG: Color = Color::rgb(0x17171b);
const TOP: Color = Color::rgb(0x1d1d22);
const PANEL: Color = Color::rgb(0x202026);
const PANEL_HI: Color = Color::rgb(0x2a2a32);
const BORDER: Color = Color::rgb(0x3a3a44);
const TEXT: Color = Color::rgb(0xdddddd);
const DIM: Color = Color::rgb(0x8a8a96);
const FAINT: Color = Color::rgb(0x60606c);
const ACCENT: Color = Color::rgb(0xf2a33c);
const ACCENT_DARK: Color = Color::rgb(0x8f5c17);
const BAR: Color = Color::rgb(0x35353f);

const TITLE: Font = Font::new(22).bold();
const LABEL: Font = Font::new(11);
const SMALL: Font = Font::new(9);
const BOLD: Font = Font::new(10).bold();
const TAB_FONT: Font = Font::new(10).bold();

const TOP_H: f32 = 54.0;
const TABS_Y: f32 = 57.0;
const TABS_H: f32 = 27.0;
const SUB_Y: f32 = 87.0;
const SUB_H: f32 = 24.0;
const CONTENT_Y: f32 = 119.0;
const CONTENT_Y_NO_SUB: f32 = 92.0;
const FOOTER_H: f32 = 28.0;
const KNOB_R: f32 = 21.0;
const COLS: usize = 6;
const CELL_H: f32 = 82.0;
const SECTION_HEAD: f32 = 23.0;
const SECTION_PAD: f32 = 9.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Master,
    Kit,
    Ad,
    Sub,
    Pad,
    Fx,
    All,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Sub {
    Osc,
    Amp,
    Freq,
    Filter,
    Lfo,
    Voice,
    Global,
    Bandwidth,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FxSlot {
    Part(u8),
    System(u8),
    Insert(u8),
}

const PAGES: [(&str, Page); 7] = [
    ("MASTER", Page::Master),
    ("KIT", Page::Kit),
    ("ADDSYNTH", Page::Ad),
    ("SUBSYNTH", Page::Sub),
    ("PADSYNTH", Page::Pad),
    ("EFFECTS", Page::Fx),
    ("ALL", Page::All),
];

const AD_TABS: [(&str, Sub); 7] = [
    ("OSCILLATOR", Sub::Osc),
    ("AMP ENV", Sub::Amp),
    ("FREQ ENV", Sub::Freq),
    ("FILTER", Sub::Filter),
    ("LFO", Sub::Lfo),
    ("VOICE", Sub::Voice),
    ("GLOBAL", Sub::Global),
];

const SUB_TABS: [(&str, Sub); 6] = [
    ("OSCILLATOR", Sub::Osc),
    ("AMP ENV", Sub::Amp),
    ("FREQ ENV", Sub::Freq),
    ("BANDWIDTH", Sub::Bandwidth),
    ("FILTER", Sub::Filter),
    ("GLOBAL", Sub::Global),
];

const PAD_TABS: [(&str, Sub); 6] = [
    ("OSCILLATOR", Sub::Osc),
    ("AMP ENV", Sub::Amp),
    ("FREQ ENV", Sub::Freq),
    ("FILTER", Sub::Filter),
    ("LFO", Sub::Lfo),
    ("GLOBAL", Sub::Global),
];

pub struct ZynEditor {
    shared: Arc<ZynShared>,
    scale: AtomicU32,
    slot: gui::Slot,
}

impl ZynEditor {
    pub fn new(shared: Arc<ZynShared>) -> Self {
        Self {
            shared,
            scale: AtomicU32::new(1.0f32.to_bits()),
            slot: Default::default(),
        }
    }
}

impl Editor for ZynEditor {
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
                page: Page::Master,
                sub: Sub::Osc,
                fx_slot: FxSlot::System(0),
                part: 0,
                scroll: 0.0,
                list_scroll: 0,
                query: String::new(),
                search_focus: false,
                hits: Vec::new(),
                tabs: Vec::new(),
                subs: Vec::new(),
                fx_buttons: Vec::new(),
                parts: Vec::new(),
                dragging: None,
                selected: None,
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
    paths: Vec<String>,
}

fn sec(title: &str, prefix: &str, names: &[&str]) -> Section {
    Section {
        title: title.to_string(),
        paths: names.iter().map(|name| format!("{prefix}{name}")).collect(),
    }
}

const AD: &str = "/part0/kit0/adpars/VoicePar0/";
const AD_GLOBAL: &str = "/part0/kit0/adpars/GlobalPar/";
const SUB: &str = "/part0/kit0/subpars/";
const PAD: &str = "/part0/kit0/padpars/";
const PART: &str = "/part0/";

fn envelope(prefix: &str, title: &str) -> Section {
    sec(
        title,
        prefix,
        &[
            "Pfreemode",
            "Penvsustain",
            "Penvstretch",
            "Pforcedrelease",
            "Plinearenvelope",
            "Prepeating",
            "A_dt",
            "D_dt",
            "R_dt",
            "PA_dt",
            "PD_dt",
            "PR_dt",
            "PA_val",
            "PD_val",
            "PS_val",
            "PR_val",
        ],
    )
}

fn lfo(prefix: &str, title: &str) -> Section {
    sec(
        title,
        prefix,
        &[
            "freq",
            "Pintensity",
            "Pstartphase",
            "Pcutoff",
            "PLFOtype",
            "Prandomness",
            "Pfreqrand",
            "delay",
            "fadein",
            "fadeout",
            "Pcontinous",
            "Pstretch",
            "numerator",
            "denominator",
        ],
    )
}

fn filter(prefix: &str, title: &str) -> Section {
    sec(
        title,
        prefix,
        &[
            "Pcategory",
            "Ptype",
            "Pstages",
            "basefreq",
            "baseq",
            "freqtracking",
            "gain",
            "Phpf",
            "Plpf",
            "Pnumformants",
            "Pformantslowness",
            "Pvowelclearness",
            "Pcenterfreq",
            "Poctavesfreq",
            "Psequencesize",
            "Psequencestretch",
            "Psequencereversed",
        ],
    )
}

fn voices(prefix: &str, title: &str) -> Section {
    sec(
        title,
        prefix,
        &[
            "Enabled",
            "Type",
            "PDelay",
            "Presonance",
            "Poscilphase",
            "PFMoscilphase",
            "PDetune",
            "PCoarseDetune",
            "PDetuneType",
            "octave",
            "coarsedetune",
            "volume",
            "PPanning",
            "PVolumeminus",
            "PAmpVelocityScaleFunction",
            "PAAEnabled",
            "PAmpEnvelopeEnabled",
            "PAmpLfoEnabled",
            "PFilterEnabled",
            "PFilterEnvelopeEnabled",
            "PFilterLfoEnabled",
            "PFreqEnvelopeEnabled",
            "PFreqLfoEnabled",
            "PFilterVelocityScale",
            "PFilterVelocityScaleFunction",
            "PFMEnabled",
            "PFMVoice",
            "FMvolume",
            "PFMVolumeDamp",
            "PFMVelocityScaleFunction",
            "PFMDetune",
            "PFMCoarseDetune",
            "PFMDetuneType",
            "PFMFixedFreq",
            "PFMFreqEnvelopeEnabled",
            "PFMAmpEnvelopeEnabled",
            "PsyncEnabled",
            "FMoctave",
            "FMcoarsedetune",
            "Unison_size",
            "Unison_phase_randomness",
            "Unison_frequency_spread",
            "Unison_stereo_spread",
            "Unison_vibratto",
            "Unison_vibratto_speed",
            "Unison_invert_phase",
        ],
    )
}

fn oscillator(prefix: &str, title: &str) -> Section {
    sec(
        title,
        prefix,
        &[
            "Pcurrentbasefunc",
            "Pbasefuncpar",
            "Prand",
            "Pamprandpower",
            "Pamprandtype",
            "Phmagtype",
            "Pwaveshaping",
            "Pwaveshapingfunction",
            "Pfiltertype",
            "Pfilterpar1",
            "Pfilterpar2",
            "Pfilterbeforews",
            "Psatype",
            "Psapar",
            "Pharmonicshift",
            "Pharmonicshiftfirst",
            "Pmodulation",
            "Pmodulationpar1",
            "Pmodulationpar2",
            "Pmodulationpar3",
            "Padaptiveharmonics",
            "Padaptiveharmonicsbasefreq",
            "Padaptiveharmonicspower",
            "Padaptiveharmonicspar",
        ],
    )
}

fn part_controls() -> Section {
    sec(
        "PART 01",
        PART,
        &[
            "Pvolume",
            "Volume",
            "Ppanning",
            "Pkeyshift",
            "Pkeylimit",
            "Pvoicelimit",
            "Pminkey",
            "Pmaxkey",
            "Pvelsns",
            "Pveloffs",
            "Penabled",
            "Pnoteon",
            "Pkitmode",
            "Pdrummode",
            "Ppolymode",
            "Plegatomode",
            "Prcvchn",
        ],
    )
}

fn kit_controls() -> Section {
    sec(
        "KIT 01",
        "/part0/kit0/",
        &[
            "Penabled",
            "Pmuted",
            "Pminkey",
            "Pmaxkey",
            "Padenabled",
            "Psubenabled",
            "Ppadenabled",
            "Psendtoparteffect",
        ],
    )
}

fn controls() -> Section {
    sec(
        "MIDI / CONTROLLERS",
        PART,
        &[
            "ctl/panning.depth",
            "ctl/filtercutoff.depth",
            "ctl/filterq.depth",
            "ctl/bandwidth.depth",
            "ctl/bandwidth.exponential",
            "ctl/modwheel.depth",
            "ctl/modwheel.exponential",
            "ctl/pitchwheel.is_split",
            "ctl/pitchwheel.bendrange",
            "ctl/expression.receive",
            "ctl/fmamp.receive",
            "ctl/volume.receive",
            "ctl/sustain.receive",
            "ctl/portamento.portamento",
            "ctl/portamento.time",
            "ctl/portamento.proportional",
            "ctl/portamento.propRate",
            "ctl/portamento.propDepth",
            "ctl/portamento.pitchthresh",
            "ctl/portamento.pitchthreshtype",
            "ctl/portamento.updowntimestretch",
        ],
    )
}

fn sections(page: Page, sub_page: Sub, fx: FxSlot, part: usize) -> Vec<Section> {
    let mut out = match page {
        Page::Master => vec![
            sec(
                "MASTER",
                "/",
                &["volume", "Volume", "Pvolume", "Pkeyshift", "tempo"],
            ),
            part_controls(),
            controls(),
        ],
        Page::Kit => {
            let mut out = vec![kit_controls(), part_controls()];
            out.push(sec(
                "PART ROUTING",
                PART,
                &["Pefxroute0", "Pefxbypass0", "polyType"],
            ));
            out.push(sec(
                "KIT ADDSYNTH",
                AD,
                &["Enabled", "volume", "PPanning", "PDetune", "PCoarseDetune"],
            ));
            out.push(sec(
                "KIT SUBSYNTH",
                SUB,
                &["Pstereo", "Volume", "PPanning", "PDetune", "PCoarseDetune"],
            ));
            out.push(sec(
                "KIT PADSYNTH",
                PAD,
                &["PVolume", "PPanning", "PStereo", "PDetune", "PCoarseDetune"],
            ));
            out
        }
        Page::Ad => match sub_page {
            Sub::Osc => vec![
                oscillator(&format!("{AD}OscilSmp/"), "OSCILLATOR"),
                sec(
                    "VOICE TUNING",
                    AD,
                    &[
                        "PDetune",
                        "PCoarseDetune",
                        "PDetuneType",
                        "octave",
                        "coarsedetune",
                        "Pfixedfreq",
                        "PfixedfreqET",
                        "PBendAdjust",
                        "POffsetHz",
                        "Poscilphase",
                        "Prand",
                        "Pamprandpower",
                        "Pamprandtype",
                    ],
                ),
            ],
            Sub::Amp => vec![
                envelope(&format!("{AD_GLOBAL}AmpEnvelope/"), "GLOBAL AMP ENVELOPE"),
                envelope(&format!("{AD}AmpEnvelope/"), "VOICE AMP ENVELOPE"),
            ],
            Sub::Freq => vec![
                envelope(
                    &format!("{AD_GLOBAL}FreqEnvelope/"),
                    "GLOBAL FREQUENCY ENVELOPE",
                ),
                envelope(&format!("{AD}FreqEnvelope/"), "VOICE FREQUENCY ENVELOPE"),
                envelope(&format!("{AD}FMFreqEnvelope/"), "FM FREQUENCY ENVELOPE"),
            ],
            Sub::Filter => vec![
                filter(&format!("{AD_GLOBAL}GlobalFilter/"), "GLOBAL FILTER"),
                filter(&format!("{AD}VoiceFilter/"), "VOICE FILTER"),
                envelope(
                    &format!("{AD_GLOBAL}FilterEnvelope/"),
                    "GLOBAL FILTER ENVELOPE",
                ),
                envelope(&format!("{AD}FilterEnvelope/"), "VOICE FILTER ENVELOPE"),
            ],
            Sub::Lfo => vec![
                lfo(&format!("{AD_GLOBAL}FreqLfo/"), "GLOBAL FREQUENCY LFO"),
                lfo(&format!("{AD_GLOBAL}AmpLfo/"), "GLOBAL AMPLITUDE LFO"),
                lfo(&format!("{AD_GLOBAL}FilterLfo/"), "GLOBAL FILTER LFO"),
                lfo(&format!("{AD}FreqLfo/"), "VOICE FREQUENCY LFO"),
                lfo(&format!("{AD}AmpLfo/"), "VOICE AMPLITUDE LFO"),
                lfo(&format!("{AD}FilterLfo/"), "VOICE FILTER LFO"),
            ],
            Sub::Voice => vec![voices(AD, "VOICE 01")],
            Sub::Global => vec![
                sec(
                    "GLOBAL VOICE",
                    AD_GLOBAL,
                    &[
                        "PDetune",
                        "PCoarseDetune",
                        "PDetuneType",
                        "PBandwidth",
                        "PPanning",
                        "Volume",
                        "PAmpVelocityScaleFunction",
                        "Fadein_adjustment",
                        "PPunchStrength",
                        "PPunchTime",
                        "PPunchStretch",
                        "PPunchVelocitySensing",
                        "PFilterVelocityScale",
                        "PFilterVelocityScaleFunction",
                        "Hrandgrouping",
                        "octave",
                        "coarsedetune",
                    ],
                ),
                sec(
                    "GLOBAL RESONANCE",
                    &format!("{AD_GLOBAL}Reson/"),
                    &[
                        "Penabled",
                        "Pprotectthefundamental",
                        "PmaxdB",
                        "Pcenterfreq",
                        "Poctavesfreq",
                    ],
                ),
            ],
            Sub::Bandwidth => Vec::new(),
        },
        Page::Sub => match sub_page {
            Sub::Osc => vec![
                sec(
                    "SUBTRACTIVE OSCILLATOR",
                    SUB,
                    &[
                        "Pnumstages",
                        "Pbandwidth",
                        "Pbwscale",
                        "Phmagtype",
                        "Pstart",
                        "octave",
                        "coarsedetune",
                        "PDetune",
                        "PCoarseDetune",
                        "PDetuneType",
                        "POvertoneSpread.type",
                        "POvertoneSpread.par1",
                        "POvertoneSpread.par2",
                        "POvertoneSpread.par3",
                        "Phmag0",
                        "Phrelbw0",
                    ],
                ),
                sec(
                    "SUBTRACTIVE VOICE",
                    SUB,
                    &[
                        "Pstereo",
                        "Volume",
                        "PPanning",
                        "AmpVelocityScaleFunction",
                        "PAmpVelocityScaleFunction",
                        "PGlobalFilterVelocityScale",
                        "PGlobalFilterVelocityScaleFunction",
                        "Pfixedfreq",
                        "PfixedfreqET",
                        "PBendAdjust",
                        "POffsetHz",
                    ],
                ),
            ],
            Sub::Amp => vec![envelope(
                &format!("{SUB}AmpEnvelope/"),
                "AMPLITUDE ENVELOPE",
            )],
            Sub::Freq => vec![envelope(
                &format!("{SUB}FreqEnvelope/"),
                "FREQUENCY ENVELOPE",
            )],
            Sub::Bandwidth => vec![envelope(
                &format!("{SUB}BandWidthEnvelope/"),
                "BANDWIDTH ENVELOPE",
            )],
            Sub::Filter => vec![
                filter(&format!("{SUB}GlobalFilter/"), "GLOBAL FILTER"),
                envelope(&format!("{SUB}GlobalFilterEnvelope/"), "FILTER ENVELOPE"),
            ],
            Sub::Global => vec![
                sec(
                    "GLOBAL",
                    SUB,
                    &[
                        "Pstereo",
                        "Volume",
                        "PPanning",
                        "PAmpVelocityScaleFunction",
                        "PGlobalFilterVelocityScale",
                        "PGlobalFilterVelocityScaleFunction",
                        "Pfixedfreq",
                        "PfixedfreqET",
                        "PBendAdjust",
                        "POffsetHz",
                        "PFreqEnvelopeEnabled",
                        "PBandWidthEnvelopeEnabled",
                        "PGlobalFilterEnabled",
                        "Pstart",
                        "octave",
                        "coarsedetune",
                    ],
                ),
                sec(
                    "AMPLITUDE ENVELOPE",
                    &format!("{SUB}AmpEnvelope/"),
                    &[
                        "Penvsustain",
                        "Penvstretch",
                        "Pforcedrelease",
                        "A_dt",
                        "D_dt",
                        "R_dt",
                    ],
                ),
            ],
            Sub::Lfo | Sub::Voice => Vec::new(),
        },
        Page::Pad => match sub_page {
            Sub::Osc => vec![
                sec(
                    "PADSYNTH",
                    PAD,
                    &[
                        "Pmode",
                        "Pbwscale",
                        "Pbandwidth",
                        "Pquality.samplesize",
                        "Pquality.basenote",
                        "Pquality.smpoct",
                        "Pquality.oct",
                        "Phrpos.type",
                        "Phrpos.par1",
                        "Phrpos.par2",
                        "Phrpos.par3",
                        "Php.base.type",
                        "Php.base.par1",
                        "Php.freqmult",
                        "Php.modulator.par1",
                        "Php.modulator.freq",
                        "Php.width",
                        "Php.amp.mode",
                        "Php.amp.type",
                        "Php.amp.par1",
                        "Php.amp.par2",
                        "Php.autoscale",
                        "Php.onehalf",
                    ],
                ),
                sec(
                    "PAD OSCILLATOR",
                    &format!("{PAD}oscilgen/"),
                    &[
                        "Pcurrentbasefunc",
                        "Pbasefuncpar",
                        "Phmagtype",
                        "Prand",
                        "Pamprandpower",
                        "Pamprandtype",
                        "Pwaveshaping",
                        "Pwaveshapingfunction",
                        "Pharmonicshift",
                        "Pmodulation",
                        "Pmodulationpar1",
                        "Pmodulationpar2",
                        "Pmodulationpar3",
                        "Padaptiveharmonics",
                        "Padaptiveharmonicsbasefreq",
                        "Padaptiveharmonicspower",
                        "Padaptiveharmonicspar",
                    ],
                ),
            ],
            Sub::Amp => vec![envelope(
                &format!("{PAD}AmpEnvelope/"),
                "AMPLITUDE ENVELOPE",
            )],
            Sub::Freq => vec![envelope(
                &format!("{PAD}FreqEnvelope/"),
                "FREQUENCY ENVELOPE",
            )],
            Sub::Filter => vec![
                filter(&format!("{PAD}GlobalFilter/"), "GLOBAL FILTER"),
                envelope(&format!("{PAD}FilterEnvelope/"), "FILTER ENVELOPE"),
            ],
            Sub::Lfo => vec![
                lfo(&format!("{PAD}FreqLfo/"), "FREQUENCY LFO"),
                lfo(&format!("{PAD}AmpLfo/"), "AMPLITUDE LFO"),
                lfo(&format!("{PAD}FilterLfo/"), "FILTER LFO"),
            ],
            Sub::Voice | Sub::Global => vec![sec(
                "GLOBAL",
                PAD,
                &[
                    "PVolume",
                    "PPanning",
                    "PStereo",
                    "PAmpVelocityScaleFunction",
                    "PFilterVelocityScale",
                    "PFilterVelocityScaleFunction",
                    "Pfixedfreq",
                    "PfixedfreqET",
                    "PBendAdjust",
                    "POffsetHz",
                    "PPunchStrength",
                    "PPunchTime",
                    "PPunchStretch",
                    "PPunchVelocitySensing",
                    "PDetune",
                    "PCoarseDetune",
                    "PDetuneType",
                    "octave",
                    "coarsedetune",
                ],
            )],
            Sub::Bandwidth => Vec::new(),
        },
        Page::Fx => effect_sections(fx),
        Page::All => Vec::new(),
    };
    // The pages show one part at a time; the shared schema already has every part.
    if part != 0 {
        let from = "/part0/";
        let to = format!("/part{part}/");
        let title = format!("PART {:02}", part + 1);
        for section in &mut out {
            for path in &mut section.paths {
                if let Some(rest) = path.strip_prefix(from) {
                    *path = format!("{to}{rest}");
                }
            }
            section.title = section.title.replace("PART 01", &title);
        }
    }
    out
}

fn effect_sections(slot: FxSlot) -> Vec<Section> {
    let base = match slot {
        FxSlot::Part(n) => format!("/part0/partefx{n}/"),
        FxSlot::System(n) => format!("/sysefx{n}/"),
        FxSlot::Insert(n) => format!("/insefx{n}/"),
    };
    let mut out = vec![sec(
        "EFFECT",
        &base,
        &[
            "preset",
            "efftype",
            "Pvolume",
            "Ppanning",
            "numerator",
            "denominator",
            "parameter0",
        ],
    )];
    out.push(filter(&format!("{base}filterpars/"), "EFFECT FILTER"));
    let types: [(&str, &[&str]); 10] = [
        (
            "PHASER",
            &[
                "lfo.Pfreq",
                "lfo.Prandomness",
                "lfo.PLFOtype",
                "lfo.Pstereo",
                "Pdepth",
                "Pfb",
                "Pstages",
                "Plrcross",
                "Poffset",
                "Poutsub",
                "Pphase",
                "Pwidth",
                "Phyper",
                "Pdistortion",
                "Panalog",
            ],
        ),
        (
            "ALIENWAH",
            &[
                "Pfreq",
                "Pfreqrnd",
                "PLFOtype",
                "PStereo",
                "Pdepth",
                "Pfeedback",
                "Pdelay",
                "Plrcross",
                "Pphase",
            ],
        ),
        (
            "CHORUS",
            &[
                "Pfreq",
                "Pfreqrnd",
                "PLFOtype",
                "PStereo",
                "Pdepth",
                "Pdelay",
                "Pfeedback",
                "Plrcross",
                "Pflangemode",
                "Poutsub",
            ],
        ),
        (
            "DISTORTION",
            &[
                "Plrcross",
                "Pdrive",
                "Plevel",
                "Ptype",
                "Pnegate",
                "Plpf",
                "Phpf",
                "Pstereo",
                "Pprefiltering",
                "Pfuncpar",
                "Poffset",
            ],
        ),
        (
            "ECHO",
            &["Pdelay", "Plrdelay", "Plrcross", "Pfb", "Phidamp"],
        ),
        (
            "REVERB",
            &[
                "Ptime",
                "Pidelay",
                "Pidelayfb",
                "Plpf",
                "Phpf",
                "Plohidamp",
                "Ptype",
                "Proomsize",
                "Pbandwidth",
            ],
        ),
        (
            "DYNAMIC FILTER",
            &[
                "Pfreq",
                "Pfreqrnd",
                "PLFOtype",
                "PStereo",
                "Pdepth",
                "Pampsns",
                "Pampsnsinv",
                "Pampsmooth",
            ],
        ),
        (
            "SYMPATHETIC",
            &[
                "Pq",
                "Pdrive",
                "Plevel",
                "Punison_frequency_spread",
                "Pnegate",
                "Plpf",
                "Phpf",
                "Punison_size",
                "Pstrings",
                "Pbasenote",
            ],
        ),
        (
            "REVERSE",
            &["Pdelay", "Pstereo", "Pphase", "Pcrossfade", "Psyncmode"],
        ),
        (
            "EQ",
            &[
                "Pvolume",
                "EQ/filter0/Ptype",
                "EQ/filter0/Pfreq",
                "EQ/filter0/Pgain",
                "EQ/filter0/Pq",
                "EQ/filter0/Pstages",
            ],
        ),
    ];
    for (title, names) in types {
        out.push(sec(title, &base, names));
    }
    out
}

fn pretty(path: &str) -> String {
    let name = path.rsplit('/').next().unwrap_or(path);
    let mut out = String::with_capacity(name.len());
    let mut upper = true;
    for c in name.chars() {
        if c == '_' || c == '.' {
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
    if p.is_toggle {
        return if p.value() >= 0.5 { "ON" } else { "OFF" }.into();
    }
    let span = p.max - p.min;
    if p.is_int {
        format!("{:.0}", p.value())
    } else if span >= 100.0 {
        format!("{:.1}", p.value())
    } else if span >= 1.0 {
        format!("{:.2}", p.value())
    } else {
        format!("{:.3}", p.value())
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
    shared: Arc<ZynShared>,
    page: Page,
    sub: Sub,
    fx_slot: FxSlot,
    part: usize,
    scroll: f32,
    list_scroll: usize,
    query: String,
    search_focus: bool,
    hits: Vec<(Rect, usize)>,
    tabs: Vec<(Rect, Page)>,
    subs: Vec<(Rect, Sub)>,
    fx_buttons: Vec<(Rect, FxSlot)>,
    parts: Vec<(Rect, usize)>,
    dragging: Option<Drag>,
    selected: Option<usize>,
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
        if matches!(self.page, Page::Ad | Page::Sub | Page::Pad) {
            CONTENT_Y
        } else if self.page == Page::Fx {
            CONTENT_Y_NO_SUB + 30.0
        } else {
            CONTENT_Y_NO_SUB
        }
    }

    fn content_bottom(&self) -> f32 {
        H as f32 - FOOTER_H
    }

    fn down(&mut self, x: f32, y: f32, reset: bool) {
        // Master volume in the top bar: the knob itself, not the whole header corner.
        let (vx, vy) = (x - (W as f32 - 58.0), y - 25.0);
        if vx * vx + vy * vy <= 22.0 * 22.0 {
            self.dragging = Some(Drag::Volume { cy: 25.0, r: 17.0 });
            self.set_path("volume", knob_value(y, 25.0, 17.0));
            self.dirty = true;
            return;
        }
        if let Some(&(_, part)) = self.parts.iter().find(|(r, _)| r.contains(x, y)) {
            self.part = part;
            self.scroll = 0.0;
            self.selected = None;
            self.dirty = true;
            return;
        }
        if let Some(&(_, page)) = self.tabs.iter().find(|(r, _)| r.contains(x, y)) {
            self.page = page;
            self.scroll = 0.0;
            self.list_scroll = 0;
            self.search_focus = false;
            self.sub = match page {
                Page::Sub => Sub::Osc,
                Page::Pad => Sub::Osc,
                _ => Sub::Osc,
            };
            self.dirty = true;
            return;
        }
        if let Some(&(_, sub_page)) = self.subs.iter().find(|(r, _)| r.contains(x, y)) {
            self.sub = sub_page;
            self.scroll = 0.0;
            self.dirty = true;
            return;
        }
        if let Some(&(_, slot)) = self.fx_buttons.iter().find(|(r, _)| r.contains(x, y)) {
            self.fx_slot = slot;
            self.scroll = 0.0;
            self.dirty = true;
            return;
        }
        if self.page == Page::All {
            let search = Rect::new(30.0, CONTENT_Y_NO_SUB + 6.0, 430.0, 24.0);
            if search.contains(x, y) {
                self.search_focus = true;
                self.dirty = true;
                return;
            }
            self.search_focus = false;
            let top = CONTENT_Y_NO_SUB + 46.0;
            if y >= top {
                let row = ((y - top) / 21.0) as usize;
                let params = self.params();
                let visible = self.visible(&params);
                if let Some(&index) = visible.get(self.list_scroll + row) {
                    self.selected = Some(index);
                    let p = &params[index];
                    if p.is_toggle {
                        let value = if p.value() >= 0.5 { 0.0 } else { 1.0 };
                        self.set_param(&params, index, value);
                    } else {
                        self.dragging = Some(Drag::Slider {
                            index,
                            x: 780.0,
                            w: 300.0,
                        });
                        if reset {
                            self.set_param(&params, index, 0.5);
                        } else if x >= 780.0 {
                            self.set_param(&params, index, ((x - 780.0) / 300.0).clamp(0.0, 1.0));
                        }
                    }
                    self.dirty = true;
                }
            }
            return;
        }
        let params = self.params();
        if params.is_empty() {
            return;
        }
        let (top, bottom) = (self.content_top(), self.content_bottom());
        let hits = self.hits.clone();
        if let Some(&(rect, index)) = hits
            .iter()
            .find(|(r, _)| r.contains(x, y) && r.bottom() > top && r.y < bottom)
        {
            let Some(p) = params.get(index) else { return };
            self.selected = Some(index);
            if p.is_toggle {
                let value = if p.value() >= 0.5 { 0.0 } else { 1.0 };
                self.set_param(&params, index, value);
            } else if reset {
                self.set_param(&params, index, 0.5);
            } else {
                let cy = rect.cy();
                self.dragging = Some(Drag::Knob {
                    index,
                    cy,
                    r: KNOB_R,
                });
                self.set_param(&params, index, knob_value(y, cy, KNOB_R));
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
            Drag::Volume { cy, r } => self.set_path("volume", knob_value(y, cy, r)),
        }
        self.dirty = true;
    }

    fn wheel(&mut self, y: f32, notches: f32) {
        if self.page == Page::All {
            if y >= CONTENT_Y_NO_SUB + 46.0 {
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
        if y >= self.content_top() && y <= self.content_bottom() {
            let max = self.max_scroll();
            self.scroll = (self.scroll - notches * 42.0).clamp(0.0, max);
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

    fn set_path(&self, path: &str, normalized: f32) {
        let params = self.params();
        if let Some(index) = params.iter().position(|p| p.path == path) {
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
            .filter(|(_, p)| {
                p.name.to_ascii_lowercase().contains(&q) || p.path.to_ascii_lowercase().contains(&q)
            })
            .map(|(i, _)| i)
            .collect()
    }

    fn max_scroll(&self) -> f32 {
        let params = self.params();
        let map = index_map(&params);
        let mut height = 0.0;
        for section in sections(self.page, self.sub, self.fx_slot, self.part) {
            let count = section
                .paths
                .iter()
                .filter(|path| map.contains_key(path.as_str()))
                .count();
            let rows = count.div_ceil(COLS).max(1);
            height += SECTION_HEAD + SECTION_PAD * 2.0 + rows as f32 * CELL_H;
        }
        (height - (self.content_bottom() - self.content_top())).max(0.0)
    }

    fn paint(&mut self) {
        self.dirty = false;
        let params = self.params();
        self.hits.clear();
        self.tabs.clear();
        self.subs.clear();
        self.fx_buttons.clear();
        self.parts.clear();
        self.canvas.begin_frame(None);
        self.canvas.clear(BG);
        self.paint_top(&params);
        self.paint_tabs();
        if matches!(self.page, Page::Ad | Page::Sub | Page::Pad) {
            self.paint_subtabs();
        }
        if self.page == Page::Fx {
            self.paint_fx_slots(&params);
        }
        if params.is_empty() {
            self.canvas.text(
                LABEL,
                30.0,
                self.content_top() + 22.0,
                DIM,
                "Preparing Zyn's parameter tree…",
            );
            self.paint_footer(&params);
            self.present();
            return;
        }
        if self.page == Page::All {
            self.paint_all(&params);
        } else {
            self.paint_sections(&params);
        }
        self.paint_footer(&params);
        self.present();
    }

    fn paint_top(&mut self, params: &[crate::shared::Param]) {
        let c = &mut self.canvas;
        c.fill_rect(Rect::new(0.0, 0.0, W as f32, TOP_H), TOP);
        c.line(0.0, TOP_H - 1.0, W as f32, TOP_H - 1.0, 1.0, BORDER);
        c.text(TITLE, 20.0, 14.0, ACCENT, "ZynAddSubFX");
        c.text(
            SMALL,
            22.0,
            41.0,
            FAINT,
            "ZynAddSubFX engine · native layout · offline",
        );
        c.text(SMALL, 286.0, 22.0, DIM, "PART");
        for i in 0..16 {
            let r = Rect::new(320.0 + i as f32 * 21.0, 16.0, 19.0, 20.0);
            let active = i == self.part;
            c.fill_rrect(r, 3.0, if active { ACCENT_DARK } else { PANEL });
            c.stroke_rrect(r, 3.0, 1.0, if active { ACCENT } else { BORDER });
            c.text_center(
                SMALL,
                Rect::new(r.x, r.y + 5.0, r.w, 10.0),
                if active { TEXT } else { DIM },
                &format!("{}", i + 1),
            );
            self.parts.push((r, i));
        }
        c.text_right(BOLD, W as f32 - 126.0, 16.0, DIM, "MASTER");
        if let Some(p) = params.iter().find(|p| p.path == "volume") {
            paint_knob(
                c,
                W as f32 - 58.0,
                25.0,
                17.0,
                p.normalized(),
                &format!("{:.0}", p.value()),
                ACCENT,
            );
        }
        if let Some(p) = params.iter().find(|p| p.path == "tempo") {
            c.text_right(
                SMALL,
                W as f32 - 126.0,
                32.0,
                FAINT,
                &format!("{:.0} BPM", p.value()),
            );
        }
    }

    fn paint_tabs(&mut self) {
        let c = &mut self.canvas;
        c.fill_rect(
            Rect::new(0.0, TABS_Y, W as f32, TABS_H),
            Color::rgb(0x111115),
        );
        let x0 = 14.0;
        let width = (W as f32 - x0 * 2.0) / PAGES.len() as f32;
        for (i, (label, page)) in PAGES.iter().enumerate() {
            let r = Rect::new(
                x0 + i as f32 * width,
                TABS_Y + 1.0,
                width - 2.0,
                TABS_H - 2.0,
            );
            let active = *page == self.page;
            if active {
                c.fill_rrect(r, 3.0, PANEL_HI);
                c.fill_rect(
                    Rect::new(r.x + 10.0, r.bottom() - 2.0, r.w - 20.0, 2.0),
                    ACCENT,
                );
            }
            c.text_center(
                TAB_FONT,
                Rect::new(r.x, r.y + 7.0, r.w, 12.0),
                if active { ACCENT } else { DIM },
                label,
            );
            self.tabs.push((r, *page));
        }
    }

    fn paint_subtabs(&mut self) {
        let tabs: &[(&str, Sub)] = match self.page {
            Page::Ad => &AD_TABS,
            Page::Sub => &SUB_TABS,
            Page::Pad => &PAD_TABS,
            _ => &[],
        };
        let c = &mut self.canvas;
        c.fill_rect(Rect::new(0.0, SUB_Y, W as f32, SUB_H), Color::rgb(0x15151a));
        let x0 = 20.0;
        let width = (W as f32 - x0 * 2.0) / tabs.len().max(1) as f32;
        for (i, (label, sub_page)) in tabs.iter().enumerate() {
            let r = Rect::new(x0 + i as f32 * width, SUB_Y + 1.0, width - 2.0, SUB_H - 2.0);
            let active = *sub_page == self.sub;
            if active {
                c.fill_rrect(r, 3.0, Color::rgb(0x26262d));
            }
            c.text_center(
                LABEL,
                Rect::new(r.x, r.y + 4.0, r.w, 12.0),
                if active { TEXT } else { FAINT },
                label,
            );
            self.subs.push((r, *sub_page));
        }
    }

    fn paint_fx_slots(&mut self, params: &[crate::shared::Param]) {
        let map = index_map(params);
        let mut slots: Vec<(String, FxSlot)> = Vec::new();
        for n in 0..3 {
            slots.push((format!("PART {}", n + 1), FxSlot::Part(n)));
        }
        for n in 0..4 {
            slots.push((format!("SYS {}", n + 1), FxSlot::System(n)));
        }
        for n in 0..8 {
            slots.push((format!("INS {}", n + 1), FxSlot::Insert(n)));
        }
        let slots: Vec<(String, FxSlot)> = slots
            .into_iter()
            .filter(|(_, slot)| {
                let base = match slot {
                    FxSlot::Part(n) => format!("/part0/partefx{n}/"),
                    FxSlot::System(n) => format!("/sysefx{n}/"),
                    FxSlot::Insert(n) => format!("/insefx{n}/"),
                };
                map.contains_key(format!("{base}preset").as_str())
            })
            .collect();
        let c = &mut self.canvas;
        let y = CONTENT_Y_NO_SUB + 4.0;
        c.text(SMALL, 20.0, y + 4.0, DIM, "RACK");
        let mut x = 62.0;
        for (label, slot) in slots {
            let w = if label.len() > 5 { 70.0 } else { 58.0 };
            let r = Rect::new(x, y - 4.0, w, 20.0);
            let active = slot == self.fx_slot;
            c.fill_rrect(r, 3.0, if active { ACCENT_DARK } else { PANEL });
            c.stroke_rrect(r, 3.0, 1.0, if active { ACCENT } else { BORDER });
            c.text_center(
                SMALL,
                Rect::new(r.x, r.y + 5.0, r.w, 10.0),
                if active { TEXT } else { DIM },
                &label,
            );
            self.fx_buttons.push((r, slot));
            x += w + 4.0;
        }
    }

    fn paint_sections(&mut self, params: &[crate::shared::Param]) {
        let map = index_map(params);
        let top = self.content_top();
        let bottom = self.content_bottom();
        let viewport = Rect::new(0.0, top, W as f32, bottom - top);
        let max = self.max_scroll();
        self.scroll = self.scroll.clamp(0.0, max);
        self.canvas.push_clip(viewport);
        let mut y = top - self.scroll;
        let panel_w = W as f32 - 40.0;
        let cell_w = (panel_w - SECTION_PAD * 2.0) / COLS as f32;
        for section in sections(self.page, self.sub, self.fx_slot, self.part) {
            let members: Vec<usize> = section
                .paths
                .iter()
                .filter_map(|path| map.get(path.as_str()).copied())
                .collect();
            let rows = members.len().div_ceil(COLS).max(1);
            let h = SECTION_HEAD + SECTION_PAD * 2.0 + rows as f32 * CELL_H;
            if y + h >= viewport.y && y <= viewport.bottom() {
                let panel = Rect::new(20.0, y, panel_w, h);
                let c = &mut self.canvas;
                c.fill_rrect(panel, 5.0, PANEL);
                c.stroke_rrect(panel, 5.0, 1.0, BORDER);
                c.text(BOLD, panel.x + 12.0, panel.y + 7.0, ACCENT, &section.title);
                c.line(
                    panel.x + 10.0,
                    panel.y + SECTION_HEAD - 2.0,
                    panel.right() - 10.0,
                    panel.y + SECTION_HEAD - 2.0,
                    1.0,
                    Color::rgb(0x30303a),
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
        if max > 1.0 {
            let c = &mut self.canvas;
            let track = Rect::new(W as f32 - 10.0, top + 2.0, 3.0, bottom - top - 4.0);
            c.fill_rrect(track, 2.0, Color::rgb(0x1a1a20));
            let frac = (bottom - top) / (bottom - top + max);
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
        let cy = y + 36.0;
        let c = &mut self.canvas;
        let label = clip(&pretty(&p.path), 26);
        c.text_center(BOLD, Rect::new(x, y + 2.0, w, 12.0), TEXT, &label);
        if p.is_toggle {
            let on = p.value() >= 0.5;
            let r = Rect::new(cx - 23.0, cy - 8.0, 46.0, 17.0);
            c.fill_rrect(
                r,
                8.0,
                if on {
                    ACCENT_DARK
                } else {
                    Color::rgb(0x2b2b33)
                },
            );
            c.stroke_rrect(r, 8.0, 1.0, if on { ACCENT } else { BORDER });
            c.fill_circle(
                cx + if on { 13.0 } else { -13.0 },
                cy,
                6.0,
                if on { ACCENT } else { FAINT },
            );
            c.text_center(
                SMALL,
                Rect::new(x, cy + 13.0, w, 10.0),
                DIM,
                if on { "ON" } else { "OFF" },
            );
            self.hits
                .push((Rect::new(cx - 26.0, cy - 13.0, 52.0, 26.0), index));
            return;
        }
        paint_knob(c, cx, cy, KNOB_R, p.normalized(), &value_text(p), ACCENT);
        c.text_center(
            SMALL,
            Rect::new(x, cy + KNOB_R + 10.0, w, 10.0),
            DIM,
            &value_text(p),
        );
        self.hits.push((
            Rect::new(
                cx - KNOB_R - 7.0,
                cy - KNOB_R - 3.0,
                (KNOB_R + 7.0) * 2.0,
                (KNOB_R + 9.0) * 2.0,
            ),
            index,
        ));
    }

    fn paint_all(&mut self, params: &[crate::shared::Param]) {
        let visible = self.visible(params);
        let top = CONTENT_Y_NO_SUB + 46.0;
        let bottom = self.content_bottom();
        let rows = ((bottom - top) / 21.0) as usize;
        let max = visible.len().saturating_sub(rows);
        self.list_scroll = self.list_scroll.min(max);
        let empty = self.query.is_empty();
        let text = if empty {
            "search name or path…".to_string()
        } else {
            self.query.clone()
        };
        let c = &mut self.canvas;
        let search = Rect::new(30.0, CONTENT_Y_NO_SUB + 6.0, 430.0, 24.0);
        c.fill_rrect(search, 3.0, Color::rgb(0x101014));
        c.stroke_rrect(
            search,
            3.0,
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
            CONTENT_Y_NO_SUB + 12.0,
            DIM,
            &format!("{} of {} controls", visible.len(), params.len()),
        );
        for row in 0..rows {
            let Some(&index) = visible.get(self.list_scroll + row) else {
                break;
            };
            let p = &params[index];
            let y = top + row as f32 * 21.0;
            let selected = self.selected == Some(index);
            if selected || row % 2 == 1 {
                c.fill_rect(
                    Rect::new(24.0, y, W as f32 - 48.0, 21.0),
                    if selected {
                        PANEL_HI
                    } else {
                        Color::rgb(0x1c1c22)
                    },
                );
            }
            c.text_clip(
                LABEL,
                30.0,
                y + 5.0,
                330.0,
                if selected { TEXT } else { Color::rgb(0xc0c0c8) },
                &p.name,
            );
            c.text_clip(SMALL, 370.0, y + 6.0, 380.0, FAINT, &p.path);
            let bar = Rect::new(780.0, y + 7.0, 300.0, 8.0);
            c.fill_rrect(bar, 3.0, BAR);
            c.fill_rrect(
                Rect::new(bar.x, bar.y, bar.w * p.normalized(), bar.h),
                3.0,
                ACCENT,
            );
            c.text_right(SMALL, W as f32 - 32.0, y + 5.0, TEXT, &value_text(p));
        }
        if max > 0 {
            c.text(SMALL, W as f32 - 44.0, bottom - 14.0, DIM, "▼");
        }
    }

    fn paint_footer(&mut self, params: &[crate::shared::Param]) {
        let c = &mut self.canvas;
        let y = H as f32 - FOOTER_H;
        c.fill_rect(Rect::new(0.0, y, W as f32, FOOTER_H), TOP);
        c.line(0.0, y, W as f32, y, 1.0, BORDER);
        let text = if let Some(index) = self.selected {
            params
                .get(index)
                .map(|p| format!("{}  ·  {}", p.name, p.path))
                .unwrap_or_default()
        } else {
            format!(
                "PART {:02} · KIT 01 · ADDSYNTH / SUBSYNTH / PADSYNTH",
                self.part + 1
            )
        };
        c.text_clip(SMALL, 20.0, y + 9.0, W as f32 - 300.0, DIM, &text);
        c.text_right(
            SMALL,
            W as f32 - 20.0,
            y + 9.0,
            FAINT,
            "ZynAddSubFX engine · click a knob, scroll, right-click resets",
        );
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
        .map(|(i, p)| (p.path.as_str(), i))
        .collect()
}

fn knob_value(y: f32, center: f32, r: f32) -> f32 {
    (1.0 - (y - (center - r)) / (r * 2.0)).clamp(0.0, 1.0)
}

fn paint_knob(c: &mut Canvas, cx: f32, cy: f32, r: f32, value: f32, text: &str, accent: Color) {
    let v = value.clamp(0.0, 1.0);
    c.fill_circle(cx, cy + 1.5, r + 1.0, Color::rgb(0x0e0e11));
    c.fill_circle(cx, cy, r, Color::rgb(0x2b2b33));
    c.stroke_circle(cx, cy, r, 1.0, Color::rgb(0x4a4a56));
    let start = std::f32::consts::PI * 0.75;
    let sweep = std::f32::consts::PI * 1.5;
    c.arc(cx, cy, r - 2.0, start, sweep, 2.0, Color::rgb(0x3a3a44));
    c.arc(cx, cy, r - 2.0, start, sweep * v, 2.5, accent);
    let a = start + sweep * v;
    let (sin, cos) = a.sin_cos();
    c.line(
        cx + cos * 5.0,
        cy + sin * 5.0,
        cx + cos * (r - 4.0),
        cy + sin * (r - 4.0),
        2.0,
        Color::rgb(0xf0e6d8),
    );
    c.text_center(
        Font::new(8),
        Rect::new(cx - 36.0, cy + 1.0, 72.0, 9.0),
        Color::rgb(0xc8c8cf),
        text,
    );
}

fn clip(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        text.to_string()
    } else {
        text.chars().take(max.saturating_sub(1)).collect::<String>() + "…"
    }
}
