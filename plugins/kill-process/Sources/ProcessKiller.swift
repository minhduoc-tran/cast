import AppKit

enum KillOutcome: Equatable {
    case ended, stillRunning, notAllowed, alreadyGone
}

enum ProcessKiller {
    /// Asks `group` to quit, or ends it at once with `force`, and waits up to `patience` seconds to see it go.
    static func end(_ group: ProcessGroup, force: Bool, patience: TimeInterval = 3) async -> KillOutcome {
        // Read again: an ID on screen may have been reused, and an app may have new helpers.
        guard let now = try? ProcessTable.read() else { return .stillRunning }
        let targets = current(group, in: now)
        guard !targets.isEmpty else { return .alreadyGone }

        let apps = group.bundle.map { bundle in
            targets.filter { target in
                // The app itself, not a helper app inside it.
                let program = bundle + "/Contents/MacOS/"
                return target.path.hasPrefix(program) && !target.path.dropFirst(program.count).contains("/")
            }.compactMap { NSRunningApplication(processIdentifier: $0.pid) }
        } ?? []
        var denied = false
        if !force, !apps.isEmpty {
            // Like ⌘Q: the app can save, ask, and close its own helpers.
            for app in apps { app.terminate() }
        } else {
            for target in targets where kill(target.pid, force ? SIGKILL : SIGTERM) != 0 && errno == EPERM { denied = true }
        }

        let deadline = Date().addingTimeInterval(patience)
        repeat {
            try? await Task.sleep(nanoseconds: 150_000_000)
            // A quitting app is gone once its main process is; helpers follow.
            let watched = !force && !apps.isEmpty ? targets.filter { target in apps.contains { $0.processIdentifier == target.pid } } : targets
            if let table = try? ProcessTable.read(), !watched.contains(where: { old in table.contains { $0.isSame(as: old) } }) {
                return .ended
            }
        } while Date() < deadline
        return denied ? .notAllowed : .stillRunning
    }

    /// The processes that are `group` now: the same process, or whatever runs from the app's bundle.
    static func current(_ group: ProcessGroup, in table: [ProcessInfoRow]) -> [ProcessInfoRow] {
        guard let bundle = group.bundle else {
            return table.filter { row in group.members.contains { $0.isSame(as: row) } }
        }
        return table.filter { ProcessGroup.outerApp($0.path) == bundle }
    }
}
