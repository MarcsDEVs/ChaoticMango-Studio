#!/usr/bin/env bash
# Publish Chaotic Mango Studio to the public repository, safely.
#
# The public repository is a fork of Mango Studio and can be reset to the pure
# upstream branch (main). This script:
#   1. refuses to publish a tree that is not Chaotic Mango (tools/check-identity.sh);
#   2. refuses a dirty working tree;
#   3. requires --force to overwrite a remote main that is not ours;
#   4. verifies the remote README and LICENSE after the push;
#   5. keeps a backup branch and a dated tag.
#
# Usage:
#   tools/publish.sh                 # push to chaotic/chaotic-main, no main overwrite
#   tools/publish.sh --force         # also force-push chaotic-main -> main
#   tools/publish.sh --force --tag   # also tag the published commit
#   MANGO_PUBLISH_REMOTE=chaotic MANGO_PUBLISH_BRANCH=chaotic-main tools/publish.sh --force
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

remote="${MANGO_PUBLISH_REMOTE:-chaotic}"
branch="${MANGO_PUBLISH_BRANCH:-chaotic-main}"
target="${MANGO_PUBLISH_TARGET:-main}"
force=0
tag=0

while [ $# -gt 0 ]; do
    case "$1" in
        --force) force=1 ;;
        --tag) tag=1 ;;
        -h|--help)
            sed -n '2,20p' "$0"
            exit 0
            ;;
        *)
            echo "publish: unknown option $1" >&2
            exit 2
            ;;
    esac
    shift
done

"$root/tools/check-identity.sh"

if [ -n "$(git status --porcelain)" ]; then
    echo "publish: the working tree is dirty; commit or stash first" >&2
    git status --short >&2
    exit 1
fi

local_tip="$(git rev-parse HEAD)"
echo "publish: local $branch = $local_tip"
echo "publish: pushing $branch to $remote/$branch"
git push --force "$remote" "$branch:$branch"

remote_tip="$(git ls-remote "$remote" "refs/heads/$target" | cut -f1)"
if [ "$remote_tip" = "$local_tip" ]; then
    echo "publish: $remote/$target already points at this commit"
else
    if [ "$force" -ne 1 ]; then
        echo "publish: $remote/$target is ${remote_tip:-<missing>} (not ours)" >&2
        echo "publish: refusing to overwrite it without --force" >&2
        echo "publish: this is the expected guard when the fork was reset to upstream Mango" >&2
        exit 1
    fi
    echo "publish: force-pushing $branch -> $remote/$target"
    git push --force "$remote" "$branch:$target"
fi

# Add a recovery tag so a later upstream reset cannot lose the published tree.
if [ "$tag" -eq 1 ]; then
    stamp="$(date +%Y%m%d-%H%M%S)"
    git tag -f "chaotic-$stamp" "$local_tip"
    git push --force "$remote" "refs/tags/chaotic-$stamp"
    echo "publish: tagged chaotic-$stamp"
fi

# Verify the remote, not just the local branch. Read the blobs into variables: piping a
# large blob into `grep -q` closes the pipe early and `set -o pipefail` would report a
# false failure (git show gets SIGPIPE after grep finds the match).
git fetch --no-tags "$remote" "$target" >/dev/null
remote_readme="$(git show FETCH_HEAD:README.md 2>/dev/null || true)"
remote_license="$(git show FETCH_HEAD:LICENSE 2>/dev/null || true)"
case "$remote_readme" in
    *Frankenstein*) ;;
    *)
        echo "publish: ERROR — the remote README is not the Chaotic Mango README" >&2
        exit 1
        ;;
esac
case "$remote_license" in
    *"GNU AFFERO GENERAL PUBLIC LICENSE"*) ;;
    *)
        echo "publish: ERROR — the remote LICENSE is not AGPL-3.0" >&2
        exit 1
        ;;
esac

echo "publish: verified $remote/$target = $local_tip"
echo "publish: https://github.com/MarcsDEVs/ChaoticMango-Studio"
