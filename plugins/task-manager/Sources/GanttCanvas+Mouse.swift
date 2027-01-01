import SwiftUI

extension GanttCanvas {
    private func point(_ event: NSEvent) -> NSPoint { convert(event.locationInWindow, from: nil) }

    /// What a bar would be taken by here.
    func grip(_ index: Int, _ p: NSPoint) -> Grip? {
        let task = rows[index].item
        guard let bar = bar(index), let span = spans[task.id] else { return .create }
        if span.isSummary { return nil }
        if handle(bar).insetBy(dx: -4, dy: -6).contains(p) { return .link }
        guard bar.insetBy(dx: -3, dy: 0).contains(p) else { return nil }
        // Half of a short bar still moves it.
        let edge = min(7, bar.width / 4)
        return p.x < bar.minX + edge ? .start : p.x > bar.maxX - edge ? .due : .move
    }

    override func mouseDown(with event: NSEvent) {
        window?.makeFirstResponder(nil)
        let p = point(event)
        if p.y < Self.header { if p.x < labels, p.x > labels - 90 { left = Double(model.today - 5); needsDisplay = true }; return }
        guard let index = index(p.y) else { model.selection = []; return }
        let row = rows[index], id = row.item.id
        if p.x < labels {
            let from = labelStart(row)
            if row.hasChildren, p.x < from - 2, p.x > from - 20 { model.folded.formSymmetricDifference([id]) }
            else if abs(p.x - from - 7) < 10 { model.toggleDone([id]) }
            else { model.pick(id, event.modifierFlags) }
        } else if let grip = grip(index, p), event.modifierFlags.intersection([.command, .shift]).isEmpty {
            drag = Drag(grip: grip, id: id, from: day(p.x), point: p)
        } else {
            model.pick(id, event.modifierFlags)
        }
    }

    override func mouseDragged(with event: NSEvent) { pull(to: point(event)) }

    func pull(to p: NSPoint) {
        guard var now = drag else { return }
        if abs(p.x - x(now.from)) > 3 || abs(p.y - now.point.y) > 3 { now.hasMoved = true }
        now.point = p
        if now.grip == .move { NSCursor.closedHand.set() }
        now.steps = Int((day(p.x) - now.from).rounded())
        drag = now
        if now.grip == .link { hovered = index(p.y).map { rows[$0].item.id } }
        // Held at an edge, the days move along.
        edgeTimer?.invalidate()
        let push = p.x > bounds.width - 24 ? 1.0 : p.x < labels + 24 ? -1.0 : 0
        if push != 0, now.hasMoved {
            edgeTimer = Timer.scheduledTimer(withTimeInterval: 0.03, repeats: false) { [weak self] _ in
                MainActor.assumeIsolated {
                    guard let self, self.drag != nil else { return }
                    self.left += push * 8 / Double(self.unit)
                    self.pull(to: p)
                }
            }
        }
        needsDisplay = true
    }

    override func mouseUp(with event: NSEvent) { release() }

    func release() {
        edgeTimer?.invalidate()
        guard let now = drag else { return }
        let created = created
        drag = nil
        needsDisplay = true
        guard now.hasMoved else { model.pick(now.id); return }
        switch now.grip {
        case .create: if let created { model.setDates(now.id, start: .some(created.start), due: .some(created.due)) }
        case .link:
            guard let index = index(now.point.y) else { return }
            let other = rows[index].item.id
            if model.canWait(other, for: now.id) { model.wait(other, for: now.id) } else if other != now.id { NSSound.beep() }
        case .move:
            guard now.steps != 0 else { return }
            let ids = model.selection.contains(now.id) ? rows.map(\.item.id).filter(model.selection.contains) : [now.id]
            model.change(ids.compactMap { id in
                guard let task = model.tasks[id], !task.start.isEmpty || !task.due.isEmpty else { return nil }
                func shift(_ day: String) -> String { Day.number(day).map { Day.text($0 + now.steps) } ?? "" }
                return ["id": id, "start": shift(task.start), "due": shift(task.due)]
            })
        case .start, .due:
            guard let span = spans[now.id], now.steps != 0 else { return }
            // With one end only, the other is where the bar had it.
            let to = now.grip == .start ? Span(start: min(span.start + now.steps, span.due), due: span.due) : Span(start: span.start, due: max(span.due + now.steps, span.start))
            model.setDates(now.id, start: .some(to.start), due: .some(to.due))
        }
    }

    override func mouseMoved(with event: NSEvent) {
        let p = point(event), index = index(p.y)
        hovered = index.map { rows[$0].item.id }
        var tip: String?
        // Names open their task, and the mark before one ticks it off.
        var cursor = p.x < labels && (index != nil || p.y < Self.header && p.x > labels - 90) ? NSCursor.pointingHand : .arrow
        if let index, p.x > labels, let grip = grip(index, p) {
            cursor = [.start: .resizeLeftRight, .due: .resizeLeftRight, .move: .openHand, .create: .crosshair, .link: .crosshair][grip] ?? .arrow
            if grip == .link { tip = L("Drag to the task that waits for this one", "Kéo tới việc phải chờ việc này") }
            else if let span = spans[rows[index].item.id] { tip = rows[index].item.title + "\n" + Day.short(span.start, today: model.today) + " → " + Day.short(span.due, today: model.today) }
        }
        cursor.set()
        if toolTip != tip { toolTip = tip }
    }
    override func mouseExited(with event: NSEvent) { hovered = nil; NSCursor.arrow.set() }

    override func menu(for event: NSEvent) -> NSMenu? {
        let p = point(event)
        guard let index = index(p.y) else { return nil }
        return NSMenu(model.menu(rows[index].item.id))
    }
}

struct GanttView: View {
    @EnvironmentObject var model: TasksModel
    private struct Canvas: NSViewRepresentable {
        @ObservedObject var model: TasksModel
        func makeNSView(context: Context) -> GanttCanvas { GanttCanvas(model) }
        func updateNSView(_ view: GanttCanvas, context: Context) { view.refresh() }
    }

    var body: some View {
        let look = model.look
        VStack(spacing: 0) {
            Canvas(model: model)
            Line()
            HStack(spacing: 2) {
                DraftField(stage: model.draft?.stage ?? model.db.openStage, leading: 18)
                Spacer(minLength: 0)
                ForEach([(CGFloat(32), L("Day", "Ngày")), (12, L("Week", "Tuần")), (5, L("Month", "Tháng"))], id: \.0) { unit, name in
                    let isOn = [32, 12, 5].min { abs($0 - model.ganttUnit) < abs($1 - model.ganttUnit) } == unit
                    Button { zoom(to: unit) } label: {
                        Text(name).font(look.font(12, isOn ? .semibold : .regular)).foregroundColor((isOn ? look.accent : look.muted).ui).padding(.horizontal, 8).frame(height: 28).contentShape(Rectangle())
                    }
                    .buttonStyle(.plain).focusable(false).pointer(.press).help(L("Pinch to zoom any amount", "Chụm hai ngón để phóng to, thu nhỏ tuỳ ý"))
                }
            }
            .padding(.trailing, 10).frame(height: 38)
        }
    }

    /// Today stays where it is, as far as the days around it allow.
    private func zoom(to unit: CGFloat) {
        let left = model.ganttLeft ?? Double(model.today - 5), held = Double(model.today)
        model.ganttLeft = held - (held - left) * Double(model.ganttUnit / unit)
        if abs(held - left) > 400 { model.ganttLeft = left }
        model.ganttUnit = unit
    }
}
