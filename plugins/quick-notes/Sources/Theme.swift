import SwiftUI

/// The colours, font and language Cast is set to (`config.toml`), so the two look like one app.
struct Theme: Equatable {
    struct Settings: Decodable, Equatable {
        var path: String
        var vietnamese: Bool, dark: Bool
        var panel, border, text, muted, selected, accent, badge, danger, glassTint: [Double]
        var font: String?
        var fontSize: Double
    }

    let settings: Settings
    let isDark: Bool
    let size: CGFloat
    let panel, border, text, muted, selected, accent, badge, danger: NSColor

    init(_ settings: Settings) {
        self.settings = settings
        isDark = settings.dark
        size = settings.fontSize
        func color(_ parts: [Double]) -> NSColor { NSColor(srgbRed: parts[0], green: parts[1], blue: parts[2], alpha: parts[3]) }
        panel = color(settings.panel); border = color(settings.border); text = color(settings.text); muted = color(settings.muted)
        selected = color(settings.selected); accent = color(settings.accent); badge = color(settings.badge); danger = color(settings.danger)
    }

    static let hasGlass = NSClassFromString("NSGlassEffectView") != nil

    static func load(defaults: Bool = false) throws -> Theme {
        guard let settings = try Core.ask("theme", ["glass": hasGlass, "defaults": defaults], as: Settings.self) else { throw CoreError(message: "no theme") }
        return Theme(settings)
    }

    var small: CGFloat { size - 2 }
    var tiny: CGFloat { max(size - 4, 9) }
    var large: CGFloat { size + 4 }
    /// Headings in the text, by level; 0 and past 3 are as large as the text.
    func heading(_ level: Int) -> CGFloat { (size * [1, 1.5, 1.28, 1.12][level < 4 ? level : 0]).rounded() }

    /// The faint grey under the navigation, code blocks and inline code.
    func shade(_ alpha: CGFloat = 0.04) -> NSColor { NSColor(white: isDark ? 1 : 0, alpha: alpha) }
    /// The row picked in a list or menu.
    var lit: NSColor { accent.faded(isDark ? 0.22 : 0.16) }
    /// The window without what shows through it, for menus and other surfaces of their own.
    var solidPanel: NSColor {
        let base: CGFloat = isDark ? 0.11 : 0.96, alpha = panel.alphaComponent
        func mix(_ channel: CGFloat) -> CGFloat { channel * alpha + base * (1 - alpha) }
        return NSColor(srgbRed: mix(panel.redComponent), green: mix(panel.greenComponent), blue: mix(panel.blueComponent), alpha: 1)
    }

    // MARK: Fonts

    private struct FontKey: Hashable { let name: String?, size: CGFloat, look: Int }
    @MainActor private static var fonts: [FontKey: NSFont] = [:]

    /// Kept once made: a preview asks for one per word or so, and looking one up is slow.
    @MainActor func nsFont(_ size: CGFloat, bold: Bool = false, italic: Bool = false, mono: Bool = false) -> NSFont {
        let key = FontKey(name: settings.font, size: size, look: (bold ? 1 : 0) | (italic ? 2 : 0) | (mono ? 4 : 0))
        if let font = Self.fonts[key] { return font }
        let font = makeFont(size, bold: bold, italic: italic, mono: mono)
        Self.fonts[key] = font
        return font
    }
    private func makeFont(_ size: CGFloat, bold: Bool, italic: Bool, mono: Bool) -> NSFont {
        var font = mono ? NSFont(name: "Menlo", size: size) : settings.font.flatMap { NSFont(name: $0, size: size) ?? NSFontManager.shared.font(withFamily: $0, traits: [], weight: 5, size: size) }
        font = font ?? .systemFont(ofSize: size)
        var traits: NSFontDescriptor.SymbolicTraits = []
        if bold { traits.insert(.bold) }
        if italic { traits.insert(.italic) }
        guard !traits.isEmpty, let font else { return font ?? .systemFont(ofSize: size) }
        return NSFont(descriptor: font.fontDescriptor.withSymbolicTraits(traits), size: size) ?? font
    }
    func font(_ size: CGFloat, _ weight: Font.Weight = .regular) -> Font {
        (settings.font.map { Font.custom($0, size: size) } ?? .system(size: size)).weight(weight)
    }

    // MARK: Fixed colours

    static func hex(_ value: Int) -> NSColor {
        NSColor(srgbRed: CGFloat(value >> 16 & 255) / 255, green: CGFloat(value >> 8 & 255) / 255, blue: CGFloat(value & 255) / 255, alpha: 1)
    }
    static let tagColors = [0xef4444, 0xf97316, 0xd99a06, 0x16a34a, 0x14b8a6, 0x3b82f6, 0x8b5cf6, 0xec4899].map(hex)
    static func tagColor(_ index: Int) -> NSColor { tagColors[index % tagColors.count] }
    /// None grey, then blue, amber, green, red.
    static let statusColors = [0x8e8e93, 0x3b82f6, 0xf59e0b, 0x22c55e, 0xef4444].map(hex)
    func alertColor(_ kind: Int) -> NSColor {
        Self.hex((isDark ? [0x4493f8, 0x3fb950, 0xab7df8, 0xd29922, 0xf85149] : [0x0969da, 0x1a7f37, 0x8250df, 0x9a6700, 0xd1242f])[kind])
    }
    /// Keyword, type, function, string, number, comment, constant, property, tag, inserted, deleted.
    func tokenColor(_ kind: Int) -> NSColor {
        Self.hex((isDark
            ? [0xff7b72, 0xffa657, 0xd2a8ff, 0xa5d6ff, 0x79c0ff, 0x8b949e, 0x79c0ff, 0x79c0ff, 0x7ee787, 0x3fb950, 0xf85149]
            : [0xcf222e, 0x953800, 0x8250df, 0x0a3069, 0x0550ae, 0x6e7781, 0x0550ae, 0x0550ae, 0x116329, 0x1a7f37, 0xcf222e])[kind])
    }
}

extension NSColor {
    var ui: Color { Color(nsColor: self) }
    func faded(_ share: CGFloat) -> NSColor { withAlphaComponent(alphaComponent * share) }
}
