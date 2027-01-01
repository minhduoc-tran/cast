import SwiftUI

/// A menu as plain data: the same one opens from SwiftUI rows, buttons and the Gantt view.
enum Entry {
    case item(String, isOn: Bool = false, isEnabled: Bool = true, () -> Void)
    case menu(String, [Entry])
    case line
}

private final class ActionItem: NSMenuItem {
    private let work: () -> Void
    init(_ title: String, _ work: @escaping () -> Void) {
        self.work = work
        super.init(title: title, action: #selector(act), keyEquivalent: "")
        target = self
    }
    required init(coder: NSCoder) { fatalError("not used") }
    @objc private func act() { work() }
}

extension NSMenu {
    convenience init(_ entries: [Entry]) {
        self.init()
        autoenablesItems = false
        for entry in entries {
            switch entry {
            case .line: addItem(.separator())
            case .menu(let title, let entries): addItem(withTitle: title, action: nil, keyEquivalent: "").submenu = NSMenu(entries)
            case .item(let title, let isOn, let isEnabled, let work):
                let item = ActionItem(title, work)
                item.state = isOn ? .on : .off
                item.isEnabled = isEnabled
                addItem(item)
            }
        }
    }
}

/// The same entries in a SwiftUI `contextMenu`.
struct Entries: View {
    let entries: [Entry]
    init(_ entries: [Entry]) { self.entries = entries }
    var body: some View {
        ForEach(Array(entries.enumerated()), id: \.offset) { _, entry in
            switch entry {
            case .line: Divider()
            case .menu(let title, let entries): Menu(title) { Entries(entries) }
            case .item(let title, let isOn, let isEnabled, let work):
                if isOn { Toggle(title, isOn: Binding(get: { true }, set: { _ in work() })) } else { Button(title, action: work).disabled(!isEnabled) }
            }
        }
    }
}

extension TasksModel {
    /// The value all of these share, if they do.
    func common<T: Equatable>(_ ids: [String], _ value: (WorkItem) -> T) -> T? {
        let all = ids.compactMap { tasks[$0] }.map(value)
        return all.first.flatMap { first in all.allSatisfy { $0 == first } ? first : nil }
    }

    func stageEntries(_ ids: [String]) -> [Entry] { stageChoices(ids).map(\.entry) }
    func priorityEntries(_ ids: [String]) -> [Entry] { priorityChoices(ids).map(\.entry) }
    func personEntries(_ ids: [String]) -> [Entry] { personChoices(ids).map(\.entry) }
    func projectEntries(_ ids: [String]) -> [Entry] {
        let now = common(ids, \.project)
        return projects.keys.map { ($0, path(ofProject: $0)) }.sorted { $0.1.localizedStandardCompare($1.1) == .orderedAscending }
            .map { id, path in .item(path, isOn: id == now) { self.move(ids, toProject: id) } }
    }
    func dueEntries(_ ids: [String]) -> [Entry] {
        func set(_ day: Int?) -> () -> Void { { self.setDue(ids, day) } }
        let monday = today + 7 - Day.weekday(today)
        return [.item(L("Today", "Hôm nay"), set(today)), .item(L("Tomorrow", "Ngày mai"), set(today + 1)),
                .item(L("Next Monday", "Thứ Hai tới"), set(monday)), .item(L("In two weeks", "Hai tuần nữa"), set(today + 14)),
                .line, .item(L("No date", "Không có hạn"), set(nil))]
    }

    /// What a right click on a task offers.
    func menu(_ id: String) -> [Entry] {
        let ids = targets(id)
        guard let task = tasks[id] else { return [] }
        var entries: [Entry] = [
            .menu(L("Status", "Trạng thái"), stageEntries(ids)),
            .menu(L("Priority", "Ưu tiên"), priorityEntries(ids)),
            .menu(L("Due", "Thời hạn"), dueEntries(ids)),
            .menu(L("Assignee", "Người làm"), personEntries(ids)),
            .menu(L("Move to project", "Chuyển sang dự án"), projectEntries(ids)),
            .line,
        ]
        if ids.count == 1 {
            if tasks[task.parent] != nil { entries.append(.item(L("Make it a task of its own", "Tách khỏi việc cha")) { self.change([id], ["parent": ""]) }) }
            entries += [.item(L("Duplicate", "Nhân đôi")) { self.duplicate(id) }, .line]
        }
        entries.append(.item(ids.count == 1 ? L("Archive", "Lưu trữ") : L("Archive \(ids.count) tasks", "Lưu trữ \(ids.count) việc")) { self.archive(ids) })
        return entries
    }

    func menu(ofProject id: String) -> [Entry] {
        guard let project = projects[id] else { return [] }
        let inside = db.subtree([id], projectsOnly: true)
        let places: [Entry] = [.item(L("Top level", "Ngoài cùng"), isOn: project.parent.isEmpty) { self.change(project: id, ["parent": ""]) }, .line]
            + projects.keys.filter { !inside.contains($0) }.map { ($0, path(ofProject: $0)) }.sorted { $0.1.localizedStandardCompare($1.1) == .orderedAscending }
                .map { to, path in .item(path, isOn: project.parent == to) { self.change(project: id, ["parent": to]) } }
        return [
            .item(L("New task", "Việc mới")) { self.scope = .project(id); self.beginTask() },
            .item(L("New subproject", "Dự án con mới")) { self.beginProject(under: id) },
            .line,
            .item(L("Rename", "Đổi tên")) { self.projectDraft = ProjectDraft(id: id, parent: project.parent, name: project.name) },
            .menu(L("Color", "Màu"), palette.map { color in .item(Names.color(color), isOn: project.color == color) { self.change(project: id, ["color": color]) } }),
            .menu(L("Move into", "Chuyển vào"), places),
            .line,
            .item(L("Archive", "Lưu trữ")) { self.archive(project: id) },
        ]
    }

    func filterEntries() -> [Entry] {
        func toggle(_ path: WritableKeyPath<Filters, String?>, _ value: String, _ name: String) -> Entry {
            .item(name, isOn: filters[keyPath: path] == value) { self.filters[keyPath: path] = self.filters[keyPath: path] == value ? nil : value }
        }
        func none(_ entries: [Entry]) -> [Entry] { entries.isEmpty ? [.item(L("None yet", "Chưa có"), isEnabled: false) {}] : entries }
        var entries: [Entry] = [
            .menu(L("Priority", "Ưu tiên"), priorities.reversed().map { toggle(\.priority, $0, Names.priority($0)) }),
            .menu(L("Assignee", "Người làm"), none(people.map { toggle(\.assignee, $0, $0) })),
            .menu(L("Tag", "Thẻ"), none(tags.map { toggle(\.tag, $0, $0) })),
        ]
        if case .project(let id) = scope, db.projects.contains(where: { $0.parent == id && !$0.archived }) {
            entries.append(.item(L("Leave out subprojects", "Bỏ việc của dự án con"), isOn: filters.isDirect) { self.filters.isDirect.toggle() })
        }
        let orders: [(Order, String)] = [(.manual, L("By hand", "Tự xếp")), (.due, L("Due date", "Thời hạn")), (.priority, L("Priority", "Ưu tiên")), (.title, L("Name", "Tên"))]
        entries += [.line, .menu(L("Sort by", "Sắp xếp theo"), orders.map { order, name in .item(name, isOn: self.order == order) { self.order = order } })]
        if filters.count > 0 { entries += [.line, .item(L("Clear filters", "Bỏ lọc")) { self.filters = Filters() }] }
        return entries
    }
}
