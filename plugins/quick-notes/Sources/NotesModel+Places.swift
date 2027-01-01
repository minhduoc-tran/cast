import SwiftUI

/// A name being typed in the navigation column.
struct Draft {
    enum Target: Hashable { case newNotebook(Int?), notebook(Int), newTag, tag(Int), newStatus, status(Int) }
    let target: Target
    var name: String
    var invalid = false
    var icon: String?
}

enum Dragged: Equatable { case note(Int, from: Int?), notebook(Int) }

/// Filters, notebooks, tags, statuses and the Trash.
extension NotesModel {
    // MARK: Where the list looks

    func show(_ new: Filter) {
        draft = nil
        popup = nil
        filter = new
        if case .notebook(let id) = new { notebooksOpen = true; collapsed.subtract(notebooks.ancestors(id)) }
        refresh()
        reselect()
    }

    /// A notebook or tag clicked on a note: only its notes are listed; clicked again, all of them.
    func toggleFilter(_ place: Filter, from id: Int) {
        select(id)
        show(filter == place ? .all : place)
        focusList()
    }
    func filterTip(_ place: Filter, _ name: String) -> String {
        filter == place ? strings.clearFilter : strings.fill(strings.filterBy, name)
    }

    var filterTitle: String {
        switch filter {
        case .all: return strings.allNotes
        case .inbox: return strings.inbox
        case .trash: return strings.trash
        case .notebook(let id): return notebooks.first { $0.id == id }?.name ?? strings.allNotes
        case .status(let id): return status(id).map(name) ?? strings.status
        case .tag(let id): return tags.first { $0.id == id }?.name ?? strings.tags
        }
    }

    var filterGlyph: Glyph {
        switch filter {
        case .all: return .allNotes
        case .inbox: return .inbox
        case .trash: return .trash
        case .notebook(let id): return glyph(ofNotebook: id)
        case .status(let id): return .status(id)
        case .tag: return .tag
        }
    }

    func glyph(ofNotebook id: Int?) -> Glyph {
        guard let id else { return .inbox }
        return NotebookIcons.glyph(notebooks.first { $0.id == id }?.icon)
    }

    /// `Work/Cast`.
    func path(ofNotebook id: Int?) -> String {
        guard let id else { return strings.inbox }
        return ([id] + notebooks.ancestors(id)).reversed().compactMap { id in notebooks.first { $0.id == id }?.name }.joined(separator: "/")
    }

    func stepHistory(back: Bool) {
        flush()
        guard let id = history.step(back: back, alive: { id in notes.contains { $0.id == id && $0.deleted == nil } }) else { return }
        reveal(id)
        select(id, .history)
    }

    func openLinked(_ id: Int) {
        guard let note = note(id), note.deleted == nil else { return }
        reveal(id)
        select(id)
    }

    /// Goes to the note's own notebook when the list does not show it.
    private func reveal(_ id: Int) {
        guard let note = note(id), !visible.contains(where: { $0.id == id }) else { return }
        query = ""
        if !visible.contains(where: { $0.id == id }) { show(note.notebook.map(Filter.notebook) ?? .inbox) }
    }

    func toggleNav() {
        if listCollapsed { listCollapsed = false; navCollapsed = false; return }
        navCollapsed.toggle()
        if navCollapsed { draft = nil }
    }

    func toggleList() {
        popup = nil
        listCollapsed.toggle()
        if listCollapsed { focusEditor() }
    }

    // MARK: The open note's place, status and tags

    private func patch(_ id: Int, _ change: (inout Note) -> Void) {
        guard let at = notes.firstIndex(where: { $0.id == id }) else { return }
        change(&notes[at])
        refresh()
    }

    func togglePin() {
        guard let note = open, note.deleted == nil else { return }
        guard attempt({ try Core.run("pin", ["id": note.id, "on": !note.pinned]) }) != nil else { return }
        patch(note.id) { $0.pinned.toggle() }
    }

    func move(note id: Int, to notebook: Int?) {
        keepPlace(of: id) {
            guard attempt({ try Core.run("file", ["id": id, "notebook": notebook]) }) != nil else { return }
            patch(id) { $0.notebook = notebook }
        }
    }

    /// When `change` takes the open note off the list, the one after it opens.
    private func keepPlace(of id: Int, _ change: () -> Void) {
        let listed = visible.map(\.id)
        change()
        guard openID == id, listed.contains(id), !visible.contains(where: { $0.id == id }) else { return }
        if let next = neighbour(of: id, in: listed) { select(next, .auto) } else { reselect() }
    }

    func setStatus(_ status: Int) { if let openID { set(status, of: openID) } }
    /// Dropped on a status: the list it was dragged from is looked at, so it may leave it.
    func setStatus(_ status: Int, of id: Int) { keepPlace(of: id) { set(status, of: id) } }
    private func set(_ status: Int, of id: Int) {
        guard let note = note(id), note.deleted == nil else { return }
        guard attempt({ try Core.run("status", ["id": id, "status": status]) }) != nil else { return }
        patch(id) { $0.status = status }
    }

