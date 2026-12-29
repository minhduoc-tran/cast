import AppKit

/// What a press at a spot would do, for the pointer to show.
enum Hover: Equatable {
    case arrow, cross, text, erase
    /// Something that can be dragged, and while it is.
    case grab, grabbed
    /// A handle of a box, by its place in `boxHandles`.
    case resize(Int)
    /// A pen or highlighter this wide on screen.
    case brush(Ink, CGFloat)

    var cursor: NSCursor {
        switch self {
        case .arrow: return .arrow
        case .cross: return .crosshair
        case .text: return .iBeam
        case .grab: return .openHand
        case .grabbed: return .closedHand
        case .erase: return Self.eraser
        case .resize(let handle):
            switch handle % 4 {
            case 1: return .resizeUpDown
            case 3: return .resizeLeftRight
            case 0: return Self.diagonalDown
            default: return Self.diagonalUp
            }
        case .brush(let ink, let width): return Self.brush(ink, width)
        }
    }

    // macOS has these two only from version 15 on.
    private static let diagonalDown = diagonal(1)
    private static let diagonalUp = diagonal(-1)

    /// A black double arrow with a white rim, like the system's own.
    private static func diagonal(_ slope: CGFloat) -> NSCursor {
        let image = NSImage(size: NSSize(width: 20, height: 20), flipped: true) { _ in
            let path = NSBezierPath()
            func point(_ along: CGFloat, _ across: CGFloat) -> NSPoint {
                let half = CGFloat(0.5).squareRoot()
                return NSPoint(x: 10 + (along - across) * half, y: 10 + (along + across) * half * slope)
            }
            let outline: [(CGFloat, CGFloat)] = [(-8.5, 0), (-4, -4), (-4, -1.1), (4, -1.1), (4, -4), (8.5, 0), (4, 4), (4, 1.1), (-4, 1.1), (-4, 4)]
            path.move(to: point(outline[0].0, outline[0].1))
            for (along, across) in outline.dropFirst() { path.line(to: point(along, across)) }
            path.close()
            path.lineJoinStyle = .round
            path.lineWidth = 2.5
            NSColor.white.setStroke()
            path.stroke()
            NSColor.black.setFill()
            path.fill()
            return true
        }
        return NSCursor(image: image, hotSpot: NSPoint(x: 10, y: 10))
    }

    private static let eraser: NSCursor = {
        let image = NSImage(size: NSSize(width: 24, height: 24), flipped: false) { area in
            func symbol(_ name: String, _ color: NSColor) {
                let look = NSImage.SymbolConfiguration(pointSize: 16, weight: .medium).applying(.init(paletteColors: [color]))
                guard let icon = NSImage(systemSymbolName: name, accessibilityDescription: nil)?.withSymbolConfiguration(look) else { return }
                icon.draw(in: NSRect(x: 12 - icon.size.width / 2, y: 12 - icon.size.height / 2, width: icon.size.width, height: icon.size.height))
            }
            symbol("eraser.fill", .white)
            symbol("eraser", .black)
            return true
        }
        // The lower left end is the one that rubs.
        return NSCursor(image: image, hotSpot: NSPoint(x: 6, y: 18))
    }()

    private static var lastBrush: (ink: Ink, width: CGFloat, cursor: NSCursor)?

    /// As wide and in the color of what it will draw.
    private static func brush(_ ink: Ink, _ width: CGFloat) -> NSCursor {
        let width = min(max(width.rounded(), 5), 90)
        if let lastBrush, lastBrush.ink == ink, lastBrush.width == width { return lastBrush.cursor }
        let side = width + 4
        let image = NSImage(size: NSSize(width: side, height: side), flipped: false) { area in
            let dot = NSBezierPath(ovalIn: area.insetBy(dx: 2, dy: 2))
            NSColor(cgColor: ink.cgColor)!.withAlphaComponent(0.85).setFill()
            dot.fill()
            NSColor.black.withAlphaComponent(0.45).setStroke()
            dot.lineWidth = 3
            dot.stroke()
            NSColor.white.setStroke()
            dot.lineWidth = 1.5
            dot.stroke()
            return true
        }
        let cursor = NSCursor(image: image, hotSpot: NSPoint(x: side / 2, y: side / 2))
        lastBrush = (ink, width, cursor)
        return cursor
    }
}

