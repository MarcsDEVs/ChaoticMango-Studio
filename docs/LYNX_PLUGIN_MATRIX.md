# LYNX SHARE Plugin Matrix — Import Triage

Date: 2026-12-04
Status: **first complete pass** — every LYNX engine family triaged; import order set.
Companion docs: `LYNX_PLUGIN_TRIAGE.md` (method), `LMMS_LYNX_INTEGRATION.md` (what is already ported),
`PLUGIN_REUSE_STUDY.md` (variety policy), `PLUGIN_DECISIONS.md` (Mango/Lemon/ML matrix).

## Why this study exists

LYNX SHARE is a complete AGPL-3.0 DAW with its own native engines. It is **not** a plugin bundle
that can simply be scanned: inside LYNX the engines are compiled into the application, and the
optional plugin pack exports only LYNX's own engines (44 entries in `src/plugin/plugins.def`).
This matrix decides, per engine, whether Chaotic Mango should:

- **keep the Mango plugin** that already covers the function;
- **import the LYNX engine as a separate Mango plugin** (port to Rust, native `os_ui` editor);
- **share DSP only** (same primitives, different plugin entry and presets);
- **host the LYNX pack** as an optional external CLAP/VST3 bundle;
- **treat it as an app feature** (controller, meter, routing, audio editor); or
- **skip it** as redundant, out of scope, or trademark-bound.

The variety policy is unchanged: a similar name, a similar oscillator or a similar effect category
is **not** a reason to merge. Two plugins are unified only when they are identical, or when they
share the same engine, the same functions **and** the same preset/state format. LYNX's state is a
one-slot LYNX project; Mango's is its own preset schema. In practice this means **LYNX engines are
imported as separate plugins, never merged into a Mango plugin entry**.

## Source inventory (LYNX 0.1.32, local `research/lynx-latest`)

| Group | Count | Notes |
|---|---:|---|
| FL-native generator engines | 36 rows | 3x Osc, FL Keys, DirectWave, DX10, SimSynth, Fruit Kick, BassDrum, Toxic, Plucked!, BeepMap, Drumaxx, Slayer, MiniSynth, Kepler, PoiZone, Transistor Bass, Sawer, Granulizer, Wave Traveller, Autogun, DrumSynth, BooBass, Sytrus, Harmor, Harmless, Ogun, GMS, Morphine, Sakura/Drumpad, Sampler, Slicex, FPC, Soundfont, FLEX, Wasp placeholder, Dance |
| FL-native effect engines | 59 rows | EQ, dynamics, reverb, delay, modulation, distortion, stereo, filters, pitch/time, utilities |
| LYNX original mixing suite | 7 | Ridge Strip, Glow Leveler, Hush De-esser, Aether, Quell Denoiser, Gemini Doubler, Ember Saturator |
| LYNX original reverbs | 6 | Epoch Verb, Atrium, Foil Plate, Nebula, Halo, Horizon |
| LYNX original delay/modulation | 4 | Echoform, Spiral Echo, Orbit, Lattice Mod |
| LYNX original precision EQ | 1 | Facet EQ |
| LYNX original dynamics | 3 | Crest Compressor, Prism Multiband, Sentry Gate |
| LYNX original vocal pitch | 1 | LYNX Tune |
| LYNX later own engines | 10 | Strike Shaper, Anvil Bus, Corrode, Soundboard, Platter, Timeprism, Chimefield, Voice Shift, Gemini Doubler*, Quell Denoiser* |
| LYNX own synth engines | 9 | Model, FM10, Fourfold, Wavecoil, Duoloom + five unbuilt exports (Osc Trio, SimOsc, Harmlite, Plucker, Wave Wanderer) |
| Plugin pack exports | 44 | 11 VST3, 28 CLAP-only, 5 unbuilt (`built=0`) |

\* Gemini Doubler and Quell Denoiser are counted once, in the mixing suite.

The "205 built-ins" figure from the first triage queue includes every FL plugin wrapper, controller,
meter, routing module and visual tool. Those are not 205 independent DSP engines; the engine rows
above are the real import units. Controllers, meters and routing are handled as app features, not
as plugins.

