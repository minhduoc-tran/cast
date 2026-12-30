import Foundation

/// Minutes of completed focus sessions per day, kept between launches.
struct History {
    private(set) var days: [String: Int]
    private let defaults: UserDefaults
    private static let key = "focusMinutes"

    init(defaults: UserDefaults = .standard) {
        self.defaults = defaults
        days = defaults.dictionary(forKey: Self.key) as? [String: Int] ?? [:]
    }

    static func name(_ date: Date) -> String {
        let day = Calendar.current.dateComponents([.year, .month, .day], from: date)
        return String(format: "%04d-%02d-%02d", day.year!, day.month!, day.day!)
    }

    func minutes(on date: Date) -> Int { days[Self.name(date)] ?? 0 }

    mutating func add(_ minutes: Int, on date: Date) {
        days[Self.name(date), default: 0] += minutes
        defaults.set(days, forKey: Self.key)
    }

    /// Days in a row with a session. Today counts once it has one, and doesn't break the streak before that.
    func streak(at now: Date) -> Int {
        let calendar = Calendar.current
        var day = calendar.startOfDay(for: now), count = 0
        if minutes(on: day) == 0 { day = calendar.date(byAdding: .day, value: -1, to: day)! }
        while minutes(on: day) > 0 {
            count += 1
            day = calendar.date(byAdding: .day, value: -1, to: day)!
        }
        return count
    }
}
