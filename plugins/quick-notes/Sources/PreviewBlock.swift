import AppKit

/// A note's Markdown as the core parses it (`Bridge/src/blocks_json.rs`).
struct PreviewBlock: Decodable {
    enum Kind: String, Decodable { case heading, paragraph, list, code, diagram, quote, alert, table, rule }
    struct Span: Decodable {
        let text: String
        /// Bits: bold, italic, strike, code, image.
        let style: Int
        let link: String?
        let note: Int?
    }
    struct Task: Decodable { let checked: Bool, at: Int }
    struct Item: Decodable { let task: Task?, blocks: [PreviewBlock] }

    let type: Kind
    var level: Int?
    var spans: [Span]?
    var start: Int?
    var items: [Item]?
    var text: String?
    var tokens: [[Int]]?
    var language: String?, title: String?
    var firstLine: Int?
    var blocks: [PreviewBlock]?
    var kind: Int?
    var aligns: [String]?
    var rows: [[[Span]]]?
}

extension NSAttributedString.Key {
    /// A checkbox: where its `[ ]` is in the note.
    static let castTask = NSAttributedString.Key("castTask")
    /// A code line's number, drawn beside it (so it is not copied with the code).
    static let castLine = NSAttributedString.Key("castLine")
    /// The whole code of the block this is in.
    static let castCode = NSAttributedString.Key("castCode")
}

/// A stretch of the preview with its own background or edge: code, a quote, a heading's rule.
final class PanelBlock: NSTextBlock {
    enum Look { case code(NSColor, header: NSColor?, line: NSColor), edge(NSColor), underline(NSColor) }
    var look = Look.edge(.clear)
    var headerHeight: CGFloat = 0

    override func drawBackground(withFrame frame: NSRect, in view: NSView, characterRange range: NSRange, layoutManager: NSLayoutManager) {
        switch look {
        case .code(let color, let header, let line):
            let shape = NSBezierPath(roundedRect: frame, xRadius: 6, yRadius: 6)
            color.setFill()
            shape.fill()
            guard let header else { return }
            NSGraphicsContext.saveGraphicsState()
            shape.addClip()
            header.setFill()
            NSRect(x: frame.minX, y: frame.minY, width: frame.width, height: headerHeight).fill(using: .sourceOver)
            line.setFill()
            NSRect(x: frame.minX, y: frame.minY + headerHeight - 1, width: frame.width, height: 1).fill(using: .sourceOver)
            NSGraphicsContext.restoreGraphicsState()
        case .edge(let color):
            color.setFill()
            NSRect(x: frame.minX, y: frame.minY, width: 4, height: frame.height).fill(using: .sourceOver)
        case .underline(let color):
            color.setFill()
            NSRect(x: frame.minX, y: frame.maxY - 1, width: frame.width, height: 1).fill(using: .sourceOver)
        }
    }
}

/// Draws the numbers of the preview's code lines, left of each.
final class PreviewLayoutManager: NSLayoutManager {
    var numberAttributes: [NSAttributedString.Key: Any] = [:]

    /// Inline code is on a rounded mark; the selection is as usual.
    var codeColor = NSColor.clear
    override func fillBackgroundRectArray(_ rects: UnsafePointer<NSRect>, count: Int, forCharacterRange range: NSRange, color: NSColor) {
        guard color == codeColor else { return super.fillBackgroundRectArray(rects, count: count, forCharacterRange: range, color: color) }
        color.setFill()
        for rect in UnsafeBufferPointer(start: rects, count: count) where rect.width > 0 {
            NSBezierPath(roundedRect: rect.insetBy(dx: -2, dy: 1), xRadius: 4, yRadius: 4).fill()
        }
    }

