# Native Plugin UI Policy — Frankenstein Architecture

**Frankenstein Architecture Note**: This project is a "Frankenstein" DAW — a deliberate fusion of
multiple independent clean-room reimplementations of FL Studio's ecosystem. Each plugin uses
its own standard layout, faithful to its upstream source. We do not impose a unified "Mango"
visual identity on top of recreated plugins.

Date: 2026-12-04

## Rule

Each plugin uses **its own standard layout**. We do not put a generic Mango header on top of a
recreation and call it a UI. The native layout is drawn with the shared `os_ui`/`os_plugkit`
toolkit, but the page structure, control grouping, labels and visual identity follow the source
plugin.

- Vital: Vital's dark/cyan wavetable layout, oscillator/filter/envelope/LFO/effect/modulation pages.
- Mango Zyn: ZynAddSubFX's master/kit/ADsynth/SSynth/PADsynth/effects structure, with a 16-part
  selector and the full parameter browser as an "All" page.
- LMMS derivatives: the native LMMS control arrangement and LMMS visual language (dark metal,
  inset displays, amber knobs, LED toggles). No LMMS artwork or source is copied; the drawing is an
  original Rust recreation.
- Mango Amen: its own break-slicer layout (waveform + slice map, performance macros, 32-step
  sequencer with a step inspector).

## LMMS derivatives are integrations, not Mango variants

The LMMS-derived plugins stay separate and keep their own character. They are not merged with one
another, and they are not merged with a similar Mango/Lemon/LYNX/ML plugin. Variety is the goal.

A merge is allowed only for an identical plugin, or one with the same engine, functions **and**
preset format/contents. See `PLUGIN_REUSE_STUDY.md`.

## Status

| Plugin | Native reference | UI status |
|---|---|---|
| Mango Spectral | Real Vital VST3 editor | Built from the GPLv3 Vital source, renamed Mango Spectral; real skin/UI kept |
| Mango Zyn | ZynAddSubFX | Standard-layout recreation: Master/Kit/ADDSYNTH/SUBSYNTH/PADSYNTH/EFFECTS/All, 16 parts |
| Mango Amen | AMENBREAK / The Amen workflow | Own layout: waveform/slice map, macros, sequencer, step inspector |
| Mango BitInvader | LMMS BitInvader | Native layout done |
| Mango LB302 | LMMS LB302 | Native layout done |
| Mango Vibed | LMMS Vibed | Native layout done |
| Mango Organic | LMMS Organic | Native layout done |
| Mango NES | LMMS Nes | Split into its own plugin; native-style channel strip |
| Mango Game Boy | LMMS FreeBoy | Split into its own plugin; native-style channel strip |
| Mango SID | LMMS Sid | Split into its own plugin; native-style channel strip |
| Mango Stk Mallets | LMMS Stk | Native layout done |
| Mango Monstro | LMMS Monstro | Native layout done |
| Mango Xpressive | LMMS Xpressive | Native layout done |
| Mango Stereo Matrix, Dispersion, Frequency Shifter, Amplifier, Bass Booster, Slew Distortion, Crossover EQ, Multitap Echo, Multiband Up | LMMS effects | Nine separate plugins, each with a fixed-mode LMMS-style faceplate |
| Mango LYNX FX | LYNX effect families | Native LYNX-style rack done |

## Shared infrastructure, not shared identity

- `os_ui::Canvas` drawing, `os_plugkit::gui` windows and `os_plugkit::vals::Vals` gestures are common.
- Generic widgets (knob, LED, LCD, tab strip, search box) may be shared.
- Plugin-specific colors, control placement, section names and signal-flow order stay local.
- Preset browsers are per plugin even when two plugins can read the same file format.
