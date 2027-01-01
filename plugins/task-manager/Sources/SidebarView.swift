import SwiftUI

struct SidebarView: View {
    @EnvironmentObject var model: TasksModel

    var body: some View {
        let look = model.look
        VStack(spacing: 0) {
            WindowDragArea().frame(height: 52)
            ScrollView {
                LazyVStack(spacing: 0) {
                    NavRow(scope: .all, glyph: .all, title: L("All tasks", "Tất cả việc"))
                    NavRow(scope: .today, glyph: .calendar, title: L("Today", "Hôm nay"))
                    NavRow(scope: .soon, glyph: .clock, title: L("Next 7 days", "7 ngày tới"))
                    NavRow(scope: .late, glyph: .late, title: L("Overdue", "Quá hạn"))
                    HStack {
                        Text(L("Projects", "Dự án")).font(look.font(12, .semibold)).foregroundColor(look.muted.ui)
                        Spacer()
                        GlyphButton(glyph: .plus, size: 14, padding: 4, tip: L("New project", "Dự án mới") + "  ⇧⌘N") { model.beginProject() }
                    }
                    .padding(.leading, 18).padding(.trailing, 12).frame(height: 30).padding(.top, 12)
                    if let draft = model.projectDraft, draft.id.isEmpty, draft.parent.isEmpty { ProjectField(depth: 0) }
                    ForEach(model.projectRows, id: \.item.id) { row in
                        if model.projectDraft?.id == row.item.id { ProjectField(depth: row.depth) } else { ProjectRow(row: row) }
                        if let draft = model.projectDraft, draft.id.isEmpty, draft.parent == row.item.id { ProjectField(depth: row.depth + 1) }
                    }
                }
                .padding(.bottom, 12)
            }
            NavRow(scope: .archive, glyph: .archive, title: L("Archive", "Lưu trữ"), drop: .archive)
            NavRow(scope: .connect, glyph: .link, title: L("Connect an AI (MCP)", "Kết nối AI (MCP)"))
            Spacer().frame(height: 10)
        }
        .background(look.side.ui, ignoresSafeAreaEdges: [])
    }
}

/// The look the column's rows share, and what can be let go on them.
private struct NavShape: ViewModifier {
    @EnvironmentObject var model: TasksModel
    @EnvironmentObject var dragging: Dragging
    let scope: Scope
    var drop: DropPlace?
    @State private var isHovered = false
    func body(content: Content) -> some View {
        let look = model.look, isTarget = drop != nil && dragging.place == drop
        let row = content.frame(height: 28)
            .background((isTarget ? look.accent.withAlphaComponent(0.25) : model.scope == scope ? look.lit : look.shade(isHovered ? 0.04 : 0)).ui, ignoresSafeAreaEdges: [])
            .contentShape(Rectangle()).onHover { isHovered = $0 }.pointer(.press)
        if let drop { row.onDrop(of: [.text], delegate: PlaceDrop(model: model, place: drop)) } else { row }
    }
}

private struct NavRow: View {
    @EnvironmentObject var model: TasksModel
    let scope: Scope, glyph: Glyph, title: String
    var drop: DropPlace?
    var body: some View {
        let look = model.look, count = model.scopeCounts[scope] ?? 0, isAlert = scope == .late && count > 0
        HStack(spacing: 9) {
            Icon(glyph, 15, isAlert ? look.danger : model.scope == scope ? look.accent : look.muted)
            Text(title).lineLimit(1)
            Spacer(minLength: 0)
            if count > 0 { Text("\(count)").font(look.font(12)).monospacedDigit().foregroundColor((isAlert ? look.danger : look.muted).ui) }
        }
        .padding(.horizontal, 18).modifier(NavShape(scope: scope, drop: drop))
        .onTapGesture { model.scope = scope }
    }
}

private struct ProjectRow: View {
    @EnvironmentObject var model: TasksModel
    let row: Row<Project>
    var body: some View {
        let project = row.item, look = model.look, scope = Scope.project(project.id)
        HStack(spacing: 0) {
            Icon(model.foldedProjects.contains(project.id) ? .chevronRight : .chevronDown, 11, look.muted)
                .opacity(row.hasChildren ? 1 : 0).frame(width: 20, height: 28).contentShape(Rectangle())
                .onTapGesture { if row.hasChildren { model.foldedProjects.formSymmetricDifference([project.id]) } }
            RoundedRectangle(cornerRadius: 2.5).fill(Look.project(project.color).ui).frame(width: 9, height: 9).padding(.trailing, 9)
            Text(project.name).lineLimit(1)
            Spacer(minLength: 4)
            if let count = model.projectCounts[project.id], count > 0 { Text("\(count)").font(look.font(12)).monospacedDigit().foregroundColor(look.muted.ui) }
        }
        .padding(.leading, 2 + 15 * CGFloat(min(row.depth, 6))).padding(.trailing, 18)
        .modifier(NavShape(scope: scope, drop: .project(project.id)))
        .gesture(TapGesture(count: 2).onEnded { model.projectDraft = ProjectDraft(id: project.id, parent: project.parent, name: project.name) })
        .simultaneousGesture(TapGesture().onEnded { model.scope = scope })
        .contextMenu { Entries(model.menu(ofProject: project.id)) }
        .help(project.description)
    }
}

/// A project's name while it is typed, in the row's place.
private struct ProjectField: View {
    @EnvironmentObject var model: TasksModel
    let depth: Int
    var body: some View {
        QuickField(placeholder: L("Project name", "Tên dự án"),
                   text: Binding(get: { model.projectDraft?.name ?? "" }, set: { model.projectDraft?.name = $0 }),
                   submit: model.commitProject, cancel: { model.projectDraft = nil }, leave: model.commitProject)
            .padding(.horizontal, 6).frame(height: 24)
            .overlay(RoundedRectangle(cornerRadius: 5).strokeBorder(model.look.accent.ui))
            .padding(.leading, 15 + 15 * CGFloat(min(depth, 6))).padding(.trailing, 12).frame(height: 28)
    }
}

struct PlaceDrop: DropDelegate {
    let model: TasksModel
    let place: DropPlace
    private var actual: DropPlace { model.actual(place) }
    func validateDrop(info: DropInfo) -> Bool { model.canDrop(actual) || model.dragging.hasLanded }
    func dropEntered(info: DropInfo) { if model.canDrop(actual) { model.dragging.set(actual) } }
    func dropExited(info: DropInfo) { model.dragging.leave(actual) }
    func dropUpdated(info: DropInfo) -> DropProposal? { DropProposal(operation: .move) }
    func performDrop(info: DropInfo) -> Bool { model.drop(on: actual); return true }
}

/// The empty part of the top bar moves the window.
struct WindowDragArea: NSViewRepresentable {
    final class Area: NSView {
        override func mouseDown(with event: NSEvent) {
            if event.clickCount == 2 { window?.performZoom(nil) } else { window?.performDrag(with: event) }
        }
    }
    func makeNSView(context: Context) -> Area { Area() }
    func updateNSView(_ view: Area, context: Context) {}
}
