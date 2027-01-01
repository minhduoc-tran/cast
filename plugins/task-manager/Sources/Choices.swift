import SwiftUI

/// One of the values a field can have.
struct Choice: Identifiable {
    enum Mark { case none, glyph(Glyph, NSColor), stage(StageMark), dot(NSColor), person(String) }
    let id: String, title: String
    var mark = Mark.none
    var isOn = false
    var depth = 0
    let pick: () -> Void
    var entry: Entry { .item(title, isOn: isOn, pick) }
}

struct ChoiceMark: View {
    @EnvironmentObject var model: TasksModel
    let mark: Choice.Mark
    var body: some View {
        switch mark {
        case .none: EmptyView()
        case .glyph(let glyph, let color): Icon(glyph, 14, color).frame(width: 18)
        case .stage(let mark): Image(nsImage: mark.image(14, model.look)).frame(width: 18)
        case .dot(let color): Circle().fill(color.ui).frame(width: 8, height: 8).frame(width: 18)
        case .person(let name): Avatar(name: name)
        }
    }
}

/// The first letter of the name one is called by: the last word in Vietnamese, the first elsewhere.
struct Avatar: View {
    let name: String
    var body: some View {
        let words = name.split(separator: " "), letter = (Look.isVietnamese ? words.last : words.first)?.first.map { String($0).uppercased() } ?? "?"
        Text(letter).font(.system(size: 10, weight: .semibold)).foregroundColor(Look.tag(name).ui)
            .frame(width: 18, height: 18).background(Circle().fill(Look.tag(name).withAlphaComponent(0.18).ui))
    }
}

/// A field whose value is chosen from a list that opens under it.
struct Select<Label: View, Content: View>: View {
    @EnvironmentObject var model: TasksModel
    /// Takes all the room there is, so every field of a form is as wide as the next.
    var fills = true
    @ViewBuilder let label: Label
    @ViewBuilder let content: () -> Content
    @State private var isOpen = false
    var body: some View {
        Lit(fills: fills, isOpen: isOpen, press: { view in
            isOpen = true
            Popup.show(from: view, model, content()) { isOpen = false }
        }) { label }
    }
}

/// The rows of a choice. The arrow keys go through them, Return takes one.
struct ChoiceList: View {
    @EnvironmentObject var model: TasksModel
    /// What to say in the field that finds one; without it there is no field.
    var hint: String?
    /// Takes what was typed when it is none of the rows.
    var add: ((String) -> Void)?
    /// More than one can be on.
    var isMany = false
    var empty = ""
    let choices: (String) -> [Choice]
    @State private var query = ""
    @State private var cursor: String?

    private var words: String { query.trimmingCharacters(in: .whitespaces) }
    private var rows: [Choice] {
        let rows = choices(words)
        guard let add, !words.isEmpty, !rows.contains(where: { $0.title.caseInsensitiveCompare(words) == .orderedSame }) else { return rows }
        let new = words
        return rows + [Choice(id: "\n", title: L("Add “\(new)”", "Thêm “\(new)”"), mark: .glyph(.plus, model.look.muted)) { add(new) }]
    }

    var body: some View {
        let rows = rows, look = model.look
        VStack(spacing: 0) {
            if let hint {
                QuickField(placeholder: hint, text: $query, submit: {}, cancel: {}).padding(.horizontal, 13).frame(height: 36)
                Line()
            }
            if rows.isEmpty {
                Text(empty).foregroundColor(look.faint.ui).frame(maxWidth: .infinity, alignment: .leading).padding(.horizontal, 13).frame(height: 40)
            } else {
                ScrollViewReader { scroll in
                    ScrollView {
                        VStack(spacing: 0) { ForEach(rows) { row in line(row) } }.padding(5)
                    }
                    .frame(height: min(CGFloat(rows.count) * 30 + 10, 280))
                    .onChange(of: cursor) { if let id = $0 { scroll.scrollTo(id) } }
                    .onAppear { if let id = cursor { scroll.scrollTo(id, anchor: .center) } }
                }
            }
        }
        .frame(width: Popup.current?.listWidth ?? 236)
        .onAppear { cursor = (rows.first(where: \.isOn) ?? rows.first)?.id; Popup.current?.keys = key }
        .onChange(of: query) { _ in cursor = self.rows.first?.id }
    }

