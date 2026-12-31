import SwiftUI

/// The left column: all notes, the notebook tree, statuses, tags, and the Trash at the bottom.
struct SidebarView: View {
    @EnvironmentObject var model: NotesModel

    var body: some View {
        let strings = model.strings
        VStack(spacing: 0) {
            WindowDragArea().frame(height: 52)
            NavRow(place: .all, glyph: .allNotes, title: strings.allNotes, count: model.counts.all)
            GeometryReader { space in
                let shares = shares(space.size.height)
                VStack(spacing: 0) {
                    SectionHeader(title: strings.notebooks) {
                        GlyphButton(glyph: .plus, size: 14, padding: 4, tip: strings.newNotebookTooltip + " ⌘⇧N") { model.begin(.newNotebook(nil)) }
                    }
                    .onDrop(of: ["public.text"], delegate: PlaceDrop(model: model, place: .top))
                    rows(notebookRows, shares[0])
                    SectionHeader(title: strings.status, isOpen: $model.statusOpen) {
                        GlyphButton(glyph: .plus, size: 14, padding: 4, tip: strings.newStatusTooltip) { model.begin(.newStatus) }
                    }
                    if model.statusOpen { rows(statusRows, shares[1]) }
                    SectionHeader(title: strings.tags, isOpen: $model.tagsOpen) {
                        GlyphButton(glyph: .plus, size: 14, padding: 4, tip: strings.newTagTooltip) { model.begin(.newTag) }
                    }
                    if model.tagsOpen { rows(tagRows, shares[2]) }
                    Spacer(minLength: 0)
                }
            }
            .clipped()
            NavRow(place: .trash, glyph: .trash, title: strings.trash, count: model.counts.trash).padding(.vertical, 8)
        }
        .frame(width: 200)
        .foregroundColor(model.theme.text.ui)
        .font(model.theme.font(model.theme.size))
    }

    private func rows<Rows: View>(_ content: Rows, _ height: CGFloat) -> some View {
        ScrollView(showsIndicators: false) { VStack(spacing: 0) { content } }.frame(height: height)
    }

    /// Each section takes what it needs; when they do not all fit, the long ones scroll and none
    /// gets less than three rows.
    private func shares(_ height: CGFloat) -> [CGFloat] {
        let drafting = model.draft?.target
        var notebooks = model.notebooks.tree(collapsed: model.collapsed).count + 1
        if case .newNotebook = drafting { notebooks += 1 }
        let wanted = [notebooks,
                      model.statusOpen ? model.statuses.count + (drafting == .newStatus ? 1 : 0) : 0,
                      model.tagsOpen ? model.tags.count + (drafting == .newTag ? 1 : 0) : 0].map { CGFloat($0) * 28 }
        var room = max(height - 3 * 38, 0), left = wanted.indices.sorted { wanted[$0] < wanted[$1] }
        var given = wanted
        while !left.isEmpty {
            let next = left.removeFirst()
            given[next] = min(wanted[next], max(room / CGFloat(left.count + 1), min(wanted[next], 84)))
            room = max(room - given[next], 0)
        }
        return given
    }

    @ViewBuilder private var notebookRows: some View {
        NavRow(place: .inbox, glyph: .inbox, title: model.strings.inbox, count: model.counts.inbox)
            .onDrop(of: ["public.text"], delegate: PlaceDrop(model: model, place: .inbox))
        if case .newNotebook(nil) = model.draft?.target { DraftRow(depth: 0) }
        ForEach(model.notebooks.tree(collapsed: model.collapsed)) { row in
            if model.draft?.target == .notebook(row.id) { DraftRow(depth: row.depth) } else { NotebookRow(row: row) }
            if model.draft?.target == .newNotebook(row.id) { DraftRow(depth: row.depth + 1) }
        }
    }

    @ViewBuilder private var statusRows: some View {
        ForEach(model.statuses) { status in
            if model.draft?.target == .status(status.id) { DraftRow(depth: 0) } else {
                LabelRow(place: .status(status.id), title: model.name(status), count: model.counts.statuses[status.id] ?? 0,
                         tips: (model.strings.renameStatusTooltip, model.strings.deleteStatusTooltip), canDelete: !status.builtin,
                         popup: status.builtin ? nil : .statusColor(status.id), color: status.color ?? 0,
                         rename: { model.begin(.status(status.id), model.name(status)) }, delete: { model.ask(.status(status)) },
                         pick: { model.setColor($0, ofStatus: status.id) }) { StatusMark(status: status, size: 15) }
            }
        }
        if model.draft?.target == .newStatus { DraftRow(depth: 0) }
    }

