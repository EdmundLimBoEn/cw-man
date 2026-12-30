import Foundation
import Observation
import UIKit

enum Page: String, CaseIterable { case trainer = "Trainer", qso = "On air" }

@MainActor @Observable
final class Radio {
    let audio = Audio()
    let keyer = Keyer()
    let midi = MIDIInput()
    var practice = Practice()
    var page = Page.trainer
    var editing = false
    var active = true
    var problem: String?
    var copy = ""
    var feedback = ""
    var hints = 0
    var rows = KeyboardLayout.standard
    private var started = 0.0

    var settings: Settings { practice.settings }
    var drill: Training? { practice.training }
    var contact: Contact? { practice.contact }
    var level: Level? { practice.levels.indices.contains(practice.level) ? practice.levels[practice.level] : nil }
    var speed: Double {
        (page == .qso ? contact?.wpm : drill?.wpm) ?? Double(settings.wpm)
    }
    var sending: Bool {
        if page == .qso { return contact?.phase == .send }
        return practice.direction == .playground || (practice.direction == .send && drill?.finished == false)
    }
    var singleKey: Bool {
        page == .trainer && drill?.items.allSatisfy { $0.count == 1 } == true
    }

    init() {
        keyer.tone = { [weak self] down in
            guard let self else { return }
            self.audio.tone(down, pitch: self.settings.pitch)
        }
        midi.event = { [weak self] note, down in
            guard let self, self.active, !self.editing, self.sending else { return }
            guard let lever = Lever(note: note) else { return }
            self.keyer.change(lever, down: down, source: .midi(note))
        }
        midi.disconnect = { [weak self] in self?.keyer.clear() }
    }

    func configure(_ new: Settings) {
        do {
            if settings != new || practice.levels.isEmpty {
                let restartDrill = practice.levels.isEmpty || settings.koch != new.koch ||
                    settings.wpm != new.wpm || (practice.training == nil && practice.direction != .playground)
                try practice.configure(new)
                if restartDrill {
                    try practice.start(practice.level, direction: practice.direction)
                    feedback = ""
                    copy = ""
                    hints = 0
                }
                rows = KeyboardLayout.rows(shuffle: new.shuffle)
            }
            refresh()
        } catch { problem = error.localizedDescription }
    }

    func start(_ index: Int, _ direction: Direction) {
        do {
            try practice.start(index, direction: direction)
            feedback = ""
            copy = ""
            hints = 0
            rows = KeyboardLayout.rows(shuffle: settings.shuffle)
            refresh()
        } catch { problem = error.localizedDescription }
    }

    func refresh(play: Bool = false) {
        audio.reset()
        keyer.clear()
        guard active && !editing else { return }
        started = ProcessInfo.processInfo.systemUptime
        keyer.mode = settings.mode
        keyer.speed = speed
        keyer.tolerance = settings.tolerance
        if sending { audio.prepare() }
        if page == .qso {
            if let c = contact, c.phase != .send {
                audio.load(c.rx, settings: settings, speed: speed, seed: practice.seed, air: settings.air, play: play)
            }
        } else if let drill, !drill.finished {
            audio.load(drill.target, settings: settings, speed: speed, seed: 0, air: false,
                       play: play && practice.direction == .receive)
        }
    }

    func switchPage(_ next: Page) {
        guard page != next else { return }
        page = next
        feedback = ""
        copy = ""
        refresh()
    }

    func qso(_ action: String, text: String = "") {
        do {
            try practice.qso(action, text: text)
            copy = ""
            refresh(play: contact?.phase == .receive || contact?.phase == .done)
        } catch { problem = error.localizedDescription }
    }

    func type(_ key: String) {
        guard !editing && active && !sending else { return }
        if page == .trainer {
            guard let drill, !drill.finished else { return }
            if singleKey {
                if drill.items.contains(key) { grade(key) }
                return
            }
        } else if contact?.phase != .receive { return }
        if key == "⌫" {
            if !copy.isEmpty { copy.removeLast() }
        } else if copy.count < 512 { copy += key }
    }

    func submit() {
        if sending {
            guard let result = keyer.finish(), !result.text.isEmpty else { return }
            if page == .qso { qso("send", text: result.text) }
            else if practice.direction == .send { grade(result.text, sent: result) }
        } else if !copy.trimmingCharacters(in: .whitespaces).isEmpty {
            if page == .qso { qso("check", text: copy) }
            else { grade(copy) }
        }
    }

    private func grade(_ answer: String, sent: Decoded? = nil) {
        guard let previous = drill, !previous.finished else { return }
        do {
            let elapsed = (ProcessInfo.processInfo.systemUptime - started) * 1000
            try practice.train(answer: answer, elapsed: elapsed, hints: hints,
                               replays: audio.replays, timingOk: sent?.timingOk ?? true)
            feedback = drill?.correct == true ? "✓  \(answer)" : "×  \(answer)  ·  \(previous.target)"
            if let sent, drill?.correct != true {
                feedback += "\nSent  \(sent.pattern)\nTarget  \(previous.pattern)"
            }
            hints = 0
            copy = ""
            refresh(play: true)
        } catch { problem = error.localizedDescription }
    }

    func press(_ key: UIKey, down: Bool, time: Double) -> Bool {
        guard active && !editing && !key.modifierFlags.contains(.command) else { return false }
        let code = key.keyCode.rawValue
        if sending {
            let lever: Lever
            switch code {
            case 44: lever = .key
            case 80, 224, 30, 38, 89, 97: lever = .dit
            case 79, 228, 32, 39, 91, 98: lever = .dah
            case 40: if down { submit() }; return true
            default: return false
            }
            keyer.change(lever, down: down, at: time, source: .keyboard(Int(code)))
        } else if down {
            switch code {
            case 40: submit()
            case 42: type("⌫")
            default:
                let character = key.characters.uppercased()
                guard character.count == 1, character.first?.isASCII == true else { return false }
                type(character)
            }
        }
        return true
    }
}

enum KeyboardLayout {
    static let standard = ["1234567890", "QWERTYUIOP", "ASDFGHJKL", "ZXCVBNM"]
    static func rows(shuffle: Bool) -> [String] {
        guard shuffle else { return standard }
        var letters = standard.dropFirst().joined().shuffled()
        return [String(standard[0].shuffled())] + standard.dropFirst().map { row in
            defer { letters.removeFirst(row.count) }
            return String(letters.prefix(row.count))
        }
    }
}
