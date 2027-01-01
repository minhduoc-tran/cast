import AppKit

/// The columns: what they are called and look like, and changing them.
extension TasksModel {
    func mark(_ id: String) -> StageMark { marks[id] ?? StageMark() }
    func stage(_ id: String) -> Stage { db.stages.first { $0.id == id } ?? Stage(id: id) }
    func stageName(_ id: String) -> String { stage(id).title }
    func isDone(_ task: WorkItem) -> Bool { marks[task.status]?.isDone ?? false }

    /// Puts another list in place; undo brings back the old one, with the tasks where they were.
    private func set(_ stages: [Stage], moves: [String: String] = [:], heir: String = "") {
        let old = db.stages, ids = Set(stages.map(\.id))
        guard stages != old else { return }
        let back = Dictionary(uniqueKeysWithValues: db.tasks.filter { !ids.contains($0.status) || moves[$0.id] != nil }.map { ($0.id, $0.status) })
        guard let list = try? json(stages), run("stages", ["stages": list, "moves": moves, "heir": heir]) != nil else { return }
        if let draft, !ids.contains(draft.stage) { self.draft = nil }
        undo.registerUndo(withTarget: self) { model in MainActor.assumeIsolated { model.set(old, moves: back) } }
    }

    private func change(stage id: String, _ work: (inout Stage) -> Void) {
        set(db.stages.map { var stage = $0; if $0.id == id { work(&stage) }; return stage })
    }
    func paint(stage id: String, _ color: String) { change(stage: id) { $0.color = color } }
    func toggleDone(stage id: String) { change(stage: id) { $0.isDone.toggle() } }

    /// Takes the place of `other`.
    func move(stage id: String, to other: String) {
        var stages = db.stages
        guard let from = stages.firstIndex(where: { $0.id == id }), let to = stages.firstIndex(where: { $0.id == other }) else { return }
        stages.insert(stages.remove(at: from), at: to)
        set(stages)
    }

    func delete(stage id: String, movingTo heir: String = "") { set(db.stages.filter { $0.id != id }, heir: heir) }

    /// Opens the field a new column is named in, after this one.
    func beginStage(after id: String) { stageDraft = StageDraft(after: id) }
    func rename(stage id: String) { stageDraft = StageDraft(id: id, name: stageName(id)) }

    func commitStage() {
        guard let now = stageDraft else { return }
        stageDraft = nil
        let name = now.name.trimmingCharacters(in: .whitespacesAndNewlines)
        if name.isEmpty { return }
        if !now.id.isEmpty {
            if name != stageName(now.id) { change(stage: now.id) { $0.name = name } }
            return
        }
        var stages = db.stages
        let used = Set(stages.map(\.color)), color = ["violet", "teal", "pink", "lime", "red", "blue", "orange", "green"].first { !used.contains($0) }
        let at = stages.firstIndex { $0.id == now.after }.map { $0 + 1 } ?? stages.count
        stages.insert(Stage(name: name, color: color ?? "violet"), at: at)
        set(stages)
    }

    /// What a right click on a column's name offers.
    func menu(ofStage id: String) -> [Entry] {
        let stages = db.stages, stage = stage(id), isLast = stages.filter { $0.isDone == stage.isDone }.count == 1
        guard let at = stages.firstIndex(where: { $0.id == id }) else { return [] }
        let isList = mode == .list, count = tasks.values.filter { $0.status == id }.count
        let others: [Entry] = stages.filter { $0.id != id }.map { other in .item(other.title) { self.delete(stage: id, movingTo: other.id) } }
        return [
            .item(L("New task", "Việc mới")) { self.beginTask(id) },
            .line,
            .item(L("Rename", "Đổi tên")) { self.rename(stage: id) },
            .menu(L("Color", "Màu"), Stage.colors.map { color in .item(Names.color(color), isOn: stage.color == color) { self.paint(stage: id, color) } }),
            .item(L("Counts as done", "Tính là hoàn thành"), isOn: stage.isDone, isEnabled: !isLast) { self.toggleDone(stage: id) },
            .line,
            .item(isList ? L("Move up", "Chuyển lên") : L("Move left", "Chuyển sang trái"), isEnabled: at > 0) { self.move(stage: id, to: stages[at - 1].id) },
            .item(isList ? L("Move down", "Chuyển xuống") : L("Move right", "Chuyển sang phải"), isEnabled: at + 1 < stages.count) { self.move(stage: id, to: stages[at + 1].id) },
            .item(isList ? L("Add a status below", "Thêm trạng thái bên dưới") : L("Add a column to the right", "Thêm cột bên phải")) { self.beginStage(after: id) },
            .line,
            count == 0 || isLast ? .item(L("Delete", "Xoá"), isEnabled: !isLast) { self.delete(stage: id) }
                : .menu(count == 1 ? L("Delete, and move its task to", "Xoá và chuyển 1 việc sang") : L("Delete, and move \(count) tasks to", "Xoá và chuyển \(count) việc sang"), others),
        ]
    }
}
