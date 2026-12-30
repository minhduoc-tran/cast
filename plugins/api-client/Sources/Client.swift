import AppKit
import Combine

enum APIKind: String, Codable, CaseIterable, Identifiable {
    case http, graphql, websocket, grpc
    var id: Self { self }
    var title: String {
        switch self {
        case .http: return "HTTP"
        case .graphql: return "GraphQL"
        case .websocket: return "WebSocket"
        case .grpc: return "gRPC"
        }
    }
    var symbol: String {
        switch self {
        case .http: return "globe"
        case .graphql: return "hexagon"
        case .websocket: return "bolt.horizontal"
        case .grpc: return "point.3.connected.trianglepath.dotted"
        }
    }
    var placeholder: String {
        switch self {
        case .http: return "https://api.example.com/users"
        case .graphql: return "https://api.example.com/graphql"
        case .websocket: return "wss://example.com/socket"
        case .grpc: return "localhost:50051"
        }
    }
    var panels: [String] {
        switch self {
        case .http: return ["Params", "Headers", "Auth", "Body"]
        case .graphql: return ["Query", "Variables", "Headers", "Auth"]
        case .websocket: return ["Message", "Headers", "Auth"]
        case .grpc: return ["Message", "Metadata", "Auth"]
        }
    }
}

struct Request: Codable, Equatable {
    var kind: APIKind
    var url = "", method = "GET", params = "", headers = "", token = "", body = ""
    var variables = "", operation = "", rpc = "", protoFile = ""
    var tls = false
    var timeout = 30
    var discover = false
    var checks: String?
    var bearerVariable: String?
    var notes: String?

    var badge: String { kind == .http ? method : kind.title }
    var label: String {
        if kind == .grpc && !rpc.isEmpty { return rpc }
        if kind == .graphql && !operation.isEmpty { return operation }
        return url.components(separatedBy: "?")[0]
    }

    // Saving is explicit. Credentials entered in Auth or the common secret
    // headers are never part of the on-disk request.
    var withoutCredentials: Self {
        var copy = self
        copy.token = ""
        let privateHeaders = ["authorization", "proxy-authorization", "cookie", "x-api-key", "api-key"]
        copy.headers = headers.components(separatedBy: .newlines).filter { line in
            isTemplateHeader(line) || !privateHeaders.contains(line.components(separatedBy: ":")[0].trimmingCharacters(in: .whitespaces).lowercased())
        }.joined(separator: "\n")
        return copy
    }
}

struct Entry: Identifiable, Codable {
    var id = UUID()
    var name: String
    var request: Request
    var folder: String?
    var favorite: Bool?
}

struct Event: Decodable {
    let type: String
    let status, body, headers: String?
    let failed: Bool?
    let size, millis: Int?
    let methods: [String]?
}

struct Response {
    var status = "", body = "", headers = ""
    var failed = false
    var size = 0, millis = 0
    var messages: [String] = []

    mutating func receive(_ event: Event) {
        millis = event.millis ?? 0
        if let value = event.status { status = value }
        if let value = event.headers { headers = value }
        failed = event.failed ?? false
        let text = event.body ?? ""
        switch event.type {
        case "sent", "received", "rpc":
            size += event.size ?? 0
            let prefix = event.type == "rpc" ? "" : (event.type == "sent" ? "↑  " : "↓  ")
            messages.append(prefix + text)
            while messages.count > 100 || (messages.count > 1 && messages.reduce(0, { $0 + $1.utf8.count }) > 4 << 20) {
                messages.removeFirst()
            }
            if event.type == "rpc" { status = "Receiving" }
        case "status", "error":
            if event.type == "error" { status = "Error" }
            body = text
        default:
            body = text
            if let bytes = event.size { size = bytes }
        }
    }
    var content: String { (messages + (body.isEmpty ? [] : [body])).joined(separator: "\n\n") }
}

/// A private helper for one operation. Keep pipe I/O off the UI thread.
/// Serialize sends, including the initial request, and drain stdout through EOF.
final class Bridge {
    private let process = Process(), input = Pipe(), output = Pipe()
    private let writer = DispatchQueue(label: "cast.api.write")
    private var finished = false

    init(executable: URL) {
        process.executableURL = executable
        process.standardInput = input
        process.standardOutput = output
        process.standardError = FileHandle.nullDevice
    }

