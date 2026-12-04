// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

#![allow(semicolon_in_expressions_from_non_local_macros)]

//! Standalone wrapper for the Mango Stereo Matrix plugin entry in the Mango LMMS effects family.

use nih_plug::prelude::*;

pub use mango_lmms_fx::stereo_matrix::MangoStereoMatrix;

nih_export_clap!(MangoStereoMatrix);
nih_export_vst3!(MangoStereoMatrix);
