import SwiftUI

/// The middle column: the notes of the place picked at the left.
struct NoteListView: View {
    @EnvironmentObject var model: NotesModel

    var body: some View {
        let theme = model.theme, strings = model.strings
        VStack(spacing: 0) {
            HStack {
                GlyphButton(glyph: .sidebar, tip: strings.toggleSidebarTooltip + " ⌘⇧L") { model.toggleNav() }
                WindowDragArea()
            }
            .padding(.leading, model.navCollapsed ? NotesPanel.lightsWidth : 14).frame(height: 52)
            header
            HStack(spacing: 6) {
                Icon(.search, 14, theme.muted.ui)
                PlainField(text: $model.query, placeholder: strings.searchPlaceholder, font: theme.nsFont(theme.size), theme: theme,
                           anchors: model.anchors, key: .search, onCommand: search)
            }
            .padding(.horizontal, 9).frame(height: 30)
            .background(RoundedRectangle(cornerRadius: 8).fill(theme.shade(0.07).ui))
            .padding(.horizontal, 12).padding(.bottom, 10)
            if model.visible.isEmpty {
                Text(model.notes.isEmpty ? strings.noNotes : strings.noResults).foregroundColor(theme.muted.ui)
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
            } else { list }
        }
        .font(theme.font(theme.size)).foregroundColor(theme.text.ui)
    }

    private var header: some View {
        let theme = model.theme
        return HStack(spacing: 6) {
            Icon(model.filterGlyph, 18, theme.muted.ui)
            Text(model.filterTitle).font(theme.font(theme.large, .bold)).lineLimit(1)
            Text("\(model.visible.count)").font(theme.font(theme.small)).monospacedDigit().foregroundColor(theme.muted.ui)
            Spacer(minLength: 0)
            if model.filter != .trash {
                GlyphButton(glyph: .compose, size: 16, tip: model.strings.newNoteTooltip + " ⌘N") { model.newNote() }
            } else if model.counts.trash > 0 {
                FlatButton { model.ask(.trash) } label: {
                    Text(model.strings.emptyTrash).font(theme.font(theme.small)).foregroundColor(theme.danger.ui)
                }
            }
        }
        .padding(.leading, 20).padding(.trailing, 12).frame(height: 36).padding(.bottom, 6)
    }

    private var list: some View {
        ScrollViewReader { reader in
            ScrollView {
                LazyVStack(spacing: 0) {
                    ForEach(Array(model.visible.enumerated()), id: \.element.id) { index, note in
                        NoteRow(note: note, isOpen: note.id == model.openID,
                                hasLine: note.id != model.openID && !(index + 1 < model.visible.count && model.visible[index + 1].id == model.openID))
                    }
                }
            }
            .onChange(of: model.openID) { id in if let id { reader.scrollTo(id) } }
        }
    }

    private func search(_ command: Selector) -> Bool {
        switch command {
        case #selector(NSResponder.moveUp(_:)): model.step(-1)
        case #selector(NSResponder.moveDown(_:)): model.step(1)
        case #selector(NSResponder.insertNewline(_:)): model.focusEditor()
        case #selector(NSResponder.cancelOperation(_:)): if model.query.isEmpty { model.focusList() } else { model.query = "" }
        default: return false
        }
        return true
    }
}

private struct NoteRow: View {
    @EnvironmentObject var model: NotesModel
    let note: Note
    let isOpen: Bool
    let hasLine: Bool

    var body: some View {
        let theme = model.theme, title = note.title.trimmingCharacters(in: .whitespaces)
        VStack(alignment: .leading, spacing: 3) {
            NotebookLink(note: note)
            HStack(spacing: 5) {
                if note.pinned { Icon(.pin, 12, theme.muted.ui) }
                if let status = model.status(note.status) { StatusMark(status: status, size: 12) }
                Text(title.isEmpty ? model.strings.untitled : title).font(theme.font(theme.size, .semibold)).lineLimit(1)
            }
            meta.frame(height: 18)
            Text(note.excerpt ?? model.strings.noMoreText).font(theme.font(theme.small)).foregroundColor(theme.muted.ui).lineLimit(1)
        }
        .padding(.horizontal, 20)
        .frame(maxWidth: .infinity, minHeight: 102, maxHeight: 102, alignment: .leading)
        .background((isOpen ? theme.accent.faded(model.listHasKeys && !model.navHasKeys ? 0.18 : 0.12) : .clear).ui)
        .overlay(alignment: .leading) { if isOpen { Rectangle().fill(theme.accent.faded(model.listHasKeys && !model.navHasKeys ? 1 : 0.7).ui).frame(width: 3) } }
        .overlay(alignment: .bottom) { if hasLine { Rectangle().fill(theme.border.ui).frame(height: 1) } }
        .contentShape(Rectangle())
        .onTapGesture { model.popup = nil; model.select(note.id); model.focusList() }
        .modifier(DraggableNote(note: note, title: title.isEmpty ? model.strings.untitled : title))
    }

