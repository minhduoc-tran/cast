import SwiftUI

/// The menu under the caret: "/" entries, languages after a fence, words in code, notes after `[[`.
@MainActor
final class QuickMenu: ObservableObject {
    struct Row: Decodable, Equatable {
        var name: String?, hint: String?
        var section: Int?, plain: Int?, alert: Int?, attribute: Int?, kind: Int?
        var note: Int?, diagram: Int?
    }
    private struct Answer: Decodable { let source: String, at: Int, query: String, rows: [Row] }

    @Published private(set) var rows: [Row] = []
    @Published var lit = 0
    /// Where the token it completes starts, in the window's flipped coordinates (its line's rect).
    @Published private(set) var place = NSRect.zero
    private(set) var source = ""

    private weak var editor: EditorController?
    private var at = 0
    private var dismissed: Int?
    private var scheduled = false, typed = false

    var isOpen: Bool { !rows.isEmpty }
    func close() { if isOpen { rows = [] } }

    /// Once per key, however many times the text and caret report it.
    func textChanged(_ editor: EditorController, typed: Bool) {
        self.editor = editor
        self.typed = self.typed || typed
        guard !scheduled else { return }
        scheduled = true
        DispatchQueue.main.async { [self] in
            scheduled = false
            refresh(typed: self.typed)
            self.typed = false
        }
    }

    private func refresh(typed: Bool) {
        guard let editor, let model = editor.model, editor.hasKeys, editor.view.isEditable, !editor.view.hasMarkedText(),
              editor.view.selectedRange().length == 0,
              var answer = (try? Core.ask("menu", ["text": editor.text, "caret": editor.view.selectedRange().location], as: Answer.self)) ?? nil
        else { dismissed = nil; return close() }
        if answer.source == "note" { answer = Answer(source: answer.source, at: answer.at, query: answer.query, rows: notes(answer.query, model)) }
        // Moving through code is not asking for words; typing in it is.
        let wasOpen = isOpen && source == answer.source && at == answer.at
        guard !answer.rows.isEmpty, dismissed != answer.at, typed || wasOpen || ["slash", "note", "diagram"].contains(answer.source) else {
            if dismissed != answer.at { dismissed = nil }
            return close()
        }
        dismissed = nil
        if rows != answer.rows { rows = answer.rows; lit = 0 }
        (source, at) = (answer.source, answer.at)
        place = editor.rect(of: at)
    }

    private func notes(_ query: String, _ model: NotesModel) -> [Row] {
        let wanted = fold(query.trimmingCharacters(in: .whitespaces))
        let found = model.notes.lazy.filter { $0.deleted == nil && $0.id != model.openID && (wanted.isEmpty || fold($0.title).contains(wanted)) }.prefix(30)
        return found.map { note in
            let title = note.title.trimmingCharacters(in: .whitespaces)
            return Row(name: title.isEmpty ? model.strings.untitled : title, section: 3, note: note.id)
        }
    }

    func handle(_ command: Selector) -> Bool {
        guard isOpen else { return false }
        switch command {
        case #selector(NSResponder.moveUp(_:)): lit = max(lit - 1, 0)
        case #selector(NSResponder.moveDown(_:)): lit = min(lit + 1, rows.count - 1)
        case #selector(NSResponder.insertNewline(_:)), #selector(NSResponder.insertTab(_:)): return pick(lit)
        case #selector(NSResponder.cancelOperation(_:)): dismissed = at; close()
        default: return false
        }
        return true
    }

    @discardableResult func pick(_ index: Int) -> Bool {
        guard let editor, rows.indices.contains(index) else { return false }
        let row = rows[index]
        close()
        let day = DateFormatter()
        day.locale = Locale(identifier: "en_US_POSIX")
        day.dateFormat = "yyyy-MM-dd"
        var fields: [String: Any?] = ["text": editor.text, "caret": editor.view.selectedRange().location, "index": index, "today": day.string(from: Date())]
        if let note = row.note { fields["note"] = ["id": note, "title": row.name ?? ""] as [String: Any] }
        return editor.apply((try? Core.ask("menuPick", fields, as: TextEdit.self)) ?? nil)
    }
}

extension EditorController {
    /// The line rect of the character at `index`, in the window with its origin at the top.
    func rect(of index: Int) -> NSRect {
        guard let container = view.textContainer, let window = view.window, let content = window.contentView else { return .zero }
        let length = view.textStorage?.length ?? 0
        var rect: NSRect
        if index < length {
            rect = layout.boundingRect(forGlyphRange: NSRange(location: layout.glyphIndexForCharacter(at: index), length: 1), in: container)
        } else {
            rect = layout.extraLineFragmentRect
        }
        rect = rect.offsetBy(dx: view.textContainerOrigin.x, dy: view.textContainerOrigin.y)
        rect = view.convert(rect, to: nil)
        return NSRect(x: rect.minX, y: content.bounds.height - rect.maxY, width: rect.width, height: rect.height)
    }
}
