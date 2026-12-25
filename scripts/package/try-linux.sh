#!/usr/bin/env bash
# Tries the packages in dist/ on systems that have nothing of ours: installs
# them, reads a file with the command, opens the window on a screen that is
# not there, and removes them. Needs docker.
#
#   scripts/package/try-linux.sh
#   OLDEST=ubuntu:rolling scripts/package/try-linux.sh   # built on a new system
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
arch="$(uname -m)"
# The oldest that runs what was built: programs want the glibc of the system
# that built them, or a newer one.
oldest="${OLDEST:-ubuntu:22.04}"

# Inside a container: `package` is the file, `remove` takes it off again.
inside='
set -eu
says() { "$@" --lang en /sample.flac | tee /dev/stderr | grep -q "Intact"; }
opens() {
  Xvfb :9 -screen 0 1200x800x24 >/dev/null 2>&1 &
  sleep 2
  DISPLAY=:9 LIBGL_ALWAYS_SOFTWARE=1 "$@" /sample.flac & window=$!
  for _ in $(seq 40); do
    if DISPLAY=:9 xwininfo -root -tree | grep -q "\"Fauste Audio Inspector\""; then
      sleep 3
      kill -0 "$window" && kill "$window" && return 0
    fi
    sleep 0.5
  done
  echo "the window did not open" >&2; return 1
}
'

try() {
  local image="$1" file="$2" commands="$3"
  echo "== ${file##*/} on ${image}" >&2
  # AppImages leave their mounts to the system; here they are unpacked.
  docker run --rm -e APPIMAGE_EXTRACT_AND_RUN=1 \
    -v "${file}:/package${file##*"${arch}"}:ro" \
    -v "${root}/crates/fi-decode/tests/fixtures/tone16.flac:/sample.flac:ro" \
    "${image}" sh -c "${inside}${commands}"
}

gone='test ! -e /usr/bin/fauste-inspect; test ! -e /usr/share/doc/fauste-audio-inspector/NOTICE'
file() { ls "${root}/dist/fauste-audio-inspector-"*"-${arch}.$1"; }

try "${oldest}" "$(file deb)" "
  export DEBIAN_FRONTEND=noninteractive
  apt-get update -qq && apt-get install -qq -y /package.deb xvfb x11-utils >/dev/null
  says fauste-inspect; opens fauste-audio-inspector
  apt-get purge -qq -y fauste-audio-inspector >/dev/null; ${gone}" &
deb=$!
try fedora:latest "$(file rpm)" "
  dnf install -q -y /package.rpm xorg-x11-server-Xvfb xwininfo >/dev/null
  says fauste-inspect; opens fauste-audio-inspector
  dnf remove -q -y fauste-audio-inspector >/dev/null; ${gone}" &
rpm=$!
try "${oldest}" "$(file AppImage)" "
  export DEBIAN_FRONTEND=noninteractive
  apt-get update -qq && apt-get install -qq -y xvfb x11-utils libxkbcommon-x11-0 libegl1 libgl1-mesa-dri libxcursor1 libxi6 libasound2-plugins >/dev/null
  ln -s /package.AppImage /tmp/fauste-inspect
  says /tmp/fauste-inspect; opens /package.AppImage" &
image=$!
failed=0
for each in "${deb}" "${rpm}" "${image}"; do wait "${each}" || failed=1; done
[ "${failed}" = 0 ] && echo "every package works"