## Decision legend

| Decision | Meaning |
|---|---|
| **Keep Mango** | Mango already ships a plugin for this function; import only if a measured gap is found later. |
| **Import separate** | New Mango plugin crate, native editor, own presets; the LYNX engine is the reference. |
| **Shared DSP** | Same DSP primitives may be reused, but the plugin entry and preset bank stay separate. |
| **Host pack** | Use the AGPL LYNX pack as an optional external CLAP/VST3 until/unless a port is justified. |
| **App feature** | Belongs in the host (routing, controller, meter, audio editor, visual), not in an audio plugin. |
| **Skip** | Redundant with an existing Mango entry, placeholder, or out of scope. |

Priority: **T1** import first (largest gap + strongest engine), **T2** high value, **T3** variety /
specialist, **T4** low priority or covered family.

---

## 1. LYNX original effects

### 1.1 Mixing suite

| LYNX plugin | What it is | Mango equivalent | Same engine | Same functions | Same presets | Decision | Priority |
|---|---|---|---|---|---|---|---|
| **Ridge Strip** | Console channel strip: HP/LP, 4-band EQ with two curve families, compressor, gate/expander, EQ↔dynamics order, phase, trims, GR meters | None (Mango has separate Filter, EQ, compressor, gate) | ❌ | ❌ | ❌ | **Import separate** | **T1** |
| **Glow Leveler** | Optical leveler: electro-optical cell model, ~10 ms attack, two-stage release | Mango Limiter / OTTER are not optical | ❌ | ❌ | ❌ | **Import separate** | T2 |
| **Hush De-esser** | Split-band or wideband de-esser, band/high-pass detector, listen, 2 ms look-ahead | None | ❌ | ❌ | ❌ | **Import separate** | **T1** |
| **Aether** | Air EQ: broad high shelf to +15 dB plus 4× oversampled harmonic exciter | None | ❌ | ❌ | ❌ | **Import separate** | T2 |
| **Quell Denoiser** | One-knob broadband noise suppressor, six phase-coherent bands | None | ❌ | ❌ | ❌ | **Import separate** | T3 |
| **Gemini Doubler** | Two-voice vocal doubler: delay, detune, drift, pan, gain, feedback, octave down, voice shelves | None | ❌ | ❌ | ❌ | **Import separate** | T3 |
| **Ember Saturator** | Tube/tape/transistor/fuzz saturation, tone tilt, auto gain, 2×/4×/8× oversampling, up to four bands | Mango Crusher / Fast Distortion are single-band and different curves | ❌ | ❌ | ❌ | **Import separate** | T2 |

### 1.2 Reverbs

| LYNX plugin | What it is | Mango equivalent | Same engine | Same functions | Same presets | Decision | Priority |
|---|---|---|---|---|---|---|---|
| **Epoch Verb** | 22 vintage-digital algorithms, 1970s/1980s/Now colour, 0.2–70 s decay | Mango Reverb is a plate | ❌ | ❌ | ❌ | **Import separate** | T3 |
| **Atrium** | Rooms/chambers, separate early/late, three-band decay, 12 types | Mango Reverb | ❌ | ❌ | ❌ | **Import separate** | T3 |
| **Foil Plate** | Bright plate, 12 plate types, frequency-dependent decay | Mango Reverb is also a plate but a different engine | ❌ | ⚠️ similar role | ❌ | **Import separate** | T4 |
| **Nebula** | Delay-reverb networks: delay, feedback, density, warp, 22 shapes | None | ❌ | ❌ | ❌ | **Import separate** | **T2** |
| **Halo** | Shimmer reverb with a ±12-semitone shifter in the decay | None | ❌ | ❌ | ❌ | **Import separate** | **T2** |
| **Horizon** | Echo into/after a reverb, 12 echo modes, 8 reverb modes | None | ❌ | ❌ | ❌ | **Import separate** | T3 |

### 1.3 Delay and modulation

