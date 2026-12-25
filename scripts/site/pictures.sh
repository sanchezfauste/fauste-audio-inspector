#!/usr/bin/env bash
# Takes the pictures of the website, in both languages, into site/pictures/.
# The sound in them is made up (songs.py). Commit the result.
#
#   scripts/site/pictures.sh
#
# Needs python3 with numpy, ffmpeg, xvfb-run, xdotool and ImageMagick.
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
cd "${root}"
work="$(mktemp -d)"
trap 'rm -rf "${work}"' EXIT
album="${work}/Made-up Album"
mkdir -p site/pictures

python3 scripts/site/songs.py "${album}" &
cargo build --release --locked -p fi-app --bin fauste-audio-inspector --example picture
wait $!
bin="${CARGO_TARGET_DIR:-target}/release"

take() {
  local tag="$1" locale="$2"
  "${bin}/examples/picture" "${locale}" "${album}/02 - Paper Boats.flac" "site/pictures/spectrogram-${tag}.png"
  env -u WAYLAND_DISPLAY LANG="${locale/-/_}.UTF-8" LC_ALL="${locale/-/_}.UTF-8" \
    LIBGL_ALWAYS_SOFTWARE=1 FAUSTE_INSPECTOR_HOME="${work}/home-${tag}" \
    xvfb-run -a -s "-screen 0 1200x800x24" bash -c '
      "$1" "$2" & window=$!
      sleep 8
      xdotool mousemove 160 "$4" click 1 sleep 3 mousemove 1199 799 sleep 1
      import -window root "$3"
      kill "${window}"' _ "${bin}/fauste-audio-inspector" "${album}" \
    "site/pictures/window-${tag}.png" 222
}
take en en-US &
take es es-ES &
wait
for picture in site/pictures/*.png; do
  magick "${picture}" -quality 90 "${picture%.png}.webp"
  rm "${picture}"
done
