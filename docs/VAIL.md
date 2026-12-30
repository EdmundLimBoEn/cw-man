# Optional Vail listener

The listener decodes a microphone or a local audio file in real time. It displays Vail’s current station, rolling text, pitch and estimated WPM. Letters can change as Vail hears more. Use it for a second opinion on a sidetone. It does not grade key events, update progress, accept stream URLs or record audio.

## Source and distribution

The adapter uses [TheRealKamisama/vail-decoder at d0c7d8d](https://github.com/TheRealKamisama/vail-decoder/tree/d0c7d8dd49e8af67e3ce48df09831d909cd5aaab), engine 1.0.0. Its [header](https://github.com/TheRealKamisama/vail-decoder/blob/d0c7d8dd49e8af67e3ce48df09831d909cd5aaab/src/vail.h) and README specify GPL-3.0-or-later. Copyright (C) 2026 TheRealKamisama. The CW MAN adapter uses GPL-3.0-only. The fetch script verifies the SHA-256 of the pinned archive before extracting only the engine sources and license into the ignored crate target directory. The build omits I/Q and disables debug output on the web. No network access to upstream is needed at runtime.

Keep this crate outside the default core, iOS framework and App Store build pending distribution review. For a release, include the notices and license, make the corresponding source and build scripts available alongside the binary, and review toolchain notices including wasi-libc. The generated web directory includes the Vail notice and GPL text. It is not a complete source distribution.

## Build and test

From the repository root, with Rust, Cargo, a C99 compiler, curl, GNU tar and sha256sum installed, run the following. Only the web build needs the Rust wasm32-unknown-unknown target, Clang, llvm-ar, wasi-libc and Bun. The scripts default to Ubuntu’s clang-18, llvm-ar-18 and the wasi-libc sysroot at /usr. Override CC_wasm32_unknown_unknown, AR_wasm32_unknown_unknown or WASI_SYSROOT as needed.

```sh
cd cw-man-vail
export CARGO_BUILD_JOBS=2
./fetch.sh
nice cargo test --release --locked
nice cargo build --release --locked
./build-web.sh
nice bun tests/worklet.mjs
```

To use an uninstalled Ubuntu wasi-libc package, run the following in the crate directory before the web build.

```sh
(cd target && apt-get download wasi-libc && dpkg-deb --extract wasi-libc_*.deb wasi)
export WASI_SYSROOT="$PWD/target/wasi/usr"
```

The tests cover isolated streams, silence, live updates and a 600 Hz, 20 WPM message ending on its last mark. The worklet test sends 128-sample blocks at 8, 44.1 and 48 kHz through the built WASM. It checks for zero host imports. Run fetch again after cargo clean. If the archive fails verification, check the pinned revision and the cached download before retrying.

## Opt in on the web

1. Build the site as usual. After any output cleanup, copy the contents of `cw-man-vail/target/web/` to `vail/` next to the served index page. For an output directory named dist, run `mkdir -p dist/vail && cp cw-man-vail/target/web/* dist/vail/` from the repository root. Serve the worklet as JavaScript and the WASM as application/wasm.
2. In the enabled settings build, give the listener its own empty element. Import `mount` from `./listener` and call the returned function before replacing settings or closing the modal.

```ts
import {mount as mountListener} from "./listener"

const disposeListener = mountListener(listenerRoot)
// In settings teardown
disposeListener()
```

3. Use HTTPS or localhost. The page must allow same-origin worklet scripts, WASM compilation, blob media and microphone access if wanted. No microphone prompt occurs until **Use microphone**. **Open audio file** streams a browser-supported format from a local blob URL. Output is silent to avoid feedback. Stop releases the input and requests final text. Teardown cancels immediately, including a pending permission request whose stream may arrive later.

The Web Audio graph low-pass filters before the mono worklet converts to 8 kHz. Each 85-sample frame spans 10.625 ms. The worklet reads the latest station about ten times a second. It pads the last frame and the adapter supplies six frames of front-end delay before API_Flush. Very short, noisy or overlapping signals can yield partial copy or a different station. For a smoke test, open a clean 600 Hz Morse WAV, check the last letter at EOF, then listen to a nearby keyer, press Stop and verify the browser releases the microphone. Also close settings during capture.

## Optional native library

The Linux release build produces `cw-man-vail/target/release/libcw_man_vail.a`. Include `cw-man-vail/CWVail.h` and link the archive with the platform math and Rust runtime dependencies (tested with `-lm -ldl -lpthread` on Linux). Create a fresh handle per stream with cw_vail_new and check for null. On one thread at a time, fill cw_vail_input with 85 mono signed 16-bit samples at 8 kHz and call cw_vail_feed. Pad a short final block with zeros. Call cw_vail_finish once at EOF, copy the borrowed cw_vail_text string before the next call and free the handle with cw_vail_free. Poll cw_vail_pitch and cw_vail_wpm as desired. No Apple target or device build is included.
