import SwiftUI

extension Checks {
    @MainActor static func projects(_ helper: URL, _ base: String, _ directory: URL) throws {
        let storage = directory.appendingPathComponent("legacy.json")
        let old = Entry(name: "Legacy", request: Request(kind: .http, url: base))
        let data = try JSONEncoder().encode([old])
        try data.write(to: storage)
        let w = Workspace(executable: helper, storage: storage)
        check(w.saved.first?.name == "Legacy", "legacy migration")
        let home = w.projectID
        w.createProject("Studio", source: directory)
        let studio = w.projectID, env = w.project.environment.id
        check(w.saved.isEmpty && w.recent.isEmpty && studio != home, "isolated source project")
        w.update { p in
            p.environments[0].values = "baseUrl=\(base)\nname=Anna\nsession=abc=="
            p.environments.append(APIEnvironment(name: "Staging"))
        }
        w.secrets[env] = ["key":"myPrivateValue"]
        let test = w.current
        test.request.url = "{{baseUrl}}/echo"
        test.request.headers = "X-Custom: {{key}}\nAuthorization: Bearer {{key}}\nX-API-Key: personalSecret"
        test.request.method = "POST"
        test.request.params = "name={{name}}"
        test.request.body = #"{"x":"{{name}}"}"#
        test.request.checks = "status 201\ncontains Anna\njson method=POST\ncapture token=custom"
        test.start()
        wait { !test.busy }
        check(!test.response.failed && test.results.count == 4 && w.secrets[env]?["token"] == "myPrivateValue", "capture chain")
        check(w.recent.first?.request.url == "{{baseUrl}}/echo" && test.request.params == "name={{name}}", "unresolved history")
        w.beginSave()
        w.name = "Login"
        w.folder = "Accounts / Users"
        w.save()
        check(!test.dirty && w.saved.count == 1 && w.project.paths == ["Accounts","Accounts/Users"], "nested folder")
        w.beginSave()
        w.name = "Sign in"
        w.save()
        check(w.saved.count == 1 && w.saved[0].request.headers.contains("{{key}}") && !w.saved[0].request.headers.contains("personalSecret"), "update and redact")
        w.changeFolder(from:"Accounts", to:"Auth")
        check(w.saved[0].folder == "Auth/Users", "move folder")
        let second = Request(kind: .http, url: "{{baseUrl}}/echo", checks: "status 201\njson auth=Bearer myPrivateValue", bearerVariable: "token")
        w.newTab(.http, draft: second)
        let tab = w.current
        tab.start()
        wait { !tab.busy }
        check(!tab.response.failed && tab.response.content.contains("Bearer myPrivateValue"), "chained request")
        w.open(w.saved[0])
        check(w.current === test && w.tabs.count == 2, "reuse saved tab")
        w.move(tab, to: 0)
        check(w.tabs[0] === tab && w.tabs[1] === test && w.current === test, "move tab")
        w.move(tab, to: 5)
        w.move(tab, to: 1)
        check(w.tabs[0] === test && w.tabs[1] === tab, "move tab back")
        w.choose(home)
        check(w.saved.first?.id == old.id && w.recent.isEmpty && w.secrets[w.project.environment.id] == nil, "separate histories and secrets")
        w.createProject("Other", source: directory.appendingPathComponent("."))
        check(w.projectID == studio && w.projects.count == 2 && w.tabs.last === tab && w.current === test, "source reopens drafts")
        test.request = test.request.withoutCredentials
        w.switchEnvironment(w.project.environments[1].id)
        tab.start()
        check(tab.response.failed && tab.response.body.contains("Missing") && !tab.busy, "missing variables prevent send")
        w.switchEnvironment(env)
        tab.request.checks = "status 404\ncapture unused=method"
        tab.start()
        wait { !tab.busy }
        check(tab.response.failed && w.secrets[env]?["unused"] == nil, "failed assertion blocks capture")
        w.finish()
        let reload = Workspace(executable: helper, storage: storage)
        check(reload.projectID == studio && reload.current.entryID == test.entryID && reload.tabs.count == 1, "saved tabs restored")
        check(reload.secrets.isEmpty && reload.recent.isEmpty, "ephemeral state")
        let serialized = try String(contentsOf: directory.appendingPathComponent("legacy-projects.json"), encoding:.utf8)
        let legacy = try Data(contentsOf: storage)
        check(legacy == data && !serialized.contains("myPrivateValue") && !serialized.contains("personalSecret"), "legacy untouched, no resolved values")
        let exported = try CollectionFile(folders: w.project.paths, requests: w.saved).data()
        let file = try CollectionFile.parse(exported)
        check(file.requests.count == 1 && file.requests[0].folder == "Auth/Users" && !String(decoding: exported, as: UTF8.self).contains(base), "portable collection")
        let postman = #"{"info":{"name":"Store"},"item":[{"name":"Products","item":[{"name":"List","request":{"method":"GET","url":{"raw":"{{baseUrl}}/products"},"header":[{"key":"Cookie","value":"secret"}]}},{"name":"Unsupported","request":{"url":"x","body":{"mode":"formdata"}}}]}]}"#
        let imports = try CollectionFile.parse(Data(postman.utf8))
        check(imports.requests[0].folder == "Store/Products" && imports.skipped == 1 && imports.requests[0].request.headers.isEmpty, "Postman import")
        let spec = #"{"openapi":"3.0.0","info":{"title":"Shop"},"paths":{"/products/{id}":{"get":{"tags":["Items"],"summary":"Product","parameters":[{"in":"query","name":"limit","required":true}]}}}}"#
        let products = try CollectionFile.parse(Data(spec.utf8)).requests
        check(products[0].folder == "Shop/Items" && products[0].request.url == "{{baseUrl}}/products/{{id}}" && products[0].request.params == "limit={{limit}}\n", "OpenAPI templates")
        let command = #"curl 'https://example.com' -H 'Content-Type: application/json' -d '{"name":"O'\''Brien"}'"#
        let c = try Curl.parse(command)
        let roundtrip = try Curl.parse(Curl.format(c))
        check(c.method == "POST" && c.body.contains("O'Brien") && roundtrip == c, "curl literal round trip")
        check((try? Curl.parse("curl --insecure https://example.com")) == nil, "reject unsupported options")
        let first = Entry(name: "Login", request: Request(kind: .http, url: "{{baseUrl}}/echo", headers: "X-Custom: value", checks: "capture auth=custom"))
        let next = Entry(name: "Next", request: Request(kind: .http, url: "{{baseUrl}}/echo", checks: "json auth=Bearer value", bearerVariable: "auth"))
        let failure = Entry(name: "Failure", request: Request(kind: .http, url: "{{baseUrl}}/echo", checks: "status 404"))
        let slow = Entry(name: "Slow", request: Request(kind: .http, url: "{{baseUrl}}/wait"))
        reload.update { $0.entries += [first,next,failure,slow] }
        let run = CollectionRun()
        run.start([first.id,next.id,failure.id,slow.id], in: reload, stopOnError: true)
        wait { run.running == nil }
        check(run.results[next.id]?.hasPrefix("✓") == true && run.results[failure.id]?.hasPrefix("✕") == true && run.results[slow.id] == nil, "ordered runner, stop on error")
        run.start([slow.id,next.id], in: reload, stopOnError: false)
        wait { run.running?.busy == true }
        run.stop()
        check(run.results[slow.id] == "Stopped" && run.results[next.id] == nil, "stop runner")
        print("Projects, tabs, environments, captures, migration, collections and runner tests passed")
    }
}
