# Cross-DAW Import Backlog

Date: 2026-12-04
Status: **active queue** — consolidated across Lemon Studio, ML Studio, JL Studio, LMMS and LYNX SHARE.

## Purpose

The project studies several independent clean-room FL Studio ecosystems. Each has plugins the
others do not. This file is the single queue for **what to import next**, so the same gap is not
ported twice by accident and the next plugin is always obvious.

Policy: variety first. When two upstreams fill the same gap, the better engine is imported first;
the other stays queued as a separate plugin for variety, never merged. A shared engine, a similar
name or a similar effect category is not a reason to merge. See `PLUGIN_REUSE_STUDY.md`.

## Already imported (do not re-queue)

| Source | Imported |
|---|---|
| Lemon / Mango | Base DAW, 38 instruments, 27 effects, FLP parser, audio engine, UI kit, plugin host |
| LMMS | BitInvader, LB302, Vibed, Organic, NES, Game Boy, SID, Stk Mallets, Monstro, Xpressive + 9 effects + LOMM |
| LYNX SHARE | `mango-lynx-fx` (Distructor, Echo Suite, Dynamics Suite, Reverb) — first rack only |
| Lemon forks | SoundFont, Drop, Smith, Chop |
| ZynAddSubFX | Mango Zyn (engine + native editor) |
| Vital | Mango Spectral (real VST3) |
| AMENBREAK | Mango Amen |

## Tier 1 — next ten (largest gaps, strongest engines)

| # | Plugin | Source | Why first | Port note |
|---:|---|---|---|---|
| 1 | **LYNX Tune** | LYNX | Only real-time vocal pitch correction in the study; no Mango equivalent | YIN + TD-PSOLA, MIDI target notes, live pitch graph |
| 2 | **Facet EQ** | LYNX | Mastering 8-band dynamic EQ with zero/natural/linear phase; Mango EQ is static 7-band | Per-band dynamics, spectrum analyser, PDC latency |
| 3 | **Apex Limiter** | LYNX | True-peak mastering limiter with styles; Mango Limiter is utility-grade | Look-ahead, true-peak, two-stage release |
| 4 | **Crest Compressor** | LYNX | 11-style compressor with sidechain EQ, character, oversampling | Styles, 3-band sidechain EQ, GR graph |
| 5 | **Hush De-esser** | LYNX | No de-esser in Mango | Split/wideband, detector filters, listen |
| 6 | **Ridge Strip** | LYNX | Console channel strip; Mango has only separate blocks | HP/LP, 4-band EQ, comp, gate, order, trims |
| 7 | **Echoform** | LYNX | 12 echo characters, 5 stereo styles; Mango Delay is one model | Tape/BBD/analog/digital/shifter/pitch/reverse |
| 8 | **Spiral Echo** | LYNX | Frequency-shifting echo; unique | Hilbert shifter inside the feedback loop |
| 9 | **Nebula** | LYNX | Delay-reverb networks; unique ambient tool | 22 shapes, free/tempo delay, feedback |
| 10 | **Convolver** | LYNX | IR convolution; Mango has no convolution reverb | IR loader, FFT convolution, zero-latency fallback |

The same ten are listed in `LYNX_PLUGIN_MATRIX.md`; this table is the cross-DAW queue.

## Tier 2 — high value, after Tier 1

| Plugin | Source | Why | Competing source |
|---|---|---|---|
| Halo (shimmer) | LYNX | Shimmer reverb; no Mango equivalent | — |
| Transporter | LYNX | Transient looper; no Mango equivalent | — |
| Hardcore | LYNX | Guitar FX rack; no Mango equivalent | ml-amp (amp only) |
| Pitch Shifter | LYNX | No Mango pitch-shift effect | ml-pitch-shift |
| Timeprism | LYNX | Spectral freeze/delay; unique | — |
| Sentry Gate | LYNX | Dedicated gate/expander with styles | ml-de-esser? no; Mango Limiter gate is basic |
| Aether | LYNX | Air EQ + exciter; no Mango equivalent | — |
| Ember Saturator | LYNX | Multiband saturation; Mango distorts are single-band | ml-waveshaper |
| Glow Leveler | LYNX | Optical leveler; no Mango equivalent | — |
| Multiband Delay | LYNX | Multiband delay; Mango Delay is single-band | ml-multiband-delay |
| Lemon Hall | ML/Lemon | Early reflections + modulated FDN tail | LYNX Epoch Verb / Atrium |
| Lemon Tape | ML | Tape saturation/transport character | LYNX Ember |
| Lemon Wave | JL/ML | Two-osc morphing wavetable + mod matrix | LYNX Wavecoil |
| ml-amp | ML | Dedicated amp sim | LYNX Fret Channel / Hardcore |
| ml-riser | ML | Riser effect; no Mango equivalent | — |
| ml-drums | JL | Sample drum machine (Autokit adaptation) | Mango Drums / ModuleDrum |

## Tier 3 — variety and specialists

