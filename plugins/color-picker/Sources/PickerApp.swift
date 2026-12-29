import SwiftUI
import UniformTypeIdentifiers

/// Has no menu bar icon: its commands are in the menu of Cast's icon, and it quits when nothing is left to show.
@MainActor
final class PickerApp: NSObject, NSApplicationDelegate {
    private let library = Library()
    private let sampler = NSColorSampler()
    private var window: NSWindow?
    private var hud: NSPanel?
    private var hideHUD: DispatchWorkItem?
    private var sampling = false
    private var extracting = false
    private var launch: DispatchWorkItem?
    private var ready = false
    private var initialCommand = "pick"
    private let commands: [String: String] = {
        guard let url = Bundle.main.url(forResource: "CastCommands", withExtension: "plist"),
              let data = try? Data(contentsOf: url),
              let names = try? PropertyListDecoder().decode([String: String].self, from: data) else { return [:] }
        return names
    }()

    func applicationDidFinishLaunching(_ notification: Notification) {
        // Color panel included. The closing window is still visible when this is posted.
        NotificationCenter.default.addObserver(forName: NSWindow.willCloseNotification, object: nil, queue: .main) { [weak self] _ in
            DispatchQueue.main.async { self?.quitIfIdle() }
        }
        installEditingShortcuts()
        ready = true
        schedule(initialCommand)
    }

    private func installEditingShortcuts() {
        let main = NSMenu()
        let appMenu = NSMenu()
        main.addItem(withTitle: "Color Picker", action: nil, keyEquivalent: "").submenu = appMenu
        appMenu.addItem(withTitle: "Close", action: #selector(NSWindow.performClose(_:)), keyEquivalent: "w")
        appMenu.addItem(withTitle: "Quit", action: #selector(NSApplication.terminate(_:)), keyEquivalent: "q")
        let edit = NSMenu(title: "Edit")
        main.addItem(withTitle: "Edit", action: nil, keyEquivalent: "").submenu = edit
        for (title,key) in [("Undo","z"),("Cut","x"),("Copy","c"),("Paste","v"),("Select All","a")] {
            let name = title == "Select All" ? "selectAll:" : title.lowercased() + ":"
            edit.addItem(withTitle: title, action: Selector(name), keyEquivalent: key)
        }
        NSApp.mainMenu = main
    }

    func applicationShouldHandleReopen(_ sender: NSApplication, hasVisibleWindows: Bool) -> Bool {
        schedule("pick")
        return false
    }

    func application(_ application: NSApplication, open urls: [URL]) {
        guard let url = urls.first, url.scheme == "cast-plugin", url.host == "command",
              commands[url.lastPathComponent] != nil, url.path == "/" + url.lastPathComponent else { return }
        initialCommand = url.lastPathComponent
        if ready { schedule(initialCommand) }
    }

    // Run after Cast and its menu have disappeared from the screen.
    private func schedule(_ command: String) {
        launch?.cancel()
        let task = DispatchWorkItem { [weak self] in
            self?.launch = nil
            self?.run(command)
        }
        launch = task
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.18, execute: task)
    }

    private func quitIfIdle() {
        let panelOpen = NSColorPanel.sharedColorPanelExists && NSColorPanel.shared.isVisible
        let windowOpen = window.map { $0.isVisible || $0.isMiniaturized } ?? false
        guard launch == nil, !sampling, !extracting, !NSApp.isHidden, !windowOpen, !panelOpen, hud?.isVisible != true
        else { return }
        NSApp.terminate(nil)
    }

    private func run(_ command: String, color: ColorValue? = nil) {
        guard !sampling else { return }
        switch command {
        case "pick": pick()
        case "wheel": wheel(color)
        case "extract": extract()
        case "library", "convert", "favorites":
            library.reset(favorites: command == "favorites")
            present(convert: command == "convert")
        default: break
        }
    }

    private func present(convert: Bool = false) {
        let view = PaletteView(library: library, run: { [weak self] in self?.run($0, color: $1) }, convert: convert)
        let panel = window ?? NSWindow(contentRect: NSRect(x: 0, y: 0, width: 780, height: 520),
              styleMask: [.titled, .fullSizeContentView, .closable, .miniaturizable, .resizable], backing: .buffered, defer: false)
        panel.title = "Color Picker"
        // The content has its own top row, level with the traffic lights.
        panel.titleVisibility = .hidden
        panel.titlebarAppearsTransparent = true
        panel.titlebarSeparatorStyle = .none
        panel.isReleasedWhenClosed = false
        panel.contentView = NSHostingView(rootView: view)
        if window == nil { panel.center() }
        window = panel
        NSApp.activate(ignoringOtherApps: true)
        panel.makeKeyAndOrderFront(nil)
    }

    private func pick() {
        sampling = true
        let restore = window?.isVisible == true
        window?.orderOut(nil)
        hud?.orderOut(nil)
        if NSColorPanel.sharedColorPanelExists { NSColorPanel.shared.orderOut(nil) }
        NSApp.activate(ignoringOtherApps: true)
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.10) { [self] in
            sampler.show { [self] color in
                Task { @MainActor in
                    sampling = false
                    if let value = color.flatMap(ColorValue.init) {
                        library.record(value)
                        copy(value)
                    }
                    if restore { window?.makeKeyAndOrderFront(nil) }
                    else { NSApp.deactivate() }
                    quitIfIdle()
                }
            }
        }
    }

