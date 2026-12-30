import AppKit

@MainActor
enum EditorMenu {
    static func make() -> NSMenu {
        let main = NSMenu()
        func add(_ title: String, _ items: [(String, Selector, String, NSEvent.ModifierFlags)?]) {
            let menu = NSMenu(title: title)
            for item in items {
                guard let (name, action, key, modifiers) = item else { menu.addItem(.separator()); continue }
                menu.addItem(withTitle: name, action: action, keyEquivalent: key).keyEquivalentModifierMask = modifiers
            }
            main.addItem(withTitle: title, action: nil, keyEquivalent: "").submenu = menu
        }
        typealias App = ImageEditorApp
        add("Image Editor", [("Hide Image Editor", #selector(NSApplication.hide(_:)), "h", .command), nil,
                             ("Quit Image Editor", #selector(NSApplication.terminate(_:)), "q", .command)])
        add("File", [("Capture Area…", #selector(App.menuCapture), "n", .command), ("Open…", #selector(App.menuOpen), "o", .command),
                     ("Open Latest Screenshot", #selector(App.menuLatest), "l", .command), nil,
                     ("Close", #selector(NSWindow.performClose(_:)), "w", .command), ("Save…", #selector(App.menuSave), "s", .command)])
        // Cut, copy and paste go to a text being typed first, then to the app.
        add("Edit", [("Undo", #selector(App.menuUndo), "z", .command), ("Redo", #selector(App.menuRedo), "z", [.command, .shift]), nil,
                     ("Cut", #selector(NSText.cut(_:)), "x", .command), ("Copy", #selector(App.copy(_:)), "c", .command),
                     ("Paste", #selector(App.paste(_:)), "v", .command), ("Select All", #selector(NSText.selectAll(_:)), "a", .command),
                     ("Duplicate", #selector(App.menuDuplicate), "d", .command), nil,
                     ("Copy Style", #selector(App.menuCopyStyle), "c", [.command, .option]),
                     ("Paste Style", #selector(App.menuPasteStyle), "v", [.command, .option]), nil,
                     ("Rotate Left", #selector(App.menuTurnLeft), "[", .command), ("Rotate Right", #selector(App.menuTurnRight), "]", .command)])
        let arrange = NSMenu(title: "Arrange")
        arrange.addLayers()
        arrange.addItem(.separator())
        arrange.addGroups()
        arrange.addItem(.separator())
        arrange.addAlign()
        arrange.addFlip()
        main.addItem(withTitle: "Arrange", action: nil, keyEquivalent: "").submenu = arrange
        add("View", [("Zoom In", #selector(App.menuZoomIn), "=", .command), ("Zoom Out", #selector(App.menuZoomOut), "-", .command),
                     ("Zoom to Fit", #selector(App.menuZoomFit), "0", .command), nil,
                     ("Full Screen", #selector(NSWindow.toggleFullScreen(_:)), "f", [.command, .control])])
        add("Window", [("Minimize", #selector(NSWindow.performMiniaturize(_:)), "m", .command)])
        add("Help", [("Keyboard Shortcuts", #selector(App.menuShortcuts), "/", .command)])
        return main
    }
}

extension ImageEditorApp: NSMenuItemValidation {
    private var typing: NSTextView? { window?.firstResponder as? NSTextView }

    @objc func menuShortcuts() { model.shortcuts.presented = true }
    @objc func menuCapture() { capture() }
    @objc func menuOpen() { open() }
    @objc func menuLatest() { openLatest() }
    @objc func menuSave() { save() }
    @objc func copy(_ sender: Any?) { copyResult() }
    @objc func paste(_ sender: Any?) { paste() }
    @objc func menuUndo() { if let typing { typing.undoManager?.undo() } else { model.undo() } }
    @objc func menuRedo() { if let typing { typing.undoManager?.redo() } else { model.redo() } }
    @objc func menuDuplicate() { model.duplicateSelected() }
    @objc func menuTurnLeft() { model.turn(.left) }
    @objc func menuTurnRight() { model.turn(.right) }
    @objc func menuZoomIn() { model.scaleZoom(by: 1.5) }
    @objc func menuZoomOut() { model.scaleZoom(by: 1 / 1.5) }
    @objc func menuZoomFit() { model.resetZoom() }

    func validateMenuItem(_ item: NSMenuItem) -> Bool {
        if model.isDragging { return false }
        let free = window?.attachedSheet == nil
        if let can = canArrange(item) { return can && free && typing == nil && model.tool != .crop }
        switch item.action {
        case #selector(menuShortcuts), #selector(menuCapture), #selector(menuOpen), #selector(menuLatest), #selector(paste(_:)): return free
        case #selector(menuUndo): return free && (typing != nil || model.canUndo || model.tool == .crop)
        case #selector(menuRedo): return free && (typing != nil || model.canRedo)
        case #selector(menuDuplicate): return free && typing == nil && !model.selectedIDs.isEmpty
        default: return model.state != nil && free
        }
    }

    /// Keep drawing shortcuts out of text entry, file dialogs and shortcut recording.
    func handle(_ event: NSEvent) -> Bool {
        guard let window else { return false }
        return handle(event, in: window)
    }

    func handle(_ event: NSEvent, in window: NSWindow) -> Bool {
        let keys = model.shortcuts
        let modifiers = event.modifierFlags.intersection([.command, .control, .option])
        let input = event.charactersIgnoringModifiers ?? ""
        if keys.presented {
            guard let sheet = window.attachedSheet, event.window === sheet else { return false }
            if event.keyCode == 53 {
                if keys.recording != nil { keys.record(nil) } else { keys.presented = false }
            } else if input == "/" && modifiers == .command {
                keys.presented = false
            } else if keys.recording != nil {
                if !event.isARepeat { keys.assign(modifiers.isEmpty ? input : "") }
            } else { return false }
            return true
        }
        guard event.window === window, window.attachedSheet == nil, !(window.firstResponder is NSTextView), modifiers.isEmpty else { return false }
        if model.isDragging { return true }
        if event.characters == "?" {
            if !event.isARepeat { menuShortcuts() }
            return true
        }
        guard model.state != nil else { return false }
        let step: CGFloat = (event.modifierFlags.contains(.shift) ? 10 : 1) * (model.state?.picture.unit ?? 1)
        switch event.keyCode {
        case 36, 76:
            guard model.tool == .crop else { return false }
            model.applyCrop()
        case 53:
            if model.tool == .crop { model.cancelCrop() }
            else if model.entered != nil { model.leaveGroup() }
            else if !model.selectedIDs.isEmpty { model.selection = nil }
            else { model.choose(.select) }
        case 51, 117: model.deleteSelected()
        case 123: nudge(-step, 0)
        case 124: nudge(step, 0)
        case 125: nudge(0, step)
        case 126: nudge(0, -step)
        default:
            guard let item = keys.match(input) else {
                guard let level = Int(input), 1...5 ~= level, !model.styledKinds.isEmpty else { return false }
                model.setLevel(level - 1)
                return true
            }
            if !event.isARepeat {
                if let trait = item.trait { model.step(trait, back: event.modifierFlags.contains(.shift)) }
                else if let tool = item.tool { model.choose(tool) } else { model.toggleToolLock() }
            }
        }
        return true
    }

    private func nudge(_ x: CGFloat, _ y: CGFloat) { model.nudgeSelection(by: CGSize(width: x, height: y)) }
}
