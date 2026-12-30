# CW MAN for iOS

SwiftUI, iOS 17 or newer, iPhone and iPad. The app uses the same Rust engine as the web client through `CWCore`. Sending is decoded from key events. Playback uses the shared 24 kHz mono renderer and an AVAudioEngine sidetone. The optional Vail microphone decoder is outside this target.

## Build on a Mac

Use Xcode 16 or newer with the iOS SDK and a simulator runtime, Rust stable via rustup, and XcodeGen. Run these commands from the integrated repository root, where the shared engine and `include/module.modulemap` are present.

```sh
# Install XcodeGen once if needed
brew install xcodegen

./ios/build-core.sh
cd ios
xcodegen generate
xcodebuild -project CWMan.xcodeproj -scheme CWMan \
  -destination 'generic/platform=iOS Simulator' \
  -derivedDataPath DerivedData CODE_SIGNING_ALLOWED=NO build
xcodebuild -project CWMan.xcodeproj -scheme CWMan -showdestinations
```

Choose an available iOS Simulator ID from the last command and use it below.

```sh
SIMULATOR_ID='replace-with-simulator-uuid'
xcodebuild -project CWMan.xcodeproj -scheme CWMan \
  -destination "platform=iOS Simulator,id=$SIMULATOR_ID" \
  -derivedDataPath DerivedData test
```

To run interactively, open the generated project in Xcode, select the CWMan scheme and the same simulator, then Run. For a physical device select a development team and use a unique bundle ID. The asset catalog contains a draft icon matching the web mark. Verify the icon before distribution. Signing and provisioning are not included.

Regenerate the framework after changes to the Rust crate or headers. The script builds arm64 for devices and combines arm64 and x86_64 only for the simulator. Inspect the supported platforms with `plutil -p CWCore.xcframework/Info.plist` in the iOS directory. Regenerate the project after changing sources or the project specification. Both generated artifacts are ignored.

## Checks

The XCTest suite exercises the C bridge, owned PCM, level progress and retry, Koch order, callsign unlock, copy grading, every preset, key timing, overlapping inputs and MIDI mappings. Linux can exercise these parts without an Apple SDK using `./ios/test-core-linux.sh` with Swift 6 and Rust installed. That check parses all Swift files and links only the portable sources.

On the simulator and device, verify the following.

1. Start Receive, play the first prompt, try E and T, and inspect the progress rings. Try all hints, a challenge, a word, a callsign and Koch order. Relaunch to check local progress and settings. Level selection is separate for each order. The engine owns shared history. Unfinished prompts and contacts are transient.
2. In Send and Playground, compare touch and keyboard timing. Space keys straight. Left/right arrows, left/right Control, 1/3 or 9/0 operate paddles. Enable the simulator hardware keyboard for physical input. Test simultaneous paddle release in A and B on a device. Switch apps while keying and verify silence.
3. Connect a CoreMIDI source, select Connect MIDI in Settings, and check the source count. Notes 0/60 key straight and pairs 1/2 or 61/62 operate paddles. Test note-off, zero-velocity note-on, disconnect and reconnect. Check sidetone latency on actual hardware.
4. Start POTA. Copy while listening, deliberately miss a letter, check the aligned lines, then key the prompted reply. Verify an incorrect reply is rejected. Try a repeat and slower request, then compare clean playback with band effects. The seed-zero fixture lives in the tests. Live contacts use random seeds.
