import SwiftUI

struct Placement {
    let bounds: ClosedRange<CGFloat>
    let center: CGFloat
    let top: CGFloat
    let gap: CGFloat
    let height: CGFloat
    var attached: Bool { gap > 0 }

    init(frame: CGRect, visible: CGRect, inset: CGFloat, left: CGRect?, right: CGRect?) {
        bounds = frame.minX...frame.maxX
        if inset > 0, let left, let right, right.minX > left.maxX {
            center = (left.maxX + right.minX) / 2
            top = frame.maxY
            gap = ceil(right.minX - left.maxX)
            height = ceil(inset)
        } else {
            // Don't sit over the middle of the menu bar on a desktop or in clamshell mode.
            center = frame.midX
            top = visible.maxY - 6
            gap = 0
            height = 28
        }
    }

    init(_ screen: NSScreen) {
        self.init(frame: screen.frame, visible: screen.visibleFrame, inset: screen.safeAreaInsets.top,
                  left: screen.auxiliaryTopLeftArea, right: screen.auxiliaryTopRightArea)
    }

    /// The timer, files or power change on one side, a pinned widget on the other.
    private func pill(_ glance: Glance, _ pins: [Widget]) -> CGFloat {
        let own: CGFloat = glance == .focus ? 74 : glance == .files || glance == .power ? 52 : 0
        let parts = (own > 0 ? [own] : []) + pins.map(\.pinWidth)
        return parts.isEmpty ? 58 : max(58, parts.reduce(0, +) + 12 * CGFloat(parts.count - 1) + 22)
    }

    /// From the pill's edge to its content, past the curve beside a camera.
    static let wingMargin: CGFloat = 17

    /// Both sides are as wide as the wider one, to stay centered on the camera, and end before it.
    private func wings(_ glance: Glance, _ pins: [Widget]) -> CGFloat {
        let own: CGFloat = glance == .idle ? 12 : glance == .pins ? 0 : glance == .focus && !pins.isEmpty ? 98 : 76
        return 2 * max(own, pins.map { $0.pinWidth + Self.wingMargin + 5 }.max() ?? 0)
    }

    /// From the panel's edge to its content. The curves beside a camera take some of it.
    var margin: CGFloat { attached ? 31 : 22 }

    var header: CGFloat { max(height, 48) }

    func frame(expanded: Bool, glance: Glance, page: Page, pins: [Widget] = [], overview: CGSize = .zero, side: Side = .center) -> CGRect {
        // The tabs need 150 points on the left of a camera.
        let width = expanded ? max(page == .overview ? overview.width + margin * 2 : 0, attached ? 470 : 420, attached ? gap + 362 : 0)
            : attached ? gap + wings(glance, pins) : pill(glance, pins)
        let h = expanded ? header + (page == .overview ? overview.height : Page.height) + 16 : height
        let away: CGFloat = 12
        let x = attached || side == .center ? floor(center - width / 2)
            : side == .left ? bounds.lowerBound + away : bounds.upperBound - away - width
        return CGRect(x: x, y: top - h, width: width, height: h)
    }
}

enum Page: String {
    case overview, focus, shelf
    /// Of the timer and the shelf. Overview grows with its lines.
    static let height: CGFloat = 78
}
enum Glance: Equatable {
    case idle, focus, files, power, pins
}

@MainActor
final class Notch: ObservableObject {
    @Published var placement: Placement
    @Published var expanded = false
    @Published var pinned = false
    @Published var page: Page = .overview
    @Published var targeted = false
    @Published var preferences: Preferences {
        didSet {
            tint()
            changed()
        }
    }
    @Published private(set) var focus = Focus()
    @Published private(set) var shelf = Shelf()
    @Published private(set) var history: History
    @Published private(set) var limits: CodexLimits?
    @Published private(set) var battery: Battery?
    @Published private var powerChange = false
    private var ticker: Timer?
    private var powerTask: Task<Void, Never>?
    var resized: () -> Void = {}
    var completed: () -> Void = {}
    var open: () -> Void = {}
    var collapse: () -> Void = {}
    var settings: () -> Void = {}
    var changed: () -> Void = {}
    var select: (Page) -> Void = { _ in }

