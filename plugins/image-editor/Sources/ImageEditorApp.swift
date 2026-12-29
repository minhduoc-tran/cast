import SwiftUI
import UniformTypeIdentifiers

/// One window. While it is open the app is in the Dock and in ⌘Tab; closing it quits.
@MainActor
final class ImageEditorApp: NSObject, NSApplicationDelegate, NSWindowDelegate {
    let model: EditorModel
    private(set) var window: NSWindow?
    let options = SaveOptions()
    private var capturing = false
    /// What Cast or Finder asked for before the app was ready.
    private var waiting: [URL] = []
    private var ready = false

    init(model: EditorModel) { self.model = model }

    func applicationDidFinishLaunching(_ notification: Notification) {
        NSApp.mainMenu = EditorMenu.make()
        NSEvent.addLocalMonitorForEvents(matching: .keyDown) { [weak self] event in
            self?.handle(event) == true ? nil : event
        }
        ready = true
        if waiting.isEmpty { present() } else { handle(waiting) }
    }

    func applicationShouldHandleReopen(_ sender: NSApplication, hasVisibleWindows: Bool) -> Bool {
        if !capturing { present() }
        return false
    }

    func application(_ application: NSApplication, open urls: [URL]) {
        if ready { handle(urls) } else { waiting = urls }
    }

    private func handle(_ urls: [URL]) {
        guard let url = urls.first, !capturing else { return }
        if url.isFileURL {
            present()
            return load(url)
        }
        guard url.scheme == "cast-plugin", url.host == "command" else { return present() }
        switch url.lastPathComponent {
        // Not `present` first: the window would be in the shot.
        case "capture": capture()
        case "clipboard": present(); paste()
        case "latest": present(); openLatest()
        case "open": present(); open()
        default: present()
        }
    }