| LYNX plugin | What it is | Mango equivalent | Same engine | Same functions | Same presets | Decision | Priority |
|---|---|---|---|---|---|---|---|
| **Echoform** | 12 echo characters (tape, BBD, analog, digital, shifter, pitch, reverse, lo-fi, phaser, detune), 5 stereo styles, sync, feedback to 200 %, ducking | Mango Delay is a single stereo delay; LMMS Multitap Echo is a different engine | ❌ | ❌ | ❌ | **Import separate** | **T1** |
| **Spiral Echo** | Frequency-shifting echo; every repeat moves by the shift, opposite in stereo | Mango Frequency Shifter + Delay are separate effects, not this engine | ❌ | ❌ | ❌ | **Import separate** | **T1** |
| **Orbit** | Barber-pole / through-zero flangers, tri/octo choruses, doubler, ensemble, symphonic | Mango Chorus/Flanger/Phaser are different engines | ❌ | ❌ | ❌ | **Import separate** | T3 |
| **Lattice Mod** | 1–16 tap modulated delay, spread/slope/skew, detune, vibrato, rotating feedback, diffusion, drive | Mango Multitap Echo is a different engine | ❌ | ❌ | ❌ | **Import separate** | T3 |

### 1.4 Precision EQ, dynamics and pitch

| LYNX plugin | What it is | Mango equivalent | Same engine | Same functions | Same presets | Decision | Priority |
|---|---|---|---|---|---|---|---|
| **Facet EQ** | 8-band surgical EQ: bell/shelf/notch/tilt/cuts to 96 dB/oct, per-band dynamics, zero/natural/linear phase, live spectrum | Mango Parametric EQ is 7-band static; JL dynamics superset is not ported yet | ❌ | ❌ | ❌ | **Import separate** | **T1** |
| **Crest Compressor** | 11-style compressor, knee, range, look-ahead, 3-band sidechain EQ, character, oversampling, GR graph | Mango OTTER is three-band up/down; Limiter is utility; no style compressor | ❌ | ❌ | ❌ | **Import separate** | **T1** |
| **Prism Multiband** | 4-band dynamics, compress/expand, down/up, per-band attack/release/knee/level, transparent at rest | Mango LOMM and OTTER are multiband but different engines/workflows | ❌ | ⚠️ overlap | ❌ | **Import separate** | T3 |
| **Sentry Gate** | Gate/expander with five styles, hold, knee, look-ahead, sidechain filters, listen | Mango Limiter includes a basic gate, not a dedicated gate/expander | ❌ | ❌ | ❌ | **Import separate** | T2 |
| **LYNX Tune** | Real-time vocal pitch correction: key/scale, per-note switches, retune 0–400 ms, formant preserve/shift, MIDI target notes, live pitch graph | None (ml-vocal-tune is queued and a different engine) | ❌ | ❌ | ❌ | **Import separate** | **T1** |

### 1.5 Later LYNX originals (colour, spectral, voice, channels)

| LYNX plugin | What it is | Mango equivalent | Same engine | Same functions | Same presets | Decision | Priority |
|---|---|---|---|---|---|---|---|
| **Strike Shaper** | Level-independent transient designer: Attack ±15 dB, Sustain ±24 dB, detector HPF, mix | Mango Transient Processor covers the same role with a different engine | ❌ | ⚠️ overlap | ❌ | **Import separate** | T4 |
| **Anvil Bus** | Drum-bus processor | None | ❌ | ❌ | ❌ | **Import separate** | T3 |
| **Corrode** | Degrader built on a modulated short delay | None | ❌ | ❌ | ❌ | **Import separate** | T3 |
| **Soundboard** | Resonant-body processor | None | ❌ | ❌ | ❌ | **Import separate** | T3 |
| **Platter** | Record-wear distortion and crackle | None | ❌ | ❌ | ❌ | **Import separate** | T3 |
| **Timeprism** | Spectral freezer and delay | None (Tesla is an audio editor, not a real-time spectral FX) | ❌ | ❌ | ❌ | **Import separate** | **T2** |
| **Chimefield** | Spectral resonator (Harmonia engine) | None | ❌ | ❌ | ❌ | **Import separate** | **T2** |
| **Voice Shift** | Formant/voice shift | None | ❌ | ❌ | ❌ | **Import separate** | T3 |
| **Kiln Channel** | Console channel: six console models, drive, noise, groups | None | ❌ | ❌ | ❌ | **Import separate** | T3 |
| **Fret Channel** | Guitar/bass channel: phase, EQ, five-mode compressor, amps | None (no Mango amp sim) | ❌ | ❌ | ❌ | **Import separate** | T3 |
| **Shell Channel** | Drum channel: gate, transient, low/high enhancers, listen-mic compressor | None | ❌ | ❌ | ❌ | **Import separate** | T3 |

