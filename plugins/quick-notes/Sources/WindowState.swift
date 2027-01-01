import AppKit

/// How the window was left, in `notes-window.json` beside the library.
struct WindowState: Codable {
    var frame: [Double]?
    var navCollapsed = false, listCollapsed = false
    var mode = EditorMode.edit.rawValue
    var collapsed: [Int] = []
    var listWidth: Double?, navWidth: Double?
    /// Sections of the left column that are closed.
    var closed: [String]?

    private static func file(_ model: NotesModel) -> URL { model.folder.appendingPathComponent("notes-window.json") }

    @MainActor static func restore(_ model: NotesModel, _ window: NSWindow) {
        let state = (try? Data(contentsOf: file(model))).flatMap { try? JSONDecoder().decode(WindowState.self, from: $0) } ?? WindowState()
        model.navCollapsed = state.navCollapsed
        model.listCollapsed = state.listCollapsed
        model.collapsed = Set(state.collapsed)
        model.navWidth = state.navWidth.map { CGFloat($0) }
        let closed = state.closed ?? []
        model.notebooksOpen = !closed.contains("notebooks")
        model.statusOpen = !closed.contains("statuses")
        model.tagsOpen = !closed.contains("tags")
        model.listWidth = state.listWidth.map { CGFloat($0) }
        model.mode = EditorMode(rawValue: state.mode) ?? .edit
        if model.mode.showsPreview { model.preview.show(model.editor.text, fresh: true) }
        window.center()
        guard let parts = state.frame, parts.count == 4 else { return }
        let frame = NSRect(x: parts[0], y: parts[1], width: max(parts[2], 700), height: max(parts[3], 420))
        // The display it was on may be gone: its top bar must be within reach.
        let bar = NSRect(x: frame.minX, y: frame.maxY - 52, width: frame.width, height: 52)
        if NSScreen.screens.contains(where: { $0.visibleFrame.intersection(bar).width > 120 && $0.visibleFrame.intersection(bar).height > 20 }) {
            window.setFrame(frame, display: false)
        }
    }

    @MainActor static func save(_ model: NotesModel, _ window: NSWindow) {
        let frame = window.frame
        var state = WindowState()
        if !window.styleMask.contains(.fullScreen) { state.frame = [frame.minX, frame.minY, frame.width, frame.height] }
        state.navCollapsed = model.navCollapsed
        state.listCollapsed = model.listCollapsed
        state.mode = model.mode.rawValue
        state.collapsed = model.collapsed.sorted()
        state.navWidth = model.navWidth.map { Double($0) }
        state.closed = [(model.notebooksOpen, "notebooks"), (model.statusOpen, "statuses"), (model.tagsOpen, "tags")].filter { !$0.0 }.map(\.1)
        state.listWidth = model.listWidth.map { Double($0) }
        try? JSONEncoder().encode(state).write(to: file(model), options: .atomic)
    }
}
