import Foundation
import Observation

enum Lever: Hashable {
    case key, dit, dah

    init?(note: UInt8) {
        switch note {
        case 0, 60: self = .key
        case 1, 61: self = .dit
        case 2, 62: self = .dah
        default: return nil
        }
    }
}

enum KeySource: Hashable {
    case touch(Lever), keyboard(Int), midi(UInt8)
}

@MainActor @Observable
final class Keyer {
    var mode = KeyMode.straight
    var speed = 20.0
    var tolerance = 0.6
    var tone: (Bool) -> Void = { _ in }
    private(set) var held = Set<Lever>()
    private(set) var decoded: Decoded?
    private(set) var problem: String?
    private var sources: [KeySource: Lever] = [:]
    private var memory = Set<Lever>()
    private var squeezed = false
    private var last = ""
    private var marks: [[Double]] = []
    private var began: Double?
    private var boundary: Task<Void, Never>?
    private var settle: Task<Void, Never>?
    var canSubmit: Bool { !marks.isEmpty && began == nil && boundary == nil }
    private var unit: Double { 1200 / speed }
    private var now: Double { ProcessInfo.processInfo.systemUptime * 1000 }

    func change(_ lever: Lever, down: Bool, at timestamp: Double? = nil, source: KeySource? = nil) {
        guard mode == .straight || lever != .key else { return }
        guard !down || marks.count < 4096 else { return }
        let id = source ?? .touch(lever)
        sources[id] = down ? (mode == .straight ? .key : lever) : nil
        let current = Set(sources.values)
        guard held != current else { return }
        held = current
        if mode == .straight {
            if down { begin(timestamp ?? now) } else { end(timestamp ?? now) }
        } else {
            if down { memory.insert(lever) }
            if held.count == 2 { squeezed = true }
            if boundary == nil { next() }
        }
    }

    private func next() {
        boundary = nil
        guard marks.count < 4096 else { return }
        do {
            let mark: String = try Core.ask(["op": "paddle", "mode": mode.rawValue,
                "dit": held.contains(.dit), "dah": held.contains(.dah),
                "ditMemory": memory.contains(.dit), "dahMemory": memory.contains(.dah),
                "last": last, "squeezed": squeezed, "released": held.isEmpty])
            memory.removeAll()
            squeezed = held.count == 2
            last = mark
            guard !mark.isEmpty else { return }
            let start = now
            begin(start)
            let stop = start + unit * (mark == "." ? 1 : 3)
            let gapEnd = stop + unit
            boundary = Task { [weak self] in
                guard let self else { return }
                do {
                    try await Task.sleep(for: .milliseconds(max(0, stop - self.now)))
                    self.end(stop)
                    try await Task.sleep(for: .milliseconds(max(0, gapEnd - self.now)))
                    self.next()
                } catch { return }
            }
        } catch { problem = error.localizedDescription }
    }

    private func begin(_ time: Double) {
        settle?.cancel()
        began = max(time, marks.last?.last ?? 0)
        tone(true)
    }

    private func end(_ time: Double) {
        tone(false)
        guard let start = began else { return }
        began = nil
        marks.append([start, max(time, start + 1)])
        decode(flush: false)
        settle = Task { [weak self, unit] in
            do { try await Task.sleep(for: .milliseconds(unit * 3.3)) } catch { return }
            self?.decode(flush: false)
        }
    }

    private func decode(flush: Bool) {
        do {
            decoded = try Core.ask(["op": "decodeKey", "wpm": speed, "tolerance": tolerance,
                "now": now, "marks": marks, "flush": flush])
        } catch {
            decoded = nil
            problem = error.localizedDescription
        }
    }

    func finish() -> Decoded? {
        guard canSubmit else { return nil }
        decode(flush: true)
        return decoded
    }

    func clear() {
        boundary?.cancel()
        settle?.cancel()
        boundary = nil
        began = nil
        tone(false)
        sources.removeAll()
        held.removeAll()
        marks.removeAll()
        memory.removeAll()
        last = ""
        squeezed = false
        decoded = nil
        problem = nil
    }
}
