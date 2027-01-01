import SwiftUI

/// A column for each status, parted by lines; tasks are rows in them.
struct BoardView: View {
    @EnvironmentObject var model: TasksModel
    /// The columns keep their width when the panel opens beside them: nothing in them moves.
    let room: CGFloat
    private static let end: CGFloat = 44
    var body: some View {
        let stages = model.db.stages, new = model.stageDraft.flatMap { $0.id.isEmpty ? $0.after : nil }
        GeometryReader { space in ScrollViewReader { scroll in
            let width = max((room - Self.end) / CGFloat(stages.count + (new == nil ? 0 : 1)), 210)
            ScrollView(.horizontal, showsIndicators: false) {
                HStack(spacing: 0) {
                    ForEach(stages, id: \.id) { stage in
                        LaneView(stage: stage.id).frame(width: width)
                            .overlay(alignment: .leading) { if stage.id != stages[0].id { Line(isVertical: true) } }
                            .overlay { ColumnEdge(stage: stage.id) }.picksUp(stage.id)
                        if new == stage.id {
                            VStack(spacing: 0) { StageField().padding(.horizontal, 12).frame(height: 42).background(StageBand(stage: nil)); Spacer(minLength: 0) }
                                .frame(width: width).overlay(alignment: .leading) { Line(isVertical: true) }.id("new column")
                        }
                    }
                    VStack(spacing: 0) {
                        GlyphButton(glyph: .plus, size: 15, padding: 6, tip: L("Add a column", "Thêm cột")) { if let last = stages.last { model.beginStage(after: last.id) } }.frame(width: Self.end, height: 42).background(StageBand(stage: nil))
                        Spacer(minLength: 0)
                    }
                    .frame(width: Self.end).overlay(alignment: .leading) { Line(isVertical: true) }
                }
                .frame(height: space.size.height)
            }
            // Once the panel has come in, the picked task may be behind it.
            .onChange(of: model.cursor) { id in
                DispatchQueue.main.asyncAfter(deadline: .now() + 0.22) {
                    guard let id, id == model.cursor, let lane = model.lanes.firstIndex(where: { $0.contains(id) }) else { return }
                    withAnimation(.easeOut(duration: 0.2)) { scroll.scrollTo(model.db.stages[lane].id) }
                }
            }
            .onChange(of: new) { if $0 != nil { DispatchQueue.main.async { scroll.scrollTo("new column") } } }
        } }
    }
}

private struct LaneView: View {
    @EnvironmentObject var model: TasksModel
    let stage: String
    var body: some View {
        let tasks = model.roots(stage)
        VStack(spacing: 0) {
            StageHeader(stage: stage, count: tasks.count)
                .onTapGesture(count: 2) { model.rename(stage: stage) }
                .padding(.leading, 18).padding(.trailing, 10).frame(height: 42).background(StageBand(stage: stage))
            ScrollViewReader { scroll in
                ScrollView {
                    LazyVStack(spacing: 0) {
                        ForEach(Array(tasks.enumerated()), id: \.element.id) { index, task in
                            VStack(spacing: 0) {
                                DropGap(place: .stage(stage, before: task.id))
                                BoardRow(task: task, next: index + 1 < tasks.count ? tasks[index + 1].id : "").picksUp(task.id)
                            }
                            .id(task.id).transition(.asymmetric(insertion: .opacity, removal: .identity))
                        }
                        DropGap(place: .stage(stage, before: ""))
                        DraftField(stage: stage, leading: 18).id("draft")
                    }
                    .padding(.bottom, 40)
                }
                .onChange(of: model.cursor) { id in if let id, tasks.contains(where: { $0.id == id }) { scroll.scrollTo(id) } }
                .onChange(of: model.draft?.stage) { if $0 == stage { scroll.scrollTo("draft") } }
            }
        }
        // Sorted, a column has no places of its own: all of it takes the task.
        .background(DropShade { [order = model.order] in if order != .manual, case .stage(stage, _) = $0 { return true }; return false })
        .contentShape(Rectangle())
        .onTapGesture { model.selection = [] }
        .onDrop(of: [.text], delegate: PlaceDrop(model: model, place: .stage(stage, before: "")))
    }
}

