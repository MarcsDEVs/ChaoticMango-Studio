#!/usr/bin/env bash
# Copyright (C) 2026 Chaotic Mango contributors
# SPDX-License-Identifier: GPL-3.0-or-later
# This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

# Build the real Vital VST3 as Mango Spectral, offline, and install it for Chaotic Mango Studio.
# The Vital source is a reference tree outside this repository:
#   DAW/third_party/vital  (GPL-3.0, https://github.com/mtytel/vital)
# The local patch removes the online auth/cloud links, changes the display name to
# Mango Spectral/Mango Studio, and avoids the missing legacy VST2 SDK header.
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
vital="${VITAL_SRC:-$here/../../third_party/vital}"

if [ ! -d "$vital" ]; then
    echo "Vital source not found at: $vital" >&2
    echo "Set VITAL_SRC=/path/to/vital and run again." >&2
    exit 1
fi

echo "==> Applying the Mango Spectral branding/auth patch..."
if git -C "$vital" apply --check "$here/patches/vital-mango-spectral.patch" 2>/dev/null; then
    git -C "$vital" apply "$here/patches/vital-mango-spectral.patch"
elif git -C "$vital" apply --reverse --check "$here/patches/vital-mango-spectral.patch" 2>/dev/null; then
    echo "    patch already applied"
else
    echo "The Vital tree has other changes; applying with patch --forward." >&2
    patch -d "$vital" -p1 --forward < "$here/patches/vital-mango-spectral.patch"
fi

echo "==> Building Vital VST3 (Release)..."
make -C "$vital/plugin/builds/linux_vst" -j"$(nproc)" \
    CONFIG=Release VST3 CPPFLAGS='-DJUCE_VST3_CAN_REPLACE_VST2=0'

src="$vital/plugin/builds/linux_vst/build/Vial.vst3"
dest="$HOME/.vst3/Mango Spectral.vst3"
if [ ! -d "$src" ]; then
    echo "VST3 build output not found: $src" >&2
    exit 1
fi

echo "==> Installing $dest"
rm -rf "$HOME/.vst3/Vial.vst3"
rm -rf "$dest"
cp -R "$src" "$dest"
# os-vst3 derives the module name from the bundle folder name.
module_dir="$dest/Contents/x86_64-linux"
if [ -f "$module_dir/Vial.so" ]; then
    mv "$module_dir/Vial.so" "$module_dir/Mango Spectral.so"
fi

echo "Done. Restart Chaotic Mango Studio; the plugin appears as 'Mango Spectral' (manufacturer Mango Studio)."
