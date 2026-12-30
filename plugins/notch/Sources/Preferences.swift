import Foundation

enum Widget: String, CaseIterable, Identifiable {
    case files, focus, codex, battery, activity, clock
    var id: String { rawValue }

    /// The narrowest a card can be. Cards share any room left over.
    var width: CGFloat {
        switch self {
        case .files: return 226
        case .codex: return 176
        default: return 158
        }
    }

    /// The room its mark and number need in the pill.
    var pinWidth: CGFloat {
        switch self {
        case .files: return 34
        case .clock: return 38
        default: return 56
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
        case .clock: return "clock"
        }
    }

    var summary: String {
        switch self {
        case .files: return "Hold files between apps"
        case .focus: return "Countdown timer"
        case .codex: return "5-hour and weekly limits"
        case .battery: return "Charge and time left"
        case .activity: return "Focus minutes per day"
        case .clock: return "Time and date"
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
    private(set) var left: Widget? { didSet { defaults.set(left?.rawValue ?? "", forKey: "pinLeft") } }
    private(set) var right: Widget? { didSet { defaults.set(right?.rawValue ?? "", forKey: "pinRight") } }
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
        // The menu bar has a clock already, so its card starts off, also after an update that brings it.
        if !defaults.bool(forKey: "clockAdded") {
            hidden.insert(.clock)
            defaults.set(hidden.map(\.rawValue), forKey: "hiddenWidgets")
            defaults.set(true, forKey: "clockAdded")
        }
        // An empty string means the user chose nothing for that side.
        left = value("pinLeft")
        right = value("pinRight")
        if defaults.object(forKey: "pinLeft") == nil && right != .clock { left = .clock }
        if defaults.object(forKey: "pinRight") == nil && left != .battery { right = .battery }
        accent = value("accent") ?? .blue
        edge = defaults.object(forKey: "edge") as? Bool ?? true
        side = value("side") ?? .center
        hover = !defaults.bool(forKey: "clickOnly")
        delay = min(1, max(0.1, defaults.object(forKey: "hoverDelay") as? Double ?? 0.2))
        sound = defaults.object(forKey: "sound") as? Bool ?? true
    }

    func shows(_ widget: Widget) -> Bool { !hidden.contains(widget) }

    mutating func set(_ widget: Widget, shown: Bool) {
        if shown { hidden.remove(widget) } else { hidden.insert(widget) }
    }

    func pin(of widget: Widget) -> Side? { left == widget ? .left : right == widget ? .right : nil }

    mutating func pin(_ widget: Widget, to side: Side?) {
        if left == widget { left = nil }
        if right == widget { right = nil }
        if side == .left { left = widget }
        if side == .right { right = widget }
    }

    /// The plain on and off for the time and battery: a free side if there is one, the time on the left otherwise.
    subscript(inPill widget: Widget) -> Bool {
        get { pin(of: widget) != nil }
        set {
            guard newValue != self[inPill: widget] else { return }
            let usual: Side = widget == .clock ? .left : .right, other: Side = widget == .clock ? .right : .left
            pin(widget, to: !newValue ? nil : pinned(usual) != nil && pinned(other) == nil ? other : usual)
        }
    }

    func pinned(_ side: Side) -> Widget? { side == .left ? left : right }

    mutating func pin(_ widget: Widget?, at side: Side) {
        if let widget { pin(widget, to: side) } else if side == .left { left = nil } else { right = nil }
    }
}
