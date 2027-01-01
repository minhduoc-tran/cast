import AppKit

extension GanttCanvas {
    private func write(_ text: String, _ rect: NSRect, _ size: CGFloat, _ color: NSColor, _ weight: NSFont.Weight = .regular, _ side: NSTextAlignment = .left) {
        let style = NSMutableParagraphStyle()
        style.alignment = side
        style.lineBreakMode = .byTruncatingTail
        let font = NSFont.systemFont(ofSize: size, weight: weight), height = ceil(font.ascender - font.descender)
        (text as NSString).draw(with: NSRect(x: rect.minX, y: rect.midY - height / 2, width: rect.width, height: height), options: [.usesLineFragmentOrigin, .truncatesLastVisibleLine],
                                attributes: [.font: font, .foregroundColor: color, .paragraphStyle: style])
    }
    private func clipped(_ rect: NSRect, _ draw: () -> Void) {
        NSGraphicsContext.saveGraphicsState()
        NSBezierPath(rect: rect).addClip()
        draw()
        NSGraphicsContext.restoreGraphicsState()
    }

    override func draw(_ dirty: NSRect) {
        let look = model.look, body = NSRect(x: 0, y: Self.header, width: bounds.width, height: bounds.height - Self.header)
        look.panel.setFill()
        bounds.fill()
        let days = Int(left.rounded(.down))...Int(day(bounds.width).rounded(.up))
        let seen = rows.indices.filter { y($0) < bounds.height && y($0) + Self.row > Self.header }
        let days0 = NSRect(x: labels, y: Self.header, width: bounds.width - labels, height: body.height)

        clipped(days0) {
            if unit >= 8 {
                look.shade(0.03).setFill()
                for day in days where Day.weekday(day) > 4 { NSRect(x: x(Double(day)), y: days0.minY, width: unit, height: days0.height).fill(using: .sourceOver) }
            }
        }
        clipped(body) {
            for index in seen {
                let rect = NSRect(x: 0, y: y(index), width: bounds.width, height: Self.row), id = rows[index].item.id
                if model.selection.contains(id) {
                    look.lit.withAlphaComponent(0.8).setFill(); rect.fill(using: .sourceOver)
                } else if hovered == id {
                    look.shade(0.025).setFill(); rect.fill(using: .sourceOver)
                }
                look.line.setFill()
                NSRect(x: 0, y: rect.maxY - 1, width: bounds.width, height: 1).fill()
            }
        }
        clipped(days0) {
            look.accent.withAlphaComponent(0.55).setFill()
            NSRect(x: x(Double(model.today) + 0.5) - 0.75, y: days0.minY, width: 1.5, height: days0.height).fill(using: .sourceOver)
            seen.forEach(drawBar)
            drawLinks()
        }
        clipped(NSRect(x: 0, y: Self.header, width: labels, height: body.height)) { seen.forEach(drawLabel) }
        drawHeader(days)
        look.line.setFill()
        NSRect(x: labels, y: 0, width: 1, height: bounds.height).fill()
        NSRect(x: 0, y: Self.header - 1, width: bounds.width, height: 1).fill()
    }

    private func drawHeader(_ days: ClosedRange<Int>) {
        let look = model.look
        write(L("Task", "Việc"), NSRect(x: 18, y: 0, width: labels - 100, height: Self.header), 12, look.muted, .semibold)
        write(L("Today", "Hôm nay"), NSRect(x: labels - 90, y: 0, width: 74, height: Self.header), 12, look.accent, .medium, .right)
        clipped(NSRect(x: labels + 1, y: 0, width: bounds.width, height: Self.header)) {
            // A month's name stays in sight for as long as any of its days does.
            var first = days.lowerBound - Day.parts(days.lowerBound).day + 1
            while first <= days.upperBound {
                let p = Day.parts(first), next = first + 31 - Day.parts(first + 31).day + 1
                let from = max(x(Double(first)), labels) + 8, name = Day.month(p.month) + (p.month == 1 || p.year != Day.parts(model.today).year ? " \(p.year)" : "")
                // All of it, or a shorter name, or none.
                let room = x(Double(next)) - from - 4, brief = L(String(name.prefix(3)), "T\(p.month)")
                if let fits = [name, brief].first(where: { ($0 as NSString).size(withAttributes: [.font: NSFont.systemFont(ofSize: 12, weight: .semibold)]).width < room }) {
                    write(fits, NSRect(x: from, y: 4, width: room, height: 20), 12, look.text, .semibold)
                }
                first = next
            }
            for day in days where unit >= 20 || unit >= 6 && Day.weekday(day) == 0 {
                let middle = x(Double(day)) + unit / 2, isToday = day == model.today
                if isToday { look.accent.setFill(); NSBezierPath(ovalIn: NSRect(x: middle - 10, y: 25, width: 20, height: 20)).fill() }
                write("\(Day.parts(day).day)", NSRect(x: middle - 14, y: 25, width: 28, height: 20), 11.5, isToday ? .white : Day.weekday(day) > 4 ? look.faint : look.muted, isToday ? .semibold : .regular, .center)
            }
        }
    }

