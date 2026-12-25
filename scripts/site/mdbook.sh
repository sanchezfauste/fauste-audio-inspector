#!/bin/sh
# Prints the path of a pinned mdBook binary, downloading the release archive
# for this host into target/tools/mdbook-<version>/ on first use.
set -eu

MDBOOK_VERSION=v0.5.4

root=$(cd "$(dirname "$0")/../.." && pwd)
dir="$root/target/tools/mdbook-$MDBOOK_VERSION"
bin="$dir/mdbook"

if [ ! -x "$bin" ]; then
    os=$(uname -s)
    arch=$(uname -m)
    case "$os/$arch" in
        Linux/x86_64) triple=x86_64-unknown-linux-musl
            sha=5222beabd3e37dc5be0d18ff99b79058469354db5c220153a1b92db5ba12be89 ;;
        Linux/aarch64 | Linux/arm64) triple=aarch64-unknown-linux-musl
            sha=753e5c5c363ee8a56972344dcf91466f005a51db84a7aeffe427ae3ef83d6d44 ;;
        Darwin/x86_64) triple=x86_64-apple-darwin
            sha=a47d7bf0d5d670cff9ee6cce95537cbeb62dc10704d9e7131ffbd13e2b59a5de ;;
        Darwin/arm64) triple=aarch64-apple-darwin
            sha=03e8a6d8b13a2971e0b3280affd03b388373c1485e26f73407c3a76b0b1838df ;;
        *)
            echo "mdbook.sh: no mdBook $MDBOOK_VERSION download for $os/$arch; install it and put it on PATH, or build with cargo" >&2
            exit 1
            ;;
    esac
    url="https://github.com/rust-lang/mdBook/releases/download/$MDBOOK_VERSION/mdbook-$MDBOOK_VERSION-$triple.tar.gz"
    mkdir -p "$dir"
    tmp="$dir/download.tar.gz"
    echo "Downloading mdBook $MDBOOK_VERSION ($triple)" >&2
    curl -fsSL "$url" -o "$tmp"
    if command -v sha256sum >/dev/null; then sum=$(sha256sum "$tmp"); else sum=$(shasum -a 256 "$tmp"); fi
    if [ "${sum%% *}" != "$sha" ]; then
        rm -f "$tmp"
        echo "mdbook.sh: the download is not the one expected" >&2
        exit 1
    fi
    tar -xzf "$tmp" -C "$dir" mdbook
    rm -f "$tmp"
fi

echo "$bin"
