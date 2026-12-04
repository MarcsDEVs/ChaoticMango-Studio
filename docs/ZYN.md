# Mango Zyn — ZynAddSubFX Integration Notes

Date: 2026-12-03
Source: `third_party/zynaddsubfx` at `c379439e41b3` (upstream)
Reference: `third_party/zynaddsubfx-lmms` at `66a42efcc72d` (fixes to cherry-pick)

## Goal

Vendor Zyn's DSP as-is, expose a C ABI, and wrap it in the Mango Rust/nih-plug
host with a native ZynAddSubFX-style UI. No FLTK, no DPF, no OSC server, no external
process. Presets and full state must round-trip.

## Build (spike)

The host originally lacked `libfftw3-dev`, `libmxml-dev` and `liblo-dev`; they are installed
system-wide now. The first spike used a local sysroot instead, which stays documented as the
no-sudo fallback:

```sh
apt-get download libfftw3-dev libmxml-dev libmxml1 liblo-dev liblo7
for f in *.deb; do dpkg -x "$f" /tmp/opencode/sysroot; done
```

Configure and build the DSP core (add the `PKG_CONFIG_PATH` / `PKG_CONFIG_SYSROOT_DIR` /
`CMAKE_PREFIX_PATH` lines when using that fallback):

```sh
cd third_party/zynaddsubfx
cmake -S . -B build -DCMAKE_BUILD_TYPE=Release

cmake --build build --target zynaddsubfx_core zynaddsubfx_nio zynaddsubfx_gui_bridge -j8
```

Products:

- `build/src/libzynaddsubfx_core.a` (3.7 MB)
- `build/src/Nio/libzynaddsubfx_nio.a`
- `build/src/libzynaddsubfx_gui_bridge.a`
- `build/rtosc/librtosc.a`, `librtosc-cpp.a`

## Spike result

`mango-studio/third_party/zyn-bridge/examples/direct_master.cpp` includes
`Misc/Master.h`, creates a `zyn::Master` directly (no `MiddleWare`, no OSC),
calls `master.initialize_rt()`, sends `noteOn(0, 60, 100)`, and renders 16
blocks of 256 frames:

```text
ZYN_SPIKE peak=0.027427
```

It links and runs with:

```sh
g++ -std=c++20 -O2 \
  -I mango-studio/third_party/zyn-bridge \
  -I third_party/zynaddsubfx/src \
  -I third_party/zynaddsubfx/rtosc/include \
  -I third_party/zynaddsubfx/build/src \
  mango-studio/third_party/zyn-bridge/examples/direct_master.cpp \
  build/src/libzynaddsubfx_core.a \
  build/src/Nio/libzynaddsubfx_nio.a \
  build/src/libzynaddsubfx_gui_bridge.a \
  build/rtosc/librtosc-cpp.a build/rtosc/librtosc.a \
  -lfftw3f -lmxml -lz -llo -lasound -ljack -lpthread -ldl -lrt
```

For the C ABI test, compile `c_abi_test.cpp` together with `zyn_c_api.cpp`
and the same libraries.

Two globals required by the Nio objects are defined by the spike
(`zyn::MiddleWare *middleware`, `char *instance_name`); no audio engine is
started. The `gui_bridge` stubs satisfy references from `MiddleWare.cpp`.

## C ABI spike

`mango-studio/third_party/zyn-bridge/zyn_c_api.{h,cpp}` wraps `zyn::Master`
with `extern "C"` calls:

- create/destroy, note on/off, aftertouch, control change, pitch bend, all notes off/reset;
- `zyn_process` splits any host block into the engine's preallocated block;
- `zyn_state_size` / `zyn_get_state` / `zyn_set_state` (XML via
  `getalldata`/`putalldata`, defaults + `applyparameters` + `initialize_rt`
  on load);
- `zyn_apply_osc` for the future parameter tree.

The bridge owns two `rtosc::ThreadLink`s for `master.bToU` / `uToB`; without
them `Master::runOSC` broadcasts into a null link as soon as the automation
tree is marked damaged (state reads and note starts do this), which crashed
the first ABI attempt. With the links in place it is stable.

`mango-studio/third_party/zyn-bridge/examples/c_abi_test.cpp` result:

```text
ZYN_ABI state_size=20558 got=20558 prefix=
<?xml version="
ZYN_ABI first_peak=0.027427 set_state=0 second_peak=0.027428
```

So state is captured, restored, and the synth plays the same patch after the
round-trip. Build with `zyn_c_api.cpp` and the same libraries as the direct
spike.

### Null test

`third_party/zyn-bridge/examples/null_test.cpp` runs a direct `zyn::Master`
and the C ABI engine with the same seed, note and sixteen 256-frame blocks,
then compares every sample bit for bit:

```text
ZYN_NULL bit-exact
```

The bridge uses `synth.alias(false)` (a zero denormal-kill buffer) so two
mathematically identical engines do not differ in their last bits.

## LMMS fork diff

