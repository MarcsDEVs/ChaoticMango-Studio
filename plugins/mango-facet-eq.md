# Mango Facet EQ — Spec

Date: 2026-12-04
Status: ported (Tier 1 LYNX import)

## Source
LYNX SHARE **Facet EQ** — precision 8-band parametric EQ with per-band dynamics, zero-latency / natural-phase / linear-phase modes, and a live spectrum analyser. Clean-room Rust reimplementation; no LYNX code or presets copied.

## Plugin
- Crate: `plugins/mango-facet-eq`
- Name: `Mango Facet EQ`
- Vendor: `Mango Studio`
- Formats: VST3 + CLAP (linked into the app and into `tools/bundle-plugins`)
- Class ID: `MangoFacetEq01`

## Parameters (per band 1..8, plus global)
| Param | Range | Default | Notes |
|---|---|---|---|
| phase mode | 0..2 | 0 | 0=zero latency, 1=natural (~320 samples), 2=linear (~4608 samples) |
| bandN type | 0..15 | 0 (Bell) | Bell, LShelf, HShelf, LC6/12/24/48/96, HC6/12/24/48/96, Notch, BandPass, Tilt |
| bandN freq | 20..20000 Hz | 1000*(N) | Logarithmic |
| bandN gain | -24..24 dB | 0 dB | |
| bandN Q | 0.1..10 | 1.0 | |
| bandN dyn | off/on | off | Per-band dynamics envelope |
| bandN thresh | -60..0 dB | 0 dB | Dynamics threshold |
| bandN range | -24..24 dB | 0 dB | Dynamics range (expander >0, compressor <0) |
| bandN attack | 0.1..1000 ms | 10 ms | |
| bandN release | 1..2000 ms | 100 ms | |
| bandN detect | 0..1 | 0 (input) | Detector source |

## Editor
Native `os_ui`/`os_plugkit` editor, 900×520:
- Header: "LYNX Facet EQ" badge, phase mode tabs (Zero / Natural / Linear).
- 8 band rows: number, type knob + label, freq/gain/Q knobs + value readouts, DYN toggle, four small dynamics knobs (thresh/range/attack/release).

## Real-time safety
Zero allocations in the audio callback: pre-allocated biquad state, atomic parameters, envelope follower with fixed coefficients. Editor runs on the UI thread only.

## Tests
- `cargo test -p mango-facet-eq --lib` — filter coefficient sanity, dynamics envelope settles, parameter round-trip.
- The app smoke test opens the editor and scans the plugin.

## Next
None — first LYNX Tier 1 port complete. Next Tier 1: Apex Limiter.
