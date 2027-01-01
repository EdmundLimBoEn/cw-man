import CWCore
import Foundation

typealias Object = [String: Any]

struct CoreError: LocalizedError {
    let message: String
    var errorDescription: String? { message }
}

enum Core {
    private static func json(_ request: Object) throws -> String {
        String(decoding: try JSONSerialization.data(withJSONObject: request), as: UTF8.self)
    }

    private static func response(_ request: Object) throws -> Data {
        guard let result = try json(request).withCString({ cw_request($0) }) else {
            throw CoreError(message: "No response from the radio.")
        }
        defer { cw_free(result) }
        let data = Data(bytes: result, count: strlen(result))
        struct Failure: Decodable { let error: String }
        if let failure = try? JSONDecoder().decode(Failure.self, from: data) {
            throw CoreError(message: failure.error)
        }
        return data
    }

    static func ask<T: Decodable>(_ request: Object) throws -> T {
        try JSONDecoder().decode(T.self, from: response(request))
    }

    // Keep Rust's opaque state as JSON, including integer timestamps and seeds.
    static func step<T: Decodable>(_ request: Object, retaining keys: [String]) throws -> (T, Object) {
        let data = try response(request)
        guard let object = try JSONSerialization.jsonObject(with: data) as? Object,
              keys.allSatisfy({ object[$0] is Object }) else {
            throw CoreError(message: "Missing practice state.")
        }
        return (try JSONDecoder().decode(T.self, from: data), object.filter { keys.contains($0.key) })
    }

    static let rate = 24000
    static func audio(_ request: Object) throws -> [Float] {
        try json(request).withCString { input in
            guard let samples = cw_audio(input), case let count = Int(cw_audio_len()), count > 0 else {
                throw CoreError(message: "Couldn’t render audio.")
            }
            // The pointer is thread-local and borrowed until the next render.
            return Array(UnsafeBufferPointer(start: samples, count: count))
        }
    }
}

struct Level: Decodable {
    let title, kind: String
    let items: [String]
    let challenge: Bool
}

struct Training: Decodable {
    let target, pattern: String
    let items: [String]
    let rings: [String: Double]
    let correct: Bool?
    let complete, failed: Bool
    let mistakes, attempts, hits: Int
    let wpm: Double
    var finished: Bool { complete || failed }
}

struct Contact: Decodable {
    enum Phase: String, Decodable { case receive, checked, send, done }
    let phase: Phase
    let partner, rx, tx, feedback, yours, sent: String
    let accepted: Bool
    let wpm, accuracy: Double
}

struct Decoded: Decodable {
    let text, pattern: String
    let wpm, ratio, spacing: Double
    let timingOk: Bool
    let errors: [Int]
}
