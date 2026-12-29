import Darwin
import Foundation

/// One line of `ps`.
struct ProcessInfoRow: Equatable {
    let pid: pid_t
    let uid: uid_t
    let cpu: Double
    /// Resident memory in bytes.
    let memory: Int64
    /// When it started. A process ID alone may belong to another process by the time a key is pressed.
    let started: String
    /// The program's file, or what the process calls itself when that is unknown.
    var path: String
    /// What it calls itself if not by a path, like "npm exec server".
    var title: String?

    /// A title may be a whole command line, passwords included: only what comes before the options is shown.
    var name: String {
        guard let title else { return (path as NSString).lastPathComponent }
        let command = title.drop { $0 == "-" }
        return String(command.range(of: " -").map { command[..<$0.lowerBound] } ?? command)
    }

    func isSame(as other: ProcessInfoRow) -> Bool { pid == other.pid && started == other.started }
}

enum ProcessTable {
    /// Every process except this app and the `ps` it runs. Blocking: call it off the main thread.
    static func read() throws -> [ProcessInfoRow] {
        let ps = Process()
        ps.executableURL = URL(fileURLWithPath: "/bin/ps")
        ps.arguments = ["-axo", "pid=,uid=,%cpu=,rss=,lstart=,comm="]
        ps.environment = ["LC_ALL": "C"]
        let pipe = Pipe()
        ps.standardOutput = pipe
        ps.standardError = FileHandle.nullDevice
        try ps.run()
        let output = pipe.fileHandleForReading.readDataToEndOfFile()
        ps.waitUntilExit()
        let own = [getpid(), ps.processIdentifier]
        return String(decoding: output, as: UTF8.self).split(separator: "\n")
            .compactMap(parse).filter { !own.contains($0.pid) }
            .map { row in
                var row = row
                row.path = executable(row.pid) ?? row.path
                return row
            }
    }

    private static func executable(_ pid: pid_t) -> String? {
        var buffer = [CChar](repeating: 0, count: 4096)
        return proc_pidpath(pid, &buffer, UInt32(buffer.count)) > 0 ? String(cString: buffer) : nil
    }

    /// `ps` pads its columns; the path is last because it may contain spaces.
    static func parse(_ line: Substring) -> ProcessInfoRow? {
        var rest = line
        func field() -> Substring? {
            rest = rest.drop { $0 == " " }
            let field = rest.prefix { $0 != " " }
            rest = rest.dropFirst(field.count)
            return field.isEmpty ? nil : field
        }
        guard let pid = field().flatMap({ pid_t($0) }), let uid = field().flatMap({ Int64($0) }),
              let cpu = field().flatMap({ Double($0) }), let kilobytes = field().flatMap({ Int64($0) }) else { return nil }
        let started = (0..<5).compactMap { _ in field() }
        let path = rest.trimmingCharacters(in: .whitespaces)
        // A finished process its parent has not collected yet: nothing left to end.
        guard started.count == 5, !path.isEmpty, path != "<defunct>" else { return nil }
        return ProcessInfoRow(pid: pid, uid: uid_t(truncatingIfNeeded: uid), cpu: cpu, memory: kilobytes * 1024,
                              started: started.joined(separator: " "), path: path, title: path.hasPrefix("/") ? nil : path)
    }
}
