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

    var header: CGFloat { max(height, 48) }

    func frame(expanded: Bool, glance: Glance, page: Page, pins: Int = 0, cards: CGFloat = 0, side: Side = .center) -> CGRect {
        // Keep 158 points on each side for controls even with a three-digit battery reading.
        let width = expanded ? max(page == .overview ? cards + (attached ? 50 : 32) : 0, attached ? 470 : 420, attached ? gap + 316 : 0)
            : attached ? gap + (glance == .idle ? 24 : 144) : (glance == .idle ? 58 : glance == .focus ? 94 : pins == 2 ? 136 : 72)
        let h = expanded ? header + page.height + 16 : (attached ? height + 3 : height)
        let margin: CGFloat = 12
        let x = attached || side == .center ? floor(center - width / 2)
            : side == .left ? bounds.lowerBound + margin : bounds.upperBound - margin - width
        return CGRect(x: x, y: top - h, width: width, height: h)
    }
}

enum Page: String {
    case overview, focus, shelf
    var height: CGFloat { self == .overview ? 170 : 78 }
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
        if powerChange && battery != nil && preferences.shows(.battery) { return .power }
        if !focus.idle { return .focus }
        return shelf.items.isEmpty || !preferences.shows(.files) ? (pins.isEmpty ? .idle : .pins) : .files
    }

    /// Turned on, and with something to show.
    var widgets: [Widget] {
        preferences.order.filter {
            preferences.shows($0) && !($0 == .codex && limits == nil) && !($0 == .battery && battery == nil)
        }
    }

    private var cards: CGFloat {
        let widgets = widgets
        return widgets.reduce(0) { $0 + $1.width } + Overview.gap * CGFloat(max(0, widgets.count - 1))
    }

    /// Where the panel stays put while its size changes.
    var edge: Alignment {
        placement.attached || preferences.side == .center ? .top : preferences.side == .left ? .topLeading : .topTrailing
    }

    /// Pinned widgets that are on and have something to show.
    var pins: [Widget] {
        let widgets = widgets
        return [preferences.left, preferences.right].compactMap { $0 }.filter(widgets.contains)
    }

    var frame: CGRect { frame(expanded: expanded, page: page) }

    func frame(expanded: Bool, page: Page) -> CGRect {
        let glance = glance
        return placement.frame(expanded: expanded, glance: glance, page: page, pins: glance == .pins ? pins.count : 0, cards: cards, side: preferences.side)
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
