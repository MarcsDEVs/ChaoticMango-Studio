# Project Status — Frankenstein Architecture

**Frankenstein Architecture Note**: This project is a "Frankenstein" DAW — a deliberate fusion of
multiple independent clean-room reimplementations of FL Studio's ecosystem. **Mango Studio**
(apikun, Artig3nce and contributors) is the direct base; Mango is itself a fork of **Lemon Studio**
by ItsAlphaNeon. The goal is *variety* and *faithful recreation*, not deduplication. Each plugin
keeps its own engine character, parameter map, and preset library. We merge only truly identical
plugins (same source tree) or engines that can be merged without losing presets/workflow (the
"Ultimate" series). Shared infrastructure (sample loading, DSP primitives, preset browser, state
serialization, UI toolkit) is reused; different mechanics stay separate.



Updated 2026-12-04

## Done

- **UI/text/button pass** — `os_ui::text_center` now condenses and clips labels to their box;
  LMMS/LYNX FX labels no longer overlap; Vibed's string/octave/excitation/impulse/smooth/normalize/
  power selectors are wired to real parameters and DSP; Zyn repaints on host changes, its volume
  hit zone is the knob, and off-screen cells are not clickable; Spectral has the same viewport
  guard and its BPM text no longer collides with MASTER; Monstro's four modulation-mode rows are
  individually clickable; Amen's wheel respects UI scale and its macro labels clear the knobs;
  LOMM's title and tabs no longer overlap; DirectWave captions clear the buttons; BitInvader's dead
  SMOOTH button is gone; Sfxr says BLIP/SELECT; LB302's disabled wave slots no longer swallow
  clicks; LMMS FX SPARE knobs are inert.
- **Plugin-window moving** — Ctrl+left-drag anywhere in a plugin editor moves the frame (the
  pointer grab keeps the click away from the plugin); Ctrl+Alt+Arrows nudge it (Shift = 4 px) and
  Ctrl+Alt+M snaps it into the monitor's work area. No Super key is involved, so Linux window
  managers keep their Super shortcuts. Resizable editors open at most at 75% of the work area, so
  Vital's 1400x820 default no longer fills a small monitor.
- **VST3 editor compatibility (Vital/Mango Spectral)** — the host now applies the editor's real
  reported size before fitting (the previous 560x437 provisional frame could clip a 1400x820
  Vital editor), clamps the frame to the work area after the real size is known, applies content
  scale after attach for JUCE editors, follows the size `resize_editor` accepts immediately,
  and keeps a 640x480 fallback instead of collapsing to 0x0 when `getSize` is not ready.
  `docs/VITAL.md` records the remaining limits (X11 child window, no scrolling).
- **Mango Studio credit** — README, NOTICE, THIRD-PARTY-NOTICES and the About page now name
  Mango Studio (apikun, Artig3nce and contributors) as the direct base, under
  GPL-3.0-or-later, with Lemon Studio (ItsAlphaNeon) as its upstream. The app and built-in
  plugin code inherited from Mango is explicitly credited.
- **Chaotic Mango identity** — the flaming-mango logo and icon are in `docs/assets/`
  (`chaotic-mango-light.png`, `chaotic-mango-dark.jpeg`, `chaotic-mango-icon.png`) and the
  README uses them in the original centered-logo layout. Replacing the in-app icon set remains
  queued.
- **M0 baseline** — build/test/launch recorded in `BASELINE.md`.
- **M1 offline + licence** — AGPL combined work, GPL preserved, `online` feature off by default,
  Freesound/yabridge gated, dependencies vendored, no-network launch smoke test.
- **M2 RT audit** — opt-in allocator counters; callback and feeder steady-state zero allocations;
  rolling-sampler and engine allocation fixes.
- **M3 matrix** — all 88 names classified; exact duplicates collapsed; EQ and reverb JL variants
  confirmed as supersets; Lemon SoundFont identified as an independent engine.
- **M4 Mango Zyn** — upstream core builds; C ABI; bit-exact null test; Rust wrapper; full XML state
  round-trip; app built-in. The editor now follows ZynAddSubFX's standard shape: Master, Kit,
  ADDSYNTH, SUBSYNTH, PADSYNTH and EFFECTS pages with oscillator/envelope/filter/LFO/voice/global
  tabs, a 16-part selector, and an All browser over every part (kit 0), with log ranges and
  persistent overrides. LMMS fork diff audited (no portable fix).
