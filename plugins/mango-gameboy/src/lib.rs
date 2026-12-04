// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

#![allow(semicolon_in_expressions_from_non_local_macros)]

//! Standalone wrapper for the Mango Game Boy plugin entry in the Mango Chip family.

use nih_plug::prelude::*;

pub use mango_chip::gameboy::MangoGameBoy;

nih_export_clap!(MangoGameBoy);
nih_export_vst3!(MangoGameBoy);
