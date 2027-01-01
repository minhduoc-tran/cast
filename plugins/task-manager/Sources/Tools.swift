import Foundation

struct Tool {
    let name: String
    let description: String
    let fields: [String]
    let required: [String]
    let readOnly: Bool

    init(
        _ name: String, _ description: String, _ required: [String], _ optional: [String] = [], read: Bool = false
    ) {
        self.name = name
        self.description = description
        self.fields = required + optional
        self.required = required
        self.readOnly = read
    }

    static let catalog: [Tool] = {
        let project = ["parent", "description", "color"]
        let task = [
            "parent", "description", "status", "priority", "assignee", "tags", "dependencies", "start", "due",
        ]
        return [
            Tool(
                "list_projects", "List projects with IDs and parent IDs. Archived branches are hidden by default.",
                [], ["includeArchived"], read: true),
            Tool("create_project", "Create a project, optionally inside a parent project.", ["name"], project),
            Tool(
                "update_project", "Edit or move a project and its subtree. Empty parent makes it top-level.",
                ["id"], project + ["name", "version"]),
            Tool(
                "list_statuses",
                "List the task statuses in board order, with IDs, names and whether they count as done. The user defines them.",
                [], read: true),
            Tool(
                "list_tasks",
                "List task summaries. Includes subprojects by default. Use offset and limit for paging.", [],
                [
                    "project", "parent", "query", "tag", "status", "priority", "assignee", "dueBy", "directOnly",
                    "includeArchived", "offset", "limit",
                ], read: true),
            Tool(
                "get_task", "Read a task with description, comments, attachment metadata and child IDs.", ["id"],
                read: true),
            Tool(
                "create_task",
                "Create a task or subtask in a project. For a subtask set parent to a task ID in that project.",
                ["project", "title"], task),
            Tool(
                "update_task",
                "Change supplied fields only. Pass version from get_task to avoid conflicts. Clear strings with an empty string. Moving a task moves its descendants.",
                ["id"], task + ["project", "title", "before", "version"]),
            Tool("add_comment", "Append a comment to a task.", ["id", "text"]),
            Tool("archive_task", "Archive a task with descendants. Reversible.", ["id"]),
            Tool("restore_task", "Restore an archived task after restoring its ancestors.", ["id"]),
            Tool("archive_project", "Archive a project with all descendants. Reversible.", ["id"]),
            Tool("restore_project", "Restore an archived project after restoring its ancestors.", ["id"]),
        ]
    }()

    func field(_ key: String) -> JSON {
        switch key {
        case "status": return ["type": "string", "description": "Status ID or name, from list_statuses"]
        case "priority": return ["type": "string", "enum": priorities]
        case "color": return ["type": "string", "enum": palette]
        case "tags", "dependencies":
            return [
                "type": "array", "items": ["type": "string"],
                "description": key == "tags" ? "Label names" : "Task IDs this task waits for",
            ]
        case "start", "due", "dueBy": return ["type": "string", "description": "YYYY-MM-DD, inclusive"]
        case "version", "offset", "limit": return ["type": "integer", "minimum": key == "offset" ? 0 : 1]
        case "includeArchived", "directOnly": return ["type": "boolean"]
        case "project", "parent", "id", "before":
            return [
                "type": "string",
                "description": key == "before" ? "Order before this task ID, empty for last" : "Stable UUID",
            ]
        default: return ["type": "string"]
        }
    }

    var schema: JSON {
        let properties = Dictionary(uniqueKeysWithValues: fields.map { ($0, field($0)) })
        let input: JSON = [
            "type": "object", "properties": properties, "required": required, "additionalProperties": false,
        ]
        return [
            "name": name, "description": description, "inputSchema": input,
            "annotations": ["readOnlyHint": readOnly, "openWorldHint": false],
        ]
    }

    func validate(_ a: JSON) throws {
        for key in required { try require(!a.string(key).isEmpty, "Missing " + key) }
        for (key, value) in a {
            try require(fields.contains(key), "Unexpected field " + key)
            let spec = field(key)
            let flag = (value as? NSNumber).map { CFGetTypeID($0) == CFBooleanGetTypeID() } ?? false
            switch spec.string("type") {
            case "array": try require(value is [String], "Expected list for " + key)
            case "integer":
                try require(!flag && (value as? Int ?? -1) >= (spec["minimum"] as? Int ?? 0), "Invalid " + key)
            case "boolean": try require(flag, "Expected boolean for " + key)
            default:
                try require(value is String, "Expected text for " + key)
                if let allowed = spec["enum"] as? [String] {
                    try require(allowed.contains(a.string(key)), "Invalid " + key)
                }
            }
        }
    }

