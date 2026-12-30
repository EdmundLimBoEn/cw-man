# CW practice tool: plan (draft, 22 Dec 2026)

## 1. What exists today (verified)

### Morse Mania (Dong Digital / Xiang Dong, Switzerland; not Gergely Orosz)
Sources: https://play.google.com/store/apps/details?id=net.countrymania.morse , https://www.dong.world/2020/05/morse-mania/ , https://www.dong.world/2020/05/morse-mania-is-powerful/ , https://www.dong.world/2020/12/morse-mania-4/ , https://www.dong.world/2021/08/morse-mania-6/ , critique: https://medium.com/@dweems98/morse-mania-an-educational-critique-feb7ee23fba6
- 270 levels: 135 Receive + 135 Send. Starts with E and T and moves to more complex letters, then numbers, 18 punctuation marks, 20 non-Latin extensions, prosigns, Q-codes, abbreviations, words, callsigns, phrases and sentences.
- Progression: a few new characters per level (the critique says about two at a time). Each character has a progress circle. A correct guess fills part of the circle; how much depends on answer speed, replays, hints and earlier wrong guesses. Previously learned characters start partly filled, so new ones get the focus.
- Challenge levels: every few levels, a cumulative test of everything learned so far. All circles reset, no hints, and the level resets after 3 wrong answers (the critique says 3 incorrect guesses; the 6.0 sending post says "less than 3 mistakes"). Unlimited retries, and since 4.0 they are optional ("you don't need to pass them to proceed").
- Receive UX: hear the symbol, tap the letter on an on-screen keyboard. Replays allowed. Three-step hints: (1) the dot/dash pattern that was played, (2) patterns for all keys, (3) the answer. Keyboard layouts can be changed or randomised so you don't learn key positions.
- Send UX (6.0): one big button, short press = dit, long press = dah, release = space. Each correctly sent symbol turns green straight away. After a mistake it shows the correct pattern above your pattern, with errors marked. Sending difficulty is adjustable: easy allows 120% timing error, difficult 20%. Default sending speed is 10 WPM with 6 WPM Farnsworth.
- Key types: "7 different keys for sending" (e.g. iambic key), plus external keyboard support (left/right Ctrl, 1/3, 9/0 as paddles).
- Other: Custom level, pre-filled with the symbols you got wrong most recently ("smart learning"); "Playground" for free sending practice; Explore mode to listen to any symbol, prosign, Q-code or abbreviation; 5 output modes (audio, blinking light, flashlight, vibration, light + sound); speed 5–45 WPM (default 20); Farnsworth 5–45 (default 15); pitch 400–1000 Hz; background noise setting; settings for progress speed, review time, time pressure and lives in challenges; works offline, no ads; freemium.
- Gap: it is a character/word trainer. There is no interactive QSO partner and no realistic HF channel (only a noise loudness slider).

### LCWO.net (Fabian Kurz, DJ5CW; free)
Sources: https://lcwo.net/ , https://lcwo.net/about , CW Academy's LCWO guide https://cwops.org/wp-content/uploads/2025/03/LCWO-ICR-Guidelines.htm
- Koch Method CW Course, plus Speed Practice: Code Groups, Plain Text, Callsign Training, Word training. Also WAE QTC training, MP3 downloads, text-to-CW and stats/heatmap.
- Koch: start with two characters at full character speed and add one when you reach about 90% accuracy.
- Settings: separate character speed and effective (Farnsworth) speed, extra word spacing (for copy-behind), tone, group length, Koch character subset.
- Callsign Training is described by CW Academy as "a simplified version of the RufzXP software": a call is played, you type it, then the next one. Speed can be fixed or adaptive, with a separate minimum character speed.
- I couldn't find a "MorseMachine" mode on LCWO. It may be a different product, so confirm with Edmund what he meant.

