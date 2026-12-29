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
        if selectedIDs.contains(id) { selectedIDs.remove(id) } else { selectedIDs.insert(id) }
    }

    func nudgeSelection(by delta: CGSize) {
        if selectedIDs.count <= 1 {
            editSelected(gesture: "nudge") { $0 = $0.moved(by: delta) }
        } else if let state {
            let marks = state.group(selectedIDs)
            let originals = Dictionary(uniqueKeysWithValues: marks.map { ($0.id, $0) })
            edit(gesture: "nudge" + marks.map { $0.id.uuidString }.joined()) { $0.moveGroup(originals, by: delta) }
        }
    }

    func duplicateSelected() {
        guard let state, !selectedIDs.isEmpty else { return }
        let marks = state.group(selectedIDs)
        let copies = Dictionary(uniqueKeysWithValues: marks.map { ($0.id, UUID()) })
        let offset = 16 * state.picture.unit
        let duplicates = marks.compactMap { old -> Annotation? in
            guard let id = copies[old.id] else { return nil }
            var copy = old
            copy.id = id
            copy.points = old.points.map { CGPoint(x: $0.x + offset, y: $0.y + offset) }
            copy.links = old.links.map { link in
                guard let link, let newTarget = copies[link.target] else { return nil }
                return Link(target: newTarget, side: link.side)
            }
            return copy
        }
        edit { $0.annotations.append(contentsOf: duplicates) }
        selectedIDs = Set(copies.values)
    }
}
