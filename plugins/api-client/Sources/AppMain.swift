import SwiftUI

@main struct APIClientMain {
    @MainActor static func main() {
        signal(SIGPIPE, SIG_IGN)
        let app = NSApplication.shared
        let delegate = ClientApp()
        app.delegate = delegate
        withExtendedLifetime(delegate) { app.run() }
    }
}

@MainActor
final class ClientApp: NSObject, NSApplicationDelegate, NSWindowDelegate {
    let workspace = Workspace()
    private var window: NSWindow?

    func applicationDidFinishLaunching(_ notification: Notification) {
        NSApp.setActivationPolicy(.regular)
        NSApp.mainMenu = menu()
        show()
    }

    func application(_ application: NSApplication, open urls: [URL]) {
        guard let url = urls.first, url.scheme == "cast-plugin", url.host == "command" else { return }
        show()
        guard window?.attachedSheet == nil else { return }
        if let kind = APIKind(rawValue: url.lastPathComponent) { workspace.active = kind }
        else if url.lastPathComponent == "project" { DispatchQueue.main.async { self.openFolder() } }
        else if url.lastPathComponent == "curl" { DispatchQueue.main.async { self.pasteCurl() } }
    }

    func applicationShouldHandleReopen(_ sender: NSApplication, hasVisibleWindows: Bool) -> Bool { show(); return false }

    private func show() {
        if window == nil {
            let new = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 1200, height: 760),
                               styleMask: [.titled, .fullSizeContentView, .closable, .resizable, .miniaturizable], backing: .buffered, defer: false)
            new.title = "API Client"
            new.titleVisibility = .hidden
            new.titlebarAppearsTransparent = true
            new.titlebarSeparatorStyle = .none
            // An empty toolbar lowers the traffic lights to the middle of the top bar.
            new.toolbar = NSToolbar()
            new.toolbarStyle = .unified
            // The tabs lie in the title bar and can be dragged themselves. Only a WindowDragArea moves the window.
            new.isMovable = false
            new.isReleasedWhenClosed = false
            new.tabbingMode = .disallowed
            new.contentView = NSHostingView(rootView: ClientView(workspace: workspace))
            new.setFrameAutosaveName("CastAPIClient")
            new.center()
            new.delegate = self
            window = new
        }
        NSApp.activate(ignoringOtherApps: true)
        window?.makeKeyAndOrderFront(nil)
    }

    // The empty toolbar only places the traffic lights. In full screen it would cover the tabs.
    func windowWillEnterFullScreen(_ notification: Notification) { window?.toolbar = nil }
    func windowDidExitFullScreen(_ notification: Notification) { window?.toolbar = NSToolbar() }

    func applicationWillTerminate(_ notification: Notification) { workspace.finish() }
    func windowShouldClose(_ sender: NSWindow) -> Bool { canQuit() }
    func applicationShouldTerminate(_ sender: NSApplication) -> NSApplication.TerminateReply {
        window?.isVisible != true || canQuit() ? .terminateNow : .terminateCancel
    }
    private func canQuit() -> Bool {
        !workspace.hasDrafts || workspace.confirm("Discard unsaved drafts?", "Only saved requests will reopen. Session secrets and history will be cleared.", "Discard and Quit")
    }
    @objc private func addTab() { if window?.attachedSheet == nil { workspace.newTab(.http) } }
    @objc private func closeTab() { if window?.attachedSheet == nil { workspace.close(workspace.current) } }
    @objc private func openFolder() { if window?.attachedSheet == nil { workspace.openSource() } }
    @objc private func manageEnv() { if window?.attachedSheet == nil { workspace.sheet = .environments } }
    @objc private func pasteCurl() { if window?.attachedSheet == nil { workspace.sheet = .curl } }
    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool { true }

    @objc private func sendRequest() { if window?.attachedSheet == nil { workspace.current.start() } }
    @objc private func saveRequest() { if window?.attachedSheet == nil { workspace.quickSave() } }
    @objc private func saveCopy() { if window?.attachedSheet == nil { workspace.beginSave(copy: true) } }
    @objc private func cancelRequest() { workspace.current.stop() }

    private func menu() -> NSMenu {
        let main = NSMenu()
        func add(_ name: String, _ items: [(String, Selector, String)]) {
            let menu = NSMenu(title: name)
            for (title, action, key) in items {
                menu.addItem(withTitle: title, action: action, keyEquivalent: key)
            }
            main.addItem(withTitle: name, action: nil, keyEquivalent: "").submenu = menu
        }
        add("API Client", [("Hide API Client", #selector(NSApplication.hide(_:)), "h"),
                           ("Quit API Client", #selector(NSApplication.terminate(_:)), "q")])
        add("Request", [("Send", #selector(sendRequest), "\r"), ("Cancel", #selector(cancelRequest), "."),
                        ("Save Request", #selector(saveRequest), "s"), ("Save As…", #selector(saveCopy), "S"),
                        ("New Tab", #selector(addTab), "t"),
                        ("Close Tab", #selector(closeTab), "w"), ("Open Source Folder…", #selector(openFolder), "o"),
                        ("Environments…", #selector(manageEnv), "E"), ("Paste cURL…", #selector(pasteCurl), "I")])
        add("Edit", [("Undo", Selector(("undo:")), "z"), ("Redo", Selector(("redo:")), "Z"),
                     ("Cut", #selector(NSText.cut(_:)), "x"), ("Copy", #selector(NSText.copy(_:)), "c"),
                     ("Paste", #selector(NSText.paste(_:)), "v"), ("Select All", #selector(NSText.selectAll(_:)), "a")])
        let find = main.item(withTitle: "Edit")?.submenu?.addItem(withTitle: "Find…", action: #selector(NSTextView.performFindPanelAction(_:)), keyEquivalent: "f")
        find?.tag = Int(NSFindPanelAction.showFindPanel.rawValue)
        add("Window", [("Minimize", #selector(NSWindow.performMiniaturize(_:)), "m")])
        return main
    }
}
