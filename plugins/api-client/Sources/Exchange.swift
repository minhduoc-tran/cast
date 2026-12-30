import AppKit
import UniformTypeIdentifiers

struct CollectionFile: Codable {
    var version = 1
    var folders: [String]
    var requests: [Entry]
    var skipped: Int? = nil

    func data() throws -> Data {
        var clean = self
        for i in clean.requests.indices {
            var r = clean.requests[i].request.withoutCredentials
            if r.protoFile.hasPrefix("/") { r.protoFile = "" }
            clean.requests[i].request = r
        }
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.prettyPrinted, .sortedKeys, .withoutEscapingSlashes]
        return try encoder.encode(clean)
    }

    static func parse(_ data: Data) throws -> CollectionFile {
        guard data.count <= 32 << 20 else { throw ClientError("Collection exceeds 32 MiB.") }
        if var file = try? JSONDecoder().decode(Self.self, from: data), file.version == 1 {
            file.folders = file.folders.map(\.folderPath)
            for i in file.requests.indices {
                file.requests[i].folder = file.requests[i].folder?.folderPath
                file.requests[i].request = file.requests[i].request.withoutCredentials
                file.requests[i].request.discover = false
                if file.requests[i].request.protoFile.hasPrefix("/") { file.requests[i].request.protoFile = "" }
            }
            return file
        }
        typealias Object = [String:Any]
        guard let root = try JSONSerialization.jsonObject(with: data) as? Object else { throw ClientError("Invalid collection JSON.") }
        if root["openapi"] != nil || root["swagger"] != nil { return try openAPI(root) }
        guard let items = root["item"] as? [Object] else { throw ClientError("Choose an OpenAPI, Cast or Postman collection JSON file.") }
        var file = Self(folders: [], requests: [], skipped: 0)
        func walk(_ items: [Object], path: String, depth: Int) throws {
            guard depth < 32 else { throw ClientError("Too many nested folders.") }
            for item in items {
                let title = item["name"] as? String ?? "Imported"
                if let children = item["item"] as? [Object] {
                    let folder = (path + "/" + title).folderPath
                    file.folders.append(folder)
                    try walk(children, path: folder, depth: depth + 1)
                    continue
                }
                let request = item["request"] as? Object ?? [:]
                let url = request["url"] as? String ?? (request["url"] as? Object)?["raw"] as? String ?? item["request"] as? String ?? ""
                let payload = request["body"] as? Object ?? [:]
                let mode = payload["mode"] as? String ?? "raw"
                guard !url.isEmpty, ["raw","graphql"].contains(mode) else { file.skipped? += 1; continue }
                var r = Request(kind: mode == "graphql" ? .graphql : .http)
                r.url = url
                r.method = request["method"] as? String ?? "GET"
                r.notes = request["description"] as? String
                r.headers = (request["header"] as? [Object] ?? []).compactMap { field -> String? in
                    guard field["disabled"] as? Bool != true, let key = field["key"] as? String else { return nil }
                    return key + ": " + (field["value"] as? String ?? "")
                }.joined(separator: "\n")
                if let graph = payload["graphql"] as? Object {
                    r.body = graph["query"] as? String ?? ""
                    r.variables = graph["variables"] as? String ?? ""
                } else { r.body = payload["raw"] as? String ?? "" }
                file.requests.append(Entry(name: title, request: r.withoutCredentials, folder: path))
            }
        }
        try walk(items, path: ((root["info"] as? Object)?["name"] as? String ?? "Imported").folderPath, depth: 0)
        return file
    }
}

extension Workspace {
    func importCollection() {
        let panel = NSOpenPanel()
        panel.allowedContentTypes = [.json]
        panel.directoryURL = project.root.map { URL(fileURLWithPath: $0) }
        guard panel.runModal() == .OK, let url = panel.url else { return }
        importFile(url)
    }

    func importFile(_ url: URL) {
        do {
            let file = try CollectionFile.parse(Data(contentsOf: url, options: .mappedIfSafe))
            guard !file.requests.isEmpty else { throw ClientError("No supported requests in this file.") }
            guard confirm("Import \(file.requests.count) requests into \(project.name)?",
                "\(file.skipped ?? 0) skipped. Imported copies are added without replacing existing requests. Scripts and Postman auth settings are ignored. Review endpoints and variable references before sending.", "Import") else { return }
            if update({ p in
                p.folders = Array(Set(p.folders + file.folders)).sorted()
                for var item in file.requests { item.id = UUID(); p.entries.append(item) }
            }) { history = false; search = ""; collapsed = [] }
        } catch { notice = error.localizedDescription }
    }

    func exportCollection() {
        guard confirm("Export \(saved.count) requests?", "Environment values, bearer tokens and standard credential headers are omitted. Check URLs, bodies, notes and custom headers for secrets before sharing.", "Choose File…") else { return }
        let panel = NSSavePanel()
        panel.nameFieldStringValue = "cast-requests.json"
        panel.directoryURL = project.root.map { URL(fileURLWithPath: $0) }
        guard panel.runModal() == .OK, let url = panel.url else { return }
        do { try CollectionFile(folders: project.folders, requests: saved).data().write(to: url, options: .atomic) }
        catch { notice = error.localizedDescription }
    }
}

