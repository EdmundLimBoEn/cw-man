# CW MAN candidate review

These eight screenshots show the built web app in headless Chromium. The `ios-` prefix matches the [Nocturne references](../mockups/nocturne/) and means a 393 × 852 CSS pixel viewport with touch enabled. Desktop is 1440 × 900. Both use 2× pixel density. Native SwiftUI rendering still needs review on the Mac. Regenerate with `bun run build` and `bun run review`.

| Screen | Desktop | Phone viewport | Comparison with Nocturne |
| --- | --- | --- | --- |
| Trainer | [Capture](desktop-trainer.png) | [Capture](ios-practice.png) | The split desktop layout, ruler, bare rings and number row match. A real first session starts with E and T. The mockup’s level 12 includes invented progress. The level picker, hints, sending, Playground and stats are live controls. |
| Receiving | [Capture](desktop-qso-receiving.png) | [Capture](ios-qso-receiving.png) | The incoming text stays hidden. Added preset, conditions and repeat menus. The real 20/15 WPM timeline differs from the 20/12 mockup. The mobile layout was tightened to keep the bottom navigation in view. |
| Checked | [Capture](desktop-qso-checked.png) | [Capture](ios-qso-checked.png) | The POTA example gives 94% with an incorrect callsign and transposed report. Strike-through and underlining distinguish the two lines. The percentage and repeat menu are additions. |
| Sending | [Capture](desktop-qso-sending.png) | [Capture](ios-qso-sending.png) | The highlighted R, keyed pattern and round touch target match. Clear and Send support actual decoded replies. The clean demonstration can play an automatic reply. Realistic practice requires keying. |

The web navigation uses Trainer because the screen includes sending. Error and success feedback use symbols, weight and the quiet accent in place of extra colours. The screenshot tests check document width and height at both reference sizes. Smaller screens and longer exchanges may scroll.

## Local evidence

- Rust formatting and Clippy passed. The 47 unit tests, two C ABI tests and eight cross-component tests include known Morse values, generated calls, synthetic fists, recovery, copy alignment and challenge retries.
- The native C program linked the static archive. Six Bun tests ran against the production WebAssembly module. Browser tests cover IndexedDB, offline reload, hints, challenges, a wrong reply followed by a complete keyed reply, keyboard input, dual-touch release and simulated hardware APIs.
- The Swift compiler parsed all app sources. Eight XCTest cases passed on Linux with the portable Swift types linked to the native Rust core. The Rust static libraries cross-compiled for arm64 iOS, arm64 simulator and x86_64 simulator. All four C symbols were present in each. Linux cannot verify Apple framework types, XcodeGen output, XCFramework assembly, signing, audio routes or native rendering.
- The optional Vail build passed the native stream test. Its worklet copied CQ CQ CQ DE at 20 WPM and estimated 598 Hz at 8, 44.1 and 48 kHz. Chromium decoded a local Rust WAV with networking disabled. A physical microphone was not tested.

## Audio measurements

Run `scripts/native-smoke.sh` on Linux to generate the files in `target/listening/`. The measurement code reads float PCM from the C interface and writes 16-bit WAVs. It detects key edges in 1 ms power windows and measures frequency components independently of the engine’s timing API.

| 24 kHz fixture | Measurement |
| --- | --- |
| ET E at 20/20 WPM | Expected edges 0, 60, 240, 420, 840, 900 ms. Observed 2, 58, 242, 418, 842, 898 ms. Peak 600 Hz. |
| Clean CQ at 20/15 WPM | 18.399 s, peak amplitude 0.600, RMS 0.272. Strongest frequency bin 600 Hz. |
| Busy 20 m CQ, seed 713 | 17.762 s, peak amplitude 0.880, RMS 0.171. The first four seconds include strong 800 and 600 Hz components. |

Both CQ files use the same message. The receiver introduces interference, fading and timing changes. There were no non-finite samples or values beyond full scale. These are numerical checks. Headphone listening, speaker intelligibility and real input latency remain release checks.

## Spec audit

**Done** means implemented with local evidence. **Partial** identifies a narrower implementation or a missing platform check. **Dropped** identifies intentionally excluded scope. The comparison products in section 1 of the plan are background. Their proprietary lesson counts and content are not a target.

