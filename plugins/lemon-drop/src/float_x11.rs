// Copyright (C) 2026 ItsAlphaNeon
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Floating display stub for the Mango port: the editor's docked display works; the separate always-on-top X11
//! window waits for the newer os_plugkit window API. The state's Visible flag is preserved.

use std::sync::Arc;

use crate::{DropParams, Shared};

/// Mango port: the floating window is not opened yet.
pub fn ensure(_params: &Arc<DropParams>, _shared: &Arc<Shared>, _scale: f32, _editor: u32) {}

/// Mango port: nothing to close.
pub fn close(_shared: &Shared) {}
