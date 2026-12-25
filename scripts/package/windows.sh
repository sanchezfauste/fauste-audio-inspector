#!/usr/bin/env bash
# Builds the installer for Windows (.msi) with a .sha256 next to it, in
# dist/, and prints where it is. Runs in Git Bash; needs cargo-about and the
# WiX Toolset v3 (candle and light in the path).
#
#   scripts/package/windows.sh [version]
set -euo pipefail

target=x86_64-pc-windows-msvc
root="$(cd "$(dirname "$0")/../.." && pwd)"
cd "${root}"
version="${1:-$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n1)}"
name="fauste-audio-inspector-${version}-x86_64.msi"

scripts/package-release.sh "${target}" "${version}" >&2

mkdir -p dist/staging
# Windows knows no pre-releases: 1.0.0-rc.1 installs as 1.0.0, and the
# release takes its place. Dashes, because Git Bash rewrites /options.
candle -nologo -arch x64 -dVersion="${version%%-*}" \
  -dStage="dist\\fauste-audio-inspector-${version}-${target}" -dPackaging=packaging \
  -out "dist\\staging\\main.wixobj" 'packaging\windows\main.wxs' >&2
light -nologo -ext WixUIExtension -spdb -out "dist\\${name}" "dist\\staging\\main.wixobj" >&2

(cd dist && sha256sum "${name}" > "${name}.sha256")
echo "${root}/dist/${name}"
