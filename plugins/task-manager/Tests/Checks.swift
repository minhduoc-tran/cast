import Foundation

func expectFailure(_ test: () throws -> Void) {
    do {
        try test()
        fatalError("Expected a validation error")
    } catch {}
}

@main struct Checks {
    @MainActor static func main() throws {
        let root = URL(fileURLWithPath: CommandLine.arguments[1])
        let store = Store(root: root.appendingPathComponent("checks"))
        let mcp = MCP(store: store)
        if CommandLine.arguments.last == "--mcp" {
            mcp.serve()
            return
        }
        let ui = Session(store: store)
        func call(_ action: String, _ args: JSON) throws -> JSON {
            let response = mcp.reply([
                "id": 1, "method": "tools/call", "params": ["name": action, "arguments": args] as JSON,
            ])!
            let result = response["result"] as! JSON
            let body = (result["content"] as! [JSON])[0].string("text")
            if result["isError"] as? Bool == true { throw Problem(body) }
            return try JSONSerialization.jsonObject(with: Data(body.utf8)) as! JSON
        }
        func read() throws -> Workspace {
            try store.transaction(write: false) { _ in true }.0
        }
        let rootID = try read().projects[0].id
        let p = try call("create_project", ["name": "Website", "parent": rootID]).string("id")
        let child = try call("create_project", ["name": "iOS", "parent": p]).string("id")
        expectFailure { _ = try call("update_project", ["id": rootID, "parent": child]) }
        let a = try call(
            "create_task", ["title": "A", "project": child, "start": "2024-02-29", "tags": ["iOS", "iOS", "QA"]])
        let id = a.string("id")
        let b = try call("create_task", ["title": "B", "parent": id, "project": child, "dependencies": [id]])
            .string("id")
        let c = try call(
            "create_task", ["title": "C", "parent": b, "project": child, "due": "2026-01-01", "dependencies": [b]]
        ).string("id")
        expectFailure { _ = try call("update_task", ["id": id, "dependencies": [c]]) }
        expectFailure { _ = try call("update_task", ["id": id, "parent": c]) }
        expectFailure { _ = try call("update_task", ["id": b, "project": p]) }
        expectFailure { _ = try call("update_task", ["id": id, "due": "2025-02-29"]) }
        expectFailure { _ = try call("update_task", ["id": id, "due": "2020-01-01"]) }
        expectFailure { _ = try call("update_task", ["id": id, "tags": 23]) }
        expectFailure { _ = try call("update_task", ["id": id, "files": ["/tmp/read"]]) }
        expectFailure { _ = try call("update_task", ["id": id, "title": "   "]) }
        expectFailure { _ = try call("update_task", ["id": id, "before": "missing"]) }
        expectFailure { _ = try call("list_tasks", ["limit": -1]) }
        try require(try call("list_tasks", ["project": p])["total"] as? Int == 3, "subproject filter")
        try require(try call("list_tasks", ["project": p, "directOnly": true])["total"] as? Int == 0, "direct")
        try require(try call("list_tasks", ["tag": "QA"])["total"] as? Int == 1, "tag")
        try require(try call("list_tasks", ["dueBy": "2026-01-01"])["total"] as? Int == 1, "dates")
        let moved = try call("update_task", ["id": id, "project": rootID, "version": 1, "before": ""])
        try require(try read().tasks.allSatisfy { $0.project == rootID }, "move descendants")
        try require(try read().tasks.last?.id == id, "manual order")
        expectFailure { _ = try ui.process("save", ["id": id, "version": 1, "title": "stale"]) }
        expectFailure { _ = try call("update_task", ["id": id, "version": 1, "title": "stale"]) }
        let fixture = root.appendingPathComponent("file.txt")
        try Data("Hello".utf8).write(to: fixture)
        let attach = ui.stage([fixture])[0].string("id")
        _ = try ui.process(
            "save",
            ["id": id, "version": moved["version"]!, "add": [attach], "subtasks": ["D"], "comment": "Review"])
        let snapshot = try read()
        let saved = snapshot.tasks.first(where: { $0.id == id })!
        let copy = try store.location(saved.files[0])
        try FileManager.default.removeItem(at: fixture)
        try require(try String(contentsOf: copy, encoding: .utf8) == "Hello", "attachment copy")
        try require(saved.comments[0].text == "Review", "comment")
        let detail = try call("get_task", ["id": id])
        try require((detail["children"] as! [String]).count == 2, "subtasks")
        try require((detail["files"] as! [JSON])[0]["path"] == nil, "metadata only")
        expectFailure { _ = try ui.process("save", ["id": id, "add": ["/tmp/not-an-id"]]) }
        expectFailure { _ = try ui.process("save", ["id": id, "title": "Invalid", "subtasks": ["Valid", ""]]) }
        try require(try read().revision == snapshot.revision, "rollback")
        _ = try ui.process("load", [:])
        _ = try call("add_comment", ["id": id, "text": "MCP"])
        try require(try ui.process("poll", [:]).db != nil, "refresh")
        _ = try call("archive_project", ["id": rootID])
        try require(try read().archivedTasks.count == 4, "nested archive")
        expectFailure { _ = try call("restore_task", ["id": b]) }
        _ = try call("restore_project", ["id": rootID])
        _ = try call("archive_task", ["id": id])
        try require(try read().archivedTasks.count == 4, "task archive")
        _ = try call("restore_task", ["id": id])
        _ = try call("archive_task", ["id": id])
        expectFailure { _ = try ui.process("purge", ["id": id, "version": 1]) }
        _ = try ui.process("purge", ["id": id, "version": try read().revision])
        try require(try read().tasks.isEmpty && !FileManager.default.fileExists(atPath: copy.path), "purge")
        // Statuses: a file from before they could be changed, other lists, and what an assistant may say
        let plain = try JSONSerialization.jsonObject(with: JSONEncoder().encode(Workspace())) as! JSON
        try require(plain["columns"] == nil, "untouched statuses are not written")
        var w = try JSONDecoder().decode(Workspace.self, from: JSONSerialization.data(withJSONObject: plain))
        try require(w.stages.map(\.id) == ["todo", "doing", "review", "done"], "first statuses")
        let own = w.projects[0].id
        let x = try w.saveTask(["title": "X", "project": own, "status": "In Review"], create: true)
        let y = try w.saveTask(["title": "Y", "project": own, "status": "hoàn thành"], create: true)
        try require(x.status == "review" && y.status == "done", "statuses by name")
        expectFailure { _ = try w.saveTask(["title": "Z", "project": own, "status": "nowhere"], create: true) }
        try w.archive(x.id, project: false, restore: false)
        let test = Stage(id: "qa", name: "Test", color: "violet"), shipped = Stage(id: "out", name: "Shipped", color: "teal", isDone: true)
        try w.setStages([test, w.stages[0], shipped])
        try require(w.openStage == "qa" && w.doneStage == "out" && w.tasks.map(\.status) == ["qa", "out"], "tasks of removed statuses, archived ones too")
        try require(try w.saveTask(["title": "Z", "project": own], create: true).status == "qa", "the first open one is where tasks start")
        expectFailure { try w.setStages([test]) }
        expectFailure { try w.setStages([shipped]) }
        expectFailure { try w.setStages([test, shipped, Stage(name: "TEST")]) }
        expectFailure { try w.setStages([test, shipped, Stage(name: " ")]) }
        expectFailure { try w.setStages([test, shipped, Stage(name: "A", color: "mud")]) }
        try require(w.stages.count == 3, "a refused list changes nothing")
        let listed = try Tool.catalog.first { $0.name == "list_statuses" }!.run([:], &w) as! [JSON]
        try require(listed.map { $0.string("name") } == ["Test", "To do", "Shipped"] && listed[2]["isDone"] as? Bool == true, "list_statuses")
        let found = try Tool.catalog.first { $0.name == "list_tasks" }!.run(["status": "shipped"], &w) as! JSON
        try require(found["total"] as? Int == 1 && (found["tasks"] as! [JSON])[0].string("statusName") == "Shipped", "tasks by a status name")
        print("Model, attachment, transaction and MCP checks passed")
        try checkWindow(root)
    }
}
