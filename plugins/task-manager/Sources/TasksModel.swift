import SwiftUI

enum Scope: Hashable { case all, today, soon, late, archive, connect, project(String) }
enum Mode: String, CaseIterable { case board, list, gantt }
enum Order: String, CaseIterable { case manual, due, priority, title }

struct Filters: Equatable {
    var priority, assignee, tag: String?
    /// Leaves out what is in the project's subprojects.
    var isDirect = false
    var count: Int { [priority, assignee, tag].compactMap { $0 }.count + (isDirect ? 1 : 0) }
}

/// A task in a tree, or a project in the sidebar.
struct Row<Item> { let item: Item, depth: Int, hasChildren: Bool }

/// Where a new task is being named: in a column or group, or under a heading of its own in Gantt.
struct Draft: Equatable { var stage: String, text = "" }
/// A project being named. `id` is empty for a new one.
struct ProjectDraft: Equatable { var id = "", parent = "", name = "" }
/// A column being named: one that is there (`id`), or a new one after another.
struct StageDraft: Equatable { var id = "", after = "", name = "" }

/// Everything the window shows. What is on screen comes from `derive`, run after each change.
@MainActor
final class TasksModel: ObservableObject {
    let session: Session
    let undo = UndoManager()
    @Published var look = Look.load()
    @Published private(set) var db = Workspace()
    @Published var scope = Scope.all { didSet { if scope != oldValue { selection = []; draft = nil; leaveField(); derive() } } }
    @Published var mode = Mode.board
    @Published var query = "" { didSet { if query != oldValue { derive() } } }
    @Published var filters = Filters() { didSet { if filters != oldValue { derive() } } }
    @Published var order = Order.manual { didSet { if order != oldValue { derive() } } }
    @Published var selection = Set<String>() { didSet { if selection != oldValue { flush() } } }
    /// The row the arrow keys go on from.
    @Published var cursor: String?
    @Published var folded = Set<String>()
    @Published var foldedStages = Set<String>()
    @Published var foldedProjects = Set<String>() { didSet { derive() } }
    @Published var draft: Draft?
    @Published var projectDraft: ProjectDraft?
    @Published var stageDraft: StageDraft?
    @Published var isNavHidden = false
    let dragging = Dragging()
    @Published var problem: String?
    /// Raised to put the keys in a field.
    @Published var searchCalls = 0
    @Published var titleCalls = 0
    @Published var todayCalls = 0
    /// How wide a day is in the Gantt view, and the day at its left edge.
    @Published var ganttUnit: CGFloat = 32
    var ganttLeft: Double?
    var dragged = [String]()
    var draggedStage: String?
    weak var window: NSWindow?

    // MARK: What is on screen

    private(set) var tasks = [String: WorkItem]()
    private(set) var projects = [String: Project]()
    /// Every subtask that is not archived, by its parent.
    private(set) var children = [String: [WorkItem]]()
    private(set) var shown = [WorkItem]()
    /// Shown tasks whose parent is not, and the shown subtasks under each.
    private(set) var roots = [WorkItem]()
    private(set) var branches = [String: [WorkItem]]()
    private(set) var projectRows = [Row<Project>]()
    private(set) var projectCounts = [String: Int]()
    private(set) var scopeCounts = [Scope: Int]()
    private(set) var people = [String](), tags = [String]()
    private(set) var today = Day.today
    private(set) var marks = [String: StageMark]()

    private var later = [String: () -> Void]()
    private var laterTimer: Timer?

    init(store: Store) throws {
        session = Session(store: store)
        Look.isVietnamese = look.isVietnamese
        let (db, _) = try session.process("load", [:])
        self.db = db ?? Workspace()
        derive()
    }

