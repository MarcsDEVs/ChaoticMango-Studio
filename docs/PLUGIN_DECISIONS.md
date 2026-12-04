# Plugin Matrix Decisions — M3 (Frankenstein Architecture)

Date: 2026-12-03 (updated 2026-12-04)

> **Policy update (2026-12-04): variety first, no LMMS-derivative merging.**
> LMMS-derived instruments and effects stay separate plugins, even when another Mango/Lemon/LYNX/ML
> plugin covers a similar function. Each keeps its own engine character, parameter map and preset
> library. Merge only plugins that are *identical*, or that have the same engine, the same functions
> **and** the same preset format/contents (`Mango + Lemon + LYNX + ML + ...`). A shared engine or a
> similar name alone is not a reason to merge. Reuse shared infrastructure (sample loading, DSP
> primitives, preset browser, state serialization, UI toolkit) instead of collapsing entries.
> The pre-2026-12-04 sections below are the historical matrix; where they say "merge", read
> "port/reuse" under this policy.
>
> **Frankenstein Architecture Note**: This project is a "Frankenstein" DAW — a deliberate fusion of
> multiple independent clean-room reimplementations of FL Studio's ecosystem. **Mango Studio**
> (apikun, Artig3nce and contributors) is the direct base; Mango is itself a fork of **Lemon
> Studio** by ItsAlphaNeon. The goal is *variety* and *faithful recreation*, not deduplication.
> Each plugin keeps its own engine character, parameter map, and preset library, unless an
> "Ultimate" merge preserves them. Shared infrastructure (sample loading, DSP primitives, preset
> browser, state serialization, UI toolkit) is reused; different mechanics stay separate.
>
> **LYNX-first policy (2026-12-04)**: for a plugin that recreates the same FL Studio native, the
> LYNX SHARE engine is preferred as the reference because it is measured 1:1 against FL. When a
> LYNX engine and a Mango/Lemon/ML engine can be merged without losing presets or workflow, build
> one "Ultimate" plugin instead of shipping duplicate entries. When they cannot be merged, keep
> both separate and mark which one is the FL-faithful reference. See `ULTIMATE_PLUGINS.md`.
Inventory: `docs/PLUGIN_MATRIX.md` / `docs/plugin_matrix.json`
(282 plugin crates, 88 unique package names, 8 sources)

This is the first complete classification pass. Decisions use the dedup rule:
merge only when DSP function, I/O contract, parameters/state and workflow
match; otherwise keep both. A name alone is not evidence.

## Counts

- 88 unique plugin names.
- 56 already exist in Mango Studio and stay the product's canonical versions.
- 32 names are missing from Mango:
  - 27 user-facing plugins to port;
  - 5 shared implementation crates (`ml-*-core`), which are not separate
    plugin entry points but are built once and used by several wrappers.
- Exact duplicates (same name and identical tree hash) are collapsed to one
  copy; the hash groups are listed below.

## Exact duplicates — one copy only

These groups are byte-identical plugin trees. Keep one (the Mango copy when it
exists; otherwise Lemon upstream/local):

