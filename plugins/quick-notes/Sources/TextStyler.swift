import AppKit

/// The attributes of each style the core names (`Bridge/src/highlight_runs.rs`).
@MainActor
final class TextStyler {
    /// Colours with a meaning: markup that is faint away from the caret, a task's box, and a ticked one.
    static let mark = 6, task = 7, done = 8

    let plain: [NSAttributedString.Key: Any]
    let base: NSFont
    private let theme: Theme
    private var known: [Int: [NSAttributedString.Key: Any]] = [:]

    init(_ theme: Theme) {
        self.theme = theme
        base = theme.nsFont(theme.size)
        plain = [.font: base, .foregroundColor: theme.text]
    }

    func attributes(_ style: Int) -> [NSAttributedString.Key: Any] {
        if let known = known[style] { return known }
        func has(_ bit: Int) -> Bool { style & 1 << bit != 0 }
        let color = color(style & 255)
        var attributes: [NSAttributedString.Key: Any] = [
            .font: theme.nsFont(theme.heading(style >> 14 & 3), bold: has(8), italic: has(9), mono: has(13)),
            .foregroundColor: color,
        ]
        if has(10) { attributes[.strikethroughStyle] = NSUnderlineStyle.single.rawValue; attributes[.strikethroughColor] = theme.muted }
        if has(11) { attributes[.underlineStyle] = NSUnderlineStyle.single.rawValue; attributes[.underlineColor] = theme.accent }
        if has(12) { attributes[.backgroundColor] = theme.shade(0.07) }
        known[style] = attributes
        return attributes
    }

    private func color(_ index: Int) -> NSColor {
        switch index {
        case 0: return theme.text
        case 1: return theme.accent
        case 3: return theme.danger
        case 4: return theme.muted
        case 5: return theme.text.faded(0.85)
        case Self.mark: return theme.muted.faded(0.5)
        case Self.task: return theme.accent
        case Self.done: return theme.muted
        default: return theme.tokenColor(index - 16)
        }
    }
}
