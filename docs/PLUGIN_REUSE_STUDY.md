# Plugin Reuse Study — Mango + Lemon + LYNX + ML + LMMS

Date: 2026-12-04

## Policy

**Variety first.** LMMS-derived plugins are integrations, not Mango reskins: each keeps its own
engine, controls and native-style UI, and is never merged with a similar Mango/Lemon/LYNX/ML plugin.

A merge is allowed when one of these is true:

1. the plugin is **identical** (same source tree or same descriptor and behaviour), or
2. it has the **same engine, the same functions and the same preset format/contents** as another
   plugin in the Mango + Lemon + LYNX + ML family, or
3. the engines are different but can be merged into one **Ultimate** plugin without losing any
   parameter, preset or workflow (the rules are in `ULTIMATE_PLUGINS.md`).

**LYNX-first rule (2026-12-04).** When a Mango/Lemon/ML plugin and a LYNX engine recreate the same
FL Studio native, LYNX is the reference because it is measured 1:1 against FL. Build the Ultimate
plugin on the LYNX engine and add the complementary Mango/Lemon/ML features as modes. If the merge
would lose presets or workflow, keep the entries separate and label the LYNX one as the
FL-faithful reference.

A shared name, a similar oscillator, or a similar effect type is **not** enough. Shared code should
move into infrastructure crates (sample loading, DSP primitives, preset browser, state
serialization, UI toolkit), while the user-facing plugin entries stay separate.

## Source inventory

| Source | Role in this project | Reuse value |
|---|---|---|
| Mango Studio (`mango-studio/`) | **Direct base** of Chaotic Mango; built-in plugins, app, UI kit | Canonical shell, `os_ui`, `os_plugkit`, preset manager, host integration |
| Lemon Studio (`research/lemon-*`, `research/jl-studio`, `research/ml-*`) | Upstream/local forks of the same plugin family | Engines, parameter sets, presets, exact duplicate source trees |
| LYNX SHARE (`research/lynx-latest`, `lynx-share/`) | Complete DAW with its own native engines | DSP ideas and effect families; no standalone plugin bundle to scan |
| ML Studio (`ml-studio/`) | Newer fork with additional plugins | Shared implementation crates (`ml-*-core`), utilities, newer UI/workflows |
| LMMS (`research/lmms/`) | C++/Qt DAW with native plugins and a large preset library | Native UI layouts, preset libraries, effect/instrument behaviour |
| Vital (`third_party/vital/`) | Wavetable synth engine | Engine + `.vital` patch compatibility |
| ZynAddSubFX (`third_party/zynaddsubfx/`) | Additive/subtractive/pad synth | Engine + `.xmz` patch compatibility |

## What can be reused without merging plugins

### 1. UI infrastructure

- `os_ui::Canvas` primitives, `os_plugkit::gui` windows and `os_plugkit::vals::Vals` are the common
  drawing and parameter-gesture layer. Native LMMS/Vital/Zyn layouts are drawn with the same kit.
- A native layout should be local to each plugin. Shared helpers are acceptable only for generic
  widgets (knob, LED, LCD, tab strip); they must not force two plugins into one visual identity.
- Preset browser, search field, parameter table and keyboard widgets can be shared.

### 2. Audio infrastructure

- `os-engine` sample loading/decoding, `os-dsp` transients/filters/dynamics, MIDI and state helpers.
- SF2 decoding, resampling and sample-rate conversion are shared by every SoundFont/sampler plugin.
- No whole plugin engine is wrapped by another plugin. Each plugin keeps its own voice model and
  parameter mapping.

### 3. Preset data

Preset compatibility belongs to the **engine**, not to the plugin entry:

| Engine / format | Compatible plugins | Action |
|---|---|---|
| Vital state / `.vital` | built-in Vital, upstream Vital VST3 | Share a preset importer/browser; keep separate plugin entries |
| ZynAddSubFX `.xmz` | Mango Zyn, any future Zyn wrapper | Share `.xmz` import/export; keep Mango Zyn's own UI |
| SoundFont `.sf2` | Mango Font, Lemon SoundFont, LMMS Sf2Player | Share the SF2 loader; each player keeps its own presets/workflow |
| LMMS `.xpf` | BitInvader, Vibed, Organic, Monstro, Xpressive, ... | Import per plugin; do not convert one plugin's presets into another's |
| Lemon/ML project presets | matching Lemon/ML plugin family | Reuse only when the engine and parameter map are identical |

### 4. Test and analysis assets

- Null tests, render fixtures and parameter round-trip tests can be shared across plugin families.
- Preset files can serve as regression fixtures even when the plugins remain separate.

## Exact-duplicate candidates (the only safe merge category)

`docs/PLUGIN_MATRIX.md` records byte-identical source trees. These are the only candidates for an
identical-plugin merge:

- `citrus` — lemon-local, lemon-ml-local
- `lemon-3x-osc` — lemon-local, lemon-ml-local
- `lemon-balance` — lemon-local, lemon-ml-local (and a second identical group: mango,
  ml-mrphipps, lemon-ml-phoenix)
- `lemon-chorus` — lemon-local, lemon-ml-local (and mango, ml-mrphipps, lemon-ml-phoenix)
- `lemon-delay`, `lemon-drop`, `lemon-drum-sampler`, `lemon-fast-distortion`, `lemon-filter`,
  `lemon-flanger`, `lemon-formula-controller`, `lemon-hall`, `lemon-limiter`,
  `lemon-parametric-eq-2`, `lemon-peak-controller`, `lemon-phaser`, `lemon-reverb`,
  `lemon-sampler`, `lemon-slicer`, `lemon-small-fx`, `lemon-soft-clipper`,
  `lemon-stereo-enhancer`, `lemon-stereo-shaper`, `lemon-transient-processor`, `lemon-vocoder`,
  `press`, `pulp-filter`, `smith`, `tesla`

