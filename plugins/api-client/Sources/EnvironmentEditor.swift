import SwiftUI

struct EnvironmentEditor: View {
    @ObservedObject var workspace: Workspace
    @State private var items: [APIEnvironment]
    @State private var id: UUID
    @State private var secrets: [UUID:[String:String]]
    @State private var key = ""
    @State private var value = ""

    init(workspace: Workspace) {
        self.workspace = workspace
        _items = State(initialValue: workspace.project.environments)
        _id = State(initialValue: workspace.project.environment.id)
        _secrets = State(initialValue: workspace.secrets)
    }

    var body: some View {
        let index = items.firstIndex { $0.id == id } ?? 0
        VStack(alignment: .leading, spacing: 0) {
            HStack(spacing: Gap.item) {
                Picker("", selection: $id) { ForEach(items) { env in Text(env.name.isEmpty ? "Unnamed" : env.name.short(40)).tag(env.id) } }
                    .labelsHidden().frame(width: 160).withoutFocusRings()
                TextField("Name", text: $items[index].name).textFieldStyle(.roundedBorder)
                HStack(spacing: 0) {
                    BarButton(symbol: "plus", help: "New environment") { add(APIEnvironment(name: "Environment \(items.count + 1)")) }
                    BarButton(symbol: "plus.square.on.square", help: "Duplicate") { add(APIEnvironment(name: items[index].name + " copy", values: items[index].values)) }
                    BarButton(symbol: "trash", help: "Remove", action: { remove(index) }).disabled(items.count == 1)
                }.padding(.trailing, Gap.icon - Gap.edge)
            }
            .padding(.horizontal, Gap.edge)
            heading("Variables", "Use as {{name}}. Saved on this Mac.")
            FieldsView(text: $items[index].values, params: true, locked: false, names: ("name", "value")).id(id).frame(height: Gap.field * 4)
            heading("Secrets", "Gone when the app quits. They win over variables.")
            let names = (secrets[id] ?? [:]).keys.sorted()
            VStack(spacing: 0) {
                // The sheet must not outgrow the window: from the fifth on they scroll.
                ScrollView { LazyVStack(spacing: 0) { ForEach(names, id: \.self) { name in
                    HStack(spacing: Gap.item) {
                        Text(name).lineLimit(1).truncationMode(.middle).frame(width: 130, alignment: .leading)
                        Text("••••••••").foregroundStyle(.secondary)
                        Spacer()
                        Button { secrets[id]?[name] = nil } label: { Image(systemName: "xmark").font(.system(size: 9, weight: .bold)).foregroundStyle(.tertiary) }
                            .buttonStyle(.plain).help("Remove")
                    }.frame(height: Gap.field).ruled()
                } } }.frame(height: CGFloat(min(names.count, 4)) * Gap.field)
                HStack(spacing: Gap.item) {
                    TextField("name", text: $key).frame(width: 130)
                    SecureField("value", text: $value).onSubmit { if ready { setSecret() } }
                    TextButton(title: "Add", color: .accentColor, action: setSecret).disabled(!ready)
                }.textFieldStyle(.plain).frame(height: Gap.field).ruled()
            }
            .font(.system(size: 13, design: .monospaced)).padding(.horizontal, Gap.edge).padding(.bottom, Gap.block)
            DialogFooter(action: "Save and Use", cancel: { workspace.sheet = nil }, perform: save)
        }
        .onChange(of: id) { _ in key = ""; value = "" }
    }

    private func heading(_ title: String, _ note: String) -> some View {
        HStack(alignment: .firstTextBaseline, spacing: Gap.small) {
            Text(title).font(.system(size: 12, weight: .semibold))
            Text(note).font(.system(size: 12)).foregroundStyle(.tertiary)
        }
        .padding(.horizontal, Gap.edge).padding(.top, Gap.block)
    }

    private var ready: Bool { key.trimmed.variableKey && !value.isEmpty }
    private func setSecret() { secrets[id, default: [:]][key.trimmed] = value; key = ""; value = "" }
    private func add(_ item: APIEnvironment) { items.append(item); id = item.id }
    private func remove(_ index: Int) {
        guard workspace.confirm("Remove this environment?", "Its values and session secrets will be removed on save.", "Remove") else { return }
        secrets[id] = nil
        items.remove(at: index)
        id = items[0].id
    }

    private func save() {
        guard !workspace.busy else { workspace.notice = "Stop active connections before changing environments."; return }
        if !key.isEmpty || !value.isEmpty {
            guard ready else { workspace.notice = "Complete the secret name and value."; return }
            setSecret()
        }
        do {
            var names = Set<String>()
            for item in items {
                guard !item.name.trimmed.isEmpty, names.insert(item.name.trimmed.lowercased()).inserted else { throw ClientError("Use a unique name for each environment.") }
                _ = try item.dictionary()
            }
            if id != workspace.project.environment.id && !workspace.prepareEnvironmentChange() { return }
            if workspace.update({ $0.environments = items; $0.selectedEnvironment = id }) {
                workspace.secrets = secrets
                workspace.tabs.forEach { $0.methods = [] }
                workspace.sheet = nil
            }
        } catch { workspace.notice = error.localizedDescription }
    }
}
