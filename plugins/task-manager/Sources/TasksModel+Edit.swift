import AppKit

extension TasksModel {
    /// The one task the panel on the right is about.
    var picked: WorkItem? { selection.count == 1 ? selection.first.flatMap { tasks[$0] } : nil }

    // MARK: Changing tasks

    func change(_ ids: [String], _ fields: JSON) { change(ids.map { fields.merging(["id": $0]) { $1 } }) }

    /// Each item is a task's `id` and its new fields. Undo puts the old ones back.
    func change(_ items: [JSON]) {
        let ids = Set(items.map { $0.string("id") })
        let back: [JSON] = items.compactMap { item in
            guard let at = db.tasks.firstIndex(where: { $0.id == item.string("id") }), let old = try? json(db.tasks[at]) as? JSON else { return nil }
            var fields = old.filter { item.keys.contains($0.key) && $0.key != "version" }
            if item["before"] != nil { fields["before"] = db.tasks[(at + 1)...].first { !ids.contains($0.id) }?.id ?? "" }
            return fields
        }
        guard !items.isEmpty, run("change", ["items": items]) != nil else { return }
        undo.registerUndo(withTarget: self) { model in MainActor.assumeIsolated { model.change(back) } }
    }

    func toggleDone(_ ids: [String]) {
        // One that is finished in a way of its own stays there.
        let open = ids.filter { tasks[$0].map { !isDone($0) } ?? false }
        if open.isEmpty { change(ids, ["status": db.openStage]) } else { change(open, ["status": db.doneStage]) }
    }

    /// Setting one end past the other takes the other along.
    func setDates(_ id: String, start: Int?? = nil, due: Int?? = nil) {
        guard let task = tasks[id] else { return }
        var from = start ?? Day.number(task.start), to = due ?? Day.number(task.due)
        if let a = from, let b = to, a > b { if start != nil { to = a } else { from = b } }
        let fields = ["start": from.map(Day.text) ?? "", "due": to.map(Day.text) ?? ""]
        if fields["start"] != task.start || fields["due"] != task.due { change([id], fields) }
    }

    func setDue(_ ids: [String], _ day: Int?) {
        if ids.count == 1 { return setDates(ids[0], due: .some(day)) }
        change(ids.compactMap { id in
            guard let task = tasks[id] else { return nil }
            let start = Day.number(task.start).map { min($0, day ?? $0) }
            return ["id": id, "due": day.map(Day.text) ?? "", "start": start.map(Day.text) ?? ""]
        })
    }

    /// The topmost of these: what is under a moved task goes with it.
    func tops(_ ids: [String]) -> [String] {
        ids.filter { id in
            var parent = tasks[id]?.parent ?? ""
            while !parent.isEmpty { if ids.contains(parent) { return false }; parent = tasks[parent]?.parent ?? "" }
            return true
        }
    }

    func move(_ ids: [String], toProject project: String) {
        change(tops(ids).filter { tasks[$0]?.project != project }, ["project": project, "parent": ""])
    }

    /// Whether `id` can be put under `parent`, or wait for it.
    func canNest(_ id: String, under parent: String) -> Bool { !db.subtree([id]).contains(parent) }
    func canWait(_ id: String, for other: String) -> Bool {
        guard var task = tasks[id], id != other, !task.dependencies.contains(other) else { return false }
        task.dependencies.append(other)
        return (try? db.checkDependencies(task)) != nil
    }
    func wait(_ id: String, for other: String) {
        guard canWait(id, for: other), let task = tasks[id] else { return }
        change([id], ["dependencies": task.dependencies + [other]])
    }

    // MARK: New ones

    /// The project a new task goes to: the one shown, else the last one used.
    private func projectForNew() -> String? {
        if case .project(let id) = scope { return id }
        let last = db.tasks.max { $0.created < $1.created }?.project
        if let last, projects[last] != nil { return last }
        return projectRows.first?.item.id ?? run("create_project", ["name": L("Personal", "Cá nhân")])?.string("id")
    }

    @discardableResult func create(_ title: String, stage: String? = nil, parent: String = "") -> String? {
        let title = title.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !title.isEmpty, let project = tasks[parent]?.project ?? projectForNew() else { return nil }
        var fields: JSON = ["title": String(title.prefix(240)), "project": project, "status": stage ?? db.openStage, "parent": parent]
        if parent.isEmpty, scope == .today || scope == .soon { fields["due"] = Day.text(today) }
        guard let id = run("create_task", fields)?.string("id") else { return nil }
        undo.registerUndo(withTarget: self) { model in MainActor.assumeIsolated { model.archive([id]) } }
        return id
    }