    func toggleTag(_ tag: Int) { if let openID { toggleTag(tag, of: openID) } }
    func toggleTag(_ tag: Int, of id: Int) {
        guard let note = note(id), note.deleted == nil else { return }
        let on = !note.tags.contains(tag)
        guard attempt({ try Core.run("tag", ["id": id, "tag": tag, "on": on]) }) != nil else { return }
        patch(id) { if on { $0.tags.append(tag) } else { $0.tags.removeAll { $0 == tag } } }
    }

    /// Dropped on the Trash, where it can be restored from: no question.
    func trash(note id: Int) {
        flush()
        guard !isDirty, note(id)?.deleted == nil else { return }
        if id == openID { return remove(id, "trash") }
        guard attempt({ try Core.run("trash", ["id": id]) }) != nil else { return }
        history.forget(id)
        reload()
    }

    /// Tags the open note with `name`, made if there is no such tag.
    func tagOpenNote(named name: String) {
        if let tag = tags.first(where: { $0.name.lowercased() == name.lowercased() }) { return toggleTag(tag.id) }
        guard let id = attempt({ try Core.ask("createTag", ["name": name], as: Int.self) }) ?? nil else { return }
        reload()
        toggleTag(id)
    }

    private func neighbour(of id: Int, in listed: [Int]) -> Int? {
        guard let at = listed.firstIndex(of: id) else { return listed.first }
        return at + 1 < listed.count ? listed[at + 1] : at > 0 ? listed[at - 1] : nil
    }

    // MARK: Statuses' names and marks

    func status(_ id: Int) -> Status? { id == 0 ? nil : statuses.first { $0.id == id } }
    /// The built-in ones are named in the window's language until they are renamed.
    func name(_ status: Status) -> String {
        status.name.isEmpty && strings.statusNames.indices.contains(status.id) ? strings.statusNames[status.id] : status.name
    }
    func color(_ status: Status) -> NSColor {
        status.builtin ? Theme.statusColors[min(status.id, 4)] : Theme.tagColor(status.color ?? 0)
    }

    // MARK: Names typed in the navigation column

    func begin(_ target: Draft.Target, _ name: String = "") {
        popup = nil
        navCollapsed = false
        listCollapsed = false
        switch target {
        case .newNotebook(let parent):
            notebooksOpen = true
            if let parent { collapsed.remove(parent) }
        case .newTag: tagsOpen = true
        case .newStatus: statusOpen = true
        default: break
        }
        draft = Draft(target: target, name: name)
        focusSoon(.draft)
    }

    func cancelDraft() {
        draft = nil
        focusList()
    }

    func commitDraft() {
        guard let draft else { return }
        let name = draft.name.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !name.isEmpty, !isTaken(name, draft.target) else { self.draft?.invalid = true; return }
        let made: Int?? = attempt {
            switch draft.target {
            case .newNotebook(let parent): return try Core.ask("createNotebook", ["name": name, "parent": parent, "icon": draft.icon], as: Int.self)
            case .newTag: _ = try Core.ask("createTag", ["name": name], as: Int.self)
            case .newStatus: _ = try Core.ask("createStatus", ["name": name], as: Int.self)
            case .notebook(let id): try Core.run("renameNotebook", ["id": id, "name": name])
            case .tag(let id): try Core.run("renameTag", ["id": id, "name": name])
            case .status(let id): try Core.run("renameStatus", ["id": id, "name": name])
            }
            return nil
        }
        guard let made else { self.draft?.invalid = true; return }
        self.draft = nil
        reload()
        focusList()
        if let made { show(.notebook(made)) }
    }

    private func isTaken(_ name: String, _ target: Draft.Target) -> Bool {
        let lower = name.lowercased()
        func tagTaken(_ except: Int?) -> Bool { tags.contains { $0.id != except && $0.name.lowercased() == lower } }
        func statusTaken(_ except: Int?) -> Bool { statuses.contains { $0.id != except && self.name($0).lowercased() == lower } }
        switch target {
        case .newNotebook(let parent): return notebooks.isTaken(name, in: parent)
        case .notebook(let id): return notebooks.isTaken(name, in: notebooks.first { $0.id == id }?.parent, except: id)
        case .newTag: return tagTaken(nil)
        case .tag(let id): return tagTaken(id)
        case .newStatus: return statusTaken(nil)
        case .status(let id): return statusTaken(id)
        }
    }

    // MARK: Changing notebooks, tags and statuses

    /// Reads the library again and keeps the window where it is.
    func reload() {
        flush()
        // Not saved: a newer revision under older text would hide what someone else wrote.
        guard !isDirty, let library = attempt({ try Core.ask("list", as: Library.self) }) ?? nil else { return }
        (notes, notebooks, tags, statuses) = (library.notes, library.notebooks, library.tags, library.statuses)
        collapsed.formIntersection(notebooks.map(\.id))
        followOpen()
        refresh()
    }