## 2. LYNX original synth/instrument engines

| LYNX plugin | What it is | Mango equivalent | Same engine | Same functions | Same presets | Decision | Priority |
|---|---|---|---|---|---|---|---|
| **LYNX Model** | Physical-model mallet family (marimba, vibraphone, xylophone, glockenspiel, tubular bells, kalimba) | Mango Stk Mallets / Vibed cover physical percussion with different models | ❌ | ⚠️ overlap | ❌ | **Host pack / port later** | T4 |
| **LYNX FM10** | FM instrument | Citrus (6-op FM), DX | ❌ | ⚠️ overlap | ❌ | **Host pack / port later** | T4 |
| **LYNX Fourfold** | 4-operator FM (Tetra engine) | Citrus, DX | ❌ | ⚠️ overlap | ❌ | **Host pack / port later** | T4 |
| **LYNX Wavecoil** | Wavetable synth (Helix engine) | Mango Wavetable / Flex / Monstro | ❌ | ⚠️ overlap | ❌ | **Host pack / port later** | T4 |
| **LYNX Duoloom** | Two-engine macro synth (Braid engine) | Monstro, Trio | ❌ | ⚠️ overlap | ❌ | **Host pack / port later** | T4 |
| **LYNX Osc Trio** | 3x Osc engine export (unbuilt) | Mango Trio | ❌ | ⚠️ | ❌ | **Skip** (already covered) | T4 |
| **LYNX SimOsc** | SimSynth export (unbuilt) | Mango Mini / Bass | ❌ | ⚠️ | ❌ | **Skip** | T4 |
| **LYNX Harmlite** | Harmless export (unbuilt) | Smith (additive) | ❌ | ⚠️ | ❌ | **Skip** | T4 |
| **LYNX Plucker** | Plucked! export (unbuilt) | Mango Pluck | ❌ | ⚠️ | ❌ | **Skip** | T4 |
| **LYNX Wave Wanderer** | Wave Traveller export (unbuilt) | None | ❌ | ❌ | ❌ | **Host pack / port later** | T4 |

## 3. FL-native generators — keep Mango, import only measured gaps

These are LYNX's clean-room FL Studio engines. Mango already ships a plugin for almost every family;
the LYNX engine is a different implementation and its state is not a Mango preset, so importing it
would add a second entry without replacing the canonical one. Decision: **Keep Mango** unless the
table says otherwise.