    func duplicate(_ id: String) {
        guard let task = tasks[id], let fields = try? json(task) as? JSON else { return }
        let kept = fields.filter { ["project", "parent", "description", "status", "priority", "assignee", "tags", "start", "due"].contains($0.key) }
        guard let new = run("create_task", kept.merging(["title": String((task.title + L(" copy", " bản sao")).prefix(240))]) { $1 })?.string("id") else { return }
        undo.registerUndo(withTarget: self) { model in MainActor.assumeIsolated { model.archive([new]) } }
        selection = [new]
    }

    /// Opens the field a task is named in, where the task will show once it is there.
    func beginTask(_ stage: String? = nil) {
        let stage = stage ?? db.openStage
        if [.late, .archive, .connect].contains(scope) { scope = .all }
        query = ""
        filters = Filters(isDirect: filters.isDirect)
        foldedStages.remove(stage)
        draft = Draft(stage: stage)
    }

    /// Return makes the task and leaves the field open for the next.
    func commitDraft() {
        guard let now = draft else { return }
        if create(now.text, stage: now.stage) == nil { draft = nil } else { draft = Draft(stage: now.stage) }
    }

    func comment(_ text: String, on id: String) { run("add_comment", ["id": id, "text": text]) }

    // MARK: Putting away

    func archive(_ ids: [String]) {
        flush()
        let top = tops(ids).filter { tasks[$0] != nil }
        guard !top.isEmpty, top.allSatisfy({ run("archive_task", ["id": $0]) != nil }) else { return }
        undo.registerUndo(withTarget: self) { model in MainActor.assumeIsolated { model.restore(top) } }
    }
    func restore(_ ids: [String]) {
        guard ids.allSatisfy({ run("restore_task", ["id": $0]) != nil }) else { return }
        undo.registerUndo(withTarget: self) { model in MainActor.assumeIsolated { model.archive(ids) } }
    }

    func purge(_ id: String, isProject: Bool, name: String) {
        let alert = NSAlert()
        alert.messageText = L("Delete “\(name)” permanently?", "Xoá hẳn “\(name)”?")
        alert.informativeText = isProject
            ? L("Its subprojects, tasks and files go with it. This cannot be undone.", "Dự án con, việc và tệp bên trong cũng mất theo. Không lấy lại được.")
            : L("Its subtasks and files go with it. This cannot be undone.", "Việc con và tệp bên trong cũng mất theo. Không lấy lại được.")
        alert.addButton(withTitle: L("Cancel", "Huỷ"))
        alert.addButton(withTitle: L("Delete", "Xoá")).hasDestructiveAction = true
        guard alert.runModal() == .alertSecondButtonReturn else { return }
        run("purge", ["id": id, "project": isProject])
        // What is gone cannot be put back by an older step.
        undo.removeAllActions()
    }

    // MARK: Projects

    func beginProject(under parent: String = "") {
        isNavHidden = false
        foldedProjects.remove(parent)
        projectDraft = ProjectDraft(parent: parent)
    }
    func commitProject() {
        guard let now = projectDraft else { return }
        projectDraft = nil
        let name = String(now.name.trimmingCharacters(in: .whitespaces).prefix(120))
        guard !name.isEmpty else { return }
        if !now.id.isEmpty { change(project: now.id, ["name": name]); return }
        let color = palette[db.projects.count % (palette.count - 1)]
        if let id = run("create_project", ["name": name, "parent": now.parent, "color": color])?.string("id") { query = ""; scope = .project(id) }
    }
    func change(project id: String, _ fields: JSON) {
        guard let old = projects[id].flatMap({ try? json($0) as? JSON })?.filter({ fields.keys.contains($0.key) }),
              run("update_project", fields.merging(["id": id]) { $1 }) != nil else { return }
        undo.registerUndo(withTarget: self) { model in MainActor.assumeIsolated { model.change(project: id, old) } }
    }
    func archive(project id: String) {
        guard run("archive_project", ["id": id]) != nil else { return }
        undo.registerUndo(withTarget: self) { model in MainActor.assumeIsolated { model.restore(project: id) } }
    }
    func restore(project id: String) {
        guard run("restore_project", ["id": id]) != nil else { return }
        undo.registerUndo(withTarget: self) { model in MainActor.assumeIsolated { model.archive(project: id) } }
    }
    /// From the top project down: "Website / Checkout".
    func path(ofProject id: String) -> String {
        var names = [String](), at = projects[id]
        while let project = at { names.insert(project.name, at: 0); at = projects[project.parent] }
        return names.joined(separator: " / ")
    }

    // MARK: Files

    func attach(_ urls: [URL], to id: String) {
        guard !urls.isEmpty else { return }
        run("save", ["id": id, "add": session.stage(urls).map { $0.string("id") }])
        session.forget()
    }
    func remove(file: String, from id: String) { run("save", ["id": id, "remove": [file]]); undo.removeAllActions() }
    func url(ofFile file: String, of id: String) -> URL? {
        run("reveal", ["id": id, "file": file]).map { URL(fileURLWithPath: $0.string("path")) }
    }
}
