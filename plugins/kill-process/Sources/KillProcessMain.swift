import AppKit

@main
struct KillProcessMain {
    @MainActor static func main() {
        let app = NSApplication.shared
        let delegate = KillProcessApp()
        app.delegate = delegate
        withExtendedLifetime(delegate) { app.run() }
    }
}
