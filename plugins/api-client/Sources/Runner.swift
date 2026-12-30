import SwiftUI

/// Sends several saved requests one after another.
struct Runner: View {
    @ObservedObject var workspace: Workspace
    @State private var selection: [UUID] = []
    @StateObject private var run = CollectionRun()
    @State private var stopOnError = true
    @State private var path = ""
    @State private var opened: UUID?
    private var visible: [Entry] {
        workspace.saved.filter { $0.request.kind != .websocket && (path.isEmpty || $0.folder == path || ($0.folder ?? "").hasPrefix(path + "/")) }
    }

    var body: some View {
        let busy = run.running != nil
        VStack(alignment: .leading, spacing: Gap.block) {
            Text("They are really sent to \(workspace.project.environment.name), in the order you check them.")
                .font(.system(size: 12)).foregroundStyle(.secondary).padding(.horizontal, Gap.edge).padding(.top, Gap.small - Gap.block)
            HStack(spacing: Gap.block) {
                Picker("", selection: $path) {
                    Text("All folders").tag("")
                    ForEach(workspace.project.paths, id: \.self) { Text($0.short(50)).tag($0) }
                }.labelsHidden().frame(width: 240, alignment: .leading).withoutFocusRings().onChange(of: path) { _ in selection = []; run.clear() }
                Spacer()
                TextButton(title: "Select All") { for entry in visible where !selection.contains(entry.id) { selection.append(entry.id) } }
                TextButton(title: "Clear") { selection = []; run.clear() }
            }
            .disabled(busy).padding(.horizontal, Gap.edge)
            ScrollView { LazyVStack(alignment: .leading, spacing: 0) { ForEach(visible) { entry in row(entry, busy) } } }.frame(height: 280)
            HStack {
                Toggle("Stop at the first failure", isOn: $stopOnError).disabled(busy)
                Spacer()
                if busy {
                    ProgressView().controlSize(.small)
                    Button("Stop") { run.stop() }
                } else {
                    Button("Close") { workspace.sheet = nil }.keyboardShortcut(.cancelAction)
                    Button(selection.isEmpty ? "Run" : "Run \(selection.count)") { run.start(selection, in: workspace, stopOnError: stopOnError) }
                        .keyboardShortcut(.defaultAction).disabled(selection.isEmpty || workspace.busy)
                }
            }
            .padding(.horizontal, Gap.edge)
        }
        .interactiveDismissDisabled(busy).onDisappear { run.stop() }
    }

    @ViewBuilder private func row(_ entry: Entry, _ busy: Bool) -> some View {
        let result = run.results[entry.id] ?? "", detail = run.details[entry.id]
        HStack(spacing: 8) {
            Toggle("", isOn: checked(entry.id)).labelsHidden().disabled(busy).accessibilityLabel(entry.name)
            Text(selection.firstIndex(of: entry.id).map { "\($0 + 1)" } ?? "").font(.system(size: 11).monospacedDigit()).foregroundStyle(.tertiary).frame(width: 18)
            entry.request.tagView.frame(width: 36, alignment: .leading)
            Text(entry.name).font(.system(size: 13)).lineLimit(1).layoutPriority(1)
            Text(entry.folder ?? "").font(.system(size: 11)).foregroundStyle(.tertiary).lineLimit(1)
            Spacer(minLength: 8)
            Text(result).font(.system(size: 12).monospacedDigit()).lineLimit(1)
                .foregroundStyle(result.hasPrefix("✕") ? Color(nsColor: .apiRed) : result.hasPrefix("✓") ? Color(nsColor: .apiGreen) : .secondary)
            if detail != nil {
                Image(systemName: "chevron.right").font(.system(size: 9, weight: .bold)).foregroundStyle(.tertiary).rotationEffect(.degrees(opened == entry.id ? 90 : 0))
            }
        }
        .padding(.horizontal, Gap.edge).frame(height: Gap.row).contentShape(Rectangle()).help(entry.request.url)
        .onTapGesture {
            if detail != nil { opened = opened == entry.id ? nil : entry.id } else if !busy { checked(entry.id).wrappedValue.toggle() }
        }
        if let detail, opened == entry.id {
            Text(detail.trimmed).textSelection(.enabled).font(.system(size: 11, design: .monospaced)).foregroundStyle(.secondary)
                .frame(maxWidth: .infinity, alignment: .leading).padding(.leading, 112).padding(.trailing, Gap.edge).padding(.vertical, Gap.small)
        }
    }

    private func checked(_ id: UUID) -> Binding<Bool> {
        Binding(get: { selection.contains(id) }, set: { enabled in
            selection.removeAll { $0 == id }
            if enabled { selection.append(id) }
        })
    }
}