| Plugin | Source | Role |
|---|---|---|
| Epoch Verb | LYNX | 22 vintage-digital reverb algorithms |
| Atrium | LYNX | Rooms/chambers with early/late split |
| Foil Plate | LYNX | Bright plate (overlaps Mango Reverb; import only for variety) |
| Horizon | LYNX | Echo into/after reverb |
| Orbit | LYNX | Barber-pole/through-zero modulation machine |
| Lattice Mod | LYNX | Multitap modulated delay |
| Prism Multiband | LYNX | 4-band dynamics (overlaps LOMM/OTTER) |
| Anvil Bus | LYNX | Drum-bus processor |
| Corrode | LYNX | Degrader on a modulated short delay |
| Soundboard | LYNX | Resonant body |
| Platter | LYNX | Record wear and crackle |
| Chimefield | LYNX | Spectral resonator |
| Voice Shift | LYNX | Formant/voice shift |
| Gemini Doubler | LYNX | Two-voice doubler |
| Quell Denoiser | LYNX | One-knob denoiser |
| EQUO | LYNX | EQ with band sends |
| Emphasizer | LYNX | Emphasis limiter (Apex covers the role; import for variety) |
| Effector | LYNX | 12-algorithm multi-effect |
| Blood Overdrive | LYNX | FL overdrive colour |
| Spreader | LYNX | Stereo spreader |
| Squeeze | LYNX | FL Squeeze dynamics/colour |
| Wave Traveller | LYNX | Wave-sequence synth; no Mango equivalent |
| ml-waveshaper | ML | Different curve set from Mango Crusher/Fast Distortion |
| ml-time-shaper | ML | Time manipulation distinct from Mango Beat |
| ml-phase | ML | Phase tool |
| ml-split | ML | Frequency splitter |
| ml-reference | ML | Reference-track A/B |
| ml-meter | ML | Dedicated metering |
| ml-tuner | ML | Dedicated tuner |
| ml-pure-player | ML | Local media player (app utility) |
| ml-video-player | ML | Local video monitor (app utility) |
| ml-plasma | ML | Visual generator (app utility) |

## Tier 4 — synth families and low-priority variants

| Plugin | Source | Note |
|---|---|---|
| LYNX Model | LYNX | Physical-model mallets; overlaps Stk Mallets/Vibed |
| LYNX FM10 | LYNX | FM; overlaps Citrus/DX |
| LYNX Fourfold | LYNX | 4-op FM; overlaps Citrus/DX |
| LYNX Wavecoil | LYNX | Wavetable; overlaps Mango Wavetable/Flex/Monstro |
| LYNX Duoloom | LYNX | Macro synth; overlaps Monstro/Trio |
| LYNX LuxeVerb | LYNX | Lush reverb; overlaps Mango Reverb |
| LYNX Strike Shaper | LYNX | Transient designer; overlaps Mango Transient Processor |
| LYNX Osc Trio / SimOsc / Harmlite / Plucker | LYNX | Unbuilt exports already covered by Mango Trio/Mini/Bass/Smith/Pluck — skip |

## Covered by another first pick (keep queued, do not duplicate now)

| Gap | First pick | Alternative kept for variety |
|---|---|---|
| Vocal pitch correction | LYNX Tune | ml-vocal-tune |
| De-esser | LYNX Hush De-esser | ml-de-esser |
| Convolution | LYNX Convolver | ml-convolver |
| Pitch shift | LYNX Pitch Shifter | ml-pitch-shift |
| Multiband delay | LYNX Multiband Delay | ml-multiband-delay |
| Amp simulation | LYNX Hardcore / Fret Channel | ml-amp |
| Vocoder | Mango Vocoder (already shipped) | ml-vocoder |
| Frequency shifter | Mango Frequency Shifter (LMMS, shipped) | ml-frequency-shift |
| Drums / drum machine | Mango Drums / ModuleDrum / Drum Sampler | ml-drums |
| Tuner / meter / phase | Mango Tuner / meters (app) | ml-tuner / ml-meter / ml-phase |
| Media players / visuals | Mango Video Player / Visualizer (app) | ml-pure-player / ml-video-player / ml-plasma |

## Skip or app-only

| Item | Reason |
|---|---|
| LYNX controllers, meters, routing, Patcher, sends, hardware insert | Host features; Mango has equivalents |
| LYNX Dance, Big Clock, HTML NoteBook, Video Player, Tuner, Visualizer, Wave Candy | App/visual tools, not audio plugins |
| LYNX Newtone / Newtime, Edison | Audio editors; Tesla covers the role |
| LYNX Wasp placeholder | Silent placeholder in FL 2026 |
| LYNX unbuilt FL exports (Osc Trio, SimOsc, Harmlite, Plucker) | Mango already covers the family |
| Proprietary plugins (NES-VST DLL, etc.) | Not redistributable; clean-room study only |

## How to add the next plugin

1. Pick the first row of the lowest unfinished tier.
2. Check `PLUGIN_REUSE_STUDY.md`: if the gap is already covered, move the row to "covered" instead of
   duplicating the entry.
3. Create `plugins/mango-<name>/` with its own CLAP/VST3 entry, native `os_ui` editor and tests.
4. Link it in `os-app` and `tools/bundle-plugins`.
5. Record the decision here and in `PLUGIN_DECISIONS.md`; keep the source study in the matching
   `docs/*_STUDY.md` or matrix.
6. Never copy upstream code, presets, artwork or audio. The LYNX pack may be used as an optional
   external AGPL bundle for auditioning, not as a core dependency.