The LMMS fork's newest commits are `Fix toWString()` / `Include headers from LMMS` (Windows
`IoHelper.h` null-termination and LMMS utility headers). Upstream `zynaddsubfx` has since rewrote
the POSIX API to STL and has no `IoHelper.h`; the LMMS changes do not apply to the Linux DSP path.
No patch was force-applied. A future pass can compare the older filter/frequency commits if a
specific LMMS behaviour is needed.

## Rust layer

- `crates/os-zyn-sys`: build script runs CMake for the three static libraries, compiles
  `third_party/zyn-bridge/zyn_c_api.cpp` with `cc`, links them, and exposes a safe `ZynEngine`
  (`note_on/off`, pressure, CC, pitch bend, `process`, `state`, `set_state`, `apply_osc`).
- `plugins/mango-zyn`: nih-plug host wrapper. It splits the host block at MIDI event offsets,
  keeps the full XML state in a `#[persist = "zyn-state"]` field, and captures the default patch on
  first initialize. There is deliberately no toolkit editor yet; the Mango editor and parameter
  browser are the next layer.

Build/test on this machine:

```sh
cargo test -p os-zyn-sys --offline
cargo build -p mango-zyn --offline
```

The build expects `fftw3f`, `mxml` and `liblo` development packages from pkg-config; they are
installed system-wide on this host now. The old no-sudo sysroot is still described above as a
fallback: export `ZYN_SYSROOT=/tmp/opencode/sysroot` and `LD_LIBRARY_PATH` at run time.

### Editor and parameter browser

`plugins/mango-zyn/src/editor.rs` is a native `os_ui` window in ZynAddSubFX's standard shape:

- Master and Kit pages (master volume, part 01 mix/key/voice settings, kit routing);
- ADDSYNTH, SUBSYNTH and PADSYNTH pages, each with oscillator/envelope/filter/LFO/voice/global tabs;
- an EFFECTS page with part/system/insert slot selection and the native effect parameter groups;
- an All page: a scrollable browser over all 16 parts (kit 0; the test builds more than 100 numeric controls),
  with a bar per parameter and drag-to-set;
- a search box (typing filters by name/path; Backspace/Enter/Escape);
- a selected row's full path in the footer;
- browser edits are also kept in a persistent `zyn-overrides` JSON map and replayed over the saved
  XML, because the full XML is only captured on the control thread.

`plugins/mango-zyn/src/shared.rs` holds the schema expansion, current values (`AtomicU32`), and a
fixed-size `sync_channel` of `ParamCmd`s. The audio thread drains it and applies each change through
the C ABI without allocating. Zyn's schema dumper emits C++ float suffixes (`10.0f`, `0.f`), which
are sanitized before `serde_json` parses the tree.

The All browser expands the part range to all 16 parts; kit selection (currently kit 0) and
full harmonic/envelope-point expansion are the next UI layer.

The plugin is in the app's built-in list (`crates/os-app/src/plugins.rs`, "Mango Zyn"). A real
CLAP host test loads the built library, plays a note, saves state and restores it into a second
instance:

```sh
OS_CLAP_SYNTH=$PWD/target/debug/libmango_zyn.so \
cargo test -p os-clap hosts_a_synth_from_env --offline -- --nocapture
```

Result: the first instance sounds, `save_state` reports 27,580 bytes, and the restored instance
also sounds (`test result: ok`). The app binary links Zyn; on this host `libmxml`/`liblo` are
system packages now, and a distributed build should bundle or require them. The debug app is
301,037,416 bytes with Zyn and its editor linked, and its bin tests pass: 925 passed, 0 failed,
43 ignored.

Mango Zyn is also in `tools/bundle-plugins` (`mango-zyn` → `mango_zyn`) for standalone
`.clap`/`.vst3` bundles.

## Findings for the integration

- The direct `Master` API already gives what the host needs:
  `noteOn`, `noteOff`, `polyphonicAftertouch`, `setController`,
  `GetAudioOutSamples`, `getalldata`/`putalldata` (full XML state), and
  `applyOscEvent` (parameter tree).
- `GetAudioOutSamples` is marked realtime and splits a block at event offsets;
  the C ABI can pass a block plus an event list and call it per segment.
- The default `Master` constructor leaves `bToU` null; the middleware sets up
  the OSC ports. Parameter automation should use `applyOscEvent` on the
  control thread between blocks, or the C ABI can expose a queued event ring.
- `MiddleWare`/OSC is not required for sound, but the full parameter browser
  will need Zyn's rtosc port tree (`Master::ports` and the per-part ports) to
  enumerate names, ranges and values.
- No FLTK/DPF objects are needed for the DSP path. The LV2 plugin source is a
  useful reference for MIDI handling but its DPF UI is not used.

## Next

1. Add part/kit selection and logarithmic slider ranges to the browser.
2. Cherry-pick the LMMS fork's relevant fixes after diffing against upstream.
3. Add a plugin-level null test (C ABI output is already bit-exact against a direct Master).
