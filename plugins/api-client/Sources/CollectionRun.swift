import Foundation
import Combine

@MainActor
final class CollectionRun: ObservableObject {
    @Published private(set) var results: [UUID:String] = [:]
    @Published private(set) var details: [UUID:String] = [:]
    @Published private(set) var running: Session?
    private var job: Task<Void, Never>?

    func clear() {
        results = [:]
        details = [:]
    }

    func stop() {
        job?.cancel()
        job = nil
        if let id = running?.entryID { results[id] = "Stopped" }
        running?.stop()
        running = nil
    }

    func start(_ ids: [UUID], in workspace: Workspace, stopOnError: Bool) {
        guard job == nil, !workspace.busy else { return }
        clear()
        let requests = ids.compactMap { id in workspace.saved.first { $0.id == id && $0.request.kind != .websocket } }
        guard let first = requests.first else { return }
        let initial = workspace.makeSession(first.request.kind, draft: first.request, entryID: first.id)
        running = initial
        job = Task { @MainActor in
            for entry in requests {
                guard !Task.isCancelled else { return }
                let session = entry.id == first.id ? initial : workspace.makeSession(entry.request.kind, draft: entry.request, entryID: entry.id)
                running = session
                results[entry.id] = "Running…"
                session.start()
                while session.busy && !Task.isCancelled { try? await Task.sleep(nanoseconds: 40_000_000) }
                guard !Task.isCancelled else { return }
                let response = session.response
                results[entry.id] = (response.failed ? "✕ " : "✓ ") + response.status + " · \(response.millis) ms"
                details[entry.id] = session.results.joined(separator: "\n") + "\n" + String(response.content.prefix(8192))
                if response.failed && stopOnError { break }
            }
            running = nil
            job = nil
        }
    }
}
