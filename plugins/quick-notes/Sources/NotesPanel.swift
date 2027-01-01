import SwiftUI

/// The window: see-through over Liquid Glass where macOS has it, and the keys of the list.
@MainActor
final class NotesPanel: NSWindow {
    /// What the traffic lights take of the top bar when a column starts under them.
    nonisolated static let lightsWidth: CGFloat = 92

    private unowned let model: NotesModel
    private var glass: NSView?

    init(_ model: NotesModel) {
        self.model = model
        super.init(contentRect: NSRect(x: 0, y: 0, width: 1120, height: 680),
                   styleMask: [.titled, .fullSizeContentView, .closable, .resizable, .miniaturizable], backing: .buffered, defer: false)
        titleVisibility = .hidden
        titlebarAppearsTransparent = true
        titlebarSeparatorStyle = .none
        // An empty toolbar lowers the traffic lights to the middle of the 52pt top bar.
        toolbar = NSToolbar()
        toolbarStyle = .unified
        // Only the empty parts of the top bar move the window (see `WindowDragArea`).
        isMovable = false
        isReleasedWhenClosed = false
        tabbingMode = .disallowed
        minSize = NSSize(width: 700, height: 420)
        acceptsMouseMovedEvents = true
        let content = NSView(), root = NSHostingView(rootView: RootView().environmentObject(model))
        root.sizingOptions = []
        contentView = content
        if let kind = NSClassFromString("NSGlassEffectView") as? NSView.Type {
            let glass = kind.init(frame: content.bounds)
            glass.setValue(16, forKey: "cornerRadius")
            fill(content, with: glass)
            self.glass = glass
            isOpaque = false
            backgroundColor = .clear
        }
        fill(content, with: root)
        dress(model.theme)
    }

    private func fill(_ content: NSView, with view: NSView) {
        view.frame = content.bounds
        view.autoresizingMask = [.width, .height]
        content.addSubview(view)
    }

    func dress(_ theme: Theme) {
        title = model.strings.title
        appearance = NSAppearance(named: theme.isDark ? .darkAqua : .aqua)
        let tint = theme.settings.glassTint
        glass?.setValue(NSColor(srgbRed: tint[0], green: tint[1], blue: tint[2], alpha: tint[3]), forKey: "tintColor")
    }

    override func makeFirstResponder(_ responder: NSResponder?) -> Bool {
        let done = super.makeFirstResponder(responder)
        let has = !(firstResponder is NSText)
        // Not while SwiftUI is drawing.
        DispatchQueue.main.async { [model] in 
            if model.listHasKeys != has { model.listHasKeys = has }
            if !has, model.navHasKeys { model.navHasKeys = false }
        }
        return done
    }

    /// Reached when no field or text has the keys.
    override func keyDown(with event: NSEvent) {
        let modifiers = event.modifierFlags.intersection([.command, .option, .control, .shift])
        guard modifiers.isEmpty else { return super.keyDown(with: event) }
        switch event.keyCode {
        case 126: if model.navHasKeys { model.stepNav(-1) } else { model.step(-1) }
        case 125: if model.navHasKeys { model.stepNav(1) } else { model.step(1) }
        case 123: model.goLeft()
        case 124: model.goRight()
        case 36 where model.navHasKeys, 76 where model.navHasKeys, 53 where model.navHasKeys: model.navHasKeys = false
        case 36, 76: if model.mode.showsText { model.focusEditor() } else { model.setMode(.edit) }
        case 53: (NSApp.delegate as? NotesApp)?.backToCast()
        default: super.keyDown(with: event)
        }
    }

    /// ⌘V in the list goes into the note's text.
    @objc func paste(_ sender: Any?) {
        guard model.isEditable, model.mode.showsText else { return }
        _ = makeFirstResponder(model.editor.view)
        model.editor.view.paste(sender)
    }
}
