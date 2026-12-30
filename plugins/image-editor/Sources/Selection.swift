import Foundation

extension EditState {
    func enclosed(by rect: CGRect) -> Set<UUID> {
        var ids = Set<UUID>()
        for item in annotations where !item.hidden {
            let box = item.pictureBounds(unit: picture.unit)
            // A horizontal or vertical line has a zero-sized dimension.
            if box.minX >= rect.minX && box.maxX <= rect.maxX && box.minY >= rect.minY && box.maxY <= rect.maxY {
                ids.insert(item.id)
            }
        }
        return ids
    }

    /// Connections internal to a selection travel with it, even when only the
    /// two shapes were Shift-clicked. Keep the original stacking order.
    func group(_ ids: Set<UUID>) -> [Annotation] {
        annotations.filter { item in
            ids.contains(item.id) || (!item.hidden && item.isConnector &&
                item.links.allSatisfy { link in link.map { ids.contains($0.target) } ?? false })
        }
    }

    /// Always start from mouse-down positions. followLinks() then restores
    /// attached ends, leaving any external target where it was.
    mutating func moveGroup(_ originals: [UUID: Annotation], by delta: CGSize) {
        for i in annotations.indices {
            guard var mark = originals[annotations[i].id] else { continue }
            mark.points = mark.points.map { CGPoint(x: $0.x + delta.width, y: $0.y + delta.height) }
            annotations[i] = mark
        }
    }
}

extension EditorModel {
    func toggleSelection(_ id: UUID) {
        guard let state, let mark = state.annotations.first(where: { $0.id == id }) else { return }
        let unit = state.unit(of: mark, within: entered)
        if selectedIDs.contains(id) { selectedIDs.subtract(unit) } else { selectedIDs.formUnion(unit) }
    }

    func nudgeSelection(by delta: CGSize) {
        if selectedIDs.count <= 1 {
            guard let state, let selected else { return }
            let next = state.moved(selected, by: delta)
            if next != selected { editSelected(gesture: "nudge") { $0 = next } }
        } else if let state {
            let marks = state.group(selectedIDs)
            let originals = Dictionary(uniqueKeysWithValues: marks.map { ($0.id, $0) })
            let delta = state.allowed(delta, for: marks)
            guard delta != .zero else { return }
            edit(gesture: "nudge" + marks.map { $0.id.uuidString }.joined()) { $0.moveGroup(originals, by: delta) }
        }
    }

    func duplicateSelected() {
        guard let state, !selectedIDs.isEmpty else { return }
        let marks = state.group(selectedIDs)
        let copies = Dictionary(uniqueKeysWithValues: marks.map { ($0.id, UUID()) })
        let step = 16 * state.picture.unit
        // Down and to the right, or back from an edge: not exactly over the original.
        var offset = state.allowed(CGSize(width: step, height: step), for: marks)
        let back = state.allowed(CGSize(width: -step, height: -step), for: marks)
        if offset.width < step / 2 { offset.width = back.width }
        if offset.height < step / 2 { offset.height = back.height }
        // Copies of a group are a group of their own, but stay in the opened one.
        var groups: [UUID: UUID] = [:]
        for mark in marks {
            let level = entered.flatMap { mark.groups.firstIndex(of: $0) } ?? mark.groups.count
            for group in mark.groups[..<level] where groups[group] == nil { groups[group] = UUID() }
        }
        let duplicates = marks.compactMap { old -> Annotation? in
            guard let id = copies[old.id] else { return nil }
            var copy = old
            copy.id = id
            copy.groups = old.groups.map { groups[$0] ?? $0 }
            copy.points = old.points.map { CGPoint(x: $0.x + offset.width, y: $0.y + offset.height) }
            copy.links = old.links.map { link in
                guard let link, let newTarget = copies[link.target] else { return nil }
                return Link(target: newTarget, side: link.side)
            }
            return copy
        }
        let top = entered.flatMap { group in state.annotations.lastIndex { $0.groups.contains(group) } } ?? state.annotations.count - 1
        edit { $0.annotations.insert(contentsOf: duplicates, at: top + 1) }
        selectedIDs = Set(copies.values)
    }
}
