#!/usr/bin/env bash
# Fail if this checkout no longer looks like Chaotic Mango Studio.
#
# The public repository is a fork of Mango Studio. Upstream syncs (or an accidental
# push of the upstream branch) can replace README/LICENSE/NOTICE with the pure Mango
# versions. This check is run by tools/publish.sh, by the identity CI workflow, and
# can be used as a pre-push hook:
#
#   tools/check-identity.sh
#
# It only reads files; it never changes the tree.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

fail=0
check_text() {
    local file="$1" needle="$2" what="$3"
    if [ ! -f "$file" ]; then
        echo "identity: missing $file" >&2
        fail=1
        return
    fi
    if ! grep -Fq "$needle" "$file"; then
        echo "identity: $file does not contain $what" >&2
        fail=1
    fi
}

check_text README.md "Chaotic Mango Studio" "the Chaotic Mango name"
check_text README.md "Frankenstein" "the Frankenstein architecture note"
check_text README.md "LYNX" "the LYNX integration credit"
check_text NOTICE "Chaotic Mango Studio" "the Chaotic Mango provenance note"
check_text LICENSE "GNU AFFERO GENERAL PUBLIC LICENSE" "the AGPL-3.0 licence text"
check_text LICENSE-GPL-3.0.txt "GNU GENERAL PUBLIC LICENSE" "the upstream GPL licence text"

for doc in docs/LYNX_PLUGIN_MATRIX.md docs/IMPORT_BACKLOG.md docs/PLUGIN_DECISIONS.md docs/STATUS.md; do
    if [ ! -f "$doc" ]; then
        echo "identity: missing $doc" >&2
        fail=1
    fi
done

# Also check the committed tree, not only the working copy: a bad commit should not be
# published even if the working tree has been fixed by hand.
if git rev-parse --verify HEAD >/dev/null 2>&1; then
    for spec in "README.md:Frankenstein" "NOTICE:Chaotic Mango Studio"; do
        file="${spec%%:*}"
        needle="${spec#*:}"
        blob="$(git show "HEAD:$file" 2>/dev/null || true)"
        case "$blob" in
            *"$needle"*) ;;
            *)
                echo "identity: HEAD:$file does not contain $needle" >&2
                fail=1
                ;;
        esac
    done
fi

if [ "$fail" -ne 0 ]; then
    echo >&2
    echo "This is not the Chaotic Mango branch (or an upstream sync overwrote it)." >&2
    echo "Restore with: git fetch chaotic main && git reset --hard chaotic/main" >&2
    echo "Then publish with: tools/publish.sh --force" >&2
    exit 1
fi

echo "identity: ok — Chaotic Mango Studio, AGPL-3.0-or-later, Frankenstein architecture"
