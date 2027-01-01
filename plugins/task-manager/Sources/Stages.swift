import Foundation

/// A status a task can have: a column of the board, a group of the list.
struct Stage: Codable, Equatable {
    var id = UUID().uuidString
    /// Empty for one of the first four under its own name, which follows Cast's language.
    var name = ""
    var color = "gray"
    /// Tasks here are finished: never late, and ticked.
    var isDone = false

    static let colors = palette + ["green", "red"]
    /// What every workspace starts with.
    static let first = [Stage(id: "todo"), Stage(id: "doing", color: "blue"), Stage(id: "review", color: "orange"), Stage(id: "done", color: "green", isDone: true)]
    private static let names = ["todo": ("To do", "Cần làm"), "doing": ("In progress", "Đang làm"), "review": ("In review", "Chờ duyệt"), "done": ("Done", "Hoàn thành")]

    var title: String { name.isEmpty ? Self.names[id].map { L($0.0, $0.1) } ?? id : name }
    /// Whether an assistant, or someone naming another one, means this one.
    func isCalled(_ text: String) -> Bool {
        let own = name.isEmpty ? Self.names[id].map { [$0.0, $0.1] } ?? [] : [name]
        return id == text || own.contains { $0.localizedCaseInsensitiveCompare(text) == .orderedSame }
    }
}

extension Workspace {
    var stages: [Stage] { columns ?? Stage.first }
    /// Where a new task starts, and where a ticked one goes.
    var openStage: String { stages.first { !$0.isDone }?.id ?? "todo" }
    var doneStage: String { stages.first(where: \.isDone)?.id ?? "done" }

    func stageID(_ text: String) throws -> String {
        // An ID goes before a name that happens to read the same.
        if let stage = stages.first(where: { $0.id == text }) ?? stages.first(where: { $0.isCalled(text) }) { return stage.id }
        throw Problem("Unknown status. Use one of: " + stages.map { "\($0.title) (\($0.id))" }.joined(separator: ", ") + ".")
    }

    /// Puts another list in place. `moves` gives tasks a status of their own; the rest of a removed one's go to `heir`,
    /// or else to the first that is as finished as it was. Archived tasks too: they may come back.
    mutating func setStages(_ new: [Stage], moves: [String: String] = [:], heir: String = "") throws {
        try require(new.count <= 30 && Set(new.map(\.id)).count == new.count, L("Use up to 30 columns.", "Tối đa 30 cột."))
        try require(new.contains(where: \.isDone) && new.contains { !$0.isDone }, L("Keep at least one open column and one that counts as done.", "Cần ít nhất một cột chưa xong và một cột tính là hoàn thành."))
        for (index, stage) in new.enumerated() {
            try require(!stage.title.trimmingCharacters(in: .whitespaces).isEmpty && stage.title.count <= 40, L("Enter a column name of up to 40 characters.", "Tên cột dài tối đa 40 ký tự."))
            try require(Stage.colors.contains(stage.color), "Unknown status color.")
            try require(!new[..<index].contains { $0.isCalled(stage.title) }, L("There is already a column named “\(stage.title)”.", "Đã có cột tên “\(stage.title)”."))
        }
        let old = stages, ids = Set(new.map(\.id))
        columns = new
        for i in tasks.indices {
            let status = tasks[i].status
            var to = moves[tasks[i].id] ?? status
            if !ids.contains(to) {
                let wasDone = old.contains { $0.id == status && $0.isDone }
                to = ids.contains(heir) ? heir : wasDone ? doneStage : openStage
            }
            if to != status { tasks[i].status = to; tasks[i].touch() }
        }
    }
}
