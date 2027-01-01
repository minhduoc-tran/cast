import AppKit

/// The note as it reads: a text view of its own, so everything in it can be selected and copied.
@MainActor
final class PreviewController: NSObject, NSTextViewDelegate {
    weak var model: NotesModel?
    let scroll: NSScrollView
    let view: PreviewTextView
    private let diagrams = Diagrams()
    private var shown: String?

    override init() {
        let storage = NSTextStorage(), layout = PreviewLayoutManager()
        let container = NSTextContainer(size: NSSize(width: 0, height: CGFloat.greatestFiniteMagnitude))
        container.widthTracksTextView = true
        container.lineFragmentPadding = 0
        layout.allowsNonContiguousLayout = true
        storage.addLayoutManager(layout)
        layout.addTextContainer(container)
        view = PreviewTextView(frame: .zero, textContainer: container)
        scroll = NSScrollView()
        super.init()
        view.controller = self
        view.delegate = self
        view.isEditable = false
        view.isSelectable = true
        view.drawsBackground = false
        view.isVerticallyResizable = true
        view.isHorizontallyResizable = false
        view.autoresizingMask = .width
        view.maxSize = NSSize(width: CGFloat.greatestFiniteMagnitude, height: .greatestFiniteMagnitude)
        view.textContainerInset = NSSize(width: 32, height: 10)
        scroll.documentView = view
        scroll.hasVerticalScroller = true
        scroll.autohidesScrollers = true
        scroll.drawsBackground = false
        scroll.automaticallyAdjustsContentInsets = false
        diagrams.onReady = { [weak self] in self?.draw() }
    }

    var isShown: Bool { model?.mode.showsPreview == true }

    /// `fresh`: another note, from its top.
    func show(_ text: String, fresh: Bool = false) {
        guard isShown else { shown = nil; return }
        guard fresh || text != shown else { return }
        shown = text
        draw()
        if fresh { scroll.contentView.scroll(to: .zero) }
    }

    func dress() { if shown != nil { draw() } }

    private func draw() {
        guard let model, let shown, isShown else { return }
        let blocks = (try? Core.ask("blocks", ["text": shown], as: [PreviewBlock].self)) ?? nil
        let place = TextPlace(view)
        view.tools.hide()
        (view.layoutManager as? PreviewLayoutManager)?.codeColor = PreviewBuilder.codeColor(model.theme)
        (view.layoutManager as? PreviewLayoutManager)?.numberAttributes = [
            .font: model.theme.nsFont(model.theme.small, mono: true), .foregroundColor: model.theme.muted.faded(0.6),
        ]
        view.linkTextAttributes = [.foregroundColor: model.theme.accent, .cursor: NSCursor.pointingHand]
        view.selectedTextAttributes = [.backgroundColor: model.theme.accent.faded(0.3)]
        view.textStorage?.setAttributedString(PreviewBuilder(model, diagrams).build(blocks ?? []))
        place?.restore()
    }

    func textView(_ view: NSTextView, clickedOnLink link: Any, at index: Int) -> Bool {
        guard let url = link as? URL else { return true }
        if url.scheme == "cast", url.host == "note" { if let id = Int(url.lastPathComponent) { model?.openLinked(id) } }
        else { NSWorkspace.shared.open(url) }
        return true
    }

    func textView(_ view: NSTextView, doCommandBy command: Selector) -> Bool {
        guard command == #selector(NSResponder.cancelOperation(_:)) else { return false }
        model?.focusList()
        return true
    }

    func toggle(taskAt offset: Int) {
        guard let model, model.isEditable else { return }
        model.editor.toggle(taskAt: offset)
        show(model.editor.text)
    }

    func move(_ cell: DiagramCell, node: String, by share: NSPoint) {
        guard let model, model.isEditable else { return }
        let units = cell.picture.diagram.units
        guard let edit = Core.edit("moveNode", model.editor.text, NSRange(location: 0, length: 0), [
            "source": cell.source, "node": node, "dx": share.x * units[0], "dy": share.y * units[1],
        ]) else { return }
        diagrams.drawNow(edit.text, model.theme)
        write(edit)
    }

