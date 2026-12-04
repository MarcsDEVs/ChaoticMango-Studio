// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Builds Vital's headless target (if needed), compiles the C ABI shim and archives both into one static library.
//! The headless target still uses JUCE's non-UI core/audio modules; no editor or JUCE window is built.

use std::path::PathBuf;
use std::process::Command;

fn run(mut command: Command, what: &str) {
    let out = command
        .output()
        .unwrap_or_else(|e| panic!("{what} could not start: {e}"));
    if !out.status.success() {
        eprintln!("{what} failed\n{}", String::from_utf8_lossy(&out.stderr));
        eprintln!("{}", String::from_utf8_lossy(&out.stdout));
        panic!("{what} failed");
    }
}

fn main() {
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let workspace = manifest.join("../../..");
    let repo = manifest.join("../..");
    let vital = workspace.join("third_party/vital");
    let bridge = repo.join("third_party/vital-bridge/vital_c_api.cpp");
    let headless = vital.join("headless/builds/linux");
    let objects = headless.join("build/intermediate/Release");
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let shim = out.join("vital_c_api.o");
    let archive = out.join("libvital_c_api.a");

    assert!(
        vital.join("src/headless/main.cpp").is_file(),
        "missing Vital source at {}",
        vital.display()
    );
    assert!(
        bridge.is_file(),
        "missing Vital C ABI bridge at {}",
        bridge.display()
    );

    let object_list = || -> Vec<PathBuf> {
        std::fs::read_dir(&objects)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.extension().is_some_and(|e| e == "o")
                    && !p
                        .file_name()
                        .is_some_and(|n| n.to_string_lossy().starts_with("main_"))
            })
            .collect()
    };
    if object_list().is_empty() {
        let mut make = Command::new("make");
        make.arg("-j")
            .arg("8")
            .arg("headless_server")
            .arg("CONFIG=Release")
            .current_dir(&vital);
        make.env("CXXFLAGS", "-fPIC -fno-lto");
        run(make, "Vital headless make");
    }

    let includes = [
        "headless/JuceLibraryCode",
        "third_party/JUCE/modules",
        "src/common",
        "src/common/wavetable",
        "src/interface/editor_components",
        "src/interface/editor_sections",
        "src/interface/look_and_feel",
        "src/interface/wavetable",
        "src/interface/wavetable/editors",
        "src/interface/wavetable/overlays",
        "src/standalone",
        "src/synthesis/synth_engine",
        "src/synthesis/effects",
        "src/synthesis/filters",
        "src/synthesis/framework",
        "src/synthesis/lookups",
        "src/synthesis/modulators",
        "src/synthesis/modules",
        "src/synthesis/producers",
        "src/synthesis/utilities",
        "third_party",
    ];
    let mut cc = Command::new("c++");
    cc.arg("-std=c++14")
        .arg("-O2")
        .arg("-fPIC")
        .arg("-fno-lto")
        .arg("-c")
        .arg(&bridge)
        .arg("-o")
        .arg(&shim);
    for def in [
        "HEADLESS=1",
        "NO_AUTH=1",
        "LINUX=1",
        "NDEBUG=1",
        "JUCE_DSP_USE_SHARED_FFTW=1",
        "JUCE_APP_VERSION=99999.9.9",
        "JUCE_APP_VERSION_HEX=0x869f0909",
    ] {
        cc.arg(format!("-D{def}"));
    }
    for include in includes {
        cc.arg("-I").arg(vital.join(include));
    }
    run(cc, "Vital C ABI compile");

    let mut ar = Command::new("ar");
    ar.arg("rcs").arg(&archive).arg(&shim);
    for object in object_list() {
        ar.arg(object);
    }
    run(ar, "Vital archive");

    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=vital_c_api");
    for lib in ["curl", "rt", "dl", "pthread", "stdc++"] {
        println!("cargo:rustc-link-lib={lib}");
    }
    println!("cargo:rerun-if-changed={}", bridge.display());
    println!(
        "cargo:rerun-if-changed={}",
        headless.join("build/intermediate/Release").display()
    );
}
