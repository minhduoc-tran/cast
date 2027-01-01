import AppKit

/// The note's text view: opens a note in it, colours the Markdown as it is typed and hands keys to
/// the core (`Core.edit`). There is one for the window; `EditorView` shows it.
@MainActor
final class EditorController: NSObject, NSTextViewDelegate, NSTextStorageDelegate {
    weak var model: NotesModel?
    let scroll: NSScrollView
    let view: NoteTextView
    let layout = NoteLayoutManager()
    let menu = QuickMenu()
    let bar = FormatBar()

    private var runs: [Highlights.Run] = []
    /// The part of the text changed since it was last coloured, from its two ends.
    private var touched: (start: Int, fromEnd: Int)?
    private var styler: TextStyler?
    private var programmatic = false
    /// The line whose markup is lit (see `lightMarks`).
    private var lit: NSRange?
    /// Its own, not the window's: that one would outlive the note while only the preview is shown.
    private let undo = UndoManager()

    override init() {
        let storage = NSTextStorage()
        let container = NSTextContainer(size: NSSize(width: 0, height: CGFloat.greatestFiniteMagnitude))
        container.widthTracksTextView = true
        container.lineFragmentPadding = 0
        storage.addLayoutManager(layout)
        layout.addTextContainer(container)
        view = NoteTextView(frame: .zero, textContainer: container)
        scroll = NSScrollView()
        super.init()
        storage.delegate = self
        view.controller = self
        view.delegate = self
        view.isRichText = false
        view.importsGraphics = false
        view.allowsUndo = true
        view.drawsBackground = false
        view.isVerticallyResizable = true
        view.isHorizontallyResizable = false
        view.autoresizingMask = .width
        view.minSize = .zero
        view.maxSize = NSSize(width: CGFloat.greatestFiniteMagnitude, height: .greatestFiniteMagnitude)
        view.textContainerInset = NSSize(width: 32, height: 10)
        view.isAutomaticQuoteSubstitutionEnabled = false
        view.isAutomaticDashSubstitutionEnabled = false
        view.isAutomaticTextReplacementEnabled = false
        view.isAutomaticSpellingCorrectionEnabled = false
        view.isAutomaticLinkDetectionEnabled = false
        view.isAutomaticDataDetectionEnabled = false
        view.isContinuousSpellCheckingEnabled = false
        view.isGrammarCheckingEnabled = false
        view.usesFindBar = false
        view.usesFontPanel = false
        view.smartInsertDeleteEnabled = false
        scroll.documentView = view
        scroll.hasVerticalScroller = true
        scroll.autohidesScrollers = true
        scroll.drawsBackground = false
        scroll.borderType = .noBorder
        scroll.automaticallyAdjustsContentInsets = false
        layout.delegate = layout
        // A long note is laid out where it is looked at, not whole at every change of width.
        layout.allowsNonContiguousLayout = true
    }

    /// As a Swift string: the text view's own is many times slower to read and compare.
    var text: String { view.string.data(using: .utf8).map { String(decoding: $0, as: UTF8.self) } ?? view.string }
    var hasKeys: Bool { view.window?.firstResponder === view }
    func focus() { if view.window != nil { view.window?.makeFirstResponder(view) } }

    func undoManager(for view: NSTextView) -> UndoManager? { undo }

    /// Text an input method is still composing (Telex) becomes text; `true`: there was some.
    func settle() -> Bool {
        guard view.hasMarkedText() else { return false }
        view.unmarkText()
        view.inputContext?.discardMarkedText()
        return true
    }

    // MARK: Opening

    func open(_ text: String, editable: Bool) {
        menu.close()
        bar.close()
        view.tools.hide()
        programmatic = true
        view.string = text
        programmatic = false
        undo.removeAllActions()
        view.isEditable = editable
        view.setSelectedRange(NSRange(location: (text as NSString).length, length: 0))
        dress()
        view.scroll(.zero)
        scroll.contentView.scroll(to: .zero)
    }

