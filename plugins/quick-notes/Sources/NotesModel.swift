import SwiftUI

enum EditorMode: String, CaseIterable { case edit, split, preview
    var showsText: Bool { self != .preview }
    var showsPreview: Bool { self != .edit }
    var next: EditorMode { self == .edit ? .split : self == .split ? .preview : .edit }
}

/// The popovers with something to type or pick from a grid; plain lists are menus (`Menus.swift`).
enum Popup: Hashable { case tags, icons(Int?), tagColor(Int), statusColor(Int) }

/// The library as the window shows it, and everything the window can do to it. The store is the
/// truth: each change is written first, then mirrored here.
@MainActor
final class NotesModel: ObservableObject {
    @Published private(set) var theme: Theme
    @Published private(set) var strings: Strings
    @Published var notes: [Note] = []
    @Published var notebooks: [Notebook] = []
    @Published var tags: [Tag] = []
    @Published var statuses: [Status] = []
    /// What the list shows, and how many notes each place holds (see `refresh`).
    @Published private(set) var visible: [Note] = []
    @Published private(set) var counts = NavCounts()

    @Published var filter = Filter.all
    @Published var query = "" { didSet { if query != oldValue { refresh(); reselect() } } }
    @Published private(set) var openID: Int?
    @Published var title = ""
    @Published var history = History()

    @Published var navCollapsed = false
    @Published var listCollapsed = false
    @Published var listWidth: CGFloat?
    @Published var navWidth: CGFloat?
    @Published var collapsed: Set<Int> = []
    @Published var notebooksOpen = true
    @Published var statusOpen = true
    @Published var tagsOpen = true
    @Published var mode = EditorMode.edit
    @Published var popup: Popup?
    @Published var draft: Draft?
    /// No text or field has the keys, so ↑↓, Enter and ⌘⌫ act on the list.
    @Published var listHasKeys = false
    /// Of those, the ones the left column has taken (see `goLeft`).
    @Published var navHasKeys = false
    @Published var problem: String?
    var dragged: Dragged?
    /// Where it would land.
    @Published var dropPlace: DropPlace?

    let folder: URL
    let editor = EditorController()
    let preview = PreviewController()
    lazy var find = FindModel(self)
    /// Where the menus opened by a key appear.
    let anchors = Anchors()
    weak var window: NSWindow?

    private var folded: [Int: (Int, String)] = [:]
    private var dirty = false
    var isDirty: Bool { dirty }
    private var saveTimer: Timer?
    private var tick: Timer?
    private var version: Int?
    private var configDate: Date?

    init() throws {
        // A config.toml with a mistake in it must not keep the notes shut.
        let theme = try (try? Theme.load()) ?? Theme.load(defaults: true)
        self.theme = theme
        strings = theme.settings.vietnamese ? .vietnamese : .english
        folder = URL(fileURLWithPath: theme.settings.path).deletingLastPathComponent()
        configDate = Self.date(of: theme.settings.path)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        try Core.run("open", ["folder": folder.path])
        // Left by a crash before it could be dropped (a young one may be another Cast's).
        try? Core.run("dropEmpty")
        try load()
        editor.model = self
        preview.model = self
        tick = Timer.scheduledTimer(withTimeInterval: 1, repeats: true) { [weak self] _ in
            MainActor.assumeIsolated { self?.lookAround() }
        }
        if let first = visible.first { select(first.id, .auto) } else { create() }
    }

    // MARK: - Reading

    private func load() throws {
        guard let library = try Core.ask("list", as: Library.self) else { return }
        version = library.version
        (notes, notebooks, tags, statuses) = (library.notes, library.notebooks, library.tags, library.statuses)
        switch filter {
        case .notebook(let id) where !notebooks.contains { $0.id == id }: filter = .all
        case .tag(let id) where !tags.contains { $0.id == id }: filter = .all
        case .status(let id) where !statuses.contains { $0.id == id }: filter = .all
        default: break
        }
        refresh()
    }

