#!/usr/bin/env bash
# Builds both programs for one target and packs them with their notices.
#
#   scripts/package-release.sh <target> [version]
#
# Produces dist/fauste-audio-inspector-<version>-<target>.tar.gz (.zip on
# Windows) and a .sha256 file next to it. The version defaults to the
# workspace version in Cargo.toml.
set -euo pipefail

target="${1:?usage: package-release.sh <target> [version]}"
cd "$(dirname "$0")/.."
root="$PWD"
version="${2:-$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n1)}"
name="fauste-audio-inspector-${version}-${target}"
stage="${root}/dist/${name}"

# A Windows without the redistributable of Visual C++ runs them too.
case "${target}" in
  *windows-msvc*) export RUSTFLAGS="${RUSTFLAGS:-} -C target-feature=+crt-static" ;;
esac
cargo build --release --locked --target "${target}" -p fi-app -p fi-cli

suffix=""
case "${target}" in *windows*) suffix=".exe" ;; esac

rm -rf "${stage}"
mkdir -p "${stage}/licenses"
for program in fauste-audio-inspector fauste-inspect; do
  cp "${CARGO_TARGET_DIR:-target}/${target}/release/${program}${suffix}" "${stage}/"
done
cp README.md LICENSE NOTICE docs/user/guide.en.md docs/user/guide.es.md "${stage}/"
# The documents they point to are not in the archive.
home="https://github.com/sanchezfauste/fauste-audio-inspector/blob/master"
sed -i.bak -E "s,\]\(([A-Za-z.][^):#]*)\),](${home}/\1),g" "${stage}/README.md"
sed -i.bak -E "s,\]\(\.\./([^):]*)\),](${home}/docs/\1),g" "${stage}"/guide.*.md
sed -i.bak -E "s,href=\"([A-Za-z.][^:#\"]*)\",href=\"${home}/\1\",g" "${stage}/README.md"
rm "${stage}"/*.bak
# Written by release-please with the first release.
if [ -f CHANGELOG.md ]; then cp CHANGELOG.md "${stage}/"; fi
cp crates/fi-app/assets/fonts/OFL.txt "${stage}/licenses/Inter-OFL.txt"
cp crates/fi-app/assets/licenses/Phosphor-MIT.txt "${stage}/licenses/"
# Without the notices of the libraries the archive must not be published.
cargo about generate --locked --fail -m crates/fi-app/Cargo.toml -c about.toml \
  -o "${stage}/licenses/THIRD-PARTY.html" about.hbs
cargo about generate --locked --fail -m crates/fi-cli/Cargo.toml -c about.toml \
  -o "${stage}/licenses/THIRD-PARTY-fauste-inspect.html" about.hbs

cd "${root}/dist"
case "${target}" in
  *windows*)
    archive="${name}.zip"
    rm -f "${archive}"
    7z a -tzip "${archive}" "${name}" >/dev/null
    ;;
  *)
    archive="${name}.tar.gz"
    tar -czf "${archive}" "${name}"
    ;;
esac

if command -v sha256sum >/dev/null; then sha256sum "${archive}" > "${archive}.sha256"
else shasum -a 256 "${archive}" > "${archive}.sha256"; fi

echo "${root}/dist/${archive}"