    private func wheel(_ color: ColorValue?) {
        let panel = NSColorPanel.shared
        panel.mode = .wheel
        panel.showsAlpha = true
        if let value = color ?? library.items.first?.value { panel.color = value.color }
        let button = NSButton(title: "Save & Copy Color", target: self, action: #selector(saveWheel))
        button.sizeToFit()
        panel.accessoryView = button
        NSApp.activate(ignoringOtherApps: true)
        panel.makeKeyAndOrderFront(nil)
    }

    @objc private func saveWheel() {
        let panel = NSColorPanel.shared
        guard let value = ColorValue(panel.color) else { return }
        panel.orderOut(nil)
        library.record(value)
        copy(value)
        if window?.isVisible != true { NSApp.deactivate() }
    }

    private func extract() {
        let dialog = NSOpenPanel()
        dialog.allowedContentTypes = [.image]
        dialog.prompt = "Extract Colors"
        NSApp.activate(ignoringOtherApps: true)
        extracting = true
        guard dialog.runModal() == .OK, let file = dialog.url else {
            extracting = false
            quitIfIdle()
            return
        }
        Task {
            defer {
                extracting = false
                quitIfIdle()
            }
            let values = await Task.detached(priority: .userInitiated) { ImagePalette.load(file) }.value
            guard !values.isEmpty else {
                let alert = NSAlert()
                alert.messageText = "No colors found"
                alert.informativeText = "Choose a readable image with visible pixels."
                alert.runModal()
                return
            }
            for value in values.reversed() { library.record(value) }
            present()
            library.flash("Added \(values.count) colors")
        }
    }

    private func copy(_ value: ColorValue) {
        let text = value.format(library.output)
        library.copy(text)
        let panel = hud ?? NSPanel(contentRect: .zero, styleMask: [.borderless, .nonactivatingPanel],
                                    backing: .buffered, defer: false)
        panel.level = .statusBar
        panel.isOpaque = false
        panel.backgroundColor = .clear
        panel.ignoresMouseEvents = true
        panel.hidesOnDeactivate = false
        panel.collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary]
        let content = NSHostingView(rootView:
            HStack(spacing: 12) {
                Swatch(value: value, radius: 10).frame(width: 36, height: 36)
                VStack(alignment: .leading, spacing: 3) {
                    Text(text).font(.system(size: 14, weight: .semibold, design: .monospaced))
                    Text(library.notice).font(.system(size: 11.5, weight: .medium)).foregroundStyle(.secondary)
                }
            }.padding(.horizontal, 15).padding(.vertical, 12)
                .background(.regularMaterial, in: RoundedRectangle(cornerRadius: 17, style: .continuous))
                .overlay(RoundedRectangle(cornerRadius: 17).strokeBorder(.primary.opacity(0.08))))
        panel.contentView = content
        let frame = (NSScreen.screens.first { $0.frame.contains(NSEvent.mouseLocation) } ?? NSScreen.main)?.visibleFrame ?? .zero
        let size = content.fittingSize
        panel.setFrame(NSRect(x: frame.midX-size.width/2, y: frame.minY+65, width: size.width, height: size.height), display: true)
        panel.orderFrontRegardless()
        hud = panel
        hideHUD?.cancel()
        let task = DispatchWorkItem { [weak self] in
            panel.orderOut(nil)
            self?.quitIfIdle()
        }
        hideHUD = task
        DispatchQueue.main.asyncAfter(deadline: .now()+1.8, execute: task)
    }
}

@main
struct ColorPickerMain {
    @MainActor static func main() {
        let app = NSApplication.shared
        let delegate = PickerApp()
        app.delegate = delegate
        withExtendedLifetime(delegate) { app.run() }
    }
}