    /// The caret stays where it was; the preview follows at once.
    private func write(_ edit: TextEdit) {
        guard let model else { return }
        model.editor.applyAside(edit)
        show(model.editor.text)
    }
}

final class PreviewTextView: NSTextView {
    weak var controller: PreviewController?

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

    /// The character under `event`, only where one is drawn.
    private func character(at event: NSEvent) -> (index: Int, rect: NSRect, point: NSPoint)? {
        guard let layoutManager, let textContainer, let textStorage, textStorage.length > 0 else { return nil }
        let point = convert(event.locationInWindow, from: nil), inset = textContainerOrigin
        let inside = NSPoint(x: point.x - inset.x, y: point.y - inset.y)
        let glyph = layoutManager.glyphIndex(for: inside, in: textContainer)
        let rect = layoutManager.boundingRect(forGlyphRange: NSRange(location: glyph, length: 1), in: textContainer)
        guard rect.contains(inside) else { return nil }
        return (layoutManager.characterIndexForGlyph(at: glyph), rect.offsetBy(dx: inset.x, dy: inset.y), point)
    }

    private func diagram(at event: NSEvent) -> (cell: DiagramCell, rect: NSRect, share: NSPoint)? {
        guard let hit = character(at: event),
              let cell = (textStorage?.attribute(.attachment, at: hit.index, effectiveRange: nil) as? NSTextAttachment)?.attachmentCell as? DiagramCell,
              let size = layoutManager?.attachmentSize(forGlyphAt: layoutManager?.glyphIndexForCharacter(at: hit.index) ?? 0), size.width > 0 else { return nil }
        // The line can be taller than the picture.
        let rect = NSRect(x: hit.rect.minX, y: hit.rect.minY, width: size.width, height: size.height)
        return (cell, rect, NSPoint(x: (hit.point.x - rect.minX) / rect.width, y: (hit.point.y - rect.minY) / rect.height))
    }

    override func mouseDown(with event: NSEvent) {
        if let hit = character(at: event), let task = textStorage?.attribute(.castTask, at: hit.index, effectiveRange: nil) as? Int {
            controller?.toggle(taskAt: task)
            return
        }
        if let (cell, rect, share) = diagram(at: event), let node = cell.node(at: share), controller?.model?.isEditable == true {
            return drag(cell, node.id, node.frame, in: rect, from: event)
        }
        super.mouseDown(with: event)
    }

    private func drag(_ cell: DiagramCell, _ node: String, _ frame: NSRect, in rect: NSRect, from start: NSEvent) {
        NSCursor.closedHand.push()
        defer { NSCursor.pop() }
        var moved = NSPoint.zero
        while let event = window?.nextEvent(matching: [.leftMouseDragged, .leftMouseUp, .keyDown]) {
            if event.type == .keyDown {
                guard event.keyCode == 53 else { continue }
                moved = .zero
                break
            }
            moved = NSPoint(x: event.locationInWindow.x - start.locationInWindow.x, y: start.locationInWindow.y - event.locationInWindow.y)
            cell.outline = frame.offsetBy(dx: moved.x / rect.width, dy: moved.y / rect.height)
            setNeedsDisplay(rect.insetBy(dx: -rect.width, dy: -rect.height))
            if event.type == .leftMouseUp { break }
        }
        cell.outline = nil
        needsDisplay = true
        guard max(abs(moved.x), abs(moved.y)) >= 3 else { return }
        controller?.move(cell, node: node, by: NSPoint(x: moved.x / rect.width, y: moved.y / rect.height))
    }

    override func mouseMoved(with event: NSEvent) {
        if followPointer(event) { return }
        super.mouseMoved(with: event)
        if let (cell, _, share) = diagram(at: event), cell.node(at: share) != nil { NSCursor.openHand.set() }
        else if let hit = character(at: event), textStorage?.attribute(.castTask, at: hit.index, effectiveRange: nil) != nil { NSCursor.pointingHand.set() }
    }

    /// Pictures and checkboxes have no text of their own.
    override func copy(_ sender: Any?) {
        let selected = (string as NSString).substring(with: selectedRange()).replacingOccurrences(of: "\u{fffc}", with: "")
        guard !selected.isEmpty else { return }
        NSPasteboard.general.clearContents()
        NSPasteboard.general.setString(selected, forType: .string)
    }
}
