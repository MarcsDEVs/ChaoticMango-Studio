#!/usr/bin/env bash
# Analyze new Mango Studio upstream commits WITHOUT touching this branch.
#
# Why: the public repository is a fork of Mango Studio, and an upstream sync (or an
# accidental push of origin/main) can replace this tree with the pure Mango version.
# We never pull upstream directly. This script fetches it, records the range since the
# last accepted baseline, writes one patch per upstream commit (excluding protected
# identity/build files), and stops. A human chooses what to integrate.
#
# Usage:
#   tools/sync-mango.sh                 # fetch and analyze new upstream commits
#   tools/sync-mango.sh --accept <sha>  # record the upstream commit we integrated
#   tools/sync-mango.sh --baseline      # record the current upstream tip only
#   tools/sync-mango.sh --remote origin --branch main
#
# Nothing is merged, rebased, cherry-picked or pushed by this script.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

upstream_remote="${MANGO_REMOTE:-origin}"
upstream_branch="${MANGO_BRANCH:-main}"
baseline_file="${MANGO_BASELINE:-.mango-baseline}"
reports_dir="${MANGO_REPORTS:-upstream-reports}"
accept=""
record_baseline=0

usage() {
    sed -n '2,22p' "$0"
}

while [ $# -gt 0 ]; do
    case "$1" in
        --accept)
            accept="${2:-}"
            if [ -z "$accept" ]; then echo "sync: --accept needs a commit" >&2; exit 2; fi
            shift 2
            ;;
        --baseline) record_baseline=1; shift ;;
        --remote)
            upstream_remote="${2:-}"
            if [ -z "$upstream_remote" ]; then echo "sync: --remote needs a name" >&2; exit 2; fi
            shift 2
            ;;
        --branch)
            upstream_branch="${2:-}"
            if [ -z "$upstream_branch" ]; then echo "sync: --branch needs a name" >&2; exit 2; fi
            shift 2
            ;;
        -h|--help) usage; exit 0 ;;
        *) echo "sync: unknown option $1" >&2; exit 2 ;;
    esac
done

command -v git >/dev/null 2>&1 || { echo "sync: git is required" >&2; exit 1; }

echo "sync: fetching $upstream_remote/$upstream_branch (read-only)"
git fetch --no-tags "$upstream_remote" "$upstream_branch"
upstream="$(git rev-parse FETCH_HEAD)"
baseline="$(cat "$baseline_file" 2>/dev/null || true)"

if [ -n "$accept" ]; then
    if ! git cat-file -e "$accept^{commit}" 2>/dev/null; then
        echo "sync: $accept is not a commit" >&2
        exit 1
    fi
    if ! git merge-base --is-ancestor "$accept" "$upstream"; then
        echo "sync: $accept is not an ancestor of the fetched upstream tip" >&2
        exit 1
    fi
    printf '%s\n' "$accept" > "$baseline_file"
    echo "sync: baseline recorded: $accept"
    echo "sync: nothing was merged; commit .mango-baseline when you want the baseline kept"
    exit 0
fi

if [ -z "$baseline" ] || [ "$record_baseline" -eq 1 ]; then
    printf '%s\n' "$upstream" > "$baseline_file"
    echo "sync: baseline recorded: $upstream"
    echo "sync: re-run after upstream advances; this run did not merge anything"
    exit 0
fi

if ! git merge-base --is-ancestor "$baseline" "$upstream"; then
    cat >&2 <<EOF
sync: ERROR — the upstream history no longer contains the baseline.
  baseline: $baseline
  upstream: $upstream
The upstream branch was rewritten (force-push or a fresh history). Refusing to
analyze or merge: a direct pull here would lose Chaotic Mango work. Review the
upstream history by hand, then set a new baseline with --baseline.
EOF
    exit 1
fi

if [ "$baseline" = "$upstream" ]; then
    echo "sync: Mango upstream is unchanged since $baseline; nothing to integrate"
    exit 0
fi

stamp="$(date +%Y%m%d-%H%M%S)"
out="$reports_dir/$stamp"
mkdir -p "$out/patches"

range="$baseline..$upstream"
count="$(git rev-list --count "$range")"
git log --reverse --format='%h %ad %s' --date=short "$range" > "$out/commits.txt"
git diff --stat "$baseline" "$upstream" > "$out/diff-stat.txt"
git diff --name-status "$baseline" "$upstream" > "$out/files.txt"

# Identity, licence and build files are never imported by patch. They must be merged
# by hand so an upstream README/LICENSE/NOTICE can never replace ours silently.
protected=(
    README.md
    LICENSE
    LICENSE-GPL-3.0.txt
    NOTICE
    THIRD-PARTY-NOTICES.txt
    Cargo.toml
    Cargo.lock
    .github/
    .gitignore
    docs/STATUS.md
    docs/PLUGIN_DECISIONS.md
    docs/PLUGIN_REUSE_STUDY.md
    docs/LYNX_PLUGIN_MATRIX.md
    docs/IMPORT_BACKLOG.md
)
pathspec=()
for p in "${protected[@]}"; do
    pathspec+=(":(exclude)$p")
done

: > "$out/patches.list"
while read -r sha; do
    [ -n "$sha" ] || continue
    short="${sha:0:10}"
    subject="$(git show -s --format=%s "$sha")"
    slug="$(printf '%s' "$subject" | tr -cs 'A-Za-z0-9._-' '_' | cut -c1-60)"
    patch="$out/patches/$short-$slug.patch"
    git show --binary --format=email "$sha" -- . "${pathspec[@]}" > "$patch"
    if [ -s "$patch" ]; then
        printf '%s\n' "$patch" >> "$out/patches.list"
    else
        rm -f "$patch"
    fi
done < <(git rev-list --no-merges --reverse "$range")

cat > "$out/README.md" <<EOF
# Mango upstream analysis — $stamp

- Remote: \`$upstream_remote/$upstream_branch\`
- Baseline: \`$baseline\`
- Upstream tip: \`$upstream\`
- Commits in range: $count
- This branch: \`$(git branch --show-current)\`

**Nothing was merged, rebased or cherry-picked.**

## Read first

1. \`commits.txt\` — the upstream commits, oldest first.
2. \`diff-stat.txt\` — files changed between the baseline and the tip.
3. \`files.txt\` — added/modified/deleted files.
4. \`patches/\` — one patch per non-merge commit, already excluding the protected paths.

## How to integrate

Apply only the commits that matter, on a dedicated branch:

\`\`\`sh
git switch -c integrate-mango-$stamp
git apply --3way "$out/patches/<patch>"
cargo test --workspace --locked --offline -- --test-threads=1
\`\`\`

Or cherry-pick the upstream commit by hand and resolve the conflicts. Never merge
\`origin/main\` into \`chaotic-main\` directly.

After the work is integrated and tested, record the tip:

\`\`\`sh
tools/sync-mango.sh --accept $upstream
\`\`\`

## Protected paths (excluded from every patch)

$(printf -- '- `%s`\n' "${protected[@]}")

The protected files stay ours. If an upstream change to one of them is genuinely
wanted, merge that file by hand and keep the Chaotic Mango identity (README title,
Frankenstein note, AGPL LICENSE, NOTICE provenance).
EOF

echo "sync: $count upstream commit(s) analyzed"
echo "sync: report: $out/README.md"
echo "sync: patches: $out/patches/ ($(wc -l < "$out/patches.list" 2>/dev/null || echo 0) files)"
echo "sync: nothing was merged"
echo "sync: after integrating and testing: tools/sync-mango.sh --accept $upstream"
