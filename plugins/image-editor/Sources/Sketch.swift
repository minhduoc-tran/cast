import CoreGraphics
import Foundation

/// Hand-drawn outlines. The way a line wobbles follows rough.js (MIT, © Preet Shihn), which Excalidraw draws with.
/// Everything here is in units of the picture, so a wobble looks alike on small and large pictures.
struct Sketch {
    let path = CGMutablePath()
    /// Lines drawn twice look like a pen; dashes would only blur.
    let twice: Bool
    /// Scales the wobble.
    let gain: CGFloat
    private var random: UInt64

    /// The same annotation always wobbles the same way, also while it is moved and in the saved file.
    init(seed: UUID, twice: Bool, gain: CGFloat = 1) {
        let b = seed.uuid
        random = [b.0, b.1, b.2, b.3, b.4, b.5, b.6, b.7].reduce(0) { $0 << 8 | UInt64($1) } | 1
        self.twice = twice
        self.gain = gain
    }

    private mutating func next() -> CGFloat {
        random ^= random << 13
        random ^= random >> 7
        random ^= random << 17
        return CGFloat(random % 100_000) / 100_000
    }
    private mutating func jitter(_ reach: CGFloat) -> CGFloat { (next() * 2 - 1) * reach }
    private mutating func near(_ p: CGPoint, _ reach: CGFloat) -> CGPoint { CGPoint(x: p.x + jitter(reach), y: p.y + jitter(reach)) }

    mutating func line(_ a: CGPoint, _ b: CGPoint) {
        let length = hypot(b.x - a.x, b.y - a.y)
        // Long lines get steadier, short ones wobble less in total.
        let gain = (length < 200 ? 1 : length > 500 ? 0.4 : 1.233334 - 0.0016668 * length) * gain
        let offset = min(2 * gain, length / 10)
        for pass in 0..<(twice ? 2 : 1) {
            let reach = pass == 0 ? offset : offset / 2, turn = 0.2 + next() * 0.2
            let bow = CGPoint(x: jitter((b.y - a.y) / 100 * gain), y: jitter((a.x - b.x) / 100 * gain))
            func along(_ t: CGFloat) -> CGPoint { CGPoint(x: a.x + (b.x - a.x) * t + bow.x, y: a.y + (b.y - a.y) * t + bow.y) }
            path.move(to: near(a, reach))
            path.addCurve(to: near(b, reach), control1: near(along(turn), reach), control2: near(along(turn * 2), reach))
        }
    }

    mutating func polygon(_ points: [CGPoint]) {
        for (a, b) in zip(points, points.dropFirst() + points.prefix(1)) { line(a, b) }
    }

    /// Each round is one stroke through all corners, so that dashes run on around them.
    mutating func rounded(_ points: [CGPoint], cut: CGFloat) {
        guard cut > 0 else { return polygon(points) }
        for pass in 0..<(twice ? 2 : 1) {
            let reach = min((pass == 0 ? 1.4 : 0.8) * gain, cut / 3)
            var start = CGPoint.zero, last = CGPoint.zero
            for i in 0...points.count {
                let corner = points[i % points.count]
                let before = points[(i + points.count - 1) % points.count], after = points[(i + 1) % points.count]
                let from = i == points.count ? start : near(corner.stepped(cut, toward: before), reach)
                if i == 0 {
                    start = from
                    path.move(to: from)
                } else {
                    let bow = CGPoint(x: jitter((from.y - last.y) / 100 * gain), y: jitter((last.x - from.x) / 100 * gain))
                    let middle = near(last.toward(from, 0.4 + next() * 0.2), reach)
                    path.addQuadCurve(to: from, control: CGPoint(x: middle.x + bow.x, y: middle.y + bow.y))
                }
                guard i < points.count else { break }
                last = near(corner.stepped(cut, toward: after), reach)
                path.addQuadCurve(to: last, control: near(corner, reach))
            }
        }
    }

    mutating func curve(_ a: CGPoint, _ control: CGPoint, _ b: CGPoint) {
        for pass in 0..<(twice ? 2 : 1) {
            let reach = (pass == 0 ? 1.2 : 0.7) * gain
            path.move(to: near(a, reach))
            path.addQuadCurve(to: near(b, reach), control: near(control, reach * 2.5))
        }
    }

