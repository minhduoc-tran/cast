import SwiftUI

struct Canvas: NSViewRepresentable {
    @ObservedObject var model: EditorModel
    func makeNSView(context: Context) -> CanvasView { CanvasView(model: model) }
    func updateNSView(_ view: CanvasView, context: Context) { view.refresh() }
}

/// Shows the result and takes the mouse. An AppKit view: it redraws while dragging and hosts the text field.
final class CanvasView: NSView {
    let model: EditorModel
    var drag: CanvasDrag?
    private(set) var eraserTrail: EraserTrail?
    var marquee: CGRect?
    /// The side the dragged end of a line is tied to right now.
    var snap: Link?
    /// The text being typed and its field, see CanvasText.swift.
    var typing: Annotation?
    var field: NSTextView?
    private let penPreviews = Renderer.PenPreviews()
    /// The backdrop and picture as last drawn: only annotations change during most drags.
    private var base: (key: BaseKey, image: CGImage)?

    private struct BaseKey: Equatable {
        var state: EditState
        var scene: Scene
        var origin: CGPoint
        var scale, backing: CGFloat
        var size: CGSize
    }

    init(model: EditorModel) {
        self.model = model
        super.init(frame: .zero)
        model.commitText = { [weak self] in
            self?.finishInterruptedDrag()
            self?.commitTyping()
        }
    }
    required init?(coder: NSCoder) { fatalError() }

    override var isFlipped: Bool { true }
    override var acceptsFirstResponder: Bool { true }
    override func acceptsFirstMouse(for event: NSEvent?) -> Bool { true }
    override var mouseDownCanMoveWindow: Bool { false }

    func startEraserTrail(at spot: CGPoint) {
        guard !NSWorkspace.shared.accessibilityDisplayShouldReduceMotion else { return clearEraserTrail() }
        if eraserTrail == nil {
            let trail = EraserTrail(frame: bounds)
            addSubview(trail)
            eraserTrail = trail
        }
        eraserTrail?.start(at: spot)
    }

    private func clearEraserTrail() {
        eraserTrail?.removeFromSuperview()
        eraserTrail = nil
    }

    func refresh() {
        if model.tool != .erase { clearEraserTrail() }
        needsDisplay = true
        syncField()
        updateCursor()
    }

