import Foundation

enum Widget: String, CaseIterable, Identifiable {
    case files, focus, codex, battery, activity
    var id: String { rawValue }

    /// The narrowest a card can be. Cards share any room left over.
    var width: CGFloat {
        switch self {
        case .files: return 226
        case .codex: return 176
        default: return 158
        }
    }

    var name: String { rawValue.capitalized }

    var icon: String {
        switch self {
        case .files: return "tray"
        case .focus: return "timer"
        case .codex: return "gauge.with.dots.needle.50percent"
        case .battery: return "battery.75"
        case .activity: return "square.grid.3x3.fill"
        }
    }

    var summary: String {
        switch self {
        case .files: return "Hold files between apps"
        case .focus: return "Countdown timer"
        case .codex: return "5-hour and weekly limits"
        case .battery: return "Charge and time left"
        case .activity: return "Focus minutes per day"
        }
    }
}

enum Side: String, CaseIterable { case left, center, right }
enum Accent: String, CaseIterable { case blue, orange, green, pink }

/// What the user chose in Settings. Every change is stored at once.
struct Preferences {
    var order: [Widget] { didSet { defaults.set(order.map(\.rawValue), forKey: "widgets") } }
    private(set) var hidden: Set<Widget> { didSet { defaults.set(hidden.map(\.rawValue), forKey: "hiddenWidgets") } }
    /// The widgets that stay in the collapsed pill.
    private(set) var left: Widget? { didSet { defaults.set(left?.rawValue, forKey: "pinLeft") } }
    private(set) var right: Widget? { didSet { defaults.set(right?.rawValue, forKey: "pinRight") } }
    var accent: Accent { didSet { defaults.set(accent.rawValue, forKey: "accent") } }
    var edge: Bool { didSet { defaults.set(edge, forKey: "edge") } }
    var side: Side { didSet { defaults.set(side.rawValue, forKey: "side") } }
    var hover: Bool { didSet { defaults.set(!hover, forKey: "clickOnly") } }
    var delay: Double { didSet { defaults.set(delay, forKey: "hoverDelay") } }
    var sound: Bool { didSet { defaults.set(sound, forKey: "sound") } }
    private let defaults: UserDefaults

    init(defaults: UserDefaults = .standard) {
        self.defaults = defaults
        func value<T: RawRepresentable>(_ key: String) -> T? where T.RawValue == String {
            defaults.string(forKey: key).flatMap(T.init)
        }
        var seen = Set<Widget>()
        let saved = (defaults.stringArray(forKey: "widgets") ?? []).compactMap(Widget.init)
        // Widgets added by an update go last.
        order = (saved + Widget.allCases).filter { seen.insert($0).inserted }
        hidden = Set((defaults.stringArray(forKey: "hiddenWidgets") ?? []).compactMap(Widget.init))
        left = value("pinLeft")
        right = value("pinRight")
        accent = value("accent") ?? .blue
        edge = defaults.object(forKey: "edge") as? Bool ?? true
        side = value("side") ?? .center
        hover = !defaults.bool(forKey: "clickOnly")
        delay = min(1, max(0.1, defaults.object(forKey: "hoverDelay") as? Double ?? 0.2))
        sound = defaults.object(forKey: "sound") as? Bool ?? true
    }

    func shows(_ widget: Widget) -> Bool { !hidden.contains(widget) }

    mutating func set(_ widget: Widget, shown: Bool) {
        if shown { hidden.remove(widget) } else {
            hidden.insert(widget)
            pin(widget, to: nil)
        }
    }

    func pin(of widget: Widget) -> Side? { left == widget ? .left : right == widget ? .right : nil }

    mutating func pin(_ widget: Widget, to side: Side?) {
        if left == widget { left = nil }
        if right == widget { right = nil }
        if side == .left { left = widget }
        if side == .right { right = widget }
    }
}
