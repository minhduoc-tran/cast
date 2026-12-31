import AppKit

/// Lays the editor's lines at one height whatever their fonts (a heading's by its size), and draws what lies under them: the
/// panel and line numbers of each code block, and rounded marks behind inline code and matches.
final class NoteLayoutManager: NSLayoutManager, NSLayoutManagerDelegate {
    var panels: [Highlights.Panel] = []
    /// How long the text was when it was last coloured.
    var styledLength = 0
    private var lineHeight: CGFloat = 22, baseline: CGFloat = 16, markHeight: CGFloat = 18
    /// By font size, for each level of heading.
    private var headings: [CGFloat: (height: CGFloat, baseline: CGFloat)] = [:]
    private var panelColor = NSColor.clear, numberColor = NSColor.gray, currentColor = NSColor.gray, selectionColor = NSColor.clear, matchColor = NSColor.clear
    private var numberFont = NSFont.systemFont(ofSize: 11)

    @MainActor func dress(_ theme: Theme, base: NSFont) {
        lineHeight = (theme.size * 1.6).rounded()
        markHeight = min(lineHeight - 2, (base.ascender - base.descender + 3).rounded())
        baseline = ((lineHeight - (base.ascender - base.descender)) / 2 + base.ascender).rounded()
        headings = [:]
        for level in 1...3 where theme.heading(level) > theme.size {
            let font = theme.nsFont(theme.heading(level), bold: true), height = (font.pointSize * 1.6).rounded()
            // Nearer to the text under it than to what is above.
            headings[font.pointSize] = (height, ((height - (font.ascender - font.descender)) * 0.6 + font.ascender).rounded())
        }
        panelColor = theme.shade()
        numberColor = theme.muted.faded(0.55)
        currentColor = theme.muted
        selectionColor = theme.accent.faded(0.3)
        matchColor = theme.accent.faded(0.65)
        numberFont = .monospacedDigitSystemFont(ofSize: theme.tiny, weight: .regular)
        if let storage = textStorage { invalidateLayout(forCharacterRange: NSRange(location: 0, length: storage.length), actualCharacterRange: nil) }
    }

    func layoutManager(_ manager: NSLayoutManager, shouldSetLineFragmentRect rect: UnsafeMutablePointer<NSRect>,
                       lineFragmentUsedRect used: UnsafeMutablePointer<NSRect>, baselineOffset: UnsafeMutablePointer<CGFloat>,
                       in container: NSTextContainer, forGlyphRange range: NSRange) -> Bool {
        let line = heading(range) ?? (lineHeight, baseline)
        rect.pointee.size.height = line.0
        used.pointee.size.height = line.0
        baselineOffset.pointee = line.1
        return true
    }

    /// Its two ends are asked: one may be a quote's mark, the other the line's end.
    private func heading(_ glyphs: NSRange) -> (CGFloat, CGFloat)? {
        guard let storage = textStorage, glyphs.length > 0 else { return nil }
        let text = characterRange(forGlyphRange: glyphs, actualGlyphRange: nil)
        for at in [text.location, text.upperBound - 1, text.upperBound - 2] where at >= text.location && at < storage.length {
            if let font = storage.attribute(.font, at: at, effectiveRange: nil) as? NSFont, let line = headings[font.pointSize] { return line }
        }
        return nil
    }

    /// The empty line after a last newline is not asked about above.
    override func setExtraLineFragmentRect(_ rect: NSRect, usedRect: NSRect, textContainer: NSTextContainer) {
        var rect = rect, used = usedRect
        rect.size.height = lineHeight
        used.size.height = lineHeight
        super.setExtraLineFragmentRect(rect, usedRect: used, textContainer: textContainer)
    }

    override func fillBackgroundRectArray(_ rects: UnsafePointer<NSRect>, count: Int, forCharacterRange range: NSRange, color: NSColor) {
        guard color != selectionColor else { return super.fillBackgroundRectArray(rects, count: count, forCharacterRange: range, color: color) }
        // The match being looked at, while the find bar has the keys.
        (color == .unemphasizedSelectedTextBackgroundColor ? matchColor : color).setFill()
        for rect in UnsafeBufferPointer(start: rects, count: count) where rect.width > 0 {
            let height = markHeight * max(1, rect.height / lineHeight)
            NSBezierPath(roundedRect: rect.insetBy(dx: -1, dy: max(0, (rect.height - height) / 2)), xRadius: 3, yRadius: 3).fill()
        }
    }

    /// `origin` is the text's in its view; `caret` marks the line whose number stands out.
    func drawPanels(in dirty: NSRect, origin: NSPoint, caret: Int) {
        guard let storage = textStorage, let container = textContainers.first, !panels.isEmpty else { return }
        // Only lines in view are asked about: the rest of a long note may not be laid out. Whole lines,
        // though: what is to be drawn may lie beside the text, where a panel still reaches.
        let shown = characterRange(forGlyphRange: glyphRange(forBoundingRect: NSRect(x: 0, y: dirty.minY - origin.y, width: container.size.width, height: dirty.height), in: container), actualGlyphRange: nil)
        guard shown.length > 0 else { return }
        let text = storage.string as NSString
        for panel in panels where panel.range.upperBound <= text.length {
            let part = NSIntersectionRange(panel.range, shown)
            guard part.length > 0 else { continue }
            var frame = boundingRect(forGlyphRange: glyphRange(forCharacterRange: part, actualCharacterRange: nil), in: container).offsetBy(dx: 0, dy: origin.y)
            // It goes on out of view: so do its straight sides.
            if part.location > panel.range.location { frame.origin.y -= 12; frame.size.height += 12 }
            if part.upperBound < panel.range.upperBound { frame.size.height += 12 }
            panelColor.setFill()
            NSBezierPath(roundedRect: NSRect(x: origin.x - 26, y: frame.minY, width: container.size.width + 52, height: frame.height), xRadius: 6, yRadius: 6).fill()
            drawNumbers(panel, text, shown, origin, caret)
        }
    }

    private func drawNumbers(_ panel: Highlights.Panel, _ text: NSString, _ shown: NSRange, _ origin: NSPoint, _ caret: Int) {
        var at = panel.code.location, number = panel.firstLine
        while at < min(panel.code.upperBound, text.length) {
            let line = text.lineRange(for: NSRange(location: at, length: 0))
            if line.location >= shown.upperBound { return }
            if line.upperBound > shown.location {
                let rect = lineFragmentRect(forGlyphAt: glyphIndexForCharacter(at: at), effectiveRange: nil).offsetBy(dx: 0, dy: origin.y)
                let isCurrent = NSLocationInRange(caret, line)
                let label = NSAttributedString(string: "\(number)", attributes: [.font: numberFont, .foregroundColor: isCurrent ? currentColor : numberColor])
                label.draw(at: NSPoint(x: origin.x - 6 - label.size().width, y: rect.minY + baseline - numberFont.ascender))
            }
            number += 1
            at = line.upperBound
        }
    }
}
