import AppKit

/// Typing on the picture, in a text view laid exactly over the text it becomes.
extension CanvasView: NSTextViewDelegate {
    /// How far outside the text its frame is drawn.
    static let typingFrame: CGFloat = 7

    /// The frame around a text being typed is there to drag it.
    func onTypingGrip(_ point: CGPoint) -> Bool {
        guard let field else { return false }
        return field.bounds.insetBy(dx: -Self.typingFrame - 6, dy: -Self.typingFrame - 6).contains(field.convert(point, from: self))
    }

    func startTyping(_ annotation: Annotation) {
        let view = NSTextView(frame: NSRect(x: 0, y: 0, width: 10, height: 10))
        view.delegate = self
        view.drawsBackground = false
        view.isRichText = false
        view.allowsUndo = true
        view.isAutomaticQuoteSubstitutionEnabled = false
        view.isAutomaticDashSubstitutionEnabled = false
        view.isAutomaticSpellingCorrectionEnabled = false
        view.isContinuousSpellCheckingEnabled = false
        view.textContainerInset = .zero
        view.textContainer?.lineFragmentPadding = 0
        view.textContainer?.widthTracksTextView = false
        view.textContainer?.size = NSSize(width: 1e6, height: 1e6)
        view.string = annotation.text
        view.wantsLayer = true
        view.layer?.masksToBounds = false
        typing = annotation
        field = view
        addSubview(view)
        syncField()
        window?.makeFirstResponder(view)
        view.selectAll(nil)
        needsDisplay = true
    }

    /// Puts what was typed on the picture. An emptied text is removed.
    func commitTyping() {
        guard var text = typing, let view = field else { return }
        view.unmarkText()
        text.text = view.string
        typing = nil
        field = nil
        if window?.firstResponder === view { window?.makeFirstResponder(self) }
        view.removeFromSuperview()
        let empty = text.text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
        model.edit { state in
            let place = state.annotations.firstIndex { $0.id == text.id }
            text = state.moved(text, by: .zero)
            if empty { state.annotations.removeAll { $0.id == text.id } }
            else if let place { state.annotations[place] = text }
            else { state.annotations.append(text) }
        }
        model.selection = empty ? nil : text.id
        needsDisplay = true
    }

    /// Follows the style bar, the zoom and the length of the text.
    func syncField() {
        guard var text = typing, let view = field, let (_, scale, _) = viewport, let unit = model.state?.picture.unit else { return }
        if let stored = model.state?.annotations.first(where: { $0.id == text.id }) {
            (text.ink, text.size, text.fill, text.sloppiness, text.opacity) = (stored.ink, stored.size, stored.fill, stored.sloppiness, stored.opacity)
        } else {
            (text.ink, text.size, text.fill, text.sloppiness, text.opacity) = (model.ink, Kind.text.sizes[model.level], Kind.text.fill(model.fill), model.sloppiness, model.opacity)
        }
        text.text = view.string
        typing = text
        let color = NSColor(cgColor: (text.filled ? text.ink.contrast : text.ink).cgColor)!
        // Only real changes: an input method may be composing a word.
        let font = text.textFont(unit: unit * scale)
        if view.font != font { view.font = font }
        if view.textColor != color { view.textColor = color }
        view.insertionPointColor = color
        view.alphaValue = text.opacity
        view.layer?.backgroundColor = text.filled ? text.ink.cgColor : nil
        view.layer?.cornerRadius = text.size * unit * scale * 0.3
        let inset = text.textInset(unit: unit)
        view.textContainerInset = NSSize(width: inset.width * scale, height: inset.height * scale)
        let frame = viewRect(text.bounds(unit: unit))
        var box = frame
        // Extra caret space extends along the baseline, not the screen x-axis.
        if !text.filled {
            box.size.width += text.size * unit * scale
            let center = box.center.applying(text.transform(in: frame))
            box = box.offsetBy(dx: center.x - box.midX, dy: center.y - box.midY)
        }
        let center = view.convert(view.bounds.center, to: self)
        let degrees = text.angle * 180 / .pi
        if view.frame.size != box.size || hypot(center.x - box.midX, center.y - box.midY) > 0.001 || abs(view.frameCenterRotation - degrees) > 0.001 {
            view.frameCenterRotation = 0
            view.frame = box
            view.frameCenterRotation = degrees
            needsDisplay = true
        }
    }

    func textDidChange(_ notification: Notification) { syncField() }

    func textView(_ textView: NSTextView, doCommandBy selector: Selector) -> Bool {
        guard selector == #selector(NSResponder.cancelOperation(_:)) else { return false }
        commitTyping()
        return true
    }
}
