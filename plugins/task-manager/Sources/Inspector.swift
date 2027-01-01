import SwiftUI

/// The picked task, changed in place. Several picked: what can be set for all of them.
struct Inspector: View {
    /// Given, not read from the model: what slides away still shows what it was about.
    let task: WorkItem?, ids: [String]
    let width: CGFloat
    var body: some View {
        Group {
            if let task { TaskPanel(task: task).id(task.id) } else { ManyPanel(ids: ids) }
        }
        .frame(width: width)
    }
}

private struct Field<Content: View>: View {
    @EnvironmentObject var model: TasksModel
    let name: String
    @ViewBuilder let content: Content
    var body: some View {
        HStack(alignment: .top, spacing: 0) {
            Text(name).font(model.look.font(12.5)).foregroundColor(model.look.muted.ui).frame(width: 88, height: 26, alignment: .leading)
            content.frame(maxWidth: .infinity, minHeight: 26, alignment: .leading)
        }
        .padding(.leading, 20).padding(.trailing, 12)
    }
}

private struct ManyPanel: View {
    @EnvironmentObject var model: TasksModel
    let ids: [String]
    var body: some View {
        let look = model.look
        VStack(alignment: .leading, spacing: 2) {
            HStack {
                Text(L("\(ids.count) tasks", "\(ids.count) việc")).font(look.font(18, .bold))
                Spacer()
                GlyphButton(glyph: .close, size: 14, tip: L("Close", "Đóng") + "  Esc") { model.selection = [] }
            }
            .padding(.leading, 20).padding(.trailing, 10).padding(.top, 12).padding(.bottom, 10)
            let mixed = Text(L("Mixed", "Khác nhau")).foregroundColor(look.muted.ui)
            Field(name: L("Status", "Trạng thái")) { StageSelect(ids: ids) }
            Field(name: L("Due", "Thời hạn")) {
                Select {
                    Icon(.calendar, 14, look.muted).frame(width: 18)
                    if let due = model.common(ids, \.due) { Text(Day.number(due).map { Day.short($0) } ?? L("No date", "Chưa đặt")) } else { mixed }
                } content: { DatePanel(ids: ids) }
            }
            Field(name: L("Assignee", "Người làm")) { PersonSelect(ids: ids) }
            Field(name: L("Priority", "Ưu tiên")) { PrioritySelect(ids: ids) }
            Field(name: L("Project", "Dự án")) {
                ProjectSelect(ids: ids, fills: true) { if let id = model.common(ids, \.project) { ChoiceMark(mark: .dot(Look.project(model.projects[id]?.color ?? ""))); Text(model.path(ofProject: id)).lineLimit(1).truncationMode(.middle) } else { Icon(.list, 14, look.muted).frame(width: 18); mixed } }
            }
            Line().padding(.vertical, 8)
            Button { model.archive(ids) } label: { Lit { Icon(.archive, 14, look.muted); Text(L("Archive", "Lưu trữ")) } }.buttonStyle(.plain).focusable(false).pointer(.press).padding(.leading, 14)
            Spacer()
        }
        .font(look.font())
    }
}

private struct TaskPanel: View {
    @EnvironmentObject var model: TasksModel
    let task: WorkItem
    @State private var title = ""
    @State private var comment = ""
    @State private var isDropTarget = false
    @FocusState private var focus: Place?
    private enum Place { case title }

