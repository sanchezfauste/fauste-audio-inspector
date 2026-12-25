#!/usr/bin/env bash
# Renders the icons of the packages from crates/fi-app/assets/icon.svg into
# packaging/icons/. Needs inkscape and ImageMagick (magick). Commit the result.
#
#   scripts/package/icons.sh
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
dir="${root}/packaging/icons"
svg="${root}/crates/fi-app/assets/icon.svg"

for n in 16 32 48 64 128 256 512 1024; do
  inkscape "${svg}" --export-type=png --export-width="${n}" --export-height="${n}" \
    --export-filename="${dir}/${n}.png" >/dev/null 2>&1
done
magick "${dir}"/{16,32,48,64,128,256}.png "${dir}/icon.ico"
echo "icons written to ${dir}"
