import SwiftUI

/// Plain text only. Smart substitutions would silently corrupt JSON and URLs.
struct CodeView: NSViewRepresentable {
    @Binding var text: String
    var placeholder = ""
    var readOnly = false
    var followTail = false

    /// Shows a hint while it is empty, exactly where the text will be.
    private final class Editor: NSTextView {
        var placeholder = ""
        override func draw(_ rect: NSRect) {
            super.draw(rect)
            guard string.isEmpty, !hasMarkedText(), let font else { return }
            let at = NSPoint(x: textContainerOrigin.x + (textContainer?.lineFragmentPadding ?? 0), y: textContainerOrigin.y)
            placeholder.draw(at: at, withAttributes: [.font: font, .foregroundColor: NSColor.tertiaryLabelColor, .paragraphStyle: defaultParagraphStyle ?? .default])
        }
        override func didChangeText() {
            super.didChangeText()
            needsDisplay = true
        }
    }

    class Coordinator: NSObject, NSTextViewDelegate {
        var binding: Binding<String>
        init(_ binding: Binding<String>) { self.binding = binding }
        func textDidChange(_ notification: Notification) {
            guard let editor = notification.object as? NSTextView else { return }
            binding.wrappedValue = editor.string
            if !editor.hasMarkedText() { CodeView.highlight(editor) }
        }
    }

    func makeCoordinator() -> Coordinator { Coordinator($text) }

    func makeNSView(context: Context) -> NSScrollView {
        let scroll = NSScrollView()
        let editor = Editor(frame: .zero)
        editor.autoresizingMask = .width
        editor.isVerticallyResizable = true
        editor.maxSize = NSSize(width: CGFloat.greatestFiniteMagnitude, height: .greatestFiniteMagnitude)
        editor.placeholder = placeholder
        scroll.documentView = editor
        scroll.hasVerticalScroller = true
        scroll.autohidesScrollers = true
        scroll.drawsBackground = false
        editor.drawsBackground = false
        editor.isRichText = false
        editor.usesFindBar = true
        editor.isEditable = !readOnly
        editor.isSelectable = true
        editor.allowsUndo = !readOnly
        editor.isAutomaticQuoteSubstitutionEnabled = false
        editor.isAutomaticDashSubstitutionEnabled = false
        editor.isAutomaticTextReplacementEnabled = false
        editor.isAutomaticSpellingCorrectionEnabled = false
        editor.isContinuousSpellCheckingEnabled = false
        editor.textContainerInset = NSSize(width: Gap.edge - 5, height: 9)
        editor.textColor = .labelColor
        editor.font = .monospacedSystemFont(ofSize: 12.5, weight: .regular)
        let style = NSMutableParagraphStyle()
        style.lineSpacing = 3
        editor.defaultParagraphStyle = style
        editor.typingAttributes = [.font: editor.font!, .paragraphStyle: style, .foregroundColor: NSColor.labelColor]
        editor.delegate = context.coordinator
        return scroll
    }

    func updateNSView(_ scroll: NSScrollView, context: Context) {
        guard let editor = scroll.documentView as? NSTextView else { return }
        context.coordinator.binding = $text
        if editor.isEditable == readOnly {
            editor.isEditable = !readOnly
            editor.allowsUndo = !readOnly
        }
        (editor as? Editor)?.placeholder = placeholder
        guard editor.string != text else { return }
        editor.string = text
        if let style = editor.defaultParagraphStyle, let storage = editor.textStorage {
            storage.addAttribute(.paragraphStyle, value: style, range: NSRange(location: 0, length: storage.length))
        }
        editor.needsDisplay = true
        Self.highlight(editor)
        editor.scrollRangeToVisible(NSRange(location: followTail ? editor.string.utf16.count : 0, length: 0))
    }
    // Temporary layout attributes never enter undo, the clipboard or the request.
    private static let tokens = try! NSRegularExpression(pattern: #""(?:[^"\\]|\\.)*"(\s*:)?|\b(true|false|null)\b|-?\b\d+(?:\.\d+)?(?:[eE][+-]?\d+)?"#)

    private static func highlight(_ editor: NSTextView) {
        guard let layout = editor.layoutManager else { return }
        let text = editor.string
        let range = NSRange(location: 0, length: text.utf16.count)
        layout.removeTemporaryAttribute(.foregroundColor, forCharacterRange: range)
        guard range.length <= 80_000, let first = text.first(where: { !$0.isWhitespace }),
              first == "{" || first == "[" else { return }
        let source = text as NSString
        tokens.enumerateMatches(in: text, range: range) { match, _, _ in
            guard let match else { return }
            var span = match.range
            let color: NSColor
            if match.range(at: 1).location != NSNotFound {
                span.length -= match.range(at: 1).length
                color = .labelColor
            } else if source.character(at: span.location) == 34 {
                color = .apiGreen
            } else { color = .apiBlue }
            layout.addTemporaryAttribute(.foregroundColor, value: color, forCharacterRange: span)
        }
    }
}
