# LYNX SHARE Project Compatibility — Reuse Plan (Queued)

Date: 2026-12-04
Status: **queued**, not implemented.

Goal: open LYNX SHARE projects and the formats LYNX SHARE opens, with the same import report and
missing-file behaviour, so a LYNX project can move into Mango without losing tracks, clips,
instruments, effects, automation, samples or plugin states.

Reference: <https://github.com/Ka1-S/LYNX-SHARE#opens-your-projects>
Local source: `research/lynx-latest/` (and `lynx-share/`), AGPL-3.0.
Important: this is a plan, not copied code. LYNX SHARE's importers are clean-room C++/JUCE; the
Mango implementation should be a Rust port of the behaviour, or an optional isolated AGPL helper.

## What LYNX SHARE opens

| Format | LYNX behaviour | What Mango needs |
|---|---|---|
| `.lynx` (JSON) | Native format, versioned JSON, autosave | The compatibility baseline; map `Song` to `os-model` |
| `.flp` / zipped `.flp` | Channels, samples, patterns, every arrangement, automation, mixer, native plugins and settings | Reuse Mango's `crates/os-flp` parser + port path/roots/report |
| `.als` (Live 11/12) | Tracks, clips, warp, groups, returns, automation, racks, Live devices | XML/gzip reader + device mapping |
| `.dawproject` | Tracks, folders, clips, notes, audio/warps, automation, tempo, markers, mixer, VST3/VST2/CLAP states | ZIP + `project.xml` + plugin-state mapping |
| `.flm` (FL Mobile) | Partial import; arrangement, samples, kits, instruments, effects, automation, chords | Own parser; report losses |
| `.band` (GarageBand) | Partial import; tracks, MIDI/audio regions, tempo/key/levels/pan/mute | Simple-layout mapping |
| `.blx` (BandLab) | Partial; tracks, regions, loops, tempo/key/levels, automation, common effects | Simple-layout mapping |
| `.mod/.xm/.s3m/.it` | Partial; instruments, patterns, order list, speed/tempo, note volume/pan/delay/cut | Tracker importer + Tracker view |
| `.mid` | Notes into the Piano Roll or the song | Mango already has SMF support (`os-smf`) |
| DirectWave `.dwp/.dwb`, GigaStudio `.gig`, Kontakt `.ncw` | Instruments/samples | Sampler imports; `.nki` needs Kontakt as a plugin |
| Missing samples | Missing files window + import report | Reuse the same report model and UI |

## Reusable design pieces (behaviour, not code)

### 1. A common import target model

LYNX converts every format into one `Song`: channels, patterns, Playlist tracks/clips, mixer inserts,
effects, automation, samples, plugin references and project info. Mango should do the same with
`os-model`/`os-engine` types. This avoids one importer inventing a different project shape.

