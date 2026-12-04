# Upstream Sync — Taking New Mango Work Without Losing Chaotic Mango

Date: 2026-12-04
Status: **mandatory workflow** for every Mango Studio update.

## The problem

The public repository (`MarcsDEVs/ChaoticMango-Studio`) is a fork of Mango Studio. Its
`main` branch can be reset to the pure upstream branch (`apikun/Mango-Studio`). When that
happens, the README, LICENSE and NOTICE go back to the Mango versions and the work that
was already published appears to vanish. It happened once: `main` was reset from
`1770a018` (Chaotic Mango) to `72d272b6` (pure Mango merge).

The cause is outside this repository: a fork sync, an upstream mirror, a bot, or a manual
`git push origin main`. We cannot disable that from the code. We can make it **visible**,
**recoverable** and **impossible to do by accident from this checkout**.

## The rule

**Never pull, merge or rebase `origin/main` into `chaotic-main` directly.**

Use the upstream only as a source of patches:

```sh
# 1. Analyze new upstream commits. This only fetches and writes a report.
tools/sync-mango.sh

# 2. Read the report.
less upstream-reports/<timestamp>/README.md

# 3. Integrate the commits you want on a dedicated branch.
git switch -c integrate-mango-<timestamp>
git apply --3way upstream-reports/<timestamp>/patches/<patch>
cargo test --workspace --locked --offline -- --test-threads=1

# 4. After the integration is tested, record the upstream tip.
tools/sync-mango.sh --accept <upstream-sha>

# 5. Publish our branch (refuses a dirty or non-Chaotic tree; --force restores main).
tools/publish.sh --force --tag
```

## What each script does

| Script | What it does | What it never does |
|---|---|---|
| `tools/sync-mango.sh` | Fetches upstream, lists commits, writes one patch per commit, excludes protected paths, records `.mango-baseline` | Merge, rebase, cherry-pick, apply, push |
| `tools/check-identity.sh` | Verifies README (Chaotic Mango + Frankenstein + LYNX), AGPL LICENSE, NOTICE, key docs, and the same in `HEAD` | Change files |
| `tools/publish.sh` | Checks identity and a clean tree, pushes `chaotic-main`, requires `--force` to overwrite a foreign `main`, verifies the remote README/LICENSE, optionally tags | Touch upstream or merge anything |

## Protected paths

The sync script never puts these into a patch:

- `README.md`
- `LICENSE`, `LICENSE-GPL-3.0.txt`
- `NOTICE`, `THIRD-PARTY-NOTICES.txt`
- `Cargo.toml`, `Cargo.lock`
- `.github/`, `.gitignore`
- `docs/STATUS.md`, `docs/PLUGIN_DECISIONS.md`, `docs/PLUGIN_REUSE_STUDY.md`
- `docs/LYNX_PLUGIN_MATRIX.md`, `docs/IMPORT_BACKLOG.md`

If a real upstream improvement to one of these is wanted, merge that file by hand and keep
the Chaotic Mango identity: the AGPL-3.0-or-later combined-work licence, the Frankenstein
architecture note, the complete credits, and the LYNX/ML/LMMS integration notes.

## Recovery if the remote resets again

```sh
# The local branch is the source of truth.
git fetch chaotic chaotic-main
git switch chaotic-main
git reset --hard chaotic/chaotic-main

# Restore main and verify what GitHub actually serves.
tools/publish.sh --force --tag
```

The published commit also has dated tags (`chaotic-stable-2026-12-04`,
`chaotic-<timestamp>` from `publish.sh --tag`). Tags survive a branch reset, so a published
tree can always be recovered even if `main` is overwritten.

## Guard rails already in place

1. `tools/check-identity.sh` fails if the README, LICENSE, NOTICE or key docs are not ours.
2. `tools/publish.sh` refuses to overwrite `main` without `--force`, then verifies the
   remote **after** the push (not just the local branch).
3. The identity GitHub workflow (`.github/workflows/identity.yml`) runs the same check on
   every push to `main`/`chaotic-main` and on pull requests. A reset makes CI red instead of
   failing silently.
4. `.mango-baseline` records the upstream commit we last integrated (`72d272b6`), so the
   next sync starts from the right point and detects an upstream force-push.
5. `chaotic-main` is pushed as a second branch and dated tags are pushed with every
   `publish.sh --tag`, so `main` is a convenience, not the only copy.

## What to do on GitHub

If the repository is a fork with an automatic upstream sync, disable that sync in the
repository settings (or detach the fork / create a fresh non-forked repository and push
`chaotic-main` there). The scripts protect the local checkout and make a reset obvious, but
they cannot change GitHub's fork settings from this machine.
