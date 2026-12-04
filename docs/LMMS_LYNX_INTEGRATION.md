# LMMS and LYNX SHARE plugin integration — Clean-Room Ports for the Frankenstein DAW

Date: 2026-12-04 (updated)

This document describes the clean-room integration of LMMS and LYNX SHARE plugins into **Chaotic
Mango Studio** — a "Frankenstein" DAW built by fusing multiple independent clean-room
reimplementations of FL Studio's ecosystem.

## What these projects are (source of inspiration, not code)

**LMMS** (`research/lmms`) is a C++/Qt DAW with 60 plugin directories. Some are LMMS-native
instruments/effects; others are hosts for Carla, LADSPA, LV2, VST, SoundFont, ZynAddSubFX and tools.
LMMS-native plugin DSP is coupled to LMMS's `Plugin`/`Effect`/`Instrument`, `Model` and `ValueBuffer`
classes and to Qt.

**LYNX SHARE** (`research/lynx-latest`) is not a plugin collection; it is a complete C++20/JUCE DAW
with its own FL-style native engines under `src/core` (`Effects.cpp`, `FlSynths.cpp`,
`DynamicsSuite.cpp`, `EchoSuite.cpp`, `ConvolverFx.cpp`, `DistructorFx.cpp`, etc.) plus
`Instruments.cpp`/`FlSynths.cpp`. Its license is AGPL-3.0.

Neither project ships a set of standalone Linux VST3/CLAP plugins that can simply be scanned.
Integrating them therefore means **clean-room reimplementation** of engines/effects in Rust —
behaviour studied, DSP rewritten from scratch, UIs drawn from scratch using `os_ui`. No C++ code,
artwork, presets, or binaries are copied.

## LMMS classification

| LMMS plugin | Mango equivalent? | Decision |
|---|---|---|
| Amplifier | Balance / utility | **Ported as a separate plugin** |
| AudioFileProcessor | Mango Sampler / DirectWave | Skip duplicate |
| BassBooster | none exact | **Ported as a separate plugin** |
| Bitcrush | Mango Crusher | Skip duplicate |
| BitInvader | none | **Ported as Mango BitInvader** |
| Compressor | Mango Limiter/OTTER | Skip duplicate |
| CrossoverEQ | none | **Ported as a separate plugin** (3-band mode) |
| Delay | Mango Delay | Skip duplicate |
| Dispersion | none | **Ported as a separate plugin** |
| DualFilter | Mango Filter | Skip duplicate |
| DynamicsProcessor | Mango Limiter/Press | Skip duplicate |
| Eq | Mango Parametric EQ | Skip duplicate |
| Flanger | Mango Flanger | Skip duplicate |
| FreeBoy | none | **Ported as Mango Game Boy** (separate plugin) |
| FrequencyShifter | none | **Ported as a separate plugin** (SSB/Hilbert mode) |
| GranularPitchShifter | Mango Granulizer | Skip duplicate |
| Kicker | Mango Kick | Skip duplicate |
| Lb302 | Mango Bass (different engine) | **Ported as Mango LB302** |
| LOMM | Mango LYNX FX Dynamics (partial) | **Ported as Mango LOMM** (full 3-band up/down, look-ahead, feedback, mid/side) |
| Monstro | Mango Wavetable/Trio (different engine) | **Ported as Mango Monstro** |
| MultitapEcho | none exact | **Ported as a separate plugin** |
| Nes | none | **Ported as Mango NES** (separate plugin) |
| OpulenZ | Mango DX / Citrus | Skip duplicate (FM family) |
| Organic | none | **Ported as Mango Organic** |
| Patman | Mango Sampler family | Skip duplicate |
| PeakControllerEffect | Mango Peak Controller | Skip duplicate |
| ReverbSC | Mango Reverb | Skip duplicate |
| Sf2Player | Mango Font / Lemon SoundFont | Skip duplicate |
| Sfxr | Mango Sfxr | Skip duplicate |
| Sid | none | **Ported as Mango SID** (separate plugin) |
| SlewDistortion | Mango Fast Distortion (different curve) | **Ported as a separate plugin** |
| SlicerT | Mango Slicer/Slicex/Chop | Skip duplicate |
| StereoEnhancer | Mango Stereo Enhancer | Skip duplicate |
| StereoMatrix | none | **Ported as a separate plugin** |
| Stk | Mango Vibed (partial) | **Ported as Mango Stk Mallets** (modal bar, tubular bell, banded waveguide) |
| TripleOscillator | Mango Trio | Skip duplicate |
| Vibed | none | **Ported as Mango Vibed** |
| Watsyn | Mango Wavetable / Lemon Wave | Skip duplicate |
| WaveShaper | Mango Crusher | Skip duplicate |
| Xpressive | none | **Ported as Mango Xpressive** (bounded expression synth) |
| ZynAddSubFX | Mango Zyn | Skip duplicate |
| Carla/LADSPA/LV2/VST hosts | external plugin hosts | Out of scope for built-ins; Mango already hosts VST3/CLAP |

