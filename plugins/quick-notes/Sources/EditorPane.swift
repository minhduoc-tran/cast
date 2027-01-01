import SwiftUI

/// The right column: the open note's toolbar, title, place and tags, and its text, preview or both.
struct EditorPane: View {
    @EnvironmentObject var model: NotesModel
    /// Its width once the columns beside it are still.
    let width: CGFloat

    var body: some View {
        let theme = model.theme, half = model.mode == .split ? (width - 1) / 2 : width
        VStack(spacing: 0) {
            EditorToolbar()
            if let problem = model.problem { Text(problem).foregroundColor(theme.danger.ui).padding(.horizontal, 32).padding(.bottom, 6).frame(maxWidth: .infinity, alignment: .leading) }
            if let note = model.open {
                if note.deleted != nil { TrashBanner(note: note).padding(.horizontal, 26) }
                PlainField(text: Binding(get: { model.title }, set: { model.title = $0; model.edited() }), placeholder: model.strings.untitled,
                           font: theme.nsFont(theme.size + 8, bold: true), theme: theme, anchors: model.anchors, key: .title,
                           isEnabled: note.deleted == nil) { command in
                    switch command {
                    case #selector(NSResponder.insertNewline(_:)), #selector(NSResponder.insertTab(_:)), #selector(NSResponder.moveDown(_:)):
                        if model.mode.showsText { model.focusEditor() } else { model.focusList() }
                    case #selector(NSResponder.cancelOperation(_:)): if !model.find.close() { model.focusList() }
                    default: return false
                    }
                    return true
                }
                .padding(.horizontal, 32).padding(.bottom, 6)
                MetaRow(note: note).padding(.horizontal, 26)
                FindBar(find: model.find).padding(.horizontal, 32)
                HStack(spacing: 0) {
                    if model.mode.showsText { Kept(view: model.editor.scroll, width: half) }
                    if model.mode == .split { Rectangle().fill(theme.border.ui).frame(width: 1) }
                    if model.mode.showsPreview { Kept(view: model.preview.scroll, width: half) }
                }
                Footer(note: note).padding(.horizontal, 32)
            } else {
                Text(model.notes.isEmpty ? model.strings.noNotes : model.strings.noResults).foregroundColor(theme.muted.ui)
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
            }
        }
        .font(theme.font(theme.size)).foregroundColor(theme.text.ui)
    }
}

/// When the note was last written and how long it is.
private struct Footer: View {
    @EnvironmentObject var model: NotesModel
    let note: Note
    var body: some View {
        let strings = model.strings, words = note.words
        HStack(spacing: 12) {
            Text(Dates.full(note.updated, strings))
            Spacer(minLength: 0)
            Text(strings.fill(strings.words[words == 1 ? 0 : 1], words)).monospacedDigit()
        }
        .lineLimit(1).font(model.theme.font(model.theme.small)).foregroundColor(model.theme.muted.ui).frame(height: 32)
    }
}

private struct EditorToolbar: View {
    @EnvironmentObject var model: NotesModel

    var body: some View {
        let strings = model.strings, note = model.open, isEditable = model.isEditable
        HStack(spacing: 4) {
            HStack(spacing: 2) {
                GlyphButton(glyph: model.listCollapsed ? .collapse : .expand, tip: (model.listCollapsed ? strings.showListTooltip : strings.hideListTooltip) + " ⌘\\") { model.toggleList() }
                GlyphButton(glyph: .arrowLeft, isEnabled: !model.history.back.isEmpty, tip: strings.backTooltip + " ⌘[") { model.stepHistory(back: true) }
                GlyphButton(glyph: .arrowRight, isEnabled: !model.history.forward.isEmpty, tip: strings.forwardTooltip + " ⌘]") { model.stepHistory(back: false) }
            }
            WindowDragArea()
            if note != nil { ModeControl() }
            if let note, isEditable {
                GlyphButton(glyph: .pin, isOn: note.pinned, tip: (note.pinned ? strings.unpinTooltip : strings.pinTooltip) + " ⌘⇧P") { model.togglePin() }
                GlyphButton(glyph: .trash, tip: strings.deleteTooltip + " ⌘⌫") { model.deleteOpen() }
            }
            // The list has the same button.
            if model.filter != .trash, model.listCollapsed { GlyphButton(glyph: .compose, tip: strings.newNoteTooltip + " ⌘N") { model.newNote() } }
        }
        .padding(.leading, model.listCollapsed ? NotesPanel.lightsWidth : 14).padding(.trailing, 14).frame(height: 52)
    }
}

/// Text, both, preview.
private struct ModeControl: View {
    @EnvironmentObject var model: NotesModel
    @Namespace private var space

    var body: some View {
        let theme = model.theme, strings = model.strings
        HStack(spacing: 2) {
            ForEach(Array(zip(EditorMode.allCases, [(Glyph.pencil, strings.modeEdit), (.splitView, strings.modeSplit), (.eye, strings.modePreview)])), id: \.0) { mode, look in
                Button { model.setMode(mode) } label: {
                    Icon(look.0, 16, (model.mode == mode ? theme.accent : theme.muted).ui).frame(width: 30, height: 24)
                        .background { if model.mode == mode { RoundedRectangle(cornerRadius: 5).fill(theme.solidPanel.ui).matchedGeometryEffect(id: "mode", in: space) } }
                        .contentShape(Rectangle())
                }
                .buttonStyle(.plain).focusable(false).help(look.1 + " ⌘E")
            }
        }
        .padding(2).background(RoundedRectangle(cornerRadius: 7).fill(theme.shade(0.07).ui))
        .animation(.easeOut(duration: 0.16), value: model.mode)
    }
}

