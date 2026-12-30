import AppKit

extension CGAffineTransform {
    init(rotating angle: CGFloat, around center: CGPoint) {
        self = CGAffineTransform(translationX: center.x, y: center.y)
            .rotated(by: angle).translatedBy(x: -center.x, y: -center.y)
    }
}

extension Annotation {
    /// Keep paths and pen caches in their original axes. Line endpoints
    /// already live in picture coordinates because they can be attached.
    func transform(in box: CGRect) -> CGAffineTransform {
        angle == 0 ? .identity : CGAffineTransform(rotating: angle, around: box.center)
    }

    func pictureBounds(unit: CGFloat) -> CGRect {
        let box = bounds(unit: unit)
        return angle == 0 ? box : box.applying(transform(in: box))
    }

    func rotated(by radians: CGFloat, around pivot: CGPoint, unit: CGFloat) -> Annotation {
        guard abs(radians) > 1e-10 else { return self }
        let turn = CGAffineTransform(rotating: radians, around: pivot)
        if kind.isLine {
            var copy = self
            copy.points = points.map { $0.applying(turn) }
            copy.bend = bend?.applying(CGAffineTransform(rotationAngle: radians))
            return copy
        }
        let center = bounds(unit: unit).center
        var copy = self
        if hypot(center.x - pivot.x, center.y - pivot.y) > 1e-8 {
            let next = center.applying(turn)
            copy = moved(by: CGSize(width: next.x - center.x, height: next.y - center.y))
        }
        copy.angle = (angle + radians).remainder(dividingBy: 2 * .pi)
        if abs(copy.angle) < 1e-10 { copy.angle = 0 }
        return copy
    }
}

/// Geometry in screen points. Keep the same handle throughout a drag,
/// even when it crosses a window edge or the group changes orientation.
struct RotationHandle {
    let foot, knob, pivot: CGPoint
    let heading: CGFloat

    func moved(by d: CGSize) -> RotationHandle {
        let move = CGAffineTransform(translationX: d.width, y: d.height)
        return RotationHandle(foot: foot.applying(move), knob: knob.applying(move), pivot: pivot.applying(move), heading: heading)
    }

    func turned(by delta: CGFloat) -> RotationHandle {
        let turn = CGAffineTransform(rotating: delta, around: pivot)
        return RotationHandle(foot: foot.applying(turn), knob: knob.applying(turn), pivot: pivot, heading: heading + delta)
    }
}

struct RotationDrag {
    let handle: RotationHandle
    let start: CGPoint
    let originals: [UUID: Annotation]
    var delta: CGFloat = 0
    /// How far the turned drawing had to give way to stay inside, in picture pixels.
    var shift = CGSize.zero

    /// Whether it is held at one of the marked angles.
    var snapped = false

    /// `even` (Shift) turns in steps of 15°. Otherwise it is only drawn to every 45° when close, unless `free` (⌘).
    mutating func turn(to point: CGPoint, even: Bool, free: Bool = false) {
        let pivot = handle.pivot
        guard hypot(point.x - pivot.x, point.y - pivot.y) > 2 else { return }
        let difference = atan2(point.y - pivot.y, point.x - pivot.x) - atan2(start.y - pivot.y, start.x - pivot.x)
        let step = CGFloat.pi / (even ? 12 : 4), heading = handle.heading + difference
        let mark = (heading / step).rounded() * step
        snapped = even || (!free && abs(heading - mark) < 4 * .pi / 180)
        let angle = snapped ? mark - handle.heading : difference
        delta = angle.remainder(dividingBy: 2 * .pi)
    }

    /// Always from the start of the drag, so a drawing pushed in at one angle returns to its place at the next.
    mutating func apply(to state: EditState, around pivot: CGPoint) -> EditState {
        let turned = originals.mapValues { $0.rotated(by: delta, around: pivot, unit: state.picture.unit) }
        shift = state.allowed(.zero, for: Array(turned.values))
        var next = state
        next.moveGroup(turned, by: shift)
        return next
    }
}