/// "+ New task", and the field it turns into.
struct DraftField: View {
    @EnvironmentObject var model: TasksModel
    let stage: String, leading: CGFloat
    @State private var isHovered = false
    var body: some View {
        let look = model.look
        if model.draft?.stage == stage {
            HStack(spacing: 8) {
                Image(nsImage: model.mark(stage).image(14, look))
                QuickField(placeholder: L("Name it, then Return", "Gõ tên rồi nhấn Return"),
                           text: Binding(get: { model.draft?.text ?? "" }, set: { model.draft?.text = $0 }),
                           submit: model.commitDraft, cancel: { model.draft = nil }, leave: { if model.draft?.stage == stage { model.commitDraft(); model.draft = nil } })
            }
            .padding(.leading, leading).padding(.trailing, 12).frame(height: 38)
        } else {
            Text("+ " + L("New task", "Thêm việc")).font(look.font(12.5)).foregroundColor((isHovered ? look.text : look.faint).ui)
                .frame(maxWidth: .infinity, alignment: .leading).padding(.leading, leading).frame(height: 36)
                .contentShape(Rectangle()).onHover { isHovered = $0 }
                .onTapGesture { model.beginTask(stage) }.pointer(.press)
        }
    }
}

/// What a task's row says. The pointer carries the same while it is dragged.
struct TaskCard: View {
    @EnvironmentObject var model: TasksModel
    let task: WorkItem
    var body: some View {
        let look = model.look, isDone = model.isDone(task)
        VStack(alignment: .leading, spacing: 6) {
            if let parent = model.tasks[task.parent] {
                Text(parent.title).font(look.font(11.5)).foregroundColor(look.muted.ui).lineLimit(1)
            }
            HStack(alignment: .firstTextBaseline, spacing: 8) {
                Text(task.title).font(look.font(13.5, .medium)).foregroundColor((isDone ? look.muted : look.text).ui).lineLimit(3)
                Spacer(minLength: 0)
                PriorityFlag(task: task)
            }
            if hasDetails {
                HStack(spacing: 10) {
                    DueLabel(task: task)
                    SubtaskLabel(task: task)
                    if !task.files.isEmpty { Icon(.file, 12, look.muted).help(L("Has files", "Có tệp đính kèm")) }
                    if isMixed { Text(model.projects[task.project]?.name ?? "").foregroundColor(Look.project(model.projects[task.project]?.color ?? "").ui).lineLimit(1) }
                    Spacer(minLength: 0)
                    Text(task.assignee).lineLimit(1)
                }
                .font(look.font(12)).foregroundColor(look.muted.ui)
            }
            if !task.tags.isEmpty {
                TagRow(tags: task.tags).frame(maxWidth: .infinity, alignment: .leading)
            }
        }
        .padding(.leading, 18).padding(.trailing, 16).padding(.vertical, 11)
    }

    /// Whether the tasks shown may be of more than one project.
    private var isMixed: Bool { if case .project(let id) = model.scope { return id != task.project }; return true }
    private var hasDetails: Bool { !task.due.isEmpty || model.children[task.id] != nil || !task.assignee.isEmpty || !task.files.isEmpty || isMixed }
}

private struct BoardRow: View {
    @EnvironmentObject var model: TasksModel
    let task: WorkItem, next: String
    @State private var isHovered = false
    @State private var size = CGSize(width: 210, height: 60)

    var body: some View {
        let isPicked = model.selection.contains(task.id)
        TaskCard(task: task)
        .background(RowBack(isPicked: isPicked, isHovered: isHovered))
        .overlay(alignment: .bottom) { if !isPicked { Line() } }
        .background(GeometryReader { space in Color.clear.onAppear { measure(space.size) }.onChange(of: space.size) { measure($0) } })
        .contentShape(Rectangle()).onHover { isHovered = $0 }
        .onTapGesture { model.pick(task.id, NSEvent.modifierFlags) }.pointer(.grab)
        .contextMenu { Entries(model.menu(task.id)) }
        .onDrag { model.drag(task.id) } preview: { Carried(model: model, count: model.targets(task.id).count) { TaskCard(task: task).frame(width: size.width) } }
        .onDrop(of: [.text], delegate: RowDrop(model: model, stage: task.status, above: task.id, below: next, height: size.height))
    }
    private func measure(_ now: CGSize) { size = now; model.dragging.heights[task.id] = now.height }
}

/// Above the row in its upper half, below it in the lower.
struct RowDrop: DropDelegate {
    let model: TasksModel
    let stage: String, above: String, below: String
    let height: CGFloat
    private func place(_ info: DropInfo) -> DropPlace { model.actual(.stage(stage, before: info.location.y < height / 2 ? above : below)) }
    func validateDrop(info: DropInfo) -> Bool { model.canDrop(place(info)) || model.dragging.hasLanded }
    func dropUpdated(info: DropInfo) -> DropProposal? {
        let place = place(info)
        guard model.canDrop(place) else { return DropProposal(operation: model.dragging.hasLanded ? .move : .cancel) }
        model.dragging.set(place)
        return DropProposal(operation: .move)
    }
    func dropExited(info: DropInfo) { model.dragging.leave(place(info)) }
    func performDrop(info: DropInfo) -> Bool { model.drop(on: place(info)); return true }
}
