# CW MAN release checklist

## Candidate

- [ ] Review the integration PR and verify GitHub Actions for its final commit. Resolve outstanding review findings.
- [ ] Run the commands in the README from a clean checkout. Check the measured timing, spectral peaks and WAVs at both speeds.
- [ ] Have Edmund review the [copy inventory](NEW-STRINGS.md), callsign formats, POTA and SOTA references, cut numbers and regional exchanges. Confirm that all example identities are suitable for public practice.
- [ ] Check Trainer, Koch, challenges, adaptive review, hand sending and all six QSO presets in current Safari and Chromium. Cover first use, reload, airplane mode, a service worker update, large text, VoiceOver and keyboard-only operation.
- [ ] Exercise an actual USB keyboard adapter, MIDI device, straight key and both iambic modes. Verify release on loss of focus, reconnect, held paddles and simultaneous release. Confirm device-specific HID and serial report formats before claiming support.
- [ ] Listen on phone speakers and headphones. Check for key clicks, clipping, fatigue, pitch, filter response, fades, interference and correct timing under load.
- [ ] Review changes since the last candidate, version numbers, source availability, notices and changelog. Do not tag, merge or publish as part of verification.

## Cloudflare Pages

- [ ] Build with the locked dependencies and Rust WASM target. Pass only the contents of `dist/` to the deploy bot. Keep the source and build instructions for the exact deployed revision accessible.
- [ ] Confirm Edmund’s approval and the intended Pages project with the bot operator. Use the bot for publication.
- [ ] On the approved origin check HTTPS, `application/wasm`, worker registration, offline reload, security headers, device permissions and the previous build’s update path. Retain the previous artifact for rollback.

## Apple

- [ ] On the Mac, build the XCFramework and generate the Xcode project following the iOS instructions. Run a clean simulator build, unit tests and the same trainer and exchange exercises against the native UI. Check the framework slices, Swift imports and runtime audio.
- [ ] Select the development team and final bundle identifier. Verify distribution rights for all linked code, including any optional GPL decoder, before TestFlight or App Store distribution. Obtain appropriate permissions or exclude affected components. Review the app’s own licence and store terms separately.
- [ ] Test a signed device build with the silent switch, interruption, Bluetooth, background transitions, hardware keyboard, CoreMIDI, accessibility and safe areas. Confirm progress survives upgrade.
- [ ] Verify the distribution icon, version and build number, signing profiles, privacy manifest, usage descriptions, App Privacy responses, export compliance, support and privacy URLs, screenshots and release copy.
- [ ] Archive and validate. Obtain approval before uploading to App Store Connect, adding testers, or submitting for review.
