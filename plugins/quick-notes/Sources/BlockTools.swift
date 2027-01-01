import AppKit

/// A code block or diagram that can be copied whole.
struct CopyableBlock {
    /// In its text view.
    let frame: NSRect
    let source: () -> String
    var picture: NSImage?
}

/// The copy buttons in the corner of the block under the pointer, one set for each text view.
@MainActor
final class BlockTools: NSView {
    private final class CopyButton: NSButton {
        override func resetCursorRects() { addCursorRect(bounds, cursor: .pointingHand) }
        override var acceptsFirstResponder: Bool { false }
    }
    private static let side: CGFloat = 24

    private unowned let text: NSTextView
    private let sourceButton = CopyButton(), pictureButton = CopyButton()
    private var block: CopyableBlock?
    private var theme: Theme?
    private var done: Timer?

    init(_ text: NSTextView) {
        self.text = text
        super.init(frame: .zero)
        wantsLayer = true
        layer?.cornerRadius = 6
        layer?.borderWidth = 1
        for (button, action) in [(pictureButton, #selector(copyPicture)), (sourceButton, #selector(copySource))] {
            button.isBordered = false
            button.imagePosition = .imageOnly
            button.refusesFirstResponder = true
            button.target = self
            button.action = action
            addSubview(button)
        }
        isHidden = true
        text.addSubview(self)
    }
    required init?(coder: NSCoder) { fatalError("not used") }
    override var isFlipped: Bool { true }

    func hide() {
        block = nil
        if !isHidden { isHidden = true }
    }

    func show(_ block: CopyableBlock?, _ model: NotesModel?) {
        guard let block, let model else { return hide() }
        let isSame = !isHidden && self.block?.frame == block.frame
        self.block = block
        place(block)
        guard !isSame else { return }
        done?.invalidate()
        theme = model.theme
        let strings = model.strings
        pictureButton.toolTip = strings.copyPicture
        sourceButton.toolTip = (block.picture == nil ? strings.copyCode : strings.copySource) + " ⌥⌘C"
        pictureButton.isHidden = block.picture == nil
        layer?.backgroundColor = model.theme.solidPanel.cgColor
        layer?.borderColor = model.theme.border.cgColor
        drawIcons()
        isHidden = false
    }

    /// In the block's top corner, or the top of what is seen of it.
    private func place(_ block: CopyableBlock) {
        let width = Self.side * (block.picture == nil ? 1 : 2)
        let top = min(max(block.frame.minY, text.visibleRect.minY) + 5, max(block.frame.maxY - Self.side - 5, block.frame.minY))
        frame = NSRect(x: block.frame.maxX - width - 6, y: top, width: width, height: Self.side)
        pictureButton.frame = NSRect(x: 0, y: 0, width: Self.side, height: Self.side)
        sourceButton.frame = NSRect(x: width - Self.side, y: 0, width: Self.side, height: Self.side)
    }

    private func drawIcons(done: NSButton? = nil) {
        guard let theme else { return }
        pictureButton.image = Glyph.inserts[12].image(14, theme.muted)
        sourceButton.image = Glyph.copy.image(14, theme.muted)
        done?.image = Glyph.check.image(14, theme.accent)
    }

    private func write(_ button: NSButton, _ put: (NSPasteboard) -> Bool) {
        let board = NSPasteboard.general
        board.clearContents()
        guard put(board) else { return NSSound.beep() }
        drawIcons(done: button)
        done?.invalidate()
        done = Timer.scheduledTimer(withTimeInterval: 1.2, repeats: false) { [weak self] _ in MainActor.assumeIsolated { self?.drawIcons() } }
    }

    /// `false`: no block is shown.
    @objc @discardableResult func copySource() -> Bool {
        guard let block else { return false }
        write(sourceButton) { $0.setString(block.source(), forType: .string) }
        return true
    }

    @objc private func copyPicture() {
        guard let picture = block?.picture, let theme, let png = Self.png(picture, on: theme.solidPanel) else { return }
        write(pictureButton) { $0.setData(png, forType: .png) }
    }

    /// Twice its size, on the window's colour: its lines are made for that one.
    static func png(_ picture: NSImage, on color: NSColor) -> Data? {
        let edge: CGFloat = 16, size = NSSize(width: picture.size.width + 2 * edge, height: picture.size.height + 2 * edge)
        let scale = min(2, 8000 / max(size.width, size.height))
        guard let map = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: Int(size.width * scale), pixelsHigh: Int(size.height * scale), bitsPerSample: 8,
                                         samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0) else { return nil }
        map.size = size
        NSGraphicsContext.saveGraphicsState()
        defer { NSGraphicsContext.restoreGraphicsState() }
        NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: map)
        color.setFill()
        NSRect(origin: .zero, size: size).fill()
        picture.draw(in: NSRect(x: edge, y: edge, width: picture.size.width, height: picture.size.height))
        return map.representation(using: .png, properties: [:])
    }
}