    private func change(_ op: String, _ fields: [String: Any?]) {
        popup = nil
        guard attempt({ try Core.run(op, fields) }) != nil else { return }
        reload()
    }

    func setIcon(_ key: String, of notebook: Int?) {
        let key = key == NotebookIcons.defaultKey ? nil : key
        if let notebook { return change("notebookIcon", ["id": notebook, "icon": key]) }
        popup = nil
        draft?.icon = key
        focusSoon(.draft)
    }

    func move(notebook id: Int, to parent: Int?) {
        guard notebooks.canMove(id, to: parent) else { return }
        change("moveNotebook", ["id": id, "parent": parent])
        if let parent { collapsed.remove(parent) }
        reselect()
    }

    func setColor(_ color: Int, ofTag id: Int) { change("tagColor", ["id": id, "color": color]) }
    func setColor(_ color: Int, ofStatus id: Int) { change("statusColor", ["id": id, "color": color]) }

    // MARK: Deleting

    enum Deletion { case notebook(Notebook), tag(Tag), status(Status), note(Note), forever(Note), trash }

    /// ⌘⌫: to the Trash, or out of it for good. A blank note goes without a question.
    func deleteOpen() {
        flush()
        guard !isDirty, let note = open else { return }
        if note.deleted != nil { return ask(.forever(note)) }
        if note.isBlank { return remove(note.id, "delete") }
        ask(.note(note))
    }

    func ask(_ what: Deletion) {
        guard let window, window.attachedSheet == nil else { return }
        popup = nil
        let alert = NSAlert(), title = { (note: Note) in note.title.trimmingCharacters(in: .whitespaces).isEmpty ? self.strings.untitled : note.title }
        var button = strings.deleteButton
        switch what {
        case .notebook(let it): (alert.messageText, alert.informativeText) = (strings.fill(strings.askDeleteNotebook, it.name), strings.askDeleteNotebookDetail)
        case .tag(let it): (alert.messageText, alert.informativeText) = (strings.fill(strings.askDeleteTag, it.name), strings.askDeleteTagDetail)
        case .status(let it): (alert.messageText, alert.informativeText) = (strings.fill(strings.askDeleteStatus, name(it)), strings.askDeleteStatusDetail)
        case .note(let it): (alert.messageText, alert.informativeText, button) = (strings.fill(strings.askMoveToTrash, title(it)), strings.askMoveToTrashDetail, strings.deleteTooltip)
        case .forever(let it): (alert.messageText, alert.informativeText) = (strings.fill(strings.askDeletePermanently, title(it)), strings.cannotUndo)
        case .trash: (alert.messageText, alert.informativeText, button) = (strings.askEmptyTrash, strings.fill(strings.askEmptyTrashDetail, counts.trash), strings.emptyTrash)
        }
        // What can be undone is one Enter away; the rest has to be meant.
        let confirm = alert.addButton(withTitle: button)
        if case .note = what {} else { confirm.hasDestructiveAction = true }
        alert.addButton(withTitle: strings.cancelButton).keyEquivalent = "\u{1b}"
        alert.beginSheetModal(for: window) { answer in
            if answer == .alertFirstButtonReturn { MainActor.assumeIsolated { self.delete(what) } }
        }
    }

    func delete(_ what: Deletion) {
        switch what {
        case .note(let note): if self.note(note.id)?.deleted == nil { remove(note.id, "trash") }
        case .forever(let note): if self.note(note.id)?.deleted != nil { remove(note.id, "delete") }
        case .trash:
            guard attempt({ try Core.run("emptyTrash") }) != nil else { return }
            notes.filter { $0.deleted != nil }.forEach { history.forget($0.id) }
            reload()
            reselect()
        case .notebook(let it): forget(.notebook(it.id), "deleteNotebook", it.id)
        case .tag(let it): forget(.tag(it.id), "deleteTag", it.id)
        case .status(let it): forget(.status(it.id), "deleteStatus", it.id)
        }
    }

    private func forget(_ place: Filter, _ op: String, _ id: Int) {
        change(op, ["id": id])
        // The shown notebook may have been inside the deleted one.
        if case .notebook(let shown) = filter, !notebooks.contains(where: { $0.id == shown }) { return show(.all) }
        if filter == place { show(.all) } else { reselect() }
    }

    func restoreOpen() { if let id = openID { remove(id, "restore") } }

    /// Takes the note off the list it is in and opens the one after it.
    private func remove(_ id: Int, _ op: String) {
        let listed = visible.map(\.id)
        guard attempt({ try Core.run(op, ["id": id]) }) != nil else { return }
        history.forget(id)
        let next = neighbour(of: id, in: listed)
        closeOpen()
        reload()
        if let next { select(next, .auto) } else { reselect() }
        focusList()
    }
}
