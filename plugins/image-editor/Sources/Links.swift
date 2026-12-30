import Foundation

/// Ties an end of a line or arrow to the middle of one side of another annotation.
struct Link: Equatable {
    var target: UUID
    /// 1 top, 3 right, 5 bottom, 7 left: the side handles in `boxHandles`.
    var side: Int

    static let sides = [1, 3, 5, 7]

    func turned(_ turn: Picture.Turn) -> Link {
        switch turn {
        case .right: return Link(target: target, side: (side + 2) % 8)
        case .left: return Link(target: target, side: (side + 6) % 8)
        case .mirror: return Link(target: target, side: side == 3 ? 7 : side == 7 ? 3 : side)
        }
    }
}

extension Annotation {
    var isConnector: Bool { kind.isLine && links.contains { $0 != nil } }
    var canBeLinked: Bool { !kind.isLine && !kind.isFreehand }

    /// The middle of a side, at the outer edge of the stroke.
    func anchor(_ side: Int, unit: CGFloat) -> CGPoint {
        let gap: CGFloat
        switch kind {
        case .rectangle, .diamond, .ellipse: gap = size * unit / 2
        case .text: gap = filled ? 0 : 8 * unit
        default: gap = 0
        }
        let box = bounds(unit: unit)
        let tip = tipInset(unit: unit)
        return box.insetBy(dx: tip.width - gap, dy: tip.height - gap).at(boxHandles[side]).applying(transform(in: box))
    }
}

extension EditState {
    /// Brings linked ends back to their sides, after anything moved. An end whose target is gone stays where it was.
    mutating func followLinks() {
        guard annotations.contains(where: { $0.isConnector }) else { return }
        var targets: [UUID: Int] = [:]
        for i in annotations.indices where annotations[i].canBeLinked { targets[annotations[i].id] = i }
        for i in annotations.indices where annotations[i].kind.isLine {
            for end in 0...1 {
                guard let link = annotations[i].links[end] else { continue }
                if let target = targets[link.target] {
                    let anchor = annotations[target].anchor(link.side, unit: picture.unit)
                    if annotations[i].points[end] != anchor { annotations[i].points[end] = anchor }
                } else {
                    annotations[i].links[end] = nil
                }
            }
        }
    }

    /// The side to link to from `point`: close to its middle, or on the edge anywhere along it.
    func link(near point: CGPoint, excluding otherTarget: UUID? = nil, reach: CGFloat) -> Link? {
        let unit = picture.unit
        var best: (link: Link, distance: CGFloat)?
        // Not both ends on one shape.
        for shape in annotations where shape.canBeLinked && !shape.hidden && shape.id != otherTarget {
            let near = Link.sides.map { side -> (link: Link, distance: CGFloat) in
                let anchor = shape.anchor(side, unit: unit)
                return (Link(target: shape.id, side: side), hypot(anchor.x - point.x, anchor.y - point.y))
            }.min { $0.distance < $1.distance }!
            let box = shape.bounds(unit: unit), rim = reach * 0.4
            let local = point.applying(shape.transform(in: box).inverted())
            let onEdge = box.insetBy(dx: -rim, dy: -rim).contains(local) && !box.insetBy(dx: rim, dy: rim).contains(local)
            if near.distance <= reach || onEdge, near.distance < best?.distance ?? .infinity { best = near }
        }
        return best?.link
    }
}
