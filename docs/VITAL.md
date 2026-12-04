# Vital — Integration Notes

Date: 2026-12-04 (updated)
Source: `third_party/vital` at `636ca0ef517a` (mtytel/vital)
Plugin: **Mango Spectral** (real Vital VST3 build); legacy headless wrapper: `mango-spectral`

## Current integration (2026-12-04): real Vital VST3, renamed Mango Spectral

The default plugin is now the **real Vital VST3 editor**, built from the GPLv3 source and renamed
**Mango Spectral**. It is an external VST3 scanned from the user's `~/.vst3` folder, so it uses
Vital's actual skin and full UI rather than a recreation. The former headless `mango-spectral`
wrapper and its native editor remain in the tree as an offline fallback/experiment but are no longer
registered as the built-in plugin.

Build notes (local, offline; source in `/home/marcszim/Projects/DAW/third_party/vital`):

```sh
cd third_party/vital/plugin/builds/linux_vst
# Makefile changes: -DNO_AUTH=1, REQUIRE_AUTH=0, drop the firebase/libsecret links,
# and build with -DJUCE_VST3_CAN_REPLACE_VST2=0 to avoid the missing VST2 SDK header.
make -j"$(nproc)" CONFIG=Release VST3 CPPFLAGS='-DJUCE_VST3_CAN_REPLACE_VST2=0'
# Rebrand (source edits): JucePlugin_Name "Mango Spectral", manufacturer "Mango Studio",
# projectName/companyName likewise, no vital.audio URLs or Vital presets.
cp -R build/Vial.vst3 "$HOME/.vst3/Mango Spectral.vst3"
```

The bundle's descriptor is `Mango Spectral` / `Mango Studio`; the VST3 class id is stable for the
built binary. The plugin loads, activates, reports an editor and 2,852 parameters. The app's VST3
scanner lists it after a restart.

Trademark/licence: Vital's source is GPL-3.0; the upstream README forbids using the names `Vital`,
`Vital Audio`, `Tytel` or `Matt Tytel` for builds. This integration therefore uses **Mango Spectral**
and does not redistribute Vital's factory presets or connect to vital.audio.

Related community forks worth reusing from (studied, not vendored): `buchenberg/vial` (CMake build,
auth/cloud removal, branding removal), `santismo/VialChef`, `asanielofficial/vialfx` and
`da7inci/siwo-synth-pro`. They confirm the practical path: keep the GPL engine/UI, replace the
branding, and remove the online account/update paths.

## Old headless path (kept for reference)

This was the first path: keep Vital's DSP behind a C ABI, wrap it in the Mango Rust/nih-plug host,
and draw a native approximation of Vital's editor. It is no longer the default; the real VST3 above
is used instead. Do not call `vital.audio` or redistribute Vital presets in either path.

## Headless build (spike)

Vital already ships a headless target. Installed `libcurl4-openssl-dev` (its only missing system
dependency), then:

```sh
cd third_party/vital
make headless_server CONFIG=Release
```

Products:

- `headless/builds/linux/build/vital` (3.5 MB)
- A WAV render works:

```sh
./headless/builds/linux/build/vital -o /tmp/opencode/vital-headless.wav -l 1 -m C3
```

The one-second C3 render is 57,344 frames at 44.1 kHz with peak **0.3606**.

The headless target uses JUCE's non-UI core/audio modules and `HeadlessSynth` (a `SynthBase` with no
GUI); no editor or JUCE window is instantiated.

## C ABI spike

`mango-studio/third_party/vital-bridge/vital_c_api.{h,cpp}` wraps `HeadlessSynth`:

- create/destroy;
- note on/off and all-notes-off through `SoundEngine`;
- planar `vital_process` (`left`/`right`, caller's `frames`);
- preset load/save through `SynthBase::loadFromFile`/`saveToFile`;
- control enumeration (`getControls()` + `Parameters::getDetails`) and get/set by name.

The wrapper compiles against the headless source tree. Rebuild the objects with `CXXFLAGS=-fPIC
-fno-lto`, archive them with the shim, and the C ABI renders audio:

```text
VITAL_ABI controls=772
VITAL_ABI peak=0.358783
```

Vital's internal buffers are sized for 64-frame blocks; the C ABI chunks larger host blocks at 64
frames, so a 256-frame block works. The full JSON state (`saveToJson`/`loadFromJson`) is exposed too.

## Rust layer

- `crates/os-vital-sys` builds the headless target if needed, compiles the bridge, archives the
  shim plus the eight non-main Vital/JUCE objects, and exposes a safe `VitalEngine` (notes,
  process, JSON state, preset load/save, 772 controls with ranges).
- `plugins/mango-spectral` is the nih-plug wrapper. Its persistent `vital-state` field stores the
  full JSON; the CLAP host test loads the plugin, sounds, saves **181,064 bytes**, restores into a
  second instance and sounds.
- Its editor follows Vital's standard layout: oscillator pages with a wavetable display, sample,
  filters, envelopes, LFOs, effects, modulation, voice and an All page; edits use a fixed-size queue.
  The All page is a searchable browser over all 772 controls. Edits are mirrored into a persistent
  `vital-overrides` JSON map and replayed after the saved state on load.
- The headless wrapper is **no longer registered as the built-in Vital**. The canonical plugin is
  the external real VST3 **Mango Spectral**; `OLD_NAMES` maps a project's former `Vital` /
  `Mango Spectral` entry to it. The wrapper crate stays for offline fallback and tests. The debug
  app was `338,721,864` bytes; `libmango_spectral.so` is ~40.2 MB.

## Integration plan

1. Null test against the headless render for the same preset, note and block sizes.
2. Verify preset load/save and JSON state round-trip on a few factory patches.
3. Keep the official VST3 fallback unused unless the editor/preset path cannot meet the timebox.

If this path cannot keep presets/state and audio bit-compatible within the agreed timebox, the
documented fallback is hosting the official VST3; that has not been used.

## Host-side editor compatibility (2026-12-04)

The real VST3 editor is hosted by `os-vst3` and embedded in the app's X11/Windows editor
frame. What the host does for Vital specifically:

- **Content scale after attach.** `IPlugViewContentScaleSupport::set_scale_factor` is called
  before the view is attached (so the editor opens at its final DPI size) and again after attach,
  because JUCE editors such as Vital may only take the scale once they have a native window.
  The call is absolute, not a second scaling step.
- **Real size first.** The frame is created at a provisional 560x437 only to host the view; the
  editor's reported size is applied before fitting, so a 1400x820 Vital editor is never drawn
  into the provisional area (that was the "controls missing / not responsive" bug).
- **Resize support.** `IPlugView::canResize` is honored: a resizable editor gets frame edges and a
  maximize/restore button. `resize_editor` calls `checkSizeConstraint` first, so Vital's fixed
  aspect ratio and minimum size are respected.
- **Fit to the work area.** On Linux, a freshly opened resizable editor larger than the monitor's
  work area is shrunk to fit before the frame is fitted to it (`fit_resizable`/`fit_in`).
- **Focus.** The plugin editor is an X11 child window; a click gives it the keyboard, and
  `focus_main` returns the keyboard to the app when a frame closes or the main window is clicked.
- **Scale.** X11 frames share the main window's scale when the app has an X11 owner; a native
  Wayland main window uses the X server's scale because the compositor scales XWayland surfaces.

**Moving and sizing the window.** Ctrl+left-drag anywhere in the editor moves the plugin frame, so
a Vital window whose title bar is above the screen can still be recovered. Ctrl+Alt+Arrows nudge
it and Ctrl+Alt+M snaps it into the work area. A resizable editor opens at most at 75% of the
monitor's work area, so Vital's 1400x820 default no longer covers a small screen; drag the frame
edges or use maximize/restore for another size.

Known limitations: the VST3 editor is an X11 window (no native Wayland embedding), the frame is
not scrollable, and an editor whose minimum size is larger than the monitor will still overflow.
Maximize/restore is the escape hatch.