| LYNX engine | FL target | Mango counterpart | Decision | Priority |
|---|---|---|---|---|
| 3x Osc engine | 3x Osc | Mango Trio | Keep Mango | — |
| FL Keys engine | FL Keys | Mango Keys | Keep Mango | — |
| DirectWave engine | DirectWave | Mango DirectWave | Keep Mango | — |
| DX10 engine | Fruity DX10 | Mango DX | Keep Mango | — |
| SimSynth engine | SimSynth | Mango Mini / Bass | Keep Mango | — |
| Fruit Kick engine | Fruit Kick | Mango Kick | Keep Mango | — |
| BassDrum engine | BassDrum | Mango Kick / Drums | Keep Mango | — |
| Toxic engine | Toxic Biohazard | Citrus (FM family) | Keep Mango | — |
| Plucked! engine | Plucked! | Mango Pluck | Keep Mango | — |
| BeepMap engine | BeepMap | Mango BeepMap | Keep Mango | — |
| Drumaxx engine | Drumaxx | Mango ModuleDrum / Drums | Keep Mango | — |
| Slayer engine | FL Slayer | Mango Slayer | Keep Mango | — |
| MiniSynth engine | MiniSynth | Mango Mini | Keep Mango | — |
| Kepler engine | Kepler | Mango Trio / Mini (family) | Keep Mango | — |
| PoiZone engine | PoiZone | Mango Trio / Mini (family) | Keep Mango | — |
| Transistor Bass engine | Transistor Bass | Mango Bass / LB302 / Acid | Keep Mango | — |
| Sawer engine | Sawer | Mango Trio / Bass (family) | Keep Mango | — |
| Granulizer engine | Fruity Granulizer | Mango Granulizer | Keep Mango | — |
| **Wave Traveller engine** | Wave Traveller | None | **Import separate** | T3 |
| Autogun engine | Autogun | Mango Autogun | Keep Mango | — |
| DrumSynth engine | Fruity DrumSynth Live | Mango ModuleDrum / Drums | Keep Mango | — |
| BooBass engine | BooBass | Mango Bass / LB302 | Keep Mango | — |
| Sytrus engine | Sytrus | Citrus (FM family; Sytrus is deeper) | Keep Mango | — |
| Harmor engine | Harmor | Smith (additive; resynthesis is a gap) | Keep Mango / host pack for resynthesis | T4 |
| Harmless engine | Harmless | Smith | Keep Mango | — |
| Ogun engine | Ogun | Smith | Keep Mango | — |
| GMS engine | GMS | Mango samplers (family) | Keep Mango | — |
| Morphine engine | Morphine | Smith / Citrus (family) | Keep Mango | — |
| Sakura / Drumpad models | Sakura, Drumpad | Mango Stk Mallets / Drums | Keep Mango | — |
| Sampler (FL voice) | Channel sampler, Fruity Slicer | Mango Sampler / Slicer | Keep Mango | — |
| Slicex engine | Slicex | Mango Slicex | Keep Mango | — |
| FPC engine | FPC | Mango Drum Sampler | Keep Mango | — |
| LYNX Soundfont | Fruity Soundfont Player | Mango Font / Lemon SoundFont | Keep Mango | — |
| Built-in synth | FLEX | Mango Flex | Keep Mango | — |
| Silent channel | Wasp / Wasp XT | None (FL placeholder) | Skip | — |
| LYNX Dance | Fruity Dance | Mango Dance (app visual) | App feature | — |

## 4. FL-native effects — keep Mango, import only measured gaps

Same rule as generators. LYNX's FL-native engines are excellent reference implementations, but they
are not replacements for Mango's plugin entries: different engine, different presets, different UI.
The gaps below are the ones worth a separate Mango plugin.

