import SwiftUI

/// A column's mark, name and count, with its menu: over the column in the board, over the group in the list.
struct StageHeader: View {
    @EnvironmentObject var model: TasksModel
    let stage: String, count: Int
    @State private var isHovered = false
    var body: some View {
        let look = model.look
        HStack(spacing: 8) {
            Image(nsImage: model.mark(stage).image(14, look))
            if model.stageDraft?.id == stage {
                StageField()
            } else {
                Text(model.stageName(stage)).font(look.font(14, .bold)).lineLimit(1).help(model.stageName(stage))
                Text("\(count)").font(look.font(11.5, .semibold)).monospacedDigit().foregroundColor(look.muted.ui).fixedSize().animation(nil, value: count)
                    .padding(.horizontal, 6).frame(minWidth: 20).frame(height: 18).background(Capsule().fill(look.shade(0.07).ui))
                Spacer(minLength: 0)
                // Takes no room from the name until it is wanted.
                if isHovered {
                    Drop(entries: { model.menu(ofStage: stage) }) { Icon(.more, 14, look.muted) }
                        .help(L("Name, color, order…", "Tên, màu, thứ tự…")).padding(.trailing, -6)
                }
                GlyphButton(glyph: .plus, size: 14, padding: 5, tip: L("New task here", "Thêm việc vào đây")) { model.beginTask(stage) }
            }
        }
        .frame(maxHeight: .infinity).contentShape(Rectangle()).onHover { isHovered = $0 }.pointer(.grab)
        .contextMenu { Entries(model.menu(ofStage: stage)) }
        .onDrag { model.drag(stage: stage) } preview: { DragChip(mark: model.mark(stage), text: model.stageName(stage), look: model.look) }
    }
}

/// Sets a column's name off from its tasks: a band in a breath of the status's color. `nil` is for a column to come.
struct StageBand: View {
    @EnvironmentObject var model: TasksModel
    let stage: String?
    var body: some View {
        let look = model.look
        (stage.map { look.stage(model.stage($0).color).withAlphaComponent(look.isDark ? 0.2 : 0.12) } ?? look.side).ui.overlay(alignment: .bottom) { Line() }
    }
}

/// What the pointer carries of a dragged column. Solid, so that the text under it does not show through its own.
struct DragChip: View {
    let mark: StageMark, text: String, look: Look
    var body: some View {
        HStack(spacing: 8) {
            Image(nsImage: mark.image(14, look))
            Text(text).font(look.font(13, .medium)).foregroundColor(look.text.ui).lineLimit(1)
        }
        .padding(.horizontal, 11).frame(height: 34).frame(maxWidth: 260).fixedSize()
        .background(RoundedRectangle(cornerRadius: 8).fill(look.panel.ui))
        .overlay(RoundedRectangle(cornerRadius: 8).strokeBorder(look.line.ui))
    }
}

/// A column's name while it is typed.
struct StageField: View {
    @EnvironmentObject var model: TasksModel
    var body: some View {
        QuickField(placeholder: L("Column name", "Tên cột"),
                   text: Binding(get: { model.stageDraft?.name ?? "" }, set: { model.stageDraft?.name = $0 }),
                   submit: model.commitStage, cancel: { model.stageDraft = nil }, leave: model.commitStage)
            .padding(.horizontal, 6).frame(height: 24)
            .overlay(RoundedRectangle(cornerRadius: 5).strokeBorder(model.look.accent.ui))
    }
}
