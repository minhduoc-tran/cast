import SwiftUI

struct RootView: View {
    @EnvironmentObject var model: TasksModel
    @Environment(\.accessibilityReduceMotion) private var isStill
    private let nav: CGFloat = 210

    var body: some View {
        let look = model.look, isOpen = hasTasks && !model.selection.isEmpty, slide: Animation? = isStill ? nil : .easeOut(duration: 0.2)
        GeometryReader { space in
            HStack(spacing: 0) {
                if !model.isNavHidden { HStack(spacing: 0) { SidebarView().frame(width: nav); Line(isVertical: true) }.transition(.move(edge: .leading)) }
                VStack(spacing: 0) {
                    TopBar(isNarrow: space.size.width < 1000)
                    Line()
                    HStack(spacing: 0) {
                        content(space.size.width - (model.isNavHidden ? 0 : nav + 1)).frame(maxWidth: .infinity, maxHeight: .infinity).clipped()
                        if isOpen {
                            HStack(spacing: 0) { Line(isVertical: true); Inspector(task: model.picked, ids: model.picked == nil ? model.targets(model.selection.first ?? "") : [], width: space.size.width < 1050 ? 300 : 330) }
                                .transition(.move(edge: .trailing))
                        }
                    }
                    .clipped()
                    .animation(slide, value: isOpen)
                }
            }
            .animation(slide, value: model.isNavHidden)
        }
        .environmentObject(model.dragging)
        .font(look.font()).foregroundColor(look.text.ui).tint(look.accent.ui)
        .background(look.panel.ui, ignoresSafeAreaEdges: [])
        .overlay(alignment: .bottom) { if let problem = model.problem { ProblemBar(text: problem) } }
        .ignoresSafeArea()
        .preferredColorScheme(look.isDark ? .dark : .light)
    }

    private var hasTasks: Bool { model.scope != .archive && model.scope != .connect }

    /// `width` is the room there is without the panel on the right.
    @ViewBuilder private func content(_ width: CGFloat) -> some View {
        switch model.scope {
        case .archive: ArchiveView()
        case .connect: ConnectView()
        default:
            if model.shown.isEmpty, model.draft == nil { EmptyPage() } else {
                switch model.mode {
                case .board: BoardView(room: width)
                case .list: ListView()
                case .gantt: GanttView()
                }
            }
        }
    }
}

