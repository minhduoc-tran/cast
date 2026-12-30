import AppKit

/// An opaque sRGB color.
struct Ink: Equatable, Codable {
    var r, g, b: CGFloat

    init(_ hex: UInt32) {
        r = CGFloat(hex >> 16 & 0xff) / 255
        g = CGFloat(hex >> 8 & 0xff) / 255
        b = CGFloat(hex & 0xff) / 255
    }

    init?(_ color: CGColor) {
        guard let c = color.converted(to: CGColorSpace(name: CGColorSpace.sRGB)!, intent: .defaultIntent, options: nil)?.components,
              c.count >= 3 else { return nil }
        (r, g, b) = (c[0], c[1], c[2])
    }

    var cgColor: CGColor { CGColor(srgbRed: r, green: g, blue: b, alpha: 1) }
    /// Black or white, whichever reads better on this color.
    var contrast: Ink { 0.299 * r + 0.587 * g + 0.114 * b > 0.66 ? Ink(0x111111) : Ink(0xffffff) }

    static let presets = [0xff3b30, 0xff9500, 0xffcc00, 0x34c759, 0x007aff, 0xaf52de, 0xffffff, 0x111111].map(Ink.init)
}

enum Kind: String, CaseIterable {
    case rectangle, diamond, ellipse, line, arrow, pen, highlighter, text, number, pixelate, spotlight

    /// The five sizes in the style bar: a stroke width, a font size or a diameter.
    var sizes: [CGFloat] {
        switch self {
        case .highlighter: return [14, 20, 28, 40, 56]
        case .text: return [18, 26, 36, 52, 76]
        case .number: return [28, 36, 48, 64, 84]
        default: return [2, 4, 6, 10, 16]
        }
    }
    var isFreehand: Bool { self == .pen || self == .highlighter }
    var isLine: Bool { self == .line || self == .arrow }
    var isShape: Bool { self == .rectangle || self == .diamond || self == .ellipse }
    var canFill: Bool { isShape || self == .text }
    var canRound: Bool { self == .rectangle || self == .diamond }
    var canDash: Bool { isShape || isLine }
    var canSketch: Bool { canDash || self == .text }
    var hasStyle: Bool { self != .pixelate && self != .spotlight }
}

enum Dash: String, CaseIterable {
    case solid, dashed, dotted

    func pattern(width: CGFloat) -> [CGFloat] {
        switch self {
        case .solid: return []
        case .dashed: return [width * 3, width * 2.6]
        case .dotted: return [0.01, width * 2.2]
        }
    }
}

/// Something drawn on the picture. Points are picture pixels from its top left corner, before cropping.
struct Annotation: Identifiable, Equatable {
    var id = UUID()
    var kind: Kind
    /// Two opposite corners, the two ends of a line, a freehand path, the corner of a text or the center of a number.
    var points: [CGPoint]
    var ink: Ink
    /// In units of the picture, so the same size looks alike on a small and on a Retina screenshot.
    var size: CGFloat
    /// Clockwise radians around the center of the unrotated bounds.
    var angle: CGFloat = 0
    var fill = Fill.none
    var sloppiness = Sloppiness.exact
    var dash = Dash.solid
    /// Round instead of sharp corners.
    var round = false
    var opacity: CGFloat = 1
    /// How far the middle of a line is pulled aside.
    var bend: CGPoint?
    var text = ""
    var number = 0
    /// What the two ends of a line are tied to.
    var links: [Link?] = [nil, nil]
    /// The groups it is in, the innermost first.
    var groups: [UUID] = []
    /// Cropped away. Kept, because a wider crop brings it back.
    var hidden = false

    var filled: Bool { fill != .none }
    /// Drawn as if by hand.
    var sketch: Bool { sloppiness != .exact }
    /// The closest of the five sizes.
    var level: Int { kind.sizes.enumerated().min { abs($0.element - size) < abs($1.element - size) }!.offset }