    override func drawGlyphs(forGlyphRange glyphs: NSRange, at origin: NSPoint) {
        super.drawGlyphs(forGlyphRange: glyphs, at: origin)
        guard let storage = textStorage else { return }
        storage.enumerateAttribute(.castLine, in: characterRange(forGlyphRange: glyphs, actualGlyphRange: nil)) { number, range, _ in
            guard let number = number as? Int, range.location == 0 || (storage.string as NSString).character(at: range.location - 1) == 10 else { return }
            let glyph = glyphIndexForCharacter(at: range.location)
            let rect = lineFragmentRect(forGlyphAt: glyph, effectiveRange: nil)
            let label = NSAttributedString(string: "\(number)", attributes: numberAttributes)
            let left = location(forGlyphAt: glyph).x + rect.minX + origin.x
            label.draw(at: NSPoint(x: left - 14 - label.size().width, y: rect.minY + origin.y))
        }
    }
}

/// Something drawn in the text at the size the line leaves for it.
class FittedCell: NSTextAttachmentCell {
    /// Its own size, and how tall it may get.
    var natural = NSSize.zero, maxHeight = CGFloat.greatestFiniteMagnitude
    var isCentered = false

    override func cellFrame(for container: NSTextContainer, proposedLineFragment line: NSRect, glyphPosition: NSPoint, characterIndex: Int) -> NSRect {
        let room = max(line.width - glyphPosition.x, 1)
        guard natural.width > 0, natural.height > 0 else { return .zero }
        let share = min(1, room / natural.width, maxHeight / natural.height)
        let size = NSSize(width: (natural.width * share).rounded(.down), height: (natural.height * share).rounded())
        return NSRect(origin: .zero, size: size)
    }
    override func cellBaselineOffset() -> NSPoint { .zero }
    override func wantsToTrackMouse() -> Bool { false }
}

final class PictureCell: FittedCell {
    let picture: NSImage
    init(_ picture: NSImage) { self.picture = picture; super.init(imageCell: nil); natural = picture.size; maxHeight = 480 }
    required init(coder: NSCoder) { fatalError() }
    override func draw(withFrame frame: NSRect, in view: NSView?) {
        picture.draw(in: frame, from: .zero, operation: .sourceOver, fraction: 1, respectFlipped: true, hints: [.interpolation: NSImageInterpolation.high.rawValue])
    }
}

/// A horizontal rule.
final class RuleCell: FittedCell {
    let color: NSColor
    init(_ color: NSColor) { self.color = color; super.init(imageCell: nil) }
    required init(coder: NSCoder) { fatalError() }
    override func cellFrame(for container: NSTextContainer, proposedLineFragment line: NSRect, glyphPosition: NSPoint, characterIndex: Int) -> NSRect {
        NSRect(x: 0, y: 0, width: max(line.width - glyphPosition.x, 1), height: 1)
    }
    override func draw(withFrame frame: NSRect, in view: NSView?) { color.setFill(); frame.fill(using: .sourceOver) }
}

final class CheckboxCell: NSTextAttachmentCell {
    let checked: Bool, side: CGFloat, accent: NSColor, tick: NSColor
    init(_ checked: Bool, side: CGFloat, accent: NSColor, tick: NSColor) {
        (self.checked, self.side, self.accent, self.tick) = (checked, side, accent, tick)
        super.init(imageCell: nil)
    }
    required init(coder: NSCoder) { fatalError() }
    override func cellSize() -> NSSize { NSSize(width: side, height: side) }
    override func cellBaselineOffset() -> NSPoint { NSPoint(x: 0, y: -side * 0.14) }
    override func wantsToTrackMouse() -> Bool { false }
    override func draw(withFrame frame: NSRect, in view: NSView?) {
        let box = NSBezierPath(roundedRect: frame.insetBy(dx: 0.5, dy: 0.5), xRadius: 3, yRadius: 3)
        accent.set()
        guard checked else { return box.stroke() }
        box.fill()
        let mark = NSBezierPath()
        mark.move(to: NSPoint(x: frame.minX + side * 0.24, y: frame.minY + side * 0.52))
        mark.line(to: NSPoint(x: frame.minX + side * 0.43, y: frame.minY + side * 0.71))
        mark.line(to: NSPoint(x: frame.minX + side * 0.77, y: frame.minY + side * 0.30))
        mark.lineWidth = max(1.5, side * 0.12)
        mark.lineCapStyle = .round
        mark.lineJoinStyle = .round
        tick.setStroke()
        mark.stroke()
    }
}