    init(placement: Placement, battery: Battery? = Battery.read(), history: History = History(),
         preferences: Preferences = Preferences()) {
        self.preferences = preferences
        defer { tint() }
        self.history = history
        self.placement = placement
        self.battery = battery
    }

    var glance: Glance {
        if powerChange && battery != nil && (preferences.shows(.battery) || preferences.pin(of: .battery) != nil) { return .power }
        if !focus.idle { return .focus }
        return shelf.items.isEmpty || !preferences.shows(.files) ? (pins.isEmpty ? .idle : .pins) : .files
    }

    private func ready(_ widget: Widget) -> Bool {
        !(widget == .codex && limits == nil) && !(widget == .battery && battery == nil)
    }

    /// Turned on, and with something to show.
    var widgets: [Widget] { preferences.order.filter { preferences.shows($0) && ready($0) } }

    private var overview: CGSize {
        let widgets = widgets
        let lines = widgets.reduce(0) { $0 + ($1 == .focus ? 0 : $1 == .codex ? limits?.windows.count ?? 0 : 1) }
        return Overview.size(focus: widgets.contains(.focus), lines: lines)
    }

    func height(of page: Page) -> CGFloat { page == .overview ? overview.height : Page.height }

    /// Where the panel stays put while its size changes.
    var edge: Alignment {
        placement.attached || preferences.side == .center ? .top : preferences.side == .left ? .topLeading : .topTrailing
    }

    var pins: [Widget] { [preferences.left, preferences.right].compactMap { $0 }.filter(ready) }

    /// What the pill shows from the pins right now. Beside the timer or files there is room for one.
    var beside: [Widget] {
        switch glance {
        case .pins: return pins
        case .focus, .files:
            let own: Widget = glance == .focus ? .focus : .files
            return Array(pins.filter { $0 != own }.suffix(1))
        default: return []
        }
    }

    var frame: CGRect { frame(expanded: expanded, page: page) }

    func frame(expanded: Bool, page: Page) -> CGRect {
        return placement.frame(expanded: expanded, glance: glance, page: page, pins: beside, overview: overview, side: preferences.side)
    }

    func power(_ value: Battery?) {
        let old = battery
        battery = value
        guard let value, let old, value.plugged != old.plugged else { return }
        powerTask?.cancel()
        powerChange = true
        resized()
        powerTask = Task { [weak self] in
            try? await Task.sleep(nanoseconds: 3_000_000_000)
            guard !Task.isCancelled, let self else { return }
            powerChange = false
            resized()
        }
    }

    func show(_ value: CodexLimits?) {
        guard value != limits else { return }
        limits = value
        resized()
    }

    private func tint() {
        Color.accent = preferences.accent.color
        Color.glow = preferences.accent.glow
    }

    func toggle() {
        focus.toggle(at: Date())
        ticker?.invalidate()
        if focus.running {
            let timer = Timer(timeInterval: 1, repeats: true) { [weak self] _ in
                MainActor.assumeIsolated { self?.refresh() }
            }
            RunLoop.main.add(timer, forMode: .common)
            ticker = timer
        }
        resized()
    }

    func refresh() {
        guard focus.running, focus.tick(at: Date()) else { return }
        ticker?.invalidate()
        history.add(focus.minutes, on: Date())
        completed()
    }

    func reset(to minutes: Int? = nil) {
        ticker?.invalidate()
        focus.reset(to: minutes)
        resized()
    }

    func add(_ urls: [URL]) {
        shelf.add(urls)
        resized()
    }

    func remove(_ url: URL) {
        shelf.remove(url)
        resized()
    }

    func clear() {
        shelf = Shelf()
        resized()
    }
}