    /// Works out again what is listed and counted; after any change to notes, places or the search.
    func refresh() {
        let scope: Set<Int>
        if case .notebook(let id) = filter { scope = notebooks.subtree(id) } else { scope = [] }
        let wanted = fold(query.trimmingCharacters(in: .whitespaces))
        let kept = notes.filter { filter.contains($0, scope) && (wanted.isEmpty || searchable($0).contains(wanted)) }
        visible = filter == .trash
            ? kept.sorted { ($0.deleted ?? 0) > ($1.deleted ?? 0) }
            : kept.filter(\.pinned) + kept.filter { !$0.pinned }
        counts = NavCounts(notes, notebooks)
    }

    private func searchable(_ note: Note) -> String {
        if let (revision, text) = folded[note.id], revision == note.revision { return text }
        let text = fold(note.title + "\u{0}" + note.body)
        folded[note.id] = (note.revision, text)
        return text
    }

    /// Once a second: another Cast (or an assistant through its MCP server) wrote a note, or the
    /// theme was changed in Cast's settings.
    private func lookAround() {
        followSettings()
        if dirty { if saveTimer == nil { flush() }; return }
        guard let now = try? Core.ask("version", as: Int.self), now != version, (try? load()) != nil else { return }
        followOpen()
        reselect()
    }

    /// Shows the open note as the library has it now.
    func followOpen() {
        guard let note = open else { return }
        if title != note.title { title = note.title }
        editor.follow(note.body)
        if preview.isShown { preview.show(note.body) }
    }

    private func followSettings() {
        let date = Self.date(of: theme.settings.path)
        guard date != configDate else { return }
        configDate = date
        // Half-written or broken: keep the theme there is.
        guard let new = try? Theme.load(), new != theme else { return }
        theme = new
        strings = new.settings.vietnamese ? .vietnamese : .english
        editor.dress()
        preview.dress()
        (window as? NotesPanel)?.dress(new)
    }

    private static func date(of path: String) -> Date? {
        (try? FileManager.default.attributesOfItem(atPath: path))?[.modificationDate] as? Date
    }

    // MARK: - The open note

    enum Cause { case user, history, auto }

    var open: Note? { openID.flatMap(note) }
    var isEditable: Bool { open.map { $0.deleted == nil } ?? false }
    func note(_ id: Int) -> Note? { notes.first { $0.id == id } }

    func select(_ id: Int, _ cause: Cause = .user) {
        guard openID != id, note(id) != nil, leave() else { return }
        dropIfBlank()
        guard let note = note(id) else { return }
        openID = id
        title = note.title
        editor.open(note.body, editable: note.deleted == nil)
        preview.show(note.body, fresh: true)
        find.refresh()
        if cause == .user { history.visit(id) } else { history.replace(id) }
    }

    /// Keeps the open note if it is still listed, else opens the first.
    func reselect() {
        if let openID, visible.contains(where: { $0.id == openID }) { return }
        if let first = visible.first { return select(first.id, .auto) }
        guard leave() else { return }
        dropIfBlank()
        openID = nil
        editor.open("", editable: false)
        find.refresh()
    }

    /// Saves the open note, with what an input method still holds, before another takes its place.
    /// `false`: it could not be saved, and must stay.
    private func leave() -> Bool {
        if editor.settle() { dirty = true }
        if let field = (anchors[.title] as? NSTextField)?.currentEditor() as? NSTextView, field.hasMarkedText() {
            field.unmarkText()
            field.inputContext?.discardMarkedText()
            title = field.string
            dirty = true
        }
        flush()
        if dirty, openID != nil { show(problem: strings.saveFailed); return false }
        return true
    }

    func step(_ by: Int) {
        guard !visible.isEmpty else { return }
        let at = visible.firstIndex { $0.id == openID }.map { min(max($0 + by, 0), visible.count - 1) } ?? 0
        select(visible[at].id)
    }

    func edited() {
        dirty = true
        saveTimer?.invalidate()
        saveTimer = Timer.scheduledTimer(withTimeInterval: 0.4, repeats: false) { [weak self] _ in
            MainActor.assumeIsolated { self?.flush() }
        }
    }

