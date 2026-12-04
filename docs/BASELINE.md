# Baseline — M0

Date: 2026-12-03
Base: `mango-studio` at `72d272b6abaa` (Mango Studio 0.6.1), with the local
Chaotic Mango changes described below.

## Toolchain

| Item | Value |
|---|---|
| OS | Linux 6.12.113+deb13-amd64 (Debian trixie), x86_64 |
| rustc | 1.100.1 (20ddd0171 2026-11-25), LLVM 23.1.5 |
| cargo | 1.100.1 (3acc79c0c 2026-11-05) |
| Desktop | Wayland (`WAYLAND_DISPLAY=wayland-1`), X11 `:0` also present |

Linux build dependencies present: `libasound2-dev`, `libjack-jackd2-dev`,
`libwayland-dev`, `libclang-dev`, `pkg-config`, `zlib1g-dev`, and (installed
for the Zyn integration) `libfftw3-dev`, `libmxml-dev`, `liblo-dev`. The local
sysroot under `/tmp/opencode/sysroot` remains only as a no-sudo fallback.

## Build

```sh
cargo build --workspace --locked
cargo build --workspace --locked --offline
```

- First full debug build: 5m47s.
- Incremental offline build after the M1/M2 changes: 55.87s, success.
- After Mango Zyn joined, the `os-app` link took ~1m00s and a cached workspace
  rebuild 5.37s.
- Warnings: 60 warning lines in the offline build; none are errors. The known
  categories are unused imports/variables/constants and two example-target
  name collisions (`shots`, `shot`).
- Debug binary before Zyn: 295,794,312 bytes; with Mango Zyn and Vital
  linked: `target/debug/mangostudio`, 338,721,864 bytes (~323 MiB), built with
  the workspace's `dev` profile (`opt-level = 3`, `debug = "line-tables-only"`).

The offline build used `vendor-offline/` through `.cargo/config.toml`; no
network was available to cargo (see `docs/OFFLINE.md`). The optional `online`
feature still checks: `cargo check -p os-app --features online` succeeds. A
bubblewrap smoke test ran the app inside `--unshare-net` for 8 s and it stayed
up (exit 124 on timeout); `ldd` shows no TLS or curl shared libraries.

Since the Zyn integration, a workspace build also builds ZynAddSubFX's C++
core. The development packages are installed system-wide now:

```sh
cargo build --workspace --locked --offline
```

`docs/ZYN.md` keeps the `ZYN_SYSROOT` fallback for machines without sudo.

## Tests

The full workspace suite is run serially because several `os-app` tests share
one process's global capture, export and window state:

```sh
cargo test --workspace --locked --offline -- --test-threads=1
```

Result: **2481 passed; 0 failed; 66 ignored**, offline, in the serial run
(after Mango Zyn, Vital, the ported SoundFont/Drop/Smith/Chop plugins,
Mango Amen, the nine split LMMS effects, the full LOMM effect, the LMMS instrument ports
(BitInvader, LB302, Vibed, Organic, the separate NES/Game Boy/SID plugins, Stk Mallets,
Monstro, Xpressive) and the LYNX FX rack joined the workspace). Before the synths the
same suite was 2306 passed.

Native-UI milestone: `cargo build --release -p os-app` succeeds (1m11s), and the release app stayed
open for a 12 s smoke test. The split plugins build as separate `.so` files with `clap_entry`
exported.

Parallel `cargo test -p os-app --bin mangostudio` exposed test-isolation
flakes (not product failures): `one_click::tests::an_armed_track_records_take_after_take`
and `app::tests::window_move_resize_min_max` time out or race under load but
pass alone. The export-vs-memory test failed reliably until the global
`lemon_sampler::stream` exporting flag was changed to a count (two concurrent
exports no longer cancel each other's wait).

With Mango Zyn linked, the `os-app` binary test suite also passes:
**925 passed; 0 failed; 43 ignored**.

## Launch smoke test

```sh
timeout 12s ./target/debug/mangostudio
```

Exit status 124 (the timeout killed a still-running app), no stderr output, no
crash. The window opened on the running Wayland session.

## Real-time audit

`crates/os-dsp/src/rt_audit.rs` (adapted from ML Studio) counts Rust
allocations by thread role behind `--features rt-audit`. The test
`transport::tests::steady_mix_allocation_audit` renders 1000 blocks after a
warm-up and asserts zero allocations:

```text
RT_AUDIT callback=Snapshot { allocations: 0, frees: 0, calls: 1000, ... }
RT_AUDIT feeder=Snapshot { allocations: 0, frees: 0, calls: 1000, ... }
```

Fixes made for this: the rolling sampler's spool is preallocated and its ring
is allocated by `sync_at`/`retune`, not the callback; the engine reuses its
slide-note scratch and note-rule vectors; and `MixTrack::restore` no longer
clones its stored send vector at every loop point.

## Zyn integration (M4)

- `os-zyn-sys` builds the upstream Zyn static libraries in its build script and
  wraps the C ABI; its test creates an engine, renders a note, captures
  20,557 bytes of XML, restores it byte-for-byte and renders again.
- `mango-zyn` is a nih-plug wrapper with a persistent XML state field and
  sample-offset MIDI. The real host-path test (`os-clap`) loads the CLAP,
  sounds, saves 27,580 bytes, restores into a second instance and sounds.
- Mango Zyn is in the app's built-in list and bundle list, with a native Mango
  editor (curated knobs, search, scrollable all-parts/kit-0 browser).
  `libmango_zyn.so` is ~36.4 MB.
- The C ABI null test against a direct `zyn::Master` is bit-exact over sixteen
  256-frame blocks (`ZYN_NULL bit-exact`).

## Vital integration (M5)

- Vital's headless target builds and renders a one-second C3 WAV (peak 0.3606).
- `os-vital-sys` wraps the C ABI: 772 controls, JSON state and note/process calls.
- `mango-spectral` is a nih-plug wrapper with a persistent `vital-state` field. The CLAP host test
  saves 181,064 bytes, restores into a second instance and sounds.
- **Mango Spectral** is the real Vital VST3, built from the GPLv3 source with the Vital/Vial names
  removed and scanned from `~/.vst3`. It loads, activates, reports an editor and 2,852 parameters.
  The old headless `mango-spectral` wrapper remains as an offline fallback, no longer registered.
  The debug app is now 338,721,864 bytes.

## Ported fork plugins (M6)

- `lemon-soundfont`: Lemon Studio's full SF2 player ported into `plugins/lemon-soundfont` (its own
  SF2/dsp engine, Classic/Modern modes, editor and state). 22 tests pass; it is built into the app
  and bundle list next to Mango Font, which keeps its separate rustysynth engine.