    func run(_ a: JSON, _ db: inout Workspace) throws -> Any {
        try validate(a)
        let id = a.string("id")
        switch name {
        case "list_projects":
            let hidden = db.archivedProjects
            return try json(
                db.projects.filter { a["includeArchived"] as? Bool == true || !hidden.contains($0.id) })
        case "create_project", "update_project":
            return try json(db.saveProject(a, create: name == "create_project"))
        case "list_statuses": return db.stages.map { ["id": $0.id, "name": $0.title, "isDone": $0.isDone] as JSON }
        case "list_tasks": return try list(a, db)
        case "get_task":
            var info = try json(db.tasks[db.taskIndex(id)]) as! JSON
            info["children"] = db.tasks.filter { $0.parent == id }.map(\.id)
            info["statusName"] = db.stages.first { $0.id == info.string("status") }?.title
            info["inArchive"] = db.archivedTasks.contains(id)
            return info
        case "create_task", "update_task": return try json(db.saveTask(a, create: name == "create_task"))
        case "add_comment":
            let i = try db.taskIndex(id)
            try require(!db.archivedTasks.contains(id), "Restore this task first.")
            db.tasks[i].comments.append(Comment(text: a.string("text")))
            db.tasks[i].touch()
            return try json(db.tasks[i])
        default:
            try db.archive(id, project: name.hasSuffix("_project"), restore: name.hasPrefix("restore_"))
            return ["id": id, "archived": name.hasPrefix("archive_")]
        }
    }

    private func list(_ a: JSON, _ db: Workspace) throws -> JSON {
        let project = a.string("project")
        let query = a.string("query")
        let due = a.string("dueBy")
        try require(validDay(due), "Invalid dueBy date.")
        let scope = a["directOnly"] as? Bool == true ? Set([project]) : db.subtree([project], projectsOnly: true)
        let status = a["status"] == nil ? nil : try db.stageID(a.string("status"))
        let names = Dictionary(uniqueKeysWithValues: db.stages.map { ($0.id, $0.title) })
        let hidden = db.archivedTasks
        let matches = db.tasks.filter { t in
            if hidden.contains(t.id) && a["includeArchived"] as? Bool != true { return false }
            if !project.isEmpty && !scope.contains(t.project) { return false }
            if !due.isEmpty && (t.due.isEmpty || t.due > due) { return false }
            if a["parent"] != nil && a.string("parent") != t.parent { return false }
            if a["tag"] != nil && !t.tags.contains(a.string("tag")) { return false }
            if let status, status != t.status { return false }
            if a["priority"] != nil && a.string("priority") != t.priority { return false }
            if a["assignee"] != nil && a.string("assignee") != t.assignee { return false }
            let text = ([t.title, t.description, t.assignee, "#\(t.number)"] + t.tags).joined(separator: " ")
            return query.isEmpty || text.localizedStandardContains(query)
        }
        let page = matches.dropFirst(a["offset"] as? Int ?? 0).prefix(min(200, a["limit"] as? Int ?? 50))
        let rows: [JSON] = page.map { t in
            [
                "id": t.id, "number": t.number, "title": t.title, "project": t.project, "parent": t.parent,
                "status": t.status, "statusName": names[t.status] ?? "", "priority": t.priority, "start": t.start, "due": t.due, "assignee": t.assignee,
                "version": t.version, "tags": t.tags, "dependencies": t.dependencies,
                "inArchive": hidden.contains(t.id),
            ]
        }
        return ["total": matches.count, "tasks": rows]
    }
}

struct MCP {
    let store: Store

    func reply(_ message: JSON) -> JSON? {
        let method = message.string("method")
        guard let id = message["id"] else { return nil }
        var response: JSON = ["jsonrpc": "2.0", "id": id]
        let params = message["params"] as? JSON ?? [:]
        switch method {
        case "initialize":
            let supported = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"]
            let version = params.string("protocolVersion")
            let result: JSON = [
                "protocolVersion": supported.contains(version) ? version : supported[0],
                "capabilities": ["tools": ["listChanged": false]],
                "serverInfo": [
                    "name": "cast-tasks",
                    "version": Bundle.main.infoDictionary?["CFBundleShortVersionString"] as? String ?? "1.0.0",
                ],
            ]
            response["result"] = result
        case "ping": response["result"] = JSON()
        case "tools/list": response["result"] = ["tools": Tool.catalog.map(\.schema)]
        case "tools/call":
            guard let tool = Tool.catalog.first(where: { $0.name == params.string("name") }),
                let args = (params["arguments"] ?? JSON()) as? JSON
            else {
                response["error"] = ["code": -32602, "message": "Invalid tool or arguments"]
                return response
            }
            do {
                let result = try store.transaction(write: !tool.readOnly) { try tool.run(args, &$0) }.1
                let data = try JSONSerialization.data(withJSONObject: result, options: [.withoutEscapingSlashes])
                response["result"] = [
                    "content": [["type": "text", "text": String(decoding: data, as: UTF8.self)]]
                ]
            } catch {
                response["result"] =
                    ["isError": true, "content": [["type": "text", "text": error.localizedDescription]]] as JSON
            }
        default: response["error"] = ["code": -32601, "message": "Unknown method"]
        }
        return response
    }

    func serve() {
        while let line = readLine() {
            let response: JSON
            if let obj = try? JSONSerialization.jsonObject(with: Data(line.utf8)) as? JSON {
                guard let result = reply(obj) else { continue }
                response = result
            } else {
                response = [
                    "jsonrpc": "2.0", "id": NSNull(), "error": ["code": -32700, "message": "Parse error"] as JSON,
                ]
            }
            if var bytes = try? JSONSerialization.data(withJSONObject: response) {
                bytes.append(10)
                FileHandle.standardOutput.write(bytes)
            }
        }
    }
}
