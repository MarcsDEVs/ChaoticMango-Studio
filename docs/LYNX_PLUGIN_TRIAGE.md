# LYNX SHARE Plugin Triage — Study

Date: 2026-12-04
Status: **first complete pass done** — see `LYNX_PLUGIN_MATRIX.md` for the per-engine decisions and
the import shortlist. Implementation of Tier 1/Tier 2 engines is queued; this document remains the
method and policy reference.
Catalog: <https://lynx-share.com/instruments-and-effects/>
Local references: `research/lynx-latest/docs/PLUGINS.md`, `PLUGINS-PACK.md`, `PLUGIN_EXPORT.md`,
`PLUGIN_FALLBACK.md`.

## Decision requested by the user

Study all LYNX SHARE built-ins and decide which ones to unify and which ones to import separately.
**All generator/synth plugins (`#g-synth`) are believed to need separate plugins.** Everything else
is open and must be decided from evidence: engine, functions, preset format and contents.

Policy remains: variety first. Two plugins are unified only when they are identical, or when they
share the same engine, the same functions **and** the same preset format/contents. Similar names or
similar oscillators are not enough.

## LYNX catalog shape (205 built-in wrappers, not 205 engines — 0.1.32)

The current source has 95 FL-native engine rows (36 generators + 59 effects), 43 LYNX original
engine rows, and a 44-entry plugin pack. The old "205" count includes every FL plugin wrapper,
controller, meter, routing module and visual tool. `LYNX_PLUGIN_MATRIX.md` classifies the engines;
tools and routing are app features.

| Group | Count | Notes |
|---|---|---|
| Instruments | 42 | 25 synths, 10 drums, 7 samplers/audio tools |
| Effects | 131 | EQ/filters 20, dynamics 27, reverb 14, delay 12, modulation 21, distortion 13, pitch/voice 11, stereo/utility 13 |
| Tools | 32 | controllers 16, meters/visuals 7, routing 9 |

LYNX's own plugin pack (39 engines) ships as CLAP, a short list as VST3, and LV2 on Linux. Each
plugin's state is a one-slot LYNX project; LYNX opens it and the plugin opens the same editor.
That matters for preset compatibility: a LYNX plugin preset is not automatically a Mango preset.

## Current rack note

The existing `mango-lynx-fx` is a four-family rack from the first integration (Distructor-style
shaping, Echo Suite, Dynamics Suite, Reverb). It is a temporary convenience, not a precedent for
merging LYNX plugins. This triage will decide whether to split it into separate entries under the
same engine/functions/presets rule.

## Generator/synth rule

All 25 `#g-synth` entries are separate by default:

`3x Osc`, `BeepMap`, `BooBass`, `FL Keys`, `FL Slayer`, `Fruity DX10`, `GMS`, `GMSynth (FLM)`,
`Harmless`, `Harmor`, `Kepler`, `Kepler Exo`, `MiniSynth`, `Morphine`, `Ogun`, `Plucked!`,
`Pocket SuperSaw`, `PoiZone`, `Sakura`, `Sawer`, `SimSynth`, `Synth`, `Sytrus`,
`Toxic Biohazard`, `Transistor Bass`.

Even where a Mango/Lemon/LMMS engine covers the same family (3x Osc, wavetable, FM, additive,
physical modelling), the LYNX engine is a separate musical instrument with its own controls and
presets. Do not merge them. The only future exception would be a measured case where the engine,
parameter map and preset files are literally the same; that is not expected for this set.

The 10 drums and 7 samplers are studied individually: `BassDrum`, `Clap`, `Drum Rack`, `Drumaxx`,
`Drumpad`, `FPC`, `Fruit Kick`, `Hat`, `Kick`, `Snare`; `Edison`, `Fruity Granulizer`,
`Fruity Scratcher`, `Fruity Slicer`, `LYNX Soundfont`, `Slicex`, `Wave Traveller`.

## Effect triage

### A. LYNX's own engines

`Facet EQ`, `Apex Limiter`, `Crest Compressor`, `Atrium`, `Echoform`, `LYNX Tune`, `LYNX Model`,
`Fourfold`, `Wavecoil`, `Duoloom`, `Prism Multiband`, `Sentry Gate`, `Glow Leveler`,
`Hush De-esser`, `Ridge Strip`, `Kiln Channel`, `Fret Channel`, `Shell Channel`, `Aether`,
`Ember Saturator`, `Epoch Verb`, `Foil Plate`, `Nebula`, `Halo`, `Horizon`, `Spiral Echo`,
`Lattice Mod`, `Orbit`, `Voice Shift`, `Gemini Doubler`, `Quell Denoiser`, `Strike Shaper`,
`Anvil Bus`, `Corrode`, `Soundboard`, `Platter`, `Timeprism`, `Chimefield`.

These are distinct LYNX engines, not copies of a Mango effect. Default decision: **separate plugin
entries**, even when the category overlaps (EQ, limiter, compressor, reverb, delay, saturation).
Only unify if a future audit proves the same engine and the same preset contents.

### B. LYNX's clean-room FL Studio natives

Examples: `3x Osc`, `Fruity Limiter`, `Fruity Compressor`, `Parametric EQ`, `Reeverb 2`,
`Fruity Delay 3`, `Maximus`, `Gross Beat`, `Fruity Love Philter`, `Soundgoodizer`,
`Fruity Multiband Compressor`, `Fruity Convolver`, `Sytrus`, `Harmor`, `Sawer`, `PoiZone`, etc.

These overlap the FL-native recreations already in Mango/Lemon. This is the **only** area where a
merge may be justified, and only if all of these are true:

