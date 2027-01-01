import SwiftUI

/// The bar over selected text: marks for words, kinds of line, or a table's rows and columns.
@MainActor
final class FormatBar: ObservableObject {
    struct State: Decodable, Equatable {
        struct Table: Decodable, Equatable { let at: Int, body: Bool, columns: Int }
        /// The formats the selection has, by the core's names.
        let on: [String]
        let table: Table?
    }

    @Published private(set) var state: State?
    /// The selection's first line and the text's visible part, in the window with its origin at the top.
    @Published private(set) var place = NSRect.zero
    @Published private(set) var room = NSRect.zero

    private weak var editor: EditorController?
    private var scheduled = false
    /// The selection Esc closed it over.
    private var dismissed: NSRange?
    /// The caret a table button left: the bar stays for the next row or column.
    private var held: NSRange?
    private var watch: NSObjectProtocol?

    var isOpen: Bool { state != nil }

    func close() {
        held = nil
        if state != nil { state = nil }
    }

    /// Esc; `false`: there was nothing to close.
    func dismiss() -> Bool {
        guard isOpen, let editor else { return false }
        close()
        dismissed = editor.view.selectedRange()
        return true
    }

    /// Once per key, however many times the text and caret report it.
    func selectionChanged(_ editor: EditorController) {
        self.editor = editor
        if state == nil, editor.view.selectedRange().length == 0 { dismissed = nil; return }
        guard !scheduled else { return }
        scheduled = true
        DispatchQueue.main.async { [self] in
            scheduled = false
            refresh()
        }
    }

    private func refresh() {
        guard let editor else { return }
        let view = editor.view, selection = view.selectedRange()
        if dismissed != selection { dismissed = nil }
        // While the mouse still selects, it would be in the way.
        guard editor.hasKeys, view.isEditable, !view.hasMarkedText(), dismissed == nil, NSEvent.pressedMouseButtons == 0,
              selection.length > 0 || held == selection,
              let new = (try? Core.ask("formatState", ["text": editor.text, "sel": [selection.location, selection.length]], as: State.self)) ?? nil
        else { return close() }
        if state != new { state = new }
        move()
        guard watch == nil else { return }
        editor.scroll.contentView.postsBoundsChangedNotifications = true
        watch = NotificationCenter.default.addObserver(forName: NSView.boundsDidChangeNotification, object: editor.scroll.contentView, queue: .main) { [weak self] _ in
            MainActor.assumeIsolated { if self?.isOpen == true { self?.move() } }
        }
    }

    private func move() {
        guard let editor, let content = editor.view.window?.contentView else { return }
        let selection = editor.view.selectedRange(), first = editor.rect(of: selection.location)
        let last = selection.length > 1 ? editor.rect(of: selection.upperBound - 1) : first
        let seen = editor.scroll.convert(editor.scroll.bounds, to: nil)
        let visible = NSRect(x: seen.minX, y: content.bounds.height - seen.maxY, width: seen.width, height: seen.height)
        let isOneLine = abs(last.minY - first.minY) < 2
        // Over a table, not over its rows; over the selected row once the table's top is far away.
        var top = first.minY
        if let table = state?.table {
            let start = editor.rect(of: table.at).minY
            if start >= visible.minY - 20, top - start < 240 { top = start }
        }
        let new = NSRect(x: first.minX, y: top, width: isOneLine ? max(last.maxX - first.minX, 0) : 0, height: last.maxY - top)
        if place != new { place = new }
        if room != visible { room = visible }
    }

    func run(_ command: FormatCommand) {
        guard let editor, editor.format(command) else { return }
        if (FormatCommand.aligns + FormatCommand.cells).contains(command) { held = editor.view.selectedRange() }
        selectionChanged(editor)
    }
}

/// Where the bar is drawn, over the window's other views.
struct FormatBarView: View {
    @EnvironmentObject var model: NotesModel
    @ObservedObject var bar: FormatBar

    private static let side: CGFloat = 28, gap: CGFloat = 9, edge: CGFloat = 4

    var body: some View {
        GeometryReader { space in
            if let state = bar.state, model.mode.showsText, isSeen {
                let groups = groups(state), size = size(groups), at = origin(size, space.size)
                row(groups, state).frame(width: size.width, height: size.height)
                    .background(RoundedRectangle(cornerRadius: 8).fill(model.theme.solidPanel.ui))
                    .overlay(RoundedRectangle(cornerRadius: 8).strokeBorder(model.theme.border.ui))
                    .shadow(color: .black.opacity(0.18), radius: 8, y: 3)
                    .offset(x: at.x, y: at.y)
                    .transition(.opacity)
            }
        }
        .animation(.easeOut(duration: 0.1), value: bar.isOpen)
    }

    private var isSeen: Bool { bar.place.maxY > bar.room.minY && bar.place.minY < bar.room.maxY }

    private func size(_ groups: [[FormatCommand]]) -> CGSize {
        let count = groups.reduce(0) { $0 + $1.count }
        return CGSize(width: CGFloat(count) * Self.side + CGFloat(groups.count - 1) * Self.gap + 2 * Self.edge, height: Self.side + 2 * Self.edge)
    }

    /// Over the first line; under the last one when there is no room there, and never out of the window.
    private func origin(_ size: CGSize, _ space: CGSize) -> CGPoint {
        let above = bar.place.minY - size.height - 6, below = bar.place.maxY + 6
        let y = above >= bar.room.minY - size.height ? above : below + size.height <= bar.room.maxY ? below : bar.room.minY + 6
        let x = bar.place.width > 0 ? bar.place.midX - size.width / 2 : bar.place.minX - 20
        let least = min(bar.room.minX + 8, space.width - size.width - 8)
        return CGPoint(x: max(max(least, 8), min(x, space.width - size.width - 8)), y: y)
    }

    private func row(_ groups: [[FormatCommand]], _ state: FormatBar.State) -> some View {
        HStack(spacing: 0) {
            ForEach(groups.indices, id: \.self) { group in
                if group > 0 { Rectangle().fill(model.theme.border.ui).frame(width: 1, height: 16).padding(.horizontal, (Self.gap - 1) / 2) }
                ForEach(groups[group], id: \.self) { command in
                    let isOn = state.on.contains(command.rawValue)
                    GlyphButton(glyph: command.glyph, size: 16, isOn: isOn, isEnabled: state.table.map(command.isPossible) ?? true,
                                color: isOn ? nil : model.theme.text, tip: command.tip(model.strings)) { bar.run(command) }
                        .frame(width: Self.side, height: Self.side)
                }
            }
        }
    }

    /// A table's rows above and columns before are in its menu: the bar is long enough.
    private func groups(_ state: FormatBar.State) -> [[FormatCommand]] {
        state.table == nil ? [FormatCommand.words, FormatCommand.headings, FormatCommand.lists]
            : [FormatCommand.words, FormatCommand.aligns, [.rowBelow, .columnAfter, .deleteRow, .deleteColumn]]
    }
}
