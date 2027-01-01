import SwiftUI

/// Tasks under the status they have, with their subtasks under them.
struct ListView: View {
    @EnvironmentObject var model: TasksModel
    var body: some View {
        GeometryReader { space in ScrollViewReader { scroll in
            ScrollView {
                LazyVStack(spacing: 0) {
                    ForEach(model.db.stages, id: \.id) { stage in
                        GroupView(stage: stage.id, isNarrow: space.size.width < 520)
                        if model.stageDraft?.id == "", model.stageDraft?.after == stage.id { StageField().padding(.leading, 32).padding(.trailing, 18).frame(height: 36).padding(.top, 4) }
                    }
                    AddStage()
                }
                .padding(.bottom, 40)
            }
            .contentShape(Rectangle()).onTapGesture { model.selection = [] }
            .onChange(of: model.cursor) { if let id = $0 { scroll.scrollTo(model.rowID(id)) } }
            .onChange(of: model.draft?.stage) { if let stage = $0 { scroll.scrollTo("draft " + stage) } }
        } }
    }
}

/// "+ New status", after the last group.
private struct AddStage: View {
    @EnvironmentObject var model: TasksModel
    @State private var isHovered = false
    var body: some View {
        Text("+ " + L("New status", "Thêm trạng thái")).font(model.look.font(12.5)).foregroundColor((isHovered ? model.look.text : model.look.faint).ui)
            .frame(maxWidth: .infinity, alignment: .leading).padding(.leading, 32).frame(height: 36).padding(.top, 4)
            .contentShape(Rectangle()).onHover { isHovered = $0 }
            .onTapGesture { if let last = model.db.stages.last { model.beginStage(after: last.id) } }.pointer(.press)
    }
}

private struct GroupView: View {
    @EnvironmentObject var model: TasksModel
    let stage: String, isNarrow: Bool
    var body: some View {
        let look = model.look, roots = model.roots(stage), isOpen = !model.foldedStages.contains(stage)
        HStack(spacing: 8) {
            Icon(isOpen ? .chevronDown : .chevronRight, 11, look.muted).frame(width: 14, height: 36).contentShape(Rectangle()).pointer(.press)
            StageHeader(stage: stage, count: roots.count)
        }
        .padding(.leading, 10).padding(.trailing, 10).frame(height: 36)
        .contentShape(Rectangle())
        .onTapGesture { model.foldedStages.formSymmetricDifference([stage]) }
        .background(DropShade { $0 == .column(stage) || $0 == .stage(stage, before: "") && !isOpen }).background(StageBand(stage: stage)).picksUp(stage)
        .onDrop(of: [.text], delegate: PlaceDrop(model: model, place: .stage(stage, before: isOpen ? roots.first?.id ?? "" : "")))
        if isOpen {
            let rows = model.tree(roots)
            // A row that goes to another group is a new one there: under one ID SwiftUI would keep showing the old status.
            ForEach(rows.enumerated().map { ($0, $1, stage + $1.item.id) }, id: \.2) { index, row, _ in
                VStack(spacing: 0) {
                    if row.depth == 0 { DropGap(place: .stage(stage, before: row.item.id)) }
                    ListRow(row: row, root: root(rows, index), next: rows[(index + 1)...].first { $0.depth == 0 }?.item.id ?? "", stage: stage, isNarrow: isNarrow).picksUp(row.item.id)
                }
                .id(stage + row.item.id).transition(.asymmetric(insertion: .opacity, removal: .identity))
            }
            DropGap(place: .stage(stage, before: ""))
            if model.draft?.stage == stage { DraftField(stage: stage, leading: 32).id("draft " + stage) }
        }
    }
    /// The topmost task this row is under.
    private func root(_ rows: [Row<WorkItem>], _ index: Int) -> String { rows[...index].last { $0.depth == 0 }?.item.id ?? "" }
}

/// What a task's row says. The pointer carries the same while it is dragged.
private struct TaskLine: View {
    @EnvironmentObject var model: TasksModel
    let row: Row<WorkItem>, isNarrow: Bool
    var body: some View {
        let task = row.item, look = model.look, isDone = model.isDone(task)
        HStack(spacing: 8) {
            Icon(model.folded.contains(task.id) ? .chevronRight : .chevronDown, 11, look.muted)
                .opacity(row.hasChildren ? 1 : 0).frame(width: 14, height: 32).contentShape(Rectangle())
                .onTapGesture { if row.hasChildren { model.folded.formSymmetricDifference([task.id]) } }.pointer(row.hasChildren ? .press : .grab)
            StageButton(task: task)
            Text(task.title).foregroundColor((isDone ? look.muted : look.text).ui).lineLimit(1).layoutPriority(1)
            SubtaskLabel(task: task)
            if !isNarrow, !task.tags.isEmpty { TagRow(tags: task.tags) }
            Spacer(minLength: 0)
            PriorityFlag(task: task)
            if !isNarrow { Text(task.assignee).font(look.font(12)).foregroundColor(look.muted.ui).lineLimit(1).frame(width: 84, alignment: .leading) }
            HStack(spacing: 0) { Spacer(minLength: 0); DueLabel(task: task) }.frame(width: 70)
        }
        .padding(.leading, 10 + 22 * CGFloat(min(row.depth, 6))).padding(.trailing, 18).frame(height: 32)
    }
}

private struct ListRow: View {
    @EnvironmentObject var model: TasksModel
    let row: Row<WorkItem>
    let root: String, next: String, stage: String
    /// Leaves the room to the name.
    let isNarrow: Bool
    @State private var isHovered = false

    @State private var width: CGFloat = 400

    var body: some View {
        let task = row.item, isPicked = model.selection.contains(task.id)
        TaskLine(row: row, isNarrow: isNarrow)
        .background(RowBack(isPicked: isPicked, isHovered: isHovered))
        .overlay(alignment: .bottom) { if !isPicked { Line() } }
        .contentShape(Rectangle()).onHover { isHovered = $0 }
        .onTapGesture { model.pick(task.id, NSEvent.modifierFlags) }.pointer(.grab)
        .contextMenu { Entries(model.menu(task.id)) }
        .onDrag { model.drag(task.id) } preview: { Carried(model: model, count: model.targets(task.id).count) { TaskLine(row: row, isNarrow: isNarrow).frame(width: width) } }
        .background(GeometryReader { space in Color.clear.onAppear { width = space.size.width }.onChange(of: space.size.width) { width = $0 } })
        .onDrop(of: [.text], delegate: RowDrop(model: model, stage: stage, above: root, below: next, height: 32))
    }
}
