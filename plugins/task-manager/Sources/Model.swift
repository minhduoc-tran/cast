import Foundation

typealias JSON = [String: Any]

struct Problem: LocalizedError {
    let errorDescription: String?
    init(_ message: String) { errorDescription = message }
}

func require(_ condition: Bool, _ message: String) throws {
    if !condition { throw Problem(message) }
}

struct Project: Codable {
    var id = UUID().uuidString
    var name: String
    var parent = ""
    var color = "teal"
    var description = ""
    var archived = false
    var version = 1
}

struct Attachment: Codable {
    var id = UUID().uuidString
    let name: String
    let bytes: Int
}

struct Comment: Codable {
    let text: String
    var date = Date.now.timeIntervalSince1970
}

struct WorkItem: Codable {
    var id = UUID().uuidString
    let number: Int
    var project: String
    var parent = ""
    var title: String
    var description = ""
    var status = "todo"
    var priority = "normal"
    var assignee = ""
    var tags = [String]()
    var start = ""
    var due = ""
    var dependencies = [String]()
    var files = [Attachment]()
    var comments = [Comment]()
    var archived = false
    var version = 1
    var created = Date.now.timeIntervalSince1970
    var updated = Date.now.timeIntervalSince1970
    mutating func touch() {
        version += 1
        updated = Date.now.timeIntervalSince1970
    }
}

let priorities = ["low", "normal", "high", "urgent"]
let palette = ["teal", "blue", "violet", "pink", "orange", "lime", "gray"]

func validDay(_ day: String) -> Bool {
    if day.isEmpty { return true }
    let parts = day.split(separator: "-").compactMap { Int($0) }
    guard day.utf8.count == 10, parts.count == 3, (1000...9999).contains(parts[0]),
        (1...12).contains(parts[1]), (1...31).contains(parts[2]),
        day == String(format: "%04d-%02d-%02d", parts[0], parts[1], parts[2])
    else { return false }
    let cal = Calendar(identifier: .gregorian)
    return DateComponents(calendar: cal, year: parts[0], month: parts[1], day: parts[2]).isValidDate
}

struct Workspace: Codable {
    var schema = 1
    var revision = 0
    var nextNumber = 1
    var projects = [Project(name: "Personal")]
    var tasks = [WorkItem]()
    /// The statuses, once they are not the first four any more. See `stages`.
    var columns: [Stage]?

    func taskIndex(_ id: String) throws -> Int {
        guard let i = tasks.firstIndex(where: { $0.id == id }) else { throw Problem("Task not found.") }
        return i
    }

    func projectIndex(_ id: String) throws -> Int {
        guard let i = projects.firstIndex(where: { $0.id == id }) else { throw Problem("Project not found.") }
        return i
    }

    // Both hierarchies use an empty parent for roots. No recursion limit on project depth.
    func subtree(_ roots: Set<String>, projectsOnly: Bool = false) -> Set<String> {
        var children = [String: [String]]()
        if projectsOnly {
            for p in projects { children[p.parent, default: []].append(p.id) }
        } else {
            for t in tasks { children[t.parent, default: []].append(t.id) }
        }
        var seen = roots
        var queue = Array(roots)
        while let id = queue.popLast() {
            for child in children[id] ?? [] where seen.insert(child).inserted { queue.append(child) }
        }
        return seen
    }

    var archivedProjects: Set<String> {
        subtree(Set(projects.filter(\.archived).map(\.id)), projectsOnly: true)
    }

    var archivedTasks: Set<String> {
        let hidden = archivedProjects
        return subtree(Set(tasks.filter { $0.archived || hidden.contains($0.project) }.map(\.id)))
    }

    func checkDependencies(_ item: WorkItem) throws {
        let graph = Dictionary(uniqueKeysWithValues: tasks.map { ($0.id, $0.dependencies) })
        var stack = item.dependencies
        var visited = Set<String>()
        while let id = stack.popLast() {
            try require(id != item.id, "Circular dependency. Remove the conflicting link.")
            guard let edges = graph[id] else { throw Problem("Dependency not found.") }
            if visited.insert(id).inserted { stack += edges }
        }
    }

    mutating func saveProject(_ a: JSON, create: Bool) throws -> Project {
        var p = create ? Project(name: "") : projects[try projectIndex(a.string("id"))]
        try checkVersion(p.version, a)
        try require(!archivedProjects.contains(p.id), "Restore this project first.")
        p.name = a.string("name", p.name)
        p.description = a.string("description", p.description)
        p.color = a.string("color", p.color)
        p.parent = a.string("parent", p.parent)
        try require(!p.name.isEmpty && p.name.count <= 120, "Enter a project name of up to 120 characters.")
        try require(palette.contains(p.color), "Unknown project color.")
        if !p.parent.isEmpty {
            _ = try projectIndex(p.parent)
            try require(
                !subtree([p.id], projectsOnly: true).contains(p.parent), "A project cannot be inside itself.")
            try require(!archivedProjects.contains(p.parent), "Parent project is archived.")
        }
        if create {
            projects.append(p)
        } else {
            p.version += 1
            projects[try projectIndex(p.id)] = p
        }
        return p
    }