- `lemon-drop`: audio visualizer ported with 29 tests; the floating X11 window is stubbed until
  the newer `os_plugkit` window API is available, the docked editor works.
- `smith`: additive synthesizer ported with 59 tests; the newer Citrus `fx_keep` hook is omitted.
- `lemon-chop`: 32-pad slicer ported with 19 tests; the REX metadata hook is omitted because Mango
  has no REX module yet.
- `mango-amen`: independent AMENBREAK/The Amen-inspired break slicer and 32-step instrument, with
  auto/equal slicing, AMEN/BREAK/stutter/pitch controls, JSON state and a native editor. Two engine
  tests pass; no proprietary code or samples were used. See `AMENBREAK_STUDY.md`.
- `mango-lmms-fx` core + nine standalone plugins: original Rust implementations of LMMS effects
  without a direct Mango equivalent; stereo matrix, dispersion, frequency shifter, amplifier, bass
  booster, slew distortion, crossover EQ, multitap echo and LOMM-inspired multiband dynamics. Each
  effect is its own CLAP/VST3 plugin; two DSP tests pass in the core. See `LMMS_LYNX_INTEGRATION.md`.
- `mango-bitinvader`: native wavetable instrument inspired by LMMS BitInvader (sine/triangle/saw/
  square/noise, length, interpolation, normalize, waveform editor). Two engine tests pass.
- `mango-lb302`: monophonic 303-style bass (five waveforms, slide/accent, ladder filter, envelope
  and distortion) with a native editor. Two engine tests pass.
- `mango-vibed`: plucked-string physical model (pick/pickup, damping, detune, brightness, release,
  vibrato) with a native editor. Two engine tests pass.
- `mango-organic`: eight-drawbar additive organ with five waveforms and a native editor. Two engine
  tests pass.
- `mango-nes`, `mango-gameboy`, `mango-sid`: separate chiptune instruments (the old grouped
  `mango-chip` is now a shared core), with pulse/triangle/noise channels, duty, arpeggio, vibrato
  and decay. Each builds as its own CLAP/VST3 entry; two engine tests pass in the core.
- `mango-lynx-fx`: LYNX-inspired engine rack (three-band Distructor shaping, four-tap Echo Suite,
  three-band Dynamics Suite compressor, comb/allpass Reverb) with a native editor. Two tests pass.
- `mango-lomm`: full LOMM-style three-band upwards/downwards dynamics with look-ahead, feedback,
  mid/side, stereo link, auto time, crest release, knee/range/balance/mix and a native three-page
  editor. Six DSP tests pass.
- `mango-stk-mallets`: 14 mallet presets across modal-bar, tubular-bell and banded-waveguide
  engines, with spread, randomness and per-note delay lines; native preset grid and spread
  visualizer. Three tests pass.
- `mango-monstro`: three-oscillator semi-modular synth with 15 waveforms, hard/reverse sync, sub
  oscillator, o2→o3 Mix/AM/FM/PM, two envelopes, two LFOs, a 44-slot modulation matrix and an
  integrator; native two-page editor. Six tests pass.
- `mango-xpressive`: expression synth with three wave-table expressions, two output expressions,
  A1–A3 macros, panning, release transition, `integrate()`, `last()`, deterministic random vectors
  and a bounded postfix parser; compilation stays on the editor thread and the audio callback only
  installs the finished set. Seven tests pass.

## Known issues

- The two parallel-test flakes above.
- Zyn needs `libfftw3`/`libmxml`; the local sysroot workaround is for the
  spike only. A packaged build should declare the packages.
- `cargo vendor` reports no duplicate sources after patching the git
  `clap-sys` to the identical crates.io 0.5.0 release.
