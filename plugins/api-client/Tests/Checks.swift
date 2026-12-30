import SwiftUI

@main struct Checks {
    static func check(_ ok: Bool, _ description: String) {
        if !ok { print("FAILED: " + description); exit(1) }
    }

    @MainActor static func wait(_ condition: () -> Bool) {
        let deadline = Date().addingTimeInterval(6)
        while !condition() && Date() < deadline { RunLoop.main.run(until: Date().addingTimeInterval(0.016)) }
        check(condition(), "timeout waiting for helper")
    }

    @MainActor static func main() throws {
        signal(SIGPIPE, SIG_IGN)
        let _ = NSApplication.shared
        let compact = #"{"b":[],"a":{ },"n":1.50,"big":12345678901234567890,"s":"x: {\"y\", [\\","l":[1,{"k":null}]}"#
        let spread = "{\n  \"b\": [],\n  \"a\": {},\n  \"n\": 1.50,\n  \"big\": 12345678901234567890,\n  \"s\": \"x: {\\\"y\\\", [\\\\\",\n  \"l\": [\n    1,\n    {\n      \"k\": null\n    }\n  ]\n}"
        check(prettyJSON(compact) == spread && prettyJSON(spread) == spread, "JSON keeps its order, numbers and strings")
        check(prettyJSON("{oops}") == nil, "only JSON is formatted")
        let args = CommandLine.arguments
        let helper = URL(fileURLWithPath: args[1]), store = URL(fileURLWithPath: args[2])
        let addresses = try String(contentsOfFile: args[3], encoding: .utf8).components(separatedBy: " ")
        let base = "http://" + addresses[0]
        let workspace = Workspace(executable: helper, storage: store)
        let http = workspace.current
        func send(_ session: Session, discover: Bool = false) -> Response {
            session.start(discover: discover)
            wait { !session.busy }
            print(session.request.kind.title, session.response.status, String(session.response.content.prefix(160)))
            return session.response
        }
        http.request.url = base + "/echo?authored=1"
        http.request.method = "POST"
        http.request.params = "name=Đức & Nam"
        http.request.headers = "X-Custom: yep\nCookie: secret"
        http.request.token = "tokenSecret"
        http.request.body = #"{"a":"b"}"#
        let echo = send(http)
        let data = try JSONDecoder().decode([String: String].self, from: Data(echo.content.utf8))
        check(echo.status.hasPrefix("201") && echo.headers.contains("X-Cast: ok"), "HTTP status and headers")
        check(data["type"] == "application/json" && data["method"] == "POST" && data["query"] == "Đức & Nam", "method, auto JSON, query")
        check(data["body"] == http.request.body && data["custom"] == "yep" && data["auth"] == "Bearer tokenSecret", "body and headers")
        workspace.beginSave()
        workspace.name = "Echo"
        workspace.save()
        let loaded = Workspace(executable: helper, storage: store)
        let entry = loaded.saved.first!
        check(entry.request.token.isEmpty && entry.request.headers == "X-Custom: yep" && loaded.recent.isEmpty, "save omits token, cookie and history")
        loaded.remove(entry)
        check(loaded.saved.isEmpty, "remove saved request")
        http.request.headers = "Bad line"
        check(send(http).failed, "bad headers")
        http.request.headers = ""
        http.request.url = base + "/big"
        check(send(http).failed, "large response refused")
        http.request.url = base + "/redirect"
        check(send(http).status.hasPrefix("302"), "redirects visible")
        http.request.url = base + "/wait"
        http.start()
        http.stop()
        check(http.response.status == "Cancelled" && !http.busy, "cancel")
        http.request.timeout = 1
        check(send(http).failed, "timeout")

        workspace.active = .graphql
        let gql = workspace.current
        gql.request.url = base + "/graphql"
        gql.request.body = "query GetUser($id: ID!) { user(id: $id) { name } }"
        gql.request.operation = "GetUser"
        gql.request.variables = #"{"id":"42"}"#
        check(send(gql).content.contains("Cast"), "GraphQL operation and variables")
        gql.request.variables = "{}"
        let bad = send(gql)
        check(bad.failed && bad.status.contains("200") && bad.content.contains("bad input"), "GraphQL errors on HTTP 200")
        gql.request.variables = "[]"
        check(send(gql).failed, "reject non-object variables")

        workspace.active = .websocket
        let ws = workspace.current
        ws.request.url = "ws://" + addresses[0] + "/socket"
        ws.start()
        wait { ws.connected || !ws.busy }
        check(ws.connected, "WebSocket upgrade")
        for body in ["first\nline", "xin chào"] {
            ws.request.body = body
            ws.start()
            wait { ws.response.messages.contains("↓  " + body) }
        }
        check(ws.response.messages.count == 4, "both WebSocket directions")
        print("WebSocket echo passed")
        workspace.active = .grpc
        let rpc = workspace.current
        rpc.request.url = addresses[1]
        let method = "grpc.health.v1.Health/Check"
        check(!send(rpc, discover: true).failed && rpc.methods.contains(method), "gRPC reflection")
        rpc.request.rpc = method
        rpc.request.body = #"{"service":"cast"}"#
        check(send(rpc).content.contains("SERVING") && rpc.response.status == "OK", "gRPC call")
        rpc.request.body = #"{"service":"missing"}"#
        check(send(rpc).failed && rpc.response.status == "NotFound", "gRPC status")
        rpc.request.rpc = "grpc.health.v1.Health/Watch"
        rpc.request.body = #"{"service":"cast"}"#
        rpc.start()
        wait { rpc.response.content.contains("SERVING") || !rpc.busy }
        check(rpc.busy && rpc.response.status == "Receiving", "gRPC stream delivers before completion")
        rpc.stop()
        check(!rpc.busy && rpc.response.status == "Cancelled", "cancel gRPC stream")
        rpc.request.protoFile = URL(fileURLWithPath: "Tests/health.proto").path
        check(send(rpc, discover: true).status == "1 methods" && rpc.methods == [method], "local .proto discovery")
        check(send(rpc).status == "OK" && rpc.response.content.contains("1"), "local .proto call")
        check(ws.connected, "protocol switch keeps WebSocket")
        workspace.stopAll()
        check(!ws.connected, "disconnect")
        try projects(helper, base, store.deletingLastPathComponent())
        print("API Client checks passed")
    }
}