- **M5 Mango Spectral (real Vital UI)** — the real Vital VST3 is built from the GPLv3 source,
  rebranded **Mango Spectral** / **Mango Studio**, and scanned as an external VST3. It uses Vital's
  actual skin/editor and 2,852 parameters. The old headless `mango-spectral` wrapper (C ABI, JSON
  state, native approximation) remains in the tree as an offline fallback but is no longer the
  default plugin. Upstream Vital/Vital Audio/Tytel names are removed; no Vital presets are
  redistributed.
- **M6 start** — Lemon SoundFont, Drop, Smith and Chop ported; app/bundle integration.
- **AMENBREAK study + Mango Amen** — REA/static study of AMENBREAK standalone/VST3 and The Amen
  written to `AMENBREAK_STUDY.md`; independent `mango-amen` slice/step instrument implemented and
  integrated (auto/equal slices, 32-step sequencer, AMEN/BREAK/stutter/pitch, native editor).
- **LMMS/LYNX integration** — the nine LMMS effects are separate plugins
  (`mango-lmms-stereo-matrix`, `mango-lmms-dispersion`, `mango-lmms-frequency-shifter`,
  `mango-lmms-amplifier`, `mango-lmms-bass-booster`, `mango-lmms-slew-distortion`,
  `mango-lmms-crossover-eq`, `mango-lmms-multitap-echo`, `mango-lmms-multiband-up`); dedicated
  `mango-lomm` (full three-band up/down dynamics with look-ahead, feedback and mid/side); LMMS
  instruments `mango-bitinvader`, `mango-lb302`, `mango-vibed`, `mango-organic`, the three separate
  chip plugins `mango-nes`, `mango-gameboy` and `mango-sid`, `mango-stk-mallets`, `mango-monstro`
  and `mango-xpressive`; LYNX
  engine rack `mango-lynx-fx` (Distructor, Echo Suite, Dynamics Suite, Reverb). All are app/bundle
  integrated and now use native LMMS/LYNX-style layouts rather than a generic Mango header. The
  unique LMMS-native set is covered; classification and the remaining LYNX backlog are in
  `LMMS_LYNX_INTEGRATION.md`.
- **Native UI policy** — each plugin follows its own standard layout; LMMS derivatives stay
  separate for variety and are not merged. Merge only identical plugins or plugins with the same
  engine, functions and preset format/contents. See `UI_NATIVE.md` and `PLUGIN_REUSE_STUDY.md`.
- **LYNX plugin triage** — completed first pass in `LYNX_PLUGIN_MATRIX.md`: 138 engine rows
  classified (95 FL-native + 43 LYNX originals). 73 FL-native engines stay on the Mango plugin;
  13 FL-native gaps and 33 LYNX originals are separate imports. Tier 1 shortlist: LYNX Tune,
  Facet EQ, Apex Limiter, Crest Compressor, Hush De-esser, Ridge Strip, Echoform, Spiral Echo,
  Nebula, Convolver. The AGPL LYNX pack (44 exports: 11 VST3, 28 CLAP-only, 5 unbuilt) is the
  optional external path for Tier 3/4; it is not a core dependency.

- **Upstream regression guard** — `tools/sync-mango.sh` analyzes new Mango commits without
  merging (patch report, protected identity paths, `.mango-baseline`); `tools/check-identity.sh`
  verifies the Chaotic Mango README/AGPL/NOTICE; `tools/publish.sh` refuses a dirty or foreign
  tree, requires `--force` to overwrite `main`, verifies the remote after pushing, and tags the
  published commit. The Identity CI workflow fails if `main` is reset to pure Mango. Workflow and
  recovery steps: `UPSTREAM_SYNC.md`.

## Left

### M3/M6 — plugin matrix
- Port the remaining 23 missing plugins (`lemon-hall`, `lemon-tape`, `lemon-wave`, 20 ML plugins);
  SoundFont, Drop, Smith and Chop are now ported. Their order is consolidated with the LYNX imports
  in `IMPORT_BACKLOG.md` (Tier 1 → Tier 2 → Tier 3 → Tier 4).