| LYNX engine | FL target | Mango counterpart | Decision | Priority |
|---|---|---|---|---|
| Parametric EQ | Fruity Parametric EQ 2 / EQ | Mango Parametric EQ | Keep Mango (JL dynamics port pending) | — |
| Fruity Compressor | Fruity Compressor | Mango Limiter / OTTER | Keep Mango | — |
| Fruity Limiter | Fruity Limiter | Mango Limiter | Keep Mango | — |
| Fruity Multiband Compressor | Fruity Multiband Compressor | Mango OTTER / LOMM / Press | Keep Mango | — |
| Reeverb 2 | Fruity Reeverb 2 | Mango Reverb | Keep Mango | — |
| Reeverb | Fruity Reeverb | Mango Reverb | Keep Mango | — |
| LuxeVerb | LuxeVerb | Mango Reverb (different engine) | Host pack / port later | T4 |
| Fruity Delay 2 | Fruity Delay 2 | Mango Delay | Keep Mango | — |
| Fruity Delay 3 | Fruity Delay 3 | Mango Delay | Keep Mango | — |
| Fruity Delay Bank | Fruity Delay Bank | Mango Delay + Multitap Echo | Keep Mango | — |
| **Multiband Delay** | Multiband Delay | None | **Import separate** | **T2** |
| Fruity Chorus | Fruity Chorus | Mango Chorus | Keep Mango | — |
| Hyper Chorus | Hyper Chorus | Mango Chorus (family) | Keep Mango | — |
| Vintage Chorus | Vintage Chorus | Mango Chorus (family) | Keep Mango | — |
| Fruity Flanger | Fruity Flanger | Mango Flanger | Keep Mango | — |
| Fruity Flangus | Fruity Flangus | Mango Flanger (family) | Keep Mango | — |
| Fruity Fast Dist | Fruity Fast Dist | Mango Fast Distortion | Keep Mango | — |
| Fruity WaveShaper | Fruity WaveShaper | Mango Crusher / Fast Distortion | Keep Mango | — |
| Fruity Soft Clipper | Fruity Soft Clipper | Mango Soft Clipper | Keep Mango | — |
| **Fruity Blood Overdrive** | Fruity Blood Overdrive | None (Crusher is bit-crush) | **Import separate** | T3 |
| Fruity PanOMatic | Fruity PanOMatic | Mango Balance | Keep Mango | — |
| Fruity Balance | Fruity Balance | Mango Balance | Keep Mango | — |
| Fruity Send | Fruity Send | Host routing | App feature | — |
| Stereo Shaper | Fruity Stereo Shaper | Mango Stereo Shaper | Keep Mango | — |
| Stereo Enhancer | Fruity Stereo Enhancer | Mango Stereo Enhancer | Keep Mango | — |
| Transient Processor | Transient Processor | Mango Transient Processor | Keep Mango | — |
| **Spreader** | Spreader | None (Stereo Enhancer is different) | **Import separate** | T3 |
| Fruity Fast LP | Fruity Fast LP | Mango Filter | Keep Mango | — |
| Fruity Free Filter | Fruity Free Filter | Mango Filter | Keep Mango | — |
| Fruity Filter | Fruity Filter | Mango Filter | Keep Mango | — |
| Frequency Splitter | Frequency Splitter | Mango Crossover EQ (LMMS, 3-band) | Keep Mango | — |
| **Hardcore** | Hardcore | None (guitar FX rack) | **Import separate** | **T2** |
| Vocoder | Fruity Vocoder | Mango Vocoder | Keep Mango | — |
| Love Philter | Fruity Love Philter | Pulp Filter | Keep Mango | — |
| **Pitch Shifter** | Pitch Shifter | None (Frequency Shifter is different; ml-pitch-shift queued) | **Import separate** | **T2** |
| **EQUO** | EQUO | None (EQ with band sends) | **Import separate** | T3 |
| **Low Lifter** | Low Lifter | Mango Bass Booster (LMMS, different engine) | **Import separate** | **T2** |
| **Transporter** | Transporter | None (transient looper) | **Import separate** | **T2** |
| Frequency Shifter | Frequency Shifter | Mango Frequency Shifter (LMMS) | Keep Mango | — |
| **Emphasizer** | Emphasizer | None (emphasis limiter) | **Import separate** | T3 |
| Fruity Phaser | Fruity Phaser | Mango Phaser | Keep Mango | — |
| Fruity 7 Band EQ | Fruity 7 Band EQ | Mango Parametric EQ | Keep Mango | — |
| Fruity Bass Boost | Fruity Bass Boost | Mango Bass Booster | Keep Mango | — |
| Fruity Delay (v1) | Fruity Delay | Mango Delay | Keep Mango | — |
| Fruity Center | Fruity Center | Mango Balance | Keep Mango | — |
| Fruity Phase Inverter | Fruity Phase Inverter | None | App feature / tiny utility | T4 |
| Gross Beat | Gross Beat | Mango Beat | Keep Mango | — |
| **Squeeze** | Fruity Squeeze | Mango Crusher (different) | **Import separate** | T4 |
| **Effector** | Effector | None (12-algorithm multi-effect) | **Import separate** | T3 |
| Maximus | Maximus | Press | Keep Mango | — |
| Soundgoodizer | Soundgoodizer | Mango Oneknob | Keep Mango | — |
| **Convolver** | Fruity Convolver | None (ml-convolver queued; Mango Reverb is algorithmic) | **Import separate** | **T1/T2** |
| Distructor | Distructor | Mango LYNX FX Distructor mode (partial) | Keep Mango / split a dedicated plugin later | T3 |
| Vocodex | Vocodex | Mango Vocoder (family) | Keep Mango | — |
| Vintage Phaser | Vintage Phaser | Mango Phaser (family) | Keep Mango | — |
| Pitch correction | Pitcher | None; LYNX Tune covers it | Covered by LYNX Tune import | T1 |
| Newtone | Newtone | Tesla / Mango audio editors | App feature | — |
| Newtime | Newtime | Tesla / Mango audio editors | App feature | — |
| Emphasis | Emphasis | Apex Limiter covers the role | Covered by Apex Limiter | T1 |

