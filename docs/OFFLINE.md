# Offline Build and Audit

Date: 2026-12-03

The default Chaotic Mango build has no runtime network path. Network features
exist only behind the off-by-default `online` Cargo feature.

## Feature gate

`crates/os-app/Cargo.toml`:

```toml
[features]
default = []
online = ["dep:ureq"]
```

`ureq` is optional. Without `online` it is not in the dependency tree:

```text
$ cargo tree -p os-app -e normal --offline | grep -i 'ureq|rustls|webpki'
(no output)
$ cargo tree -p os-app -e normal --features online --offline | grep -i ureq
├── ureq v2.12.1
```

## Gated modules

| Module | Default build | `online` build |
|---|---|---|
| `crates/os-app/src/freesound.rs` | Freesound root stays visible; search and preview say "disabled in this offline build"; already-cached previews still play | Searches freesound.org and downloads previews |
| `crates/os-app/src/yabridge.rs` | Using an already-installed yabridge still works; the installer refuses with "disabled in this offline build" | Downloads and installs yabridge from GitHub |

No updater or telemetry was found in the application crates. Folder-reveal
helpers use `xdg-open` locally and do not contact the network. `tools/os-bench`
uses `git` as a development tool only; it is not part of the DAW binary.

## Vendored dependencies

`vendor-offline/` holds every crate named by `Cargo.lock`, including the
`nih-plug` and `vst3-sys` git sources. `.cargo/config.toml` replaces the
crates.io and git sources with that directory. The patched cpal copy stays in
`vendor/cpal/` as before.

Regenerate after a dependency change:

```sh
cargo vendor --locked vendor-offline
# replace the [source.*] block in .cargo/config.toml with the config cargo prints
```

`nih-plug` asked for `micahrj/clap-sys` at the commit that became version
0.5.0; a `[patch."https://github.com/micahrj/clap-sys.git"]` entry uses the
identical crates.io release so one copy is vendored.

## Verification

```text
cargo build --workspace --locked --offline   # see docs/BASELINE.md for the result
cargo test --workspace --locked --offline
```

The optional `online` build is checked separately with:

```sh
cargo check -p os-app --features online
```

A network-namespace smoke test also runs the app with no network at all
(`unshare -n` is not permitted on this host; bubblewrap works):

```sh
bwrap --unshare-net --dev-bind / / --chdir "$PWD" timeout 8s ./target/debug/mangostudio
# exit 124: the app stayed up until the timeout, no network needed
```

`ldd target/debug/mangostudio` shows no TLS or curl shared libraries.

## Licence

The combined work is AGPL-3.0-or-later (`LICENSE`). The upstream GPLv3 text is
preserved in `LICENSE-GPL-3.0.txt`, provenance pins are in `NOTICE`, and
third-party notices and texts are in `THIRD-PARTY-NOTICES.txt`.
