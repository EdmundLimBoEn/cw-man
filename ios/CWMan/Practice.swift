import Foundation

enum KeyMode: String, CaseIterable, Codable {
    case straight, A, B
    var title: String { self == .straight ? "Straight key" : "Iambic \(rawValue)" }
}

enum Preset: String, CaseIterable, Codable {
    case ragchew, pota, sota, contest, skcc, sg20, answer
    var title: String {
        switch self {
        case .answer: "Answer a CQ"
        case .ragchew: "Ragchew"
        case .pota: "POTA"
        case .sota: "SOTA"
        case .contest: "Contest · 5NN"
        case .skcc: "SKCC"
        case .sg20: "Singapore · 20 m"
        }
    }
}

struct Settings: Codable, Equatable {
    var call = "K0EDL", name = "EDMUND"
    var wpm = 20, effective = 15, pitch = 600, spacing = 0
    var filter = 500, difficulty = 1, band = 20
    var tolerance = 0.6
    var mode = KeyMode.straight, preset = Preset.pota
    var air = false, koch = false, shuffle = false

    func audio(_ text: String, speed: Double, seed: UInt32, onAir: Bool) -> Object {
        ["op": "audio", "text": text, "wpm": speed, "effective": min(Double(effective), speed),
         "pitch": pitch, "rate": Core.rate, "spacing": spacing, "seed": seed, "air": onAir,
         "filter": filter, "difficulty": difficulty, "band": preset == .sg20 && onAir ? 20 : band]
    }
}

enum Direction: String, CaseIterable { case receive = "Receive", send = "Send", playground = "Playground" }

struct Practice {
    private let defaults: UserDefaults
    private var trainingState: Object = [:], contactState: Object = [:]
    private(set) var settings: Settings
    private(set) var levels: [Level] = []
    private(set) var level = 0
    private(set) var direction = Direction.receive
    private(set) var training: Training?
    private(set) var contact: Contact?
    private(set) var seed: UInt32 = 0
    private(set) var canAnswer = false

    var presets: [Preset] {
        Preset.allCases.filter { $0 != .answer || canAnswer }
    }

    mutating func endContact() {
        contact = nil
        contactState = [:]
    }

    init(defaults: UserDefaults = .standard) {
        self.defaults = defaults
        settings = defaults.data(forKey: "settings").flatMap {
            try? JSONDecoder().decode(Settings.self, from: $0)
        } ?? Settings()
    }

    private var course: String { settings.koch ? "koch" : "simple" }

    mutating func configure(_ new: Settings) throws {
        let reload = levels.isEmpty || settings.koch != new.koch
        if reload {
            let fetched: [Level] = try Core.ask(["op": "curriculum", "koch": new.koch])
            guard !fetched.isEmpty else { throw CoreError(message: "No levels available.") }
            levels = fetched
        }
        if new.call != settings.call || new.name != settings.name || new.preset != settings.preset ||
            new.air != settings.air || new.wpm != settings.wpm {
            endContact()
        }
        settings = new
        defaults.set(try JSONEncoder().encode(new), forKey: "settings")
        if reload {
            let stored = defaults.integer(forKey: course + ".level")
            level = levels.indices.contains(stored) ? stored : 0
        }
        if reload { training = nil }
    }

    mutating func start(_ index: Int, direction: Direction) throws {
        guard levels.indices.contains(index) else { return }
        self.direction = direction
        level = index
        defaults.set(level, forKey: course + ".level")
        training = nil
        trainingState = ["progress": [:] as Object]
        if let data = defaults.data(forKey: "progress"),
           let progress = (try? JSONSerialization.jsonObject(with: data)) as? Object {
            trainingState["progress"] = progress
        }
        canAnswer = try Core.ask(["op": "canAnswer", "progress": trainingState["progress"] ?? Object()])
        if !canAnswer && settings.preset == .answer { settings.preset = .pota }
        if direction != .playground { try train() }
    }

    mutating func train(answer: String? = nil, elapsed: Double = 0, hints: Int = 0,
                        replays: Int = 0, timingOk: Bool = true) throws {
        var request: Object = ["op": "train", "koch": settings.koch, "level": level,
            "seed": UInt32.random(in: .min ... .max), "now": Int64(Date().timeIntervalSince1970 * 1000),
            "wpm": settings.wpm, "direction": direction.rawValue.lowercased(),
            "elapsed": elapsed, "hints": hints, "replays": replays, "timingOk": timingOk]
        request["answer"] = answer
        request.merge(trainingState) { _, new in new }
        let (result, state): (Training, Object) = try Core.step(request, retaining: ["progress", "session"])
        if let progress = state["progress"] {
            if result.complete { canAnswer = try Core.ask(["op": "canAnswer", "progress": progress]) }
            defaults.set(try JSONSerialization.data(withJSONObject: progress), forKey: "progress")
        }
        trainingState = state
        training = result
    }

    mutating func qso(_ action: String, text: String = "", newSeed: UInt32 = .random(in: .min ... .max)) throws {
        let starting = action == "start"
        let nextSeed = starting ? newSeed : seed
        var request: Object = ["op": "qso", "preset": settings.preset.rawValue,
            "call": settings.call, "name": settings.name, "seed": nextSeed, "air": settings.air,
            "wpm": settings.wpm, "action": action, "text": text]
        if !starting { request.merge(contactState) { _, new in new } }
        let (result, state): (Contact, Object) = try Core.step(request, retaining: ["state"])
        seed = nextSeed
        contactState = state
        contact = result
    }
}
