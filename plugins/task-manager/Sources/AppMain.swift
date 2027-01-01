import Combine
import SwiftUI

@main struct TaskManagerMain {
    @MainActor static func main() {
        // An assistant runs the same program as its MCP server.
        if CommandLine.arguments.dropFirst().first == "--mcp" {
            // Statuses go by the names the window shows.
            Look.isVietnamese = Look.load().isVietnamese
            MCP(store: Store()).serve()
            return
        }
        let app = NSApplication.shared, delegate = TaskManagerApp()
        app.delegate = delegate
        withExtendedLifetime(delegate) { app.run() }
    }
}

@MainActor
final class TaskManagerApp: NSObject, NSApplicationDelegate, NSWindowDelegate, NSMenuItemValidation {
    private var model: TasksModel?
    private var window: TasksWindow?
    private var watcher: FolderWatcher?
    private var menus: AnyCancellable?
    /// A command that arrived before the window was there.
    private var pending: String?

    func applicationDidFinishLaunching(_ notification: Notification) {
        NSApp.setActivationPolicy(.regular)
        do {
            let store = Store(), model = try TasksModel(store: store), window = TasksWindow(model)
            (self.model, self.window) = (model, window)
            WindowState.restore(model)
            window.delegate = self
            model.window = window
            window.center()
            window.setFrameAutosaveName("CastTaskManagerWindow")
            // The Task menu has the statuses, which can be changed.
            menus = model.$db.map(\.stages).removeDuplicates().sink { [unowned self] in NSApp.mainMenu = mainMenu(target: self, stages: $0) }
            watcher = FolderWatcher(store.root) { [weak model] in model?.refresh() }
            NotificationCenter.default.addObserver(forName: .NSCalendarDayChanged, object: nil, queue: .main) { [weak model] _ in MainActor.assumeIsolated { model?.derive(); model?.objectWillChange.send() } }
            show()
            // macOS gives the keys to the first field it finds.
            DispatchQueue.main.async { [self] in
                model.leaveField()
                if let pending { run(pending) }
            }
        } catch {
            let alert = NSAlert()
            alert.messageText = L("Task Manager could not open its tasks", "Task Manager không mở được danh sách việc")
            alert.informativeText = error.localizedDescription
            alert.runModal()
            NSApp.terminate(nil)
        }
    }

    func application(_ application: NSApplication, open urls: [URL]) {
        guard let url = urls.first, url.scheme == "cast-plugin", url.host == "command" else { return }
        if model == nil { pending = url.lastPathComponent } else { run(url.lastPathComponent) }
    }

    private func run(_ command: String) {
        pending = nil
        show()
        guard let model else { return }
        switch command {
        case "new": model.beginTask()
        case "project": model.beginProject()
        case "today": model.scope = .today
        case "board", "list", "gantt":
            if model.scope == .archive || model.scope == .connect { model.scope = .all }
            model.mode = Mode(rawValue: command) ?? .board
        default: break
        }
    }

    private func show() {
        NSApp.activate(ignoringOtherApps: true)
        if window?.isMiniaturized == true { window?.deminiaturize(nil) }
        window?.makeKeyAndOrderFront(nil)
    }

    func applicationShouldHandleReopen(_ sender: NSApplication, hasVisibleWindows: Bool) -> Bool { show(); return false }
    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool { true }
    func applicationDidResignActive(_ notification: Notification) { model?.flush() }
    func applicationWillTerminate(_ notification: Notification) { model?.flush(); if let model { WindowState.save(model) } }
    func windowWillClose(_ notification: Notification) { model?.flush() }
    func applicationDidBecomeActive(_ notification: Notification) {
        guard let model else { return }
        let look = model.look
        model.reloadLook()
        if model.look != look { window?.dress(); NSApp.mainMenu = mainMenu(target: self, stages: model.db.stages) }
        model.refresh()
    }
    // The empty toolbar only places the traffic lights. In full screen it would cover the top bar.
    func windowWillEnterFullScreen(_ notification: Notification) { window?.toolbar = nil }
    func windowDidExitFullScreen(_ notification: Notification) { window?.toolbar = NSToolbar() }

    // MARK: Menu commands

