import AppKit

/// The editor's text view: typed letters close pairs, ⌘V pastes pictures and links, and code blocks
/// lie on a panel (see `NoteLayoutManager`).
final class NoteTextView: NSTextView {
    weak var controller: EditorController?
    var placeholder = "" { didSet { needsDisplay = true } }

    /// An input method composing a word (Vietnamese, Chinese…) goes straight to the text; so does
    /// one that replaces what it wrote before.
    override func insertText(_ string: Any, replacementRange: NSRange) {
        let typed = (string as? NSAttributedString)?.string ?? string as? String
        // Letters are never half of a pair.
        if let typed, typed.count == 1, typed.first?.isLetter == false, !hasMarkedText(), replacementRange.location == NSNotFound,
           controller?.key("typed", ["letter": typed]) == true { return }
        super.insertText(string, replacementRange: replacementRange)
    }

    /// A word is coloured once it is composed.
    override func unmarkText() {
        super.unmarkText()
        controller?.restyle()
    }

    override func paste(_ sender: Any?) {
        guard isEditable, let controller else { return }
        let board = NSPasteboard.general
        if !NoteImages.isPicture(board), let text = board.string(forType: .string) {
            let text = text.replacingOccurrences(of: "\r\n", with: "\n").replacingOccurrences(of: "\r", with: "\n")
            if !controller.key("pasteLink", ["clip": text]) {
                breakUndoCoalescing()
                insertText(text, replacementRange: selectedRange())
                breakUndoCoalescing()
            }
        } else if let link = NoteImages.paste(board, controller.model) {
            insertText("![Image](\(link))", replacementRange: selectedRange())
        }
    }
    override func pasteAsPlainText(_ sender: Any?) { paste(sender) }
    override func pasteAsRichText(_ sender: Any?) { paste(sender) }

    /// Pictures come as an address of their own, not as the text macOS would drop.
    override var acceptableDragTypes: [NSPasteboard.PasteboardType] { [.string, .fileURL, .png, .tiff] }
    override func performDragOperation(_ sender: NSDraggingInfo) -> Bool {
        guard isEditable, sender.draggingSource as? NSTextView !== self, let link = NoteImages.paste(sender.draggingPasteboard, controller?.model) else {
            return super.performDragOperation(sender)
        }
        let at = characterIndexForInsertion(at: convert(sender.draggingLocation, from: nil))
        insertText("![Image](\(link))", replacementRange: NSRange(location: at, length: 0))
        return true
    }

    // MARK: Copying a block

    lazy var tools = BlockTools(self)
    private func followPointer(_ event: NSEvent) -> Bool {
        let point = convert(event.locationInWindow, from: nil)
        if !tools.isHidden, tools.frame.contains(point) { NSCursor.pointingHand.set(); return true }
        tools.show(visibleRect.contains(point) ? block(at: point) : nil, controller?.model)
        return false
    }
    override func mouseExited(with event: NSEvent) {
        super.mouseExited(with: event)
        if !visibleRect.contains(convert(event.locationInWindow, from: nil)) { tools.hide() }
    }

    // MARK: Tasks

    /// The task whose `[ ]` is under the pointer.
    private func task(at event: NSEvent) -> Int? {
        guard let layoutManager, let textContainer, let controller, string.utf16.count > 0 else { return nil }
        let point = convert(event.locationInWindow, from: nil), origin = textContainerOrigin
        let inside = NSPoint(x: point.x - origin.x, y: point.y - origin.y)
        let glyph = layoutManager.glyphIndex(for: inside, in: textContainer)
        guard layoutManager.boundingRect(forGlyphRange: NSRange(location: glyph, length: 1), in: textContainer).contains(inside) else { return nil }
        return controller.task(at: layoutManager.characterIndexForGlyph(at: glyph))
    }

    override func mouseDown(with event: NSEvent) {
        let isPlain = event.modifierFlags.intersection([.shift, .command, .option, .control]).isEmpty
        if isPlain, let task = task(at: event) { controller?.toggle(taskAt: task) } else { super.mouseDown(with: event) }
        // It comes back once the mouse is let go.
        if let controller { controller.bar.selectionChanged(controller) }
    }

