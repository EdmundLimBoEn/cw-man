# Sending with CW MAN

Open Settings, select **Straight key**, **Iambic A** or **Iambic B**, then save. Try Playground first. The trainer and QSO sending screens use the same controls and local sidetone.

## Controls

- Hold the round key or **Space** for a straight mark. At 20 WPM, tap for about 60 ms for a dit or hold for 180 ms for a dah. Leave one dit between elements, three between letters and seven between words.
- With paddles, press the left pad or **←** for dits and the right pad or **→** for dahs. Hold to repeat. Squeeze both to alternate. Each touch stays on its original pad until lifted or cancelled. A focused pad also works with Space or Enter.
- USB keyboard adapters work without a connection prompt. Left/right Ctrl, 1/3 and 9/0 (including the number pad) map to dit/dah. In straight mode either contact, including either arrow, acts as a straight key. Ctrl itself keys immediately, so leave the sending screen before using Ctrl shortcuts. Keyboard shortcuts pause in text fields and open dialogs.
- The first paddle pressed starts the sequence. A simultaneous pair starts with a dit. Releasing both during a squeeze finishes the current element in A. B adds one opposite element. A separate tap during a mark or its following gap is remembered for the next element.

## Connecting a device

Use a secure context (HTTPS or localhost) and a browser that exposes the chosen API. Use Settings to enable a transport and grant browser access. Select the same transport again to disconnect. Connections stay active across screen changes within the tab. Input goes only to the mounted sending screen. CW MAN reads contacts and produces local audio. It sends no keying commands, MIDI configuration or serial data to the device.

### MIDI

Enable MIDI output on the adapter first. For host-side paddles, select passthrough on the adapter. For an adapter that already generates timed marks, choose Straight key in CW MAN. The low notes follow the [Vail Adapter MIDI specification](https://github.com/Vail-CW/vail-adapter/blob/master/docs/MIDI_INTEGRATION_SPEC.md). A second set works on ordinary MIDI keyboards.

| Contact | Adapter note | Keyboard note |
| --- | ---: | ---: |
| Straight | 0 | 60 |
| Dit | 1 | 61 |
| Dah | 2 | 62 |

Any connected input and any channel can send Note On with positive velocity to close and Note Off or Note On with zero velocity to open. CC 120 or 123 releases that channel. The app tracks each port, channel and note independently and follows hot-plug events. No SysEx access is requested.

### WebHID and Serial

These two protocols are for compatible firmware or a bridge. They do not implement a vendor command set such as WinKeyer. For devices that emulate a keyboard use the keyboard bindings above.

Send the complete contact state on each change, including a zero on release. Bit 0 (1) means dit, bit 1 (2) dah, bit 2 (4) straight. Combine contacts with bitwise OR. Paddles ignore the straight bit. In straight mode any nonzero state closes the key. Duplicate states are harmless. Debounce in firmware.

- **WebHID** uses a vendor-defined collection with usage page `0xff00`, no report IDs (browser report ID 0) and a single unsigned byte of input, 0–7. Example raw report sequence for a squeeze starting on the left is `01 03 00`, each byte in its own report. See [Chrome's HID guide](https://developer.chrome.com/docs/capabilities/hid).
- **Web Serial** uses 115200 baud, 8 data bits, no parity, 1 stop bit and no flow control. Each line contains one ASCII digit 0–7 followed by LF or CRLF. For example `4\n0\n` closes and opens a straight key. Send each change immediately. Device or OS buffering can distort manual timing because the protocol has no timestamps. Invalid lines are ignored. See [Chrome's serial guide](https://developer.chrome.com/docs/capabilities/serial).

## Timing and integration

`mountKey` takes a settings snapshot. Remount on a mode, speed or pitch change. The caller owns the output, Clear and Submit. `change` receives the mark pattern at key-up and completed text after a letter pause. `flush()` stops repeats and returns the current decoding immediately, including a started paddle element at its scheduled length. `clear()` resets the buffer. `destroy()` removes listeners and controls. Blur or a modal interrupts keying and discards any unfinished straight press. An already scheduled paddle tone can finish.

- At each paddle boundary, pass held contacts, taps since the previous decision, the previous mark and squeeze/release flags to `paddle`. Consume memory after the decision. The web client schedules both edges on the audio clock and wakes shortly before the next boundary. A busy main thread can delay the next mark.
- `decodeKey` accepts up to 4096 ordered, non-overlapping millisecond pairs on the same clock as `now`. Clear or submit before continuing at that limit. One unit starts at 1200 / WPM ms. A rolling median of the last nine plausible mark lengths, normalized by 1 or 3 and seeded with two nominal samples, tracks the fist. The classification thresholds are two units for a dah, two for a letter gap and five for a word gap. A long final pause never adds a trailing space. Farnsworth playback settings do not change sending thresholds.
- `pattern` includes pending marks. `text` excludes the final group until two units of silence or `flush: true`. `wpm` reports the estimated character speed. `ratio` is mean dah length divided by mean dit length, defaulting to 3 until both occur. `spacing` is the population coefficient of variation after dividing gaps by their expected lengths in units (1, 3 or 7).
- Timing grades compare each mark and internal gap to the **configured** speed using fractional tolerance (0.2–1.2). `errors` lists zero-based mark indices once each, excluding separators. A gap error belongs to the preceding mark. `timingOk` means the list is empty. The trainer separately checks the decoded answer.

Run `cargo test keyer` for synthetic fists and paddle decisions. After building the app, run `bun run e2e input.spec.ts` for Chromium tests with the WASM decoder, touch events, keyboard input and simulated devices.