Mango equivalent layers:
- `os_model::Song` (or the app's project model) as the target.
- `os_flp` for FL Studio parsing.
- `os_smf` for MIDI.
- `os_engine::sample` for sample loading and missing-file handling.
- A new `os_import` crate (planned) that owns format detection and the common report.

### 2. Input detection and dispatch

LYNX detects each format by signature/content (`isAlsData`, `isDawProjectData`, `flp::parse`, the
`.lynx` JSON version). Mango should have a single `detect(bytes, extension) -> Format` and dispatch to
the right importer. Never trust the extension alone.

### 3. Import options

LYNX's `FlpImportOptions` is a good contract to mirror:

- `project_folder` — look for relative samples next to the project.
- FL path roots (`%FLStudioFactoryData%`, `%FLStudioData%`, `%FLStudioUserData%`,
  `%ILSharedData%`, `%FLStudioDownloadsData%`, home) and `resolveFlPath`.
- `file_exists`, `read_file`, `sample_frames`, `sample_seconds`, `save_embedded` callbacks, so the
  importer has no hard dependency on the UI or the file system.
- `relocations` — samples the user located manually.
- `report` — the shared import report.
- Format-specific flags (`three_osc_as_synth`, `fpc_as_pads`, `session_on_playlist`,
  `drum_pads_as_channels`, etc.). Mango should expose equivalents as import settings, not hard-code
  one workflow.

### 4. Import report

LYNX's `FlpImportReport` categories are the model to copy:

- `converted` — truly converted.
- `approximated` — approximated by an internal engine.
- `unsupported` — no equivalent.
- `not_reproduced` — automation, clip data, grooves, scenes, MIDI/note effects, project info,
  silent channels, etc.
- `dropped_effects` — effects with no equivalent, removed from the mixer.
- `partial_effects` — kept but approximated or partly reproduced.
- `missing_samples` / `relocated_samples`.
- `missing_files` — the samples and which channels/effects use them.
- `relocated_files` — saved path → the copy found on this machine.

Mango should show the same categories in a "Last import report" window, with counts and per-item
details.

### 5. Missing files and relocation

LYNX leaves a missing sample out of the channel and lists it with the channels/effects that use it,
then lets the user relocate it and re-runs the import with `relocations`. Mango should reuse the
same idea with `os_engine::sample`: a missing-file window, per-channel references, and a re-scan
after relocation.

### 6. Plugin mapping and fallback

LYNX maps FL/Live native devices to its own engines and carries third-party VST2/VST3/CLAP states
through. Mango already has a native host and `os-vst3`/`os-clap`. The import layer needs:

- A plugin descriptor map: source plugin name/id → Mango built-in plugin or hosted plugin.
- State transfer: VST2 `.fxp/.fxb`, VST3 `.vstpreset`, CLAP state, FL wrapper records.
- A "missing plugin" policy: keep the slot, mark it, and restore settings when the plugin appears.
- A fallback table, similar to LYNX's `PLUGIN_FALLBACK.md`, but for Mango engines.

### 7. Track import

LYNX's `TrackImport` (File › Import › Tracks from another project) reads any supported project into
a `Song`, lists its tracks, and copies selected tracks with their clips/channels/patterns/inserts/
automation. Mango should expose the same command after the first importer works; it is also a good
way to test the import model without replacing the open project.

### 8. Native `.lynx` JSON and project safety

LYNX's `.lynx` is versioned JSON (`ProjectFile::currentVersion`, `savedBy`, `ProjectSafety`). Mango
should:

- Define a versioned JSON schema for its own project.
- Read LYNX `.lynx` by mapping its `Song` fields (channels, patterns, clips, mixer, automation,
  plugins, samples, markers, tempo, window layout) to Mango's model.
- Detect newer LYNX versions and warn about fields this build may drop.
- Keep autosave/atomic-save and a "save a copy for an older version" path where feasible.
- Never modify the original file; import writes a Mango project.

## Implementation options

### Option A — clean-room Rust port (preferred)

Port the behaviour of `FlpImport`, `AlsImport`, `DawProject`, `FlmImport`, `BandImport`,
`BlxImport`, `ModuleImport`, `MidiImport`, `TrackImport` and `ProjectFile` to a new `os-import`
crate. Reuse only concepts and test fixtures; no JUCE/C++ dependency. This keeps Mango's offline,
single-binary architecture and avoids a second build system.

### Option B — optional AGPL helper process

Build LYNX SHARE's importers as a small command-line converter (`lynx-import file -> JSON/Song`)
and invoke it offline from Mango, reading the result into `os-model`. LYNX is AGPL-3.0; Mango is
AGPL-3.0-or-later, so the combined work is license-compatible if notices and source are kept. The
helper must be optional and isolated: no GUI, no network, no shared memory, a fixed JSON schema.
Use this only if a format proves too costly to port and full compatibility is required sooner.

Recommendation: **A for `.lynx`, `.flp`, `.dawproject` and MIDI; B only as a temporary bridge for a
format whose importer is too large**, then replace it with a Rust port.

## Phased queue

1. **Phase 0 — project model + `.lynx`**: define the versioned Mango project JSON, map LYNX `Song`
   fields, add round-trip tests. This is the "full compatibility" baseline.
2. **Phase 1 — `.flp`**: reuse `crates/os-flp`; port FL path roots, missing samples, report and
   plugin state mapping. Mango already opens `.flp`, so this is mostly fidelity and report work.
3. **Phase 2 — `.dawproject` and `.als`**: ZIP/XML and gzip/XML readers, device mapping, automation,
   clip grid/scenes, plugin states, report.
4. **Phase 3 — `.flm`, `.band`, `.blx`, tracker modules**: partial importers with explicit loss
   reports; Simple-layout mapping.
5. **Phase 4 — UI**: "Last import report", missing files window, import settings, track import,
   plugin fallback/restore.
6. **Phase 5 — export back**: `.flp`, `.als`, `.dawproject`, `.flm` where LYNX supports it, with a
   loss report.

## Tests

- Golden `.lynx` JSON fixtures: read → model → write → read, field by field.
- `.flp` fixtures already used by `os-flp`; compare track/channel/pattern counts and note data.
- DAWproject fixtures from the public XSD examples; Live/GarageBand/BandLab fixtures from
  permissively licensed or user-owned files only.
- Missing-file tests: path roots, case-insensitive lookup, relocation, report counts.
- Plugin-state tests: VST2 `.fxp`, VST3 `.vstpreset`, CLAP state round-trip.
- A report snapshot test: every category has a stable count and a readable line.

## Queue entry

Add to `docs/STATUS.md` under M8/packaging or a new compatibility milestone:

> **LYNX project compatibility (queued)** — port LYNX SHARE's project-open behaviour for `.lynx`,
> `.flp`, `.als`, `.dawproject`, `.flm`, `.band`, `.blx`, tracker modules and MIDI, with the same
> import report, missing-file relocation, plugin fallback and track import. Plan:
> `docs/LYNX_PROJECT_COMPAT.md`. This is separate from plugin merging; LMMS derivatives stay
> separate.