## 5. Tools, controllers, meters and routing

These are not audio plugins in the LYNX sense; they are host features. Mango already has the
equivalents, so they are **app features**, not import candidates.

| LYNX group | Examples | Mango equivalent | Decision |
|---|---|---|---|
| Controllers | Control Surface, Dashboard, Envelope Controller, Formula Controller, Keyboard Controller, Peak Controller, VFX processors | Mango Control Surface, Dashboard, Formula/Peak Controllers, app links | App feature |
| Meters / visuals | Big Clock, Dance, HTML NoteBook, Video Player, Tuner, Visualizer, Wave Candy | Mango Big Clock, Dance, Video Player, Tuner, Visualizer, Wave Candy | App feature |
| Routing | Audio Effect Rack, Instrument Rack, MIDI Effect Rack, Patcher, Layer, MIDI Out, Fruity Send, Hardware Insert | Mango rack, Patcher, Layer, MIDI Out, sends, hardware insert | App feature |
| Audio editors | Edison, Newtone, Newtime | Tesla | App feature |
| Sampler/browser tools | Soundfont browser, sample preview | Mango browser / SoundFont | App feature |

## 6. Import strategy

### 6.1 Port the engine (Tier 1 and Tier 2)

A new plugin crate per engine, following the established pattern:

- `plugins/mango-<name>/` with `nih_plug` VST3 + CLAP, `clap_entry`, `VST3_CLASS_ID`;
- original Rust DSP in the crate or in a shared `os-dsp` module;
- native `os_ui`/`os_plugkit` editor in the LYNX-style layout;
- own preset schema; no LYNX project state is read as a Mango preset;
- tests for finite output, parameter round-trip and the engine's defining behaviour;
- linked into `os-app` and `tools/bundle-plugins`.

This is the only path that keeps the 100% offline core self-contained.

### 6.2 Host the AGPL LYNX pack (Tier 3/4 and immediate evaluation)

The LYNX plugin pack is AGPL-3.0, compatible with the combined work. It exports 44 entries
(11 VST3, 28 CLAP-only, 5 unbuilt). Document it as an **optional external bundle**:

- do not redistribute the pack in the core repository;
- do not make it a build dependency;
- scan it through the existing CLAP/VST3 host like any third-party plugin;
- use it to audition Tier 3/4 engines before deciding to port them.

This gives users the exact LYNX sound now without adding a second binary to the core.

### 6.3 Shared DSP only (overlapping families)

For transient shaping, multiband dynamics, reverbs and delays, reuse `os-dsp` primitives (filters,
envelopes, oversampling, delay lines) but keep the plugin entry and preset bank separate. Do not
collapse LYNX and Mango entries into one plugin.

### 6.4 Keep Mango (covered FL natives)

Do not import a LYNX FL-native engine merely because it is bit-exact. Mango's canonical plugin
already owns that function, parameter map and preset format. Use LYNX only as a reference/QA oracle
and, where useful, as an optional external pack.