    mutating func ellipse(in box: CGRect) {
        for _ in 0..<(twice ? 2 : 1) {
            // Each round starts elsewhere, is a little off in size and closes past its start.
            let rx = box.width / 2 * (1 + jitter(0.025 * gain)), ry = box.height / 2 * (1 + jitter(0.025 * gain))
            let steps = 10, start = next() * 2 * .pi, reach = min(1.4 * gain, min(rx, ry) / 12)
            var points: [CGPoint] = []
            for i in 0...(steps + (twice ? 1 : 0)) {
                let angle = start + CGFloat(i) * 2 * .pi / CGFloat(steps)
                points.append(near(CGPoint(x: box.midX + rx * cos(angle), y: box.midY + ry * sin(angle)), reach))
            }
            if !twice { points[steps] = points[0] }
            path.move(to: points[0])
            for i in 1..<points.count {
                // Catmull-Rom through the points.
                let p0 = points[max(i - 2, 0)], p1 = points[i - 1], p2 = points[i], p3 = points[min(i + 1, points.count - 1)]
                path.addCurve(to: p2, control1: CGPoint(x: p1.x + (p2.x - p0.x) / 6, y: p1.y + (p2.y - p0.y) / 6),
                              control2: CGPoint(x: p2.x - (p3.x - p1.x) / 6, y: p2.y - (p3.y - p1.y) / 6))
            }
        }
    }

    /// Slanted lines across a box, to be clipped to a shape.
    mutating func hatch(_ box: CGRect, gap: CGFloat, crossed: Bool) {
        let gap = max(gap, 1), slope: CGFloat = 0.87 // 41 degrees, as in rough.js
        var x = box.minX - box.height / slope
        while x < box.maxX {
            let end = x + (box.height + 2) / slope
            line(CGPoint(x: x, y: box.maxY + 1), CGPoint(x: end, y: box.minY - 1))
            if crossed { line(CGPoint(x: x, y: box.minY - 1), CGPoint(x: end, y: box.maxY + 1)) }
            x += gap * 1.32
        }
    }
}

/// A pen stroke that is thinner where the hand was quick, like Excalidraw's.
func penStroke(_ samples: [CGPoint], width: CGFloat) -> CGPath {
    let path = CGMutablePath()
    // Each point follows the hand with a little delay, which takes the shake out.
    var points = [samples[0]]
    for p in samples.dropFirst() { points.append(points.last!.toward(p, 0.6)) }
    if let end = samples.last, end != points.last { points.append(end) }
    var pressure: CGFloat = 0.5, radii: [CGFloat] = [width / 2]
    for (a, b) in zip(points, points.dropFirst()) {
        let speed = min(1, hypot(b.x - a.x, b.y - a.y) / (width * 3))
        pressure += (1 - speed - pressure) * 0.25
        radii.append(width * (0.28 + 0.36 * pressure))
    }
    // Both ends run out, unless it is only a dot.
    if points.count > 6 {
        for i in 0..<3 {
            let part = 0.45 + 0.18 * CGFloat(i)
            radii[i] *= part
            radii[radii.count - 1 - i] *= part
        }
    }
    func dot(_ p: CGPoint, _ r: CGFloat) { path.addEllipse(in: CGRect(x: p.x - r, y: p.y - r, width: r * 2, height: r * 2)) }
    /// Between two dots. Always the same way round as a dot, or crossings would come out empty.
    func bridge(_ a: CGPoint, _ ra: CGFloat, _ b: CGPoint, _ rb: CGFloat) {
        let length = hypot(b.x - a.x, b.y - a.y)
        guard length > 0.01 else { return }
        let n = CGPoint(x: -(b.y - a.y) / length, y: (b.x - a.x) / length)
        path.move(to: CGPoint(x: a.x - n.x * ra, y: a.y - n.y * ra))
        path.addLine(to: CGPoint(x: b.x - n.x * rb, y: b.y - n.y * rb))
        path.addLine(to: CGPoint(x: b.x + n.x * rb, y: b.y + n.y * rb))
        path.addLine(to: CGPoint(x: a.x + n.x * ra, y: a.y + n.y * ra))
        path.closeSubpath()
    }
    var last = points[0], lastRadius = radii[0]
    dot(last, lastRadius)
    func go(to p: CGPoint, _ r: CGFloat) {
        bridge(last, lastRadius, p, r)
        dot(p, r)
        (last, lastRadius) = (p, r)
    }
    // Curves through the middles of the segments, in short steps.
    for i in points.indices.dropFirst().dropLast() {
        let from = last, r0 = lastRadius, end = points[i].toward(points[i + 1], 0.5), r1 = (radii[i] + radii[i + 1]) / 2
        let steps = max(1, min(12, Int(hypot(end.x - from.x, end.y - from.y) / max(width * 0.35, 1))))
        for step in 1...steps {
            let t = CGFloat(step) / CGFloat(steps)
            go(to: from.toward(points[i], t).toward(points[i].toward(end, t), t), r0 + (r1 - r0) * t)
        }
    }
    if points.count > 1 { go(to: points.last!, radii.last!) }
    return path
}

extension CGPoint {
    func toward(_ p: CGPoint, _ part: CGFloat) -> CGPoint { CGPoint(x: x + (p.x - x) * part, y: y + (p.y - y) * part) }
}