    func start(_ request: Request, receive: @escaping (Event) -> Void, ended: @escaping (String?) -> Void) throws {
        let data = try JSONEncoder().encode(request)
        guard data.count < 16 << 20 else { throw ClientError("Request exceeds 16 MiB.") }
        try process.run()
        write(data)
        DispatchQueue.global(qos: .userInitiated).async { [self] in
            var pending = Data(), invalid = false
            let decoder = JSONDecoder()
            while true {
                let bytes = output.fileHandleForReading.availableData
                if bytes.isEmpty { break }
                pending.append(bytes)
                while let end = pending.firstIndex(of: 10) {
                    let row = pending[..<end]
                    if let event = try? decoder.decode(Event.self, from: row) {
                        DispatchQueue.main.sync { receive(event) }
                    } else { invalid = true }
                    pending.removeSubrange(...end)
                }
            }
            process.waitUntilExit()
            let failed = invalid || !pending.isEmpty || process.terminationStatus != 0
            DispatchQueue.main.async { ended(failed ? "The request process stopped unexpectedly." : nil) }
        }
    }

    func send(_ text: String) {
        if let data = try? JSONEncoder().encode(["send": text]) { write(data) }
    }

    private func write(_ data: Data) {
        writer.async { [self] in
            try? input.fileHandleForWriting.write(contentsOf: data + Data([10]))
        }
    }

    func stop(socket: Bool) {
        guard !finished else { return }
        finished = true
        if socket {
            write(Data(#"{"close":true}"#.utf8))
            DispatchQueue.main.asyncAfter(deadline: .now() + 0.5) { [self] in
                if process.isRunning { process.terminate() }
            }
        } else if process.isRunning { process.terminate() }
    }
}

struct ClientError: LocalizedError {
    let errorDescription: String?
    init(_ message: String) { errorDescription = message }
}

@MainActor
final class Session: ObservableObject, Identifiable {
    let id = UUID()
    @Published var entryID: UUID?
    @Published var baseline: Request
    @Published var results: [String] = []
    @Published var sentEnvironment = ""
    var dirty: Bool { request != baseline }
    var resolve: (Request) throws -> Request = { $0 }
    var environmentName: () -> String = { "" }
    var capture: ([String:String]) -> Void = { _ in }
    @Published var request: Request
    @Published var panel: String
    @Published var response = Response()
    @Published var connected = false
    @Published var busy = false
    @Published var methods: [String] = []
    @Published var outputTab = "Body"
    private var bridge: Bridge?
    private let executable: URL
    var onRequest: (Request) -> Void = { _ in }

    init(_ kind: APIKind, executable: URL) {
        self.executable = executable
        baseline = Request(kind: kind)
        request = Request(kind: kind)
        panel = kind.panels[0]
    }

    func load(_ next: Request) {
        stop()
        baseline = next
        request = next
        methods = []
        panel = next.kind == .http && !next.body.isEmpty ? "Body" : next.kind.panels[0]
        outputTab = "Body"
        response = Response()
    }

    func start(discover: Bool = false) {
        if connected {
            let message: String
            do { message = try resolve(request).body }
            catch { response.messages.append(error.localizedDescription); return }
            guard message.utf8.count <= 4 << 20 else { fail("Message exceeds 4 MiB."); return }
            bridge?.send(message)
            outputTab = "Body"
            return
        }
        guard !busy else { return }
        guard !request.url.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty else {
            fail("Enter an address first.")
            return
        }
        results = []
        sentEnvironment = environmentName()
        var input = request
        if input.kind == .websocket || discover { input.body = "" }
        if discover { input.rpc = "" }
        do { input = try resolve(input) }
        catch { fail(error.localizedDescription); return }
        input.discover = discover
        if discover { methods = [] }
        let worker = Bridge(executable: executable)
        bridge = worker
        outputTab = "Body"
        busy = true
        response = Response()
        do {
            try worker.start(input, receive: { [weak self, weak worker] event in
                guard let self, let worker, self.bridge === worker else { return }
                if event.type == "open" { self.connected = true; self.panel = "Message" }
                if let names = event.methods {
                    self.methods = names
                    if !names.contains(self.request.rpc) { self.request.rpc = names.first ?? "" }
                }
                self.response.receive(event)
            }, ended: { [weak self, weak worker] error in
                guard let self, let worker, self.bridge === worker else { return }
                self.busy = false
                self.connected = false
                self.bridge = nil
                if let error { self.fail(error) }
                else if !discover && input.kind != .websocket && !self.response.status.isEmpty && self.response.status != "Error" {
                    self.evaluate(input.checks ?? "")
                }
            })
            if !discover { onRequest(request) }
        } catch {
            busy = false
            bridge = nil
            fail(error.localizedDescription)
        }
    }

    private func fail(_ message: String) {
        response = Response(status: "Error", body: message, failed: true)
        outputTab = "Body"
    }

    func stop() {
        guard let worker = bridge else { return }
        bridge = nil
        worker.stop(socket: connected)
        response.status = connected ? "Disconnected" : "Cancelled"
        connected = false
        busy = false
    }
}

