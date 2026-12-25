#!/usr/bin/env bash
# Tries the disk image in dist/: copies the program out of it, reads a file
# with the command as each processor would, and opens the window.
#
#   scripts/package/try-macos.sh
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
sample="${root}/crates/fi-decode/tests/fixtures/tone16.flac"
work="$(mktemp -d)"
hdiutil attach -nobrowse -readonly -mountpoint "${work}/image" "${root}"/dist/*.dmg >/dev/null
cp -R "${work}/image/Fauste Audio Inspector.app" "${work}/"
hdiutil detach "${work}/image" >/dev/null
app="${work}/Fauste Audio Inspector.app"

codesign --verify --strict --deep "${app}"
plutil -lint "${app}/Contents/Info.plist"
for processor in arm64 x86_64; do
  arch "-${processor}" "${app}/Contents/MacOS/fauste-inspect" --lang en "${sample}" | tee "${work}/said"
  grep -q Intact "${work}/said"
done

export FAUSTE_INSPECTOR_HOME="${work}/home"
"${app}/Contents/MacOS/fauste-audio-inspector" "${sample}" &
window=$!
# The settings and the list are saved a moment after it draws.
sleep 10
if ! kill -0 "${window}"; then
  cat "${work}"/home/logs/* >&2
  echo "the window closed by itself" >&2
  exit 1
fi
kill "${window}"
cat "${work}"/home/logs/*
[ -s "${work}/home/list.bin" ] || { echo "the window did not run" >&2; exit 1; }
echo "the disk image works"
