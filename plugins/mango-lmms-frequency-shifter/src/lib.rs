// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

#![allow(semicolon_in_expressions_from_non_local_macros)]

//! Standalone wrapper for the Mango Frequency Shifter plugin entry in the Mango LMMS effects family.

use nih_plug::prelude::*;

pub use mango_lmms_fx::frequency_shifter::MangoFrequencyShifter;

nih_export_clap!(MangoFrequencyShifter);
nih_export_vst3!(MangoFrequencyShifter);
