import Foundation

/// Count against an absolute deadline so sleep and delayed UI updates don't extend a session.
struct Focus {
    static let presets = [5, 15, 25, 50]
    private(set) var minutes = 25
    private(set) var deadline: Date?
    private var remaining: TimeInterval = 25 * 60

    var running: Bool { deadline != nil }
    var finished: Bool { remaining == 0 }
    var idle: Bool { !running && remaining == TimeInterval(minutes * 60) }
    var fraction: Double { remaining / TimeInterval(minutes * 60) }
    var display: String {
        let seconds = Int(ceil(remaining))
        return String(format: "%02d:%02d", seconds / 60, seconds % 60)
    }

    mutating func reset(to duration: Int? = nil) {
        if let duration, Self.presets.contains(duration) { minutes = duration }
        deadline = nil
        remaining = TimeInterval(minutes * 60)
    }

    mutating func toggle(at now: Date) {
        if running {
            tick(at: now)
            deadline = nil
        } else {
            if finished { reset() }
            deadline = now.addingTimeInterval(remaining)
        }
    }

    /// True exactly once when the timer expires.
    @discardableResult mutating func tick(at now: Date) -> Bool {
        guard let deadline else { return false }
        remaining = max(0, min(TimeInterval(minutes * 60), deadline.timeIntervalSince(now)))
        if finished { self.deadline = nil }
        return finished
    }
}

struct Shelf {
    private(set) var items: [URL] = []

    mutating func add(_ urls: [URL]) {
        var seen = Set(items)
        let fresh = urls.filter { $0.isFileURL && seen.insert($0).inserted }
        items.insert(contentsOf: fresh, at: 0)
    }

    mutating func remove(_ url: URL) { items.removeAll { $0 == url } }
}
