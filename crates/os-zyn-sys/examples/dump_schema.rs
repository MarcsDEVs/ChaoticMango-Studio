// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

use os_zyn_sys::ZynEngine;

fn main() {
    let mut engine = ZynEngine::new(48_000.0, 256).expect("Zyn engine");
    let schema = engine.schema();
    std::fs::write("/tmp/opencode/zyn-schema.json", &schema).expect("write schema");
    let mut out = String::new();
    for path in [
        "/Pvolume",
        "/Ppanning",
        "/part0/Pvolume",
        "/part0/Ppanning",
        "/part0/Pkeymode",
        "/part0/kit0/adpars/voice0/oscillator/wave0/waveform",
        "/part0/kit0/adpars/voice0/filter0/freq",
    ] {
        out.push_str(&format!("{path}\t{:?}\n", engine.param(path)));
    }
    std::fs::write("/tmp/opencode/zyn-samples.txt", out).expect("write samples");
    println!("schema bytes {}", schema.len());
}
