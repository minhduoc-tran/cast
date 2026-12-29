import AppKit

/// The system color panel.
@MainActor
final class InkPanel: NSObject {
    static let shared = InkPanel()
    private var changed: (Ink) -> Void = { _ in }

    func show(_ ink: Ink, changed: @escaping (Ink) -> Void) {
        self.changed = changed
        let panel = NSColorPanel.shared
        panel.setTarget(nil)
        panel.showsAlpha = false
        panel.color = NSColor(cgColor: ink.cgColor)!
        panel.setTarget(self)
        panel.setAction(#selector(pick))
        panel.orderFront(nil)
    }

    @objc private func pick(_ panel: NSColorPanel) { Ink(panel.color.cgColor).map(changed) }
}