// A small literal parser, never a shell. Unsupported curl options fail explicitly.
enum Curl {
    static func parse(_ input: String) throws -> Request {
        var words: [String] = [], token = "", quote: Character?, escaped = false, started = false
        for ch in input.trimmed {
            if escaped {
                if !ch.isNewline {
                    if quote == "\"" && !"\"\\$".contains(ch) { token.append("\\") }
                    token.append(ch); started = true
                }
                escaped = false
            } else if ch == "\\" && quote != "'" { escaped = true }
            else if let q = quote { if q == ch { quote = nil } else { token.append(ch) } }
            else if ch == "'" || ch == "\"" { quote = ch; started = true }
            else if ch.isWhitespace {
                if started { words.append(token); token = ""; started = false }
            } else { token.append(ch); started = true }
        }
        if started { words.append(token) }
        guard words.first == "curl", !escaped, quote == nil else { throw ClientError("Paste a complete curl command with balanced quotes.") }
        var r = Request(kind: .http)
        var i = 1, explicit = false, data: [String] = [], headers: [String] = []
        func next() throws -> String {
            guard i < words.count else { throw ClientError("Missing curl option value.") }
            defer { i += 1 }
            return words[i]
        }
        while i < words.count {
            let arg = try next()
            switch arg {
            case "-X", "--request": r.method = try next().uppercased(); explicit = true
            case "-H", "--header": headers.append(try next())
            case "--url": r.url = try next()
            case "-d","--data","--data-raw","--data-binary","--json":
                let value = try next()
                if value.hasPrefix("@") && arg != "--data-raw" { throw ClientError("File uploads are not supported.") }
                data.append(value)
                if arg == "--json" { headers += ["Content-Type: application/json", "Accept: application/json"] }
            case "-b","--cookie": headers.append("Cookie: " + (try next()))
            case "--compressed", "-s", "--silent", "-i": break
            default:
                guard r.url.isEmpty, !arg.hasPrefix("-") else { throw ClientError("Unsupported curl argument \(arg.prefix(35))") }
                r.url = arg
            }
        }
        guard !r.url.isEmpty else { throw ClientError("A URL is required.") }
        if !data.isEmpty && !explicit { r.method = "POST" }
        r.body = data.joined(separator: "&")
        if !data.isEmpty && !headers.contains(where: { $0.lowercased().hasPrefix("content-type:") }) {
            headers.append("Content-Type: application/x-www-form-urlencoded")
        }
        r.headers = headers.joined(separator: "\n")
        return r
    }

    static func format(_ request: Request) -> String {
        func quote(_ s: String) -> String { "'" + s.replacingOccurrences(of: "'", with: "'\\''") + "'" }
        let r = request.withoutCredentials
        var url = r.url
        for pair in r.params.split(separator: "\n") {
            let parts = pair.split(separator: "=", maxSplits: 1, omittingEmptySubsequences: false)
            guard parts.count == 2 else { continue }
            let encoded = parts.map { String($0).addingPercentEncoding(withAllowedCharacters: .alphanumerics) ?? "" }
            url += (url.contains("?") ? "&" : "?") + encoded.joined(separator: "=")
        }
        var command = ["curl -X " + quote(r.method) + " " + quote(url)]
        for header in r.headers.split(separator: "\n") where !header.hasPrefix("#") { command.append("-H " + quote(String(header))) }
        if !r.body.isEmpty {
            if !r.headers.lowercased().contains("content-type:"), (try? JSONSerialization.jsonObject(with: Data(r.body.utf8), options: .fragmentsAllowed)) != nil {
                command.append("-H 'Content-Type: application/json'")
            }
            command.append("--data-raw " + quote(r.body))
        }
        return command.joined(separator: " \\\n  ")
    }
}

extension CollectionFile {
    // Read only inline operations. Do not follow external references or use
    // a spec's server as the destination for a developer's credentials.
    static func openAPI(_ root: [String:Any]) throws -> CollectionFile {
        typealias Object = [String:Any]
        guard let paths = root["paths"] as? Object else { throw ClientError("No OpenAPI paths found.") }
        let title = (root["info"] as? Object)?["title"] as? String ?? "OpenAPI"
        var file = CollectionFile(folders: [], requests: [], skipped: 0)
        for path in paths.keys.sorted() {
            guard let resource = paths[path] as? Object else { continue }
            for method in ["get","post","put","patch","delete","head","options"] {
                guard let operation = resource[method] as? Object else { continue }
                var r = Request(kind: .http)
                r.method = method.uppercased()
                r.url = "{{baseUrl}}" + path.replacingOccurrences(of: #"\{([A-Za-z_][A-Za-z0-9_.-]*)\}"#, with: "{{$1}}", options: .regularExpression)
                let parameters = (resource["parameters"] as? [Object] ?? []) + (operation["parameters"] as? [Object] ?? [])
                for param in parameters where param["required"] as? Bool == true {
                    guard let key = param["name"] as? String, key.variableKey else { continue }
                    if param["in"] as? String == "query" { r.params += "\(key)={{\(key)}}\n" }
                    if param["in"] as? String == "header" { r.headers += "\(key): {{\(key)}}\n" }
                }
                let content = (operation["requestBody"] as? Object)?["content"] as? Object
                if let json = content?["application/json"] as? Object, let example = json["example"],
                   JSONSerialization.isValidJSONObject(example) {
                    r.body = String(decoding: try JSONSerialization.data(withJSONObject: example, options: [.prettyPrinted, .sortedKeys]), as: UTF8.self)
                }
                r.notes = operation["description"] as? String
                let name = operation["summary"] as? String ?? operation["operationId"] as? String ?? path
                let tag = (operation["tags"] as? [String])?.first ?? ""
                file.requests.append(Entry(name: name, request: r, folder: (title + "/" + tag).folderPath))
            }
        }
        return file
    }
}
