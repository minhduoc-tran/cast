import SwiftUI

@MainActor
final class ProcessModel: ObservableObject {
    @Published private(set) var rows: [ProcessGroup] = []
    @Published private(set) var isLoaded = false
    @Published var query = "" { didSet { if query != oldValue { arrange(keepSelection: false) } } }
    @Published private(set) var sort: SortKey
    @Published private(set) var selected: String?
    /// The row waiting for a confirming second press, and whether that press forces.
    @Published private(set) var armed: Armed?
    /// Being ended right now.
    @Published private(set) var ending: Set<String> = []
    @Published private(set) var notice: Notice?
    /// Bumped when the list should scroll to the selection.
    @Published private(set) var reveal = 0

    struct Armed: Equatable {
        let id: String
        let force: Bool
    }
    struct Notice: Equatable {
        let text: String
        let isError: Bool
    }

    private var groups: [ProcessGroup] = []
    /// The user moved the selection: it stays on its row while the order changes.
    private var hasChosen = false
    private var isReading = false
    private var disarm: Task<Void, Never>?
    private var clearNotice: Task<Void, Never>?
    private let defaults: UserDefaults

    init(defaults: UserDefaults = .standard) {
        self.defaults = defaults
        sort = SortKey(rawValue: defaults.string(forKey: "sort") ?? "") ?? .cpu
    }

    var selectedRow: ProcessGroup? { rows.first { $0.id == selected } }

    func refresh() async {
        guard !isReading else { return }
        isReading = true
        let table = await Task.detached(priority: .userInitiated) { try? ProcessTable.read() }.value
        isReading = false
        if let table { show(table) } else if !isLoaded { say("Could not read the running processes", isError: true) }
    }

    func show(_ table: [ProcessInfoRow]) {
        groups = ProcessGroup.make(from: table)
        isLoaded = true
        arrange(keepSelection: true)
    }

    func sort(by key: SortKey) {
        sort = key
        defaults.set(key.rawValue, forKey: "sort")
        arrange(keepSelection: false)
    }

    private func arrange(keepSelection: Bool) {
        let oldIndex = rows.firstIndex { $0.id == selected } ?? 0
        rows = groups.listed(query: query, by: sort)
        if !keepSelection { hasChosen = false }
        if let armed, !keepSelection || !rows.contains(where: { $0.id == armed.id }) { setArmed(nil) }
        // Until the user picks a row, the selection is the top one. A confirmation never moves to another row.
        if armed == nil, !hasChosen || selectedRow == nil {
            selected = rows.isEmpty ? nil : rows[hasChosen ? min(oldIndex, rows.count - 1) : 0].id
        }
        if !keepSelection { reveal += 1 }
    }

    func select(_ id: String) {
        hasChosen = true
        if armed?.id != id { setArmed(nil) }
        selected = id
    }

    func move(_ step: Int) {
        guard !rows.isEmpty else { return }
        let index = rows.firstIndex { $0.id == selected } ?? 0
        select(rows[min(max(index + step, 0), rows.count - 1)].id)
        reveal += 1
    }

    /// The first press asks, the second ends the selected row.
    func pressEnd(force: Bool) {
        guard let row = selectedRow, !ending.contains(row.id) else { return }
        if let restriction = row.restriction { return say(restriction, isError: true) }
        let press = Armed(id: row.id, force: force)
        guard armed == press else { return setArmed(press) }
        setArmed(nil)
        Task { await end(row, force: force) }
    }

    private func end(_ row: ProcessGroup, force: Bool) async {
        ending.insert(row.id)
        let outcome = await Task.detached(priority: .userInitiated) { await ProcessKiller.end(row, force: force) }.value
        ending.remove(row.id)
        switch outcome {
        case .ended: say("\(row.name) \(force ? "was force quit" : "quit")", isError: false)
        case .alreadyGone: say("\(row.name) had already quit", isError: false)
        case .notAllowed: say("macOS did not allow ending \(row.name)", isError: true)
        case .stillRunning: say("\(row.name) is still running" + (force ? "" : ". Try ⌘↵ to force quit"), isError: true)
        }
        await refresh()
    }

    private func setArmed(_ value: Armed?) {
        disarm?.cancel()
        armed = value
        guard value != nil else { return }
        disarm = Task { [weak self] in
            try? await Task.sleep(nanoseconds: 4_000_000_000)
            if !Task.isCancelled { self?.armed = nil }
        }
    }

    func say(_ text: String, isError: Bool) {
        clearNotice?.cancel()
        notice = Notice(text: text, isError: isError)
        clearNotice = Task { [weak self] in
            try? await Task.sleep(nanoseconds: 4_000_000_000)
            if !Task.isCancelled { self?.notice = nil }
        }
    }
}
