import SwiftUI

/// The find bar over the note's text (⌘F), and replace under it (⌥⌘F).
@MainActor
final class FindModel: ObservableObject {
    private unowned let model: NotesModel
    init(_ model: NotesModel) { self.model = model }

    @Published private(set) var isOpen = false
    @Published private(set) var replacing = false
    @Published var query = "" { didSet { if query != oldValue { refresh(); step() } } }
    @Published var replacement = ""
    @Published private(set) var matches: [NSRange] = []

    private var editor: EditorController { model.editor }
    /// The match that is selected.
    var current: Int? { matches.firstIndex(of: editor.view.selectedRange()) }

    /// ⌘F in the list searches the notes instead.
    func open() {
        guard model.openID != nil, model.mode.showsText, !model.listHasKeys, !model.anchors.has(.search) else { return model.focusSearch() }
        let selection = editor.view.selectedRange()
        let selected = editor.hasKeys ? (editor.text as NSString).substring(with: selection) : ""
        isOpen = true
        if !selected.trimmingCharacters(in: .whitespaces).isEmpty, !selected.contains("\n") { query = selected }
        refresh()
        model.focusSoon(.find)
    }

    func toggleReplace() {
        if !isOpen { open(); replacing = isOpen; return }
        replacing.toggle()
        model.focusSoon(replacing ? .replace : .find)
    }

    /// `false`: it was not open.
    @discardableResult func close() -> Bool {
        guard isOpen else { return false }
        isOpen = false
        replacing = false
        refresh()
        model.focusEditor()
        return true
    }

    func refresh() {
        let found = isOpen && !query.isEmpty ? (try? Core.ask("find", ["text": editor.text, "query": query], as: [[Int]].self)) ?? nil : nil
        matches = (found ?? []).map { NSRange(location: $0[0], length: $0[1]) }
        editor.find()
    }

    /// Selects the match after the selection (or before it), round the note's end.
    func step(back: Bool = false) {
        guard !matches.isEmpty else { return }
        let selection = editor.view.selectedRange()
        let next = back
            ? matches.last { $0.upperBound <= selection.location } ?? matches[matches.count - 1]
            : matches.first { $0.location >= (matches.contains(selection) ? selection.upperBound : selection.location) } ?? matches[0]
        editor.view.setSelectedRange(next)
        editor.view.scrollRangeToVisible(next)
        objectWillChange.send()
    }

    func replaceOne() {
        if model.isEditable, let current {
            let at = matches[current], length = (replacement as NSString).length
            editor.apply(TextEdit(at: at.location, len: at.length, text: replacement, sel: [at.location + length, 0]))
        }
        step()
    }

    func replaceAll() {
        guard model.isEditable else { return }
        editor.apply(Core.edit("replaceAll", editor.text, editor.view.selectedRange(), ["query": query, "with": replacement]))
    }
}
