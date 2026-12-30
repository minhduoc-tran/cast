import Foundation

/// Drawings grouped with ⌘G act as one. Groups may hold groups. `within` is the group opened by a double click:
/// inside it, its members are single again.
extension EditState {
    /// The group a drawing stands for, nil when it stands for itself.
    func groupID(of mark: Annotation, within entered: UUID?) -> UUID? {
        if let entered, let level = mark.groups.firstIndex(of: entered) { return level > 0 ? mark.groups[level - 1] : nil }
        return mark.groups.last
    }

    /// What a click on a drawing takes.
    func unit(of mark: Annotation, within entered: UUID?) -> Set<UUID> {
        guard let group = groupID(of: mark, within: entered) else { return [mark.id] }
        return Set(annotations.lazy.filter { !$0.hidden && $0.groups.contains(group) }.map(\.id))
    }

    /// The separate things in a selection, lowest first.
    func units(_ ids: Set<UUID>, within entered: UUID?) -> [[Annotation]] {
        var order: [UUID] = [], members: [UUID: [Annotation]] = [:]
        for mark in annotations where ids.contains(mark.id) {
            let key = groupID(of: mark, within: entered) ?? mark.id
            if members[key] == nil { order.append(key) }
            members[key, default: []].append(mark)
        }
        return order.compactMap { members[$0] }
    }

    /// Only groups that are in it completely.
    func complete(_ ids: Set<UUID>, within entered: UUID?) -> Set<UUID> {
        ids.filter { id in
            annotations.first { $0.id == id }.map { unit(of: $0, within: entered).isSubset(of: ids) } ?? false
        }
    }

    /// They also become neighbors in the stack, where the highest of them is.
    mutating func makeGroup(_ ids: Set<UUID>, within entered: UUID?) {
        let id = UUID()
        // An arrow between two of them comes along, unless it already belongs elsewhere.
        let members = Set(group(ids).filter { ids.contains($0.id) || groupID(of: $0, within: entered) == nil }.map(\.id))
        let outer = annotations.compactMap { mark in entered.flatMap { mark.groups.firstIndex(of: $0) }.map { Array(mark.groups[$0...]) } }.first ?? []
        guard members.count > 1, let top = annotations.lastIndex(where: { members.contains($0.id) }) else { return }
        let head = annotations[...top]
        annotations = head.filter { !members.contains($0.id) } + head.filter { members.contains($0.id) } + annotations[(top + 1)...]
        for i in annotations.indices where members.contains(annotations[i].id) {
            let level = entered.flatMap { annotations[i].groups.firstIndex(of: $0) } ?? annotations[i].groups.count
            annotations[i].groups = annotations[i].groups[..<level] + [id] + outer
        }
    }

    /// Takes apart the outer groups in a selection. Groups inside them stay.
    mutating func splitGroups(_ ids: Set<UUID>, within entered: UUID?) {
        let groups = Set(annotations.filter { ids.contains($0.id) }.compactMap { groupID(of: $0, within: entered) })
        for i in annotations.indices { annotations[i].groups.removeAll { groups.contains($0) } }
    }
}

extension EditorModel {
    /// Selects a drawing with its group. One outside the opened group closes it.
    func select(_ id: UUID?) {
        guard let state, let mark = state.annotations.first(where: { $0.id == id }) else { selection = nil; return }
        if let entered, !mark.groups.contains(entered) { self.entered = nil }
        selectedIDs = state.unit(of: mark, within: entered)
    }

    /// Opens the group of a drawing by one level and selects what is there. False when it is not in one.
    func enter(_ mark: Annotation) -> Bool {
        guard let state, state.unit(of: mark, within: entered).count > 1, let group = state.groupID(of: mark, within: entered) else { return false }
        selectedIDs = state.unit(of: mark, within: group)
        entered = group
        return true
    }

    /// Esc: back to the opened group as a whole.
    func leaveGroup() {
        guard let state, let group = entered else { return }
        let members = state.annotations.filter { !$0.hidden && $0.groups.contains(group) }
        entered = members.first.flatMap { mark in mark.groups.firstIndex(of: group).flatMap { mark.groups.dropFirst($0 + 1).first } }
        selectedIDs = Set(members.map(\.id))
    }

    var selectedUnits: [[Annotation]] { state?.units(selectedIDs, within: entered) ?? [] }
    var canGroup: Bool { selectedUnits.count > 1 }
    var canUngroup: Bool { selectedUnits.contains { $0.count > 1 } }
    func groupSelected() {
        guard canGroup else { return }
        edit { $0.makeGroup(selectedIDs, within: entered) }
        // With an arrow that came along.
        select(selectedMarks.first?.id)
    }
    func ungroupSelected() {
        guard canUngroup else { return }
        edit { $0.splitGroups(selectedIDs, within: entered) }
    }
}
