import AppKit

/// The menu of a right click on the canvas: about the drawing below the pointer, or about the whole picture.
extension CanvasView {
    override func menu(for event: NSEvent) -> NSMenu? {
        guard model.state != nil, drag == nil, !cropping, let scale = viewport?.scale else { return nil }
        commitTyping()
        window?.makeFirstResponder(self)
        let found = model.hit(picturePoint(convert(event.locationInWindow, from: nil)), slop: 6 / scale)
        // Inside a selection it is about all of it.
        if let found { if !model.selectedIDs.contains(found.id) { model.select(found.id) } }
        else { model.selection = nil }
        return found == nil ? pictureMenu() : drawingMenu()
    }

    private func pictureMenu() -> NSMenu {
        let menu = NSMenu()
        menu.add("Paste Image", #selector(ImageEditorApp.paste(_:)), "v")
        menu.add("Copy Result", #selector(ImageEditorApp.copy(_:)), "c")
        menu.addItem(.separator())
        menu.add("Select All", #selector(NSText.selectAll(_:)), "a")
        menu.add("Zoom to Fit", #selector(ImageEditorApp.menuZoomFit), "0")
        return menu
    }

    func drawingMenu() -> NSMenu {
        let menu = NSMenu(), marks = model.selectedMarks
        if model.selected?.kind == .text {
            menu.add("Edit Text", #selector(editText), "", []).target = self
            menu.addItem(.separator())
        }
        if marks.contains(where: { $0.kind.hasStyle }) {
            if marks.count == 1 { menu.add("Copy Style", #selector(ImageEditorApp.menuCopyStyle), "c", [.command, .option]) }
            menu.add("Paste Style", #selector(ImageEditorApp.menuPasteStyle), "v", [.command, .option])
            menu.addItem(.separator())
        }
        if marks.contains(where: { $0.kind != .pixelate && $0.kind != .spotlight }) {
            menu.addLayers()
            menu.addItem(.separator())
        }
        if model.canGroup || model.canUngroup {
            menu.addGroups()
            menu.addItem(.separator())
        }
        if model.canAlign { menu.addAlign() }
        if model.canFlip { menu.addFlip() }
        if model.canAlign || model.canFlip { menu.addItem(.separator()) }
        menu.add("Duplicate", #selector(ImageEditorApp.menuDuplicate), "d")
        menu.add("Delete", #selector(ImageEditorApp.menuDelete), "\u{8}", [])
        return menu
    }

    @objc private func editText() {
        if let text = model.selected, text.kind == .text { startTyping(text) }
    }
}

extension NSMenu {
    @discardableResult
    func add(_ title: String, _ action: Selector, _ key: String, _ modifiers: NSEvent.ModifierFlags = .command, tag: Int = 0) -> NSMenuItem {
        let item = addItem(withTitle: title, action: action, keyEquivalent: key)
        item.keyEquivalentModifierMask = modifiers
        item.tag = tag
        return item
    }

    func addLayers() {
        let action = #selector(ImageEditorApp.menuLayer(_:))
        add("Bring Forward", action, "]", [.command, .option], tag: Layer.forward.rawValue)
        add("Send Backward", action, "[", [.command, .option], tag: Layer.backward.rawValue)
        // With Shift the keyboard reports the other bracket.
        add("Bring to Front", action, "}", [.command, .shift], tag: Layer.front.rawValue)
        add("Send to Back", action, "{", [.command, .shift], tag: Layer.back.rawValue)
    }

    func addGroups() {
        add("Group", #selector(ImageEditorApp.menuGroup), "g")
        // A capital letter: with Shift.
        add("Ungroup", #selector(ImageEditorApp.menuUngroup), "G", [.command, .shift])
    }

    func addAlign() {
        let menu = NSMenu(title: "Align")
        for (i, title) in ["Left", "Center", "Right", "Top", "Middle", "Bottom"].enumerated() {
            if i == 3 { menu.addItem(.separator()) }
            menu.add(title, #selector(ImageEditorApp.menuAlign(_:)), "", [], tag: i)
        }
        addItem(withTitle: "Align", action: nil, keyEquivalent: "").submenu = menu
    }

    func addFlip() {
        add("Flip Horizontal", #selector(ImageEditorApp.menuFlip(_:)), "", [], tag: 0)
        add("Flip Vertical", #selector(ImageEditorApp.menuFlip(_:)), "", [], tag: 1)
    }
}

/// Shared by this menu and the menu bar.
extension ImageEditorApp {
    @objc func menuDelete() { model.deleteSelected() }
    @objc func menuGroup() { model.groupSelected() }
    @objc func menuUngroup() { model.ungroupSelected() }
    @objc func menuCopyStyle() { model.copyStyle() }
    @objc func menuPasteStyle() { model.pasteStyle() }
    @objc func menuLayer(_ item: NSMenuItem) { if let layer = Layer(rawValue: item.tag) { model.move(layer) } }
    @objc func menuAlign(_ item: NSMenuItem) { if let align = Align(rawValue: item.tag) { model.align(align) } }
    @objc func menuFlip(_ item: NSMenuItem) { model.flip(vertical: item.tag == 1) }

    /// Nil for the items this file does not know.
    func canArrange(_ item: NSMenuItem) -> Bool? {
        switch item.action {
        case #selector(menuDelete): return !model.selectedIDs.isEmpty
        case #selector(menuGroup): return model.canGroup
        case #selector(menuUngroup): return model.canUngroup
        case #selector(menuCopyStyle): return model.selected?.kind.hasStyle == true
        case #selector(menuPasteStyle): return model.canPasteStyle
        case #selector(menuLayer(_:)): return Layer(rawValue: item.tag).map(model.canMove) ?? false
        case #selector(menuAlign(_:)): return model.canAlign
        case #selector(menuFlip(_:)): return model.canFlip
        default: return nil
        }
    }
}
