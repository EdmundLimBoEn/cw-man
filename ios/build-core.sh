#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
export CARGO_TARGET_DIR="$PWD/target/ios"
device=aarch64-apple-ios
sim=aarch64-apple-ios-sim
intel=x86_64-apple-ios
for tool in rustup cargo xcodebuild xcrun; do command -v "$tool" >/dev/null; done
test -f include/CWCore.h && test -f include/module.modulemap || {
    echo "Missing CWCore headers. Build from the integrated checkout." >&2
    exit 1
}
rustup target add "$device" "$sim" "$intel"
for arch in "$device" "$sim" "$intel"; do
    nice cargo rustc --locked --release --lib --target "$arch" --crate-type staticlib
done
library() { printf '%s/%s/release/libcw_man_core.a' "$CARGO_TARGET_DIR" "$1"; }
simlib="$CARGO_TARGET_DIR/libcw_man_core.a"
xcrun lipo -create "$(library "$sim")" "$(library "$intel")" -output "$simlib"
out="$CARGO_TARGET_DIR/CWCore.xcframework"
rm -rf "$out"
xcodebuild -create-xcframework \
    -library "$(library "$device")" -headers "$PWD/include" \
    -library "$simlib" -headers "$PWD/include" -output "$out"
rm -rf ios/CWCore.xcframework
mv "$out" ios/
