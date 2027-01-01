import SwiftUI

/// What was put away: brought back from here, or deleted for good.
struct ArchiveView: View {
    @EnvironmentObject var model: TasksModel
    var body: some View {
        let projects = model.db.projects.filter(\.archived), tasks = model.db.tasks.filter(\.archived)
        if projects.isEmpty, tasks.isEmpty {
            Text(L("Nothing is archived", "Chưa lưu trữ gì")).font(model.look.font(15, .semibold)).frame(maxWidth: .infinity, maxHeight: .infinity)
        } else {
            ScrollView {
                LazyVStack(spacing: 0) {
                    ForEach(projects, id: \.id) { project in
                        ArchiveRow(name: project.name, note: L("Project", "Dự án"), restore: { model.restore(project: project.id) }, delete: { model.purge(project.id, isProject: true, name: project.name) }) {
                            RoundedRectangle(cornerRadius: 2.5).fill(Look.project(project.color).ui).frame(width: 9, height: 9).frame(width: 14)
                        }
                    }
                    ForEach(tasks, id: \.id) { task in
                        ArchiveRow(name: task.title, note: model.db.projects.first { $0.id == task.project }?.name ?? "", restore: { model.restore([task.id]) }, delete: { model.purge(task.id, isProject: false, name: task.title) }) {
                            Image(nsImage: model.mark(task.status).image(14, model.look))
                        }
                    }
                }
            }
        }
    }
}

private struct ArchiveRow<Mark: View>: View {
    @EnvironmentObject var model: TasksModel
    let name: String, note: String
    let restore: () -> Void, delete: () -> Void
    @ViewBuilder let mark: Mark
    @State private var isHovered = false
    var body: some View {
        HStack(spacing: 10) {
            mark
            Text(name).lineLimit(1)
            Text(note).font(model.look.font(12)).foregroundColor(model.look.muted.ui).lineLimit(1)
            Spacer()
            Button(L("Restore", "Khôi phục"), action: restore).pointer(.press).foregroundColor(model.look.accent.ui)
            Button(L("Delete", "Xoá hẳn"), action: delete).pointer(.press).foregroundColor(model.look.danger.ui)
        }
        .buttonStyle(.plain).focusable(false).padding(.horizontal, 20).frame(height: 36)
        .background(RowBack(isPicked: false, isHovered: isHovered)).onHover { isHovered = $0 }
        .overlay(alignment: .bottom) { Line() }
    }
}

/// How Claude, Codex and others are told of this app's MCP server.
struct ConnectView: View {
    @EnvironmentObject var model: TasksModel
    var body: some View {
        let look = model.look, path = Bundle.main.executablePath ?? "", quoted = "\"" + path + "\""
        ScrollView {
            VStack(alignment: .leading, spacing: 0) {
                Text(L("An assistant can read and change your tasks here on this Mac: list, add, edit, comment, archive. It cannot open files or delete anything for good. Connect only the ones you trust.",
                       "Trợ lý AI đọc và sửa được việc của bạn ngay trên máy này: liệt kê, thêm, sửa, bình luận, lưu trữ. Nó không mở được tệp và không xoá hẳn được gì. Chỉ kết nối trợ lý bạn tin."))
                    .foregroundColor(look.muted.ui).lineSpacing(3).padding(20)
                part("Claude Code", "claude mcp add cast-tasks -s user -- \(quoted) --mcp")
                part("Codex", "codex mcp add cast-tasks -- \(quoted) --mcp")
                part(L("Others (JSON)", "Ứng dụng khác (JSON)"), "{\n  \"mcpServers\": {\n    \"cast-tasks\": {\n      \"command\": \(quoted),\n      \"args\": [\"--mcp\"]\n    }\n  }\n}")
                Text(L("Run the command in Terminal, then start the assistant again.", "Chạy lệnh trong Terminal rồi mở lại trợ lý.")).font(look.font(12)).foregroundColor(look.muted.ui).padding(20)
            }
            .frame(maxWidth: 720, alignment: .leading).frame(maxWidth: .infinity, alignment: .leading)
        }
    }
    private func part(_ name: String, _ text: String) -> some View {
        VStack(alignment: .leading, spacing: 6) {
            Line()
            HStack { Text(name).font(model.look.font(13, .semibold)); Spacer(); CopyButton(text: text) }.padding(.leading, 20).padding(.trailing, 12).padding(.top, 6)
            Text(text).font(.system(size: 12, design: .monospaced)).textSelection(.enabled).fixedSize(horizontal: false, vertical: true).padding(.horizontal, 20).padding(.bottom, 14)
        }
    }
}

private struct CopyButton: View {
    @EnvironmentObject var model: TasksModel
    let text: String
    @State private var isDone = false
    var body: some View {
        GlyphButton(glyph: isDone ? .check : .copy, size: 15, color: isDone ? model.look.accent : nil, tip: L("Copy", "Sao chép")) {
            NSPasteboard.general.clearContents()
            NSPasteboard.general.setString(text, forType: .string)
            isDone = true
            DispatchQueue.main.asyncAfter(deadline: .now() + 1.2) { isDone = false }
        }
    }
}
