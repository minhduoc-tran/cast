import Foundation

struct Note: Decodable, Identifiable {
    var id: Int
    var title: String
    var body: String
    var created: Int
    var updated: Int
    /// `nil`: the Inbox.
    var notebook: Int?
    var pinned: Bool
    /// A `Status` id; 0: none.
    var status: Int
    var tags: [Int]
    /// When it went to the Trash.
    var deleted: Int?
    var revision: Int
    var preview: String?
    var done: Int
    var tasks: Int

    var isBlank: Bool { (title + body).allSatisfy(\.isWhitespace) }
}

struct Notebook: Decodable, Identifiable { let id: Int; var name: String; var parent: Int?; var icon: String? }
struct Tag: Decodable, Identifiable { let id: Int; var name: String; var color: Int }
struct Status: Decodable, Identifiable { let id: Int; var name: String; var color: Int?; var builtin: Bool }

struct Library: Decodable {
    var version: Int
    var notes: [Note]
    var notebooks: [Notebook]
    var tags: [Tag]
    var statuses: [Status]
}

/// The navigation column's pick; the list shows its notes.
enum Filter: Hashable {
    case all, inbox, notebook(Int), status(Int), tag(Int), trash

    func contains(_ note: Note, _ scope: Set<Int>) -> Bool {
        if self == .trash { return note.deleted != nil }
        guard note.deleted == nil else { return false }
        switch self {
        case .all, .trash: return true
        case .inbox: return note.notebook == nil
        case .notebook: return note.notebook.map(scope.contains) ?? false
        case .status(let id): return note.status == id
        case .tag(let id): return note.tags.contains(id)
        }
    }
}

/// Lowercase without accents, `-` and `_` as spaces, as Cast searches.
func fold(_ text: String) -> String {
    let plain = text.folding(options: [.caseInsensitive, .diacriticInsensitive], locale: nil)
    guard plain.contains(where: { "đĐ-_".contains($0) }) else { return plain }
    return String(plain.map { $0 == "đ" || $0 == "Đ" ? "d" : $0 == "-" || $0 == "_" ? " " : $0 })
}

// MARK: - The notebook tree

struct TreeRow: Identifiable { let notebook: Notebook; let depth: Int; let hasChildren: Bool; var id: Int { notebook.id } }

extension Array where Element == Notebook {
    /// The tree from the top, without what is under a `collapsed` notebook.
    func tree(collapsed: Set<Int> = []) -> [TreeRow] {
        let children = Dictionary(grouping: self, by: \.parent)
        var rows: [TreeRow] = []
        func walk(_ parent: Int?, _ depth: Int) {
            for notebook in children[parent] ?? [] where depth < 64 {
                let hasChildren = children[notebook.id] != nil
                rows.append(TreeRow(notebook: notebook, depth: depth, hasChildren: hasChildren))
                if hasChildren && !collapsed.contains(notebook.id) { walk(notebook.id, depth + 1) }
            }
        }
        walk(nil, 0)
        return rows
    }

    /// `id` and every notebook under it.
    func subtree(_ id: Int) -> Set<Int> {
        let children = Dictionary(grouping: self, by: \.parent)
        var found: Set<Int> = [id], pending = [id]
        while let next = pending.popLast() {
            for child in children[next] ?? [] where found.insert(child.id).inserted { pending.append(child.id) }
        }
        return found
    }

    /// The notebooks `id` is in, nearest first.
    func ancestors(_ id: Int) -> [Int] {
        var found: [Int] = [], at = first { $0.id == id }?.parent
        while let parent = at, parent != id, !found.contains(parent) {
            found.append(parent)
            at = first { $0.id == parent }?.parent
        }
        return found
    }

    /// Not into itself, nor beside a notebook of the same name.
    func canMove(_ id: Int, to parent: Int?) -> Bool {
        guard let own = first(where: { $0.id == id }), own.parent != parent else { return false }
        return !(parent.map(subtree(id).contains) ?? false) && !isTaken(own.name, in: parent, except: id)
    }

    func isTaken(_ name: String, in parent: Int?, except: Int? = nil) -> Bool {
        contains { $0.parent == parent && $0.id != except && $0.name.lowercased() == name.lowercased() }
    }
}

// MARK: - The navigation column's counts

struct NavCounts {
    var all = 0, inbox = 0, trash = 0
    var notebooks: [Int: Int] = [:], statuses: [Int: Int] = [:], tags: [Int: Int] = [:]

    init() {}
    /// A notebook's count includes the notebooks under it.
    init(_ notes: [Note], _ tree: [Notebook]) {
        var own: [Int: Int] = [:]
        for note in notes {
            guard note.deleted == nil else { trash += 1; continue }
            all += 1
            if let id = note.notebook { own[id, default: 0] += 1 } else { inbox += 1 }
            if note.status != 0 { statuses[note.status, default: 0] += 1 }
            for tag in note.tags { tags[tag, default: 0] += 1 }
        }
        for (id, count) in own { for shown in [id] + tree.ancestors(id) { notebooks[shown, default: 0] += count } }
    }
}

// MARK: - Back and forward

/// The notes the user opened, for ⌘[ and ⌘].
struct History {
    private(set) var back: [Int] = []
    private(set) var forward: [Int] = []
    private var current: Int?

    mutating func visit(_ id: Int) {
        guard current != id else { return }
        if let current { back.append(current) }
        if back.count > 100 { back.removeFirst() }
        current = id
        forward = []
    }
    /// The window moved to `id` on its own; that is not a step to go back over.
    mutating func replace(_ id: Int) { current = id }
    mutating func forget(_ id: Int) {
        back.removeAll { $0 == id }
        forward.removeAll { $0 == id }
        if current == id { current = nil }
    }
    mutating func step(back goingBack: Bool, alive: (Int) -> Bool) -> Int? {
        while let id = goingBack ? back.popLast() : forward.popLast() {
            guard alive(id) else { continue }
            if let current { if goingBack { forward.append(current) } else { back.append(current) } }
            current = id
            return id
        }
        return nil
    }
}
