// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

use os_vital_sys::VitalEngine;

fn main() {
    let mut engine = VitalEngine::new(48_000.0).expect("Vital engine");
    let count = engine.control_count();
    let mut out = String::new();
    for i in 0..count {
        if let Some(c) = engine.control(i) {
            out.push_str(&format!("{}\t{}\t{}\t{}\n", c.name, c.value, c.min, c.max));
        }
    }
    std::fs::write("/tmp/opencode/vital-controls.tsv", out).expect("write");
    println!("wrote {count} controls");
}
