import SwiftUI

/// Keep the drag destination alive while the view changes from compact to expanded.
final class NotchHost: NSHostingView<NotchView> {
    weak var controller: PanelController?
    private var tracking: NSTrackingArea?

    override func updateTrackingAreas() {
        super.updateTrackingAreas()
        if let tracking { removeTrackingArea(tracking) }
        let area = NSTrackingArea(rect: .zero, options: [.mouseEnteredAndExited, .activeAlways, .inVisibleRect],
                                  owner: self, userInfo: nil)
        addTrackingArea(area)
        tracking = area
    }

    override func acceptsFirstMouse(for event: NSEvent?) -> Bool { true }
    override func mouseEntered(with event: NSEvent) { controller?.enter() }
    override func mouseExited(with event: NSEvent) { controller?.leave() }
    override func rightMouseDown(with event: NSEvent) { controller?.menu(event, in: self) }

    override func draggingEntered(_ sender: NSDraggingInfo) -> NSDragOperation {
        // AppKit supplies a source only for in-process drags. Never replace the
        // file row being dragged out of this app with our drop target.
        guard sender.draggingSource == nil,
              sender.draggingPasteboard.availableType(from: [.fileURL]) != nil,
              controller?.takesFiles == true else { return [] }
        controller?.dragIn()
        return .copy
    }

    override func draggingUpdated(_ sender: NSDraggingInfo) -> NSDragOperation {
        controller?.model.targeted == true ? .copy : []
    }

    override func draggingExited(_ sender: NSDraggingInfo?) { controller?.dragOut() }
    override func prepareForDragOperation(_ sender: NSDraggingInfo) -> Bool { controller?.model.targeted == true }
    override func performDragOperation(_ sender: NSDraggingInfo) -> Bool {
        let urls = Self.files(on: sender.draggingPasteboard)
        controller?.dragOut(urls)
        return !urls.isEmpty
    }

    static func files(on pasteboard: NSPasteboard) -> [URL] {
        pasteboard.readObjects(forClasses: [NSURL.self], options: [.urlReadingFileURLsOnly: true]) as? [URL] ?? []
    }
}

@MainActor
final class PanelController {
    let model: Notch
    let panel: NSPanel
    private var pending: Task<Void, Never>?
    private var shrinking: Task<Void, Never>?
    private var reading: Task<Void, Never>?
    private var previousPage: Page?
    private var menuShowing = false
    private var settings: SettingsWindow?

    var takesFiles: Bool { model.preferences.shows(.files) || model.expanded && model.page == .shelf }

