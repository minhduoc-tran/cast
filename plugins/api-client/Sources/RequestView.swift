import SwiftUI
import UniformTypeIdentifiers

/// The address on top, below it what is sent and, beside that, what came back.
struct RequestView: View {
    @ObservedObject var session: Session
    @ObservedObject var workspace: Workspace
    @State private var bulk = false
    @FocusState private var addressFocused: Bool
    private var kind: APIKind { session.request.kind }
    private var showsFields: Bool { ["Headers", "Params", "Metadata"].contains(session.panel) }
    private var editing: Binding<String> {
        switch session.panel {
        case "Tests": return Binding(get: { session.request.checks ?? "" }, set: { session.request.checks = $0 })
        case "Notes": return Binding(get: { session.request.notes ?? "" }, set: { session.request.notes = $0 })
        case "Params": return $session.request.params
        case "Headers", "Metadata": return $session.request.headers
        case "Variables": return $session.request.variables
        default: return $session.request.body
        }
    }

    var body: some View {
        VStack(spacing: 0) {
            address.padding(.horizontal, Gap.edge).frame(height: Gap.bar)
            if kind == .grpc { grpcOptions.padding(.horizontal, Gap.edge).frame(height: Gap.row) }
            if kind == .graphql {
                TextField("Operation name, when there are several", text: $session.request.operation)
                    .textFieldStyle(.plain).font(.system(size: 12, design: .monospaced)).disabled(session.busy)
                    .padding(.horizontal, Gap.edge).frame(height: Gap.row)
            }
            HSplitView {
                editor.frame(minWidth: 330, idealWidth: 400, maxWidth: .infinity, maxHeight: .infinity)
                ResponseView(session: session).frame(minWidth: 330, idealWidth: 480, maxWidth: .infinity, maxHeight: .infinity)
            }
            .padding(.top, Gap.small)
        }
        .onAppear { if session.request.url.isEmpty { addressFocused = true } }
    }

    // MARK: Address

    private var address: some View {
        let cancel = session.busy && !session.connected
        return HStack(spacing: Gap.item) {
            HStack(spacing: Gap.item) {
                Menu {
                    ForEach(["GET", "POST", "PUT", "PATCH", "DELETE", "HEAD", "OPTIONS"], id: \.self) { method in
                        Button(method) { choose(method) }
                    }
                    Divider()
                    ForEach(APIKind.allCases.filter { $0 != .http }) { item in Button(item.title) { workspace.newTab(item, draft: Request(kind: item)) } }
                } label: {
                    Text(kind == .http ? session.request.method : kind.title).font(.system(size: 13, weight: .semibold)).foregroundColor(session.request.tint)
                }
                .menuStyle(.borderlessButton).fixedSize().focusable(false).help("Method or protocol").padding(.leading, Gap.menu - Gap.edge)
                TextField(kind.placeholder, text: $session.request.url)
                    .textFieldStyle(.plain).font(.system(size: 14, design: .monospaced)).focused($addressFocused)
                    .onSubmit { session.start() }
                    .onChange(of: session.request.url) { _ in session.methods = [] }
                    .disabled(session.busy)
                if kind == .grpc {
                    BarButton(symbol: session.request.tls ? "lock.fill" : "lock.open", help: session.request.tls ? "TLS is on" : "TLS is off", on: session.request.tls) {
                        session.request.tls.toggle()
                        session.methods = []
                    }.disabled(session.busy)
                }
            }
            .padding(.leading, Gap.inner).padding(.trailing, kind == .grpc ? 0 : Gap.inner).frame(height: Gap.field).filled()
            if session.connected { TextButton(title: "Disconnect", help: "⌘.", color: Color(nsColor: .apiRed)) { session.stop() } }
            Button { if cancel { session.stop() } else { session.start() } } label: {
                Text(cancel ? "Cancel" : kind == .websocket && !session.connected ? "Connect" : "Send")
                    .font(.system(size: 13, weight: .medium)).foregroundStyle(cancel ? Color.primary : .white)
                    .frame(width: 72, height: Gap.field)
                    .background(RoundedRectangle(cornerRadius: 7, style: .continuous).fill(cancel ? Color.primary.opacity(0.1) : .accentColor))
                    .contentShape(Rectangle())
            }
            .buttonStyle(.plain).help(cancel ? "⌘." : "⌘Return")
        }
    }

    /// A method is part of this request. Another protocol is another request, see the menu.
    private func choose(_ method: String) {
        guard kind == .http else { return workspace.newTab(.http, draft: { var new = Request(kind: .http); new.method = method; return new }()) }
        guard !session.busy else { return }
        session.request.method = method
        session.panel = ["GET", "HEAD", "OPTIONS"].contains(method) ? "Params" : "Body"
    }

