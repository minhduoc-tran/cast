import AppKit

@main
struct ImageEditorMain {
    @MainActor static func main() {
        let app = NSApplication.shared
        let delegate = ImageEditorApp(model: EditorModel())
        app.delegate = delegate
        withExtendedLifetime(delegate) { app.run() }
    }
}
