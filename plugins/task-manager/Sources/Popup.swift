import SwiftUI

/// What opens under a field: a choice, or a calendar. In the window's own look, unlike a system menu.
@MainActor
final class Popup: NSPanel {
    private(set) static var current: Popup?
    /// Gets a key before the field in here does. `true`: it was for the rows.
    var keys: ((NSEvent) -> Bool)?
    private weak var anchor: NSView?
    /// A list is as wide as its field, but for a narrow one.
    var listWidth: CGFloat { anchor.map { $0.bounds.width >= 200 ? $0.bounds.width : 236 } ?? 236 }
    private var monitor: Any?
    private var watches = [NSObjectProtocol]()
    private let closed: () -> Void

    static func show<Content: View>(from anchor: NSView, _ model: TasksModel, _ content: Content, closed: @escaping () -> Void) {
        current?.close()
        guard let window = anchor.window else { return closed() }
        model.leaveField()
        let popup = Popup(anchor, model, content, closed)
        window.addChildWindow(popup, ordered: .above)
        popup.makeKeyAndOrderFront(nil)
    }

    private init<Content: View>(_ anchor: NSView, _ model: TasksModel, _ content: Content, _ closed: @escaping () -> Void) {
        self.anchor = anchor
        self.closed = closed
        super.init(contentRect: NSRect(x: 0, y: 0, width: 200, height: 100), styleMask: [.borderless, .nonactivatingPanel], backing: .buffered, defer: false)
        // Its content asks for it as soon as it is there.
        Popup.current = self
        isReleasedWhenClosed = false
        isOpaque = false
        backgroundColor = .clear
        hasShadow = true
        acceptsMouseMovedEvents = true
        animationBehavior = .none
        appearance = NSAppearance(named: model.look.isDark ? .darkAqua : .aqua)
        let look = model.look, shape = RoundedRectangle(cornerRadius: 10, style: .continuous)
        let root = NSHostingView(rootView: content.font(look.font()).foregroundColor(look.text.ui).fixedSize()
            .background(shape.fill(look.raised.ui)).overlay(shape.strokeBorder(look.line.ui)).clipShape(shape)
            .background(GeometryReader { space in Color.clear.onChange(of: space.size) { [weak self] in self?.fit($0) } })
            .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top).environmentObject(model))
        let size = root.fittingSize
        root.sizingOptions = []
        contentView = root
        fit(size)
        // A click elsewhere closes it and still does what it is for; one on the same field only closes it.
        monitor = NSEvent.addLocalMonitorForEvents(matching: [.leftMouseDown, .rightMouseDown, .scrollWheel]) { [weak self] event in
            let isTaken = MainActor.assumeIsolated {
                guard let self, event.window !== self else { return false }
                let isSame = event.type == .leftMouseDown && self.anchor.map { event.window === $0.window && $0.bounds.contains($0.convert(event.locationInWindow, from: nil)) } ?? false
                self.close()
                return isSame
            }
            return isTaken ? nil : event
        }
        let center = NotificationCenter.default
        for (name, object) in [(NSApplication.didResignActiveNotification, nil), (NSWindow.didResizeNotification, anchor.window)] as [(Notification.Name, NSWindow?)] {
            watches.append(center.addObserver(forName: name, object: object, queue: .main) { [weak self] _ in MainActor.assumeIsolated { self?.close() } })
        }
    }

    override var canBecomeKey: Bool { true }

    /// Below the field, or above it where the screen ends.
    private func fit(_ size: NSSize) {
        guard let anchor, let window = anchor.window, size.width > 0 else { return }
        let field = window.convertToScreen(anchor.convert(anchor.bounds, to: nil)), screen = window.screen?.visibleFrame ?? field
        let isAbove = window.screen != nil && field.minY - 4 - size.height < screen.minY && field.maxY + 4 + size.height <= screen.maxY
        let x = max(min(field.minX, max(window.frame.maxX - 12, field.minX + 60) - size.width), window.frame.minX)
        setFrame(NSRect(x: x.rounded(), y: (isAbove ? field.maxY + 4 : field.minY - 4 - size.height).rounded(), width: size.width, height: size.height), display: true)
        invalidateShadow()
    }

    override func close() {
        guard Popup.current === self else { return }
        Popup.current = nil
        if let monitor { NSEvent.removeMonitor(monitor) }
        watches.forEach(NotificationCenter.default.removeObserver)
        let window = parent
        window?.removeChildWindow(self)
        // Its views go now, and with them the pointer they asked for.
        contentView = nil
        super.close()
        if NSApp.isActive { window?.makeKey() }
        closed()
    }

    override func sendEvent(_ event: NSEvent) {
        if event.type == .keyDown {
            // While a letter is being composed (Vietnamese, Chinese…), the keys are for that.
            let isComposing = (firstResponder as? NSTextView)?.hasMarkedText() ?? false
            if !isComposing {
                if event.keyCode == 53 { return close() }
                if keys?(event) == true { return }
            }
        }
        super.sendEvent(event)
        if [.mouseMoved, .leftMouseDown, .leftMouseUp, .mouseEntered, .mouseExited, .cursorUpdate].contains(event.type) { Pointer.shared.apply() }
    }

    /// A key nothing in here is for makes no sound.
    override func keyDown(with event: NSEvent) {}
}
