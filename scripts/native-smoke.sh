#!/usr/bin/env sh
set -eu
cargo build --release --locked
cc -std=c99 -Wall -Wextra -Werror -Iinclude scripts/native-smoke.c target/release/libcw_man_core.a -lm -ldl -lpthread -o target/native-smoke
target/native-smoke
python3 scripts/measure.py target/release/libcw_man_core.so target/listening
