import Foundation

/// Runs the window's actions on the stored workspace, each in one transaction.
/// New files are named by the IDs `stage` gave them.
final class Session {
    let store: Store
    private var pending = [String: URL]()
    private var stamp: Date?
    init(store: Store) { self.store = store }

    func stage(_ urls: [URL]) -> [JSON] {
        urls.map { source in
            let id = UUID().uuidString
            pending[id] = source
            return ["id": id, "name": source.lastPathComponent]
        }
    }

    /// Files that were named but never saved.
    func forget() { pending.removeAll() }

    func process(_ action: String, _ args: JSON) throws -> (db: Workspace?, result: JSON) {
        let id = args.string("id")
        let observed = store.stamp
        if action == "poll" && observed != nil && observed == stamp { return (nil, [:]) }
        let tool = Tool.catalog.first { $0.name == action }
        var imported = [Attachment]()
        var garbage = [Attachment]()
        do {
            if action == "save" {
                for key in args.strings("add", []) {
                    guard let url = pending[key] else { throw Problem("Choose the file again.") }
                    imported.append(try store.copy(url))
                }
            }
            let write = !["poll", "load", "reveal"].contains(action)
            let (db, result) = try store.transaction(write: write) { db in
                switch action {
                case "load", "poll": return JSON()
                case "reveal":
                    let task = db.tasks[try db.taskIndex(id)]
                    guard let f = task.files.first(where: { $0.id == args.string("file") }) else {
                        throw Problem("File not found.")
                    }
                    let path = try store.location(f).path
                    try require(FileManager.default.fileExists(atPath: path), "Attachment missing on disk.")
                    return ["path": path]
                case "save":
                    let t = try db.saveTask(args, create: id.isEmpty)
                    let i = try db.taskIndex(t.id)
                    let remove = Set(args.strings("remove", []))
                    garbage = t.files.filter { remove.contains($0.id) }
                    db.tasks[i].files.removeAll { remove.contains($0.id) }
                    db.tasks[i].files += imported
                    if !args.string("comment").isEmpty {
                        db.tasks[i].comments.append(Comment(text: args.string("comment")))
                    }
                    for title in (args["subtasks"] as? [String] ?? []) {
                        _ = try db.saveTask(["title": title, "project": t.project, "parent": t.id], create: true)
                    }
                    return ["id": t.id]
                case "change":
                    for item in args["items"] as? [JSON] ?? [] { _ = try db.saveTask(item, create: false) }
                    return JSON()
                case "stages":
                    let new = try JSONDecoder().decode([Stage].self, from: JSONSerialization.data(withJSONObject: args["stages"] ?? []))
                    try db.setStages(new, moves: args["moves"] as? [String: String] ?? [:], heir: args.string("heir"))
                    return JSON()
                case "purge":
                    try checkVersion(db.revision, args)
                    garbage = try db.purge(id, project: args["project"] as? Bool == true)
                    return JSON()
                default:
                    guard let tool else { throw Problem("Unknown action.") }
                    return try tool.run(args, &db)
                }
            }
            imported.removeAll()  // The committed workspace now owns these copies.
            if action == "save" { pending.removeAll() }
            store.discard(garbage)
            stamp = observed
            return (db, result as? JSON ?? [:])
        } catch {
            store.discard(imported)
            throw error
        }
    }
}