| Name | Identical sources |
|---|---|
| `citrus` | lemon-local, lemon-ml-local |
| `lemon-3x-osc` | lemon-local, lemon-ml-local |
| `lemon-balance` | mango, ml-mrphipps, lemon-ml-phoenix |
| `lemon-balance` | lemon-local, lemon-ml-local |
| `lemon-chorus` | mango, ml-mrphipps, lemon-ml-phoenix |
| `lemon-chorus` | lemon-local, lemon-ml-local |
| `lemon-delay` | lemon-local, lemon-ml-local |
| `lemon-drop` | lemon-local, lemon-ml-local |
| `lemon-drum-sampler` | lemon-local, lemon-ml-local |
| `lemon-fast-distortion` | mango, ml-mrphipps, lemon-ml-phoenix |
| `lemon-fast-distortion` | lemon-local, lemon-ml-local |
| `lemon-filter` | jl-studio, lemon-local, lemon-ml-local |
| `lemon-flanger` | jl-studio, lemon-local, lemon-ml-local |
| `lemon-formula-controller` | jl-studio, lemon-local, lemon-ml-local |
| `lemon-hall` | ml-dorfhaus, ml-mrphipps |
| `lemon-limiter` | lemon-local, lemon-ml-local |
| `lemon-parametric-eq-2` | lemon-local, lemon-ml-local |
| `lemon-peak-controller` | jl-studio, lemon-local, lemon-ml-local |
| `lemon-phaser` | jl-studio, lemon-local, lemon-ml-local |
| `lemon-reverb` | lemon-local, lemon-ml-local |
| `lemon-sampler` | lemon-local, lemon-ml-local |
| `lemon-slicer` | lemon-local, lemon-ml-local |
| `lemon-small-fx` | lemon-local, lemon-ml-local |
| `lemon-soft-clipper` | mango, ml-mrphipps, lemon-ml-phoenix |
| `lemon-soft-clipper` | lemon-local, lemon-ml-local |
| `lemon-stereo-enhancer` | mango, ml-mrphipps, lemon-ml-phoenix |
| `lemon-stereo-enhancer` | lemon-local, lemon-ml-local |
| `lemon-stereo-shaper` | mango, ml-mrphipps, lemon-ml-phoenix |
| `lemon-stereo-shaper` | lemon-local, lemon-ml-local |
| `lemon-transient-processor` | mango, ml-mrphipps, lemon-ml-phoenix |
| `lemon-transient-processor` | lemon-local, lemon-ml-local |
| `lemon-vocoder` | jl-studio, lemon-local, lemon-ml-local |
| `press` | lemon-local, lemon-ml-local |
| `pulp-filter` | lemon-local, lemon-ml-local |
| `smith` | lemon-local, lemon-ml-local |
| `tesla` | lemon-local, lemon-ml-local |

## Missing from Mango — user-facing additions

All are ported unless a merge is named. "LL" is the current source; the
Mango UI/editor and `os_plugkit` pattern replace the fork's editor.

| Plugin | Source / implementation | Decision |
|---|---|---|
| `lemon-chop` | JL/ML/Phoenix, 32-pad slicing instrument (`plugins/lemon-chop`, ~6k LOC) | **Ported** (`plugins/lemon-chop`), 19 tests; REX metadata hook removed because Mango has no REX module yet |
| `lemon-drop` | Lemon, audio visualizer (scope/spectrum/meter/vectorscope) | **Ported** (`plugins/lemon-drop`), 29 tests; floating X11 display stubbed until the newer window API |
| `lemon-hall` | ML, Dragonfly/Freeverb3 early reflections + modulated FDN tail, C++ adapter `vendor/hall_adapter.cpp` | Port as separate reverb — Mango Reverb is a plate algorithm |
| `lemon-soundfont` | Lemon upstream, full SF2 player (`sf2`, `dsp`, `effects`, Classic/Modern modes, ~120k LOC) | **Ported** as `plugins/lemon-soundfont`; Mango Soundfont's `rustysynth` engine stays separate. 22 tests pass. |
| `lemon-tape` | ML, tape distortion with `vendor/tape_adapter.{h,cpp}` | Port as separate — implementation differs from Mango Fast Distortion; keep its own saturation/transport character |
| `lemon-wave` | JL/ML/Phoenix, two-oscillator morphing wavetable, sample import, modulation matrix (~13k LOC) | Port as separate — distinct engine from Mango Wavetable/Flex |
| `ml-amp` | ML performance-core `amp` | Port — no Mango amp-sim effect |
| `ml-convolver` | ML space-core `convolver` | Port — IR convolution, no Mango equivalent |
| `ml-de-esser` | ML tools-core `deesser` | Port — no Mango de-esser |
| `ml-drums` | JL, sample drum machine adapted from Autokit (~14.7k LOC) | Port — distinct from Mango Drums/ModuleDrum |
| `ml-frequency-shift` | ML utility-core `frequency` | Port — no Mango frequency shifter |
| `ml-meter` | ML tools-core `meter` | Port — dedicated metering plugin; Dashboard is a different panel |
| `ml-multiband-delay` | ML utility-core `multidelay` | Port — Mango Delay is single-band stereo |
| `ml-phase` | ML, standalone phase tool (~1.9k LOC) | Port — no Mango equivalent |
| `ml-pitch-shift` | ML tools-core `pitch` | Port — no Mango pitch-shift effect |
| `ml-plasma` | ML, Gridline Plasma adaptation | Port — visual generator; distinct from Lemon Drop's meters |
| `ml-pure-player` | JL, media player (~2k LOC) | Port — local playback utility, offline |
| `ml-reference` | ML mix-core `reference` | Port — reference-track A/B tool; no equivalent |
| `ml-riser` | JL wrapper of `ml_utility_core::riser` | Port — riser effect, no equivalent |
| `ml-split` | ML mix-core `split` | Port — frequency splitter, no equivalent |
| `ml-time-shaper` | ML performance-core `time` | Port as separate — time manipulation differs from Mango Beat's Gross-Beat-style engine |
| `ml-tuner` | ML utility-core `tuner` | Port — no Mango tuner |
| `ml-video-player` | JL, transport-synchronized picture monitor | Port — local video utility, offline |
| `ml-vocal-tune` | ML performance-core `vocal` | Port — no Mango vocal tuner |
| `ml-vocoder` | ML space-core `vocoder` | Port as separate — independent DSP/parameter set from Mango Vocoder; verify whether presets can be shared, not code-merged |
| `ml-waveshaper` | ML mix-core `shaper` | Port as separate — different curve set/workflow from Mango Crusher/Fast Distortion |
| `smith` | Lemon local/upstream, additive synthesizer (~8.1k LOC) | **Ported** (`plugins/smith`), 59 tests; `fx_keep` hook dropped for Mango's older Citrus `Section` |