    @ViewBuilder private var tagRows: some View {
        ForEach(model.tags) { tag in
            if model.draft?.target == .tag(tag.id) { DraftRow(depth: 0) } else {
                LabelRow(place: .tag(tag.id), title: tag.name, count: model.counts.tags[tag.id] ?? 0,
                         tips: (model.strings.renameTagTooltip, model.strings.deleteTagTooltip), canDelete: true,
                         popup: .tagColor(tag.id), color: tag.color,
                         rename: { model.begin(.tag(tag.id), tag.name) }, delete: { model.ask(.tag(tag)) },
                         pick: { model.setColor($0, ofTag: tag.id) }) {
                    Circle().fill(Theme.tagColor(tag.color).ui).frame(width: 10, height: 10).frame(width: 15, height: 15)
                }
            }
        }
        if model.draft?.target == .newTag { DraftRow(depth: 0) }
    }
}

private struct SectionHeader<Trailing: View>: View {
    @EnvironmentObject var model: NotesModel
    let title: String
    var isOpen: Binding<Bool>?
    @ViewBuilder let trailing: Trailing

    var body: some View {
        HStack(spacing: 4) {
            if let isOpen { Icon(isOpen.wrappedValue ? .chevronDown : .chevronRight, 11, model.theme.muted.ui) }
            Text(title).font(model.theme.font(model.theme.small, .semibold)).foregroundColor(model.theme.muted.ui)
            Spacer(minLength: 0)
            trailing
        }
        .padding(.leading, 16).padding(.trailing, 10).frame(height: 28).padding(.top, 10)
        .contentShape(Rectangle())
        .onTapGesture { isOpen?.wrappedValue.toggle() }
    }
}

/// The look every row of the column shares.
struct NavRowShape: ViewModifier {
    @EnvironmentObject var model: NotesModel
    let isLit: Bool
    var isAimedAt = false
    func body(content: Content) -> some View {
        content.frame(height: 28)
            .background((isAimedAt ? model.theme.accent.faded(0.25) : isLit ? model.theme.lit : .clear).ui, ignoresSafeAreaEdges: [])
            .contentShape(Rectangle())
    }
}

struct NavRow: View {
    @EnvironmentObject var model: NotesModel
    let place: Filter
    let glyph: Glyph
    let title: String
    let count: Int

    var body: some View {
        HStack(spacing: 8) {
            Icon(glyph, 16, (model.filter == place ? model.theme.accent : model.theme.muted).ui)
            Text(title).lineLimit(1)
            Spacer(minLength: 0)
            CountLabel(count: count)
        }
        .padding(.horizontal, 16)
        .modifier(NavRowShape(isLit: model.filter == place, isAimedAt: place == .inbox && model.dropPlace == .inbox))
        .onTapGesture { model.show(place); model.focusList() }
    }
}

struct CountLabel: View {
    @EnvironmentObject var model: NotesModel
    let count: Int
    var body: some View {
        if count > 0 { Text("\(count)").font(model.theme.font(model.theme.small)).monospacedDigit().foregroundColor(model.theme.muted.ui) }
    }
}

struct NotebookRow: View {
    @EnvironmentObject var model: NotesModel
    let row: TreeRow
    @State private var isHovered = false

    var body: some View {
        let notebook = row.notebook, strings = model.strings, isLit = model.filter == .notebook(row.id)
        HStack(spacing: 0) {
            Icon(model.collapsed.contains(row.id) ? .chevronRight : .chevronDown, 11, model.theme.muted.ui)
                .opacity(row.hasChildren ? 1 : 0).frame(width: 14, height: 28).contentShape(Rectangle())
                .onTapGesture { if model.collapsed.remove(row.id) == nil { model.collapsed.insert(row.id) } }
            Icon(NotebookIcons.glyph(notebook.icon), 16, (isLit ? model.theme.accent : model.theme.muted).ui)
                .contentShape(Rectangle())
                .onTapGesture { model.popup = .icons(row.id) }
                .help(strings.chooseIcon)
                .popover(isPresented: model.shows(.icons(row.id)), arrowEdge: .trailing) { IconPicker(notebook: row.id, current: notebook.icon).environmentObject(model) }
            Text(notebook.name).lineLimit(1).padding(.leading, 8)
            Spacer(minLength: 4)
            if isHovered {
                HStack(spacing: 0) {
                    GlyphButton(glyph: .plus, size: 14, padding: 3, tip: strings.newSubNotebookTooltip) { model.begin(.newNotebook(row.id)) }
                    GlyphButton(glyph: .arrowRight, size: 14, padding: 3, tip: strings.moveNotebookTooltip) { model.chooseParent(of: notebook) }
                    GlyphButton(glyph: .trash, size: 14, padding: 3, color: model.theme.danger, tip: strings.deleteNotebookTooltip) { model.ask(.notebook(notebook)) }
                }
                .background(Anchor(anchors: model.anchors, key: .row(row.id)))
            } else { CountLabel(count: model.counts.notebooks[row.id] ?? 0) }
        }
        .padding(.leading, 2 + 14 * CGFloat(row.depth)).padding(.trailing, isHovered ? 8 : 16)
        .modifier(NavRowShape(isLit: isLit, isAimedAt: model.dropPlace == .notebook(row.id)))
        .onHover { isHovered = $0 }
        .gesture(TapGesture(count: 2).onEnded { model.begin(.notebook(row.id), notebook.name) })
        .simultaneousGesture(TapGesture().onEnded { model.show(.notebook(row.id)); model.focusList() })
        .onDrag({ model.drag(.notebook(row.id)) }, preview: { DragChip(glyph: NotebookIcons.glyph(notebook.icon), title: notebook.name, theme: model.theme) })
        .onDrop(of: ["public.text"], delegate: PlaceDrop(model: model, place: .notebook(row.id)))
    }
}

