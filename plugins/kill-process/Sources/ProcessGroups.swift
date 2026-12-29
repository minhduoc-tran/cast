import Darwin
import Foundation

enum SortKey: String {
    case cpu, memory
}

/// A row of the list: an app with its helper processes, or a single process.
struct ProcessGroup: Identifiable, Equatable {
    let id: String
    let name: String
    /// The app's bundle; nil for a background process.
    let bundle: String?
    var members: [ProcessInfoRow]

    var cpu: Double { members.reduce(0) { $0 + $1.cpu } }
    var memory: Int64 { members.reduce(0) { $0 + $1.memory } }

    /// Ending these logs the user out or takes the Mac down.
    private static let vital: Set = ["kernel_task", "launchd", "loginwindow", "WindowServer"]

    /// Why it cannot be ended, if so.
    var restriction: String? {
        if members.contains(where: { Self.vital.contains($0.name) }) { return "macOS needs this process" }
        return members.contains { $0.uid == getuid() } ? nil : "Belongs to macOS or another user"
    }

    /// One group per app, one per process outside any app; in no order.
    static func make(from rows: [ProcessInfoRow]) -> [ProcessGroup] {
        var groups: [String: ProcessGroup] = [:]
        for row in rows {
            let bundle = outerApp(row.path)
            let id = bundle ?? "\(row.pid) \(row.started)"
            let name = bundle.map { (($0 as NSString).lastPathComponent as NSString).deletingPathExtension } ?? row.name
            groups[id, default: ProcessGroup(id: id, name: name, bundle: bundle, members: [])].members.append(row)
        }
        return Array(groups.values)
    }

    /// "/Applications/Zen.app" for any program inside it, helper apps included.
    static func outerApp(_ path: String) -> String? {
        guard path.hasPrefix("/"), let end = path.range(of: ".app/") else { return nil }
        return String(path[..<path.index(before: end.upperBound)])
    }

    /// Name, program name or process ID. An app's helpers are found by their own names too.
    func matches(_ query: String) -> Bool {
        let query = query.trimmingCharacters(in: .whitespaces)
        return query.isEmpty || name.localizedStandardContains(query)
            || members.contains { $0.name.localizedStandardContains(query) || String($0.pid).hasPrefix(query) }
    }
}

extension [ProcessGroup] {
    func listed(query: String, by key: SortKey) -> [ProcessGroup] {
        filter { $0.matches(query) }.sorted { a, b in
            let (first, second) = key == .cpu ? (a.cpu, b.cpu) : (Double(a.memory), Double(b.memory))
            if first != second { return first > second }
            // Idle processes keep their place between two refreshes.
            return (a.name.lowercased(), a.id) < (b.name.lowercased(), b.id)
        }
    }
}