    init(placement: Placement, preferences: Preferences = Preferences()) {
        model = Notch(placement: placement, preferences: preferences)
        panel = NSPanel(contentRect: model.frame, styleMask: [.nonactivatingPanel, .borderless],
                        backing: .buffered, defer: false)
        panel.isOpaque = false
        panel.backgroundColor = .clear
        panel.hidesOnDeactivate = false
        panel.hasShadow = false
        panel.isMovable = false
        panel.isReleasedWhenClosed = false
        panel.level = NSWindow.Level(rawValue: NSWindow.Level.statusBar.rawValue + 1)
        panel.collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary, .stationary, .ignoresCycle]
        let host = NotchHost(rootView: NotchView(model: model))
        host.sizingOptions = []
        host.controller = self
        panel.contentView = host
        host.registerForDraggedTypes([.fileURL])
        model.resized = { [weak self] in self?.layout() }
        model.open = { [weak self] in self?.show() }
        model.collapse = { [weak self] in self?.close() }
        model.select = { [weak self] in self?.turn(to: $0) }
        model.settings = { [weak self] in self?.openSettings() }
        model.changed = { [weak self] in
            guard let self else { return }
            layout()
            watchLimits()
        }
        model.completed = { [weak self] in
            if self?.model.preferences.sound == true { NSSound(named: "Glass")?.play() }
            if self?.model.targeted == false { self?.show(.focus) }
        }
        watchLimits()
    }

    func layout() {
        shrinking?.cancel()
        if panel.frame != model.frame { panel.setFrame(model.frame, display: true) }
        if !panel.isVisible { panel.orderFrontRegardless() }
    }

    func move(to placement: Placement) {
        model.placement = placement
        layout()
        if model.expanded { leave() }
    }

    private static let duration = 0.42

    private var animation: Animation? {
        NSWorkspace.shared.accessibilityDisplayShouldReduceMotion ? nil : .spring(response: 0.36, dampingFraction: 0.92)
    }

    /// Give the window room for both shapes before anything moves, then trim it to the new shape at the end.
    /// Resizing it together with the animation made the pill jump to the middle of the larger window first.
    private func morph(expanded: Bool, page: Page) {
        shrinking?.cancel()
        let room = panel.frame.union(model.frame(expanded: expanded, page: page))
        if panel.frame != room {
            panel.setFrame(room, display: true)
            panel.contentView?.layoutSubtreeIfNeeded()
        }
        withAnimation(animation) {
            model.expanded = expanded
            model.page = page
        }
        shrinking = Task { [weak self] in
            try? await Task.sleep(nanoseconds: UInt64(Self.duration * 1_000_000_000))
            guard let self, !Task.isCancelled else { return }
            layout()
        }
    }

    private func after(_ seconds: Double, perform action: @escaping (PanelController) -> Void) {
        pending?.cancel()
        pending = Task { [weak self] in
            try? await Task.sleep(nanoseconds: UInt64(seconds * 1_000_000_000))
            guard let self, !Task.isCancelled else { return }
            action(self)
        }
    }

    private var inside: Bool { model.frame.contains(NSEvent.mouseLocation) }

    func enter() {
        guard !menuShowing else { return }
        if model.expanded { pending?.cancel() }
        else if model.preferences.hover { after(model.preferences.delay) { if $0.inside { $0.show() } } }
    }

    func leave(delay: Double = 0.38) {
        guard !menuShowing, !model.targeted else { return }
        after(delay) {
            if !$0.inside && !$0.model.pinned && !$0.model.targeted { $0.close() }
        }
    }

    func show(_ page: Page? = nil) {
        pending?.cancel()
        if !model.expanded {
            morph(expanded: true, page: page ?? .overview)
            watchLimits()
        } else if let page { turn(to: page) }
        if !inside { leave(delay: 4) }
    }

    func close() {
        pending?.cancel()
        guard model.expanded else { return }
        model.pinned = false
        morph(expanded: false, page: model.page)
    }

    /// Reread while the panel is open or the pill shows the limits. Otherwise nothing runs.
    private func watchLimits() {
        reading?.cancel()
        reading = Task { [weak self] in
            while !Task.isCancelled, let model = self?.model, (model.expanded || self?.settings != nil) && model.preferences.shows(.codex)
                    || model.preferences.pin(of: .codex) != nil {
                let limits = await Task.detached(priority: .utility) { CodexLimits.read() }.value
                guard !Task.isCancelled else { return }
                model.show(limits)
                try? await Task.sleep(nanoseconds: model.expanded ? 20_000_000_000 : 60_000_000_000)
            }
        }
    }

    private func turn(to page: Page) {
        if page != model.page { morph(expanded: true, page: page) }
    }

    func dragIn() {
        if !model.targeted { previousPage = model.page }
        model.targeted = true
        // Grow only: a panel shrinking away from the pointer would end the drag.
        show(model.expanded && model.page == .shelf ? .shelf : .overview)
    }

    func dragOut(_ urls: [URL] = []) {
        guard model.targeted else { return }
        model.targeted = false
        if !urls.isEmpty { model.add(urls) }
        else if let previousPage, model.expanded { turn(to: previousPage) }
        previousPage = nil
        leave(delay: urls.isEmpty ? 0.38 : 1.5)
    }

    func menu(_ event: NSEvent, in view: NSView) {
        menuShowing = true
        pending?.cancel()
        let menu = NSMenu()
        let item = menu.addItem(withTitle: "Open on Hover", action: #selector(toggleHover), keyEquivalent: "")
        item.target = self
        item.state = model.preferences.hover ? .on : .off
        for (title, widget) in [("Show Time", Widget.clock), ("Show Battery", .battery)] {
            let choice = menu.addItem(withTitle: title, action: #selector(toggleInPill), keyEquivalent: "")
            choice.target = self
            choice.representedObject = widget.rawValue
            choice.state = model.preferences[inPill: widget] ? .on : .off
        }
        menu.addItem(.separator())
        for side in [Side.left, .right] {
            let pins = NSMenu()
            for widget in [nil] + model.preferences.order.map(Optional.some) {
                let choice = pins.addItem(withTitle: widget?.name ?? "Nothing", action: #selector(pin), keyEquivalent: "")
                choice.target = self
                choice.representedObject = [side.rawValue, widget?.rawValue ?? ""]
                choice.state = model.preferences.pinned(side) == widget ? .on : .off
            }
            menu.addItem(withTitle: "Pin \(side.rawValue.capitalized)", action: nil, keyEquivalent: "").submenu = pins
        }
        menu.addItem(withTitle: "Settings…", action: #selector(openSettings), keyEquivalent: "").target = self
        menu.addItem(.separator())
        menu.addItem(withTitle: "Quit Cast Notch", action: #selector(NSApplication.terminate(_:)), keyEquivalent: "")
            .target = NSApp
        NSMenu.popUpContextMenu(menu, with: event, for: view)
        menuShowing = false
        leave()
    }

    @objc private func toggleInPill(_ item: NSMenuItem) {
        guard let widget = (item.representedObject as? String).flatMap(Widget.init) else { return }
        model.preferences[inPill: widget].toggle()
    }

    @objc private func pin(_ item: NSMenuItem) {
        guard let choice = item.representedObject as? [String], let side = Side(rawValue: choice[0]) else { return }
        model.preferences.pin(Widget(rawValue: choice[1]), at: side)
    }

    @objc private func toggleHover() { model.preferences.hover.toggle() }

    /// The window has its own preview, so get the panel out of its way.
    @objc private func openSettings() {
        if settings == nil {
            let window = SettingsWindow(model: model)
            settings = window
            window.closed = { [weak self] in self?.settings = nil }
        }
        close()
        watchLimits()
        NSApp.activate(ignoringOtherApps: true)
        settings?.makeKeyAndOrderFront(nil)
        settings?.makeFirstResponder(nil)
    }
}