    private func drawLabel(_ index: Int) {
        let row = rows[index], task = row.item, look = model.look, middle = y(index) + Self.row / 2, from = labelStart(row)
        if model.selection.contains(task.id) { look.accent.setFill(); NSRect(x: 0, y: y(index), width: 3, height: Self.row - 1).fill() }
        if row.hasChildren {
            let arrow = NSBezierPath(), isFolded = model.folded.contains(task.id), c = NSPoint(x: from - 11, y: middle)
            arrow.move(to: NSPoint(x: c.x - (isFolded ? 1.5 : 3), y: c.y - (isFolded ? 3 : 1.5)))
            arrow.line(to: isFolded ? NSPoint(x: c.x + 1.5, y: c.y) : NSPoint(x: c.x, y: c.y + 1.5))
            arrow.line(to: NSPoint(x: c.x + (isFolded ? -1.5 : 3), y: c.y + (isFolded ? 3 : -1.5)))
            arrow.lineWidth = 1.3; arrow.lineCapStyle = .round; arrow.lineJoinStyle = .round
            look.muted.setStroke(); arrow.stroke()
        }
        model.mark(task.status).draw(in: NSRect(x: from, y: middle - 7, width: 14, height: 14), look)
        write(task.title, NSRect(x: from + 22, y: y(index), width: labels - from - 32, height: Self.row), 13, model.isDone(task) ? look.muted : look.text, row.hasChildren ? .semibold : .regular)
    }
    func labelStart(_ row: Row<WorkItem>) -> CGFloat { 32 + 18 * CGFloat(min(row.depth, 5)) }

    private func drawBar(_ index: Int) {
        let task = rows[index].item, look = model.look
        if let created, drag?.id == task.id {
            let rect = NSRect(x: x(Double(created.start)) + 1.5, y: y(index) + 6, width: CGFloat(created.due - created.start + 1) * unit - 3, height: Self.row - 12)
            look.accent.withAlphaComponent(0.5).setFill()
            NSBezierPath(roundedRect: rect, xRadius: 6, yRadius: 6).fill()
            drawDays(created, rect)
            return
        }
        guard let rect = bar(index), let span = spans[task.id] else {
            if hovered == task.id || model.selection.contains(task.id) {
                write(L("Drag across the days to plan it", "Kéo ngang để đặt ngày"), NSRect(x: max(x(Double(model.today + 1)), labels) + 8, y: y(index), width: 260, height: Self.row), 12, look.faint)
            }
            return
        }
        if span.isSummary {
            look.muted.setFill()
            NSBezierPath(roundedRect: NSRect(x: rect.minX, y: rect.midY - 4, width: rect.width, height: 5), xRadius: 2.5, yRadius: 2.5).fill()
            for edge in [rect.minX, rect.maxX - 3] { NSBezierPath(roundedRect: NSRect(x: edge, y: rect.midY - 4, width: 3, height: 10), xRadius: 1.5, yRadius: 1.5).fill() }
            return
        }
        let isLate = !model.isDone(task) && (Day.number(task.due).map { $0 < model.today } ?? false)
        let (fill, isStrong) = look.bar(model.stage(task.status), isLate: isLate)
        fill.setFill()
        NSBezierPath(roundedRect: rect, xRadius: min(6, rect.width / 2), yRadius: 6).fill()
        // The name stays in sight while the bar's start is not.
        let from = max(rect.minX, labels) + 9
        if (task.title as NSString).size(withAttributes: [.font: NSFont.systemFont(ofSize: 11.5, weight: .medium)]).width < rect.maxX - from - 8 {
            write(task.title, NSRect(x: from, y: rect.minY, width: rect.maxX - from - 6, height: rect.height), 11.5, isStrong ? .white : look.text, .medium)
        }
        if hovered == task.id || drag?.id == task.id {
            (isStrong ? NSColor.white : look.text).withAlphaComponent(0.7).setFill()
            if rect.width > 20 { for edge in [rect.minX + 3, rect.maxX - 5] { NSBezierPath(roundedRect: NSRect(x: edge, y: rect.midY - 5, width: 2, height: 10), xRadius: 1, yRadius: 1).fill() } }
            if drag == nil || drag?.grip == .link {
                look.panel.setFill(); look.muted.setStroke()
                let dot = NSBezierPath(ovalIn: handle(rect).insetBy(dx: 0.75, dy: 0.75))
                dot.lineWidth = 1.5
                dot.fill(); dot.stroke()
            }
        }
        if let drag, drag.id == task.id, drag.hasMoved, drag.grip != .link { drawDays(moved(span, task.id), rect) }
    }

