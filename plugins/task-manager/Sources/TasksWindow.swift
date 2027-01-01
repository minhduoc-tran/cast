import SwiftUI

@MainActor
final class TasksWindow: NSWindow {
    private unowned let model: TasksModel

    init(_ model: TasksModel) {
        self.model = model
        super.init(contentRect: NSRect(x: 0, y: 0, width: 1240, height: 780),
                   styleMask: [.titled, .fullSizeContentView, .closable, .resizable, .miniaturizable], backing: .buffered, defer: false)
        title = "Task Manager"
        titleVisibility = .hidden
        titlebarAppearsTransparent = true
        titlebarSeparatorStyle = .none
        // An empty toolbar lowers the traffic lights to the middle of the 52pt top bar.
        toolbar = NSToolbar()
        toolbarStyle = .unified
        // Only the empty parts of the top bar move the window (see `WindowDragArea`).
        isMovable = false
        isReleasedWhenClosed = false
        tabbingMode = .disallowed
        minSize = NSSize(width: 900, height: 480)
        acceptsMouseMovedEvents = true
        let root = NSHostingView(rootView: RootView().environmentObject(model))
        root.sizingOptions = []
        contentView = root
        dress()
    }

    func dress() {
        appearance = NSAppearance(named: model.look.isDark ? .darkAqua : .aqua)
        backgroundColor = model.look.panel
    }

    override func sendEvent(_ event: NSEvent) {
        super.sendEvent(event)
        if [.mouseMoved, .leftMouseDown, .leftMouseUp, .mouseEntered, .mouseExited, .cursorUpdate].contains(event.type) { Pointer.shared.apply() }
    }

    /// Reached when no field or text has the keys.
    override func keyDown(with event: NSEvent) {
        let modifiers = event.modifierFlags.intersection([.command, .option, .control])
        guard modifiers.isEmpty, model.scope != .archive, model.scope != .connect else { return super.keyDown(with: event) }
        switch event.keyCode {
        case 126: model.step(0, -1)
        case 125: model.step(0, 1)
        case 123: model.step(-1, 0)
        case 124: model.step(1, 0)
        case 49: if !model.selection.isEmpty { model.toggleDone(Array(model.selection)) }
        case 36, 76: if model.picked != nil { model.titleCalls += 1 }
        case 53: if model.draft != nil { model.draft = nil } else { model.selection = [] }
        default: super.keyDown(with: event)
        }
    }
}
