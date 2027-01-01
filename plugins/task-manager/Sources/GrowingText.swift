import SwiftUI

/// Text of any length, as tall as it is. What is typed is told to `changed`; the text from outside is taken only while it is not being typed in.
struct GrowingText: NSViewRepresentable {
    let text: String, placeholder: String
    let look: Look
    let changed: (String) -> Void

    final class TextView: NSTextView {
        var hint = NSAttributedString()
        override func draw(_ rect: NSRect) {
            super.draw(rect)
            if string.isEmpty { hint.draw(at: NSPoint(x: 5, y: 0)) }
        }
        override func cancelOperation(_ sender: Any?) { window?.makeFirstResponder(nil) }
        override func didChangeText() { super.didChangeText(); needsDisplay = true }
    }
    final class Coordinator: NSObject, NSTextViewDelegate {
        var parent: GrowingText
        init(_ parent: GrowingText) { self.parent = parent }
        func textDidChange(_ note: Notification) {
            guard let view = note.object as? NSTextView else { return }
            view.invalidateIntrinsicContentSize()
            parent.changed(view.string)
        }
    }
    func makeCoordinator() -> Coordinator { Coordinator(self) }
    func makeNSView(context: Context) -> TextView {
        let view = TextView()
        view.delegate = context.coordinator
        view.drawsBackground = false
        view.isRichText = false
        view.allowsUndo = true
        view.isAutomaticQuoteSubstitutionEnabled = false
        view.isAutomaticDashSubstitutionEnabled = false
        view.isVerticallyResizable = false
        view.textContainer?.widthTracksTextView = true
        view.textContainerInset = .zero
        view.string = text
        return view
    }
    func updateNSView(_ view: TextView, context: Context) {
        context.coordinator.parent = self
        let style = NSMutableParagraphStyle(), font = NSFont.systemFont(ofSize: 13)
        style.lineSpacing = 3
        view.font = font
        view.textColor = look.text
        view.insertionPointColor = look.accent
        view.defaultParagraphStyle = style
        view.typingAttributes = [.font: font, .foregroundColor: look.text, .paragraphStyle: style]
        view.hint = NSAttributedString(string: placeholder, attributes: [.font: font, .foregroundColor: look.faint])
        if view.window?.firstResponder !== view, view.string != text { view.string = text }
        view.textStorage?.addAttribute(.paragraphStyle, value: style, range: NSRange(location: 0, length: view.string.utf16.count))
    }
    func sizeThatFits(_ proposal: ProposedViewSize, nsView view: TextView, context: Context) -> CGSize? {
        guard let width = proposal.width, width.isFinite, width > 0, let layout = view.layoutManager, let container = view.textContainer else { return nil }
        container.size = NSSize(width: width, height: .greatestFiniteMagnitude)
        layout.ensureLayout(for: container)
        return CGSize(width: width, height: max(ceil(layout.usedRect(for: container).height), 18))
    }
}
