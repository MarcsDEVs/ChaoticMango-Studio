# NES/Famicom Synth Integration — Queued

Date: 2026-12-04
Status: **queued**, not implemented.
Requested sources:

- NES-VST 1.2 — <https://www.mattmontag.com/nesvst/NES-VST-1.2.zip>
- Magical8bitPlug2 — <https://github.com/yokemura/Magical8bitPlug2>

Both are NES-style synthesizers; they stay separate plugins. Do not merge them with each other or
with the existing Mango NES / Mango Game Boy / Mango SID plugins.

## NES-VST 1.2 (Matt Montag)

### What the download contains

The archive was downloaded and inspected (kept outside the repository, in `/tmp/opencode/`):

- one file: `NES VST 1.2.dll`;
- PE32 (32-bit Windows) VST2 DLL, built 2013-07-21;
- UPX-compressed, no source, no license file, no readme.
- SHA-256: archive `e79651bf518c45c83d5d68fdb1a1f0314c377fbe84602c7ac3e2dd470ada6f3e`,
  DLL `0480ad9771e8121710b16236af6ec5edd01bf04313d40c36e6846ff5fd2194d2`.
- The copy lives outside the repository; do not commit it.

There is no explicit licence in the archive. Treat it as **proprietary / all rights reserved**
until the author says otherwise. Do not redistribute the DLL, bundle it, or ship it without
permission.

### Why it cannot be integrated as-is on Linux

- It is a 32-bit Windows VST2 DLL. Mango's Linux path has no Wine/yabridge bridge, and the project
  decision is to keep Wine out of the critical path.
- The UI is inside the DLL; hosting it would not give a rewritable native UI.
- A clean-room native reimplementation is the path that matches the project: study the behaviour and
  the parameter surface, then write an original Rust engine and an original Mango/NES-style UI.

### Decompile + clean-room workflow (queued)

1. Keep a legally obtained copy outside the repo; record its SHA-256 and provenance.
2. Unpack the UPX layer (`upx -d`) into an isolated analysis copy; never commit the DLL or the
   unpacked image.
3. Disassemble/decompile with REA and standard static tools in an isolated environment:
   - VST2 `AEffect` entry points: `dispatcher`, `process`, `setParameter`, `getParameter`,
     `getParameterDisplay`, `getChunk`/`setChunk`;
   - parameter table (names, ranges, defaults, display strings);
   - MIDI/note handling and the frame sequencer;
   - NES APU pulse/triangle/noise/DMC structure and mixer/filter;
   - any preset/state chunk format.
4. Write a behaviour specification and a clean-room log: what was observed, from which binary
   offset/function, and what test case proves it. Do not lift code, strings, tables or artwork into
   the implementation.
5. Implement an original Rust engine + original UI from the specification; compare renders against
   the reference binary on a fixed test matrix.
6. Keep the decompiled material and reference DLL out of git; the repository only gets the
   clean-room spec, tests and original source.

### Study plan

1. Keep a legally obtained copy outside the repo; record its SHA-256 and provenance.
2. Unpack/analyse the DLL with REA in an isolated environment:
   - VST2 parameter list (names, ranges, defaults, display strings);
   - MIDI handling (note on/off, pitch bend, channels, retrigger);
   - NES APU structure: two pulse channels (duty, volume, sweep, length), triangle, noise, DMC if
     present; envelope/length clock behaviour; mixer non-linearity and output filtering;
   - state/chunk format for preset compatibility, if any.
3. Render a fixed set of MIDI/parameter cases and compare against a native prototype:
   - pulse duty/volume/sweep curves;
   - triangle linear counter and length counter;
   - noise period and envelope;
   - frame-sequencer timing at 60/50 Hz;
   - aliasing/DC/oversampling behaviour.
4. Build a native `mango-nes-vst`-equivalent plugin with an original NES-style UI (APU channel
   strips, envelope graphs, keyboard). Do not copy the DLL's artwork or code.
5. Only if the author grants a licence: consider hosting the original DLL on Windows as an optional
   legacy path. Keep the native plugin as the Linux/default path.

### UI scope

- Original layout, not a Mango header: NES APU channel strips, pulse duty/envelope, triangle,
  noise, mixer, and a compact keyboard/scope.
- Presets only if the state format can be understood/recreated; otherwise start with Mango presets.

## Magical8bitPlug2 (Yokemura / YMCK)

### What it is

- Open source, **GPL-3.0**; JUCE-based 8-bit synthesizer.
- Source: <https://github.com/yokemura/Magical8bitPlug2> (branch `develop`).
- It is a JUCE plugin project (`Magical8bitPlug2.jucer`) with VST3/AU/standalone targets; there is no
  CLAP target in the repository.
- The project is explicitly GPL-3.0; the combined Mango work is AGPL-3.0-or-later, so the licences
  are compatible. Keep the GPL notice and source availability.

### Integration choice

The user's instruction is to integrate it **as it already is**, without rewriting its UI. That means:

1. Build the JUCE VST3 for Linux (x86_64) from the tagged/branch source in an isolated build
   environment; do not vendor JUCE into the Mango core unless necessary.
2. Add the resulting `.vst3` to Mango's plugin scanner/installer as an optional bundled plugin.
   Mango already hosts VST3, so no engine port is needed.
3. Add an install/verify step and a smoke test: scan the bundle, open the editor, play notes, save
   and restore state.
4. Keep the original editor; do not draw a Mango replacement.
5. Add the GPL-3.0 notice and the source URL to `THIRD-PARTY-NOTICES.txt` / the bundle notices.

Open questions to settle during the build:

- JUCE version and Linux dependencies required by the `.jucer` project;
- whether the current branch builds a VST3 with the system JUCE or needs the pinned JUCE;
- whether the plugin ships factory presets or only its state;
- whether a 64-bit Linux VST3 build is reproducible offline (vendor JUCE if needed).

Do not port the DSP unless hosting proves impossible; the request is to integrate the plugin as-is.

## Queue steps

1. Record NES-VST provenance/hash and run the REA study; write the parameter/behaviour report.
2. Build Magical8bitPlug2 VST3 for Linux; add it as an optional bundled plugin and test it in Mango.
3. Implement the native NES-VST-style plugin (engine + original UI) if the study is complete and the
   licence position is clear.
4. Keep all three NES-family plugins separate: Mango NES, Mango Game Boy, Mango SID, plus the new
   NES sources if/when integrated. No merging by name or by "NES" alone.

## Legal notes

- NES-VST: no licence file found; assume proprietary. Studying behaviour is fine with a legally
  obtained copy; copying code/assets or redistributing the DLL is not.
- Magical8bitPlug2: GPL-3.0. Building and hosting it is compatible with the AGPL-3.0-or-later
  combined work if notices and source are preserved.
- Do not use ROMs, copyrighted NES samples, or proprietary plugin assets in tests.
