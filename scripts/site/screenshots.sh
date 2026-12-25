#!/usr/bin/env bash
# Takes the screenshots of the README and the user guide in the real window,
# on a virtual X server (Linux):
#
#   scripts/site/screenshots.sh [--lang <locale>] [--out <dir>]
#
#   --lang  the interface language, a locale tag of crates/fi-text/locales
#           (default en-US)
#   --out   where the images go: <dir>/main-screen.png and <dir>/guide/*.png
#           (default docs/images, the committed English set)
#
# The album in them does not exist: scripts/site/songs.py computes its sound,
# so there is no recording in it. The scene is
# crates/fi-app/examples/screenshots.rs. It presses the window's buttons by
# their names, so it is the same in every language, and uses no sound device.
#
# Needs xvfb-run, ImageMagick (convert), ffmpeg and python3 with numpy. The
# album is kept in SHOTS_WORK (default target/screenshots) between runs.
set -euo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
lang=en-US
out=
while [[ $# -gt 0 ]]; do
    case $1 in
        --lang) lang=${2:?--lang needs a locale}; shift 2 ;;
        --out) out=${2:?--out needs a folder}; shift 2 ;;
        *) echo "usage: screenshots.sh [--lang <locale>] [--out <dir>]" >&2; exit 2 ;;
    esac
done
[[ -f $root/crates/fi-text/locales/$lang/main.ftl ]] \
    || { echo "screenshots.sh: unknown locale $lang (see crates/fi-text/locales)" >&2; exit 2; }
for tool in xvfb-run convert ffmpeg python3; do
    command -v "$tool" >/dev/null || { echo "screenshots.sh: $tool is needed" >&2; exit 1; }
done

work=${SHOTS_WORK:-$root/target/screenshots}
images=${out:-$root/docs/images}
mkdir -p "$work" "$images"
work=$(cd "$work" && pwd)
images=$(cd "$images" && pwd)

# Made again when what makes it changes.
album="$work/Made-up Album"
made=$(sha256sum "$root/scripts/site/songs.py" | cut -d' ' -f1)
if [[ $(cat "$work/made" 2>/dev/null) != "$made" ]]; then
    rm -rf "$album"
    python3 "$root/scripts/site/songs.py" "$album"
    echo "$made" > "$work/made"
fi

cd "$root"
cargo build --release --locked -p fi-app --example screenshots --example picture
bin=${CARGO_TARGET_DIR:-target}/release/examples

# In an empty folder first: a scene that stops half-way changes nothing.
new=$(mktemp -d "$work/new.XXXXXX")
trap 'rm -rf "$new"' EXIT
mkdir -p "$new/guide"
env -u WAYLAND_DISPLAY LIBGL_ALWAYS_SOFTWARE=1 \
    xvfb-run -a -s "-screen 0 1920x1200x24" "$bin/screenshots" "$lang" "$album" "$new" >&2
"$bin/picture" "$lang" "$album/02 - Paper Boats.flac" "$new/guide/saved-picture.png"

# A palette of 256 colours keeps the files small; the window looks the same.
find "$new" -name '*.png' -print0 \
    | xargs -0 -P 4 -I{} convert {} -strip -dither None -colors 256 PNG8:{}
mkdir -p "$images/guide"
cp "$new/main-screen.png" "$images/"
cp "$new"/guide/*.png "$images/guide/"
echo "screenshots.sh: $lang: $(find "$new" -name '*.png' | wc -l) images in $images" >&2
