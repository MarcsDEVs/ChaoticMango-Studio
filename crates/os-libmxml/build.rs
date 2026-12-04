// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: LGPL-2.1-or-later
//! Builds Mini-XML (mxml) from source when its sources are vendored at
//! `third_party/system-libs/mxml/`. Without vendored sources this crate is a
//! no-op: `os-app` falls back to the system `libmxml` via pkg-config (or fails
//! the build on platforms where ZynAddSubFX needs it).

use std::path::PathBuf;

fn main() {
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let repo = manifest.join("../../..");
    let mxml_dir = repo.join("third_party/system-libs/mxml");

    if !mxml_dir.join("mxml.h").is_file() {
        println!(
            "cargo:warning=os-libmxml: third_party/system-libs/mxml/ not found; \
             mxml must be provided by the system (pkg-config) or vendored here."
        );
        return;
    }

    let mut build = cc::Build::new();
    build
        .include(&mxml_dir)
        .include(mxml_dir.join("include"))
        .flag_if_supported("-fPIC")
        .opt_level(2);

    // Compile every .c under mxml/src (Mini-XML layout).
    if let Ok(entries) = std::fs::read_dir(mxml_dir.join("src")) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().map_or(false, |e| e == "c") {
                build.file(&path);
            }
        }
    }

    build.compile("mxml");

    println!(
        "cargo:rustc-link-search=native={}",
        std::env::var("OUT_DIR").unwrap()
    );
    println!("cargo:rustc-link-lib=static=mxml");
    println!("cargo:include={}", mxml_dir.display());
    println!("cargo:rerun-if-changed=third_party/system-libs/mxml");
    println!("cargo:rerun-if-env-changed=CARGO_CFG_TARGET_OS");
}
