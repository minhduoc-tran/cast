import Foundation

extension String {
    var trimmed: String { trimmingCharacters(in: .whitespacesAndNewlines) }
    var folderPath: String { split(separator: "/").map { String($0).trimmed }.filter { !$0.isEmpty }.joined(separator: "/") }
    var variableKey: Bool { range(of: #"^[a-zA-Z_][a-zA-Z0-9_.-]*$"#, options: .regularExpression) != nil }
}

func isTemplateHeader(_ line: String) -> Bool {
    guard let value = line.split(separator: ":", maxSplits: 1).last else { return false }
    return String(value).trimmed.range(of: #"^(?:(?:Bearer|Basic) )?\{\{[a-zA-Z_][a-zA-Z0-9_.-]*\}\}$"#, options: [.regularExpression,.caseInsensitive]) != nil
}

struct APIEnvironment: Codable, Identifiable {
    var id = UUID()
    var name: String
    var values = ""

    func dictionary() throws -> [String:String] {
        var pairs: [String:String] = [:]
        for line in values.components(separatedBy: .newlines) where !line.trimmed.isEmpty && !line.trimmed.hasPrefix("#") {
            let fields = line.split(separator: "=", maxSplits: 1, omittingEmptySubsequences: false)
            let key = String(fields[0]).trimmed
            guard fields.count == 2, key.variableKey, pairs[key] == nil else {
                throw ClientError("Use a unique key=value per line. Check \(key).")
            }
            pairs[key] = String(fields[1]).trimmed
        }
        return pairs
    }
}

struct Resolver {
    let values: [String:String]
    static let pattern = try! NSRegularExpression(pattern: #"\{\{([a-zA-Z_][a-zA-Z0-9_.-]*)\}\}"#)
    func expand(_ text: String) throws -> String {
        guard text.contains("{{") else { return text }
        let ns = text as NSString
        var output = "", position = 0
        for item in Self.pattern.matches(in: text, range: NSRange(location: 0, length: ns.length)) {
            let key = ns.substring(with: item.range(at: 1))
            guard let value = values[key] else { throw ClientError("Missing {{\(key)}}. Add it in Environments before sending.") }
            guard output.utf8.count + value.utf8.count < 16 << 20 else { throw ClientError("Expanded request too large.") }
            output += ns.substring(with: NSRange(location: position, length: item.range.location - position)) + value
            position = NSMaxRange(item.range)
        }
        return output + ns.substring(from: position)
    }

    func resolve(_ draft: Request) throws -> Request {
        var r = draft
        r.url = try expand(r.url)
        r.headers = try expand(r.headers)
        r.params = try expand(r.params)
        r.body = try expand(r.body)
        r.variables = try expand(r.variables)
        r.operation = try expand(r.operation)
        r.rpc = try expand(r.rpc)
        if let key = r.bearerVariable, !key.isEmpty {
            guard key.variableKey, let value = values[key], !value.isEmpty else { throw ClientError("Missing bearer variable {{\(key)}}.") }
            r.token = value
        }
        return r
    }
}

extension Session {
    // Never run imported scripts. Each line is a declarative check or JSON capture.
    func evaluate(_ rules: String) {
        var captured: [String:String] = [:]
        let json = try? JSONSerialization.jsonObject(with: Data(response.content.utf8))
        func lookup(_ path: String) -> String? {
            var node: Any? = json
            for key in path.components(separatedBy: ".") {
                if let items = node as? [Any], let i = Int(key), items.indices.contains(i) { node = items[i] }
                else { node = (node as? [String:Any])?[key] }
            }
            if let number = node as? NSNumber {
                if CFGetTypeID(number) == CFBooleanGetTypeID() { return number.boolValue ? "true" : "false" }
                return number.stringValue
            }
            return node as? String
        }
        var passed = true
        for line in rules.components(separatedBy: .newlines).map(\.trimmed) where !line.isEmpty && !line.hasPrefix("#") {
            let fields = line.split(separator: " ", maxSplits: 1).map(String.init)
            var ok = false
            if fields.count == 2 {
                let arg = fields[1].trimmed
                let pair = arg.components(separatedBy: "=")
                switch fields[0] {
                case "status": ok = response.status.components(separatedBy: " ").first == arg
                case "contains": ok = response.content.contains(arg)
                case "json": ok = pair.count > 1 && lookup(pair[0].trimmed) == pair.dropFirst().joined(separator: "=").trimmed
                case "capture":
                    if pair.count == 2, pair[0].trimmed.variableKey, let value = lookup(pair[1].trimmed),
                       !value.contains(where: \.isNewline) {
                        captured[pair[0].trimmed] = value
                        ok = true
                    }
                default: break
                }
            }
            results.append((ok ? "✓  " : "✕  ") + line)
            passed = passed && ok
        }
        if !captured.isEmpty && passed && !response.failed { capture(captured) }
        else if !captured.isEmpty { results.append("Captures skipped because the request or checks failed.") }
        if !passed { response.failed = true; outputTab = "Tests" }
    }
}
