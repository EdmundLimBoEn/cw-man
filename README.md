# CW MAN

Practise hearing and sending Morse before your first on-air contact. CW MAN runs locally. The simulated operator uses authored exchanges, and the receiver renders CW audio on your device. Nothing is transmitted.

## First session

1. Open **Trainer** and play a character. Start with E (one dit) and T (one dah). Answer with a letter key or tap its ring. Listen for the rhythm at full character speed. Reduce **Effective speed** for more thinking time between characters.
2. Try sending with Space or a touch key. At 20 WPM, aim for a 60 ms dit, a 180 ms dah and a 60 ms gap within a letter. Switch to iambic A or B in **Settings** to practise with two paddles.
3. Set your practice callsign and name. **On air** opens a simulated contact. In clean conditions, play the incoming over, type your copy, check it and compare the two lines. Send the prompted reply. Try the same exchange with fading and interference when you are ready.

The initial identity, K0EDL / EDMUND, is a practice example. Generated calls may coincide with real stations. The app checks supported formats and prefixes, not licence status. Treat contacts as exercises, never as logbook entries.

## Run locally

Install stable Rust with rustup and Bun. From the repository root run

```sh
rustup target add wasm32-unknown-unknown
bun install --frozen-lockfile
export CARGO_BUILD_JOBS=4
nice bun run build
bun run start
```

Open <http://127.0.0.1:4173/>. Rebuild after editing. Serve the contents of `dist/` at the origin root over HTTPS or localhost. The worker caches the app after the first successful online load. Close existing tabs to let an updated worker activate. Settings and practice progress are local to this browser profile in IndexedDB. Export a JSON snapshot in Settings before clearing browser data.

## Verify

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
bun run check
bun run build
bun test tests
bunx playwright install chromium
bun run e2e
bun run review
```

On Linux, measure keying edges and spectrum independently of the scheduling code. Use Python 3 and a native release build.

```sh
nice scripts/native-smoke.sh
```

This writes 16-bit mono WAVs to `target/listening`. Listen to the clean and impaired versions at a comfortable volume. Check the envelope, space between characters, intelligibility under fades, and transitions into and out of noise.

## Architecture

- `src/` contains the shared Rust engine. JSON requests carry the session or contact state. PCM travels separately as float samples. See [the interface](docs/INTERFACE.md) and [C header](include/CWCore.h).
- `web/` contains the TypeScript client. Web Audio plays buffers on its audio clock. Long or impaired exchanges render in a worker. No third-party runtime services are needed.
- `ios/` contains the SwiftUI client and Apple framework build instructions. Xcode and Apple SDKs are required for simulator and device checks.
- [Product plan](docs/PLAN.md) · [String inventory](docs/NEW-STRINGS.md) · [Verification](docs/review/README.md) · [Release checklist](docs/RELEASE.md)

## Distribution

Cloudflare Pages takes the static `dist/` output. Builds and tests do not deploy. Publication goes through Edmund’s deploy bot after his approval. See the release checklist for the iOS distribution review.

CW MAN is licensed under [GPL-3.0-only](LICENSE). Preserve upstream notices for any third-party components. Distribute corresponding source alongside builds.

## Reference

- [Callsign coverage and Morse conventions](docs/CALLSIGNS.md)
- [Keying, MIDI notes and USB protocols](docs/INPUT.md)
- [Receiver, filter and timing details](docs/DSP.md)
- [Optional Vail microphone and audio file decoder](docs/VAIL.md)
- [SwiftUI project generation and simulator checks](ios/README.md)