Two groups with the same name but different hashes are **not** identical and must not be merged
just because the names match. Example: the Mango/ML/Phoenix `lemon-balance` group differs from the
Lemon-local group. Keep both if both are exposed.

## Same function, different character — do not merge

These are deliberately separate for variety:

| Family | Separate plugins | Why |
|---|---|---|
| Wavetable / additive | Vital, Mango Wavetable, Mango Flex, Smith, Citrus, Monstro | Different engines, parameter maps and presets |
| Analogue / subtractive | Mango Trio, Mango Bass, LB302, Mango Acid, Mango Mini, Mango DX | Different oscillator/filter models and workflows |
| Physical / modal | Vibed, Mango Stk Mallets, Mango Pluck | Different excitation/resonator models |
| Chip | Mango NES, Mango Game Boy, Mango SID | Three separate chip plugins; do not merge with one another or with another chip synth |
| Samplers | Mango Sampler, DirectWave, Mango Font, Lemon SoundFont, Slicer, Slicex, Chop, Amen | Different slicing, mapping and performance workflows |
| Effects | Mango EQ/Reverb/Delay/Chorus/Phaser/Flanger/Compressor/Limiter/Filter/Distortion, the split LMMS effects, LYNX FX, LOMM | Different curves, topologies and musical intent |
| LMMS derivatives | BitInvader, LB302, Vibed, Organic, NES, Game Boy, SID, Stk Mallets, Monstro, Xpressive, and the split LMMS effects | Native integrations; keep their own UI and presets |

## Reuse from native plugins of other DAWs

### LMMS

- Native UI layouts are documented in each `plugins/<name>/<name>.cpp` view constructor. They are
  the reference for the native-style editors (graph/knob/LED placement, compact fixed-size panels).
- `research/lmms/data/presets/` contains per-plugin preset libraries: BitInvader 14, Vibed 2,
  Organic 10, Monstro 4, Xpressive 22, plus ZynAddSubFX, TripleOscillator, Watsyn, Kicker, SID,
  Nescaline, OpulenZ and AudioFileProcessor. These are candidates for import per plugin, not for
  merging plugins.
- LMMS effects provide parameter ideas (Dispersion, FrequencyShifter, StereoMatrix, MultitapEcho,
  CrossoverEQ, SlewDistortion); the split Mango LMMS effects reimplement them in Rust.

### LYNX SHARE

- Native effect families (Distructor, Echo Suite, Dynamics Suite, Convolver, Reverb) and synth
  engines are ported/reimplemented as separate Mango engines.
- LYNX is a DAW, not a plugin bundle: there is no binary plugin set to scan or host.
- Reuse the behaviour and parameter intent; do not merge LYNX effects with a similar Mango effect
  unless the engine and presets are actually shared.

### ML Studio / JL / Lemon

- The matrix already identifies exact duplicate source trees and shared `ml-*-core` crates.
- Build shared cores once and link the wrappers; this is code reuse, not plugin merging.
- Newer forks may contain a superset of a plugin (for example EQ dynamics, reverb ducking/mid-side).
  Port the extra features into the canonical plugin when it preserves the preset format; otherwise
  keep a separate plugin.

## Preset strategy

1. Keep one preset browser per plugin, keyed by the plugin's engine and parameter schema.
2. Import foreign presets only when the engine/state format matches; otherwise provide a converter
   or a separate "legacy" plugin.
3. Never silently load one plugin's preset into another engine; parameter-name collisions do not
   imply semantic equality.
4. Store preset provenance (source, plugin, engine, format) so a library can hold LMMS `.xpf`,
   Zyn `.xmz`, Vital `.vital`, SF2 and Mango presets without ambiguity.

## NES/Famicom sources

NES-VST 1.2 is a proprietary Windows VST2 DLL (native reimplementation required); Magical8bitPlug2 is GPL-3.0 JUCE source and can be hosted as-is. The queued plan is in `NES_SYNTH_INTEGRATION.md`; both stay separate from Mango NES/Game Boy/SID.

## LYNX plugin triage

The separate-vs-unified decision for LYNX SHARE's built-ins is **done**: see `LYNX_PLUGIN_MATRIX.md`
(138 engine rows). LYNX originals stay separate; FL-native engines already covered by a Mango plugin
stay canonical because the engine, functions and preset format differ. The method is in
`LYNX_PLUGIN_TRIAGE.md`. The AGPL-3.0 LYNX plugin pack is the optional external path for Tier 3/4
auditioning; it is not a core dependency.

## Project compatibility

LYNX SHARE also opens `.lynx`, `.flp`, `.als`, `.dawproject`, `.flm`, `.band`, `.blx`, tracker modules and MIDI. Reusing that opening behaviour is a separate queued task; see `LYNX_PROJECT_COMPAT.md`.

## Next steps

- Finish native-style UIs for the integrated LMMS instruments/effects.
- Add a per-plugin LMMS preset importer where the parameter map matches.
- Keep the plugin matrix current; mark every exact-duplicate group and every distinct variant.
- Move repeated DSP/sample/preset code into shared crates, never into a combined plugin entry.


---

## Frankenstein Architecture Note

This project is a "Frankenstein" DAW — a deliberate fusion of multiple independent clean-room
reimplementations of FL Studio's ecosystem. The goal is *variety* and *faithful recreation*, not
deduplication. Each plugin keeps its own engine character, parameter map, and preset library.
We merge only truly identical plugins (same source tree). Shared infrastructure (sample loading,
DSP primitives, preset browser, state serialization, UI toolkit) is reused; different mechanics
stay separate.

