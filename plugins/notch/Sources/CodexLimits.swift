import Foundation

/// The last limits Codex wrote to its own session files. Reads those files only: no sign-in token, no network.
struct CodexLimits: Equatable {
    struct Window: Equatable {
        let percent: Double
        let minutes: Int
        let resets: Date

        /// The file keeps the old figure after a reset, until Codex is used again.
        func used(at now: Date) -> Double { now >= resets ? 0 : percent }

        var name: String {
            switch minutes {
            case 10080: return "Week"
            case 1440...: return "\(minutes / 1440)d"
            case 60...: return "\(minutes / 60)h"
            default: return "\(minutes)m"
            }
        }
    }

    let windows: [Window]
    let updated: Date

    static let folder = FileManager.default.homeDirectoryForCurrentUser.appendingPathComponent(".codex/sessions")

    /// A resumed session keeps its first day's folder, so order by modification date and compare the newest few.
    static func read(in folder: URL = folder) -> CodexLimits? {
        let keys: [URLResourceKey] = [.contentModificationDateKey]
        guard let all = FileManager.default.enumerator(at: folder, includingPropertiesForKeys: keys) else { return nil }
        let files = all.compactMap { item -> (url: URL, date: Date)? in
            guard let url = item as? URL, url.pathExtension == "jsonl",
                  let date = try? url.resourceValues(forKeys: Set(keys)).contentModificationDate else { return nil }
            return (url, date)
        }
        var best: CodexLimits?
        for file in files.sorted(by: { $0.date > $1.date }).prefix(8) {
            if let best, file.date <= best.updated { break }
            guard let found = last(in: file.url) else { continue }
            if best == nil || found.updated > best!.updated { best = found }
        }
        return best
    }

    /// Session files reach tens of megabytes, so look at the end only.
    private static func last(in url: URL) -> CodexLimits? {
        guard let file = try? FileHandle(forReadingFrom: url), let size = try? file.seekToEnd() else { return nil }
        defer { try? file.close() }
        for length in [UInt64(256 << 10), 4 << 20] {
            guard (try? file.seek(toOffset: size > length ? size - length : 0)) != nil,
                  let data = try? file.readToEnd() else { return nil }
            var end = data.endIndex
            while let hit = data.range(of: Data("\"rate_limits\":{".utf8), options: .backwards, in: data.startIndex..<end) {
                let start = data[..<hit.lowerBound].lastIndex(of: 10).map { $0 + 1 } ?? data.startIndex
                let stop = data[hit.upperBound...].firstIndex(of: 10) ?? data.endIndex
                if let limits = decode(data[start..<stop]) { return limits }
                end = start
            }
            if size <= length { return nil }
        }
        return nil
    }

    static func decode(_ line: Data) -> CodexLimits? {
        struct Line: Decodable {
            struct Payload: Decodable { let rate_limits: Limits? }
            struct Limits: Decodable { let limit_id: String?, primary: Slot?, secondary: Slot? }
            struct Slot: Decodable { let used_percent: Double, window_minutes: Int?, resets_at: Double? }
            let timestamp: String, payload: Payload
        }
        let format = ISO8601DateFormatter()
        format.formatOptions = [.withInternetDateTime, .withFractionalSeconds]
        guard let line = try? JSONDecoder().decode(Line.self, from: line), let limits = line.payload.rate_limits,
              limits.limit_id ?? "codex" == "codex", let updated = format.date(from: line.timestamp) else { return nil }
        let windows = [limits.primary, limits.secondary].compactMap { slot -> Window? in
            guard let slot, let minutes = slot.window_minutes, let resets = slot.resets_at else { return nil }
            return Window(percent: min(100, max(0, slot.used_percent)), minutes: minutes, resets: Date(timeIntervalSince1970: resets))
        }
        return windows.isEmpty ? nil : CodexLimits(windows: windows, updated: updated)
    }
}