    private var grpcOptions: some View {
        HStack(spacing: Gap.item) {
            TextField("package.Service/Method", text: $session.request.rpc)
                .textFieldStyle(.plain).font(.system(size: 12, design: .monospaced))
            if !session.methods.isEmpty {
                Menu("Methods") { ForEach(session.methods, id: \.self) { name in Button(name) { session.request.rpc = name } } }
                    .menuStyle(.borderlessButton).font(.system(size: 12, weight: .medium)).fixedSize()
            }
            TextButton(title: "Discover", help: "List the methods of the server or of the .proto file") { session.start(discover: true) }
            TextButton(title: session.request.protoFile.isEmpty ? "Load .proto…" : URL(fileURLWithPath: session.request.protoFile).lastPathComponent.short(22),
                       help: "Without one, the server is asked for its methods") { chooseProto() }.fixedSize()
            if !session.request.protoFile.isEmpty {
                Button { session.request.protoFile = ""; session.methods = [] } label: { Image(systemName: "xmark.circle.fill").foregroundStyle(.tertiary) }
                    .buttonStyle(.plain).help("Ask the server instead").padding(.leading, -Gap.small)
            }
        }
        .disabled(session.busy)
    }

    private func chooseProto() {
        let panel = NSOpenPanel()
        panel.directoryURL = workspace.project.root.map { URL(fileURLWithPath: $0) }
        panel.allowedContentTypes = [UTType(filenameExtension: "proto") ?? .data]
        guard panel.runModal() == .OK, let file = panel.url else { return }
        session.request.protoFile = file.path
        session.methods = []
    }

    // MARK: Editor

    private var editor: some View {
        VStack(alignment: .leading, spacing: 0) {
            HStack(spacing: Gap.item) {
                PanelTabs(items: kind.panels + (kind == .websocket ? ["Notes"] : ["Tests", "Notes"]), counts: counts, selected: $session.panel)
                Spacer(minLength: 0)
                if showsFields {
                    BarButton(symbol: "text.alignleft", help: bulk ? "Edit as a table" : "Edit as text", on: bulk) { bulk.toggle() }
                } else if ["Body", "Variables", "Message"].contains(session.panel) {
                    BarButton(symbol: "curlybraces", help: "Format JSON") {
                        if let text = prettyJSON(editing.wrappedValue) { editing.wrappedValue = text } else { workspace.notice = "This is not valid JSON, or larger than 512 KB." }
                    }.disabled(session.busy || editing.wrappedValue.isEmpty)
                }
            }
            .padding(.leading, Gap.edge).padding(.trailing, Gap.icon).frame(height: Gap.row).ruled()
            panel
        }
    }

    private var counts: [String: Int] {
        func lines(_ text: String?) -> Int { (text ?? "").components(separatedBy: "\n").filter { !$0.trimmed.isEmpty }.count }
        return ["Params": lines(session.request.params), "Headers": lines(session.request.headers), "Metadata": lines(session.request.headers),
                "Tests": lines(session.request.checks)]
    }

    @ViewBuilder private var panel: some View {
        let locked = session.busy && !(session.connected && session.panel == "Message")
        if showsFields && !bulk {
            FieldsView(text: editing, params: session.panel == "Params", locked: locked).id(session.panel)
        } else if session.panel == "Auth" {
            auth(locked)
        } else {
            CodeView(text: editing, placeholder: placeholder, readOnly: locked).id(session.panel)
        }
    }

    private func auth(_ locked: Bool) -> some View {
        let stored = session.request.bearerVariable != nil
        return VStack(alignment: .leading, spacing: 0) {
            Picker("", selection: Binding(get: { stored }, set: {
                session.request.bearerVariable = $0 ? "token" : nil
                session.request.token = ""
            })) {
                Text("Bearer token").tag(false)
                Text("From a variable").tag(true)
            }
            .labelsHidden().pickerStyle(.radioGroup).horizontalRadioGroupLayout().frame(height: Gap.row)
            Group {
                if stored { TextField("Name of the variable", text: Binding(get: { session.request.bearerVariable ?? "" }, set: { session.request.bearerVariable = $0 })) }
                else { SecureField("Paste a token. It is not saved.", text: $session.request.token) }
            }
            .textFieldStyle(.plain).font(.system(size: 13, design: .monospaced)).padding(.horizontal, Gap.inner).frame(height: Gap.field).filled()
            Text("For another scheme add a header, such as X-API-Key: {{apiKey}}.").font(.system(size: 12)).foregroundStyle(.tertiary)
                .fixedSize(horizontal: false, vertical: true).padding(.top, Gap.small)
            Spacer()
        }
        .disabled(locked).padding(.horizontal, Gap.edge).padding(.top, Gap.small)
    }

    private var placeholder: String {
        switch session.panel {
        case "Notes": return "What this request is for…"
        case "Tests": return "One rule per line, for example:\n\nstatus 200\njson data.id=42\ncontains success\ncapture token=data.access_token"
        case "Params": return "key=value, one per line"
        case "Headers", "Metadata": return "Name: value, one per line"
        case "Query": return "query { … }"
        case "Variables": return "{ \"id\": 1 }"
        case "Message": return kind == .grpc ? "The message as JSON" : "Text or JSON"
        default: return "JSON or text"
        }
    }
}
