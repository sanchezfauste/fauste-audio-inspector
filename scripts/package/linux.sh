#!/usr/bin/env bash
# Builds the packages for Linux: .deb, .rpm and AppImage, each with a .sha256
# next to it, in dist/. Prints where they are, one per line.
#
#   scripts/package/linux.sh <target> [version]
#
# Everything in them comes from the folder of scripts/package-release.sh, so
# that all ship the same. Needs cargo-about, cargo-deb and cargo-generate-rpm;
# appimagetool, and what it puts at the start of an AppImage, are downloaded.
set -euo pipefail

target="${1:?usage: linux.sh <target> [version]}"
root="$(cd "$(dirname "$0")/../.." && pwd)"
cd "${root}"
version="${2:-$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n1)}"
# A pre-release (1.0.0-rc.1) comes before its release with `~`.
sorted="${version//-/\~}"
arch="${target%%-*}"
dist="${root}/dist"
stage="${dist}/staging/linux"
id="com.sanchezfauste.FausteAudioInspector"

checksum() {
  (cd "${dist}" && sha256sum "$(basename "$1")" > "$(basename "$1").sha256")
  echo "$1"
}

scripts/package-release.sh "${target}" "${version}" >&2
rm -rf "${stage}"
mkdir -p "${stage}"
cp -r "${dist}/fauste-audio-inspector-${version}-${target}/." "${stage}/"
sed "s|^  <!-- <releases>.*-->$|  <releases>\n    <release version=\"${version}\" date=\"$(date -u +%Y-%m-%d)\"/>\n  </releases>|" \
  "packaging/linux/${id}.metainfo.xml" > "${stage}/${id}.metainfo.xml"

deb="${dist}/fauste-audio-inspector-${version}-${arch}.deb"
cargo deb -p fi-app --no-build --no-strip --target "${target}" \
  --deb-version "${sorted}" -o "${deb}" >&2
checksum "${deb}"

rpm="${dist}/fauste-audio-inspector-${version}-${arch}.rpm"
cargo generate-rpm -p crates/fi-app --target "${target}" \
  --set-metadata "version = \"${sorted}\"" -o "${rpm}" >&2
checksum "${rpm}"

# Fixed releases, checked before use. The runtime is the first thing that runs
# on a person's computer: left to itself, the tool takes the newest there is.
tool_version=1.9.1
runtime_version=20251108
case "$(uname -m)" in
  x86_64) tool_sum=ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0 ;;
  aarch64) tool_sum=f0837e7448a0c1e4e650a93bb3e85802546e60654ef287576f46c71c126a9158 ;;
  *) echo "no appimagetool for $(uname -m)" >&2; exit 1 ;;
esac
case "${arch}" in
  x86_64) runtime_sum=2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d ;;
  aarch64) runtime_sum=00cbdfcf917cc6c0ff6d3347d59e0ca1f7f45a6df1a428a0d6d8a78664d87444 ;;
  *) echo "no AppImage runtime for ${arch}" >&2; exit 1 ;;
esac

# fetch <file> <sha256> <url>
fetch() {
  [ -e "$1" ] && return
  curl -fsSL -o "$1.part" "$3"
  echo "$2  $1.part" | sha256sum -c - >&2
  chmod +x "$1.part"
  mv "$1.part" "$1"
}
releases=https://github.com/AppImage
tool="${dist}/staging/appimagetool-${tool_version}-$(uname -m)"
fetch "${tool}" "${tool_sum}" \
  "${releases}/appimagetool/releases/download/${tool_version}/appimagetool-$(uname -m).AppImage"
runtime="${dist}/staging/runtime-${runtime_version}-${arch}"
fetch "${runtime}" "${runtime_sum}" \
  "${releases}/type2-runtime/releases/download/${runtime_version}/runtime-${arch}"

# The same files as in the .deb, and what starts them.
appdir="${dist}/staging/AppDir"
rm -rf "${appdir}"
mkdir -p "${appdir}"
dpkg-deb -x "${deb}" "${appdir}"
cp "packaging/linux/${id}.desktop" "${appdir}/"
cp packaging/icons/256.png "${appdir}/${id}.png"
cat > "${appdir}/AppRun" <<'RUN'
#!/bin/sh
# Through a link with the name of the command, it is the command.
here="$(dirname "$(readlink -f "$0")")"
case "$(basename "${ARGV0:-window}")" in
  fauste-inspect*) exec "${here}/usr/bin/fauste-inspect" "$@" ;;
  *) exec "${here}/usr/bin/fauste-audio-inspector" "$@" ;;
esac
RUN
chmod +x "${appdir}/AppRun"
image="${dist}/fauste-audio-inspector-${version}-${arch}.AppImage"
# The tool is an AppImage too: unpacked as it runs, it needs no FUSE.
ARCH="${arch}" APPIMAGE_EXTRACT_AND_RUN=1 "${tool}" --no-appstream \
  --runtime-file "${runtime}" "${appdir}" "${image}" >&2
checksum "${image}"
