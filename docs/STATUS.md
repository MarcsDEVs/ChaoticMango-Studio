# Project Status — Frankenstein Architecture

**Frankenstein Architecture Note**: This project is a "Frankenstein" DAW — a deliberate fusion of
multiple independent clean-room reimplementations of FL Studio's ecosystem. The goal is *variety*
and *faithful recreation*, not deduplication. Each plugin keeps its own engine character,
parameter map, and preset library. We merge only truly identical plugins (same source tree).
Shared infrastructure (sample loading, DSP primitives, preset browser, state serialization,
UI toolkit) is reused; different mechanics stay separate.



Updated 2026-12-03 (late)

## Done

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

## Left

### M3/M6 — plugin matrix
- Port the remaining 23 missing plugins (`lemon-hall`, `lemon-tape`, `lemon-wave`, 20 ML plugins);
  SoundFont, Drop, Smith and Chop are now ported.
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
- Chaotic Mango identity strings/window title, full parameter browser integration across all
  instrument UIs, project save/load checks for Zyn/Spectral/Lemon SoundFont.

### NES/Famicom synths (queued)

- Download, decompile/REA-study NES-VST 1.2 (proprietary 32-bit Windows VST2 DLL) and build a
  clean-room native engine + original UI; also integrate Magical8bitPlug2 (GPL-3.0 JUCE VST3) as-is.
  Keep both separate from Mango NES/Game Boy/SID. Plan: `NES_SYNTH_INTEGRATION.md`.

### LYNX plugin triage (queued, after the UI/split work)

- Inventory all 205 LYNX built-ins and decide separate vs unified. All 25 `#g-synth` generators
  stay separate by default. Effects are compared by engine/functions/presets, especially the
  FL-native recreations. Deliverable: `LYNX_PLUGIN_MATRIX.md`; import strategy per entry (host the
  LYNX pack, port the engine, or share DSP). Plan: `LYNX_PLUGIN_TRIAGE.md`.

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