    /// Saves what was typed. A failed save stays to be tried again (see `lookAround`).
    func flush() {
        saveTimer?.invalidate()
        saveTimer = nil
        guard dirty, let id = openID, let at = notes.firstIndex(where: { $0.id == id }) else { return }
        dirty = false
        let note = notes[at], body = editor.text
        if preview.isShown { preview.show(body) }
        guard note.title != title || note.body != body else { return }
        struct Saved: Decodable { let note: Note; let copy: Note? }
        do {
            guard let saved = try Core.ask("save", [
                "id": id, "title": title, "body": body, "revision": note.revision, "suffix": strings.conflictedCopy,
                "created": note.created, "notebook": note.notebook, "pinned": note.pinned, "status": note.status, "tags": note.tags,
            ], as: Saved.self) else { return }
            notes.remove(at: at)
            if let copy = saved.copy { notes.insert(copy, at: 0) }
            notes.insert(saved.note, at: 0)
            // Deleted by another Cast meanwhile: it is a new note now.
            if saved.note.id != id {
                history.forget(id)
                history.replace(saved.note.id)
                openID = saved.note.id
            }
            refresh()
        } catch {
            NSLog("Quick Notes: could not save the note: %@", error.localizedDescription)
            dirty = true
        }
    }

    /// Leaving a note nothing was written in leaves nothing behind.
    func dropIfBlank() {
        guard let id = openID else { return }
        flush()
        // Not saved, it is only blank in the library.
        guard !dirty, let note = note(id), note.isBlank, note.deleted == nil else { return }
        // Written to by another Cast since: it stays, and is read again soon.
        guard attempt({ try Core.ask("deleteBlank", ["id": id], as: Bool.self) }) == true else { return }
        notes.removeAll { $0.id == id }
        history.forget(id)
        openID = nil
        refresh()
    }

    /// The open note is gone; what was typed in it is not saved again.
    func closeOpen() {
        saveTimer?.invalidate()
        saveTimer = nil
        dirty = false
        openID = nil
        editor.open("", editable: false)
        find.refresh()
    }

    func newNote() {
        if filter == .trash { show(.all) }
        guard leave() else { return }
        if !query.isEmpty { query = "" }
        if !(open?.isBlank == true && visible.contains { $0.id == openID }) { create() }
        focusTitle()
    }

    private func create() {
        var fields: [String: Any?] = [:]
        if case .notebook(let id) = filter { fields["notebook"] = id }
        guard var note = attempt({ try Core.ask("create", fields, as: Note.self) }) ?? nil else { return }
        // A note made under a status or tag gets it.
        if case .status(let id) = filter, attempt({ try Core.run("status", ["id": note.id, "status": id]) }) != nil { note.status = id }
        if case .tag(let id) = filter, attempt({ try Core.run("tag", ["id": note.id, "tag": id, "on": true]) }) != nil { note.tags = [id] }
        notes.insert(note, at: 0)
        refresh()
        select(note.id)
    }

    /// Runs a store call; a failure is logged and shown for a moment, and nothing is mirrored.
    @discardableResult func attempt<Value>(_ work: () throws -> Value) -> Value? {
        do { return try work() } catch {
            NSLog("Quick Notes: %@", error.localizedDescription)
            show(problem: error.localizedDescription)
            return nil
        }
    }

    func show(problem text: String) {
        problem = text
        DispatchQueue.main.asyncAfter(deadline: .now() + 4) { [weak self] in if self?.problem == text { self?.problem = nil } }
    }

    // MARK: - The keys

    func focusList() {
        navHasKeys = false
        window?.makeFirstResponder(nil)
    }
    func focusTitle() { focusSoon(.title) }
    func focusSearch() {
        popup = nil
        listCollapsed = false
        focusSoon(.search)
    }
    func focusEditor() {
        guard isEditable, mode.showsText else { return }
        DispatchQueue.main.async { [editor] in editor.focus() }
    }
    /// A field may only be there after the next drawing.
    func focusSoon(_ field: Anchors.Key) {
        DispatchQueue.main.async { [self] in
            if let view = anchors[field] { window?.makeFirstResponder(view) }
        }
    }

    func setMode(_ new: EditorMode) {
        mode = new
        editor.menu.close()
        editor.bar.close()
        if new.showsPreview { flush(); preview.show(editor.text) }
        if new.showsText { focusEditor() } else { focusList() }
    }
}
