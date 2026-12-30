import AppKit

@main
struct NotchMain {
    @MainActor static func main() {
        let app = NSApplication.shared
        let delegate = NotchApp()
        app.delegate = delegate
        withExtendedLifetime(delegate) { app.run() }
    }
}

@MainActor
final class NotchApp: NSObject, NSApplicationDelegate {
    private var controller: PanelController?
    private var power: PowerMonitor?
    private var pendingPage: Page?
    private var quit = false

    func applicationDidFinishLaunching(_ notification: Notification) {
        if quit { NSApp.terminate(nil); return }
        NSWorkspace.shared.notificationCenter.addObserver(self, selector: #selector(wake),
            name: NSWorkspace.didWakeNotification, object: nil)
        place()
        power = PowerMonitor { [weak self] in self?.controller?.model.power($0) }
    }

    func applicationDidChangeScreenParameters(_ notification: Notification) { place() }

    private func place() {
        let screens = NSScreen.screens
        guard let screen = screens.first(where: { $0.safeAreaInsets.top > 0 }) ?? screens.first else { return }
        if let controller { controller.move(to: Placement(screen)) }
        else {
            let new = PanelController(placement: Placement(screen))
            controller = new
            new.show(pendingPage)
        }
    }

    @objc private func wake() {
        place()
        controller?.model.refresh()
        controller?.model.power(Battery.read())
    }

    func applicationShouldHandleReopen(_ sender: NSApplication, hasVisibleWindows: Bool) -> Bool {
        controller?.show()
        return false
    }

    func application(_ application: NSApplication, open urls: [URL]) {
        guard let url = urls.first, url.scheme == "cast-plugin", url.host == "command" else { return }
        if url.path == "/quit" {
            quit = true
            if application.isRunning { application.terminate(nil) }
        } else if let page = Page(rawValue: String(url.path.dropFirst())) {
            pendingPage = page
            controller?.show(page)
        }
    }
}