1. both plugins target the same FL engine;
2. their parameter maps are equivalent (names, ranges, curves);
3. they read/write the same preset/state format (or one can be migrated losslessly);
4. the audible behaviour is the same within the project's null-test tolerance.

If any condition fails, keep both and record why. Do not unify merely because both are called
"Fruity Limiter".

Priority comparisons for the study:

- `Fruity Limiter` / `Fruity Compressor` vs Mango Limiter / OTTER / Press / Compressor.
- `Parametric EQ` vs Mango Parametric EQ.
- `Reeverb 2` / `Reeverb` vs Mango Reverb.
- `Fruity Delay 3` / `Fruity Delay 2` vs Mango Delay.
- `Maximus` vs Mango Multiband / LOMM.
- `Gross Beat` vs Mango Beat.
- `Fruity Love Philter` vs Pulp Filter / Mango Filter.
- `Soundgoodizer` vs Mango one-knob / master effects.
- `Fruity Convolver` vs a future convolution plugin.
- `Sytrus` / `Harmor` / `Sawer` / `PoiZone` vs Citrus / Smith / Mango Wavetable / Flex.

### C. LYNX originals inspired by third-party plugins

`Echoform`, `Apex Limiter`, `Crest Compressor`, `Prism Multiband`, `Sentry Gate`, `Facet EQ`,
`Hush De-esser`, `Ember Saturator`, `Epoch Verb`, `Atrium`, `Foil Plate`, `Nebula`, `Halo`,
`Horizon`, `Spiral Echo`, `Orbit`, `Lattice Mod`, `Glow Leveler`, `Gemini Doubler`,
`Quell Denoiser`, `Strike Shaper`, `Anvil Bus`, `Corrode`, `Soundboard`, `Platter`,
`Timeprism`, `Chimefield`, `LYNX Tune`, `Voice Shift`.

These are LYNX's own original engines; they are not the third-party products they are inspired by.
Default: **separate plugins**. They may share DSP primitives with Mango effects, but not preset
banks or plugin identity.

### D. Tools, controllers, meters, routing

- Controllers (`Control Surface`, `Dashboard`, `Envelope Controller`, `Formula Controller`,
  `Keyboard Controller`, `Peak Controller`, VFX processors, etc.) are mostly app-level control
  surfaces or note processors. Mango already has Control Surface, Dashboard, Peak/Formula
  Controller and several VFX-style processors. Study them as app features, not audio plugins.
- Meters/visuals (`Big Clock`, `Dance`, `HTML NoteBook`, `Video Player`, `Tuner`, `Visualizer`,
  `Wave Candy`) are UI/tool features; do not turn them into audio plugins unless they make sound.
- Routing (`Audio Effect Rack`, `Instrument Rack`, `MIDI Effect Rack`, `Patcher`, `Layer`,
  `MIDI Out`, `Fruity Send`, `Hardware Insert`) belongs in the host/engine. Mango already has
  several of these; compare features, not plugin entries.

## Import strategy per decision

For every LYNX plugin that stays separate, choose one of:

1. **Host the LYNX plugin pack** (CLAP/VST3/LV2) as an optional external plugin. Fastest, but adds
   a second binary bundle and depends on LYNX's release/ABI.
2. **Port the engine** to a Mango plugin with a native LYNX-style editor. Matches the current
   clean-room policy and keeps the core self-contained.
3. **Reimplement only the parts that fit an existing Mango engine**, sharing DSP primitives while
   keeping a separate plugin entry and preset browser.

The study must record, per plugin: engine source, parameter count, preset/state format, whether
the LYNX plugin pack can be hosted, and whether a port already exists in Mango/Lemon/LMMS/LYNX.

## Presets

- A LYNX plugin's state is a one-slot LYNX project. Before unifying anything, verify that the
  state can be migrated to the other plugin without losing parameters.
- LYNX's FL-native engines may read `.flp` channel state; Mango's FL recreations read their own
  state. A shared `.flp` fixture is the test.
- Do not convert a LYNX preset into another engine merely because the names match.

## Deliverable

`docs/LYNX_PLUGIN_MATRIX.md` — completed first pass. It contains one row per LYNX engine with:

| LYNX plugin | Category | Mango/Lemon/LMMS equivalent | Same engine? | Same functions? | Same presets? | Decision | Priority |
|---|---|---|---|---|---|---|---|

Decisions: `Keep Mango`, `Import separate`, `Shared DSP`, `Host pack`, `App feature`, `Skip`.
The matrix also sets the import order (Tier 1–4) and the shortlist of the ten best engines to
import first.

## Result summary

- **Keep Mango** for 73 FL-native engine rows already covered by a Mango plugin (plus 2 covered by
  the LYNX Tune/Apex Limiter import, 5 app features and 1 placeholder).
- **Import separate** for 33 LYNX original effects and 13 FL-native gaps (Wave Traveller,
  Multiband Delay, Blood Overdrive, Spreader, Hardcore, Pitch Shifter, EQUO, Low Lifter, Transporter,
  Emphasizer, Squeeze, Effector, Convolver).
- **Host / port later** for 6 LYNX synth/instrument engines; 4 unbuilt FL-synth exports are skipped
  because Mango already covers the family.
- **Host the AGPL pack** as an optional external CLAP/VST3 bundle for Tier 3/4 evaluation; the core
  stays offline and self-contained.
- **Top ten to import first**: LYNX Tune, Facet EQ, Apex Limiter, Crest Compressor, Hush De-esser,
  Ridge Strip, Echoform, Spiral Echo, Nebula, Convolver.

## Queue entry — completed

The original queue item in `docs/STATUS.md` is now marked done; the implementation backlog is split
into Tier 1 and Tier 2 engine ports.