    /// The days a bar would have, beside it while it is dragged.
    private func drawDays(_ span: Span, _ rect: NSRect) {
        let start = Day.short(span.start, today: model.today), due = Day.short(span.due, today: model.today), text = start == due ? due : start + " → " + due
        let width = (text as NSString).size(withAttributes: [.font: NSFont.systemFont(ofSize: 11.5, weight: .medium)]).width + 14
        let place = NSRect(x: rect.maxX + width + 8 > bounds.width ? max(rect.minX - width - 8, labels + 4) : rect.maxX + 8, y: rect.midY - 10, width: width, height: 20)
        model.look.text.setFill()
        NSBezierPath(roundedRect: place, xRadius: 5, yRadius: 5).fill()
        write(text, place.insetBy(dx: 7, dy: 0), 11.5, model.look.panel, .medium)
    }

    private func drawLinks() {
        let places = Dictionary(uniqueKeysWithValues: rows.enumerated().map { ($0.element.item.id, $0.offset) })
        model.look.muted.withAlphaComponent(0.8).setStroke()
        for (to, row) in rows.enumerated() {
            for id in row.item.dependencies {
                guard let from = places[id], let a = bar(from), let b = bar(to), max(a.midY, b.midY) > Self.header, min(a.midY, b.midY) < bounds.height else { continue }
                arrow(from: NSPoint(x: a.maxX, y: a.midY), to: NSPoint(x: b.minX - 1, y: b.midY))
            }
        }
        if let drag, drag.grip == .link, let from = places[drag.id], let bar = bar(from) {
            model.look.accent.setStroke()
            let path = NSBezierPath()
            path.move(to: NSPoint(x: bar.maxX + 8, y: bar.midY)); path.line(to: drag.point)
            path.lineWidth = 1.5
            path.stroke()
        }
    }

    private func arrow(from a: NSPoint, to b: NSPoint) {
        let path = NSBezierPath(), out = a.x + 7
        path.move(to: a)
        path.line(to: NSPoint(x: out, y: a.y))
        if b.x < out + 7 {
            // Back around: between the two rows, then in from the left.
            let between = b.y + (a.y < b.y ? -1 : 1) * Self.row / 2
            path.line(to: NSPoint(x: out, y: between)); path.line(to: NSPoint(x: b.x - 8, y: between)); path.line(to: NSPoint(x: b.x - 8, y: b.y))
        } else {
            path.line(to: NSPoint(x: out, y: b.y))
        }
        path.line(to: b)
        path.move(to: NSPoint(x: b.x - 4, y: b.y - 3.5)); path.line(to: b); path.line(to: NSPoint(x: b.x - 4, y: b.y + 3.5))
        path.lineWidth = 1.2; path.lineJoinStyle = .round; path.lineCapStyle = .round
        path.stroke()
    }
}
