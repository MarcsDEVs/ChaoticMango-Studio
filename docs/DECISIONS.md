# Decisions Log

Date: 2026-12-03 (updated 2026-12-04)

1. **Workspace:** `DAW/mango-studio/` is the main fork; `DAW/research/` and `DAW/third_party/` hold references. Recommended option accepted.
2. **Platform:** Linux-first; personal/private use; Windows later. No public release yet.
3. **AMENBREAK:** analyze behavior (including REA where lawful) and build an independent Chaotic Mango-native implementation. No proprietary code, assets, or license-check bypass. Core stays offline.
4. **The Amen:** legacy 32-bit Windows reference only for now. No Wine/yabridge bridge in the critical path.
5. **Plugin UI:** the plugin's own standard/native layout, not a Mango reskin. Vital uses Vital's wavetable layout; Mango Zyn uses ZynAddSubFX's master/kit/ADsynth/SSynth/PADsynth/effects layout; integrated LMMS derivatives use their native LMMS control arrangement. A full parameter browser remains as an "All" page where useful.
6. **Vital:** insist on the C ABI; host the official VST3 only as a last resort after a timeboxed spike.
7. **Names:** DAW **Chaotic Mango**; Zyn integration **Mango Zyn**; Vital integration is **Vital** (the old working name `Mango Spectral` is kept as a project alias).
8. **Zyn source:** `zynaddsubfx/zynaddsubfx` upstream + cherry-picked LMMS fixes.
9. **Dorfhaus:** use the local `c5bc223` clone; the remote is private. Clone everything locally; push nothing.
10. **Plugin scope and merging:** all native plugins from all analyzed projects. LMMS derivatives are integrated separately for variety and are never merged. Merge only identical plugins, or plugins with the same engine, functions **and** preset format/contents across Mango + Lemon + LYNX + ML. Shared infrastructure is reused; different mechanics stay separate.
11. **Licensing:** the combined work is AGPL-3.0-or-later (`LICENSE`). Upstream GPL-3.0-or-later code and notices stay intact; the GPL text is kept in `LICENSE-GPL-3.0.txt` and provenance in `NOTICE`.
12. **Offline:** runtime network code is compile-time gated behind the off-by-default `online` feature. Dependencies are vendored in `vendor-offline/` so `cargo build --offline` works without a network.
13. **NES sources:** NES-VST 1.2 is a proprietary 32-bit Windows VST2 DLL with no licence file; study it and build an original native engine/UI (no redistribution). Magical8bitPlug2 is GPL-3.0 JUCE source; build its VST3 and host it as-is, keeping the original UI and notices.