    /// What was typed in a field first, then what was done to the tasks.
    private func undoManager(_ can: KeyPath<UndoManager, Bool>) -> UndoManager? {
        let typed = (window?.firstResponder as? NSText)?.undoManager
        return [typed, model?.undo].compactMap { $0 }.first { $0[keyPath: can] }
    }
    @objc func undoLast() { model?.flush(); undoManager(\.canUndo)?.undo() }
    @objc func redoLast() { undoManager(\.canRedo)?.redo() }
    @objc func newTask() { model?.beginTask() }
    @objc func newProject() { model?.beginProject() }
    @objc func find() { model?.searchCalls += 1 }
    @objc func showMode(_ item: NSMenuItem) { run(item.representedObject as? String ?? "") }
    @objc func showToday() { model?.scope = .today }
    @objc func jumpToToday() { model?.todayCalls += 1 }
    @objc func toggleSidebar() { model?.isNavHidden.toggle() }
    @objc func setStage(_ item: NSMenuItem) { if let model { model.change(Array(model.selection), ["status": item.representedObject as? String ?? model.db.openStage]) } }
    @objc func archive() { if let model { model.archive(Array(model.selection)) } }
    @objc func duplicate() { if let model, let task = model.picked { model.duplicate(task.id) } }

    func validateMenuItem(_ item: NSMenuItem) -> Bool {
        guard let model else { return false }
        switch item.action {
        case #selector(setStage), #selector(archive): return !model.selection.isEmpty
        case #selector(undoLast): return undoManager(\.canUndo) != nil
        case #selector(redoLast): return undoManager(\.canRedo) != nil
        case #selector(duplicate): return model.picked != nil
        case #selector(jumpToToday): return model.mode == .gantt
        case #selector(showMode): item.state = model.mode.rawValue == item.representedObject as? String ? .on : .off; return true
        default: return true
        }
    }
}

/// Tells when something in a folder is made, replaced or removed. Costs nothing while nothing is.
final class FolderWatcher {
    private let source: DispatchSourceFileSystemObject
    init?(_ folder: URL, _ changed: @escaping @MainActor () -> Void) {
        let file = Darwin.open(folder.path, O_EVTONLY)
        guard file >= 0 else { return nil }
        source = DispatchSource.makeFileSystemObjectSource(fileDescriptor: file, eventMask: .write, queue: .main)
        source.setEventHandler { MainActor.assumeIsolated(changed) }
        source.setCancelHandler { close(file) }
        source.resume()
    }
    deinit { source.cancel() }
}

/// What the window was showing when it was closed.
@MainActor
enum WindowState {
    private static let defaults = UserDefaults.standard
    static func save(_ model: TasksModel) {
        defaults.set(model.mode.rawValue, forKey: "mode")
        defaults.set(model.order.rawValue, forKey: "order")
        defaults.set(Double(model.ganttUnit), forKey: "ganttUnit")
        defaults.set(model.isNavHidden, forKey: "isNavHidden")
        defaults.set(Array(model.folded), forKey: "folded")
        defaults.set(Array(model.foldedStages), forKey: "foldedStages")
        defaults.set(Array(model.foldedProjects), forKey: "foldedProjects")
        var scope = ""
        if case .project(let id) = model.scope { scope = id }
        defaults.set(scope, forKey: "project")
    }
    static func restore(_ model: TasksModel) {
        model.mode = Mode(rawValue: defaults.string(forKey: "mode") ?? "") ?? .board
        model.order = Order(rawValue: defaults.string(forKey: "order") ?? "") ?? .manual
        if case let unit = defaults.double(forKey: "ganttUnit"), unit >= 4 { model.ganttUnit = unit }
        model.isNavHidden = defaults.bool(forKey: "isNavHidden")
        model.folded = Set(defaults.stringArray(forKey: "folded") ?? [])
        model.foldedStages = Set(defaults.stringArray(forKey: "foldedStages") ?? [])
        model.foldedProjects = Set(defaults.stringArray(forKey: "foldedProjects") ?? [])
        if let id = defaults.string(forKey: "project"), model.projects[id] != nil { model.scope = .project(id) }
    }
}
