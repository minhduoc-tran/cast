import AppKit

/// Where dragged tasks can be let go. `before` is the task they go above; empty is the end.
/// A dragged column takes the place of the one it is let go on.
enum DropPlace: Hashable { case stage(String, before: String), project(String), archive, column(String) }

extension TasksModel {
    // MARK: Rows

    func roots(_ stage: String) -> [WorkItem] { roots.filter { $0.status == stage } }

    /// Tasks with the shown subtasks under them, but for folded ones.
    func tree(_ roots: [WorkItem]) -> [Row<WorkItem>] {
        var rows = [Row<WorkItem>]()
        func visit(_ task: WorkItem, _ depth: Int) {
            let under = branches[task.id] ?? []
            rows.append(Row(item: task, depth: depth, hasChildren: !under.isEmpty))
            if !folded.contains(task.id) { under.forEach { visit($0, depth + 1) } }
        }
        roots.forEach { visit($0, 0) }
        return rows
    }

    /// The rows as the arrow keys meet them: a column each in the board, else one after another.
    var lanes: [[String]] {
        switch mode {
        case .board: return db.stages.map { roots($0.id).map(\.id) }
        case .list: return [db.stages.filter { !foldedStages.contains($0.id) }.flatMap { tree(roots($0.id)).map(\.item.id) }]
        case .gantt: return [tree(roots).map(\.item.id)]
        }
    }

    /// What the list calls a task's row: its topmost shown parent gives the group.
    func rowID(_ id: String) -> String {
        var top = tasks[id]
        let ids = Set(shown.map(\.id))
        while let parent = top?.parent, ids.contains(parent) { top = tasks[parent] }
        return (top?.status ?? "") + id
    }

    // MARK: Picking

    func pick(_ id: String, _ modifiers: NSEvent.ModifierFlags = []) {
        leaveField()
        if modifiers.contains(.command) {
            if selection.contains(id) { selection.remove(id) } else { selection.insert(id) }
        } else if modifiers.contains(.shift), let cursor, let lane = lanes.first(where: { $0.contains(id) && $0.contains(cursor) }),
                  let a = lane.firstIndex(of: cursor), let b = lane.firstIndex(of: id) {
            selection = Set(lane[min(a, b)...max(a, b)])
            return
        } else {
            selection = [id]
        }
        cursor = id
    }

    /// What a menu opened on this row is about.
    func targets(_ id: String) -> [String] {
        selection.contains(id) ? lanes.flatMap { $0 }.filter(selection.contains) : [id]
    }

    func step(_ dx: Int, _ dy: Int) {
        let lanes = lanes
        guard let id = cursor, let x = lanes.firstIndex(where: { $0.contains(id) }), let y = lanes[x].firstIndex(of: id) else {
            if let first = lanes.first(where: { !$0.isEmpty })?.first { pick(first) }
            return
        }
        if dy != 0 {
            pick(lanes[x][min(max(y + dy, 0), lanes[x].count - 1)])
        } else if mode == .board {
            // Past empty columns.
            var to = x + dx
            while lanes.indices.contains(to), lanes[to].isEmpty { to += dx }
            if lanes.indices.contains(to) { pick(lanes[to][min(y, lanes[to].count - 1)]) }
        } else if dx < 0, branches[id] == nil || folded.contains(id), let parent = tasks[id]?.parent, lanes[0].contains(parent) {
            pick(parent)
        } else if branches[id] != nil {
            if dx < 0 { folded.insert(id) } else { folded.remove(id) }
        }
    }

    // MARK: Dragging

    func drag(_ id: String) -> NSItemProvider {
        dragged = targets(id)
        draggedStage = nil
        // For many, not so much that the column is out of sight.
        let tops = dragged.filter { id in roots.contains { $0.id == id } }
        dragging.begin(dragged, height: tops.isEmpty ? 32 : max(rowHeight(tops[0]), min(tops.map(rowHeight).reduce(0, +), 240))) { [weak self] in self?.release(on: $0) }
        return NSItemProvider(object: (tasks[id]?.title ?? "") as NSString)
    }

    func drag(stage id: String) -> NSItemProvider {
        dragged = []
        draggedStage = id
        dragging.begin([id]) { [weak self] in self?.release(on: $0) }
        return NSItemProvider(object: stageName(id) as NSString)
    }

    /// What `place` means for what is being dragged.
    func actual(_ place: DropPlace) -> DropPlace {
        if draggedStage != nil, case .stage(let stage, _) = place { return .column(stage) }
        return place
    }

    func canDrop(_ place: DropPlace) -> Bool {
        if case .column(let id) = place { return draggedStage != nil && draggedStage != id }
        guard !dragged.isEmpty, dragged.allSatisfy({ tasks[$0] != nil }) else { return false }
        if case .project(let id) = place { return dragged.contains { tasks[$0]?.project != id } }
        return true
    }

    private func release(on place: DropPlace?) {
        if let place, canDrop(place) { return drop(on: place) }
        dragging.end()
        // After a quick flick only macOS knows the place yet; its word still counts for a moment.
        let (ids, stage) = (dragged, draggedStage)
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.5) { [weak self] in
            guard let self, self.dragging.ids.isEmpty, self.dragged == ids, self.draggedStage == stage else { return }
            self.dragged = []
            self.draggedStage = nil
        }
    }

    func drop(on place: DropPlace) {
        // macOS's own word of a drop that was already done.
        if dragged.isEmpty, draggedStage == nil { return }
        let ids = dragged
        dragged = []
        switch place {
        case .archive: land(ids, on: place) { archive(ids) }
        case .column(let id):
            dragging.end()
            if let draggedStage { move(stage: draggedStage, to: id) }
            draggedStage = nil
        case .project(let id): land(ids, on: place) { move(ids, toProject: id) }
        case .stage(let stage, var before):
            guard order == .manual else { land(ids, on: place) { change(ids, ["status": stage]) }; return }
            // Above the next one that stays.
            let lane = roots(stage).map(\.id)
            if let at = lane.firstIndex(of: before) { before = lane[at...].first { !ids.contains($0) } ?? "" }
            land(ids, on: place) { change(ids, ["status": stage, "before": before]) }
        }
    }
}
