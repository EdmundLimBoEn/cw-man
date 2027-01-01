#!/bin/sh
set -eu
cd "$(dirname "$0")"
export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-2}
export CC_wasm32_unknown_unknown=${CC_wasm32_unknown_unknown:-clang-18}
export AR_wasm32_unknown_unknown=${AR_wasm32_unknown_unknown:-llvm-ar-18}
nice cargo build --locked --release --target wasm32-unknown-unknown
out="${CARGO_TARGET_DIR:-target}"
mkdir -p "$out/web"
cp "$out/wasm32-unknown-unknown/release/cw_man_vail.wasm" "$out/web/vail.wasm"
cp vail-worklet.js NOTICE target/vail/LICENSE "$out/web/"
