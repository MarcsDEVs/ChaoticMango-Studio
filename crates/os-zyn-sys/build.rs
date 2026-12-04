// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Builds ZynAddSubFX's upstream static libraries once per profile and compiles the C ABI bridge next to them.
//!
//! The dependencies (`fftw3f`, `mxml`, `liblo`) come from pkg-config. When they are not installed system-wide, set
//! `ZYN_SYSROOT` to a directory holding `usr/include`, `usr/lib/x86_64-linux-gnu` and the matching `.pc` files; the
//! script points CMake and pkg-config at it and adds an rpath for local runs. `docs/ZYN.md` shows how to make that
//! sysroot with `apt-get download` + `dpkg -x` without root.

use std::path::PathBuf;
use std::process::Command;

fn fail(what: &str, out: &std::process::Output) -> ! {
    eprintln!("{what} failed with {}", out.status);
    eprintln!("{}", String::from_utf8_lossy(&out.stderr));
    eprintln!("{}", String::from_utf8_lossy(&out.stdout));
    panic!("{what} failed");
}

fn run(mut command: Command, what: &str) -> std::process::Output {
    let out = command
        .output()
        .unwrap_or_else(|e| panic!("{what} could not start: {e}"));
    if !out.status.success() {
        fail(what, &out);
    }
    out
}

fn main() {
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    // The Mango fork holds the bridge; the pinned Zyn reference lives beside it in the DAW workspace.
    let repo = manifest.join("../..");
    let workspace = manifest.join("../../..");
    let zyn = workspace.join("third_party/zynaddsubfx");
    let bridge = repo.join("third_party/zyn-bridge/zyn_c_api.cpp");
    assert!(
        zyn.join("CMakeLists.txt").is_file(),
        "missing Zyn source at {}",
        zyn.display()
    );
    assert!(
        bridge.is_file(),
        "missing Zyn C ABI bridge at {}",
        bridge.display()
    );

    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let build = out.join("zyn-build");
    let sysroot = std::env::var_os("ZYN_SYSROOT").map(PathBuf::from);
    let jobs = std::thread::available_parallelism()
        .map_or(4, |n| n.get())
        .to_string();

    // The libs are built once per Cargo profile/OUT_DIR; a source change asks Cargo to run this script again. All
    // of them are checked: a partial build (core only) would otherwise make the link fail later.
    let libs = [
        build.join("src/libzynaddsubfx_core.a"),
        build.join("src/Nio/libzynaddsubfx_nio.a"),
        build.join("src/libzynaddsubfx_gui_bridge.a"),
        build.join("rtosc/librtosc.a"),
        build.join("rtosc/librtosc-cpp.a"),
    ];
    if !libs.iter().all(|lib| lib.is_file()) {
        let mut cmake = Command::new("cmake");
        cmake
            .arg("-S")
            .arg(&zyn)
            .arg("-B")
            .arg(&build)
            .arg("-DCMAKE_BUILD_TYPE=Release")
            .arg("-DCMAKE_POSITION_INDEPENDENT_CODE=ON")
            .arg("-DCompileTests=OFF");
        if let Some(sysroot) = &sysroot {
            let pkg = sysroot.join("usr/lib/x86_64-linux-gnu/pkgconfig");
            cmake.env("PKG_CONFIG_PATH", &pkg);
            cmake.env("PKG_CONFIG_SYSROOT_DIR", sysroot);
            cmake.env("CMAKE_PREFIX_PATH", sysroot.join("usr"));
        }
        run(cmake, "Zyn CMake configure");

        let mut build_cmd = Command::new("cmake");
        build_cmd
            .arg("--build")
            .arg(&build)
            .arg("--target")
            .arg("zynaddsubfx_core")
            .arg("zynaddsubfx_nio")
            .arg("zynaddsubfx_gui_bridge")
            .arg("--parallel")
            .arg(&jobs);
        if let Some(sysroot) = &sysroot {
            build_cmd.env(
                "PKG_CONFIG_PATH",
                sysroot.join("usr/lib/x86_64-linux-gnu/pkgconfig"),
            );
            build_cmd.env("PKG_CONFIG_SYSROOT_DIR", sysroot);
        }
        run(build_cmd, "Zyn CMake build");
    }

    println!(
        "cargo:rustc-link-search=native={}",
        build.join("src").display()
    );
    println!(
        "cargo:rustc-link-search=native={}",
        build.join("src/Nio").display()
    );
    println!(
        "cargo:rustc-link-search=native={}",
        build.join("rtosc").display()
    );
    if let Some(sysroot) = &sysroot {
        let lib = sysroot.join("usr/lib/x86_64-linux-gnu");
        println!("cargo:rustc-link-search=native={}", lib.display());
        println!("cargo:rustc-link-arg=-Wl,-rpath,{}", lib.display());
    }

    // Compile the bridge first: its archive must come before the Zyn archives that satisfy its references.
    let mut cc = cc::Build::new();
    cc.cpp(true)
        .std("c++20")
        .opt_level(2)
        .warnings(false)
        .file(&bridge)
        .include(repo.join("third_party/zyn-bridge"))
        .include(&zyn.join("src"))
        .include(&zyn.join("rtosc/include"))
        .include(build.join("src"))
        .flag_if_supported("-fPIC");
    if let Some(sysroot) = &sysroot {
        cc.include(sysroot.join("usr/include"));
    }
    cc.compile("zyn_c_api");

    println!("cargo:rustc-link-lib=static=zynaddsubfx_core");
    println!("cargo:rustc-link-lib=static=zynaddsubfx_nio");
    println!("cargo:rustc-link-lib=static=zynaddsubfx_gui_bridge");
    println!("cargo:rustc-link-lib=static=rtosc-cpp");
    println!("cargo:rustc-link-lib=static=rtosc");
    for lib in ["fftw3f", "mxml", "z", "lo", "asound", "jack"] {
        println!("cargo:rustc-link-lib={lib}");
    }
    for lib in ["stdc++", "pthread", "dl", "rt"] {
        println!("cargo:rustc-link-lib={lib}");
    }

    println!("cargo:rerun-if-env-changed=ZYN_SYSROOT");
    println!("cargo:rerun-if-changed={}", bridge.display());
    println!(
        "cargo:rerun-if-changed={}",
        bridge.with_file_name("zyn_c_api.h").display()
    );
    println!("cargo:rerun-if-changed={}", zyn.join("src").display());
    println!(
        "cargo:rerun-if-changed={}",
        zyn.join("rtosc/include").display()
    );
    println!(
        "cargo:rerun-if-changed={}",
        zyn.join("CMakeLists.txt").display()
    );
}
