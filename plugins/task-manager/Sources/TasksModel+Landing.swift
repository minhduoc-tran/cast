import SwiftUI

extension TasksModel {
    /// A drop on `place`, done by `work`. What was let go stands in the room that was open for it at once, so nothing
    /// around it moves; the room it leaves where it came from then closes.
    func land(_ ids: [String], on place: DropPlace, _ work: () -> Void) {
        let moved = Set(ids), revision = db.revision
        let old = mode == .gantt ? [] : db.stages.map { (stage: $0.id, lane: roots($0.id).map(\.id)) }
        let heights = Dictionary(uniqueKeysWithValues: ids.map { ($0, rowHeight($0)) })
        let gap = dragging.place == place && order == .manual ? dragging.height : 0
        Dragging.still {
            dragging.end()
            work()
            dragging.holes = db.revision == revision ? [place: gap] : holes(moved, place, old, heights, gap)
        }
        dragging.closeHoles()
    }

    private func holes(_ moved: Set<String>, _ place: DropPlace, _ old: [(stage: String, lane: [String])],
                       _ heights: [String: CGFloat], _ gap: CGFloat) -> [DropPlace: CGFloat] {
        var holes = [DropPlace: CGFloat](), target: (stage: String, before: String)?, first: String?
        if case .stage(let stage, let before) = place {
            target = (stage, before)
            first = roots(stage).first { moved.contains($0.id) }?.id
            // It is not a row of its own there: the room was for nothing.
            if first == nil { holes[place] = gap }
        }
        for (stage, lane) in old {
            let now = Set(roots(stage).map(\.id)), isTarget = stage == target?.stage
            for (index, id) in lane.enumerated() where moved.contains(id) && (isTarget ? first != nil : !now.contains(id)) {
                var next = lane[index...].first { !moved.contains($0) } ?? ""
                // What landed right below where it was now stands between that and the next row.
                if isTarget, let target, let first {
                    let at = lane.firstIndex(of: target.before) ?? lane.count
                    if index < at, lane[index..<at].allSatisfy(moved.contains) { next = first }
                }
                holes[.stage(stage, before: next), default: 0] += heights[id] ?? 0
            }
        }
        return holes
    }

    /// How high a task is where it stands, with the subtasks that go along in the list.
    func rowHeight(_ id: String) -> CGFloat {
        guard mode == .list else { return dragging.heights[id] ?? 60 }
        return roots.first { $0.id == id }.map { 32 * CGFloat(tree([$0]).count) } ?? 32
    }
}
