import AVFoundation
import Observation
import os

private struct Mixer {
    var samples: [Float] = []
    var position = 0
    var playing = false, loop = false, keyDown = false
    var starts = 0
    var pitch = 600.0, phase = 0.0, envelope = 0.0

    mutating func render(_ output: UnsafeMutableBufferPointer<Float>) {
        let step = 2 * Double.pi * pitch / Double(Core.rate)
        let ramp = 1 / (0.005 * Double(Core.rate))
        for i in output.indices {
            var sample: Float = 0
            if playing && position < samples.count {
                sample = samples[position]
                position += 1
                if position == samples.count {
                    if loop {
                        position = 0
                        starts += 1
                    } else { playing = false }
                }
            }
            if keyDown || envelope > 0 {
                envelope = min(1, max(0, envelope + (keyDown ? ramp : -ramp)))
                sample += Float(0.16 * (1 - cos(.pi * envelope)) * sin(phase))
                phase += step
                if phase > 2 * .pi { phase -= 2 * .pi }
            }
            output[i] = sample
        }
    }
}

@MainActor @Observable
final class Audio {
    private let engine = AVAudioEngine()
    private let mixer = OSAllocatedUnfairLock(initialState: Mixer())
    private var render: Task<Void, Never>?
    private(set) var duration = 0.0
    private(set) var loading = false
    var problem: String?

    init() {
        let format = AVAudioFormat(standardFormatWithSampleRate: Double(Core.rate), channels: 1)!
        let source = AVAudioSourceNode(format: format) { [mixer] _, _, frames, buffers in
            let buffer = UnsafeMutableAudioBufferListPointer(buffers)[0]
            guard let pointer = buffer.mData?.assumingMemoryBound(to: Float.self) else { return noErr }
            let output = UnsafeMutableBufferPointer(start: pointer, count: Int(frames))
            // Never block the audio callback on a UI update.
            if mixer.withLockIfAvailable({ $0.render(output) }) == nil {
                output.update(repeating: 0)
            }
            return noErr
        }
        engine.attach(source)
        engine.connect(source, to: engine.mainMixerNode, format: format)
    }

    func prepare() {
        guard !engine.isRunning else { return }
        do {
            let session = AVAudioSession.sharedInstance()
            try session.setCategory(.playback)
            try session.setPreferredIOBufferDuration(0.005)
            try session.setActive(true)
            try engine.start()
        } catch { problem = error.localizedDescription }
    }

    func load(_ text: String, settings: Settings, speed: Double, seed: UInt32, air: Bool, play: Bool) {
        reset()
        guard !text.isEmpty else { return }
        loading = true
        render = Task {
            do {
                let samples = try await Task.detached(priority: .userInitiated) {
                    try Core.audio(settings.audio(text, speed: speed, seed: seed, onAir: air))
                }.value
                guard !Task.isCancelled else { return }
                duration = Double(samples.count) / Double(Core.rate)
                mixer.withLock { $0.samples = samples }
                if play { toggle() }
            } catch {
                if !Task.isCancelled { problem = error.localizedDescription }
            }
            if !Task.isCancelled { loading = false }
        }
    }

    var status: (seconds: Double, playing: Bool, loop: Bool) {
        mixer.withLock { (Double($0.position) / Double(Core.rate), $0.playing, $0.loop) }
    }
    var replays: Int { mixer.withLock { max(0, $0.starts - 1) } }

    func toggle(restart: Bool = false) {
        prepare()
        mixer.withLock {
            if restart || $0.position == $0.samples.count { $0.position = 0 }
            $0.playing = restart || !$0.playing
            if $0.playing && $0.position == 0 { $0.starts += 1 }
        }
    }
    func seek(_ fraction: Double) {
        mixer.withLock {
            $0.position = max(0, min(Int(fraction * Double($0.samples.count)), $0.samples.count - 1))
        }
    }
    func repeatTrack() { mixer.withLock { $0.loop.toggle() } }
    func tone(_ down: Bool, pitch: Int) {
        if down { prepare() }
        mixer.withLock {
            if down { $0.playing = false }
            $0.pitch = Double(pitch)
            $0.keyDown = down
        }
    }
    func reset() {
        render?.cancel()
        loading = false
        duration = 0
        mixer.withLock { $0 = Mixer() }
    }
    func suspend() {
        reset()
        engine.stop()
        try? AVAudioSession.sharedInstance().setActive(false, options: .notifyOthersOnDeactivation)
    }
}
