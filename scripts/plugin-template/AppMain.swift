import AppKit

@main struct Main {
    @MainActor static func main() {
        let app = NSApplication.shared
        let delegate = Plugin()
        app.delegate = delegate
        withExtendedLifetime(delegate) { app.run() }
    }
}

@MainActor
final class Plugin: NSObject, NSApplicationDelegate {
    private var command = "hello"

    func application(_ application: NSApplication, open urls: [URL]) {
        guard let url = urls.first, url.scheme == "cast-plugin", url.host == "command",
              url.path == "/hello" else { return }
        command = url.lastPathComponent
    }

    func applicationDidFinishLaunching(_ notification: Notification) {
        let alert = NSAlert()
        alert.messageText = Bundle.main.object(forInfoDictionaryKey: "CFBundleName") as? String ?? "Cast"
        alert.informativeText = "Received the \(command) command."
        NSApp.activate(ignoringOtherApps: true)
        alert.runModal()
        NSApp.terminate(nil)
    }
}