    /// The age, how many tasks are done, and as many of the tags as there is room for.
    private var meta: some View {
        let theme = model.theme, tags = model.tags.filter { note.tags.contains($0.id) }
        return ViewThatFits(in: .horizontal) {
            meta(Array(tags.prefix(2)), more: tags.count - 2)
            meta(Array(tags.prefix(1)), more: tags.count - 1)
            meta([], more: 0)
            meta([], more: 0, bar: false)
            Text(Dates.age(note.updated, model.strings)).lineLimit(1)
        }
        .font(theme.font(theme.small)).foregroundColor(theme.muted.ui)
    }

    private func meta(_ tags: [Tag], more: Int, bar: Bool = true) -> some View {
        let theme = model.theme
        return HStack(spacing: 6) {
            Text(Dates.age(note.updated, model.strings))
            if note.tasks > 0 {
                Text(model.strings.fill(model.strings.tasksProgress, note.done, note.tasks))
            }
            if bar, note.tasks > 0 {
                Capsule().fill(theme.muted.withAlphaComponent(0.3).ui).frame(width: 36, height: 3)
                    .overlay(alignment: .leading) { Capsule().fill(theme.accent.ui).frame(width: 36 * CGFloat(note.done) / CGFloat(note.tasks)) }
            }
            ForEach(tags) { tag in
                Button { model.toggleFilter(.tag(tag.id), from: note.id) } label: { TagChip(tag: tag, theme: theme).contentShape(Capsule()) }
                    .buttonStyle(.plain).focusable(false).allowsHitTesting(note.deleted == nil).help(model.filterTip(.tag(tag.id), tag.name))
            }
            if more > 0 { Text("+\(more)") }
        }
        .fixedSize()
    }
}

/// Notes in the Trash stay there until they are restored.
private struct DraggableNote: ViewModifier {
    @EnvironmentObject var model: NotesModel
    let note: Note
    let title: String
    func body(content: Content) -> some View {
        if note.deleted != nil { content } else {
            content.onDrag({ model.drag(.note(note.id, from: note.notebook)) }, preview: { DragChip(glyph: .allNotes, title: title, theme: model.theme) })
        }
    }
}

enum Dates {
    /// How long ago, coarser with time; a date after a month.
    static func age(_ seconds: Int, _ strings: Strings, now: Date = Date(), calendar: Calendar = .current) -> String {
        let when = Date(timeIntervalSince1970: Double(seconds)), elapsed = Int(now.timeIntervalSince1970) - seconds
        let days = calendar.dateComponents([.day], from: calendar.startOfDay(for: when), to: calendar.startOfDay(for: now)).day ?? 0
        if elapsed < 60 { return strings.justNow }
        if elapsed < 3600 { return strings.fill(strings.minutesAgo[elapsed < 120 ? 0 : 1], elapsed / 60) }
        if days <= 0 { return strings.fill(strings.hoursAgo[elapsed < 7200 ? 0 : 1], elapsed / 3600) }
        if days == 1 { return strings.yesterday }
        if days < 30 { return strings.fill(strings.daysAgo, days) }
        let parts = calendar.dateComponents([.day, .month, .year], from: when)
        guard let months = strings.months else { return "\(parts.day!)/\(parts.month!)/\(parts.year!)" }
        return "\(months[parts.month! - 1].prefix(3)) \(parts.day!), \(parts.year!)"
    }

    static func full(_ seconds: Int, _ strings: Strings, calendar: Calendar = .current) -> String {
        let parts = calendar.dateComponents([.day, .month, .year, .hour, .minute], from: Date(timeIntervalSince1970: Double(seconds)))
        let time = String(format: "%02d:%02d", parts.hour!, parts.minute!)
        guard let months = strings.months else { return "\(parts.day!) tháng \(parts.month!), \(parts.year!) lúc \(time)" }
        return "\(months[parts.month! - 1]) \(parts.day!), \(parts.year!) at \(time)"
    }
}
