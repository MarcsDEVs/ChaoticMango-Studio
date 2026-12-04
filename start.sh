#!/usr/bin/env bash
# Start Mango Studio from this checkout. Everything is local and offline.
#
#   ./start.sh                       release build, then the DAW
#   ./start.sh project.flp           open a project
#   MANGO_PROFILE=debug ./start.sh   debug build (faster compile, slower audio)
#
# The app and its built-in plugins are compiled by Cargo; the standalone plugin
# bundles are not installed here (run `cargo run -p bundle-plugins --release --
# --install` for that). Extra arguments are passed to the app.

set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$here/ChaoticMango-Studio"

echo "==> Mango Studio: checking Cargo..."
if ! command -v cargo >/dev/null 2>&1; then
    echo "start.sh: cargo was not found in PATH" >&2
    exit 1
fi

profile="${MANGO_PROFILE:-release}"
case "$profile" in
    release)
        echo "==> Mango Studio: building release (first run can take a few minutes)..."
        cargo build --release -p os-app --offline
        echo "==> Mango Studio: build finished, opening the DAW..."
        exec ./target/release/mangostudio "$@"
        ;;
    debug)
        echo "==> Mango Studio: building debug..."
        cargo build -p os-app --offline
        echo "==> Mango Studio: build finished, opening the DAW..."
        exec ./target/debug/mangostudio "$@"
        ;;
    *)
        echo "start.sh: MANGO_PROFILE must be 'release' or 'debug'" >&2
        exit 2
        ;;
esac
