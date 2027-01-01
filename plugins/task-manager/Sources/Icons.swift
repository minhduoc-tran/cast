import SwiftUI

/// Line icons: 24×24 strokes, mostly Lucide's (https://lucide.dev, ISC). Each is a few hundred bytes of SVG.
struct Glyph: Hashable {
    let body: String
    init(_ body: String) { self.body = body }

    @MainActor private static var drawn: [Glyph: NSImage] = [:]

    /// A template image; it takes the colour it is drawn with.
    @MainActor var image: NSImage {
        if let image = Self.drawn[self] { return image }
        let svg = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" fill=\"none\" "
            + "stroke=\"black\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\">\(body)</svg>"
        let image = NSImage(data: Data(svg.utf8)) ?? NSImage()
        image.isTemplate = true
        Self.drawn[self] = image
        return image
    }

    static let all = Glyph(#"<path d="M4 6h16M4 12h16M4 18h10"/>"#)
    static let archive = Glyph(#"<rect width="20" height="5" x="2" y="3" rx="1"/><path d="M4 8v11a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8M10 12h4"/>"#)
    static let board = Glyph(#"<path d="M6 5v11M12 5v6M18 5v14"/>"#)
    static let calendar = Glyph(#"<rect x="3" y="5" width="18" height="16" rx="2"/><path d="M3 10h18M8 3v4M16 3v4"/>"#)
    static let check = Glyph(#"<path d="M20 6 9 17l-5-5"/>"#)
    static let chevronDown = Glyph(#"<path d="M6 9l6 6 6-6"/>"#)
    static let chevronLeft = Glyph(#"<path d="M15 6l-6 6 6 6"/>"#)
    static let chevronRight = Glyph(#"<path d="M9 6l6 6-6 6"/>"#)
    static let clock = Glyph(#"<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/>"#)
    static let close = Glyph(#"<path d="M6 6l12 12M18 6L6 18"/>"#)
    static let copy = Glyph(#"<rect width="14" height="14" x="8" y="8" rx="2"/><path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"/>"#)
    static let file = Glyph(#"<path d="m21.44 11.05-9.19 9.19a6 6 0 0 1-8.49-8.49l8.57-8.57A4 4 0 1 1 18 8.84l-8.59 8.57a2 2 0 0 1-2.83-2.83l8.49-8.48"/>"#)
    static let filter = Glyph(#"<path d="M4 6h16M7 12h10M10 18h4"/>"#)
    static let flag = Glyph(#"<path d="M5 22V4h13l-3 4.5 3 4.5H5"/>"#)
    static let gantt = Glyph(#"<path d="M4 6h9M8 12h9M14 18h6"/>"#)
    static let late = Glyph(#"<path d="m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3M12 9v4M12 17h.01"/>"#)
    static let link = Glyph(#"<path d="M10 14a4 4 0 0 0 5.7 0l3-3a4 4 0 0 0-5.7-5.7l-1 1M14 10a4 4 0 0 0-5.7 0l-3 3a4 4 0 0 0 5.7 5.7l1-1"/>"#)
    static let list = Glyph(#"<path d="M9 6h12M9 12h12M9 18h12M4 6h.01M4 12h.01M4 18h.01"/>"#)
    static let more = Glyph(#"<path d="M5 12h.01M12 12h.01M19 12h.01"/>"#)
    static let parent = Glyph(#"<path d="M9 14 4 9l5-5"/><path d="M4 9h10a6 6 0 0 1 6 6v5"/>"#)
    static let person = Glyph(#"<circle cx="12" cy="8" r="4"/><path d="M4 21a8 8 0 0 1 16 0"/>"#)
    static let plus = Glyph(#"<path d="M12 5v14M5 12h14"/>"#)
    static let search = Glyph(#"<circle cx="11" cy="11" r="7"/><path d="m21 21-4.3-4.3"/>"#)
    static let sidebar = Glyph(#"<rect x="3" y="4" width="18" height="16" rx="2"/><path d="M9 4v16"/>"#)
    static let status = Glyph(#"<circle cx="12" cy="12" r="8"/>"#)
    static let subtasks = Glyph(#"<path d="M6 4v10a4 4 0 0 0 4 4h9M6 9h13"/>"#)
    static let tag = Glyph(#"<path d="M3 4h9l9 9-8 8-9-9z"/><path d="M7.5 8.5h.01"/>"#)
}

struct Icon: View {
    let glyph: Glyph, size: CGFloat, color: NSColor
    init(_ glyph: Glyph, _ size: CGFloat, _ color: NSColor) { self.glyph = glyph; self.size = size; self.color = color }
    var body: some View {
        Image(nsImage: glyph.image).resizable().renderingMode(.template).foregroundColor(color.ui).frame(width: size, height: size)
    }
}

/// The round mark of a status: a ring that fills up from the first open one to the last, then a tick.
struct StageMark: Hashable {
    var color = "gray", isDone = false, part = 0.0

    init() {}
    init(_ stage: Stage, of stages: [Stage]) {
        let open = stages.filter { !$0.isDone }, index = open.firstIndex { $0.id == stage.id } ?? 0
        (color, isDone) = (stage.color, stage.isDone)
        part = index == 0 ? 0 : open.count == 2 ? 0.5 : Double(index) / Double(open.count - 1)
    }

    func draw(in rect: NSRect, _ look: Look) {
        let line = rect.width * 0.115
        // From the top of either kind of view.
        let isFlipped = NSGraphicsContext.current?.isFlipped == true
        func at(_ x: CGFloat, _ y: CGFloat) -> NSPoint { NSPoint(x: rect.minX + rect.width * x, y: rect.minY + rect.height * (isFlipped ? y : 1 - y)) }
        look.stage(color).set()
        if isDone {
            NSBezierPath(ovalIn: rect).fill()
            let tick = NSBezierPath()
            tick.move(to: at(0.28, 0.52)); tick.line(to: at(0.44, 0.68)); tick.line(to: at(0.72, 0.36))
            tick.lineWidth = line; tick.lineCapStyle = .round; tick.lineJoinStyle = .round
            look.panel.set()
            tick.stroke()
            return
        }
        let ring = NSBezierPath(ovalIn: rect.insetBy(dx: line / 2, dy: line / 2))
        ring.lineWidth = line
        ring.stroke()
        guard part > 0 else { return }
        let pie = NSBezierPath()
        pie.move(to: at(0.5, 0.5))
        for step in 0...48 {
            let turn = part * 2 * .pi * Double(step) / 48
            pie.line(to: at(0.5 + 0.25 * sin(turn), 0.5 - 0.25 * cos(turn)))
        }
        pie.close()
        pie.fill()
    }

    private struct Key: Hashable { let mark: StageMark, size: CGFloat, isDark: Bool }
    @MainActor private static var drawn = [Key: NSImage]()
    @MainActor func image(_ size: CGFloat, _ look: Look) -> NSImage {
        let key = Key(mark: self, size: size, isDark: look.isDark)
        if let image = Self.drawn[key] { return image }
        let image = NSImage(size: NSSize(width: size, height: size), flipped: false) { draw(in: $0, look); return true }
        Self.drawn[key] = image
        return image
    }
}
