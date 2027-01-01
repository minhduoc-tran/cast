import SwiftUI

struct TagField: View {
    @EnvironmentObject var model: TasksModel
    let task: WorkItem
    var body: some View {
        VStack(alignment: .leading, spacing: 4) {
            if !task.tags.isEmpty {
                Flow { ForEach(task.tags, id: \.self) { tag in TagChip(name: tag) { model.change([task.id], ["tags": task.tags.filter { $0 != tag }]) } } }.padding(.top, 5)
            }
            Select {
                Icon(.tag, 14, model.look.muted).frame(width: 18); Text(L("Add a tag", "Thêm thẻ")).foregroundColor(model.look.faint.ui)
            } content: {
                ChoiceList(hint: L("Find or add a tag", "Tìm hoặc thêm thẻ"), add: add, isMany: true, empty: L("Type a name, then Return", "Gõ tên rồi nhấn Return")) { model.tagChoices(task.id, $0) }
            }
            .padding(.leading, -6)
        }
        .padding(.leading, 6)
    }
    private func add(_ names: String) {
        // The list stays open: the task may have got others since it was drawn.
        let now = model.tasks[task.id]?.tags ?? []
        let new = names.split(separator: ",").map { $0.trimmingCharacters(in: .whitespaces) }.filter { !$0.isEmpty && !now.contains($0) }
        if !new.isEmpty { model.change([task.id], ["tags": now + new]) }
    }
}

/// Lays its views side by side, and on to the next line.
struct Flow: Layout {
    var spacing: CGFloat = 5
    private func places(_ width: CGFloat, _ views: Subviews) -> (points: [CGPoint], height: CGFloat) {
        var points = [CGPoint](), x: CGFloat = 0, y: CGFloat = 0, row: CGFloat = 0
        for view in views {
            let size = view.sizeThatFits(.unspecified)
            if x > 0, x + size.width > width { x = 0; y += row + spacing; row = 0 }
            points.append(CGPoint(x: x, y: y))
            x += size.width + spacing
            row = max(row, size.height)
        }
        return (points, y + row)
    }
    func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize {
        CGSize(width: proposal.width ?? 200, height: places(proposal.width ?? 200, subviews).height)
    }
    func placeSubviews(in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) {
        for (view, point) in zip(subviews, places(bounds.width, subviews).points) { view.place(at: CGPoint(x: bounds.minX + point.x, y: bounds.minY + point.y), proposal: .unspecified) }
    }
}

/// A heading of the panel with its own "+".
private struct PartHeader: View {
    @EnvironmentObject var model: TasksModel
    let title: String, note: String, tip: String
    let add: (() -> Void)?
    var body: some View {
        VStack(spacing: 0) {
            Line().padding(.top, 10)
            HStack(spacing: 8) {
                Text(title).font(model.look.font(12.5, .semibold))
                Text(note).font(model.look.font(12)).monospacedDigit()
                Spacer()
                if let add { GlyphButton(glyph: .plus, size: 14, padding: 5, tip: tip, action: add) }
            }
            .foregroundColor(model.look.muted.ui).padding(.leading, 20).padding(.trailing, 12).frame(height: 36)
        }
    }
}

struct SubtaskList: View {
    @EnvironmentObject var model: TasksModel
    let task: WorkItem
    @State private var isAdding = false
    @State private var text = ""
    var body: some View {
        let under = model.children[task.id] ?? []
        PartHeader(title: L("Subtasks", "Việc con"), note: under.isEmpty ? "" : "\(under.filter { model.isDone($0) }.count)/\(under.count)", tip: L("New subtask", "Thêm việc con")) { isAdding = true }
        ForEach(under, id: \.id) { child in
            HStack(spacing: 9) {
                StageButton(task: child)
                Button { model.pick(child.id) } label: {
                    HStack { Text(child.title).foregroundColor((model.isDone(child) ? model.look.muted : model.look.text).ui).lineLimit(1); Spacer(minLength: 8); DueLabel(task: child) }.contentShape(Rectangle())
                }
                .buttonStyle(.plain).focusable(false).pointer(.press)
            }
            .padding(.horizontal, 20).frame(height: 27).contextMenu { Entries(model.menu(child.id)) }
        }
        if isAdding {
            HStack(spacing: 9) {
                Image(nsImage: model.mark(model.db.openStage).image(14, model.look))
                QuickField(placeholder: L("Name it, then Return", "Gõ tên rồi nhấn Return"), text: $text,
                           submit: { if model.create(text, parent: task.id) == nil { isAdding = false }; text = "" }, cancel: { isAdding = false; text = "" })
            }
            .padding(.horizontal, 20).frame(height: 27)
        }
    }
}

struct FileList: View {
    @EnvironmentObject var model: TasksModel
    let task: WorkItem
    var body: some View {
        PartHeader(title: L("Files", "Tệp"), note: task.files.isEmpty ? L("drop them here", "thả vào đây") : "\(task.files.count)", tip: L("Add files", "Thêm tệp")) {
            let panel = NSOpenPanel()
            panel.allowsMultipleSelection = true
            panel.canChooseDirectories = false
            if panel.runModal() == .OK { model.attach(panel.urls, to: task.id) }
        }
        ForEach(task.files, id: \.id) { file in
            Button { open(file) } label: {
                HStack(spacing: 9) {
                    Icon(.file, 14, model.look.muted)
                    Text(file.name).lineLimit(1).truncationMode(.middle)
                    Spacer(minLength: 0)
                    Text(ByteCountFormatter.string(fromByteCount: Int64(file.bytes), countStyle: .file)).font(model.look.font(12)).foregroundColor(model.look.muted.ui)
                }
                .padding(.horizontal, 20).frame(height: 27).contentShape(Rectangle())
            }
            .buttonStyle(.plain).focusable(false).pointer(.press).help(L("Open", "Mở"))
            .contextMenu {
                Button(L("Open", "Mở")) { open(file) }
                Button(L("Show in Finder", "Hiện trong Finder")) { if let url = model.url(ofFile: file.id, of: task.id) { NSWorkspace.shared.activateFileViewerSelecting([url]) } }
                Divider()
                Button(L("Delete this copy", "Xoá bản này")) { model.remove(file: file.id, from: task.id) }
            }
        }
    }
    private func open(_ file: Attachment) { if let url = model.url(ofFile: file.id, of: task.id) { NSWorkspace.shared.open(url) } }
}

struct CommentList: View {
    @EnvironmentObject var model: TasksModel
    let task: WorkItem
    private static let ago = RelativeDateTimeFormatter()
    var body: some View {
        PartHeader(title: L("Comments", "Bình luận"), note: task.comments.isEmpty ? "" : "\(task.comments.count)", tip: "", add: nil)
        ForEach(Array(task.comments.enumerated()), id: \.offset) { _, comment in
            VStack(alignment: .leading, spacing: 2) {
                Text(comment.text).textSelection(.enabled).fixedSize(horizontal: false, vertical: true)
                Text(ago(comment.date)).font(model.look.font(11.5)).foregroundColor(model.look.muted.ui)
            }
            .frame(maxWidth: .infinity, alignment: .leading).padding(.horizontal, 20).padding(.bottom, 10)
        }
    }
    private func ago(_ date: Double) -> String {
        Self.ago.locale = Locale(identifier: Look.isVietnamese ? "vi" : "en")
        return Date.now.timeIntervalSince1970 - date < 60 ? L("just now", "vừa xong") : Self.ago.localizedString(for: Date(timeIntervalSince1970: date), relativeTo: .now)
    }
}