/// A status or a tag.
struct LabelRow<Mark: View>: View {
    @EnvironmentObject var model: NotesModel
    let place: Filter
    let title: String
    let count: Int
    let tips: (rename: String, delete: String)
    let canDelete: Bool
    let popup: Popup?
    let color: Int
    let rename: () -> Void, delete: () -> Void, pick: (Int) -> Void
    @ViewBuilder let mark: Mark
    @State private var isHovered = false

    var body: some View {
        HStack(spacing: 8) {
            mark.contentShape(Rectangle())
                .onTapGesture { if let popup { model.popup = popup } else { model.show(place) } }
                .popover(isPresented: popup.map(model.shows) ?? .constant(false), arrowEdge: .trailing) { ColorChoices(current: color, pick: pick).environmentObject(model) }
            Text(title).lineLimit(1)
            Spacer(minLength: 0)
            if isHovered {
                HStack(spacing: 0) {
                    GlyphButton(glyph: .pencil, size: 14, padding: 3, tip: tips.rename, action: rename)
                    if canDelete { GlyphButton(glyph: .trash, size: 14, padding: 3, color: model.theme.danger, tip: tips.delete, action: delete) }
                }
            } else { CountLabel(count: count) }
        }
        .padding(.leading, 16).padding(.trailing, isHovered ? 8 : 16)
        .modifier(NavRowShape(isLit: model.filter == place))
        .onHover { isHovered = $0 }
        .gesture(TapGesture(count: 2).onEnded(rename))
        .simultaneousGesture(TapGesture().onEnded { model.show(place); model.focusList() })
    }
}

/// The name of something new, or a new name, typed in the row's place.
struct DraftRow: View {
    @EnvironmentObject var model: NotesModel
    let depth: Int

    var body: some View {
        if let draft = model.draft {
            HStack(spacing: 6) {
                if case .newNotebook = draft.target {
                    Icon(NotebookIcons.glyph(draft.icon), 16, model.theme.muted.ui).contentShape(Rectangle())
                        .onTapGesture { model.popup = .icons(nil) }.help(model.strings.chooseIcon)
                        .popover(isPresented: model.shows(.icons(nil)), arrowEdge: .trailing) { IconPicker(notebook: nil, current: draft.icon).environmentObject(model) }
                }
                PlainField(text: Binding(get: { model.draft?.name ?? "" }, set: { model.draft?.name = $0; model.draft?.invalid = false }),
                           placeholder: placeholder(draft.target), font: model.theme.nsFont(model.theme.size), theme: model.theme,
                           anchors: model.anchors, key: .draft) { command in
                    switch command {
                    case #selector(NSResponder.insertNewline(_:)): model.commitDraft()
                    case #selector(NSResponder.cancelOperation(_:)): model.cancelDraft()
                    default: return false
                    }
                    return true
                }
            }
            .padding(.horizontal, 6).frame(height: 26)
            .overlay(RoundedRectangle(cornerRadius: 5).strokeBorder((draft.invalid ? model.theme.danger : model.theme.accent).ui))
            .padding(.leading, 10 + 14 * CGFloat(depth)).padding(.trailing, 10).frame(height: 28)
        }
    }

    private func placeholder(_ kind: Draft.Target) -> String {
        switch kind {
        case .newNotebook, .notebook: return model.strings.notebookNamePlaceholder
        case .newTag, .tag: return model.strings.tagNamePlaceholder
        case .newStatus, .status: return model.strings.statusNamePlaceholder
        }
    }
}
