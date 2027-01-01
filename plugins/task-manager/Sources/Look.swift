import SwiftUI

/// What is said in English and in Vietnamese; the one Cast is set to is shown.
func L(_ english: String, _ vietnamese: String) -> String { Look.isVietnamese ? vietnamese : english }

/// The language and the light or dark theme Cast is set to (`config.toml`), so the two look like one app.
struct Look: Equatable {
    nonisolated(unsafe) static var isVietnamese = false
    let isDark: Bool
    let isVietnamese: Bool

    static func load() -> Look {
        let path = ProcessInfo.processInfo.environment["CAST_CONFIG_PATH"].map { URL(fileURLWithPath: $0) }
            ?? FileManager.default.homeDirectoryForCurrentUser.appendingPathComponent(".config/cast/config.toml")
        var values = [String: String]()
        for line in ((try? String(contentsOf: path, encoding: .utf8)) ?? "").components(separatedBy: "\n") {
            // Both stand before the file's first section.
            if line.hasPrefix("[") { break }
            let parts = line.split(separator: "=", maxSplits: 1).map { $0.trimmingCharacters(in: CharacterSet(charactersIn: " \t\"'")) }
            if parts.count == 2 { values[parts[0]] = parts[1] }
        }
        return Look(isDark: !(values["theme"] ?? "").contains("light"), isVietnamese: values["language"] == "vi")
    }

    private func pick(_ light: Int, _ dark: Int) -> NSColor { Look.hex(isDark ? dark : light) }
    var panel: NSColor { pick(0xffffff, 0x1e1e20) }
    var side: NSColor { pick(0xf7f7f8, 0x19191b) }
    /// What opens over the window.
    var raised: NSColor { pick(0xffffff, 0x29292c) }
    var text: NSColor { pick(0x1d1d1f, 0xececee) }
    var muted: NSColor { pick(0x76767c, 0x98989f) }
    var faint: NSColor { pick(0xa6a6ac, 0x6a6a72) }
    var line: NSColor { pick(0xe4e4e8, 0x313135) }
    var accent: NSColor { pick(0x2f6bff, 0x5c8dff) }
    var danger: NSColor { pick(0xd9463e, 0xff6961) }
    /// The picked row, without what is under it.
    var lit: NSColor { pick(0xe6ecff, 0x28324d) }
    func shade(_ alpha: CGFloat) -> NSColor { NSColor(white: isDark ? 1 : 0, alpha: alpha) }

    func stage(_ color: String) -> NSColor {
        switch color {
        case "blue": return accent
        case "orange": return pick(0xe8930c, 0xf0a63a)
        case "green": return pick(0x34a853, 0x4cc26b)
        case "red": return danger
        default: return Look.project(color)
        }
    }
    /// A bar of the Gantt view: quieter than the marks, but for work being done. On a strong one the name is white.
    func bar(_ stage: Stage, isLate: Bool) -> (fill: NSColor, isStrong: Bool) {
        func soft(_ light: CGFloat, _ dark: CGFloat) -> NSColor { panel.blended(withFraction: isDark ? dark : light, of: self.stage(stage.color)) ?? panel }
        if isLate { return (pick(0xf2a29d, 0x8f3f3a), false) }
        if stage.isDone { return (soft(0.32, 0.38), false) }
        switch stage.color {
        case "gray": return (pick(0xd5d5db, 0x4b4b52), false)
        case "orange", "lime": return (soft(0.62, 0.55), false)
        case "blue": return (pick(0x2f6bff, 0x3f6fe0), true)
        default: return (soft(1, 0.8), true)
        }
    }
    func priority(_ priority: String) -> NSColor {
        switch priority {
        case "urgent": return danger
        case "high": return pick(0xe8930c, 0xf0a63a)
        case "low": return faint
        default: return muted
        }
    }

    static func project(_ name: String) -> NSColor {
        let colors = ["teal": 0x14a3a3, "blue": 0x4c7df0, "violet": 0x9b5de5, "pink": 0xe5589b, "orange": 0xe8930c, "lime": 0x6fae2e, "gray": 0x8e8e93]
        return hex(colors[name] ?? 0x8e8e93)
    }
    /// A tag keeps its colour: it comes from the name.
    static func tag(_ name: String) -> NSColor {
        let colors = [0xdd524c, 0xd9731a, 0xb98207, 0x2e9e5b, 0x12958a, 0x4c7df0, 0x8b5cf6, 0xd9468f]
        return hex(colors[Int(name.lowercased().unicodeScalars.reduce(UInt32(7)) { ($0 &* 31 &+ $1.value) % 65521 }) % colors.count])
    }
    static func hex(_ value: Int) -> NSColor {
        NSColor(srgbRed: CGFloat(value >> 16 & 255) / 255, green: CGFloat(value >> 8 & 255) / 255, blue: CGFloat(value & 255) / 255, alpha: 1)
    }
}

extension NSColor { var ui: Color { Color(nsColor: self) } }

enum Names {
    static func color(_ color: String) -> String {
        switch color {
        case "teal": return L("Teal", "Xanh ngọc")
        case "blue": return L("Blue", "Xanh dương")
        case "violet": return L("Violet", "Tím")
        case "pink": return L("Pink", "Hồng")
        case "orange": return L("Orange", "Cam")
        case "lime": return L("Lime", "Xanh nõn chuối")
        case "green": return L("Green", "Xanh lá")
        case "red": return L("Red", "Đỏ")
        default: return L("Gray", "Xám")
        }
    }
    static func priority(_ priority: String) -> String {
        switch priority {
        case "urgent": return L("Urgent", "Khẩn cấp")
        case "high": return L("High", "Cao")
        case "low": return L("Low", "Thấp")
        default: return L("Normal", "Bình thường")
        }
    }
}