    mutating func saveTask(_ a: JSON, create: Bool) throws -> WorkItem {
        var t =
            create ? WorkItem(number: nextNumber, project: "", title: "") : tasks[try taskIndex(a.string("id"))]
        try checkVersion(t.version, a)
        let hidden = archivedTasks
        try require(!hidden.contains(t.id), "Restore this task first.")
        let oldProject = t.project
        t.title = a.string("title", t.title)
        t.project = a.string("project", t.project)
        t.parent = a.string("parent", t.parent)
        if a["status"] != nil { t.status = try stageID(a.string("status")) } else if create { t.status = openStage }
        t.priority = a.string("priority", t.priority)
        t.description = a.string("description", t.description)
        t.assignee = a.string("assignee", t.assignee)
        t.start = a.string("start", t.start)
        t.due = a.string("due", t.due)
        t.tags = a.strings("tags", t.tags)
        let links = a.strings("dependencies", t.dependencies)
        try require(Set(links).subtracting(t.dependencies).isDisjoint(with: hidden), "Dependency is archived.")
        t.dependencies = links
        try require(!t.title.isEmpty && t.title.count <= 240, "Enter a task title of up to 240 characters.")
        try require(priorities.contains(t.priority), "Unknown priority.")
        try require(validDay(t.start) && validDay(t.due), "Use valid YYYY-MM-DD dates.")
        try require(t.due.isEmpty || t.start <= t.due, "Due date must be on or after the start date.")
        let family = subtree([t.id])
        if !t.parent.isEmpty {
            try require(!family.contains(t.parent), "A task cannot be its own ancestor.")
            let parent = tasks[try taskIndex(t.parent)]
            try require(!hidden.contains(t.parent), "Parent task is archived.")
            if a["project"] == nil { t.project = parent.project }
            try require(parent.project == t.project, "Subtasks must be in the same project as their parent.")
        }
        _ = try projectIndex(t.project)
        try require(!archivedProjects.contains(t.project), "Project is archived.")
        try checkDependencies(t)
        if create {
            nextNumber += 1
            tasks.append(t)
        } else {
            if oldProject != t.project {
                for i in tasks.indices where family.contains(tasks[i].id) && tasks[i].id != t.id {
                    tasks[i].project = t.project
                    tasks[i].touch()
                }
            }
            t.touch()
            tasks[try taskIndex(t.id)] = t
        }
        if let before = a["before"] as? String, before != t.id {
            tasks.remove(at: try taskIndex(t.id))
            let index = before.isEmpty ? tasks.count : try taskIndex(before)
            tasks.insert(t, at: index)
        }
        return t
    }

    mutating func archive(_ id: String, project: Bool, restore: Bool) throws {
        if project {
            let i = try projectIndex(id)
            try require(!archivedProjects.contains(projects[i].parent), "Restore the parent project first.")
            projects[i].archived = !restore
            projects[i].version += 1
        } else {
            let i = try taskIndex(id)
            try require(
                !archivedProjects.contains(tasks[i].project) && !archivedTasks.contains(tasks[i].parent),
                "Restore the parent project or task first.")
            tasks[i].archived = !restore
            tasks[i].touch()
        }
    }

    // Permanent deletion is available only through the app's native confirmation dialog.
    mutating func purge(_ id: String, project: Bool) throws -> [Attachment] {
        let removed: Set<String>
        if project {
            try require(projects[try projectIndex(id)].archived, "Archive the project first.")
            let ids = subtree([id], projectsOnly: true)
            removed = Set(tasks.filter { ids.contains($0.project) }.map(\.id))
            projects.removeAll { ids.contains($0.id) }
        } else {
            try require(tasks[try taskIndex(id)].archived, "Archive the task first.")
            removed = subtree([id])
        }
        let files = tasks.filter { removed.contains($0.id) }.flatMap(\.files)
        tasks.removeAll { removed.contains($0.id) }
        for i in tasks.indices where !removed.isDisjoint(with: tasks[i].dependencies) {
            tasks[i].dependencies.removeAll { removed.contains($0) }
            tasks[i].touch()
        }
        return files
    }
}

func checkVersion(_ current: Int, _ a: JSON) throws {
    if let version = a["version"] as? Int {
        try require(current == version, "This item changed elsewhere. Copy your edits, then reopen it.")
    }
}

extension Dictionary where Key == String, Value == Any {
    func string(_ key: String, _ fallback: String = "") -> String {
        (self[key] as? String)?.trimmingCharacters(in: .whitespacesAndNewlines) ?? fallback
    }

    func strings(_ key: String, _ fallback: [String]) -> [String] {
        guard let values = self[key] as? [String] else { return fallback }
        var seen = Set<String>()
        return values.map { $0.trimmingCharacters(in: .whitespacesAndNewlines) }
            .filter { !$0.isEmpty && seen.insert($0).inserted }
    }
}
