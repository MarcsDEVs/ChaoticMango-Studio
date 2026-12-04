<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/logo-dark.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/assets/logo-light.png">
  <img alt="Chaotic Mango Studio" src="docs/assets/logo-light.png" width="520">
</picture>

<h3>A free and open-source digital audio workstation, written in Rust.</h3>

<p>
  <a href="https://github.com/MarcsDEVs/ChaoticMango-Studio/actions/workflows/ci.yml"><img alt="CI" src="https://img.shields.io/github/actions/workflow/status/MarcsDEVs/ChaoticMango-Studio/ci.yml?branch=main&style=flat-square&label=CI"></a>
  <a href="LICENSE"><img alt="License: AGPL-3.0-or-later" src="https://img.shields.io/badge/license-AGPL--3.0--or--later-blue?style=flat-square"></a>
  <img alt="Rust 2024 edition" src="https://img.shields.io/badge/rust-2024_edition-e57324?style=flat-square&logo=rust&logoColor=white">
  <img alt="Platform: Windows | Linux | macOS" src="https://img.shields.io/badge/platform-Windows_%7C_Linux_%7C_macOS-0078d4?style=flat-square">
  <img alt="Status: pre-alpha" src="https://img.shields.io/badge/status-pre--alpha-ffe066?style=flat-square">
  <a href="https://discord.gg/yC2uCuGs3M"><img alt="Lemon Studio Discord" src="https://img.shields.io/badge/lemon_studio-discord-5865f2?style=flat-square&logo=discord&logoColor=white"></a>
</p>

<p>
  <a href="#what-is-chaotic-mango-studio">What Is This</a> ·
  <a href="#credits--sources">Credits &amp; Sources</a> ·
  <a href="#architecture">Architecture</a> ·
  <a href="#capabilities">Capabilities</a> ·
  <a href="#getting-started">Getting Started</a> ·
  <a href="#roadmap">Roadmap</a> ·
  <a href="#license">License</a>
</p>

<br>

<img alt="Chaotic Mango Studio with the channel rack, playlist and mixer open on a populated project" src="docs/assets/screenshot-main.png" width="900">

</div>

---

## What Is Chaotic Mango Studio

**Chaotic Mango Studio is a "Frankenstein" DAW** — a deliberate fusion of multiple independent **clean-room reimplementations** of FL Studio's plugins, engines, and workflows from multiple upstream projects, merged into a single cohesive DAW written in Rust.

This is **not a traditional fork**. It's a deliberate merging of independent clean-room reimplementations of FL Studio's plugins, engines, and workflows from multiple upstream projects:

| Upstream Project | What Was Reimplemented | License |
|------------------|------------------------|---------|
| **Lemon Studio** (ItsAlphaNeon) | Core DAW, base plugins, FLP parser, audio engine | GPL-3.0 |
| **LMMS** | BitInvader, LB302, Vibed, Organic, NES/Game Boy/SID, Stk Mallets, Monstro, Xpressive, 9 effect families | GPL-2.0-or-later |
| **ZynAddSubFX** | Synth engine via C ABI, native Zyn-style editor | GPL-2.0-or-later |
| **LYNX SHARE** | Distructor, Echo Suite, Dynamics Suite, Reverb effect families | AGPL-3.0 |
| **Vital** (mtytel) | Real VST3 editor/skin as **Mango Spectral** | GPL-3.0 |
| **JL Studio** / **ML Studio** | Samplers, synths, effects, EQ/reverb supersets | GPL-3.0 |
| **honeydew** (daijro) | Android scaffolding, gradle, NativeActivity | GPL-3.0 |

**No proprietary code, assets, or presets are copied.** Everything is a clean-room reimplementation — the behavior was studied, the DSP was rewritten from scratch in Rust, and the UIs were drawn from scratch using the native `os_ui` canvas toolkit. The only exception is **Mango Spectral**, which uses the **real Vital VST3 editor/skin** built from the GPLv3 source, rebranded to avoid trademark issues.

