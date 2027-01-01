import AppKit

/// The menu bar, which is also where the window's shortcuts are.
@MainActor
func mainMenu(_ strings: Strings, target: NotesApp) -> NSMenu {
    let isVietnamese = strings.months == nil
    func say(_ english: String, _ vietnamese: String) -> String { isVietnamese ? vietnamese : english }
    let main = NSMenu()
    func add(_ name: String, _ items: [NSMenuItem?]) {
        let menu = NSMenu(title: name)
        items.forEach { menu.addItem($0 ?? .separator()) }
        main.addItem(withTitle: name, action: nil, keyEquivalent: "").submenu = menu
    }
    /// `key`: the shortcut; an upper-case letter is with Shift.
    func item(_ title: String, _ action: Selector, _ key: String = "", _ modifiers: NSEvent.ModifierFlags = .command, own: Bool = true) -> NSMenuItem {
        let item = NSMenuItem(title: title, action: action, keyEquivalent: key)
        item.keyEquivalentModifierMask = modifiers
        if own { item.target = target }
        return item
    }
    let up = String(UnicodeScalar(NSUpArrowFunctionKey)!), down = String(UnicodeScalar(NSDownArrowFunctionKey)!)
    add("Quick Notes", [
        item(say("Hide Quick Notes", "Ẩn Quick Notes"), #selector(NSApplication.hide(_:)), "h", own: false),
        item(say("Hide Others", "Ẩn các mục khác"), #selector(NSApplication.hideOtherApplications(_:)), "h", [.command, .option], own: false),
        nil,
        item(say("Quit Quick Notes", "Thoát Quick Notes"), #selector(NSApplication.terminate(_:)), "q", own: false),
    ])
    add(say("Note", "Ghi chú"), [
        item(strings.newNoteTooltip, #selector(NotesApp.newNote), "n"),
        item(strings.newNotebookTooltip, #selector(NotesApp.newNotebook), "n", [.command, .shift]),
        nil,
        item(strings.pinTooltip, #selector(NotesApp.togglePin), "p", [.command, .shift]),
        item(strings.moveToNotebookTooltip, #selector(NotesApp.moveToNotebook), "m", [.command, .shift]),
        item(strings.statusTooltip, #selector(NotesApp.changeStatus), "s", [.command, .shift]),
        item(strings.addTagsTooltip, #selector(NotesApp.addTags), "t", [.command, .shift]),
        nil,
        item(strings.deleteTooltip, #selector(NotesApp.deleteNote), "\u{8}"),
        item(say("Close", "Đóng"), #selector(NSWindow.performClose(_:)), "w", own: false),
    ])
    add(say("Edit", "Sửa"), [
        item(say("Undo", "Hoàn tác"), Selector(("undo:")), "z", own: false),
        item(say("Redo", "Làm lại"), Selector(("redo:")), "z", [.command, .shift], own: false),
        nil,
        item(say("Cut", "Cắt"), #selector(NSText.cut(_:)), "x", own: false),
        item(say("Copy", "Sao chép"), #selector(NSText.copy(_:)), "c", own: false),
        item(say("Copy Code Block", "Sao chép khối mã"), #selector(NotesApp.copyBlock), "c", [.command, .option]),
        item(say("Paste", "Dán"), #selector(NotesApp.pasteAnything), "v"),
        item(say("Select All", "Chọn tất cả"), #selector(NSText.selectAll(_:)), "a", own: false),
        nil,
        item(strings.findPlaceholder, #selector(NotesApp.find), "f"),
        item(say("Find and Replace", "Tìm và thay"), #selector(NotesApp.findAndReplace), "f", [.command, .option]),
        item(strings.findNext, #selector(NotesApp.findNext), "g"),
        item(strings.findPrevious, #selector(NotesApp.findPrevious), "g", [.command, .shift]),
        item(say("Search All Notes", "Tìm mọi ghi chú"), #selector(NotesApp.searchNotes), "f", [.command, .shift]),
    ])
    func format(_ commands: [FormatCommand]) -> [NSMenuItem?] {
        commands.map { command in
            let entry = item(command.title(strings), #selector(NotesApp.format(_:)), command.key.0, command.key.1)
            entry.representedObject = command.rawValue
            return entry
        } + [nil]
    }
    add(say("Format", "Định dạng"), format(FormatCommand.words) + format(FormatCommand.headings) + format(FormatCommand.lists) + [
        item(say("Toggle To-do", "Đánh dấu việc"), #selector(NotesApp.task), "\r"),
        item(say("Toggle Comment", "Bật/tắt chú thích"), #selector(NotesApp.comment), "/"),
        item(say("Move Line Up", "Chuyển dòng lên"), #selector(NotesApp.linesUp), up, .option),
        item(say("Move Line Down", "Chuyển dòng xuống"), #selector(NotesApp.linesDown), down, .option),
        item(say("Duplicate Line", "Nhân đôi dòng"), #selector(NotesApp.duplicateLines), "d", [.command, .shift]),
    ])
    add(say("Table", "Bảng"), format(FormatCommand.cells) + format(FormatCommand.aligns).dropLast())
    add(say("View", "Hiển thị"), [
        item(strings.toggleSidebarTooltip, #selector(NotesApp.toggleSidebar), "l", [.command, .shift]),
        item(strings.hideListTooltip, #selector(NotesApp.toggleList), "\\"),
        item([strings.modeEdit, strings.modeSplit, strings.modePreview].joined(separator: " / "), #selector(NotesApp.cycleMode), "e"),
        nil,
        item(strings.backTooltip, #selector(NotesApp.goBack), "["),
        item(strings.forwardTooltip, #selector(NotesApp.goForward), "]"),
    ])
    add(say("Window", "Cửa sổ"), [
        item(say("Minimize", "Thu nhỏ"), #selector(NSWindow.performMiniaturize(_:)), "m", own: false),
        item(say("Enter Full Screen", "Toàn màn hình"), #selector(NSWindow.toggleFullScreen(_:)), "f", [.command, .control], own: false),
    ])
    return main
}