    /// The note was written elsewhere: only what differs is replaced, so the caret and the scroll stay.
    func follow(_ new: String) {
        let old = view.string as NSString, text = new as NSString
        guard !old.isEqual(to: new) else { return }
        let shorter = min(old.length, text.length)
        var start = 0
        while start < shorter, old.character(at: start) == text.character(at: start) { start += 1 }
        var end = 0
        while end < shorter - start, old.character(at: old.length - 1 - end) == text.character(at: text.length - 1 - end) { end += 1 }
        // Never between the halves of an emoji: its second half may be all that differs.
        let changed = (view.string as NSString).rangeOfComposedCharacterSequences(for: NSRange(location: start, length: old.length - end - start))
        let written = NSRange(location: changed.location, length: text.length - (old.length - changed.upperBound) - changed.location)
        programmatic = true
        view.textStorage?.replaceCharacters(in: changed, with: text.substring(with: written))
        programmatic = false
        undo.removeAllActions()
        restyle()
        model?.find.refresh()
    }

    /// The theme changed, or another note is open: every style is set again.
    func dress() {
        guard let model else { return }
        let styler = TextStyler(model.theme)
        self.styler = styler
        layout.dress(model.theme, base: styler.base)
        view.font = styler.base
        view.typingAttributes = styler.plain
        view.insertionPointColor = view.isEditable ? model.theme.accent : .clear
        view.selectedTextAttributes = [.backgroundColor: model.theme.accent.faded(0.3)]
        view.placeholder = model.strings.editorPlaceholder
        let all = NSRange(location: 0, length: view.textStorage?.length ?? 0)
        view.textStorage?.setAttributes(styler.plain, range: all)
        runs = []
        touched = (0, 0)
        restyle()
        view.needsDisplay = true
    }

    // MARK: Colouring

    nonisolated func textStorage(_ storage: NSTextStorage, didProcessEditing actions: NSTextStorageEditActions, range: NSRange, changeInLength delta: Int) {
        guard actions.contains(.editedCharacters) else { return }
        MainActor.assumeIsolated {
            let fromEnd = storage.length - range.upperBound
            touched = touched.map { (min($0.start, range.location), min($0.fromEnd, fromEnd)) } ?? (range.location, fromEnd)
        }
    }

    /// Colours the text again. Only the runs between the first and last that changed are set, so a
    /// long note is not laid out anew at every key.
    func restyle() {
        guard let storage = view.textStorage, let styler, let touched, !view.hasMarkedText() else { return }
        self.touched = nil
        let new = Core.highlight(text)
        let length = storage.length, tail = length - touched.fromEnd
        let shift = length - layout.styledLength
        var head = 0
        while head < min(runs.count, new.runs.count), runs[head] == new.runs[head], new.runs[head].location + new.runs[head].length <= touched.start { head += 1 }
        var end = 0
        while end < min(runs.count, new.runs.count) - head {
            var old = runs[runs.count - 1 - end]
            old.location += shift
            guard old == new.runs[new.runs.count - 1 - end], old.location >= tail else { break }
            end += 1
        }
        let from = head == 0 ? 0 : new.runs[head - 1].location + new.runs[head - 1].length
        let to = end == 0 ? length : new.runs[new.runs.count - end].location
        if to > from {
            storage.beginEditing()
            storage.setAttributes(styler.plain, range: NSRange(location: from, length: to - from))
            for run in new.runs[head..<(new.runs.count - end)] {
                storage.setAttributes(styler.attributes(run.style), range: NSRange(location: run.location, length: run.length))
            }
            storage.endEditing()
        }
        runs = new.runs
        layout.panels = new.panels
        layout.styledLength = length
        // A word an input method starts here looks like what is before it, not like a heading just left.
        let caret = view.selectedRange().location
        let isAfterText = caret > 0 && caret <= length && (storage.string as NSString).character(at: caret - 1) != 10
        view.typingAttributes = isAfterText ? storage.attributes(at: caret - 1, effectiveRange: nil) : styler.plain
        layout.removeTemporaryAttribute(.foregroundColor, forCharacterRange: NSRange(location: 0, length: length))
        lit = nil
        lightMarks()
        view.needsDisplay = true
    }

    /// The first run that ends after `location`.
    private func run(after location: Int) -> Int {
        var low = 0, high = runs.count
        while low < high {
            let middle = (low + high) / 2
            if runs[middle].location + runs[middle].length > location { high = middle } else { low = middle + 1 }
        }
        return low
    }

