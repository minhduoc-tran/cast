import AppKit

@MainActor
func mainMenu(target: TaskManagerApp, stages: [Stage]) -> NSMenu {
    let main = NSMenu()
    func item(_ title: String, _ action: Selector, _ key: String = "", _ modifiers: NSEvent.ModifierFlags = .command, own: Bool = true, value: String? = nil) -> NSMenuItem {
        let item = NSMenuItem(title: title, action: action, keyEquivalent: key)
        item.keyEquivalentModifierMask = modifiers
        item.representedObject = value
        if own { item.target = target }
        return item
    }
    func add(_ title: String, _ items: [NSMenuItem?]) {
        let menu = NSMenu(title: title)
        items.forEach { menu.addItem($0 ?? .separator()) }
        main.addItem(withTitle: title, action: nil, keyEquivalent: "").submenu = menu
    }
    add("Task Manager", [
        item(L("Hide Task Manager", "Ẩn Task Manager"), #selector(NSApplication.hide(_:)), "h", own: false),
        nil,
        item(L("Quit Task Manager", "Thoát Task Manager"), #selector(NSApplication.terminate(_:)), "q", own: false),
    ])
    add(L("Task", "Việc"), [
        item(L("New Task", "Việc mới"), #selector(TaskManagerApp.newTask), "n"),
        item(L("New Project", "Dự án mới"), #selector(TaskManagerApp.newProject), "n", [.command, .shift]),
        nil,
    ] + stages.enumerated().map { index, stage in item(stage.title, #selector(TaskManagerApp.setStage(_:)), index < 9 ? "\(index + 1)" : "", [.command, .option], value: stage.id) } + [
        nil,
        item(L("Duplicate", "Nhân đôi"), #selector(TaskManagerApp.duplicate), "d"),
        item(L("Archive", "Lưu trữ"), #selector(TaskManagerApp.archive), "\u{8}"),
        nil,
        item(L("Close", "Đóng"), #selector(NSWindow.performClose(_:)), "w", own: false),
    ])
    add(L("Edit", "Sửa"), [
        item(L("Undo", "Hoàn tác"), #selector(TaskManagerApp.undoLast), "z"),
        item(L("Redo", "Làm lại"), #selector(TaskManagerApp.redoLast), "z", [.command, .shift]),
        nil,
        item(L("Cut", "Cắt"), #selector(NSText.cut(_:)), "x", own: false),
        item(L("Copy", "Sao chép"), #selector(NSText.copy(_:)), "c", own: false),
        item(L("Paste", "Dán"), #selector(NSText.paste(_:)), "v", own: false),
        item(L("Select All", "Chọn tất cả"), #selector(NSText.selectAll(_:)), "a", own: false),
        nil,
        item(L("Find Tasks", "Tìm việc"), #selector(TaskManagerApp.find), "f"),
    ])
    add(L("View", "Hiển thị"), [
        item("Kanban", #selector(TaskManagerApp.showMode(_:)), "1", value: "board"),
        item(L("List", "Danh sách"), #selector(TaskManagerApp.showMode(_:)), "2", value: "list"),
        item("Gantt", #selector(TaskManagerApp.showMode(_:)), "3", value: "gantt"),
        nil,
        item(L("Tasks Due Today", "Việc hôm nay"), #selector(TaskManagerApp.showToday), "t", [.command, .shift]),
        item(L("Go to Today in Gantt", "Về hôm nay trên Gantt"), #selector(TaskManagerApp.jumpToToday), "t"),
        item(L("Show or Hide Sidebar", "Ẩn hiện thanh bên"), #selector(TaskManagerApp.toggleSidebar), "l", [.command, .shift]),
    ])
    add(L("Window", "Cửa sổ"), [
        item(L("Minimize", "Thu nhỏ"), #selector(NSWindow.performMiniaturize(_:)), "m", own: false),
        item(L("Enter Full Screen", "Toàn màn hình"), #selector(NSWindow.toggleFullScreen(_:)), "f", [.command, .control], own: false),
    ])
    return main
}