**The nine LMMS effects are separate plugins**, each with its own package and standalone
CLAP/VST3 wrapper:

1. `mango-lmms-stereo-matrix` — Stereo Matrix
2. `mango-lmms-dispersion` — Dispersion
3. `mango-lmms-frequency-shifter` — Frequency Shifter (Hilbert/SSB)
4. `mango-lmms-amplifier` — Amplifier
5. `mango-lmms-bass-booster` — Bass Booster
6. `mango-lmms-slew-distortion` — Slew Distortion
7. `mango-lmms-crossover-eq` — Crossover EQ
8. `mango-lmms-multitap-echo` — Multitap Echo
9. `mango-lmms-multiband-up` — Multiband Up (LOMM-inspired three-band upward/downward dynamics)

The shared DSP lives in `plugins/mango-lmms-fx`; it is a core crate, not a user-facing rack.

It is linked into the app as a built-in effect and into `tools/bundle-plugins`. It has a native Mango
editor (mode buttons and eight controls) and no copied LMMS code or assets; tests cover finite output
in every mode and the stereo matrix swap. The full LOMM feature set is a separate dedicated plugin,
`mango-lomm`, not a tenth rack mode.

The LMMS **instruments** integrated so far are original Rust implementations:

- `plugins/mango-bitinvader` — wavetable synth with sine/triangle/saw/square/noise tables, length,
  interpolation, normalize and a native waveform editor.
- `plugins/mango-lb302` — monophonic 303-style bass with saw/square/triangle/sine/noise, slide,
  accent, cutoff, resonance, envelope mod/decay, distortion and a three-pole ladder filter.
- `plugins/mango-vibed` — plucked-string physical model with pick/pickup positions, damping,
  detune, brightness, release, vibrato and a live string drawing.
- `plugins/mango-organic` — eight-drawbar additive organ (harmonics 1–8) with five waveforms,
  attack, release, detune and per-partial movement.
- `plugins/mango-nes`, `plugins/mango-gameboy`, `plugins/mango-sid` — three separate chiptune
  instruments (the old grouped `mango-chip` is now their shared core), with pulse/triangle/noise
  channels, duty, arpeggio, vibrato and decay.
- `plugins/mango-stk-mallets` — 14 presets across modal-bar, tubular-bell and banded-waveguide
  engines, with spread, randomness, per-note delay lines and preset-specific controls.
- `plugins/mango-monstro` — three-oscillator semi-modular synth with 15 waveforms, hard/reverse
  sync, sub oscillator, o2→o3 Mix/AM/FM/PM, two envelopes, two LFOs, a 44-slot modulation matrix
  and an integrator.
- `plugins/mango-xpressive` — expression synth with three wave-table expressions, two output
  expressions, A1–A3 macros, panning, release transition, `integrate()`, `last()`, random vectors
  and a bounded postfix parser (no ExprTk).