### Other CW/QSO tools
- Morse Runner (VE3NEA, community edition w7sst/MorseRunner): CW contest simulator with QRM, QRN, QSB, flutter and "LID" (poor operator) behaviour; pileups; browser port fritzsche/WebMorseRunner. https://github.com/VE3NEA/MorseRunner , https://github.com/fritzsche/WebMorseRunner
- RufzXP: high-speed callsign copying trainer, adaptive WPM. https://www.dxzone.com/dx17936/rufzxp.html
- Morse Code World "Ultimate QSO" (experimental): generates self-consistent QSOs (ragchew, POTA, SOTA) with LICW/CW Academy presets. Band conditions include location/season/hour-based noise floor, lightning crashes, fading, receiver filter width, AGC, S-unit signal strength and 0–6 other stations at their own speed, pitch and fist. Copying vs sending modes, log card marking, cut numbers, closing-code conventions. Non-interactive scripted overs ("exactly one station answers"). https://morsecode.world/labs/qso/
- DS1UOV's AI CW Radio (Android): LLM-powered CW QSO operators, Koch trainer, RufzXP-style callsign trainer, QRN/QRM/QSB tied to space weather, contest pileups, straight key/paddle. https://play.google.com/store/apps/details?id=com.commonsourcelab.cw_radio
- 7m4mon/cw_qso_session_with_chatgpt: terminal GPT-4 CW QSO, renders replies to WAV. Proof that LLM QSO works; has an API bill. https://github.com/7m4mon/cw_qso_session_with_chatgpt/
- Morserino-32: hardware Koch trainer, iambic keyer; M32 Trainer browser copy trainer. https://github.com/oe1wkl/Morserino-32
- G4FON Koch Method Morse Trainer (Windows). https://www.g4fon.net/CW%20Trainer.php
- Paddle hardware for browsers: Vail Adapter shows up as USB keyboard + MIDI, with keyer and sidetone on the adapter (low latency). VBand USB adapter; some interfaces emulate left/right Ctrl. WebHID (VBand) and Web Serial (Morserino, WinKeyer) are Chrome/Edge desktop only. https://github.com/Vail-CW/vail-adapter , https://vailadapter.com/gettingstarted , https://morsetrainerpro.com/unified-tx-practice.html
- Browser send practice with decoded text, WPM and per-character timing: Morse Trainer Pro "Unified TX Practice" (link above).

**What's missing / our angle:** no tool I found combines staged Morse Mania-style receive + send learning, callsign-first drills, and an *interactive two-way* QSO partner with a realistic HF channel, running client-side at near-zero cost. Ultimate QSO is scripted; DS1UOV uses LLMs (cost/hosting unclear); Morse Runner is contest-only.

## 2. Product shape
Two connected halves:
A. **Trainer** (Morse Mania + LCWO): learn and send characters, then words, prosigns/Q-codes, callsigns.
B. **QSO partner**: two-way CW contacts in a Clean mode and an On-air mode.
Bridge: trainer stages unlock QSO scenarios (e.g. callsign stage passed -> "answer a CQ" scenario).