> **Why "Chaotic Mango"?** Because it's a chaotic but deliberate fusion of many independent clean-room projects — a beautiful Frankenstein that somehow works.

---

## Credits & Sources — Complete Attribution

### Core DAW & Base Plugins
- **Lemon Studio** — Original DAW by [ItsAlphaNeon](https://github.com/ItsAlphaNeon/Lemon-Studio). The foundation: FLP parser (`os-flp`), audio engine (`os-engine`), UI toolkit (`os-ui`), plugin hosting (`os-host`, `os-clap`, `os-vst3`), project model (`os-model`). License: **GPL-3.0-or-later**.

### FL Studio Plugin Reimplementations (Clean-Room)
- **LMMS** ([LMMS/LMMS](https://github.com/LMMS/LMMS), GPL-2.0-or-later):
  - **Instruments**: BitInvader (wavetable), LB302 (303-style bass), Vibed (physical string), Organic (additive organ), Mango NES (NES APU), Mango Game Boy (FreeBoy), Mango SID (SID 6581), Stk Mallets (ModalBar/TubularBell/BandedWG), Monstro (3-osc semi-modular), Xpressive (expression synth).
  - **Effects**: Stereo Matrix, Dispersion, Frequency Shifter, Amplifier, Bass Booster, Slew Distortion, Crossover EQ, Multitap Echo, Multiband Up (9 separate plugins).
- **ZynAddSubFX** ([zynaddsubfx/zynaddsubfx](https://github.com/zynaddsubfx/zynaddsubfx), GPL-2.0-or-later):
  - Synth core via C ABI, full XML state round-trip, native **ZynAddSubFX-style editor** (Master/Kit/ADsynth/SSynth/PADsynth/Effects tabs, 16-part selector).
- **LYNX SHARE** ([Ka1-S/LYNX-SHARE](https://github.com/Ka1-S/LYNX-SHARE), AGPL-3.0):
  - Distructor-style 3-band shaping, Echo Suite, Dynamics Suite, Reverb — as **Mango LYNX FX** rack.
- **Vital** ([mtytel/vital](https://github.com/mtytel/vital), GPL-3.0):
  - **Mango Spectral** = real Vital VST3 editor/skin built from GPLv3 source, rebranded **Mango Spectral** / **Mango Studio**. No Vital/Vital Audio/Tytel names, no factory presets, no vital.audio/cloud. Built via `tools/build-mango-spectral-vst3.sh`.

### Lemon Studio Forks (JL / ML / Lemon Upstream)
- **JL Studio** ([JaviLabarumDJ/JL-Studio](https://github.com/JaviLabarumDJ/JL-Studio)):
  - EQ/reverb supersets (dynamic/spectral features, ducking, tempo-sync, mid/side), samplers, slicers, Tesla, Press, Pulp Filter.
- **ML Studio** (Dorfhaus / MrPhipps / Phoenix):
  - Samplers, synths, effects, shared cores (`ml-*-core`).
- **Lemon Upstream / Local / ML-Local / ML-Phoenix**:
  - Base samplers, slicers, synths, effects, vocoders, controllers.

### Android & Mobile
- **honeydew** ([daijro/honeydew](https://github.com/daijro/honeydew), GPL-3.0):
  - Android scaffolding: gradle, NativeActivity, APK build flow.

### Research / Study (Not Redistributed)
- **NES-VST** (Matt Montag): Proprietary Windows VST2 DLL — studied for clean-room NES reimplementation (`docs/NES_SYNTH_INTEGRATION.md`).
- **Magical8bitPlug2** (Yokemura/YMCK, GPL-3.0): Planned VST3 integration as-is.

### Infrastructure & Libraries
- **JUCE** (GPL-3.0) — Vital build only, no JUCE UI code in Mango plugins
- **VST3 SDK** (Steinberg) — Hosting via `vst3-sys`
- **FFTW**, **Mini-XML**, **liblo** — ZynAddSubFX dependencies
- **Signalsmith Stretch** — Time stretching
- **NIH-plug** — Plugin framework
- **Steinberg ASIO SDK** — Windows audio

### Visual Identity
- **Artig3nce** — Mango Studio name, logo, mango-with-equalizer icon
- **apikun** — Android port, build/release automation
- **Cuprum / Barlow fonts** (SIL OFL) — Interface typefaces
- **Tabler Icons** (MIT) — UI icons

---

**Maintained by [MarcsDEVs](https://github.com/MarcsDEVs)**. The original Mango Studio work, Android port, and visual identity remain credited above. All upstream copyright lines and SPDX identifiers stay in every file their authors wrote.

---

## Architecture — How It Fits Together

```
┌─────────────────────────────────────────────────────────────────┐
│                    CHAOTIC MANGO STUDIO                         │
│  (Cargo workspace — focused crates, shared via os_host trait)   │
└─────────────────────────────────────────────────────────────────┘
                              │
          ┌───────────────────┼───────────────────┐
          ▼                   ▼                   ▼
┌──────────────────┐ ┌──────────────────┐ ┌──────────────────┐
│   os-app         │ │   os-host        │ │   os-plugkit     │
│  (lemonstudio    │ │  (format-neutral │ │  (shared editor  │
│   binary)        │ │   plugin host)   │ │   components)    │
└────────┬─────────┘ └────────┬─────────┘ └────────┬─────────┘
         │                   │                   │
    ┌────┴────┐         ┌────┴────┐         ┌────┴────┐
    ▼         ▼         ▼         ▼         ▼         ▼
┌───────┐ ┌───────┐ ┌───────┐ ┌───────┐ ┌───────┐ ┌───────┐
│os-flp │ │os-model│ │os-engine│ │os-dsp  │ │os-ui  │ │os-theme│
└───┬───┘ └───┬───┘ └────┬────┘ └────┬───┘ └───┬───┘ └───┬───┘
    │         │          │          │         │         │
    ▼         ▼          ▼          ▼         ▼         ▼
 FLP I/O   Project   Audio     DSP      CPU      Colours/
 parser    data      engine    blocks  canvas  skins
```

### Plugin Hosting (os-host)
- **Format-neutral**: CLAP, VST3, VST2 behind a single `os_host::Library` / `os_host::Plugin` trait
- **Crash isolation**: Plugins run in separate processes on Windows; Linux uses direct loading with guard
- **Editor embedding**: Native X11/Wayland/macOS/Windows editor windows, dockable/detachable
- **Parameter automation**: Full support for 13 FL curve shapes, per-parameter modulation

### Built-in Plugins (38 instruments + 27 effects = 65+)
Each is a **separate Cargo crate** producing **VST3 + CLAP** bundles, also linked into the app binary via `os_plugkit::linked_clap_entry!`.

| Category | Plugins |
|----------|---------|
| **Samplers** | Mango Sampler, DirectWave, Drum Sampler (FPC), Slicer, Slicex, Granulizer, Chop, Amen, Font (SF2) |
| **Synths** | Trio (3xOsc), Citrus (6-op FM), Kick, Boom, Bass, Acid, DX, Autogun, Mini, Monk, Pluck, Keys, Slayer, BeepMap, Flex, Surface, Dashboard, DirectWave, Slicex, Slicer, Sfxr, Drum Sampler, Drum Machine |
| **LMMS Ports** | BitInvader, LB302, Vibed, Organic, NES, Game Boy, SID, Stk Mallets, Monstro, Xpressive |
| **Zyn / Vital** | Zyn (native editor), Spectral (real Vital VST3) |
| **LYNX** | LYNX FX (Distructor, Echo, Dynamics, Reverb) |
| **Effects** | Parametric EQ, Limiter, Reverb, Delay, Chorus, Stereo Shaper, Stereo Enhancer, Balance, Soft Clipper, Fast Distortion, Oneknob, OTTER, Transient Processor, Filter, Flanger, Phaser, Beat (Gross Beat), Press (Maximus), Pulp Filter (Love Philter), Peak Controller, Formula Controller, Master, Small FX (10) |
| **Controllers** | Peak Controller, Formula Controller, Envelope Controller, Keyboard Controller, Voltage Controller, X-Y Controller, X-Y-Z Controller, Control Surface, Dashboard |
| **Meters/Visuals** | Tesla (audio editor/recorder), Visualizer, Wave Candy, Big Clock, Dance, Video Player, Tuner |
| **Routing** | Audio Effect Rack, Instrument Rack, MIDI Effect Rack, Layer, Patcher, Send, Hardware Insert, MIDI Out |

### Real-time Safety
- **Zero allocations in audio callback**: `os_engine` uses pre-allocated buffers, lock-free queues, atomic parameters
- **Editor on UI thread only**: Plugin editors run on separate threads via `os_plugkit::gui`; audio thread never touches UI
- **Offline-first**: No network in audio path; `online` feature off by default; `vendor-offline/` for `cargo build --offline`

---

## Capabilities — What Works Today

| Area | Status | Notes |
|------|:------:|-------|
| **Step sequencing & patterns** | ✅ | Channel rack, mini piano rolls, swing, per-channel loops |
| **Piano roll** | ✅ | Full toolset, velocity/event lanes, quantize, chop, randomize, strum, arpeggiate, flam, claw, flip, scale, limit, LFO |
| **Song arrangement** | ✅ | Playlist, pattern/audio/automation clips, clip groups, markers, multiple arrangements |
| **Mixing & routing** | ✅ | Mixer tracks, sends, effect slots, sidechain, meters |
| **Plugin hosting** | ✅ | CLAP, VST3, VST2 with editors; automation clips from plugin menus; yabridge on Linux |
| **Plugin management** | ✅ | Crash-safe scan, favourites/hidden, preset import (.vstpreset/.fxp/.fxb), drop-on-plugin |
| **Time-stretching** | ✅ | 12 methods via Signalsmith Stretch |
| **Playback engine** | 🚧 | Renders ahead; voice limits, cut groups, glides; single audio thread |
| **Automation** | 🚧 | Clips for all parameters, 13 curve shapes; not yet recording into clips |
| **FLP project I/O** | 🚧 | Opens FL 24.2+; saves round-trips unknown data; older versions refused |
| **Built-in instruments** | 🚧 | 38 instruments (see list above) |
| **Built-in effects** | 🚧 | 27 effects (see list above) |
| **Audio export** | ✅ | WAV/FLAC/MP3/OGG; stems, markers, dither, bit depth |
| **MIDI import/export** | ✅ | Import to piano roll/channel; export patterns/song |
| **Note input** | 🚧 | Mouse, keyboard, MIDI, touch; step edit, loop record |
| **MIDI sync** | ✅ | Link any param; MIDI clock in/out, external clock |
| **Undo** | 🚧 | Whole-project history; not yet for plugin editor changes |
| **Audio drivers** | 🚧 | WASAPI/ASIO (Win), ALSA/PipeWire/JACK (Linux), CoreAudio (macOS); no JACK yet |
| **Platforms** | 🚧 | Win10/11, Linux X11/Wayland, macOS 11+; Android 8+ arm64 |
| **Themes** | 🚧 | Lemon/Citrus skins, 25 built-in themes, `.flstheme` import, live picker |
| **Audio recording** | 🚧 | One-click into playlist/editor; Tesla records mixer slot |
| **Audio editing** | ✅ | Tesla = Edison equivalent: markers, regions, destructive edits |
| **PDC** | 🚧 | Plugin delay compensation in playback/exports |

> ⚠️ **PRE-ALPHA WARNING**: Expect missing features, rough edges, breaking changes. Greyed-out controls = not implemented. FL 24.2+ projects only. Keep backups — do not overwrite original `.flp` files.

---

## Getting Started

### Quick Start (Linux)
```bash
# Prerequisites
sudo apt install g++ libclang-dev libasound2-dev libjack-jackd2-dev libwayland-dev pkg-config

# Clone & build
git clone https://github.com/MarcsDEVs/ChaoticMango-Studio.git
cd ChaoticMango-Studio
cargo run -p os-app --release
```

### Windows
```powershell
# Prereqs: MSVC Build Tools, LLVM (libclang), rustup
winget install LLVM.LLVM
cargo run -p os-app --release
# Install: cargo install --path crates/os-app
```

### macOS
```bash
xcode-select --install
cargo run -p os-app --release
# Install app: cargo run -p bundle-app -- --install
```

### Android
```bash
rustup target add aarch64-linux-android
tools/android-dist.sh          # → Mango-Studio-android-arm64.apk
```

### Build Mango Spectral (Vital VST3)
```bash
# Requires: Vital source at ../third_party/vital (GPLv3)
tools/build-mango-spectral-vst3.sh
# Installs ~/.vst3/Mango Spectral.vst3
```

### Tests
```bash
cargo test --workspace          # Full suite (2481 passed, 0 failed, 66 ignored)
cargo test -p os-app -- --ignored  # Audio device tests
cargo test -p os-app --locked docked_editor_follows_xwayland_parent_scale -- --ignored --nocapture
```

### Benchmarks
```bash
cargo run -p os-bench --release [--json|--markdown] [--filter <pattern>]
```

---

## Roadmap

Tracked on [Lemon Studio Discord](https://discord.gg/yC2uCuGs3M) (original project).

### Audio Engine
- 🚧 Engine rework: sampler voice, automation from specs
- 🚧 Persistent mixer/instrument worker pool + dependency graph
- ⬜ Multi-threaded audio rendering

### Interface
- 🚧 Hover/pressed states across all widgets
- 🚧 Channel rack: loop starter, advanced looping, Patcherize
- 🚧 Own UI scale setting, one-row toolbar on wide screens
- ⬜ Theme extras: note colour groups
- 🚧 MCP Server for autonomous AI agents

### Project Compatibility
- ⬜ LYNX SHARE project opening (`.lynx`, `.flp`, `.als`, `.dawproject`, `.flm`, `.band`, `.blx`, tracker)
- ⬜ LYNX plugin triage (205 built-ins → separate/unified decision)
- ⬜ NES-VST clean-room reimplementation
- ⬜ Magical8bitPlug2 VST3 integration

### Packaging
- ⬜ Bundle system libs (`libmxml`, `liblo`, `libcurl`)
- ⬜ Licence texts for Zyn/Vital/JUCE
- ⬜ Clean-machine test, reproducible package

---

## Contributing

1. Fork → branch → PR. Keep commits atomic; sign-off (`git commit -s`).
2. `cargo fmt --all` + `cargo clippy --workspace -- -D warnings` before push.
3. No network in CI — all deps in `vendor-offline/`; `cargo vendor --locked vendor-offline` to update.
4. Add watermark header to new files (`cargo test -p watermark` enforces).
5. Run `cargo test --workspace --locked --offline` locally.

---

## License

**AGPL-3.0-or-later** for the combined work (`LICENSE`). Upstream GPL-3.0-or-later code stays under GPL; the GPL text is in `LICENSE-GPL-3.0.txt`. Third-party components keep their licences (`THIRD-PARTY-NOTICES.txt`).

**Trademarks**: FL Studio® is Image-Line's trademark. Mango/Chaotic Mango/Lemon are independent, not affiliated with Image-Line, ZynAddSubFX, or Vital authors.

---

<div align="center">
<sub>Built with ❤️ and chaos by <a href="https://github.com/MarcsDEVs">MarcsDEVs</a> — a Frankenstein that learned to sing.</sub>
</div>