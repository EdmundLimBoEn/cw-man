import CoreMIDI
import SwiftUI
import UIKit

// USB keyboard adapters report HID usages even when the active layout is non-US.
struct HardwareKeyboard: UIViewRepresentable {
    let handle: (UIKey, Bool, Double) -> Bool

    func makeUIView(context: Context) -> Receiver { Receiver() }
    func updateUIView(_ view: Receiver, context: Context) {
        view.handle = handle
        if view.window != nil && !view.isFirstResponder { view.becomeFirstResponder() }
    }

    final class Receiver: UIView {
        var handle: ((UIKey, Bool, Double) -> Bool)?
        override var canBecomeFirstResponder: Bool { true }
        override func didMoveToWindow() {
            super.didMoveToWindow()
            if window != nil { becomeFirstResponder() }
        }

        private func unused(_ presses: Set<UIPress>, down: Bool) -> Set<UIPress> {
            presses.filter { press in
                guard let key = press.key else { return true }
                return handle?(key, down, press.timestamp * 1000) != true
            }
        }
        override func pressesBegan(_ presses: Set<UIPress>, with event: UIPressesEvent?) {
            super.pressesBegan(unused(presses, down: true), with: event)
        }
        override func pressesEnded(_ presses: Set<UIPress>, with event: UIPressesEvent?) {
            super.pressesEnded(unused(presses, down: false), with: event)
        }
        override func pressesCancelled(_ presses: Set<UIPress>, with event: UIPressesEvent?) {
            super.pressesCancelled(unused(presses, down: false), with: event)
        }
    }
}

struct TouchSurface: UIViewRepresentable {
    let handle: (Bool, Double) -> Void
    func makeUIView(context: Context) -> Pad { Pad() }
    func updateUIView(_ view: Pad, context: Context) { view.handle = handle }

    final class Pad: UIControl {
        override func didMoveToWindow() {
            super.didMoveToWindow()
            var parent = superview
            while let view = parent {
                if let scroll = view as? UIScrollView {
                    scroll.delaysContentTouches = false
                    break
                }
                parent = view.superview
            }
        }
        var handle: ((Bool, Double) -> Void)?
        override func touchesBegan(_ touches: Set<UITouch>, with event: UIEvent?) {
            if let touch = touches.first { handle?(true, touch.timestamp * 1000) }
        }
        override func touchesEnded(_ touches: Set<UITouch>, with event: UIEvent?) {
            if let touch = touches.first { handle?(false, touch.timestamp * 1000) }
        }
        override func touchesCancelled(_ touches: Set<UITouch>, with event: UIEvent?) {
            touchesEnded(touches, with: event)
        }
    }
}

@MainActor @Observable
final class MIDIInput {
    private var client = MIDIClientRef()
    private var port = MIDIPortRef()
    private var sources = Set<MIDIEndpointRef>()
    var status = "MIDI off"
    var event: (UInt8, Bool) -> Void = { _, _ in }
    var disconnect: () -> Void = {}

    func connect() {
        guard client == 0 else { refresh(); return }
        let result = MIDIClientCreateWithBlock("CW MAN" as CFString, &client) { [weak self] note in
            guard note.pointee.messageID == .msgSetupChanged else { return }
            Task { @MainActor in self?.refresh() }
        }
        guard result == noErr else { status = "MIDI unavailable"; return }
        let input = MIDIInputPortCreateWithProtocol(client, "Key" as CFString, MIDIProtocolID(rawValue: 1)!, &port) {
            [weak self] list, _ in
            Self.read(list) { note, down in
                Task { @MainActor in self?.event(note, down) }
            }
        }
        guard input == noErr else {
            MIDIClientDispose(client)
            client = 0
            status = "MIDI unavailable"
            return
        }
        refresh()
    }

    private func refresh() {
        guard port != 0 else { return }
        let available = Set((0..<MIDIGetNumberOfSources()).map { MIDIGetSource($0) })
        let removed = sources.subtracting(available)
        if !removed.isEmpty { disconnect() }
        sources.subtract(removed)
        for source in available.subtracting(sources) {
            if MIDIPortConnectSource(port, source, nil) == noErr { sources.insert(source) }
        }
        status = "MIDI sources · \(sources.count)"
    }

    // Packets are variable sized. Walk the original list, never a copied first packet.
    nonisolated private static func read(_ list: UnsafePointer<MIDIEventList>,
                                         emit: (UInt8, Bool) -> Void) {
        guard let offset = MemoryLayout<MIDIEventList>.offset(of: \.packet),
              let wordOffset = MemoryLayout<MIDIEventPacket>.offset(of: \.words) else { return }
        var packet = UnsafeRawPointer(list).advanced(by: offset).assumingMemoryBound(to: MIDIEventPacket.self)
        for _ in 0..<list.pointee.numPackets {
            let count = Int(packet.pointee.wordCount)
            let words = UnsafeRawPointer(packet).advanced(by: wordOffset).assumingMemoryBound(to: UInt32.self)
            var index = 0
            while index < count {
                let word = words[index]
                let type = Int(word >> 28)
                if type == 2 {
                    let status = (word >> 20) & 15
                    let note = UInt8((word >> 8) & 127)
                    if status == 8 || status == 9 {
                        emit(note, status == 9 && word & 127 != 0)
                    } else if status == 11 && (note == 120 || note == 123) {
                        for n: UInt8 in [0, 1, 2, 60, 61, 62] { emit(n, false) }
                    }
                }
                index += [1,1,1,2,2,4,1,1,2,2,2,3,3,4,4,4][type]
            }
            packet = UnsafePointer(MIDIEventPacketNext(packet))
        }
    }
}