### Trainer design (carry-overs)
- Stages: letters (simple first) -> numbers -> punctuation -> prosigns (AR, SK, BT, KN, BK, AS) -> Q-codes and abbreviations (RST, UR, NAME, QTH, RIG, ANT, WX, PWR, AGN, PSE, TU, 73, CQ, DE, K) -> words -> **callsigns** -> phrases -> short exchanges.
- Receive: progress ring per item, speed-weighted credit, replays, 3-step hints, randomised on-screen keyboard, cumulative challenge levels (optional gate), review of past levels.
- Send: straight-key button/space bar or paddles; per-symbol green feedback; compare your pattern with the correct one; adjustable timing tolerance; Playground.
- From LCWO: Koch ordering option, separate character and Farnsworth speeds, code groups, word training, callsign training (RufzXP-style adaptive speed), copy-behind spacing, stats.
- Adaptive review: weight items by recent errors (like Morse Mania's smart custom level). Use spaced repetition for review scheduling.
- Default character speed 20 WPM, Farnsworth lower, as both Morse Mania and Koch recommend.

## 3. QSO partner architecture
**Recommendation: deterministic QSO state machine + template/grammar generator for MVP; optional small LLM later, only for ragchew variety.**

- The state machine owns the contact: CQ -> answer -> exchange (RST, name, QTH, rig...) -> sign-off (73, SK). It holds the partner's fixed identity (callsign, name, QTH, RST) for the whole QSO, so nothing drifts.
- Callsigns come from a validator built on real prefix allocations (ITU/DXCC prefix table), with realistic formats and optional /P, /M, /QRP. The partner always echoes the user's call exactly as decoded, or asks AGN?/CALL? if unsure.
- Partner replies are picked from authored templates per state, filled with slots. This gives authentic terse CW, zero API cost, instant replies, and offline use.
- Recovery behaviours: AGN, ?, RPT CALL, QRS (please slow down), QSZ, partial repeats, and the user can ask for repeats.
- Small LLM (optional, v2): only chooses ragchew content (WX, rig chat) inside a constrained grammar or JSON schema; the state machine validates output and falls back to templates if it breaks format. Can run in-browser: Qwen2.5-0.5B-Instruct q4 is listed at about 278 MB for WebLLM (https://raw.githubusercontent.com/LocalMode-AI/LocalMode/HEAD/packages/webllm/README.md). Needs WebGPU, which rules out some phones.
- Fine-tuning: **not needed for MVP.** A 0.5–3B model can't reliably guarantee callsign/RST correctness on its own, and templates already produce authentic output. If Edmund wants it later: a few thousand curated QSO turns (authored templates + public contest/QSO logs, checked by Edmund/Kevin), LoRA on a 0.5–1.5B model. Estimate, not measured: under a few GPU-hours on one consumer GPU. Only worth compute if ragchew variety becomes a goal.
- Hosted API: rejected as default, same reason as the voice QSO app (bill drain). Could be an opt-in bring-your-own-key.
- Latency: a CW operator expects a reply within roughly 0.5–2 s (my estimate). Templates respond in milliseconds; the delay can be set per "operator personality".

### Modes
- **Clean (simulator):** ideal tone, fixed speed, optional live transcript, hints, replay, slower turn pacing, feedback on the user's sending (decoded text, timing).
- **On-air:** real prefix callsigns, QSB, QRN, QRM, band noise floor by band, human fist variation, pitch offsets, cut numbers, occasional operator quirks, repeats and error recovery. Difficulty presets from easy to pileup.

## 4. Audio and keyer pipeline (Web Audio, AudioWorklet; or Rust/WASM shared with TDIGI later)
Chain per station: text -> keyer timing -> envelope -> tone oscillator -> per-station gain/QSB -> mix with QRM stations -> receiver filter -> QRN/noise floor -> AGC -> output.
- Keying: raised-cosine (or cosine) rise/fall of about 5 ms. ARRL recommends about 5 ms rise/fall to avoid key clicks (https://ham.stackexchange.com/questions/1423/preventing-cw-key-clicks). Dit = 1 unit, dah = 3, intra-char gap = 1, char gap = 3, word gap = 7; Farnsworth stretches the gaps.
- Pitch: 400–1000 Hz, default around 600 Hz. Each QRM station gets its own pitch offset.
- Receiver filter: biquad band-pass, 250 / 500 Hz presets, plus ringing behaviour.
- QSB: slow multiplicative fading (sum of slow random LFOs, seconds-scale), occasional deep fades that swallow characters. Flutter as fast amplitude modulation for a rare variant.
- QRN: filtered noise floor plus Poisson-timed lightning crashes (damped bursts), heavier on low bands/night/summer, as Ultimate QSO models.
- QRM: 1–6 other CW stations at nearby pitches, own speeds and fists, sending CQs/QSOs; occasional carriers or splatter.
- Human fist: per-operator timing offsets (dah weight, spacing), small random jitter, occasional mistakes followed by an error correction (a run of dits, "EEEEEEEE") and resend.
- User input: straight key (space, touch), iambic A/B paddles (left/right arrows, Ctrl keys, on-screen paddles, touch), USB adapters via keyboard emulation (works everywhere), MIDI (Web MIDI), WebHID/Web Serial (Chrome/Edge desktop). Sidetone generated locally.
- Decoder for user sending: key-event timing (no audio needed), adaptive dit-length estimate, element/char/word gap classification; report decoded text, WPM, dit/dah ratio, spacing consistency, per-character errors.
- Scheduler: use AudioWorklet/audio clock timestamps, not setTimeout, so timing stays accurate.

## 5. Platform and cost
- Static web app (PWA, offline) on Cloudflare Pages: near-zero hosting, runs on phone and desktop, no Mac needed to build. Fits "tight budget".
- Progress stored locally (IndexedDB); optional export.
- iOS native later only if Edmund wants it.
- UI: near-black, one quiet accent, no red/orange (use a different colour for error marks, e.g. the accent or dim/bright contrast), no cards-on-cards. All copy as placeholders logged in docs/NEW-STRINGS.md for Edmund.

## 6. Roadmap
- **MVP:** Trainer receive stages (letters -> numbers -> prosigns/Q-codes -> callsigns), send practice with straight key + keyboard paddles and timing feedback, challenge levels, Clean-mode QSO with state machine + templates, callsign generator/validator, basic pitch/speed settings. Tests: timing unit tests on generated envelopes, callsign validator property tests, QSO state transition tests, decoder round-trip with synthetic fists.
- **v1:** On-air mode DSP (QSB, QRN, QRM, filter, fist jitter, error corrections), LCWO-style callsign trainer with adaptive speed, adaptive review, USB adapter support, progress stats.
- **v2:** iambic A/B full keyer emulation with MIDI, pileups/contest scenarios, POTA/SOTA formats, optional in-browser small model for ragchew, optional TDIGI integration.

## 7. What we need from Edmund
1. Platform: web/PWA first (recommended), or iOS?
2. Audience: beginners learning from scratch, licensed hams preparing for first CW QSO, or both?
3. Which trainer style leads: Morse Mania staged levels, Koch, or both as options?
4. What he meant by "MorseMachine" (not found on LCWO).
5. Small model: OK to start with templates and skip fine-tuning? If he still wants it, what compute?
6. Key hardware he owns or wants supported (straight key, paddles, Vail/VBand adapter).
7. Name/branding; he'll write final copy.
8. QSO conventions to model: US/ARRL vs IARU/EU closing styles, cut numbers.

---

## Locked-In Decisions (Edmund, 2026-12-22)

- **Name:** **CW MAN** (companion to CW boi)
- **Platforms:** **Both** — offline-capable Cloudflare Pages web app for full training + native iOS SwiftUI app for on-the-go learning (like Morse Mania).
  - **Architecture:** Shared Rust core (`cw-man-core`) compiled to WASM (web) and XCFramework/UniFFI (iOS) for 100% parity across curriculum, ITU callsign generator, QSO state machine, adaptive Morse decoder, and HF DSP engine.
- **Audience:** **Both** total beginners from scratch and licensed hams preparing for their first HF CW QSO.
- **Default Trainer Order:** **Morse Mania** simple-first stages by default, with **Koch** as an option.
- **Small Model & Compute:** MVP uses deterministic QSO state machine + authored templates (zero API bill drain, guaranteed callsign/RST accuracy). For optional v2 ragchew variety, Edmund has a home **RTX 3080 (10 GB VRAM)** and an **M4 Pro MacBook Pro (24 GB)** — plenty for QLoRA fine-tuning a 0.5B–1.5B CW ragchew model to run locally on-device (MLX/CoreML on iOS, WebGPU on web) inside state-machine guardrails.
- **Key Hardware:** No physical key yet, but ready from day one for proper keys/paddles (USB keyboard adapters like Vail/VBand, MIDI, WebHID/Web Serial on desktop web, external HID/MIDI on iOS) alongside touch/keyboard straight key and iambic A/B paddles.
- **QSO Conventions & Presets:** Mixed US/ARRL + IARU/EU conventions, dedicated **ragchew presets**, plus POTA/SOTA, Contest/5NN (with cut numbers), SKCC slow-speed, and a **Singapore / Asia-Pacific 20 m** band preset (from @kevin).

## Edmund's additions, 24 Dec 2026

- Decode practice uses an iPhone-style on-screen keyboard with a progress ring around each key, like Morse Mania.
- On-air QSOs mix sending and receiving. While the bot sends, the user types what they copy, and the app checks it against what was sent instead of trusting that they copied it.
- First-round mockups rejected: too neon, too alike, too LLM-looking. Round two is in /workspace/cw-man-mockups-v2.

## `vail-decoder` integration plan (added 28 Dec 2026)

Source: https://github.com/TheRealKamisama/vail-decoder (pure portable C99 CW/Morse decoder core, GPL-3.0, zero deps beyond libc, 8 kHz audio + complex IQ front end, ~1.5 MB RAM, 10.625 ms streaming frames, single public header `src/vail.h`).

- **Where it fits in `cw-man`:**
  1. **Live audio-in / acoustic & rig practice:** Let users decode real CW audio from a transceiver, WebSDR/KiwiSDR stream, mic/sidetone, or practice keyer audio in real time (10.625 ms streaming frames at 8 kHz) — useful for verifying what you just sent with a physical key/speaker, or grading copy against live off-air signals alongside the deterministic QSO bot.
  2. **Reference/grade decoder for straight-key & paddle sending:** Pair `vail-decoder`'s adaptive WPM/timing tracker with our key-event decoder so straight-key audio/sidetone sending gets real-world "would an actual CW decoder copy my fist?" feedback in Playground and QSO modes.
- **Stack wiring (100% web + iOS parity):**
  - **Shared core (`cw-man-core`):** Wrap `vail-decoder`'s `src/*.c` behind a tiny Rust FFI adapter crate (`cw-man-vail`), reusing the exact same bindings/packaging pattern being built for `tdigi`.
  - **iOS:** Compile the C99 sources natively inside the `cw-man-core` XCFramework (`clang -std=c99`, zero external deps, ~1.5 MB RAM fits easily on iPhone).
  - **Web:** Compile the same C99 sources to WebAssembly (`clang --target=wasm32` / Emscripten or `wasm32-unknown-unknown` with a thin libc shim / WASI-style build) running inside an `AudioWorklet` downsampling mic/WebSDR audio to 8 kHz 10.625 ms frames.
- **License note to decide before iOS App Store shipping:** `vail-decoder` is **GPL-3.0**. That is totally fine if `cw-man` itself is released under GPL-3.0 (great for web/open-source builds), but **GPL-3.0 is incompatible with Apple App Store DRM terms** unless the copyright holder grants an exception or `vail-decoder` is kept optional / web-only / cleanly isolated from an App Store binary. Flag this to Edmund before locking in the iOS distribution model.