## Variant audit — confirmed supersets

| Name | Evidence | Decision |
|---|---|---|
| `lemon-parametric-eq-2` | JL has `DYNAMICS.md`, `gain_match.rs`, `modern.rs`, 47 dynamic parameters vs Mango's 36; graph editor, conventional/spectral dynamics, de-harsh, 1,024–4,096 sample latency modes | JL version is a functional superset; merge its DSP/parameters into Mango Parametric EQ 2 (port pending) |
| `lemon-reverb` | JL params add `duck`, `duck_amount`, tempo sync and mid/side (`params.rs` lines 166–201) | JL version is a functional superset; merge into Mango Reverb (port pending) |
| `lemon-soundfont` | See above: independent full SF2 engine, not a variant of the Rustysynth wrapper | Keep both |

## Shared implementation crates (not plugin entries)

- `ml-mix-core` (`reference`, `shaper`, `split`)
- `ml-performance-core` (`amp`, `time`, `vocal`)
- `ml-space-core` (`convolver`, `impulse`, `vocoder`)
- `ml-tools-core` (`deesser`, `meter`, `pitch`)
- `ml-utility-core` (`frequency`, `multidelay`, `tuner`, `riser`)

Build each once and export the wrappers above. Do not duplicate their DSP in
each wrapper crate.

## Mango-present names — canonical policy

All 56 Mango copies stay canonical. Forks differ mostly in UI/identity and
feature drift; identical-hash groups are collapsed above. The following names
have a materially larger implementation in a fork and must be diffed before
the M3 sign-off to see whether the fork is a functional superset (then port
the superset) or only a different UI/build (then keep Mango):

| Name | Larger fork copy | Note |
|---|---|---|
| `citrus` | lemon-local/upstream (11.0k LOC) | compare oscillator/mod matrix |
| `lemon-3x-osc` | lemon-local/upstream (4.8k LOC) | compare oscillator modes |
| `lemon-parametric-eq-2` | JL/Dorfhaus (5.1k LOC) | possible extra bands/graph |
| `lemon-reverb` | JL (2.7k LOC, 2 params) | different reverb model? |
| `lemon-sampler` | lemon-local/upstream (11.5–11.6k LOC) | possible sampler feature superset |
| `lemon-slicer` | lemon-local/upstream (3.6k LOC) | compare slice modes |
| `press` | lemon-local/upstream (2.9k LOC) | compare multiband controls |
| `pulp-filter` | lemon-local/upstream (3.5k LOC) | compare filter modes |
| `tesla` | lemon-local/upstream (13.7k LOC) | possible editor/analysis superset |

## Sign-off checklist

- [x] Every unique name has a decision.
- [x] Exact duplicates collapsed with hashes.
- [ ] Diff the nine flagged Mango variants and record superset/keep-Mango.
- [x] Ported: `lemon-soundfont` (22 tests), `lemon-drop` (29), `smith` (59), `lemon-chop` (19).
- [ ] Port the remaining 23 additions; add a smoke test and Mango editor to each.
- [x] Keep `lemon-soundfont` separate from `mango-soundfont` (different engines).
- [ ] Confirm ML core crates build once and wrappers link against them.

## LMMS and LYNX SHARE — integration decisions (2026-12-04)

The full classification is in `LMMS_LYNX_INTEGRATION.md`. Summary:

- **LMMS effects without a Mango equivalent** are nine separate plugins, one shared core and nine
  wrappers: stereo matrix, dispersion, frequency shifter, amplifier, bass booster, slew distortion,
  crossover EQ, multitap echo and a LOMM-inspired multiband up/down effect. These are original Rust
  implementations with native LMMS-style faceplates. LMMS derivatives are not merged; variety is
  the goal.
- **LMMS instruments with unique mechanics** are integrated as `mango-bitinvader`, `mango-lb302`,
  `mango-vibed`, `mango-organic`, `mango-nes`, `mango-gameboy`, `mango-sid`, `mango-stk-mallets`,
  `mango-monstro` and `mango-xpressive` (bounded expression synth).
- **Full LOMM** is a dedicated effect, `mango-lomm`: three-band upwards/downwards dynamics with
  look-ahead, feedback, mid/side, stereo link, auto time and crest release. The separate LMMS
  Multiband Up plugin keeps its simpler mode for quick use.
- **LMMS plugins already covered by Mango** are deliberately not duplicated: bitcrusher, delay,
  compressor/limiter, dual filter, EQ, flanger, granular pitch, kick, sampler/SF2, SlicerT,
  stereo enhancer, triple oscillator, wavetable, wave shaper, ZynAddSubFX, Sfxr.
- **LYNX SHARE is a DAW, not a plugin bundle.** Its native engine families are ported as original
  Mango engines, starting with `mango-lynx-fx`: Distructor-style three-band shaping, Echo Suite,
  Dynamics Suite and an algorithmic Reverb.
- **Remaining LMMS backlog**: none of the unique LMMS-native instruments/effects. Hosted formats
  (Carla/LADSPA/LV2/VST/GIG), MIDI/Hydrogen import/export and TapTempo are app-level or external-host
  scope, deliberately not separate built-in plugins.
- **Remaining LYNX backlog**: convolution with loaded IRs, the pitch/time family (Newtone, Gross
  Beat, Transporter), modulation family, Harmor-style resynthesis and the FL synth engines.

No LMMS or LYNX source code, artwork or presets are copied into these plugins; they are clean-room
behaviour ports. The AGPL-3.0-or-later combined-work policy is unchanged.

## LYNX SHARE triage — completed first pass (2026-12-04)

The full per-engine matrix is in `LYNX_PLUGIN_MATRIX.md`. Summary:

- **138 engine rows classified** (95 FL-native engines + 43 LYNX originals); the upstream 205
  built-in wrappers expand into these engine rows.
- **73 FL-native engines currently keep the Mango plugin** while the LYNX-first port is queued.
  LYNX's engine is the FL-faithful reference; where a LYNX engine and the Mango engine can merge
  without losing presets or workflow, they become one **Ultimate** plugin (`ULTIMATE_PLUGINS.md`).
  Until that merge lands, the Mango entry stays canonical so existing projects keep working.
- **13 FL-native gaps become separate Mango plugins**: Wave Traveller, Multiband Delay, Blood
  Overdrive, Spreader, Hardcore, Pitch Shifter, EQUO, Low Lifter, Transporter, Emphasizer, Squeeze,
  Effector, Convolver.
- **33 LYNX original effects become separate plugins** (Ridge Strip, Facet EQ, Apex Limiter, Crest
  Compressor, Hush De-esser, Echoform, Spiral Echo, Nebula, Halo, Timeprism, Chimefield, the
  channel strips, etc.).
- **6 LYNX synth engines are hosted/ported later**; 4 unbuilt FL-synth exports are skipped because
  Mango already covers the family.
- **Best ten to import first**: LYNX Tune, Facet EQ, Apex Limiter, Crest Compressor, Hush De-esser,
  Ridge Strip, Echoform, Spiral Echo, Nebula, Convolver.
- **Ultimate plugin series**: after the Tier 1 ports, the LYNX engine becomes the base and the
  complementary Mango/Lemon/ML/LMMS modes are merged where the rules pass (EQ, limiter, compressor,
  gate, de-esser, reverb, delay, vocal, channel, saturator, convolver, pitch). Plan and merge rules:
  `ULTIMATE_PLUGINS.md`.
- The optional LYNX plugin pack (44 exports: 11 VST3, 28 CLAP-only, 5 unbuilt) is AGPL-3.0 and may
  be used as an external bundle for Tier 3/4 evaluation. It is not a core dependency and is not
  redistributed in this repository.
