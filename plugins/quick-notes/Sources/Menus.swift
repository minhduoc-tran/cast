import AppKit

/// A menu item that carries its own work.
final class WorkItem: NSMenuItem {
    private let work: @MainActor () -> Void
    init(_ title: String, _ image: NSImage?, depth: Int = 0, isOn: Bool = false, _ work: @escaping @MainActor () -> Void) {
        self.work = work
        super.init(title: title, action: #selector(run), keyEquivalent: "")
        target = self
        self.image = image
        indentationLevel = min(depth, 15)
        state = isOn ? .on : .off
    }
    required init(coder: NSCoder) { fatalError("not used") }
    @objc private func run() { MainActor.assumeIsolated { work() } }
}

/// The menus that pick from a list: the open note's notebook and status, and where a notebook goes.
extension NotesModel {
    private func pop(_ items: [NSMenuItem], under key: Anchors.Key) {
        guard let view = anchors[key], view.window != nil else { return }
        popup = nil
        let menu = NSMenu()
        menu.autoenablesItems = false
        menu.font = theme.nsFont(theme.size)
        menu.appearance = NSAppearance(named: theme.isDark ? .darkAqua : .aqua)
        items.forEach(menu.addItem)
        menu.popUp(positioning: nil, at: NSPoint(x: 0, y: view.isFlipped ? view.bounds.height + 4 : -4), in: view)
    }

    private func image(_ glyph: Glyph) -> NSImage { glyph.image(15, theme.muted) }

    /// ⌘⇧M: the notebook the open note is in.
    func chooseNotebook() {
        guard let note = open, note.deleted == nil else { return }
        let inbox = WorkItem(strings.inbox, image(.inbox), isOn: note.notebook == nil) { self.move(note: note.id, to: nil) }
        pop([inbox] + notebooks.tree().map { row in
            WorkItem(row.notebook.name, image(NotebookIcons.glyph(row.notebook.icon)), depth: row.depth, isOn: note.notebook == row.id) {
                self.move(note: note.id, to: row.id)
            }
        }, under: .notebook)
    }

    /// ⌘⇧S: its status.
    func chooseStatus() {
        guard let note = open, note.deleted == nil else { return }
        let none = WorkItem(strings.statusNames[0], Glyph.status(0).image(15, theme.muted), isOn: note.status == 0) { self.setStatus(0) }
        pop([none] + statuses.map { status in
            WorkItem(name(status), mark(status), isOn: note.status == status.id) { self.setStatus(status.id) }
        }, under: .status)
    }

    private func mark(_ status: Status) -> NSImage {
        let color = color(status)
        guard !status.builtin else { return Glyph.status(status.id).image(15, color) }
        return NSImage(size: NSSize(width: 15, height: 15), flipped: false) { rect in
            color.setFill()
            NSBezierPath(ovalIn: rect.insetBy(dx: 2.5, dy: 2.5)).fill()
            return true
        }
    }

    /// The notebook a notebook goes into.
    func chooseParent(of notebook: Notebook) {
        let top = WorkItem(strings.topLevel, image(.arrowUp), isOn: notebook.parent == nil) { self.move(notebook: notebook.id, to: nil) }
        top.isEnabled = notebooks.canMove(notebook.id, to: nil)
        pop([top] + notebooks.tree().map { row in
            let item = WorkItem(row.notebook.name, image(NotebookIcons.glyph(row.notebook.icon)), depth: row.depth, isOn: notebook.parent == row.id) {
                self.move(notebook: notebook.id, to: row.id)
            }
            item.isEnabled = notebooks.canMove(notebook.id, to: row.id)
            return item
        }, under: .row(notebook.id))
    }
}

extension EditorController {
    /// What the caret's table can have done to it; `nil` outside one.
    func tableItems() -> [NSMenuItem]? {
        let caret = view.selectedRange()
        guard let model, view.isEditable, !view.hasMarkedText(),
              let table = ((try? Core.ask("formatState", ["text": text, "sel": [caret.location, caret.length]], as: FormatBar.State.self)) ?? nil)?.table else { return nil }
        return FormatCommand.cells.filter { $0.isPossible(in: table) }.map { command in
            let item = WorkItem(command.title(model.strings), nil) { [weak self] in self?.format(command) }
            (item.keyEquivalent, item.keyEquivalentModifierMask) = command.key
            return item
        }
    }
}
