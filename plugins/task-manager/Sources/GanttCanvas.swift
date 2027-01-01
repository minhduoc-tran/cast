import AppKit

/// Tasks as bars over the days. Only what is in sight is drawn, so the days go on in both directions without end.
@MainActor
final class GanttCanvas: NSView {
    static let header: CGFloat = 50, row: CGFloat = 34

    let model: TasksModel
    var rows = [Row<WorkItem>]()
    /// First and last day, both included. A parent without days of its own spans those of its subtasks.
    struct Span { var start: Int, due: Int, isSummary = false }
    private(set) var spans = [String: Span]()
    /// The day at the left edge of the days, and how far the rows are scrolled.
    var left: Double { get { model.ganttLeft ?? Double(model.today - 5) } set { model.ganttLeft = newValue } }
    var top: CGFloat = 0
    var unit: CGFloat { model.ganttUnit }

    enum Grip { case move, start, due, create, link }
    struct Drag { let grip: Grip, id: String, from: Double; var point: NSPoint, steps = 0, hasMoved = false }
    var drag: Drag?
    var hovered: String? { didSet { if hovered != oldValue { needsDisplay = true } } }
    var edgeTimer: Timer?
    private var seenCursor: String?, seenToday = 0

    init(_ model: TasksModel) {
        self.model = model
        super.init(frame: .zero)
        addTrackingArea(NSTrackingArea(rect: .zero, options: [.mouseMoved, .mouseEnteredAndExited, .activeInKeyWindow, .inVisibleRect], owner: self))
        setAccessibilityRole(.group)
        setAccessibilityLabel("Gantt")
    }
    required init?(coder: NSCoder) { fatalError("not used") }
    override var isFlipped: Bool { true }
    override var clipsToBounds: Bool { get { true } set {} }

    func refresh() {
        rows = model.tree(model.roots)
        spans = [:]
        rows.forEach { spans[$0.item.id] = span($0.item) }
        clamp()
        if let id = model.cursor, id != seenCursor { reveal(id) }
        seenCursor = model.cursor
        if model.todayCalls != seenToday { seenToday = model.todayCalls; left = Double(model.today - 5) }
        needsDisplay = true
    }

    private func span(_ task: WorkItem) -> Span? {
        let start = Day.number(task.start), due = Day.number(task.due)
        if let first = start ?? due { return Span(start: first, due: max(due ?? first, first)) }
        let under = (model.children[task.id] ?? []).compactMap(span)
        guard let first = under.map(\.start).min(), let last = under.map(\.due).max() else { return nil }
        return Span(start: first, due: last, isSummary: true)
    }

    // MARK: Places

    var labels: CGFloat { min(300, (bounds.width * 0.36).rounded()) }
    func x(_ day: Double) -> CGFloat { labels + CGFloat(day - left) * unit }
    func day(_ x: CGFloat) -> Double { left + Double((x - labels) / unit) }
    func y(_ index: Int) -> CGFloat { Self.header + CGFloat(index) * Self.row - top }
    func index(_ y: CGFloat) -> Int? {
        let index = Int(((y - Self.header + top) / Self.row).rounded(.down))
        return y >= Self.header && rows.indices.contains(index) ? index : nil
    }
    func bar(_ index: Int) -> NSRect? {
        let task = rows[index].item
        guard let span = spans[task.id].map({ moved($0, task.id) }) else { return nil }
        let from = x(Double(span.start))
        return NSRect(x: from + 1.5, y: y(index) + 6, width: max(x(Double(span.due + 1)) - from - 3, 3), height: Self.row - 12)
    }
    /// The dot that an arrow to another task is pulled from.
    func handle(_ bar: NSRect) -> NSRect { NSRect(x: bar.maxX + 4, y: bar.midY - 4, width: 8, height: 8) }

    /// As it would be if what is dragged were let go now.
    func moved(_ span: Span, _ id: String) -> Span {
        guard let drag, drag.hasMoved, id == drag.id || drag.grip == .move && model.selection.contains(drag.id) && model.selection.contains(id) else { return span }
        var span = span
        switch drag.grip {
        case .move: if !span.isSummary { span.start += drag.steps; span.due += drag.steps }
        case .start: span.start = min(span.start + drag.steps, span.due)
        case .due: span.due = max(span.due + drag.steps, span.start)
        case .create, .link: break
        }
        return span
    }
    /// The days marked so far on a task that had none.
    var created: Span? {
        guard let drag, drag.grip == .create else { return nil }
        let a = Int(drag.from.rounded(.down)), b = Int(day(drag.point.x).rounded(.down))
        return Span(start: min(a, b), due: max(a, b))
    }

    func clamp() { top = min(max(top, 0), max(CGFloat(rows.count) * Self.row + 60 - (bounds.height - Self.header), 0)) }
    override func setFrameSize(_ size: NSSize) { super.setFrameSize(size); clamp() }

    /// Brings a task picked elsewhere into sight, its bar too.
    func reveal(_ id: String) {
        guard let index = rows.firstIndex(where: { $0.item.id == id }), bounds.height > Self.header else { return }
        let place = y(index)
        if place < Self.header { top -= Self.header - place }
        if place + Self.row > bounds.height { top += place + Self.row - bounds.height }
        if let bar = bar(index), bar.maxX < labels + 10 || bar.minX > bounds.width - 10, let span = spans[id] { left = Double(span.start - 3) }
    }

    func zoom(to unit: CGFloat, around x: CGFloat) {
        let held = day(x)
        model.ganttUnit = min(max(unit, 4), 60)
        left = held - Double((x - labels) / self.unit)
        needsDisplay = true
    }

    // MARK: Scrolling

    override func scrollWheel(with event: NSEvent) {
        let scale: CGFloat = event.hasPreciseScrollingDeltas ? 1 : 12
        var dx = event.scrollingDeltaX * scale, dy = event.scrollingDeltaY * scale
        // Along one of the two ways: fingers never go quite straight.
        if abs(dx) > abs(dy) { dy = 0 } else { dx = 0 }
        left -= Double(dx / unit)
        top -= dy
        clamp()
        needsDisplay = true
    }
    override func magnify(with event: NSEvent) { zoom(to: unit * (1 + event.magnification), around: max(convert(event.locationInWindow, from: nil).x, labels)) }
}
