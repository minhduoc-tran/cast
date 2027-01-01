import AppKit
import SQLite3

/// The panel asks the app to go back to Cast.
final class NotesApp: NSObject, NSApplicationDelegate { func backToCast() {} }

@main
struct Checks {
    static func same(_ got: String, _ wanted: String, line: UInt = #line) {
        precondition(got == wanted, "got \(got.debugDescription), wanted \(wanted.debugDescription)", line: line)
    }

    @MainActor static func main() throws {
        _ = NSApplication.shared
        let model = try NotesModel(), editor = model.editor, view = editor.view
        view.isAutomaticQuoteSubstitutionEnabled = false
        func type(_ text: String) { for letter in text { view.insertText(String(letter), replacementRange: NSRange(location: NSNotFound, length: 0)) } }
        func press(_ command: Selector) { if !editor.textView(view, doCommandBy: command) { view.doCommand(by: command) } }
        func fresh(_ text: String, caret: Int? = nil) {
            model.newNote()
            view.insertText(text, replacementRange: NSRange(location: 0, length: view.string.utf16.count))
            view.setSelectedRange(NSRange(location: caret ?? text.utf16.count, length: 0))
        }
        let enter = #selector(NSResponder.insertNewline(_:))

        // An empty library opens on a blank note, which goes away when left blank.
        precondition(model.notes.count == 1 && model.open?.isBlank == true)
        model.title = "Đầu tiên"
        model.edited()
        type("Xin chào")
        model.flush()
        precondition(model.open?.body == "Xin chào" && model.open?.title == "Đầu tiên")
        let first = model.openID!
        model.newNote()
        let blank = model.openID!
        model.select(first)
        precondition(model.note(blank) == nil && model.openID == first)

        // Typing helps: pairs, lists, code.
        fresh("")
        type("- [ ] một"); press(enter)
        same(view.string, "- [ ] một\n- [ ] ")
        press(enter)
        precondition(!view.string.hasSuffix("- [ ] "))
        fresh("đậm", caret: 0)
        view.setSelectedRange(NSRange(location: 0, length: 3))
        editor.key("format", ["format": "bold"])
        same(view.string, "**đậm**")
        view.undoManager?.undo()
        fresh("a\nb", caret: 0)
        editor.key("moveLines", ["down": true])
        same(view.string, "b\na")
        fresh("")
        type("f(")
        precondition(view.string == "f()" && view.selectedRange().location == 2)

        // Emoji before the caret: positions count UTF-16.
        fresh("👩‍💻 x\n- a")
        press(enter)
        same(view.string, "👩‍💻 x\n- a\n- ")

        // Headings are larger, to their last mark; the line after is not, even before anything is typed.
        fresh("# Lớn **đậm**\nchữ\n> ## Vừa\n- [ ] việc\n- [x] xong", caret: 13)
        func size(_ at: Int) -> CGFloat { (view.textStorage!.attribute(.font, at: at, effectiveRange: nil) as! NSFont).pointSize }
        precondition(size(0) == model.theme.heading(1) && size(12) == model.theme.heading(1) && size(14) == model.theme.size && size(23) == model.theme.heading(2))
        press(enter)
        precondition((view.typingAttributes[.font] as? NSFont)?.pointSize == model.theme.size)
        view.insertText("", replacementRange: NSRange(location: 13, length: 1))

        // Marks are lit on the caret's line only.
        func isLit(_ at: Int) -> Bool { editor.layout.temporaryAttribute(.foregroundColor, atCharacterIndex: at, effectiveRange: nil) != nil }
        view.setSelectedRange(NSRange(location: 3, length: 0))
        precondition(isLit(0) && isLit(6) && !isLit(18))
        view.setSelectedRange(NSRange(location: 19, length: 0))
        precondition(!isLit(0) && !isLit(6) && isLit(18))

        // A task's box is ticked where it stands; the caret stays too.
        let box = (view.string as NSString).range(of: "[ ]").location
        precondition(editor.task(at: box + 1) == box && editor.task(at: box - 1) == nil && editor.task(at: box + 3) == nil)
        editor.toggle(taskAt: box)
        precondition(view.string.contains("- [x] việc") && view.selectedRange().location == 19 && editor.task(at: box) == box)

        // Find and replace.
        fresh("Một một MỘT")
        model.find.open()
        model.find.query = "một"
        precondition(model.find.matches.count == 3)
        model.find.replacement = "hai"
        model.find.replaceAll()
        same(view.string, "hai hai hai")

        // Places: nested notebooks, no loops, tags, statuses.
        model.begin(.newNotebook(nil)); model.draft?.name = "Việc"; model.commitDraft()
        let work = model.notebooks.first { $0.name == "Việc" }!
        model.begin(.newNotebook(work.id)); model.draft?.name = "Con"; model.commitDraft()
        let child = model.notebooks.first { $0.name == "Con" }!
        precondition(child.parent == work.id && !model.notebooks.canMove(work.id, to: child.id))
        model.begin(.newNotebook(nil)); model.draft?.name = "việc"; model.commitDraft()
        precondition(model.draft?.invalid == true)
        model.cancelDraft()
        model.show(.all)
        model.select(first)
        model.move(note: first, to: child.id)
        model.tagOpenNote(named: "gấp")
        model.setStatus(1)
        precondition(model.open?.notebook == child.id && model.open?.tags.count == 1 && model.open?.status == 1)
        model.show(.notebook(work.id))
        precondition(model.visible.map(\.id) == [first])

        // The column at the left: kept to what is open, walked with the keys; notes dropped on its rows.
        model.show(.all)
        model.goLeft()
        precondition(model.navHasKeys && model.navPlaces.first == .all && model.navPlaces.last == .trash)
        model.stepNav(1); model.stepNav(1)
        precondition(model.filter == .notebook(work.id))
        model.goLeft()
        precondition(model.collapsed.contains(work.id) && !model.navPlaces.contains(.notebook(child.id)))
        model.goRight()
        precondition(model.navHasKeys && !model.collapsed.contains(work.id))
        model.notebooksOpen = false
        precondition(!model.navPlaces.contains(.inbox))
        model.show(.notebook(child.id))
        precondition(model.notebooksOpen)
        model.goRight()
        precondition(!model.navHasKeys)
        model.show(.all)
        fresh("thả")
        model.flush()
        let dropped = model.openID!, label = model.tags[0].id
        func letGo(_ place: DropPlace) -> Bool {
            _ = model.drag(.note(dropped, from: model.note(dropped)?.notebook))
            guard model.canDrop(place) else { return false }
            model.drop(on: place)
            return true
        }
        precondition(letGo(.tag(label)) && model.note(dropped)?.tags == [label] && !letGo(.tag(label)))
        precondition(letGo(.status(1)) && model.note(dropped)?.status == 1 && !letGo(.status(1)) && !letGo(.top))
        model.show(.status(1))
        model.select(dropped)
        precondition(letGo(.status(2)) && model.openID != dropped, "a note dropped elsewhere leaves the list it was in")
        precondition(letGo(.trash) && model.note(dropped)?.deleted != nil)
        model.show(.all)

        // A notebook or tag clicked on a note lists its notes; again, all of them.
        same(model.path(ofNotebook: child.id), "Việc/Con")
        model.toggleFilter(.notebook(child.id), from: first)
        precondition(model.filter == .notebook(child.id) && model.openID == first && model.visible.map(\.id) == [first])
        model.toggleFilter(.tag(label), from: first)
        precondition(model.filter == .tag(label) && model.openID == first)
        model.toggleFilter(.tag(label), from: first)
        precondition(model.filter == .all && model.openID == first)

        // Search without accents, then out of the way.
        model.show(.all)
        model.query = "dau tien"
        precondition(model.visible.map(\.id) == [first])
        model.query = ""

        // Trash and back.
        model.select(first)
        model.delete(.note(model.open!)) // `deleteOpen` asks first
        precondition(model.note(first)?.deleted != nil && !model.visible.contains { $0.id == first })
        model.show(.trash)
        model.select(first)
        precondition(!model.isEditable)
        model.restoreOpen()
        precondition(model.note(first)?.deleted == nil)

        // A picture from the clipboard becomes a file of the library's.
        let board = NSPasteboard(name: NSPasteboard.Name("quick-notes-checks")), dot = NSBitmapImageRep(
            bitmapDataPlanes: nil, pixelsWide: 4, pixelsHigh: 4, bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true,
            isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
        board.clearContents()
        board.setData(dot.tiffRepresentation, forType: .tiff)
        let link = NoteImages.paste(board, model)!
        precondition(FileManager.default.fileExists(atPath: NoteImages.file(link, in: model.folder)!.path))
        precondition(NoteImages.file("../../etc/passwd.png", in: model.folder) == nil)

        // Dates.
        let now = Date(timeIntervalSince1970: 1_790_000_000), at = 1_790_000_000
        precondition(Dates.age(at - 30, .english, now: now) == Strings.english.justNow)
        precondition(Dates.age(at - 26 * 3600, .english, now: now) == Strings.english.yesterday)

        // What the list shows of a note.
        var day = model.note(first)!
        (day.title, day.body, day.preview) = ("Đi chợ", "\n# Đi chợ\n- [ ] sữa 2 hộp", "Đi chợ sữa 2 hộp")
        precondition(day.excerpt == "sữa 2 hộp" && day.words == 5)
        (day.title, day.body, day.preview) = ("Đi", "Đi chợ", "Đi chợ")
        precondition(day.excerpt == "Đi chợ")

        // The window can be made and drawn at its smallest.
        model.show(.all)
        let window = NotesPanel(model)
        for mode in EditorMode.allCases {
            model.setMode(mode)
            window.setContentSize(window.minSize)
            window.contentView?.layoutSubtreeIfNeeded()
        }

        // A click on a task's box in the text ticks it, and does not take the caret there.
        model.setMode(.edit)
        window.setContentSize(NSSize(width: 1500, height: 680))
        fresh("# Việc\n- [ ] sữa", caret: 2)
        window.contentView?.layoutSubtreeIfNeeded()
        let mark = view.layoutManager!.boundingRect(forGlyphRange: NSRange(location: 10, length: 1), in: view.textContainer!)
        let spot = view.convert(NSPoint(x: mark.midX + view.textContainerOrigin.x, y: mark.midY + view.textContainerOrigin.y), to: nil)
        view.mouseDown(with: NSEvent.mouseEvent(with: .leftMouseDown, location: spot, modifierFlags: [], timestamp: 0, windowNumber: window.windowNumber,
                                                context: nil, eventNumber: 0, clickCount: 1, pressure: 1)!)
        same(view.string, "# Việc\n- [x] sữa")
        precondition(view.selectedRange().location == 2)

        // The bar over selected text: what it has, and a table's rows.
        func settle() { RunLoop.main.run(until: Date(timeIntervalSinceNow: 0.05)) }
        fresh("một **hai**\n\n| a | b |\n| --- | --- |\n| c | d |")
        settle()
        _ = window.makeFirstResponder(view)
        precondition(!editor.bar.isOpen)
        view.setSelectedRange(NSRange(location: 6, length: 3)); settle()
        precondition(editor.bar.state?.on == ["bold"] && editor.bar.state?.table == nil)
        editor.bar.run(.heading2); settle()
        precondition(view.string.hasPrefix("## một **hai**") && editor.bar.state?.on == ["bold", "heading2"])
        precondition(editor.textView(view, doCommandBy: #selector(NSResponder.cancelOperation(_:))) && !editor.bar.isOpen && editor.hasKeys)
        view.setSelectedRange(NSRange(location: (view.string as NSString).range(of: "d |").location, length: 1)); settle()
        precondition(editor.bar.state?.table?.body == true && editor.bar.state?.table?.columns == 2)
        editor.bar.run(.rowBelow); settle()
        precondition(view.string.hasSuffix("| c | d |\n|  |  |") && editor.bar.isOpen, "it stays for the next row")
        editor.bar.run(.deleteRow); settle()
        precondition(view.string.hasSuffix("| c | d |") && editor.tableItems()?.count == 6)
        type("x"); settle()
        precondition(!editor.bar.isOpen)

        // A code block is copied whole, without its quote's marks; a diagram has a picture too.
        fresh("> ```swift\n> let a = 1\n>\n>   b\n> ```\nchữ\n\n```mermaid\nflowchart LR\n  A --> B\n```")
        window.contentView?.layoutSubtreeIfNeeded()
        same(view.block(holding: 12)!.source(), "let a = 1\n\n  b")
        precondition(view.block(holding: (view.string as NSString).range(of: "chữ").location + 1) == nil)
        let codeFrame = view.block(holding: 12)!.frame
        precondition(view.block(at: NSPoint(x: codeFrame.midX, y: codeFrame.midY))?.frame == codeFrame)
        model.setMode(.preview)
        RunLoop.main.run(until: Date(timeIntervalSinceNow: 0.6))
        window.contentView?.layoutSubtreeIfNeeded()
        let reading = model.preview.view
        let blocks = stride(from: CGFloat(0), to: reading.bounds.height, by: 6).compactMap { reading.block(at: NSPoint(x: reading.bounds.midX, y: $0)) }
        same(blocks.first!.source(), "let a = 1\n\n  b")
        precondition(blocks.last!.picture.flatMap { BlockTools.png($0, on: .white) } != nil && blocks.last!.source().contains("A --> B"))
        model.setMode(.edit)

        // Every format has a key of its own, which its tooltip tells, in both languages.
        precondition(Set(FormatCommand.allCases.map(\.keyLabel)).count == FormatCommand.allCases.count)
        for strings in [Strings.english, .vietnamese] {
            precondition(Set(FormatCommand.allCases.map { $0.title(strings) }).count == FormatCommand.allCases.count)
        }
        same(FormatCommand.deleteColumn.tip(.vietnamese), "Xoá cột ⌃⌘⇧⌫")
        same(FormatCommand.strike.keyLabel + FormatCommand.heading1.keyLabel, "⌘⇧X⌥⌘1")

        // Clicks reach the rows, and the buttons beside the traffic lights.
        model.setMode(.edit)
        window.setContentSize(NSSize(width: 1120, height: 680))
        NSApp.setActivationPolicy(.accessory)
        NSApp.finishLaunching()
        if ProcessInfo.processInfo.environment["CAST_CHECK_CLICKS"] == "1" {
            NSApp.activate(ignoringOtherApps: true)
            window.makeKeyAndOrderFront(nil)
        }
        func wait(_ seconds: Double = 0.35) {
            let end = Date(timeIntervalSinceNow: seconds)
            while let next = NSApp.nextEvent(matching: .any, until: end, inMode: .default, dequeue: true) { NSApp.sendEvent(next) }
        }
        // Someone at work on this Mac takes the keys away: then clicks say nothing, and the rest of them is left out.
        struct KeysTaken: Error {}
        func click(_ x: CGFloat, _ y: CGFloat, count: Int = 1) throws {
            guard window.isKeyWindow else { throw KeysTaken() }
            for turn in 1...count {
                for kind in [NSEvent.EventType.leftMouseDown, .leftMouseUp] {
                    let event = NSEvent.mouseEvent(with: kind, location: NSPoint(x: x, y: window.frame.height - y), modifierFlags: [],
                                                   timestamp: ProcessInfo.processInfo.systemUptime, windowNumber: window.windowNumber,
                                                   context: nil, eventNumber: 0, clickCount: turn, pressure: kind == .leftMouseDown ? 1 : 0)!
                    NSApp.postEvent(event, atStart: false)
                    while let next = NSApp.nextEvent(matching: .any, until: Date(timeIntervalSinceNow: 0.02), inMode: .default, dequeue: true) { NSApp.sendEvent(next) }
                }
            }
            wait()
            guard window.isKeyWindow else { throw KeysTaken() }
        }
        wait()
        do {
            try click(80, 160)
            precondition(model.filter == .notebook(work.id), "a click on a notebook shows it")
            try click(80, 160, count: 2)
            precondition(model.draft?.target == .notebook(work.id), "a double click renames it")
            model.cancelDraft()
            wait()
            try click(80, 66)
            precondition(model.filter == .all, "a click on All Notes shows them: \(model.filter), \(String(describing: model.draft)), key \(window.isKeyWindow)")
            try click(230, 26)
            precondition(model.navCollapsed, "the sidebar button works in the title bar")
            try click(108, 26)
            precondition(!model.navCollapsed)
            try click(989, 26)
            precondition(model.mode == .split, "so does the mode control")
            try click(956, 26)
            precondition(model.mode == .edit)

            // In the preview: a checkbox ticks its line, a box of a diagram moves.
            fresh("- [ ] mua sữa\n\n```mermaid\nflowchart LR\n  A[Một] --> B[Hai]\n```\n")
            model.setMode(.preview)
            wait(1)
            let page = model.preview.view
            func place(_ wanted: (Any?) -> Bool, of key: NSAttributedString.Key) -> NSPoint {
                var found = NSRange(location: 0, length: 0)
                page.textStorage!.enumerateAttribute(key, in: NSRange(location: 0, length: page.textStorage!.length)) { value, range, stop in
                    if wanted(value) { found = NSRange(location: range.location, length: 1); stop.pointee = true }
                }
                let rect = page.layoutManager!.boundingRect(forGlyphRange: page.layoutManager!.glyphRange(forCharacterRange: found, actualCharacterRange: nil), in: page.textContainer!)
                let point = page.convert(NSPoint(x: rect.minX + page.textContainerOrigin.x + 6, y: rect.midY + page.textContainerOrigin.y), to: nil)
                return NSPoint(x: point.x, y: window.frame.height - point.y)
            }
            let box = place({ $0 != nil }, of: .castTask)
            try click(box.x, box.y)
            precondition(view.string.hasPrefix("- [x] mua sữa"), "a click ticks the task")
            let diagram = place({ ($0 as? NSTextAttachment)?.attachmentCell is DiagramCell }, of: .attachment)
            for (kind, shift) in [(NSEvent.EventType.leftMouseDragged, 60.0), (.leftMouseUp, 60.0)] {
                NSApp.postEvent(NSEvent.mouseEvent(with: kind, location: NSPoint(x: diagram.x + 20, y: window.frame.height - diagram.y - shift), modifierFlags: [],
                                                   timestamp: ProcessInfo.processInfo.systemUptime, windowNumber: window.windowNumber,
                                                   context: nil, eventNumber: 0, clickCount: 1, pressure: 1)!, atStart: false)
            }
            window.sendEvent(NSEvent.mouseEvent(with: .leftMouseDown, location: NSPoint(x: diagram.x + 20, y: window.frame.height - diagram.y), modifierFlags: [],
                                                timestamp: ProcessInfo.processInfo.systemUptime, windowNumber: window.windowNumber,
                                                context: nil, eventNumber: 0, clickCount: 1, pressure: 1)!)
            wait()
            precondition(view.string.contains("%% cast-layout"), "a dragged box keeps its place in the note")
            model.setMode(.edit)
            wait()
            let count = model.notes.count
            try click(489, 70)
            precondition(model.notes.count == count + 1, "and the new note button")
        } catch {
            print("Clicks not all checked: the window could not keep the keys")
            model.cancelDraft()
            model.setMode(.edit)
        }
        window.orderOut(nil)

        // Undo stops at the note it was made in, with only the preview shown too.
        fresh("một")
        let one = model.openID!
        view.insertText(" hai", replacementRange: NSRange(location: 3, length: 0))
        fresh("ba")
        let undo = model.editor.undoManager(for: view)!
        while undo.canUndo { undo.undo() }
        precondition(view.string.isEmpty, "undo went into another note: \(view.string)")
        view.insertText("ba", replacementRange: NSRange(location: 0, length: 0))

        // What an input method still holds stays with its note.
        view.setMarkedText("tiê", selectedRange: NSRange(location: 3, length: 0), replacementRange: NSRange(location: 2, length: 0))
        let composing = model.openID!
        model.select(one)
        precondition(!view.hasMarkedText() && view.string == "một hai", "the composition did not follow: \(view.string)")
        precondition(model.note(composing)?.body == "batiê")

        // A save that fails keeps the note open, with its text; another Cast's work is not hidden.
        view.insertText("!", replacementRange: NSRange(location: 7, length: 0))
        let file = URL(fileURLWithPath: ProcessInfo.processInfo.environment["CAST_CONFIG_PATH"]!).deletingLastPathComponent().appendingPathComponent("notes-library.db")
        var lock: OpaquePointer?
        precondition(sqlite3_open(file.path, &lock) == SQLITE_OK && sqlite3_exec(lock, "BEGIN IMMEDIATE", nil, nil, nil) == SQLITE_OK)
        model.select(composing)
        precondition(model.openID == one && view.string == "một hai!" && model.problem != nil, "an unsaved note stays")
        model.newNote()
        precondition(model.openID == one)
        sqlite3_exec(lock, "ROLLBACK", nil, nil, nil)
        sqlite3_close(lock)
        model.select(composing)
        precondition(model.openID == composing && model.note(one)?.body == "một hai!", "and is saved later")

        // No matches are kept for a text that is gone.
        model.find.query = "batiê"
        model.closeOpen()
        model.find.refresh()
        precondition(model.find.matches.isEmpty)
        precondition(PreviewBuilder.url("https://vi.wikipedia.org/wiki/Tiếng_Việt#Chữ") != nil)

        // Reopened, all is there.
        model.closeOpen()
        let again = try NotesModel()
        precondition(again.note(first)?.body == "Xin chào")
        print("Quick Notes checks passed")
    }
}