    func present() {
        if window == nil {
            let new = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 1200, height: 780),
                               styleMask: [.titled, .fullSizeContentView, .closable, .miniaturizable, .resizable], backing: .buffered, defer: false)
            new.title = "Image Editor"
            new.titleVisibility = .hidden
            new.titlebarAppearsTransparent = true
            new.titlebarSeparatorStyle = .none
            // An empty toolbar lowers the traffic lights to the middle of the top bar.
            new.toolbar = NSToolbar()
            new.toolbarStyle = .unified
            new.isReleasedWhenClosed = false
            new.collectionBehavior = [.fullScreenPrimary]
            new.tabbingMode = .disallowed
            new.contentView = NSHostingView(rootView: EditorView(model: model, actions: EditorActions(
                open: { [weak self] in self?.open() }, paste: { [weak self] in self?.paste() },
                latest: { [weak self] in self?.openLatest() }, capture: { [weak self] in self?.capture() },
                copy: { [weak self] in self?.copyResult() }, save: { [weak self] in self?.save() },
                pickBackdrop: { [weak self] in self?.pickBackdrop() }, drop: { [weak self] in self?.load($0) })))
            new.center()
            new.delegate = self
            window = new
        }
        NSApp.setActivationPolicy(.regular)
        NSApp.activate(ignoringOtherApps: true)
        window?.makeKeyAndOrderFront(nil)
    }

    // MARK: Full screen

    // The empty toolbar only places the traffic lights. In full screen it would cover the tools.
    func windowWillEnterFullScreen(_ notification: Notification) { window?.toolbar = nil }
    func windowDidExitFullScreen(_ notification: Notification) { window?.toolbar = NSToolbar() }

    // MARK: Closing

    func windowShouldClose(_ sender: NSWindow) -> Bool { mayDiscard() }

    func windowWillClose(_ notification: Notification) {
        DispatchQueue.main.async { NSApp.terminate(nil) }
    }

    func applicationShouldTerminate(_ sender: NSApplication) -> NSApplication.TerminateReply { mayDiscard() ? .terminateNow : .terminateCancel }

    private func mayDiscard() -> Bool {
        model.finish()
        guard model.hasUnkeptWork else { return true }
        let alert = NSAlert()
        if !model.hasUnkeptChanges {
            alert.messageText = "Close without saving the earlier picture?"
            alert.informativeText = "A picture you edited before this one was not copied or saved. ⌘Z returns to it."
            alert.addButton(withTitle: "Cancel")
            alert.addButton(withTitle: "Close").hasDestructiveAction = true
            guard alert.runModal() == .alertSecondButtonReturn else { return false }
            model.discard()
            return true
        }
        alert.messageText = "Close without saving?"
        alert.informativeText = "Your changes were not copied or saved."
        alert.addButton(withTitle: "Save…")
        alert.addButton(withTitle: "Cancel")
        alert.addButton(withTitle: "Don't Save").hasDestructiveAction = true
        switch alert.runModal() {
        case .alertFirstButtonReturn: save()
        case .alertThirdButtonReturn:
            model.discard()
            return true
        default: break
        }
        return false
    }

    // MARK: Opening

    func open() { choose("Open") { [weak self] in self?.load($0) } }

    func pickBackdrop() {
        choose("Use as Background") { [weak self] file in
            guard let picture = Picture.read(file) else { return self?.fail("This image can't be read.") ?? () }
            self?.model.edit { $0.setBackdrop(.image(picture.image)) }
        }
    }

    private func choose(_ prompt: String, then use: @escaping (URL) -> Void) {
        guard let window, window.attachedSheet == nil else { return }
        let panel = NSOpenPanel()
        panel.allowedContentTypes = [.image]
        panel.prompt = prompt
        panel.beginSheetModal(for: window) { if $0 == .OK, let file = panel.url { use(file) } }
    }

    func load(_ file: URL) {
        guard let picture = Picture.read(file) else { return fail("“\(file.lastPathComponent)” is not an image that can be read.") }
        model.load(picture)
    }

    func paste() {
        guard let picture = ImageSources.clipboard() else {
            return fail("The clipboard has no image.", "Press ⌃⇧⌘4 to copy an area of the screen, then ⌘V here.")
        }
        model.load(picture)
    }

    func openLatest() {
        do {
            if let file = try ImageSources.latestScreenshot() { load(file) }
            else { fail("No screenshot found.", "Looked in \(ImageSources.screenshotFolder.path).") }
        } catch {
            fail("The screenshot folder can't be read.", "Allow Image Editor in System Settings → Privacy & Security → Files & Folders.")
        }
    }

    func capture() {
        guard !capturing else { return }
        guard CGPreflightScreenCaptureAccess() || CGRequestScreenCaptureAccess() else {
            present()
            return fail("macOS has to allow this first.", "Turn on Image Editor in System Settings → Privacy & Security → Screen Recording, then open it again. "
                        + "Without that, press ⌃⇧⌘4 to copy an area, then ⌘V here.")
        }
        capturing = true
        window?.orderOut(nil)
        Task {
            // Let this window and Cast's leave the screen.
            try? await Task.sleep(nanoseconds: 300_000_000)
            let picture = await ImageSources.capture()
            capturing = false
            if picture == nil && window == nil { return NSApp.terminate(nil) }
            present()
            if let picture { model.load(picture) }
        }
    }

    // MARK: Results

    func copyResult() {
        model.finish()
        guard let state = model.state else { return }
        guard let image = Renderer.export(state), let data = ImageOutput.encode(image, as: .png, dpi: state.picture.dpi) else {
            return fail("The result can't be copied.")
        }
        NSPasteboard.general.clearContents()
        NSPasteboard.general.setData(data, forType: .png)
        model.markKept(state)
        model.say("Copied")
    }

    func save() {
        model.finish()
        guard let state = model.state, let window, window.attachedSheet == nil else { return }
        let panel = NSSavePanel(), options = options, name = state.picture.name
        panel.directoryURL = state.picture.folder
        var suggested = ""
        let update = { [weak panel] in
            guard let panel else { return }
            let typed = panel.nameFieldStringValue
            panel.allowedContentTypes = [options.type]
            let next = ImageOutput.freeName(for: name, type: options.type, in: panel.directoryURL)
            // A name the user typed stays; only its ending follows the format.
            let own = !suggested.isEmpty && (typed as NSString).deletingPathExtension != (suggested as NSString).deletingPathExtension
            panel.nameFieldStringValue = own ? (typed as NSString).deletingPathExtension + "." + (next as NSString).pathExtension : next
            suggested = next
        }
        update()
        let accessory = NSHostingView(rootView: SaveOptionsView(options: options, size: Scene(state).canvas, changed: update))
        accessory.setFrameSize(accessory.fittingSize)
        panel.accessoryView = accessory
        panel.beginSheetModal(for: window) { [weak self] answer in
            guard let self, answer == .OK, let file = panel.url else { return }
            guard let image = Renderer.export(state, scale: options.half ? 0.5 : 1),
                  let data = ImageOutput.encode(image, as: options.type, quality: options.quality, dpi: state.picture.dpi / (options.half ? 2 : 1))
            else { return fail("The result can't be saved.") }
            do {
                try data.write(to: file, options: .atomic)
                model.markKept(state)
                model.say("Saved")
            } catch { fail("The result can't be saved.", error.localizedDescription) }
        }
    }

    private func fail(_ title: String, _ detail: String = "") {
        let alert = NSAlert()
        alert.messageText = title
        alert.informativeText = detail
        if let window, window.isVisible { alert.beginSheetModal(for: window) } else { alert.runModal() }
    }
}