extension CanvasView {
    /// Follows the same order as `mouseDown`, so the pointer never promises something else.
    func hover(at spot: CGPoint, flags: NSEvent.ModifierFlags = []) -> Hover {
        guard let state = model.state, let scale = viewport?.scale else { return .arrow }
        let point = picturePoint(spot), unit = state.picture.unit
        if let drag {
            switch drag {
            case .move, .cropMove, .group: return .grabbed
            case .marquee: return .cross
            case .resize(let old, let handle): return resizing(old, handle)
            case .cropResize(_, let handle): return .resize(handle)
            case .erase: return .erase
            case .draw(let new): return new.kind.isFreehand ? .brush(new.ink, new.size * unit * scale) : .cross
            }
        }
        if let draft = model.cropDraft {
            if let handle = nearest(boxHandles.map(draft.at), to: spot, within: 14) { return .resize(handle) }
            return draft.contains(point) && draft != state.picture.bounds ? .grab : .cross
        }
        if let field {
            if field.frame.contains(spot) { return .text }
            if grip?.contains(spot) == true { return .grab }
        } else if let target = manipulation(at: spot, flags: flags) {
            if case .resize(let old, let handle) = target { return resizing(old, handle) }
            return .grab
        }
        switch model.tool {
        case .crop: return .cross
        case .select: return .arrow
        case .erase: return .erase
        case .draw(.text): return model.hit(point, slop: 0)?.kind == .text ? .grab : .text
        case .draw(let kind) where kind.isFreehand: return .brush(model.ink, kind.sizes[model.level] * unit * scale)
        case .draw: return .cross
        }
    }

    private func resizing(_ annotation: Annotation, _ handle: Int) -> Hover {
        if annotation.kind.isLine { return drag == nil ? .grab : .grabbed }
        return .resize(annotation.kind == .text || annotation.kind == .number ? 4 : handle)
    }

    /// Tracking instead of cursor rects: what is under the pointer changes with every drawing.
    override func updateTrackingAreas() {
        super.updateTrackingAreas()
        trackingAreas.forEach(removeTrackingArea)
        addTrackingArea(NSTrackingArea(rect: .zero, options: [.mouseMoved, .mouseEnteredAndExited, .cursorUpdate, .activeInKeyWindow, .inVisibleRect], owner: self))
    }

    override func cursorUpdate(with event: NSEvent) { point(at: event) }
    override func mouseEntered(with event: NSEvent) { point(at: event) }
    override func mouseMoved(with event: NSEvent) { point(at: event) }
    override func mouseExited(with event: NSEvent) {
        guard drag == nil else { return }
        NSCursor.arrow.set()
        showSnap(nil)
    }

    override func flagsChanged(with event: NSEvent) {
        super.flagsChanged(with: event)
        updateCursor()
    }

    private func point(at event: NSEvent) { point(at: convert(event.locationInWindow, from: nil), flags: event.modifierFlags) }

    func point(at spot: CGPoint, flags: NSEvent.ModifierFlags = NSEvent.modifierFlags) {
        let action = hover(at: spot, flags: flags)
        action.cursor.set()
        guard drag == nil else { return }
        // The dot a new line would start from lights up before the press.
        guard action == .cross, !flags.contains(.command), case .draw(let kind) = model.tool, kind.isLine,
              let state = model.state, let scale = viewport?.scale else { return showSnap(nil) }
        showSnap(state.link(near: picturePoint(spot), reach: 20 / scale))
    }

    private func showSnap(_ next: Link?) {
        guard snap != next else { return }
        snap = next
        needsDisplay = true
    }

    /// After a key or a menu changed the tool under a resting pointer.
    func updateCursor() {
        guard let window, window.isKeyWindow, window.attachedSheet == nil else { return }
        let spot = convert(window.mouseLocationOutsideOfEventStream, from: nil)
        if visibleRect.contains(spot) { point(at: spot) }
    }
}
