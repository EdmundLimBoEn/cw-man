#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
export CARGO_TARGET_DIR="$PWD/target/ios-linux"
nice cargo build --lib --locked
nice swiftc -parse ios/CWMan/*.swift
# Pass the archive directly to the linker. Rust and Swift can bundle different LLVM versions.
nice swiftc -enable-testing -emit-module -emit-library -module-name CWMan \
    -I include ios/CWMan/{Core,Keyer,Practice}.swift \
    -Xlinker "$CARGO_TARGET_DIR/debug/libcw_man_core.a" \
    -emit-module-path "$work/CWMan.swiftmodule" -o "$work/libCWMan.so"
{
    echo 'import XCTest'
    echo 'XCTMain([testCase(['
    sed -n 's/^    func \(test[A-Za-z0-9_]*\)().*/("\1", PracticeTests.\1),/p' ios/Tests/PracticeTests.swift
    echo '])])'
} > "$work/main.swift"
nice swiftc -I include -I "$work" -L "$work" -lCWMan \
    ios/Tests/PracticeTests.swift "$work/main.swift" -o "$work/PracticeTests"
LD_LIBRARY_PATH="$work:${LD_LIBRARY_PATH:-}" nice "$work/PracticeTests"
