# Ultimate Plugins — LYNX-first Merge Strategy

Date: 2026-12-04
Status: **policy + merge plan**; implementation follows the LYNX Tier 1 imports.

## Why this exists

The user's direction for Chaotic Mango Studio:

- **Prefer LYNX SHARE engines** when a plugin recreates the same FL Studio native. LYNX was built
  to be 1:1 with FL and measures itself against the original; the Lemon/Mango recreations are
  older and less faithful.
- **If two engines are different but can be merged**, merge them into one **Ultimate** plugin
  instead of shipping two competing entries.
- **If they cannot be merged** without losing presets, workflow or identity, keep both separate.
- The result should feel like one DAW assembled from the best of LYNX, Mango, Lemon, LMMS, ML and
  JL — not a folder of duplicate plugins.

This does **not** discard the variety rule. It changes the default for *the same FL target*:
one canonical Ultimate plugin per target where a merge is safe; genuine different mechanics stay
separate.

## Merge rules

A merge into an Ultimate plugin is allowed only when all of these hold:

1. **Same FL target** (or the same musical role, for LYNX originals).
2. **Compatible parameter domain**: every source parameter can be represented, even if under a
   new name; no control is silently dropped.
3. **State migration is lossless or explicitly versioned**: an old Mango/Lemon/ML preset loads into
   the matching mode and writes back without losing values. If not, the old plugin stays installed
   as a legacy entry and the Ultimate plugin imports its state on demand.
4. **The audio path remains real-time safe**: no allocation, locks or syscalls in the callback.
5. **The UI has one coherent shell** with a mode/tab per engine; the engine character is preserved,
   not averaged.
6. **Provenance stays visible**: each mode names its source (LYNX / Mango / Lemon / LMMS / ML / JL)
   in the About/preset metadata, and the combined work stays AGPL-3.0-or-later with upstream GPL
   notices.

If a condition fails, the decision is **separate plugins**, documented in
`PLUGIN_REUSE_STUDY.md`.

## Ultimate plugin candidates

| Ultimate plugin | Base engine (preferred) | Merged modes / features | Sources | Status |
|---|---|---|---|---|
| **Ultimate EQ** | LYNX Facet EQ | 8-band dynamic/linear-phase LYNX engine + Mango 7-band UI/presets + JL dynamic/spectral bands | LYNX, Mango, JL | planned after Facet EQ port |
| **Ultimate Limiter** | LYNX Apex Limiter | True-peak mastering + Mango Limiter utility/gate + Emphasis modes | LYNX, Mango | planned after Apex port |
| **Ultimate Compressor** | LYNX Crest Compressor | Style compressor + Mango OTTER 3-band + LOMM up/down + Press maximizer modes | LYNX, Mango, LMMS | planned after Crest port |
| **Ultimate Gate** | LYNX Sentry Gate | Style gate/expander + Mango Limiter gate | LYNX, Mango | planned |
| **Ultimate De-esser** | LYNX Hush De-esser | Split/wideband + ML de-esser mode | LYNX, ML | planned |
| **Ultimate Reverb** | LYNX Epoch Verb | Epoch/Atrium/Foil/Nebula/Halo/Horizon modes + Mango plate + Lemon Hall | LYNX, Mango, ML/Lemon | planned |
| **Ultimate Delay** | LYNX Echoform | Echoform/Spiral Echo/Lattice modes + Mango Delay + LMMS Multitap Echo | LYNX, Mango, LMMS | planned |
| **Ultimate Vocal** | LYNX Tune | Pitch correction + ML vocal-tune + Pitcher mode | LYNX, ML | planned after Tune port |
| **Ultimate Channel** | LYNX Ridge Strip | Ridge/Kiln/Fret/Shell modes + Mango EQ/comp/gate blocks | LYNX, Mango | planned |
| **Ultimate Saturator** | LYNX Ember Saturator | Multiband tube/tape/transistor/fuzz + Mango Fast Distortion/Crusher + ML waveshaper modes | LYNX, Mango, ML | planned |
| **Ultimate Convolver** | LYNX Convolver | IR convolution + ML convolver mode | LYNX, ML | planned |
| **Ultimate Pitch** | LYNX Pitch Shifter | FL-faithful pitch + ML pitch mode | LYNX, ML | planned |
| **Ultimate Transient** | LYNX Strike Shaper | Transient designer + Mango Transient Processor mode | LYNX, Mango | low priority |
| **Ultimate Multiband** | LYNX Prism Multiband | 4-band dynamics + Mango OTTER/LOMM modes | LYNX, Mango, LMMS | low priority |

## What stays separate

These are genuinely different instruments/mechanics and are not merged even under the new policy:

- Wavetable/additive synths: Mango Wavetable/Flex/Monstro, Citrus, Smith, LYNX Wavecoil, Vital.
- Analogue/subtractive synths: Trio, Bass, LB302, Acid, Mini, DX.
- Physical models: Vibed, Stk Mallets, Mango Pluck, LYNX Model.
- Chip synths: Mango NES, Game Boy, SID.
- Samplers: Mango Sampler, DirectWave, Font, Lemon SoundFont, Slicer, Slicex, Chop, Amen.
- Effects with different musical intent where a mode switch would confuse the workflow (e.g.
  Bitcrusher vs Slew Distortion vs Blood Overdrive).

## Implementation order

1. Finish the **LYNX Tier 1 imports** (`LYNX_PLUGIN_MATRIX.md`): Tune, Facet EQ, Apex, Crest,
   Hush, Ridge, Echoform, Spiral Echo, Nebula, Convolver.
2. Build the first **Ultimate** plugin on top of a Tier 1 port: **Ultimate EQ** (Facet + Mango EQ +
   JL dynamics) or **Ultimate Vocal** (LYNX Tune + ML vocal tune).
3. Add a **mode framework** shared by Ultimate plugins: one parameter namespace per mode, preset
   metadata with provenance, state migration from the legacy entry.
4. Port Tier 2 engines and fold them into the matching Ultimate plugin where the rules pass.
5. Keep `PLUGIN_DECISIONS.md`, `IMPORT_BACKLOG.md` and `PLUGIN_REUSE_STUDY.md` in sync.

## Non-negotiable

- No upstream code, presets, artwork or audio is copied. LYNX is AGPL-3.0 and may be used as an
  optional external pack for auditioning; ports are original Rust implementations.
- The combined work stays **AGPL-3.0-or-later**; upstream Mango/Lemon code stays **GPL-3.0-or-later**
  with its copyright lines and SPDX identifiers.
- Mango Studio (apikun, Artig3nce and contributors) is the direct base and is credited everywhere.