| Requirement | State | Evidence or gap |
| --- | --- | --- |
| Beginner and licensed operator workflows, CW MAN branding | Done | Start at E/T, practise sending and move into contacts. Editable practice identity defaults to K0EDL. |
| Staged receive and send curriculum | Done | Letters, digits, 18 punctuation marks, joined prosigns, Q codes, abbreviations, words, groups, callsigns, phrases and short exchanges. |
| Optional Koch progression | Done | Starts K/M, adds symbols one at a time, full rings plus 90% over at least ten attempts. |
| Rings, replay, hints, shuffle, number row and physical keys | Done | Speed, previous credit, replays, misses and hints affect credit. Three hint steps. |
| Optional cumulative challenges and past-level review | Done | Empty rings, no hints, three misses, retry and direct level selection. |
| Adaptive callsign speed, scheduled review, stats | Done | ±1 WPM on calls, weighted errors, spaced due dates, cumulative attempts and correct count, per-item credit. |
| Callsign-to-QSO bridge | Done | Completing either direction unlocks Answer a CQ. Six main presets remain freely accessible. |
| Send feedback, adjustable tolerance and Playground | Done | Decoded text, expected and actual patterns, timing marks, rate, ratio and spacing. Nocturne contrast replaces green. |
| Mixed international and US callsigns | Partial | [Supported formats](../CALLSIGNS.md) include location prefixes and portable endings. No exhaustive allocation list or live assignment lookup. Practice locations and references are simulated. |
| Authored deterministic partner, fixed identity, correct calls and reports | Done | State owns each over. A wrong transmitted call gets a repeat request. No runtime model or hosted service. |
| Checked receive and keyed send | Done | Edit alignment marks substitutions, insertions and omissions. Invalid replies stay in the send phase. The final courtesy sign-off plays after the last accepted exchange. |
| Ragchew, POTA, SOTA, contest, SKCC and Singapore 20 m | Done | Regional partners, cut numbers, serials, portable references, 12 WPM SKCC cap and 20 m selection. |
| Repeats and recovery | Done | AGN, ?, QRS, QSZ, CALL?, RPT CALL, report and name repeats. |
| Clean and realistic conditions | Partial | Replay, slower requests, clean demonstrations and checked copy work. No live transcript during graded copy or operator-specific turnaround timer. |
| HF sound, band floor, receiver and fists | Done | [DSP details](../DSP.md) cover variable weight and jitter, eight-dit corrections, pitch offsets, QSB, flutter, QRN crashes, one to six interferers, carriers, splatter, filter ringing and AGC. Band and difficulty drive noise. No live weather model. |
| Pileups and operator personalities | Partial | Highest difficulty mixes six QRM stations. One deterministic partner conducts the exchange. No simultaneous selection of responding operators. |
| Timing, pitch, Farnsworth and copy-behind | Done | 1/3/7 units, 5 ms edges, 400–1000 Hz, separate effective speed and extra word gaps. |
| Audio scheduling | Done | Pre-rendered buffers use the Web Audio clock. Long or impaired playback uses a worker. Paddle edges are scheduled on the audio clock, with timer wakeups between elements. iOS uses AVAudioEngine. |
| Straight key, touch, keyboard, iambic A/B, Vail/VBand-style input and MIDI | Partial | Software and simulated contacts tested. Physical adapters, simultaneous hardware input and latency need device checks. [Input protocols](../INPUT.md) document note and key mappings. |
| Direct WebHID and Web Serial | Partial | Documented one-byte HID mask and line-based serial bridge. No native WinKeyer or Morserino command protocol. Browser support varies. |
| Offline static web app, local progress, export and Pages packaging | Done | Service worker, IndexedDB, JSON export and root-hosted dist directory. No ads, accounts or runtime APIs. No deployment. |
| Shared Rust engine and SwiftUI | Partial | Same Rust state, DSP and decoder through WASM and C ABI. The [XcodeGen project and script](../../ios/README.md) need a Mac build and simulator verification. |
| Optional Vail C99 decoder | Partial | [Opt-in web listener](../VAIL.md), microphone and local file input, 8 kHz frames and native library. No WebSDR URL input, integrated sidetone grading or iOS linkage. Review distribution rights first. |
| LLM, fine-tuning, hosted API and TDIGI | Dropped | Runtime AI excluded by the brief. TDIGI is a future integration. |
| Nocturne, English copy and GPL | Done | Screens above, [draft inventory](../NEW-STRINGS.md), GPL-3.0-only and separate Vail notices. Edmund owns final wording. |
| Delivery and verification | Partial | README, changelog, tests, CI workflow, screenshots and [checklist](../RELEASE.md) included. Verify Actions on the current PR commit. Real hardware, Apple packaging and distribution approval remain outside Linux verification. |