    func derive() {
        today = Day.today
        let stages = db.stages
        marks = Dictionary(uniqueKeysWithValues: stages.map { ($0.id, StageMark($0, of: stages)) })
        let hidden = db.archivedTasks, hiddenProjects = db.archivedProjects
        let live = db.tasks.filter { !hidden.contains($0.id) }, open = live.filter { !isDone($0) }
        tasks = Dictionary(uniqueKeysWithValues: live.map { ($0.id, $0) })
        children = Dictionary(grouping: live.filter { !$0.parent.isEmpty }, by: \.parent)
        let liveProjects = db.projects.filter { !hiddenProjects.contains($0.id) }
        projects = Dictionary(uniqueKeysWithValues: liveProjects.map { ($0.id, $0) })
        people = Set(live.map(\.assignee)).subtracting([""]).sorted { $0.localizedStandardCompare($1) == .orderedAscending }
        tags = Set(live.flatMap(\.tags)).sorted { $0.localizedStandardCompare($1) == .orderedAscending }

        let nested = Dictionary(grouping: liveProjects, by: \.parent), direct = Dictionary(grouping: open, by: \.project).mapValues(\.count)
        projectRows = []
        projectCounts = [:]
        @discardableResult func visit(_ parent: String, _ depth: Int, _ isShown: Bool) -> Int {
            var total = 0
            for project in nested[parent] ?? [] {
                if isShown { projectRows.append(Row(item: project, depth: depth, hasChildren: nested[project.id] != nil)) }
                let count = (direct[project.id] ?? 0) + visit(project.id, depth + 1, isShown && !foldedProjects.contains(project.id))
                projectCounts[project.id] = count
                total += count
            }
            return total
        }
        visit("", 0, true)
        scopeCounts = [:]
        for scope in [Scope.all, .today, .soon, .late] { scopeCounts[scope] = open.filter { belongs($0, to: scope) }.count }

        if case .project(let id) = scope, projects[id] == nil { scope = .all; return }
        var inside: Set<String>?
        if case .project(let id) = scope { inside = filters.isDirect ? [id] : db.subtree([id], projectsOnly: true) }
        let words = query.trimmingCharacters(in: .whitespaces)
        shown = sorted(live.filter { task in
            inside.map { $0.contains(task.project) } ?? belongs(task, to: scope)
                && filters.priority.map { $0 == task.priority } ?? true
                && filters.assignee.map { $0 == task.assignee } ?? true
                && filters.tag.map(task.tags.contains) ?? true
                && (words.isEmpty || text(of: task).localizedStandardContains(words))
        })
        let ids = Set(shown.map(\.id))
        roots = shown.filter { !ids.contains($0.parent) }
        branches = Dictionary(grouping: shown.filter { ids.contains($0.parent) }, by: \.parent)
        if !selection.isSubset(of: tasks.keys) { selection.formIntersection(tasks.keys) }
    }

    private func belongs(_ task: WorkItem, to scope: Scope) -> Bool {
        let due = Day.number(task.due)
        switch scope {
        case .all: return true
        // What is late is still to be done today.
        case .today: return !isDone(task) && due.map { $0 <= today } ?? false
        case .soon: return !isDone(task) && due.map { $0 >= today && $0 <= today + 7 } ?? false
        case .late: return !isDone(task) && due.map { $0 < today } ?? false
        default: return false
        }
    }

    private func text(of task: WorkItem) -> String {
        ([task.title, task.description, task.assignee, "#\(task.number)"] + task.tags + task.comments.map(\.text) + task.files.map(\.name)).joined(separator: "\n")
    }

    private func sorted(_ tasks: [WorkItem]) -> [WorkItem] {
        func rank(_ task: WorkItem) -> Int { priorities.firstIndex(of: task.priority) ?? 1 }
        // By place as well: Swift's sort may move equals.
        func by(_ isBefore: (WorkItem, WorkItem) -> Bool?) -> [WorkItem] {
            tasks.enumerated().sorted { isBefore($0.element, $1.element) ?? ($0.offset < $1.offset) }.map(\.element)
        }
        switch order {
        case .manual: return tasks
        case .due: return by { $0.due == $1.due ? nil : $1.due.isEmpty || !$0.due.isEmpty && $0.due < $1.due }
        case .priority: return by { rank($0) == rank($1) ? nil : rank($0) > rank($1) }
        case .title:
            return by {
                let order = $0.title.localizedStandardCompare($1.title)
                return order == .orderedSame ? nil : order == .orderedAscending
            }
        }
    }

    /// Gives the keys back to the rows.
    func leaveField() { if window?.firstResponder is NSText { window?.makeFirstResponder(nil) } }

    // MARK: Changes

    /// `nil`: it could not be done, and `problem` says why.
    @discardableResult func run(_ action: String, _ arguments: JSON = [:]) -> JSON? {
        do {
            let (db, result) = try session.process(action, arguments)
            if let db {
                // Rows and columns glide to their new place.
                if action == "change" || action == "stages" { Dragging.smoothly { self.db = db; derive() } } else { self.db = db; derive() }
            }
            return result
        } catch {
            problem = error.localizedDescription
            return nil
        }
    }

    /// Something else (an assistant over MCP) may have written to the workspace.
    func refresh() {
        if Day.today != today { derive() }
        run("poll")
    }

    func reloadLook() {
        let now = Look.load()
        guard now != look else { return }
        Look.isVietnamese = now.isVietnamese
        look = now
    }

    /// Writes soon, once typing rests; what is under the same name takes the place of what waited.
    func soon(_ name: String, _ work: @escaping () -> Void) {
        later[name] = work
        laterTimer?.invalidate()
        laterTimer = Timer.scheduledTimer(withTimeInterval: 0.5, repeats: false) { [weak self] _ in MainActor.assumeIsolated { self?.flush() } }
    }

    func flush() {
        laterTimer?.invalidate()
        let work = later.values
        later = [:]
        work.forEach { $0() }
    }
}
