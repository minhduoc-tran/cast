import Foundation

/// Calendar days as whole numbers (days since 1970-01-01), so moving and comparing them never meets a time zone.
enum Day {
    static func number(_ text: String) -> Int? {
        let parts = text.split(separator: "-").compactMap { Int($0) }
        guard parts.count == 3, validDay(text) else { return nil }
        // Years start in March here: the leap day comes last.
        let y = parts[1] <= 2 ? parts[0] - 1 : parts[0], m = (parts[1] + 9) % 12
        return 365 * y + y / 4 - y / 100 + y / 400 + (153 * m + 2) / 5 + parts[2] - 1 - 719468
    }

    static func parts(_ number: Int) -> (year: Int, month: Int, day: Int) {
        let z = number + 719468, era = Int((Double(z) / 146097).rounded(.down)), d = z - era * 146097
        let y = (d - d / 1460 + d / 36524 - d / 146096) / 365, n = d - (365 * y + y / 4 - y / 100), m = (5 * n + 2) / 153
        return (y + era * 400 + (m >= 10 ? 1 : 0), m < 10 ? m + 3 : m - 9, n - (153 * m + 2) / 5 + 1)
    }

    static func text(_ number: Int) -> String {
        let p = parts(number)
        return String(format: "%04d-%02d-%02d", p.year, p.month, p.day)
    }

    /// 0 is Monday.
    static func weekday(_ number: Int) -> Int { ((number + 3) % 7 + 7) % 7 }

    static func number(_ date: Date) -> Int {
        let c = Calendar(identifier: .gregorian).dateComponents([.year, .month, .day], from: date)
        return self.number(String(format: "%04d-%02d-%02d", c.year!, c.month!, c.day!)) ?? 0
    }

    /// Noon, so no change of clocks moves it to the day before.
    static func date(_ number: Int) -> Date {
        let p = parts(number)
        return DateComponents(calendar: Calendar(identifier: .gregorian), year: p.year, month: p.month, day: p.day, hour: 12).date ?? .now
    }

    static var today: Int { number(Date.now) }

    /// As short as it can be said: "Today", "12 Jan", "12 Jan 2028".
    static func short(_ number: Int, today: Int = Day.today) -> String {
        switch number - today {
        case 0: return L("Today", "Hôm nay")
        case 1: return L("Tomorrow", "Ngày mai")
        case -1: return L("Yesterday", "Hôm qua")
        default:
            let p = parts(number), isFar = p.year != parts(today).year && abs(number - today) > 150
            let day = Look.isVietnamese ? "\(p.day)/\(p.month)" : "\(p.day) \(month(p.month).prefix(3))"
            return isFar ? day + (Look.isVietnamese ? "/" : " ") + "\(p.year)" : day
        }
    }

    static func month(_ month: Int) -> String {
        let names = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"]
        return L(names[month - 1], "Tháng \(month)")
    }
}
