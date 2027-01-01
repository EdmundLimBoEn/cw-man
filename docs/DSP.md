# CW rendering

Use the same request fields for `timeline` and `audio`. For example, this schedules the wanted station in a busy receiver.

```json
{"op":"timeline","text":"CQ CQ DE 9V1CW 9V1CW K","seed":42,"air":true,"difficulty":2,"band":20,"filter":500,"pitch":600,"rate":24000,"wpm":20,"effective":15,"spacing":0}
```

The timeline contains key-down and key-up times in milliseconds, starting at zero. It includes the sending operator's mistakes and corrections. Other stations, receiver ringing and noise appear only in audio. The audio API returns mono floating-point PCM in the range −1 to 1. Copy it before the next audio call on the same thread.

## Timing and limits

A dit lasts `1200 / wpm` ms. A dah lasts three dits and elements within a letter are one dit apart. In PARIS, 31 units stay at character speed. Four letter gaps and one word gap share the remaining time in a 3:3:3:3:7 ratio. Each word gap also gets `spacing` extra character-speed dits. For example, at 20/15 WPM with two extra dits, successive starts of PARIS are 4.12 seconds apart in clean mode.

| Field | Default | Range |
| --- | ---: | --- |
| wpm | 20 | 5–45 |
| effective | 15 | 5–wpm |
| spacing | 0 | 0–20 dits, fractional allowed |
| pitch | 600 | 400–1000 Hz |
| rate | 24000 | 8000–96000 Hz |
| filter | 500 | 250–500 Hz |
| difficulty | 1 | 1–3 |
| band | 20 | 2–160 metres |
| seed | 0 | unsigned 32-bit integer |

Use an integer sample rate. Rate and difficulty round to the nearest integer. Numeric settings are clamped to their ranges. Inputs above 1024 UTF-8 bytes or 8,388,608 samples (about 349 s at 24 kHz, 32 MiB of PCM) return a timeline error and empty audio. An empty message yields empty marks and audio.

## Sound

Clean mode is the default. The oscillator maintains phase through gaps. Each mark has a 5 ms raised-cosine attack and release within its key-down interval. The buffer ends at the nearest sample to the final key-up. Absolute event times are rounded once to avoid drift.

On-air mode uses a seeded simulation. Replaying the same settings reproduces the same exercise. Changing the filter or band preserves the wanted station's timing. The audio has a 30 ms receiver tail and fades at both buffer edges.

- The operator has a characteristic dah weight and spacing, plus jitter on each mark and gap. At levels 2 and 3 a word can start incorrectly. Eight connected dits cancel the partial word and the sender restarts it. There is at most one correction per message. Grade the corrected text.
- Slow fading (QSB) combines two oscillations with occasional deep dips. Some stations have rapid flutter. Each station has its own pitch, signal strength and fade phase.
- Interference (QRM) adds one, three or six CW stations at levels 1, 2 and 3. They repeat short transmissions at individual speeds with independent timing. Levels 2 and 3 can add a steady carrier or splatter from a rapidly keyed neighbour.
- Atmospheric noise (QRN) combines a continuous floor and randomly timed crashes with 24 ms exponential decay. Longer wavelengths increase the noise level and crash rate. This model uses band and difficulty. It has no season, local time or live propagation input.
- Two cascaded band-pass biquads filter the combined signals and static at the selected pitch. Narrowing the filter rejects more interference and increases ringing. Gain control has a 4 ms attack and 320 ms recovery, followed by a soft peak limiter.

Rendering is synchronous and allocates the complete output. Use a worker for long browser requests. Oscillators skip silent intervals and interpolate gain between 5 ms updates. The mixer writes all stations into one PCM buffer.

## Verification and fixtures

From the integrated checkout, run

```sh
CARGO_BUILD_JOBS=2 nice cargo test --locked dsp::tests
CARGO_BUILD_JOBS=2 nice cargo run --locked --release --example render -- target/listening
```

The example creates the selected directory and writes or replaces `clean.wav` and `on-air.wav` there. Both are mono 16-bit PCM at 24 kHz and use the message and settings shown above, with only `air` changed. Compare the spacing, tone edges, signal level and background in the gaps.

Tests measure PCM onset drift across 24 repetitions of PARIS, sample boundaries, silent gaps and spectral leakage. Direct Fourier measurements check the receiver's half-power bandwidth and identify nearby stations during a four-second gap. Other tests exercise correction timing, replay, fading, flutter, static, gain recovery and resource limits.