## 7. Best plugins to import — shortlist

Ranked by gap size, engine quality and musical value. "Effort" is a rough port estimate, not a
commitment.

| Rank | LYNX plugin | Why import it | Effort |
|---:|---|---|---|
| 1 | **LYNX Tune** | Only real-time vocal pitch correction in the study; no Mango equivalent; MIDI target notes + formant control + live graph | L |
| 2 | **Facet EQ** | Mastering-grade 8-band dynamic EQ with zero/natural/linear phase; Mango EQ is static 7-band | L |
| 3 | **Apex Limiter** | True-peak mastering limiter with styles, look-ahead and two-stage release; Mango Limiter is utility-grade | M |
| 4 | **Crest Compressor** | 11-style compressor with sidechain EQ, character and oversampling; no Mango style compressor | L |
| 5 | **Hush De-esser** | No de-esser in Mango at all; split-band/wideband with look-ahead | S/M |
| 6 | **Ridge Strip** | Console channel strip (EQ + compressor + gate + order + trims); Mango has only separate blocks | L |
| 7 | **Echoform** | 12 echo characters and 5 stereo styles; Mango Delay is a single model | L |
| 8 | **Spiral Echo** | Frequency-shifting echo is a unique effect; nothing in Mango covers it | S/M |
| 9 | **Nebula** | Huge delay-reverb networks; unique ambient tool | L |
| 10 | **Convolver** | True IR convolution; Mango has no convolution reverb | M |

Next in line: **Halo** (shimmer), **Transporter** (transient looper), **Hardcore** (guitar FX rack),
**Pitch Shifter**, **Timeprism** (spectral freeze/delay), **Sentry Gate**, **Aether** (air/exciter),
**Ember Saturator** (multiband saturation), **Glow Leveler** (optical), **Multiband Delay**.

## 8. Counts and sign-off

| Decision | Count |
|---|---:|
| LYNX original effects imported as separate plugins | 33 |
| LYNX original instruments hosted / ported later | 6 |
| LYNX original instruments skipped (already covered) | 4 |
| FL-native engines kept on the Mango plugin | 73 |
| FL-native engines imported as separate Mango plugins | 13 |
| FL-native engines covered by a Tier 1 import (Pitcher, Emphasis) | 2 |
| FL-native engine left to the optional LYNX pack (LuxeVerb) | 1 |
| FL-native app features / placeholders (Send, Phase Inverter, Newtone, Newtime, Dance) | 5 |
| FL-native placeholder skipped (Wasp) | 1 |
| App feature groups (controllers, meters, routing, editors, browsers) | 5 groups |

Totals: 95 FL-native engine rows (36 generators + 59 effects) + 43 LYNX original engine rows
(33 effects + 10 instruments) = **138 engine rows**, before expanding the 205 built-in wrappers into
individual FL plugin names.

**Sign-off checklist**

- [x] Every LYNX engine row has a decision.
- [x] FL-native engines are not merged into Mango entries (different engine, functions and presets).
- [x] LYNX originals are separate plugins by default (variety policy).
- [x] Import order set: T1 (10), T2 (10), T3 (specialists), T4 (synth families).
- [x] Host-the-pack path documented for Tier 3/4 (AGPL-compatible, optional, not core).
- [ ] Port Tier 1 engines and add a native editor + tests to each.
- [ ] Port Tier 2 engines.
- [ ] Re-audit the FL-native gaps after the JL EQ/reverb superset ports.
- [ ] Keep `PLUGIN_DECISIONS.md` and `STATUS.md` in sync with this matrix.

## 9. Trademarks

LYNX SHARE, FL Studio and the plugin names used above are trademarks of their respective owners.
They are named only to describe compatibility or inspiration. Chaotic Mango Studio is independent
and is not affiliated with, endorsed by or sponsored by Image-Line, LYNX SHARE or any other vendor.
No proprietary code, presets, artwork or audio is copied; LYNX-derived plugins are original Rust
implementations, and the optional LYNX pack is used as an external AGPL-3.0 plugin bundle.