extension CanvasView {
    func rotationHandle() -> RotationHandle? {
        if case .rotate(let rotation) = drag {
            let scale = viewport?.scale ?? 1
            return rotation.handle.turned(by: rotation.delta)
                .moved(by: CGSize(width: rotation.shift.width * scale, height: rotation.shift.height * scale))
        }
        guard !model.selectedIDs.isEmpty, let state = model.state, field == nil else { return nil }
        let unit = state.picture.unit
        var box = CGRect.null, angle: CGFloat = 0
        if let mark = model.selected {
            // Dragging an end of a line or an arrow already turns it.
            if mark.kind.isLine { return nil }
            angle = mark.angle
            box = viewRect(mark.bounds(unit: unit))
        } else {
            for mark in state.annotations where model.selectedIDs.contains(mark.id) {
                box = box.union(viewRect(mark.pictureBounds(unit: unit)))
            }
        }
        guard !box.isNull else { return nil }
        let turn = CGAffineTransform(rotating: angle, around: box.center)
        // Prefer the top, falling back to another edge on a tight crop.
        for distance: CGFloat in [30, -30] {
            for side in [1, 5, 3, 7] {
                if distance < 0 && (side == 1 || side == 5 ? box.height : box.width) < 100 { continue }
                let direction = boxHandles[side], base = box.at(direction)
                let foot = base.applying(turn)
                let knob = CGPoint(x: base.x + (2 * direction.x - 1) * distance,
                                   y: base.y + (2 * direction.y - 1) * distance).applying(turn)
                if bounds.insetBy(dx: 11, dy: 11).contains(knob) {
                    return RotationHandle(foot: foot, knob: knob, pivot: box.center, heading: angle)
                }
            }
        }
        return nil
    }

    func drawRotationHandle(in context: CGContext) {
        guard let grip = rotationHandle() else { return }
        context.saveGState()
        defer { context.restoreGState() }
        let accent = NSColor.controlAccentColor.cgColor
        let knob = grip.knob
        context.setLineWidth(1.25)
        context.setStrokeColor(accent)
        context.setLineDash(phase: 0, lengths: [])
        context.strokeLineSegments(between: [grip.foot.toward(knob, 0.18), knob])
        let dot = CGRect(x: knob.x - 10, y: knob.y - 10, width: 20, height: 20)
        context.saveGState()
        context.setShadow(offset: .zero, blur: 3, color: CGColor(gray: 0, alpha: 0.28))
        context.setFillColor(.white)
        context.fillEllipse(in: dot)
        context.restoreGState()
        context.strokeEllipse(in: dot)
        context.setLineCap(.round)
        context.setLineJoin(.round)
        context.setLineWidth(1.5)
        context.addArc(center: knob, radius: 4.6, startAngle: 0, endAngle: 1.68 * .pi, clockwise: false)
        context.strokePath()
        context.addLines(between: [CGPoint(x: knob.x + 3.3, y: knob.y - 6.3),
                                   CGPoint(x: knob.x + 3.3, y: knob.y - 3.4),
                                   CGPoint(x: knob.x + 0.4, y: knob.y - 3.4)])
        context.strokePath()
        if case .rotate(let rotation) = drag {
            let degrees = (Int((grip.heading * 180 / .pi).rounded()) % 360 + 360) % 360
            let text = NSAttributedString(string: "\(degrees)°", attributes: [
                .font: NSFont.monospacedDigitSystemFont(ofSize: 11, weight: .medium), .foregroundColor: NSColor.white,
            ])
            let x = knob.x + 66 > bounds.width ? knob.x - 62 : knob.x + 16
            let origin = CGPoint(x: min(max(x, 4), bounds.width - 50), y: min(max(knob.y - 11, 4), bounds.height - 26))
            let badge = CGRect(origin: origin, size: CGSize(width: 46, height: 22))
            context.setFillColor(rotation.snapped ? accent : CGColor(gray: 0.1, alpha: 0.86))
            context.addPath(CGPath(roundedRect: badge, cornerWidth: 6, cornerHeight: 6, transform: nil))
            context.fillPath()
            text.draw(at: CGPoint(x: badge.midX - text.size().width / 2, y: badge.midY - text.size().height / 2))
        }
    }
}
