import XCTest
@testable import CWMan

final class PracticeTests: XCTestCase {
    private var store: UserDefaults!
    private var suite: String!

    override func setUp() {
        suite = "CWManTests-" + UUID().uuidString
        store = UserDefaults(suiteName: suite)
    }

    override func tearDown() {
        store.removePersistentDomain(forName: suite)
    }

    func testBridgeAndBorrowedPCM() throws {
        let pattern: String = try Core.ask(["op": "encode", "text": "ET"])
        XCTAssertEqual(pattern, ". -")
        let settings = Settings()
        let first = try Core.audio(settings.audio("E", speed: 20, seed: 0, onAir: false))
        let second = try Core.audio(settings.audio("TEST", speed: 20, seed: 0, onAir: false))
        XCTAssertGreaterThan(second.count, first.count)
        XCTAssertTrue(first.allSatisfy(\.isFinite))
        XCTAssertTrue(first.contains { abs($0) > 0.001 })
        XCTAssertThrowsError(try Core.ask(["op": "unknown"]) as String)
    }

    func testResumeAndKoch() throws {
        var p = Practice(defaults: store)
        try p.configure(p.settings)
        try p.start(0, direction: .receive)
        let target = try XCTUnwrap(p.training?.target)
        XCTAssertTrue(["E", "T"].contains(target))
        try p.train(answer: target)
        XCTAssertEqual(p.training?.correct, true)
        var resumed = Practice(defaults: store)
        try resumed.configure(resumed.settings)
        try resumed.start(0, direction: .receive)
        XCTAssertEqual(resumed.training?.hits, 1)
        XCTAssertGreaterThan(resumed.training?.rings[target] ?? 0, 0)
        var options = resumed.settings
        options.koch = true
        try resumed.configure(options)
        try resumed.start(0, direction: .send)
        XCTAssertEqual(resumed.training?.items, ["K", "M"])
        try resumed.train(answer: resumed.training?.target, timingOk: false)
        XCTAssertEqual(resumed.training?.correct, false)
    }

    func testChallengeRetry() throws {
        var p = Practice(defaults: store)
        try p.configure(p.settings)
        let level = try XCTUnwrap(p.levels.firstIndex(where: \.challenge))
        try p.start(level, direction: .receive)
        for _ in 0..<3 { try p.train(answer: "WRONG") }
        XCTAssertEqual(p.training?.failed, true)
        try p.start(level, direction: .receive)
        XCTAssertEqual(p.training?.mistakes, 0)
    }

    func testCallsignUnlock() throws {
        var p = Practice(defaults: store)
        try p.configure(p.settings)
        XCTAssertFalse(p.presets.contains(.answer))
        let level = try XCTUnwrap(p.levels.firstIndex { $0.kind == "callsigns" })
        try p.start(level, direction: .receive)
        for _ in 0..<50 where p.training?.complete == false {
            let target = try XCTUnwrap(p.training?.target)
            try p.train(answer: target)
        }
        XCTAssertTrue(p.presets.contains(.answer))
        var resumed = Practice(defaults: store)
        try resumed.configure(resumed.settings)
        try resumed.start(0, direction: .receive)
        XCTAssertTrue(resumed.presets.contains(.answer))
    }

    func testPOTA() throws {
        var p = Practice(defaults: store)
        try p.qso("start", newSeed: 0)
        XCTAssertEqual(p.contact?.phase, .receive)
        XCTAssertEqual(p.contact?.rx, "K0EDL DE VK3ALT/P UR 579 579 IN AU-0123 NAME PETE BK")
        try p.qso("check", text: "K0EDL DE VK3AIT/P UR 597 579 IN AU-0123 NAME PETE BK")
        let checked = try XCTUnwrap(p.contact)
        XCTAssertEqual(checked.phase, .checked)
        XCTAssertLessThan(checked.accuracy, 100)
        XCTAssertEqual(checked.yours.count, checked.sent.count)
        try p.qso("send")
        XCTAssertEqual(p.contact?.phase, .send)
        try p.qso("send", text: "WRONG")
        XCTAssertEqual(p.contact?.accepted, false)
        try p.qso("send", text: "R TU UR 559 559 NAME EDMUND BK")
        XCTAssertEqual(p.contact?.phase, .done)
    }

    func testAllPresets() throws {
        for preset in Preset.allCases {
            var p = Practice(defaults: store)
            var settings = p.settings
            settings.preset = preset
            settings.air = true
            try p.configure(settings)
            try p.qso("start", newSeed: 37)
            try p.qso("slower")
            XCTAssertLessThan(try XCTUnwrap(p.contact?.wpm), 20)
            for _ in 0..<10 where p.contact?.phase != .done {
                let rx = try XCTUnwrap(p.contact?.rx)
                try p.qso("check", text: rx)
                XCTAssertEqual(p.contact?.accuracy, 100)
                try p.qso("send")
                let tx = try XCTUnwrap(p.contact?.tx)
                try p.qso("send", text: tx)
                XCTAssertEqual(p.contact?.accepted, true)
            }
            XCTAssertEqual(p.contact?.phase, .done)
        }
    }

    func testDeviceMappingAndOverlappingInputs() throws {
        try MainActor.assumeIsolated {
            for base: UInt8 in [0, 60] {
                XCTAssertEqual(Lever(note: base), .key)
                XCTAssertEqual(Lever(note: base + 1), .dit)
                XCTAssertEqual(Lever(note: base + 2), .dah)
                XCTAssertNil(Lever(note: base + 3))
            }
            let keyer = Keyer()
            keyer.change(.key, down: true, at: 100)
            keyer.change(.dit, down: true, at: 120, source: .midi(61))
            keyer.change(.key, down: false, at: 140)
            XCTAssertFalse(keyer.canSubmit)
            keyer.change(.dit, down: false, at: 160, source: .midi(61))
            let final = try XCTUnwrap(keyer.finish())
            XCTAssertEqual(final.text, "E")
            XCTAssertTrue(final.timingOk)
            keyer.clear()
        }
    }

    func testStraightKeyAndIambic() throws {
        try MainActor.assumeIsolated {
            let keyer = Keyer()
            for (start, stop) in [(100.0, 160.0), (340.0, 520.0)] {
                keyer.change(.key, down: true, at: start)
                keyer.change(.key, down: false, at: stop)
            }
            let result = try XCTUnwrap(keyer.finish())
            XCTAssertEqual(result.text, "ET")
            XCTAssertTrue(result.timingOk)
            keyer.clear()
            XCTAssertNil(keyer.finish())
            for (mode, expected) in [("A", ""), ("B", "-")] {
                let next: String = try Core.ask(["op": "paddle", "mode": mode,
                    "last": ".", "squeezed": true, "released": true, "dit": false,
                    "dah": false, "ditMemory": false, "dahMemory": false])
                XCTAssertEqual(next, expected)
            }
        }
    }
}