    func bounds(unit: CGFloat) -> CGRect {
        switch kind {
        case .text:
            return CGRect(origin: points[0], size: textSize(unit: unit))
        case .number:
            let side = size * unit
            return CGRect(x: points[0].x - side / 2, y: points[0].y - side / 2, width: side, height: side)
        default:
            guard let first = points.first else { return .zero }
            var x0 = first.x, x1 = first.x, y0 = first.y, y1 = first.y
            func include(_ p: CGPoint) {
                x0 = min(x0, p.x); x1 = max(x1, p.x)
                y0 = min(y0, p.y); y1 = max(y1, p.y)
            }
            for point in points.dropFirst() { include(point) }
            if bend != nil { include(middle) }
            return CGRect(x: x0, y: y0, width: x1 - x0, height: y1 - y0)
        }
    }

    /// All that its strokes may touch, generously.
    func reach(unit: CGFloat) -> CGRect {
        var box = bounds(unit: unit)
        if bend != nil { box = box.union(CGRect(origin: control, size: .zero)) }
        let slack = max(box.width, box.height) * 0.06 + (size * 5 + 16) * unit
        return box.insetBy(dx: -slack, dy: -slack)
    }

    // MARK: Text

    func textFont(unit: CGFloat) -> NSFont {
        // A hand-written font of macOS that has every Vietnamese letter.
        (sketch ? NSFont(name: "ChalkboardSE-Bold", size: size * unit) : nil) ?? .systemFont(ofSize: size * unit, weight: .semibold)
    }
    /// Room around a text that has a background.
    func textInset(unit: CGFloat) -> CGSize {
        filled ? CGSize(width: size * unit * 0.4, height: size * unit * 0.2) : .zero
    }
    func attributedText(unit: CGFloat) -> NSAttributedString {
        NSAttributedString(string: text, attributes: [
            .font: textFont(unit: unit),
            .foregroundColor: NSColor(cgColor: (filled ? ink.contrast : ink).cgColor)!,
        ])
    }
    private func textSize(unit: CGFloat) -> CGSize {
        let size = attributedText(unit: unit).size(), inset = textInset(unit: unit)
        return CGSize(width: ceil(size.width) + inset.width * 2, height: ceil(size.height) + inset.height * 2)
    }

    // MARK: Shape

    /// Where a line passes halfway.
    var middle: CGPoint {
        let half = points[0].toward(points[1], 0.5)
        return CGPoint(x: half.x + (bend?.x ?? 0), y: half.y + (bend?.y ?? 0))
    }
    /// What bends a curve so that it passes through `middle`.
    var control: CGPoint {
        let half = points[0].toward(points[1], 0.5)
        return CGPoint(x: half.x + (bend?.x ?? 0) * 2, y: half.y + (bend?.y ?? 0) * 2)
    }
    /// The solid arrow that widens toward its head. Others are a line with two strokes for a head.
    var isSolidArrow: Bool { kind == .arrow && !sketch && dash == .solid && bend == nil }

    /// The two strokes of an arrow head.
    func arrowHead(unit: CGFloat) -> [CGPoint] {
        let tip = points[1], from = bend == nil ? points[0] : control
        let angle = atan2(tip.y - from.y, tip.x - from.x), whole = hypot(tip.x - points[0].x, tip.y - points[0].y)
        let length = min((8 + size * 2.6) * unit, whole / 2)
        return [-1, 1].map { side in
            let a = angle + .pi + side * 0.42
            return CGPoint(x: tip.x + cos(a) * length, y: tip.y + sin(a) * length)
        }
    }

    var corners: [CGPoint] {
        let box = bounds(unit: 1)
        return kind == .diamond ? Link.sides.map { box.at(boxHandles[$0]) } : [0, 2, 4, 6].map { box.at(boxHandles[$0]) }
    }

    /// How far from a corner its rounding starts.
    func rounding(unit: CGFloat) -> CGFloat {
        guard round && kind.canRound else { return 0 }
        let box = bounds(unit: unit)
        let side = kind == .diamond ? hypot(box.width, box.height) / 2 : min(box.width, box.height)
        return min(side / 4, (kind == .diamond ? 20 : 32) * unit)
    }
    /// How far rounding takes the tips of a diamond back, for the lines tied to them.
    func tipInset(unit: CGFloat) -> CGSize {
        let box = bounds(unit: unit), edge = hypot(box.width, box.height)
        guard kind == .diamond, edge > 0 else { return .zero }
        let part = rounding(unit: unit) / edge / 2
        return CGSize(width: box.width * part, height: box.height * part)
    }