    override func viewDidMoveToWindow() {
        super.viewDidMoveToWindow()
        let center = NotificationCenter.default
        center.removeObserver(self, name: NSWindow.didResignKeyNotification, object: nil)
        if let window {
            center.addObserver(self, selector: #selector(windowResigned(_:)), name: NSWindow.didResignKeyNotification, object: window)
            window.makeFirstResponder(self)
        } else {
            clearEraserTrail()
            finishInterruptedDrag()
        }
    }

    @objc private func windowResigned(_ notification: Notification) {
        clearEraserTrail()
        finishInterruptedDrag()
    }

    /// A shortcut, opening another image or switching windows can swallow
    /// mouse-up. Close the history step too, otherwise all keys stay blocked.
    func finishInterruptedDrag() {
        guard drag != nil else { return }
        drag = nil
        marquee = nil
        snap = nil
        model.end()
        needsDisplay = true
    }

    override func layout() {
        super.layout()
        refresh()
    }

    // MARK: Coordinates

    var cropping: Bool { model.tool == .crop }

    var scene: Scene? {
        model.state.map { cropping ? Scene(uncropped: $0.picture) : Scene($0) }
    }

    /// Points on screen per result pixel, and where the result starts.
    var viewport: (scene: Scene, scale: CGFloat, origin: CGPoint)? {
        guard let scene, bounds.width > 100, bounds.height > 80 else { return nil }
        let room = bounds.insetBy(dx: 28, dy: 10)
        // Grows with the window, full screen included. An icon stops at four times its size, before it is only squares.
        let fit = min(room.width / scene.canvas.width, room.height / scene.canvas.height, 4)
        let scale = fit * model.zoom
        return (scene, scale, CGPoint(x: room.midX - scene.canvas.width * scale / 2 + model.pan.width,
                                      y: room.midY - scene.canvas.height * scale / 2 + model.pan.height))
    }

    func picturePoint(_ point: CGPoint) -> CGPoint {
        guard let (scene, scale, origin) = viewport else { return .zero }
        return CGPoint(x: (point.x - origin.x) / scale - scene.offset.width, y: (point.y - origin.y) / scale - scene.offset.height)
    }

    func viewPoint(_ point: CGPoint) -> CGPoint {
        guard let (scene, scale, origin) = viewport else { return .zero }
        return CGPoint(x: (point.x + scene.offset.width) * scale + origin.x, y: (point.y + scene.offset.height) * scale + origin.y)
    }

    func viewRect(_ rect: CGRect) -> CGRect {
        let a = viewPoint(rect.origin), b = viewPoint(CGPoint(x: rect.maxX, y: rect.maxY))
        return CGRect(x: a.x, y: a.y, width: b.x - a.x, height: b.y - a.y)
    }

    // MARK: Drawing

    override func draw(_ dirtyRect: NSRect) {
        guard let context = NSGraphicsContext.current?.cgContext, let state = model.state, let (scene, scale, origin) = viewport
        else { return }
        let area = CGRect(x: origin.x, y: origin.y, width: scene.canvas.width * scale, height: scene.canvas.height * scale)
        context.saveGState()
        context.clip(to: bounds)
        if !state.picture.isOpaque || (state.layout.backdrop == .none && state.layout.corners > 0) { drawChecker(area, context) }
        if let image = baseImage(state, scene, scale, origin) { Renderer.draw(image, in: bounds, context) }
        context.saveGState()
        context.clip(to: area)
        context.translateBy(x: origin.x, y: origin.y)
        context.scaleBy(x: scale, y: scale)
        if case .draw(let mark) = drag { penPreviews.drawing = mark.id } else { penPreviews.drawing = nil }
        Renderer.drawAnnotations(state, scene, framed: !cropping, except: typing?.id, previews: penPreviews, in: context)
        context.restoreGState()
        if let draft = model.cropDraft { drawCrop(viewRect(draft), over: area, context) }
        else if let selected = model.selected, typing == nil { drawHandles(selected, unit: state.picture.unit, context) }
        else if model.selectedIDs.count > 1 { drawSelection(state, context) }
        if !cropping && typing == nil && !model.selectedIDs.isEmpty { drawRotationHandle(in: context) }
        if let marquee {
            let rect = viewRect(marquee)
            context.setFillColor(NSColor.controlAccentColor.withAlphaComponent(0.1).cgColor)
            context.fill(rect)
            context.setStrokeColor(NSColor.controlAccentColor.cgColor)
            context.setLineWidth(1)
            context.stroke(rect)
        }
        if let entered = model.entered, !cropping {
            // Where the opened group ends.
            let box = state.annotations.lazy.filter { !$0.hidden && $0.groups.contains(entered) }
                .reduce(CGRect.null) { $0.union(self.viewRect($1.pictureBounds(unit: state.picture.unit))) }
            context.saveGState()
            context.setStrokeColor(NSColor.controlAccentColor.withAlphaComponent(0.45).cgColor)
            context.setLineWidth(1)
            context.setLineDash(phase: 0, lengths: [2, 4])
            context.setLineCap(.round)
            context.stroke(box.insetBy(dx: -12, dy: -12))
            context.restoreGState()
        }
        if linking { drawAnchors(state, context) }
        if let field {
            context.setStrokeColor(NSColor.controlAccentColor.cgColor)
            context.setLineWidth(1)
            context.setLineDash(phase: 0, lengths: [4, 3])
            let frame = field.bounds.insetBy(dx: -Self.typingFrame, dy: -Self.typingFrame)
            context.addLines(between: [0, 2, 4, 6].map { field.convert(frame.at(boxHandles[$0]), to: self) })
            context.closePath()
            context.strokePath()
        }
        context.restoreGState()
    }

    private func baseImage(_ state: EditState, _ scene: Scene, _ scale: CGFloat, _ origin: CGPoint) -> CGImage? {
        let backing = window?.backingScaleFactor ?? 2
        var key = BaseKey(state: state, scene: scene, origin: origin, scale: scale, backing: backing, size: bounds.size)
        key.state.annotations = state.annotations.filter { $0.kind == .pixelate }
        if let base, base.key == key { return base.image }
        guard let context = Picture.context(size: CGSize(width: bounds.width * backing, height: bounds.height * backing),
                                            like: state.picture.image) else { return nil }
        context.translateBy(x: 0, y: CGFloat(context.height))
        context.scaleBy(x: backing, y: -backing)
        context.translateBy(x: origin.x, y: origin.y)
        context.scaleBy(x: scale, y: scale)
        Renderer.drawBase(state, scene, framed: !cropping, scale: scale * backing, in: context)
        guard let image = context.makeImage() else { return nil }
        base = (key, image)
        return image
    }

    /// Shows what is transparent.
    private func drawChecker(_ area: CGRect, _ context: CGContext) {
        context.saveGState()
        // A little smaller, or it would show around an edge that falls between two pixels.
        context.clip(to: area.insetBy(dx: 1, dy: 1))
        NSColor.white.setFill()
        context.fill(area)
        NSColor(white: 0.85, alpha: 1).setFill()
        let side: CGFloat = 8, shown = area.intersection(bounds)
        guard !shown.isEmpty else { return context.restoreGState() }
        for row in Int((shown.minY - area.minY) / side)...Int((shown.maxY - area.minY) / side) {
            for column in Int((shown.minX - area.minX) / side)...Int((shown.maxX - area.minX) / side) where (row + column) % 2 == 0 {
                context.fill(CGRect(x: area.minX + CGFloat(column) * side, y: area.minY + CGFloat(row) * side, width: side, height: side))
            }
        }
        context.restoreGState()
    }

    /// Whether an end of a line is, or is about to be, dragged.
    private var linking: Bool {
        if case .draw(let kind) = model.tool { return kind.isLine }
        if case .resize(let old, let handle) = drag { return old.kind.isLine && handle < 2 }
        return false
    }

    /// Where lines can be tied to: the middle of each side.
    private func drawAnchors(_ state: EditState, _ context: CGContext) {
        let accent = NSColor.controlAccentColor.cgColor
        for shape in state.annotations where shape.canBeLinked && !shape.hidden {
            for side in Link.sides {
                let on = snap == Link(target: shape.id, side: side), radius: CGFloat = on ? 7 : 3.5
                let point = viewPoint(shape.anchor(side, unit: state.picture.unit))
                let dot = CGRect(x: point.x - radius, y: point.y - radius, width: radius * 2, height: radius * 2)
                context.setFillColor(on ? accent.copy(alpha: 0.35)! : .white)
                context.fillEllipse(in: dot)
                context.setStrokeColor(accent)
                context.setLineWidth(on ? 2 : 1.2)
                context.strokeEllipse(in: dot)
            }
        }
    }

    private func drawSelection(_ state: EditState, _ context: CGContext) {
        context.saveGState()
        defer { context.restoreGState() }
        var group = CGRect.null
        context.setLineWidth(1)
        context.setStrokeColor(NSColor.controlAccentColor.withAlphaComponent(0.62).cgColor)
        let rotating: Bool
        if case .rotate = drag { rotating = true } else { rotating = false }
        let units = model.selectedUnits
        for unit in units where unit.count > 1 {
            // One frame for a group. It is the dashed one below when nothing else is selected.
            let rect = unit.reduce(CGRect.null) { $0.union(viewRect($1.pictureBounds(unit: state.picture.unit))) }.insetBy(dx: -3, dy: -3)
            if units.count > 1 && !rotating { context.stroke(rect) }
            group = group.union(rect)
        }
        for item in units.lazy.filter({ $0.count == 1 }).joined() {
            let rect = viewRect(item.bounds(unit: state.picture.unit)).insetBy(dx: -3, dy: -3)
            let turn = item.transform(in: rect)
            context.saveGState()
            context.concatenate(turn)
            context.stroke(rect)
            context.restoreGState()
            group = group.union(rect.applying(turn))
        }
        guard !group.isNull else { return }
        context.setStrokeColor(NSColor.controlAccentColor.cgColor)
        context.setLineDash(phase: 0, lengths: [5, 4])
        if case .rotate(let rotation) = drag {
            group = .null
            for mark in rotation.originals.values where model.selectedIDs.contains(mark.id) {
                group = group.union(viewRect(mark.pictureBounds(unit: state.picture.unit)))
            }
            let scale = viewport?.scale ?? 1
            context.translateBy(x: rotation.shift.width * scale, y: rotation.shift.height * scale)
            context.concatenate(CGAffineTransform(rotating: rotation.delta, around: rotation.handle.pivot))
            group = group.insetBy(dx: -3, dy: -3)
        }
        context.stroke(group.insetBy(dx: -5, dy: -5))
    }

    private func drawHandles(_ annotation: Annotation, unit: CGFloat, _ context: CGContext) {
        let accent = NSColor.controlAccentColor.cgColor
        // A frame on top of a rectangle's own stroke would hide its color.
        if !annotation.kind.isLine && annotation.kind != .rectangle {
            let grow = annotation.kind.isFreehand ? annotation.size * unit / 2 : 0
            context.setStrokeColor(accent)
            context.setLineWidth(1)
            let rect = viewRect(annotation.bounds(unit: unit).insetBy(dx: -grow, dy: -grow))
            context.saveGState()
            context.concatenate(annotation.transform(in: rect))
            context.stroke(rect)
            context.restoreGState()
        }
        for point in annotation.handles(unit: unit).map(viewPoint) {
            let dot = CGRect(x: point.x - 4.5, y: point.y - 4.5, width: 9, height: 9)
            context.saveGState()
            context.setShadow(offset: .zero, blur: 2, color: CGColor(gray: 0, alpha: 0.35))
            context.setFillColor(.white)
            context.fillEllipse(in: dot)
            context.restoreGState()
            context.setStrokeColor(accent)
            context.setLineWidth(1.5)
            context.strokeEllipse(in: dot)
        }
    }

    private func drawCrop(_ rect: CGRect, over area: CGRect, _ context: CGContext) {
        context.setFillColor(gray: 0, alpha: 0.55)
        context.addRect(area)
        context.addRect(rect)
        context.fillPath(using: .evenOdd)
        context.setStrokeColor(gray: 1, alpha: 0.35)
        context.setLineWidth(1)
        for third in [1.0 / 3, 2.0 / 3] {
            let x = rect.minX + rect.width * third, y = rect.minY + rect.height * third
            context.strokeLineSegments(between: [CGPoint(x: x, y: rect.minY), CGPoint(x: x, y: rect.maxY),
                                                 CGPoint(x: rect.minX, y: y), CGPoint(x: rect.maxX, y: y)])
        }
        // Dark edges keep the white marks visible on a white picture.
        context.setShadow(offset: .zero, blur: 3, color: CGColor(gray: 0, alpha: 0.7))
        context.setStrokeColor(.white)
        context.stroke(rect)
        // Corner brackets and side bars, as in Preview and Photos.
        context.setLineWidth(3.5)
        context.setLineCap(.round)
        let arm = min(16, rect.width / 3, rect.height / 3)
        for (i, at) in boxHandles.enumerated() {
            let p = rect.at(at)
            let x = arm * (at.x == 0 ? 1 : -1), y = arm * (at.y == 0 ? 1 : -1)
            switch i {
            case 1, 5: context.addLines(between: [CGPoint(x: p.x - arm / 2, y: p.y), CGPoint(x: p.x + arm / 2, y: p.y)])
            case 3, 7: context.addLines(between: [CGPoint(x: p.x, y: p.y - arm / 2), CGPoint(x: p.x, y: p.y + arm / 2)])
            default: context.addLines(between: [CGPoint(x: p.x + x, y: p.y), p, CGPoint(x: p.x, y: p.y + y)])
            }
        }
        context.strokePath()
    }
}