    var body: some View {
        let look = model.look, ids = [task.id]
        VStack(spacing: 0) {
            HStack(spacing: 4) {
                ProjectSelect(ids: ids, fills: false) {
                    Text("#\(task.number)  ·  " + model.path(ofProject: task.project)).font(look.font(12)).foregroundColor(look.muted.ui).lineLimit(1).truncationMode(.middle)
                }
                .help(L("Move to another project", "Chuyển sang dự án khác"))
                Spacer(minLength: 0)
                GlyphButton(glyph: .archive, size: 15, tip: L("Archive", "Lưu trữ") + "  ⌘⌫") { model.archive(ids) }
                GlyphButton(glyph: .close, size: 15, tip: L("Close", "Đóng") + "  Esc") { model.selection = [] }
            }
            .padding(.leading, 14).padding(.trailing, 10).frame(height: 40)
            ScrollView {
                VStack(alignment: .leading, spacing: 0) {
                    if let parent = model.tasks[task.parent] {
                        Button { model.pick(parent.id) } label: { Lit { Icon(.parent, 12, look.muted); Text(parent.title).font(look.font(12)).foregroundColor(look.muted.ui).lineLimit(1) } }
                            .buttonStyle(.plain).focusable(false).pointer(.press).padding(.leading, 14).help(L("Open the task this is part of", "Mở việc cha"))
                    }
                    TextField("", text: $title, prompt: look.hint(L("Task name", "Tên việc")), axis: .vertical).textFieldStyle(.plain).font(look.font(18, .bold)).lineLimit(1...12)
                        .focused($focus, equals: .title).onSubmit { focus = nil }.onExitCommand { focus = nil }
                        .onChange(of: title) { text in keep("title", text, task.title) }
                        .onChange(of: task.title) { if focus != .title { title = $0 } }
                        .padding(.horizontal, 20).padding(.bottom, 12).padding(.top, 2)
                    fields(ids)
                    Line().padding(.vertical, 10)
                    GrowingText(text: task.description, placeholder: L("Notes", "Ghi chú"), look: look) { text in keep("description", text, task.description) }
                        .padding(.horizontal, 15).frame(minHeight: 44, alignment: .top)
                    SubtaskList(task: task)
                    FileList(task: task)
                    CommentList(task: task)
                }
                .padding(.bottom, 16)
            }
            Line()
            QuickField(placeholder: L("Write a comment", "Viết bình luận"), text: $comment, takesKeys: false,
                       submit: { if !comment.trimmingCharacters(in: .whitespaces).isEmpty { model.comment(comment, on: task.id); comment = "" } }, cancel: { comment = "" })
                .padding(.horizontal, 20).frame(height: 42)
        }
        .font(look.font())
        .overlay { if isDropTarget { RoundedRectangle(cornerRadius: 6).strokeBorder(look.accent.ui, lineWidth: 2).padding(4) } }
        .dropDestination(for: URL.self) { urls, _ in model.attach(urls.filter(\.isFileURL), to: task.id); return true } isTargeted: { isDropTarget = $0 }
        .onAppear { title = task.title }
        .onChange(of: model.titleCalls) { _ in focus = .title }
    }

    /// Writes once typing rests. An empty name is not kept.
    private func keep(_ field: String, _ text: String, _ old: String) {
        let id = task.id
        model.soon(field + id) { [model] in
            let now = text.trimmingCharacters(in: .whitespacesAndNewlines)
            if now != old, !(now.isEmpty && field == "title") { model.change([id], [field: field == "title" ? String(now.prefix(240)) : now]) }
        }
    }

    @ViewBuilder private func fields(_ ids: [String]) -> some View {
        let look = model.look
        Field(name: L("Status", "Trạng thái")) {
            StageSelect(ids: ids)
        }
        Field(name: L("Dates", "Thời hạn")) {
            Select { Icon(.calendar, 14, look.muted).frame(width: 18); dates } content: { DatePanel(ids: ids) }
        }
        Field(name: L("Assignee", "Người làm")) {
            PersonSelect(ids: ids)
        }
        Field(name: L("Priority", "Ưu tiên")) {
            PrioritySelect(ids: ids)
        }
        Field(name: L("Waits for", "Chờ việc")) {
            VStack(alignment: .leading, spacing: 0) {
                ForEach(task.dependencies.compactMap { model.tasks[$0] }, id: \.id) { other in
                    HStack(spacing: 0) {
                        Button { model.pick(other.id) } label: { Lit { Image(nsImage: model.mark(other.status).image(14, look)).frame(width: 18); Text(other.title).lineLimit(1) } }.buttonStyle(.plain).focusable(false).pointer(.press)
                        GlyphButton(glyph: .close, size: 11, padding: 4, tip: L("No longer wait for it", "Không chờ việc này nữa")) { model.change(ids, ["dependencies": task.dependencies.filter { $0 != other.id }]) }
                    }
                }
                Select { Icon(.link, 14, look.muted).frame(width: 18); Text(L("Choose a task", "Chọn việc")).foregroundColor(look.faint.ui) } content: {
                    ChoiceList(hint: L("Find a task", "Tìm việc"), empty: L("Nothing to wait for", "Không có việc nào hợp")) { model.waitChoices(task.id, $0) }
                }
            }
        }
        Field(name: L("Tags", "Thẻ")) { TagField(task: task) }
    }

    private var dates: some View {
        let start = Day.number(task.start), due = Day.number(task.due), isLate = !model.isDone(task) && due.map { $0 < model.today } ?? false
        return HStack(spacing: 5) {
            if let start { Text(Day.short(start, today: model.today)) }
            if start != nil, due != nil { Text("→").foregroundColor(model.look.muted.ui) }
            if let due { Text(Day.short(due, today: model.today)).foregroundColor((isLate ? model.look.danger : due == model.today ? model.look.accent : model.look.text).ui) }
            if start == nil, due == nil { Text(L("No dates", "Chưa đặt")).foregroundColor(model.look.faint.ui) }
        }
    }
}
