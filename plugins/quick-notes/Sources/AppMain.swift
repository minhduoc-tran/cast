import SwiftUI

@main struct QuickNotesMain {
    @MainActor static func main() {
        let app = NSApplication.shared, delegate = NotesApp()
        app.delegate = delegate
        withExtendedLifetime(delegate) { app.run() }
    }
}

@MainActor
final class NotesApp: NSObject, NSApplicationDelegate, NSWindowDelegate, NSMenuItemValidation {
    private var model: NotesModel?
    private var window: NotesPanel?
    /// A command that arrived before the window was there.
    private var pending: String?

    func applicationDidFinishLaunching(_ notification: Notification) {
        NSApp.setActivationPolicy(.regular)
        do {
            let model = try NotesModel()
            let window = NotesPanel(model)
            (self.model, self.window) = (model, window)
            model.window = window
            window.delegate = self
            NSApp.mainMenu = mainMenu(model.strings, target: self)
            WindowState.restore(model, window)
            show()
            if model.open?.isBlank == true { model.focusTitle() } else { model.focusEditor() }
            if let pending { run(pending) }
        } catch {
            let alert = NSAlert()
            alert.messageText = Locale.preferredLanguages.first?.hasPrefix("vi") == true ? Strings.vietnamese.openFailed : Strings.english.openFailed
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
        if command == "new", window?.attachedSheet == nil { model?.newNote() }
    }

    private func show() {
        NSApp.activate(ignoringOtherApps: true)
        if window?.isMiniaturized == true { window?.deminiaturize(nil) }
        window?.makeKeyAndOrderFront(nil)
    }

    func applicationShouldHandleReopen(_ sender: NSApplication, hasVisibleWindows: Bool) -> Bool { show(); return false }
    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool { true }
    func applicationDidResignActive(_ notification: Notification) { model?.flush() }
    func applicationWillTerminate(_ notification: Notification) { keep() }
    func windowWillClose(_ notification: Notification) { keep() }

    // The empty toolbar only places the traffic lights. In full screen it would cover the top bar.
    func windowWillEnterFullScreen(_ notification: Notification) { window?.toolbar = nil }
    func windowDidExitFullScreen(_ notification: Notification) { window?.toolbar = NSToolbar() }

    /// Nothing typed in the last moment is lost, and a note left blank is dropped.
    private func keep() {
        guard let model, let window else { return }
        model.dropIfBlank()
        WindowState.save(model, window)
    }

    /// Esc in the list: Notes goes away and Cast's bar, which it was opened from, comes back.
    func backToCast() {
        let cast = NSRunningApplication.runningApplications(withBundleIdentifier: "io.github.minhduoc-tran.cast").first?.bundleURL
        if let cast { NSWorkspace.shared.openApplication(at: cast, configuration: NSWorkspace.OpenConfiguration()) }
        window?.close()
    }

    // MARK: Menu commands

    private func act(_ work: (NotesModel) -> Void) { if let model, window?.attachedSheet == nil { work(model) } }
    /// A picture pasted while the title is being typed goes into the text.
    @objc func pasteAnything() {
        if let model, model.anchors.has(.title), model.isEditable, model.mode.showsText, NoteImages.isPicture(.general) {
            _ = window?.makeFirstResponder(model.editor.view)
        }
        NSApp.sendAction(#selector(NSText.paste(_:)), to: nil, from: nil)
    }
    @objc func newNote() { act { $0.newNote() } }
    @objc func newNotebook() { act { $0.begin(.newNotebook(nil)) } }
    @objc func deleteNote() { act { $0.deleteOpen() } }
    @objc func togglePin() { act { $0.togglePin() } }
    @objc func moveToNotebook() { act { $0.chooseNotebook() } }
    @objc func changeStatus() { act { $0.chooseStatus() } }
    @objc func addTags() { act { $0.popup = .tags } }
    @objc func toggleSidebar() { act { $0.toggleNav() } }
    @objc func toggleList() { act { $0.toggleList() } }
    @objc func cycleMode() { act { $0.setMode($0.mode.next) } }
    @objc func goBack() { act { $0.stepHistory(back: true) } }
    @objc func goForward() { act { $0.stepHistory(back: false) } }
    @objc func find() { act { $0.find.open() } }
    @objc func findAndReplace() { act { $0.find.toggleReplace() } }
    @objc func findNext() { act { $0.find.step() } }
    @objc func findPrevious() { act { $0.find.step(back: true) } }
    @objc func searchNotes() { act { $0.focusSearch() } }
    /// The preview's under the pointer, when that is what is pointed at; else the editor's.
    @objc func copyBlock() {
        act { model in
            let tools = model.preview.view.tools
            if model.mode == .edit || model.mode == .split && tools.isHidden { model.editor.view.copyBlock() } else if !tools.copySource() { NSSound.beep() }
        }
    }
    @objc func format(_ item: NSMenuItem) {
        guard let command = (item.representedObject as? String).flatMap(FormatCommand.init) else { return }
        act { $0.editor.format(command) }
    }
    @objc func linesUp() { act { $0.editor.key("moveLines") } }
    @objc func linesDown() { act { $0.editor.key("moveLines", ["down": true]) } }
    @objc func duplicateLines() { act { $0.editor.key("duplicate") } }
    @objc func comment() { act { $0.editor.key("comment") } }
    @objc func task() { act { $0.editor.key("task") } }

    private static let editing: Set<Selector> = [
        #selector(format(_:)), #selector(linesUp),
        #selector(linesDown), #selector(duplicateLines), #selector(comment), #selector(task),
    ]
    /// A key whose item is off goes on to the text: ⌘⌫ deletes a line there, and a note in the list.
    func validateMenuItem(_ item: NSMenuItem) -> Bool {
        guard let model, let action = item.action, window?.attachedSheet == nil else { return false }
        if Self.editing.contains(action) { return model.editor.hasKeys && model.isEditable }
        switch action {
        case #selector(deleteNote): return model.openID != nil && model.listHasKeys
        case #selector(togglePin), #selector(moveToNotebook), #selector(changeStatus), #selector(addTags): return model.isEditable
        case #selector(findNext), #selector(findPrevious): return model.find.isOpen
        default: return true
        }
    }
}