    private func line(_ row: Choice) -> some View {
        let look = model.look
        return HStack(spacing: 8) {
            ChoiceMark(mark: row.mark)
            Text(row.title).lineLimit(1).truncationMode(.middle)
            Spacer(minLength: 4)
            if row.isOn { Icon(.check, 14, look.accent) }
        }
        .padding(.leading, 8 + 14 * CGFloat(min(row.depth, 5))).padding(.trailing, 8).frame(height: 30)
        .background(RoundedRectangle(cornerRadius: 6).fill(look.shade(cursor == row.id ? 0.07 : 0).ui))
        .contentShape(Rectangle()).onHover { if $0 { cursor = row.id } }.pointer(.press)
        .onTapGesture { take(row) }.id(row.id)
    }

    private func take(_ row: Choice) {
        if isMany { query = "" } else { Popup.current?.close() }
        row.pick()
    }

    private func key(_ event: NSEvent) -> Bool {
        let rows = rows, at = rows.firstIndex { $0.id == cursor }
        switch event.keyCode {
        case 125, 126:
            if !rows.isEmpty { cursor = rows[at.map { ($0 + (event.keyCode == 125 ? 1 : rows.count - 1)) % rows.count } ?? 0].id }
        case 36, 76: if let at { take(rows[at]) }
        case 49 where hint == nil: if let at { take(rows[at]) }
        default: return false
        }
        return true
    }
}

extension TasksModel {
    private func find(_ choices: [Choice], _ words: String) -> [Choice] { words.isEmpty ? choices : choices.filter { $0.title.localizedStandardContains(words) } }

    func stageChoices(_ ids: [String]) -> [Choice] {
        let now = common(ids, \.status)
        return db.stages.map { stage in Choice(id: stage.id, title: stage.title, mark: .stage(mark(stage.id)), isOn: stage.id == now) { self.change(ids, ["status": stage.id]) } }
    }
    func priorityChoices(_ ids: [String]) -> [Choice] {
        let now = common(ids, \.priority)
        return priorities.reversed().map { level in Choice(id: level, title: Names.priority(level), mark: .glyph(.flag, look.priority(level)), isOn: level == now) { self.change(ids, ["priority": level]) } }
    }
    func personChoices(_ ids: [String], _ words: String = "") -> [Choice] {
        let now = common(ids, \.assignee)
        let none = Choice(id: "", title: L("No one", "Chưa giao"), mark: .glyph(.person, look.faint), isOn: now == "") { self.change(ids, ["assignee": ""]) }
        return (words.isEmpty ? [none] : []) + find(people.map { name in Choice(id: name, title: name, mark: .person(name), isOn: name == now) { self.change(ids, ["assignee": name]) } }, words)
    }
    /// As a tree; what was searched for by its whole path.
    func projectChoices(_ ids: [String], _ words: String = "") -> [Choice] {
        let now = common(ids, \.project), under = Dictionary(grouping: db.projects.filter { projects[$0.id] != nil }, by: \.parent)
        func visit(_ parent: String, _ depth: Int) -> [Choice] {
            (under[parent] ?? []).flatMap { project in
                [Choice(id: project.id, title: words.isEmpty ? project.name : path(ofProject: project.id), mark: .dot(Look.project(project.color)), isOn: project.id == now, depth: words.isEmpty ? depth : 0) { self.move(ids, toProject: project.id) }]
                    + visit(project.id, depth + 1)
            }
        }
        return find(visit("", 0), words)
    }
    func tagChoices(_ id: String, _ words: String = "") -> [Choice] {
        let now = tasks[id]?.tags ?? []
        return find(tags.map { tag in Choice(id: tag, title: tag, mark: .dot(Look.tag(tag)), isOn: now.contains(tag)) {
            self.change([id], ["tags": now.contains(tag) ? now.filter { $0 != tag } : now + [tag]])
        } }, words)
    }
    /// Tasks this one could wait for: open ones of its project, or any that is searched for.
    func waitChoices(_ id: String, _ words: String) -> [Choice] {
        let project = tasks[id]?.project
        return db.tasks.lazy.filter { task in
            self.tasks[task.id] != nil && (words.isEmpty ? task.project == project && !self.isDone(task) : ("#\(task.number) " + task.title).localizedStandardContains(words)) && self.canWait(id, for: task.id)
        }.prefix(12).map { task in Choice(id: task.id, title: task.title, mark: .stage(self.mark(task.status))) { self.wait(id, for: task.id) } }
    }
}