- Port JL's parametric-EQ dynamics/spectral features and JL's reverb ducking/tempo/mid-side into
  the canonical plugins without collapsing the plugin entries (both confirmed supersets).
- Diff the remaining seven Mango variant candidates.

### Project migration after the split

- Old projects saved with the grouped `Mango Chip` or `Mango LMMS FX` need a family/mode-aware
  migration to `Mango NES` / `Mango Game Boy` / `Mango SID` and the nine LMMS effect plugins.
  `Mango Chip` currently maps to `Mango NES`; the LMMS rack has no automatic target yet.

### M2 — engine
- Persistent mixer/instrument worker pool and dependency graph from ML; currently Mango renders
  ticks on feeder threads and the C ABI callback is zero-allocation.

### M7 — product
- Chaotic Mango identity: About page and About menu now say Chaotic Mango; the window title,
  app icon and the remaining Mango-only strings still need the new identity assets. Full
  parameter browser integration across all instrument UIs and project save/load checks for
  Zyn/Spectral/Lemon SoundFont remain queued.

### NES/Famicom synths (queued)

- Download, decompile/REA-study NES-VST 1.2 (proprietary 32-bit Windows VST2 DLL) and build a
  clean-room native engine + original UI; also integrate Magical8bitPlug2 (GPL-3.0 JUCE VST3) as-is.
  Keep both separate from Mango NES/Game Boy/SID. Plan: `NES_SYNTH_INTEGRATION.md`.

### LYNX imports (triage done; ports queued)

Tier 1 — port first, each as its own plugin crate with a native editor and tests:

- `mango-lynx-tune` — real-time vocal pitch correction (key/scale, formant, MIDI targets, live graph).
- `mango-facet-eq` — 8-band dynamic EQ, zero/natural/linear phase.
- `mango-apex-limiter` — true-peak mastering limiter with styles.
- `mango-crest-compressor` — 11-style compressor with sidechain EQ and oversampling.
- `mango-hush-deesser` — split-band/wideband de-esser.
- `mango-ridge-strip` — console channel strip.
- `mango-echoform` — 12-character multi-mode delay.
- `mango-spiral-echo` — frequency-shifting echo.
- `mango-nebula` — delay-reverb networks.
- `mango-convolver` — IR convolution.

Tier 2 — port after Tier 1: Halo (shimmer), Transporter (transient looper), Hardcore (guitar FX
rack), Pitch Shifter, Timeprism (spectral freeze/delay), Sentry Gate, Aether (air/exciter), Ember
Saturator (multiband saturation), Glow Leveler (optical), Multiband Delay. Full matrix:
`LYNX_PLUGIN_MATRIX.md`; method: `LYNX_PLUGIN_TRIAGE.md`.

Ultimate plugin series — LYNX-first merges where the engines can share one entry without losing
presets or workflow: Ultimate EQ, Limiter, Compressor, Gate, De-esser, Reverb, Delay, Vocal,
Channel, Saturator, Convolver, Pitch. Plan and merge rules: `ULTIMATE_PLUGINS.md`.

Do not merge a LYNX FL-native engine into the matching Mango plugin: different engine, functions and
preset format. Keep Mango canonical; use LYNX as an optional AGPL pack for Tier 3/4 auditioning.

### LYNX project compatibility (queued)

- Port LYNX SHARE's project-open behaviour for `.lynx`, `.flp`, `.als`, `.dawproject`, `.flm`,
  `.band`, `.blx`, tracker modules and MIDI, with the same import report, missing-file relocation,
  plugin fallback and track import. Plan: `LYNX_PROJECT_COMPAT.md`. Plugin entries stay separate;
  this is file compatibility, not plugin merging.

### M8 — packaging
- Bundle system libraries (`libmxml`, `liblo`, `libcurl`), licence texts for Zyn/Vital/JUCE, test
  on a clean machine, reproducible package.

### AMENBREAK
- Behavior-focused independent slicer/sequencer; not started.

## Verification

`cargo test --workspace --locked --offline -- --test-threads=1` is the current authoritative
suite; see `BASELINE.md` for the latest count. All work is local; no commits or pushes.
