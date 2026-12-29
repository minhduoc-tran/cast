import Foundation

@main
struct Checks {
    static func row(_ pid: pid_t, _ path: String, cpu: Double = 0, memory: Int64 = 0, uid: uid_t = getuid(), started: String = "A") -> ProcessInfoRow {
        ProcessInfoRow(pid: pid, uid: uid, cpu: cpu, memory: memory, started: started, path: path)
    }

    static func spawn(_ path: String, _ arguments: [String]) throws -> Process {
        let process = Process()
        process.executableURL = URL(fileURLWithPath: path)
        process.arguments = arguments
        process.standardOutput = FileHandle.nullDevice
        try process.run()
        return process
    }

    static func group(of process: Process) throws -> ProcessGroup {
        let row = try ProcessTable.read().first { $0.pid == process.processIdentifier }!
        return ProcessGroup.make(from: [row])[0]
    }

    static func main() async throws {
        // Parsing, spaces in paths included.
        let parsed = ProcessTable.parse("  415     1  13.8  87472 Sat Dec  5 09:54:39 2026     /Applications/My App.app/Contents/MacOS/My App")!
        precondition(parsed == row(415, "/Applications/My App.app/Contents/MacOS/My App", cpu: 13.8, memory: 87472 * 1024, uid: 1,
                                   started: "Sat Dec 5 09:54:39 2026"))
        precondition(ProcessTable.parse("12 501 0.0 0 Sat Dec  5 09:54:39 2026 <defunct>") == nil)
        precondition(ProcessTable.parse("nonsense") == nil && ProcessTable.parse("") == nil)

        // A title never shows its options.
        let titled = ProcessTable.parse("7 501 0.0 10 Sat Dec  5 09:54:39 2026 my-server run -s SECRET --token x")!
        precondition(titled.name == "my-server run")
        precondition(ProcessGroup.make(from: [titled])[0].name == "my-server run")
        precondition(ProcessTable.parse("7 501 0.0 10 Sat Dec  5 09:54:39 2026 -zsh")!.name == "zsh")
        let table = try ProcessTable.read()
        precondition(table.count > 20 && !table.contains { $0.name.contains(" --") || $0.name.isEmpty })

        // Helpers count towards the outermost app.
        let zen = "/Applications/Zen.app"
        let groups = ProcessGroup.make(from: [
            row(1, zen + "/Contents/MacOS/zen", cpu: 5, memory: 100),
            row(2, zen + "/Contents/MacOS/plugin-container.app/Contents/MacOS/plugin-container", cpu: 7, memory: 50),
            row(30, "node", cpu: 9, memory: 10), row(31, "node", cpu: 1, memory: 900),
            row(40, "/sbin/launchd", uid: 0), row(41, "/usr/libexec/other", uid: getuid() + 1),
        ])
        precondition(groups.count == 5)
        let byCPU = groups.listed(query: "", by: .cpu)
        precondition(byCPU[0].name == "Zen" && byCPU[0].cpu == 12 && byCPU[0].memory == 150 && byCPU[0].members.count == 2)
        precondition(groups.listed(query: "", by: .memory)[0].members[0].pid == 31)
        precondition(groups.listed(query: "NODE", by: .cpu).map { $0.members[0].pid } == [30, 31])
        precondition(groups.listed(query: "plugin-c", by: .cpu).map(\.name) == ["Zen"])
        precondition(groups.listed(query: "31", by: .cpu).map(\.name) == ["node"])
        precondition(groups.listed(query: "nothing", by: .cpu).isEmpty)
        precondition(byCPU[0].restriction == nil)
        precondition(groups.first { $0.name == "launchd" }!.restriction != nil && groups.first { $0.name == "other" }!.restriction != nil)

        // A reused process ID is another process.
        let old = ProcessGroup.make(from: [row(30, "node")])[0]
        precondition(ProcessKiller.current(old, in: [row(30, "node", started: "B")]).isEmpty)
        precondition(ProcessKiller.current(old, in: [row(30, "node")]).count == 1)

        // Real processes: a normal one, one that ignores the request, and one that is gone.
        let polite = try spawn("/bin/sleep", ["60"])
        let stubborn = try spawn("/bin/sh", ["-c", "trap '' TERM; while :; do /bin/sleep 0.2; done"])
        try await Task.sleep(nanoseconds: 300_000_000)
        let (politeGroup, stubbornGroup) = (try group(of: polite), try group(of: stubborn))
        async let first = ProcessKiller.end(politeGroup, force: false)
        async let second = ProcessKiller.end(stubbornGroup, force: false, patience: 1)
        let outcomes = await (first, second)
        precondition(outcomes == (.ended, .stillRunning), "\(outcomes)")
        let forced = await ProcessKiller.end(stubbornGroup, force: true)
        let again = await ProcessKiller.end(politeGroup, force: false)
        precondition(forced == .ended && again == .alreadyGone)

        try await model()
        print("Passed parsing, grouping, search, sorting, process identity, quit, force quit and the list's selection.")
    }

    @MainActor static func model() async throws {
        let id = "cast.tests.\(UUID())"
        let prefs = UserDefaults(suiteName: id)!
        defer { prefs.removePersistentDomain(forName: id) }
        let model = ProcessModel(defaults: prefs)
        func table(_ a: Double, _ b: Double) -> [ProcessInfoRow] { [row(1, "a", cpu: a), row(2, "b", cpu: b), row(3, "/sbin/launchd", uid: 0)] }
        model.show(table(9, 1))
        precondition(model.selectedRow?.name == "a")
        // Untouched, the selection is the heaviest; chosen, it stays on its process.
        model.show(table(1, 9))
        precondition(model.selectedRow?.name == "b")
        model.move(1)
        precondition(model.selectedRow?.name == "a")
        model.show(table(1, 0))
        precondition(model.selectedRow?.name == "a" && model.rows[0].name == "a")
        // A press asks first; moving away or a different key starts over.
        model.pressEnd(force: false)
        precondition(model.armed == .init(id: model.selected!, force: false) && model.ending.isEmpty)
        model.pressEnd(force: true)
        precondition(model.armed?.force == true && model.ending.isEmpty)
        model.show(table(0, 5))
        precondition(model.armed != nil && model.selectedRow?.name == "a", "a refresh keeps the armed row")
        model.move(-1)
        precondition(model.armed == nil)
        // Its process gone, the confirmation goes too.
        model.pressEnd(force: false)
        model.show([row(1, "a")])
        precondition(model.armed == nil && model.selectedRow?.name == "a")
        // macOS's own processes are refused.
        model.show(table(0, 0))
        model.query = "launchd"
        model.pressEnd(force: true)
        precondition(model.armed == nil && model.notice?.isError == true)
        model.query = "zzz"
        precondition(model.selected == nil)
        model.pressEnd(force: false)
        model.sort(by: .memory)
        precondition(ProcessModel(defaults: prefs).sort == .memory)
    }
}
