import Foundation

@_silgen_name("cast_notes_call")
private func castNotesCall(_ request: UnsafePointer<UInt8>?, _ length: Int, _ answerLength: UnsafeMutablePointer<Int>) -> UnsafeMutablePointer<UInt8>
@_silgen_name("cast_notes_free")
private func castNotesFree(_ bytes: UnsafeMutablePointer<UInt8>, _ length: Int)
@_silgen_name("cast_notes_highlight")
private func castNotesHighlight(_ text: UnsafePointer<UInt8>?, _ length: Int, _ count: UnsafeMutablePointer<Int>) -> UnsafeMutablePointer<Int32>
@_silgen_name("cast_notes_free_numbers")
private func castNotesFreeNumbers(_ numbers: UnsafeMutablePointer<Int32>, _ count: Int)

struct CoreError: LocalizedError {
    let message: String
    var errorDescription: String? { message }
}

/// Cast's own notes code (Rust, see `Bridge/`): the library on disk, Markdown, what keys do to the
/// text, diagrams. One JSON request, one JSON answer; positions count UTF-16 units.
enum Core {
    private struct Envelope<Value: Decodable>: Decodable { let ok: Value?; let error: String? }

    /// `nil` where the answer is `null`.
    static func ask<Value: Decodable>(_ op: String, _ fields: [String: Any?] = [:], as type: Value.Type = Value.self) throws -> Value? {
        var request: [String: Any] = fields.compactMapValues { $0 }
        request["op"] = op
        let data = try JSONSerialization.data(withJSONObject: request)
        var length = 0
        let bytes = data.withUnsafeBytes { castNotesCall($0.bindMemory(to: UInt8.self).baseAddress, data.count, &length) }
        defer { castNotesFree(bytes, length) }
        let answer = Data(bytesNoCopy: bytes, count: length, deallocator: .none)
        let envelope = try JSONDecoder().decode(Envelope<Value>.self, from: answer)
        if let error = envelope.error { throw CoreError(message: error) }
        return envelope.ok
    }

    /// For requests whose answer does not matter.
    static func run(_ op: String, _ fields: [String: Any?] = [:]) throws {
        struct Anything: Decodable { init(from decoder: Decoder) {} }
        _ = try ask(op, fields, as: Anything.self)
    }

    static func edit(_ op: String, _ text: String, _ selection: NSRange, _ fields: [String: Any?] = [:]) -> TextEdit? {
        var fields = fields
        fields["text"] = text
        fields["sel"] = [selection.location, selection.length]
        return (try? ask(op, fields, as: TextEdit.self)) ?? nil
    }

    static func highlight(_ text: String) -> Highlights {
        var text = text, count = 0
        let numbers = text.withUTF8 { castNotesHighlight($0.baseAddress, $0.count, &count) }
        defer { castNotesFreeNumbers(numbers, count) }
        return Highlights(UnsafeBufferPointer(start: numbers, count: count))
    }
}

/// Replace `len` units at `at` with `text`, then select `sel`.
struct TextEdit: Decodable {
    let at: Int, len: Int, text: String, sel: [Int]
    var range: NSRange { NSRange(location: at, length: len) }
    var selection: NSRange { NSRange(location: sel[0], length: sel[1]) }
}

struct Highlights {
    struct Run: Equatable { var location: Int; let length: Int; let style: Int }
    struct Panel { let range: NSRange, code: NSRange, firstLine: Int }
    var runs: [Run] = []
    var panels: [Panel] = []

    init() {}
    fileprivate init(_ numbers: UnsafeBufferPointer<Int32>) {
        var at = 0
        func next() -> Int { defer { at += 1 }; return Int(numbers[at]) }
        let runCount = next()
        runs.reserveCapacity(runCount)
        for _ in 0..<runCount { runs.append(Run(location: next(), length: next(), style: next())) }
        for _ in 0..<next() {
            panels.append(Panel(range: NSRange(location: next(), length: next()), code: NSRange(location: next(), length: next()), firstLine: next()))
        }
    }
}