    /// The outline to stroke, or to fill for an arrow.
    func path(unit: CGFloat) -> CGPath {
        let path = CGMutablePath()
        switch kind {
        case .ellipse: path.addEllipse(in: bounds(unit: unit))
        case .diamond:
            path.addRounded(corners, cut: rounding(unit: unit))
        case .arrow where isSolidArrow: addArrow(to: path, width: size * unit)
        case .line, .arrow:
            path.move(to: points[0])
            if bend == nil { path.addLine(to: points[1]) } else { path.addQuadCurve(to: points[1], control: control) }
            if kind == .arrow {
                let head = arrowHead(unit: unit)
                path.addLines(between: [head[0], points[1], head[1]])
            }
        case .pen, .highlighter:
            path.move(to: points[0])
            // Curves through the middles of the segments hide the corners of the mouse samples.
            for (a, b) in zip(points, points.dropFirst()) {
                path.addQuadCurve(to: CGPoint(x: (a.x + b.x) / 2, y: (a.y + b.y) / 2), control: a)
            }
            path.addLine(to: points.last!)
        default:
            let rect = bounds(unit: unit)
            let corner = rounding(unit: unit)
            path.addRoundedRect(in: rect, cornerWidth: corner, cornerHeight: corner)
        }
        return path
    }

    /// A shaft that widens toward its head.
    private func addArrow(to path: CGMutablePath, width: CGFloat) {
        let (from, to) = (points[0], points[1])
        let length = hypot(to.x - from.x, to.y - from.y)
        guard length > 0 else { return }
        let head = min(width * 4.2, length)
        let place = CGAffineTransform(translationX: from.x, y: from.y).rotated(by: atan2(to.y - from.y, to.x - from.x))
        let shaft = length - head * 0.82
        path.addLines(between: [
            CGPoint(x: 0, y: -width * 0.25), CGPoint(x: shaft, y: -width * 0.6), CGPoint(x: length - head, y: -head * 0.46),
            CGPoint(x: length, y: 0),
            CGPoint(x: length - head, y: head * 0.46), CGPoint(x: shaft, y: width * 0.6), CGPoint(x: 0, y: width * 0.25),
        ], transform: place)
        path.closeSubpath()
    }

    /// With `loose`, hollow shapes have a draggable interior, bounded by their actual outline.
    func contains(_ point: CGPoint, unit: CGFloat, slop: CGFloat, loose: Bool) -> Bool {
        let box = bounds(unit: unit)
        let point = angle == 0 ? point : point.applying(transform(in: box).inverted())
        switch kind {
        case .text, .number, .pixelate, .spotlight:
            return box.insetBy(dx: -slop, dy: -slop).contains(point)
        default: break
        }
        // Reject distant marks before constructing and stroking a CGPath.
        // The control point bounds the entire curve, including an off-centre bend.
        var extent = box
        if bend != nil { extent = extent.union(CGRect(origin: control, size: .zero)) }
        let reach = max(slop, kind == .arrow ? (8 + size * 4.2) * unit : size * unit)
        guard extent.insetBy(dx: -reach, dy: -reach).contains(point) else { return false }
        let outline = path(unit: unit)
        if (isSolidArrow || (kind.isShape && (filled || loose))) && outline.contains(point) { return true }
        let width = max(isSolidArrow ? 0 : size * unit, slop * 2)
        return outline.copy(strokingWithWidth: width, lineCap: .round, lineJoin: .round, miterLimit: 1).contains(point)
    }
}

extension CGMutablePath {
    /// A closed outline whose corners are cut and bridged by a curve.
    func addRounded(_ corners: [CGPoint], cut: CGFloat) {
        guard cut > 0 else {
            addLines(between: corners)
            return closeSubpath()
        }
        for (i, corner) in corners.enumerated() {
            let last = corners[(i + corners.count - 1) % corners.count], next = corners[(i + 1) % corners.count]
            let from = corner.stepped(cut, toward: last)
            if i == 0 { move(to: from) } else { addLine(to: from) }
            addQuadCurve(to: corner.stepped(cut, toward: next), control: corner)
        }
        closeSubpath()
    }
}

extension CGPoint {
    /// A distance along the way to another point.
    func stepped(_ distance: CGFloat, toward p: CGPoint) -> CGPoint {
        let length = hypot(p.x - x, p.y - y)
        return length > 0 ? toward(p, min(distance / length, 1)) : self
    }
}
