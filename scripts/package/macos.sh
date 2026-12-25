#!/usr/bin/env bash
# Builds "Fauste Audio Inspector.app" for Apple silicon and Intel in one, and
# packs it in a .dmg with a .sha256 next to it, in dist/. Prints where it is.
# Runs on macOS; needs cargo-about.
#
#   scripts/package/macos.sh [version]
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
cd "${root}"
version="${1:-$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n1)}"
dist="${root}/dist"
work="${dist}/staging/macos"
image="${work}/image"
app="${image}/Fauste Audio Inspector.app"
dmg="${dist}/fauste-audio-inspector-${version}-macos-universal.dmg"

# The oldest system of Info.plist, for the parts in C too.
export MACOSX_DEPLOYMENT_TARGET=11.0

stages=()
for target in aarch64-apple-darwin x86_64-apple-darwin; do
  rustup target add "${target}" >&2
  scripts/package-release.sh "${target}" "${version}" >&2
  stages+=("${dist}/fauste-audio-inspector-${version}-${target}")
done

rm -rf "${work}"
mkdir -p "${app}/Contents/MacOS" "${app}/Contents/Resources"
for program in fauste-audio-inspector fauste-inspect; do
  lipo -create -output "${app}/Contents/MacOS/${program}" \
    "${stages[0]}/${program}" "${stages[1]}/${program}"
done
cp -R "${stages[0]}/licenses" "${app}/Contents/Resources/"
cp LICENSE NOTICE "${app}/Contents/Resources/licenses/"
# The system wants numbers alone.
sed "s/@VERSION@/${version%%-*}/g" packaging/macos/Info.plist > "${app}/Contents/Info.plist"
iconset="${work}/icon.iconset"
mkdir -p "${iconset}"
for n in 16 32 128 256 512; do
  cp "packaging/icons/${n}.png" "${iconset}/icon_${n}x${n}.png"
  cp "packaging/icons/$((n * 2)).png" "${iconset}/icon_${n}x${n}@2x.png"
done
iconutil -c icns -o "${app}/Contents/Resources/icon.icns" "${iconset}"

# Nobody's signature, but it seals the whole: macOS then asks before it opens
# the program, where otherwise it would call it damaged.
codesign --force --sign - "${app}/Contents/MacOS/fauste-inspect"
codesign --force --sign - "${app}"
codesign --verify --strict --deep "${app}"

ln -s /Applications "${image}/Applications"
rm -f "${dmg}"
# With its size: the guess of hdiutil falls short at times.
size=$(($(du -sm "${image}" | cut -f1) + 64))
hdiutil create -volname "Fauste Audio Inspector" -srcfolder "${image}" \
  -size "${size}m" -ov -format UDZO "${dmg}" >&2
(cd "${dist}" && shasum -a 256 "${dmg##*/}" > "${dmg##*/}.sha256")
echo "${dmg}"