    override func resignFirstResponder() -> Bool {
        controller?.bar.close()
        return super.resignFirstResponder()
    }

    /// In a table, its rows and columns come first.
    override func menu(for event: NSEvent) -> NSMenu? {
        let menu = super.menu(for: event)
        guard let menu, let controller, let items = controller.tableItems() else { return menu }
        (items + [.separator()]).reversed().forEach { menu.insertItem($0, at: 0) }
        return menu
    }

    override func mouseMoved(with event: NSEvent) {
        if followPointer(event) { return }
        super.mouseMoved(with: event)
        if task(at: event) != nil { NSCursor.pointingHand.set() }
    }

    override func drawBackground(in rect: NSRect) {
        super.drawBackground(in: rect)
        controller?.layout.drawPanels(in: rect, origin: textContainerOrigin, caret: selectedRange().location)
        if string.isEmpty, let font, let color = controller?.model?.theme.muted {
            let origin = NSPoint(x: textContainerOrigin.x, y: textContainerOrigin.y + (font.pointSize * 1.6 - font.ascender + font.descender) / 2)
            (placeholder as NSString).draw(at: origin, withAttributes: [.font: font, .foregroundColor: color])
        }
    }
}

/// Pictures pasted into notes: PNG files in `note-images/` beside the library.
enum NoteImages {
    static let folder = "note-images"

    /// The file of a picture's address, if it is one of ours.
    static func file(_ link: String, in library: URL) -> URL? {
        let parts = link.split(separator: "/", omittingEmptySubsequences: false)
        guard parts.count == 2, parts[0] == folder, parts[1].hasSuffix(".png"), parts[1].count == 36,
              parts[1].dropLast(4).allSatisfy(\.isHexDigit) else { return nil }
        return library.appendingPathComponent(link)
    }

    /// Saves the picture on `board`; its address, or `nil` when there is none (or it cannot be kept).
    @MainActor static func paste(_ board: NSPasteboard, _ model: NotesModel?) -> String? {
        guard let model, let data = picture(on: board) else { return nil }
        guard let png = png(data) else { model.show(problem: model.strings.pasteImageFailed); return nil }
        let link = folder + "/" + UUID().uuidString.replacingOccurrences(of: "-", with: "").lowercased() + ".png"
        do {
            try FileManager.default.createDirectory(at: model.folder.appendingPathComponent(folder), withIntermediateDirectories: true)
            try png.write(to: model.folder.appendingPathComponent(link), options: .withoutOverwriting)
            return link
        } catch {
            NSLog("Quick Notes: could not save the picture: %@", error.localizedDescription)
            model.show(problem: model.strings.pasteImageFailed)
            return nil
        }
    }

    /// Whether a paste means the picture: Copy Image in a browser offers its address as text too.
    static func isPicture(_ board: NSPasteboard) -> Bool {
        guard board.availableType(from: [.png, .tiff]) != nil else { return false }
        guard let text = board.string(forType: .string), !text.isEmpty else { return true }
        return board.availableType(from: [.URL]) != nil && (text.hasPrefix("https://") || text.hasPrefix("http://"))
            && !text.contains(where: \.isWhitespace)
    }

    private static func picture(on board: NSPasteboard) -> Data? {
        if let file = (board.readObjects(forClasses: [NSURL.self], options: [.urlReadingFileURLsOnly: true, .urlReadingContentsConformToTypes: ["public.image"]]) as? [URL])?.first {
            return try? Data(contentsOf: file)
        }
        return board.data(forType: .png) ?? board.data(forType: .tiff)
    }

    private static func png(_ data: Data) -> Data? {
        guard let source = CGImageSourceCreateWithData(data as CFData, nil),
              let properties = CGImageSourceCopyPropertiesAtIndex(source, 0, nil) as? [CFString: Any],
              let width = properties[kCGImagePropertyPixelWidth] as? Int, let height = properties[kCGImagePropertyPixelHeight] as? Int,
              max(width, height) <= 16384, width * height <= 100_000_000 else { return nil }
        if CGImageSourceGetType(source) as String? == "public.png" { return data }
        guard let image = CGImageSourceCreateImageAtIndex(source, 0, nil) else { return nil }
        return NSBitmapImageRep(cgImage: image).representation(using: .png, properties: [:])
    }
}