private struct EmptyPage: View {
    @EnvironmentObject var model: TasksModel
    var body: some View {
        let look = model.look, isFiltered = !model.query.isEmpty || model.filters.count > 0
        VStack(spacing: 10) {
            Text(isFiltered ? L("No task matches", "Không có việc nào khớp") : model.scope == .late ? L("Nothing is overdue", "Không có việc nào quá hạn") : L("No tasks here yet", "Chưa có việc nào"))
                .font(look.font(15, .semibold))
            if isFiltered {
                Button(L("Show all", "Bỏ tìm và lọc")) { model.query = ""; model.filters = Filters() }.buttonStyle(.plain).focusable(false).pointer(.press).foregroundColor(look.accent.ui)
            } else if model.scope != .late {
                Button(L("New task", "Thêm việc") + "  ⌘N") { model.beginTask() }.buttonStyle(.plain).focusable(false).pointer(.press).foregroundColor(look.accent.ui)
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
    }
}

/// Why something could not be done; it goes away by itself.
private struct ProblemBar: View {
    @EnvironmentObject var model: TasksModel
    let text: String
    var body: some View {
        HStack(spacing: 10) {
            Text(text).lineLimit(3)
            GlyphButton(glyph: .close, size: 12, padding: 4, color: model.look.panel, tip: L("Close", "Đóng")) { model.problem = nil }
        }
        .foregroundColor(model.look.panel.ui).padding(.leading, 14).padding(.trailing, 8).padding(.vertical, 8)
        .background(RoundedRectangle(cornerRadius: 8).fill(model.look.text.ui)).frame(maxWidth: 460).padding(.bottom, 20)
        .task(id: text) { try? await Task.sleep(nanoseconds: 6_000_000_000); if !Task.isCancelled { model.problem = nil } }
    }
}

struct TopBar: View {
    @EnvironmentObject var model: TasksModel
    let isNarrow: Bool
    @FocusState private var isSearching: Bool

    var body: some View {
        let look = model.look
        HStack(spacing: 8) {
            if model.isNavHidden { Spacer().frame(width: 74) }
            GlyphButton(glyph: .sidebar, size: 17, tip: L("Show or hide the sidebar", "Ẩn hiện thanh bên") + "  ⇧⌘L") { model.isNavHidden.toggle() }
            VStack(alignment: .leading, spacing: 2) {
                Text(title).font(look.font(17, .bold)).lineLimit(1)
                if !note.isEmpty { Text(note).font(look.font(12)).foregroundColor(look.muted.ui).lineLimit(1) }
            }
            .layoutPriority(1)
            Spacer(minLength: 12)
            if model.scope != .archive, model.scope != .connect {
                HStack(spacing: 6) {
                    Icon(.search, 14, look.muted)
                    TextField("", text: $model.query, prompt: look.hint(L("Find tasks", "Tìm việc"))).textFieldStyle(.plain).focused($isSearching)
                        .onExitCommand { model.query = ""; isSearching = false }.onSubmit { isSearching = false }
                    if !model.query.isEmpty { GlyphButton(glyph: .close, size: 11, padding: 2, tip: L("Clear", "Xoá")) { model.query = "" } }
                }
                .padding(.horizontal, 9).frame(width: isNarrow ? 130 : 190, height: 28).background(RoundedRectangle(cornerRadius: 7).fill(look.shade(0.055).ui))
                .help(L("Find tasks", "Tìm việc") + "  ⌘F")
                Drop(entries: model.filterEntries) {
                    Icon(.filter, 16, isFiltered ? look.accent : look.muted)
                    if model.filters.count > 0 { Text("\(model.filters.count)").font(look.font(12, .semibold)).foregroundColor(look.accent.ui) }
                }
                .help(L("Filter and sort", "Lọc và sắp xếp"))
                HStack(spacing: 0) {
                    ForEach(Mode.allCases, id: \.self) { mode in ModeButton(mode: mode) }
                }
                .padding(2).background(RoundedRectangle(cornerRadius: 7).fill(look.shade(0.055).ui))
                GlyphButton(glyph: .plus, size: 19, padding: 5, color: look.accent, tip: L("New task", "Việc mới") + "  ⌘N") { model.beginTask() }
            }
        }
        .padding(.leading, 12).padding(.trailing, 12).frame(height: 52)
        .background(WindowDragArea())
        .onChange(of: model.searchCalls) { _ in isSearching = true }
    }

    private var isFiltered: Bool { model.filters.count > 0 || model.order != .manual }
    private var title: String {
        switch model.scope {
        case .all: return L("All tasks", "Tất cả việc")
        case .today: return L("Today", "Hôm nay")
        case .soon: return L("Next 7 days", "7 ngày tới")
        case .late: return L("Overdue", "Quá hạn")
        case .archive: return L("Archive", "Lưu trữ")
        case .connect: return L("Connect an AI (MCP)", "Kết nối AI (MCP)")
        case .project(let id): return model.projects[id]?.name ?? ""
        }
    }
    private var note: String {
        let count = model.shown.count
        switch model.scope {
        case .archive, .connect: return ""
        case .today, .soon, .late: return count == 0 ? "" : L(count == 1 ? "1 task" : "\(count) tasks", "\(count) việc")
        case .all, .project:
            let done = model.shown.filter { model.isDone($0) }.count
            return count == 0 ? "" : L("\(done) of \(count) done", "\(done) trên \(count) việc xong")
        }
    }
}

private struct ModeButton: View {
    @EnvironmentObject var model: TasksModel
    let mode: Mode
    var body: some View {
        let isOn = model.mode == mode, look = model.look
        let (glyph, name): (Glyph, String) = mode == .board ? (.board, "Kanban  ⌘1") : mode == .list ? (.list, L("List", "Danh sách") + "  ⌘2") : (.gantt, "Gantt  ⌘3")
        Button { model.mode = mode } label: {
            Icon(glyph, 16, isOn ? look.accent : look.muted).frame(width: 30, height: 24)
                .background(RoundedRectangle(cornerRadius: 5.5).fill((isOn ? look.isDark ? look.shade(0.14) : look.panel : .clear).ui)).contentShape(Rectangle())
        }
        .buttonStyle(.plain).focusable(false).pointer(.press).help(name)
    }
}