// MARK: - Which block

extension NoteTextView {
    func block(at point: NSPoint) -> CopyableBlock? {
        guard let layout = controller?.layout, let container = textContainer, !layout.panels.isEmpty, string.utf16.count > 0 else { return nil }
        let y = point.y - textContainerOrigin.y
        let at = layout.characterIndexForGlyph(at: layout.glyphIndex(for: NSPoint(x: 0, y: y), in: container))
        return block(holding: at).flatMap { $0.frame.minY <= point.y && point.y <= $0.frame.maxY ? $0 : nil }
    }

    func block(holding character: Int) -> CopyableBlock? {
        guard let layout = controller?.layout, let container = textContainer, layout.styledLength == string.utf16.count,
              let panel = layout.panels.first(where: { $0.range.location <= character && character <= $0.range.upperBound }), panel.range.length > 0 else { return nil }
        func line(_ character: Int) -> NSRect { layout.lineFragmentRect(forGlyphAt: layout.glyphIndexForCharacter(at: character), effectiveRange: nil) }
        let top = line(panel.range.location).minY, bottom = line(panel.range.upperBound - 1).maxY, origin = textContainerOrigin
        let frame = NSRect(x: origin.x - 26, y: top + origin.y, width: container.size.width + 52, height: bottom - top)
        return CopyableBlock(frame: frame, source: { [weak self] in self?.code(of: panel) ?? "" })
    }

    /// Without the indent or `>`s the whole block has.
    func code(of panel: Highlights.Panel) -> String {
        let text = string as NSString
        guard panel.range.upperBound <= text.length else { return "" }
        let fence = text.substring(with: text.lineRange(for: NSRange(location: panel.range.location, length: 0)))
        let indent = fence.prefix { $0 != "`" && $0 != "~" }.count
        var lines = text.substring(with: panel.code).components(separatedBy: "\n")
        if lines.last?.allSatisfy({ " \t>".contains($0) }) == true { lines.removeLast() }
        return lines.map { line in
            String(line.dropFirst(line.prefix(indent).prefix { " \t>".contains($0) }.count))
        }.joined(separator: "\n")
    }

    /// ⌥⌘C: the block the caret is in, else the one under the pointer.
    func copyBlock() {
        if window?.firstResponder === self, let block = block(holding: selectedRange().location) { tools.show(block, controller?.model) }
        if !tools.copySource() { NSSound.beep() }
    }
}

extension PreviewTextView {
    func block(at point: NSPoint) -> CopyableBlock? {
        guard let layoutManager, let textContainer, let textStorage, textStorage.length > 0 else { return nil }
        let origin = textContainerOrigin, inside = NSPoint(x: point.x - origin.x, y: point.y - origin.y)
        let glyph = layoutManager.glyphIndex(for: inside, in: textContainer), at = layoutManager.characterIndexForGlyph(at: glyph)
        var range = NSRange()
        let all = NSRange(location: 0, length: textStorage.length)
        if let code = textStorage.attribute(.castCode, at: at, longestEffectiveRange: &range, in: all) as? String,
           let panel = (textStorage.attribute(.paragraphStyle, at: at, effectiveRange: nil) as? NSParagraphStyle)?.textBlocks.last {
            let frame = layoutManager.boundsRect(for: panel, glyphRange: layoutManager.glyphRange(forCharacterRange: range, actualCharacterRange: nil)).offsetBy(dx: origin.x, dy: origin.y)
            return frame.contains(point) ? CopyableBlock(frame: frame, source: { code }) : nil
        }
        guard let cell = (textStorage.attribute(.attachment, at: at, effectiveRange: nil) as? NSTextAttachment)?.attachmentCell as? DiagramCell else { return nil }
        let frame = layoutManager.lineFragmentRect(forGlyphAt: glyph, effectiveRange: nil).offsetBy(dx: origin.x, dy: origin.y)
        return frame.contains(point) ? CopyableBlock(frame: frame, source: { cell.source }, picture: cell.picture.image) : nil
    }
}
