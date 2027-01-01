import SwiftUI

struct SectionHeader<Trailing: View>: View {
    @EnvironmentObject var model: NotesModel
    let title: String
    @Binding var isOpen: Bool
    @ViewBuilder let trailing: Trailing

    var body: some View {
        HStack(spacing: 4) {
            Icon(isOpen ? .chevronDown : .chevronRight, 11, model.theme.muted.ui)
            Text(title).font(model.theme.font(model.theme.small, .semibold)).foregroundColor(model.theme.muted.ui)
            Spacer(minLength: 0)
            trailing
        }
        .padding(.leading, 16).padding(.trailing, 10).frame(height: 28).padding(.top, 10)
        .contentShape(Rectangle())
        .onTapGesture { isOpen.toggle() }
    }
}

/// The look every row of the column shares, and what can be let go on it.
struct NavRowShape: ViewModifier {
    @EnvironmentObject var model: NotesModel
    let place: Filter
    var drop: DropPlace?
    @State private var isHovered = false

    private var color: NSColor {
        let theme = model.theme
        if let drop, model.dropPlace == drop { return theme.accent.faded(0.25) }
        if model.filter == place { return model.navHasKeys ? theme.accent.faded(0.32) : theme.lit }
        return isHovered ? theme.shade(0.05) : .clear
    }
    func body(content: Content) -> some View {
        let row = content.frame(height: 28)
            .background(color.ui, ignoresSafeAreaEdges: [])
            .contentShape(Rectangle())
            .onHover { isHovered = $0 }
        if let drop { row.onDrop(of: ["public.text"], delegate: PlaceDrop(model: model, place: drop)) } else { row }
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
        .modifier(NavRowShape(place: place, drop: place == .inbox ? .inbox : place == .trash ? .trash : nil))
        .onTapGesture { model.show(place); model.focusList() }
        .contextMenu {
            if place == .trash {
                Button(model.strings.emptyTrash) { model.ask(.trash) }.disabled(count == 0)
            } else {
                Button(model.strings.newNoteTooltip) { model.newNote(in: place) }
            }
        }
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
            GlyphButton(glyph: .plus, size: 14, padding: 3, tip: strings.newSubNotebookTooltip) { model.begin(.newNotebook(row.id)) }
                .opacity(isHovered ? 1 : 0).padding(.trailing, 4)
            CountLabel(count: model.counts.notebooks[row.id] ?? 0)
        }
        .padding(.leading, 2 + 14 * CGFloat(row.depth)).padding(.trailing, 16)
        .background(Anchor(anchors: model.anchors, key: .row(row.id)))
        .modifier(NavRowShape(place: .notebook(row.id), drop: .notebook(row.id)))
        .onHover { isHovered = $0 }
        .gesture(TapGesture(count: 2).onEnded { model.begin(.notebook(row.id), notebook.name) })
        .simultaneousGesture(TapGesture().onEnded { model.show(.notebook(row.id)); model.focusList() })
        .contextMenu {
            Button(strings.newNoteTooltip) { model.newNote(in: .notebook(row.id)) }
            Button(strings.newSubNotebookTooltip) { model.begin(.newNotebook(row.id)) }
            Divider()
            Button(strings.renameNotebook) { model.begin(.notebook(row.id), notebook.name) }
            Button(strings.chooseIcon) { model.openSoon(.icons(row.id)) }
            Button(strings.moveNotebookTooltip) { DispatchQueue.main.async { model.chooseParent(of: notebook) } }
            Divider()
            Button(strings.deleteNotebookTooltip) { model.ask(.notebook(notebook)) }
        }
        .onDrag({ model.drag(.notebook(row.id)) }, preview: { DragChip(glyph: NotebookIcons.glyph(notebook.icon), title: notebook.name, theme: model.theme) })
    }
}

/// A status or a tag.
struct LabelRow<Mark: View>: View {
    @EnvironmentObject var model: NotesModel
    let place: Filter
    let drop: DropPlace
    let title: String
    let count: Int
    let names: (rename: String, delete: String)
    let canDelete: Bool
    let popup: Popup?
    let color: Int
    let rename: () -> Void, delete: () -> Void, pick: (Int) -> Void
    @ViewBuilder let mark: Mark

    var body: some View {
        HStack(spacing: 8) {
            mark.contentShape(Rectangle()).help(popup == nil ? "" : model.strings.tagColour)
                .onTapGesture { if let popup { model.popup = popup } else { model.show(place) } }
                .popover(isPresented: popup.map(model.shows) ?? .constant(false), arrowEdge: .trailing) { ColorChoices(current: color, pick: pick).environmentObject(model) }
            Text(title).lineLimit(1)
            Spacer(minLength: 0)
            CountLabel(count: count)
        }
        .padding(.horizontal, 16)
        .modifier(NavRowShape(place: place, drop: drop))
        .gesture(TapGesture(count: 2).onEnded(rename))
        .simultaneousGesture(TapGesture().onEnded { model.show(place); model.focusList() })
        .contextMenu {
            Button(model.strings.newNoteTooltip) { model.newNote(in: place) }
            Divider()
            Button(names.rename, action: rename)
            if let popup { Button(model.strings.tagColour) { model.openSoon(popup) } }
            if canDelete {
                Divider()
                Button(names.delete, action: delete)
            }
        }
    }
}

/// The name of something new, or a new name, typed in the row's place.
struct DraftRow: View {
    /// What the column scrolls to.
    static let place = "draft"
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
            .padding(.leading, 10 + 14 * CGFloat(depth)).padding(.trailing, 10).frame(height: 28).id(Self.place)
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