private struct TrashBanner: View {
    @EnvironmentObject var model: NotesModel
    let note: Note
    var body: some View {
        let theme = model.theme, strings = model.strings
        HStack(spacing: 8) {
            Text(strings.inTrash).foregroundColor(theme.muted.ui)
            Spacer(minLength: 0)
            FlatButton { model.restoreOpen() } label: { Icon(.restore, 14, theme.text.ui); Text(strings.restore) }
            FlatButton { model.ask(.forever(note)) } label: { Icon(.trash, 14, theme.danger.ui); Text(strings.deletePermanently).foregroundColor(theme.danger.ui) }
        }
        .font(theme.font(theme.small)).padding(.horizontal, 10).padding(.vertical, 6)
        .background(RoundedRectangle(cornerRadius: 8).fill(theme.shade(0.07).ui))
        .padding(.bottom, 10)
    }
}

/// The note's notebook, status and tags.
private struct MetaRow: View {
    @EnvironmentObject var model: NotesModel
    let note: Note

    var body: some View {
        let theme = model.theme, strings = model.strings, isEditable = note.deleted == nil
        FlowRow(spacing: 6) {
            let place = note.notebook.map(Filter.notebook) ?? .inbox, name = model.notebooks.first { $0.id == note.notebook }?.name ?? strings.inbox
            HStack(spacing: 0) {
                FlatButton(tip: model.filterTip(place, name)) { model.toggleFilter(place, from: note.id) } label: {
                    Icon(model.glyph(ofNotebook: note.notebook), 14, theme.muted.ui)
                    Text(name).lineLimit(1)
                }
                FlatButton(tip: strings.moveToNotebookTooltip + " ⌘⇧M") { model.chooseNotebook() } label: { Icon(.chevronDown, 12, theme.muted.ui).frame(height: 16) }
            }
            .background(Anchor(anchors: model.anchors, key: .notebook)).frame(maxWidth: 200)
            FlatButton(tip: strings.statusTooltip + " ⌘⇧S") { model.chooseStatus() } label: {
                let status = model.status(note.status)
                StatusMark(status: status, size: 14)
                Text(status.map(model.name) ?? strings.status).lineLimit(1).foregroundColor((status.map(model.color) ?? theme.muted).ui)
                Icon(.chevronDown, 12, theme.muted.ui)
            }
            .background(Anchor(anchors: model.anchors, key: .status))
            ForEach(model.tags.filter { note.tags.contains($0.id) }) { tag in
                TagLabel(tag: tag, filter: { model.toggleFilter(.tag(tag.id), from: note.id) }, remove: isEditable ? { model.toggleTag(tag.id) } : nil).padding(.horizontal, 6).padding(.vertical, 3)
            }
            if isEditable {
                FlatButton(isOn: model.popup == .tags, tip: strings.addTagsTooltip + " ⌘⇧T") { model.popup = .tags } label: {
                    Icon(.tag, 13, theme.muted.ui)
                    Text(strings.addTags)
                }
                .popover(isPresented: model.shows(.tags), arrowEdge: .bottom) { TagPicker() }
            }
        }
        .font(theme.font(theme.small)).foregroundColor(theme.muted.ui).disabled(!isEditable)
        .padding(.bottom, 8)
    }
}

/// Lays its views in lines, as many to a line as fit.
struct FlowRow: Layout {
    let spacing: CGFloat

    func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize {
        let width = proposal.width ?? .infinity
        let lines = lines(subviews, width)
        return CGSize(width: width.isFinite ? width : lines.map(\.width).max() ?? 0, height: lines.reduce(0) { $0 + $1.height } + spacing * CGFloat(max(lines.count - 1, 0)))
    }
    func placeSubviews(in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) {
        var y = bounds.minY
        for line in lines(subviews, bounds.width) {
            var x = bounds.minX
            for (index, size) in line.items {
                subviews[index].place(at: CGPoint(x: x, y: y + (line.height - size.height) / 2), proposal: ProposedViewSize(size))
                x += size.width + spacing
            }
            y += line.height + spacing
        }
    }
    private struct Line { var items: [(Int, CGSize)] = [], width: CGFloat = 0, height: CGFloat = 0 }
    private func lines(_ subviews: Subviews, _ width: CGFloat) -> [Line] {
        var lines = [Line()]
        for index in subviews.indices {
            let size = subviews[index].sizeThatFits(.unspecified)
            if !lines[lines.count - 1].items.isEmpty, lines[lines.count - 1].width + spacing + size.width > width { lines.append(Line()) }
            var line = lines[lines.count - 1]
            line.width += size.width + (line.items.isEmpty ? 0 : spacing)
            line.height = max(line.height, size.height)
            line.items.append((index, size))
            lines[lines.count - 1] = line
        }
        return lines
    }
}