All are behaviour ports: no LMMS code, artwork or presets are copied. Default expressions are
original, not LMMS preset expressions. Also integrated: `plugins/mango-lomm` — full three-band
upwards/downwards dynamics with look-ahead, feedback, mid/side, stereo link, auto time, crest
release, knee/range/balance/mix and a native three-page editor.

## LYNX SHARE classification

LYNX's native engines are grouped by product family, not by one plugin per file:

- **Dynamics**: compressor, multiband, gate, limiter, Apex Limiter, Fruity Dynamics, Maximus-like.
- **EQ/filters**: parametric EQ, Facet EQ, Equo, Fruity Filters, Love Philter, Biquad.
- **Delay/echo/modulation**: Fruity Delay, Delay Bank, Multiband Delay, EchoSuite (Echoform, Spiral
  Echo, Orbit, LatticeMod), chorus family, phaser family, Flangus/Fast Dist.
- **Distortion/colour**: Distructor, Hardcore, Fruity Shapers, Fast Dist, bit/decimation effects.
- **Space/convolution**: Convolver, Reeverb2, LuxeVerb, Effector, LynxVerbs.
- **Pitch/time**: Pitch Shifter, Vocodex/Fruity Vocoder, Newtone, GrossBeat, Transporter.
- **Utility/analysis**: Edison, Stereo, Frequency Splitter, Visual FX, Scratcher, Transmitter,
  XY Controller, Control Surface, Hardware Insert.
- **Instruments**: `FlSynths.cpp`, `Instruments.cpp`, `DrumSynthLive`, `FpcInstrument`,
  `HarmorResynth`, `MiniSynth`, `FmSynth`, etc.

Many are FL Studio-inspired engines whose Mango equivalents already exist (Delay, Reverb, Filter,
Chorus, Phaser, Limiter, Parametric EQ, Vocoder, Gross Beat, etc.). The genuinely missing families
are the large ones: Convolver, Distructor, EchoSuite, Maximus/Dynamics Suite, Harmor-style
resynthesis, Newtone and the FL synths. Porting these from LYNX's JUCE-coupled C++ is a
multi-stage extraction; it cannot be done by copying the DAW's plugin directory.

### Mango LYNX FX

`plugins/mango-lynx-fx` is the first LYNX-derived rack. It contains original Rust engines, not LYNX
code, for four families:

1. **Distructor** — three-band waveshaping with drive, tone, bias, low/mid/high gain and three
   shaping curves.
2. **Echo Suite** — four-tap modulated echo with feedback, tone, stereo spread, modulation and taps.
3. **Dynamics Suite** — three-band compressor with threshold, ratio, attack, release, makeup and mix.
4. **Reverb** — algorithmic comb/allpass reverb with size, decay, damping, width, pre-delay,
   modulation and mix.

It is linked as a built-in effect with a native editor and bundle entry. This is an engine-family
port, not a claim that every LYNX effect or synth is already covered.

## Integration order

1. **LMMS effects** — done: nine separate plugins (see above) with native LMMS-style faceplates.
2. **LMMS instruments and dynamics** — done for BitInvader, Lb302, Vibed, Organic, the
   Nes/Sid/FreeBoy family (`mango-nes`, `mango-gameboy`, `mango-sid`), Stk/Mallets, Monstro,
   Xpressive and full LOMM. The unique
   LMMS-native instrument/effect set is covered; hosted formats and import tools remain out of scope.
3. **LYNX effect families** — first rack done (`mango-lynx-fx`: Distructor, Echo Suite, Dynamics
   Suite, Reverb); remaining: convolution with loaded IRs, pitch/time, modulation, and the FL synths.
4. **UI/state** — every port above has a native standard-layout editor (LMMS/LYNX style) and parameter automation.
5. **Deduplication** — LMMS/LYNX effects already covered by Mango plugins are deliberately skipped.

The integrated set covers LMMS's *unique* native instruments and effects. LYNX remains an
engine-family effort: the first rack is done, while convolution, pitch/time, modulation and the FL
synth engines stay in the backlog.
