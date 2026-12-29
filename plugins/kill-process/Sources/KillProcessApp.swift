import SwiftUI

/// Borderless windows refuse the keyboard by default.
final class KeyPanel: NSPanel {
    override var canBecomeKey: Bool { true }
}

/// Shows one panel. Quits when the panel closes or loses the keyboard: nothing stays running.
@MainActor
final class KillProcessApp: NSObject, NSApplicationDelegate, NSWindowDelegate {
    let model = ProcessModel()
    private(set) var panel: NSPanel?
    private var refreshing: Task<Void, Never>?

    func applicationDidFinishLaunching(_ notification: Notification) {
        installEditingShortcuts()
        NSEvent.addLocalMonitorForEvents(matching: .keyDown) { [weak self] event in
            self?.handle(event) == true ? nil : event
        }
        present()
    }

    func applicationShouldHandleReopen(_ sender: NSApplication, hasVisibleWindows: Bool) -> Bool {
        present()
        return false
    }

    func application(_ application: NSApplication, open urls: [URL]) {
        guard let url = urls.first, url.scheme == "cast-plugin", url.host == "command",
              let key = SortKey(rawValue: String(url.path.dropFirst())) else { return }
        model.sort(by: key)
    }

    private func present() {
        let panel = panel ?? KeyPanel(contentRect: NSRect(x: 0, y: 0, width: 680, height: 480),
                                      styleMask: [.borderless], backing: .buffered, defer: false)
        if self.panel == nil {
            panel.isOpaque = false
            panel.backgroundColor = .clear
            panel.hasShadow = true
            panel.level = .floating
            panel.isMovableByWindowBackground = true
            panel.collectionBehavior = [.moveToActiveSpace, .fullScreenAuxiliary]
            panel.contentView = NSHostingView(rootView: ProcessListView(model: model) { NSApp.terminate(nil) })
            // The screen the user is on, a little above its middle, like Cast.
            let screen = NSScreen.screens.first { $0.frame.contains(NSEvent.mouseLocation) } ?? NSScreen.main
            if let area = screen?.visibleFrame {
                panel.setFrameOrigin(NSPoint(x: area.midX - 340, y: area.minY + (area.height - 480) * 0.62))
            }
            self.panel = panel
            refreshing = Task { [model] in
                while !Task.isCancelled {
                    await model.refresh()
                    try? await Task.sleep(nanoseconds: 2_000_000_000)
                }
            }
        }
        NSApp.activate(ignoringOtherApps: true)
        panel.makeKeyAndOrderFront(nil)
        // Only now: activation itself may pass the keyboard around.
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.4) { panel.delegate = self }
    }

    func windowDidResignKey(_ notification: Notification) {
        guard !model.ending.isEmpty else { return NSApp.terminate(nil) }
        // An app asked to quit may have come forward to save its work: report how that went, then go.
        Task {
            while !model.ending.isEmpty { try? await Task.sleep(nanoseconds: 100_000_000) }
            try? await Task.sleep(nanoseconds: 1_500_000_000)
            if panel?.isKeyWindow != true { NSApp.terminate(nil) }
        }
    }

    /// Whether `event` was one of the list's keys.
    private func handle(_ event: NSEvent) -> Bool {
        // Return, arrows and Esc belong to an input method while it composes a word.
        if let editor = panel?.firstResponder as? NSTextView, editor.hasMarkedText() { return false }
        let command = event.modifierFlags.contains(.command)
        switch event.keyCode {
        case 125: model.move(command ? model.rows.count : 1)
        case 126: model.move(command ? -model.rows.count : -1)
        case 36, 76: if !event.isARepeat { model.pressEnd(force: command) }
        case 48: model.sort(by: model.sort == .cpu ? .memory : .cpu)
        case 53: if model.query.isEmpty { NSApp.terminate(nil) } else { model.query = "" }
        default: return false
        }
        return true
    }

    private func installEditingShortcuts() {
        let main = NSMenu()
        let app = NSMenu()
        main.addItem(withTitle: "Kill Process", action: nil, keyEquivalent: "").submenu = app
        app.addItem(withTitle: "Close", action: #selector(NSApplication.terminate(_:)), keyEquivalent: "w")
        app.addItem(withTitle: "Quit", action: #selector(NSApplication.terminate(_:)), keyEquivalent: "q")
        let edit = NSMenu(title: "Edit")
        main.addItem(withTitle: "Edit", action: nil, keyEquivalent: "").submenu = edit
        for (title, action, key) in [("Undo", "undo:", "z"), ("Cut", "cut:", "x"), ("Copy", "copy:", "c"),
                                     ("Paste", "paste:", "v"), ("Select All", "selectAll:", "a")] {
            edit.addItem(withTitle: title, action: Selector(action), keyEquivalent: key)
        }
        NSApp.mainMenu = main
    }
}
