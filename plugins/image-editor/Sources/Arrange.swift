import Foundation

enum Layer: Int { case forward, backward, front, back }
enum Align: Int { case left, center, right, top, middle, bottom }

/// Stacking, aligning and mirroring of what is selected.
extension EditState {
    /// The new order, or nil when it would look the same.
    func reordered(_ ids: Set<UUID>, _ layer: Layer, within entered: UUID? = nil) -> [Annotation]? {
        if let entered, annotations.contains(where: { !$0.groups.contains(entered) }) {
            // In an opened group only its own places are dealt out again.
            let places = annotations.indices.filter { annotations[$0].groups.contains(entered) }
            var inside = self, all = annotations
            inside.annotations = places.map { annotations[$0] }
            guard let next = inside.reordered(ids, layer, within: entered) else { return nil }
            for (place, mark) in zip(places, next) { all[place] = mark }
            return all
        }
        let ids = Set(group(ids).map(\.id))
        let chosen = annotations.filter { ids.contains($0.id) }, rest = annotations.filter { !ids.contains($0.id) }
        switch layer {
        case .front: return annotations == rest + chosen ? nil : rest + chosen
        case .back: return annotations == chosen + rest ? nil : chosen + rest
        case .backward:
            // The same as forward, seen from below.
            var flipped = self
            flipped.annotations.reverse()
            return flipped.reordered(ids, .forward, within: entered)?.reversed()
        case .forward:
            // Past the next one that touches it: a step past one elsewhere would show nothing.
            func box(_ mark: Annotation) -> CGRect {
                let grow = mark.kind.isShape || mark.kind.isLine || mark.kind.isFreehand ? max(mark.size * picture.unit / 2, 1) : 1
                return mark.pictureBounds(unit: picture.unit).insetBy(dx: -grow, dy: -grow)
            }
            var below: [CGRect] = []
            for (i, mark) in annotations.enumerated() {
                if ids.contains(mark.id) { below.append(box(mark)); continue }
                guard !mark.hidden, below.contains(where: { $0.intersects(box(mark)) }) else { continue }
                // Over a group as a whole.
                let group = groupID(of: mark, within: entered)
                let end = annotations.lastIndex { mark in group.map(mark.groups.contains) ?? false } ?? i
                let head = annotations[...end]
                return head.filter { !ids.contains($0.id) } + head.filter { ids.contains($0.id) } + annotations[(end + 1)...]
            }
            return nil
        }
    }

    /// A group moves as one. Ties between lines and shapes hold: a tied line only follows.
    mutating func align(_ ids: Set<UUID>, _ align: Align, within entered: UUID? = nil) {
        let units = units(ids, within: entered).filter { !$0.allSatisfy(\.isConnector) }
        let boxes = units.map { $0.reduce(CGRect.null) { $0.union($1.pictureBounds(unit: picture.unit)) } }
        let all = boxes.reduce(CGRect.null) { $0.union($1) }
        guard units.count > 1 else { return }
        for (unit, box) in zip(units, boxes) {
            var delta = CGSize.zero
            switch align {
            case .left: delta.width = all.minX - box.minX
            case .center: delta.width = all.midX - box.midX
            case .right: delta.width = all.maxX - box.maxX
            case .top: delta.height = all.minY - box.minY
            case .middle: delta.height = all.midY - box.midY
            case .bottom: delta.height = all.maxY - box.maxY
            }
            moveGroup(Dictionary(uniqueKeysWithValues: unit.map { ($0.id, $0) }), by: delta)
        }
    }

    /// Mirrors the selection in place. Texts and numbers change places but stay readable.
    mutating func flip(_ ids: Set<UUID>, vertical: Bool) {
        let marks = group(ids), moving = Set(marks.map(\.id)), unit = picture.unit
        let all = marks.reduce(CGRect.null) { $0.union($1.pictureBounds(unit: unit)) }
        guard !all.isNull else { return }
        func map(_ p: CGPoint) -> CGPoint {
            vertical ? CGPoint(x: p.x, y: all.minY + all.maxY - p.y) : CGPoint(x: all.minX + all.maxX - p.x, y: p.y)
        }
        for i in annotations.indices where moving.contains(annotations[i].id) {
            var mark = annotations[i]
            if mark.kind == .text {
                let box = mark.bounds(unit: unit), center = map(box.center)
                mark.points = [CGPoint(x: center.x - box.width / 2, y: center.y - box.height / 2)]
            } else {
                mark.points = mark.points.map(map)
            }
            if mark.kind != .text && mark.kind != .number { mark.angle.negate() }
            mark.bend = mark.bend.map { vertical ? CGPoint(x: $0.x, y: -$0.y) : CGPoint(x: -$0.x, y: $0.y) }
            mark.links = mark.links.map { link in
                guard var link, moving.contains(link.target) else { return link }
                if vertical { link.side = link.side == 1 ? 5 : link.side == 5 ? 1 : link.side }
                else { link.side = link.side == 3 ? 7 : link.side == 7 ? 3 : link.side }
                return link
            }
            annotations[i] = mark
        }
    }
}

extension EditorModel {
    var selectedMarks: [Annotation] { state?.annotations.filter { selectedIDs.contains($0.id) } ?? [] }

    /// Pixelated areas and spotlights always lie below the rest.
    func canMove(_ layer: Layer) -> Bool {
        selectedMarks.contains { $0.kind != .pixelate && $0.kind != .spotlight } && state?.reordered(selectedIDs, layer, within: entered) != nil
    }
    func move(_ layer: Layer) {
        guard let next = state?.reordered(selectedIDs, layer, within: entered) else { return }
        edit { $0.annotations = next }
    }

    var canAlign: Bool { selectedUnits.lazy.filter { !$0.allSatisfy(\.isConnector) }.count > 1 }
    func align(_ align: Align) { edit { $0.align(selectedIDs, align, within: entered) } }

    /// One plain box, text or number looks the same mirrored.
    var canFlip: Bool {
        let marks = selectedMarks
        guard let mark = marks.first else { return false }
        return marks.count > 1 || mark.kind.isLine || mark.kind.isFreehand || (mark.angle != 0 && mark.kind != .text && mark.kind != .number)
    }
    func flip(vertical: Bool) { edit { $0.flip(selectedIDs, vertical: vertical) } }

    func copyStyle() { copiedStyle = selected.flatMap { $0.kind.hasStyle ? $0 : nil } ?? copiedStyle }
    var canPasteStyle: Bool { copiedStyle != nil && selectedMarks.contains { $0.kind.hasStyle } }
    func pasteStyle() {
        guard let source = copiedStyle else { return }
        let ids = selectedIDs
        edit { state in
            for i in state.annotations.indices where ids.contains(state.annotations[i].id) && state.annotations[i].kind.hasStyle {
                let kind = state.annotations[i].kind
                state.annotations[i].ink = source.ink
                // A text is not as small as a line is thin: the same step, not the same number.
                state.annotations[i].size = kind.sizes == source.kind.sizes ? source.size : kind.sizes[source.level]
                state.annotations[i].opacity = source.opacity
                if kind.canFill && source.kind.canFill { state.annotations[i].fill = kind.fill(source.fill) }
                if kind.canSketch && source.kind.canSketch { state.annotations[i].sloppiness = source.sloppiness }
                if kind.canRound && source.kind.canRound { state.annotations[i].round = source.round }
                if kind.canDash && source.kind.canDash { state.annotations[i].dash = source.dash }
            }
        }
    }
}
