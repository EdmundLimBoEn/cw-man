#!/bin/sh
set -eu
cd "$(dirname "$0")"
rev=d0c7d8dd49e8af67e3ce48df09831d909cd5aaab
sha=e85e7c29c764355cf8801e93e9c701c03cb753ec06f1ff0b869e50ec362feec6
archive="target/vail-$rev.tar.gz"
mkdir -p target/vail
if [ ! -f "$archive" ]; then
    curl -fsSL --retry 2 "https://codeload.github.com/TheRealKamisama/vail-decoder/tar.gz/$rev" -o "$archive.part"
    mv "$archive.part" "$archive"
fi
printf '%s  %s\n' "$sha" "$archive" | sha256sum -c -
tar -xzf "$archive" -C target/vail --strip-components=1 "vail-decoder-$rev/src" "vail-decoder-$rev/LICENSE"
