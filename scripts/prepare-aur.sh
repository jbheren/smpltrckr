#!/usr/bin/env bash
# Prepares the AUR package folder packaging/aur/smpltrckr-bin/ from packaging/arch/:
# real files instead of links (cp -L), the local-only comment dropped, a fresh .SRCINFO.
# Nothing is pushed: publishing to the AUR is JB's call (see docs/release-0.2.0.md).
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
src=$root/packaging/arch
out=$root/packaging/aur/smpltrckr-bin

mkdir -p "$out"
cp -L "$src/smpltrckr.desktop" "$src/smpltrckr.svg" "$src/smpltrckr-256.png" "$out/"
# The AUR copy keeps the maintainer line and drops the comment meant for the local package.
awk 'NR == 1 || !/^#/' "$src/PKGBUILD" >"$out/PKGBUILD"
(cd "$out" && makepkg --printsrcinfo >.SRCINFO)
echo "AUR folder ready: $out"
