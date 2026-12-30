import Foundation

/// Where the eight handles of a box are, clockwise from its top left corner, as fractions of its size.
let boxHandles: [CGPoint] = [
    CGPoint(x: 0, y: 0), CGPoint(x: 0.5, y: 0), CGPoint(x: 1, y: 0), CGPoint(x: 1, y: 0.5),
    CGPoint(x: 1, y: 1), CGPoint(x: 0.5, y: 1), CGPoint(x: 0, y: 1), CGPoint(x: 0, y: 0.5),
]

extension CGRect {
    func at(_ fraction: CGPoint) -> CGPoint { CGPoint(x: minX + width * fraction.x, y: minY + height * fraction.y) }
    var center: CGPoint { CGPoint(x: midX, y: midY) }

    /// This box after dragging one of its handles to `point`, keeping the opposite side in place.
    func resized(handle: Int, to point: CGPoint, ratio: CGFloat? = nil, within limits: CGRect? = nil) -> CGRect {
        let at = boxHandles[handle]
        let limits = limits ?? CGRect(x: -1e6, y: -1e6, width: 2e6, height: 2e6)
        let p = CGPoint(x: min(max(point.x, limits.minX), limits.maxX), y: min(max(point.y, limits.minY), limits.maxY))
        let anchor = CGPoint(x: at.x == 0 ? maxX : minX, y: at.y == 0 ? maxY : minY)
        let right = p.x >= anchor.x, down = p.y >= anchor.y
        var w = abs(p.x - anchor.x), h = abs(p.y - anchor.y)
        let roomX = right ? limits.maxX - anchor.x : anchor.x - limits.minX
        let roomY = down ? limits.maxY - anchor.y : anchor.y - limits.minY
        if at.y == 0.5 {
            h = height
            if let ratio {
                w = min(w, 2 * min(midY - limits.minY, limits.maxY - midY) * ratio)
                h = w / ratio
            }
            return CGRect(x: right ? anchor.x : anchor.x - w, y: midY - h / 2, width: w, height: h)
        }
        if at.x == 0.5 {
            w = width
            if let ratio {
                h = min(h, 2 * min(midX - limits.minX, limits.maxX - midX) / ratio)
                w = h * ratio
            }
            return CGRect(x: midX - w / 2, y: down ? anchor.y : anchor.y - h, width: w, height: h)
        }
        if let ratio {
            w = min(max(w, h * ratio), roomX, roomY * ratio)
            h = w / ratio
        }
        return CGRect(x: right ? anchor.x : anchor.x - w, y: down ? anchor.y : anchor.y - h, width: w, height: h)
    }

    /// The largest box of this shape in the middle of this one.
    func fitting(ratio: CGFloat) -> CGRect {
        let w = min(width, height * ratio), h = w / ratio
        return CGRect(x: midX - w / 2, y: midY - h / 2, width: w, height: h)
    }
}

extension Annotation {
    func handles(unit: CGFloat) -> [CGPoint] {
        if kind.isFreehand { return [] }
        if kind.isLine { return points + [middle] }
        let box = bounds(unit: unit)
        // Texts and numbers keep their shape: one corner is enough.
        let turn = transform(in: box)
        let handles = kind == .text || kind == .number ? [boxHandles[4]] : boxHandles
        return handles.map { box.at($0).applying(turn) }
    }

    func moved(by delta: CGSize) -> Annotation {
        var copy = self
        // Grabbing the shaft of a connector bends it by the drag delta. Only
        // an explicit endpoint drag can detach it, even if it wasn't selected.
        if isConnector {
            let offset = CGPoint(x: (bend?.x ?? 0) + delta.width, y: (bend?.y ?? 0) + delta.height)
            copy.bend = offset == .zero ? nil : offset
        } else {
            copy.points = points.map { CGPoint(x: $0.x + delta.width, y: $0.y + delta.height) }
        }
        return copy
    }

    /// Shift (`even`) keeps boxes square and lines at multiples of 45 degrees.
    func resized(handle: Int, to point: CGPoint, even: Bool, unit: CGFloat, within limits: CGRect? = nil) -> Annotation {
        if angle != 0 {
            // Resize along local axes. The new center moves in those same
            // axes, so turn it back too to keep the opposite handle fixed.
            let box = bounds(unit: unit), turn = transform(in: box)
            var local = self
            local.angle = 0
            let result = local.resized(handle: handle, to: point.applying(turn.inverted()), even: even, unit: unit)
            return result.rotated(by: angle, around: box.center, unit: unit)
        }
        var copy = self
        if kind.isLine && handle == 2 {
            let half = points[0].toward(points[1], 0.5), bend = CGPoint(x: point.x - half.x, y: point.y - half.y)
            // Close to straight is straight.
            copy.bend = hypot(bend.x, bend.y) < 5 * unit ? nil : bend
        } else if kind.isLine {
            copy.points[handle] = even ? snapped(point, around: points[1 - handle]) : point
        } else if kind == .text || kind == .number {
            let box = bounds(unit: unit)
            let old = hypot(box.width, box.height)
            // Along the diagonal, from the corner that stays or from the middle of a number.
            let origin = kind == .text ? box.origin : box.center
            let along = ((point.x - origin.x) * box.width + (point.y - origin.y) * box.height) / max(old, 1)
            let scale = along / (kind == .text ? old : old / 2)
            copy.size = min(max(size * scale, 10), 400)
        } else {
            let old = bounds(unit: unit)
            let box = old.resized(handle: handle, to: point, ratio: even ? 1 : nil, within: limits?.union(old))
            copy.points = [box.origin, CGPoint(x: box.maxX, y: box.maxY)]
        }
        return copy
    }
}

func snapped(_ point: CGPoint, around center: CGPoint) -> CGPoint {
    let length = hypot(point.x - center.x, point.y - center.y)
    let step = CGFloat.pi / 4
    let angle = (atan2(point.y - center.y, point.x - center.x) / step).rounded() * step
    return CGPoint(x: center.x + cos(angle) * length, y: center.y + sin(angle) * length)
}
