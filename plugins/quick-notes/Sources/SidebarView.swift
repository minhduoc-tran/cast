import SwiftUI

/// The left column: all notes, the notebook tree, statuses, tags, and the Trash at the bottom.
struct SidebarView: View {
    @EnvironmentObject var model: NotesModel
    let width: CGFloat

    var body: some View {
        let strings = model.strings
        VStack(spacing: 0) {
            WindowDragArea().frame(height: 52)
            NavRow(place: .all, glyph: .allNotes, title: strings.allNotes, count: model.counts.all)
            ScrollViewReader { reader in
                ScrollView(showsIndicators: false) {
                    VStack(spacing: 0) {
                        SectionHeader(title: strings.notebooks, isOpen: $model.notebooksOpen) {
                            GlyphButton(glyph: .plus, size: 14, padding: 4, tip: strings.newNotebookTooltip + " ⌘⇧N") { model.begin(.newNotebook(nil)) }
                        }
                        .onDrop(of: ["public.text"], delegate: PlaceDrop(model: model, place: .top))
                        if model.notebooksOpen { notebookRows }
                        SectionHeader(title: strings.status, isOpen: $model.statusOpen) {
                            GlyphButton(glyph: .plus, size: 14, padding: 4, tip: strings.newStatusTooltip) { model.begin(.newStatus) }
                        }
                        if model.statusOpen { statusRows }
                        SectionHeader(title: strings.tags, isOpen: $model.tagsOpen) {
                            GlyphButton(glyph: .plus, size: 14, padding: 4, tip: strings.newTagTooltip) { model.begin(.newTag) }
                        }
                        if model.tagsOpen { tagRows }
                    }
                    .padding(.bottom, 8)
                }
                .onChange(of: model.filter) { reader.scrollTo($0) }
                .onChange(of: model.draft?.target) { if $0 != nil { reader.scrollTo(DraftRow.place) } }
            }
            NavRow(place: .trash, glyph: .trash, title: strings.trash, count: model.counts.trash).padding(.vertical, 8)
        }
        .frame(width: width)
        .foregroundColor(model.theme.text.ui)
        .font(model.theme.font(model.theme.size))
    }

    @ViewBuilder private var notebookRows: some View {
        NavRow(place: .inbox, glyph: .inbox, title: model.strings.inbox, count: model.counts.inbox).id(Filter.inbox)
        if case .newNotebook(nil) = model.draft?.target { DraftRow(depth: 0) }
        ForEach(model.notebooks.tree(collapsed: model.collapsed)) { row in
            Group {
                if model.draft?.target == .notebook(row.id) { DraftRow(depth: row.depth) } else { NotebookRow(row: row) }
            }
            .id(Filter.notebook(row.id))
            if model.draft?.target == .newNotebook(row.id) { DraftRow(depth: row.depth + 1) }
        }
    }

    @ViewBuilder private var statusRows: some View {
        ForEach(model.statuses) { status in
            Group {
                if model.draft?.target == .status(status.id) { DraftRow(depth: 0) } else {
                    LabelRow(place: .status(status.id), drop: .status(status.id), title: model.name(status), count: model.counts.statuses[status.id] ?? 0,
                             names: (model.strings.renameStatusTooltip, model.strings.deleteStatusTooltip), canDelete: !status.builtin,
                             popup: status.builtin ? nil : .statusColor(status.id), color: status.color ?? 0,
                             rename: { model.begin(.status(status.id), model.name(status)) }, delete: { model.ask(.status(status)) },
                             pick: { model.setColor($0, ofStatus: status.id) }) { StatusMark(status: status, size: 15) }
                }
            }
            .id(Filter.status(status.id))
        }
        if model.draft?.target == .newStatus { DraftRow(depth: 0) }
    }

    @ViewBuilder private var tagRows: some View {
        ForEach(model.tags) { tag in
            Group {
                if model.draft?.target == .tag(tag.id) { DraftRow(depth: 0) } else {
                    LabelRow(place: .tag(tag.id), drop: .tag(tag.id), title: tag.name, count: model.counts.tags[tag.id] ?? 0,
                             names: (model.strings.renameTagTooltip, model.strings.deleteTagTooltip), canDelete: true,
                             popup: .tagColor(tag.id), color: tag.color,
                             rename: { model.begin(.tag(tag.id), tag.name) }, delete: { model.ask(.tag(tag)) },
                             pick: { model.setColor($0, ofTag: tag.id) }) {
                        Circle().fill(Theme.tagColor(tag.color).ui).frame(width: 10, height: 10).frame(width: 15, height: 15)
                    }
                }
            }
            .id(Filter.tag(tag.id))
        }
        if model.draft?.target == .newTag { DraftRow(depth: 0) }
    }
}