    /// Markup on the caret's line is plain to see. Only its colour changes: nothing is laid out again.
    private func lightMarks() {
        guard let theme = model?.theme, let storage = view.textStorage, storage.length == layout.styledLength else { return }
        let line = (storage.string as NSString).lineRange(for: NSRange(location: min(view.selectedRange().location, storage.length), length: 0))
        guard line != lit else { return }
        if let lit { layout.removeTemporaryAttribute(.foregroundColor, forCharacterRange: NSIntersectionRange(lit, NSRange(location: 0, length: storage.length))) }
        lit = line
        guard view.isEditable else { return }
        var at = run(after: line.location)
        while at < runs.count, runs[at].location < line.upperBound {
            if runs[at].style & 255 == TextStyler.mark {
                layout.addTemporaryAttribute(.foregroundColor, value: theme.muted, forCharacterRange: NSRange(location: runs[at].location, length: runs[at].length))
            }
            at += 1
        }
    }

    /// Where the `[ ]` or `[x]` that `character` is part of starts.
    func task(at character: Int) -> Int? {
        let at = run(after: character)
        guard at < runs.count, runs[at].location <= character, [TextStyler.task, TextStyler.done].contains(runs[at].style & 255),
              view.isEditable, !view.hasMarkedText() else { return nil }
        return runs[at].location
    }

    /// Ticks or unticks a task; the caret and the scroll stay where they are.
    func toggle(taskAt offset: Int) {
        if let edit = Core.edit("toggleTask", text, NSRange(location: offset, length: 0)) { applyAside(edit) }
    }

    /// Marks what the find bar looks for.
    func find() {
        guard let model else { return }
        let all = NSRange(location: 0, length: view.textStorage?.length ?? 0)
        layout.removeTemporaryAttribute(.backgroundColor, forCharacterRange: all)
        for range in model.find.matches where range.upperBound <= all.length {
            layout.addTemporaryAttribute(.backgroundColor, value: model.theme.accent.faded(0.22), forCharacterRange: range)
        }
    }

    func textDidChange(_ notification: Notification) {
        guard !programmatic else { return }
        view.tools.hide()
        restyle()
        model?.edited()
        model?.find.refresh()
        menu.textChanged(self, typed: true)
    }

    func textViewDidChangeSelection(_ notification: Notification) {
        guard !programmatic else { return }
        lightMarks()
        view.needsDisplay = true
        menu.textChanged(self, typed: false)
        bar.selectionChanged(self)
    }

    // MARK: Editing

    /// An edit made elsewhere than at the caret, which stays where it was.
    func applyAside(_ edit: TextEdit) {
        let caret = view.selectedRange()
        let moved = caret.location > edit.at ? max(edit.at, caret.location + (edit.text as NSString).length - edit.len) : caret.location
        apply(TextEdit(at: edit.at, len: edit.len, text: edit.text, sel: [moved, 0]), reveals: false)
    }

    /// One undoable step.
    @discardableResult func apply(_ edit: TextEdit?, reveals: Bool = true) -> Bool {
        guard let edit, view.isEditable else { return false }
        let moves = edit.len == 0 && edit.text.isEmpty
        if !moves {
            view.breakUndoCoalescing()
            guard view.shouldChangeText(in: edit.range, replacementString: edit.text) else { return false }
            view.textStorage?.replaceCharacters(in: edit.range, with: edit.text)
            view.didChangeText()
            view.breakUndoCoalescing()
        }
        view.setSelectedRange(edit.selection)
        if reveals { view.scrollRangeToVisible(edit.selection) }
        return true
    }

    /// Asks the core what a key does; `false`: nothing of its own.
    @discardableResult func key(_ op: String, _ fields: [String: Any?] = [:]) -> Bool {
        guard view.isEditable, !view.hasMarkedText() else { return false }
        return apply(Core.edit(op, text, view.selectedRange(), fields))
    }

    func textView(_ view: NSTextView, doCommandBy command: Selector) -> Bool {
        if menu.handle(command) { return true }
        if command == #selector(NSResponder.cancelOperation(_:)), bar.dismiss() { return true }
        switch command {
        case #selector(NSResponder.insertNewline(_:)): return key("enter")
        case #selector(NSResponder.insertTab(_:)): key("tab"); return true
        case #selector(NSResponder.insertBacktab(_:)): key("tab", ["out": true]); return true
        case #selector(NSResponder.deleteBackward(_:)): return key("backspace")
        case #selector(NSResponder.cancelOperation(_:)):
            if model?.find.close() != true { model?.focusList() }
            return true
        default: return false
        }
    }
}
