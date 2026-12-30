import SwiftUI

/// The saved requests of a project.
struct LibraryView: View {
    @ObservedObject var workspace: Workspace
    let fullScreen: Bool
    let hide: () -> Void
    private var p: Project { workspace.project }
    private var filtered: [Entry] {
        (workspace.history ? workspace.recent : workspace.saved).filter {
            workspace.search.isEmpty || [$0.name, $0.request.badge, $0.request.url, $0.folder ?? "", $0.request.rpc]
                .joined(separator: " ").localizedCaseInsensitiveContains(workspace.search)
        }
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            // Beside the traffic lights.
            HStack(spacing: 0) {
                Spacer()
                BarButton(symbol: "clock.arrow.circlepath", help: workspace.history ? "Show saved requests" : "Show history", on: workspace.history) { workspace.history.toggle() }
                BarButton(symbol: "sidebar.left", help: "Hide requests", action: hide)
            }
            .padding(.trailing, Gap.icon).frame(height: Gap.top).background(WindowDragArea())
            // Level with the address, and the filter with the tabs beside it.
            projectMenu.padding(.horizontal, Gap.menu).frame(height: Gap.bar)
            HStack(spacing: 6) {
                Image(systemName: "magnifyingglass").font(.system(size: 11, weight: .medium)).foregroundStyle(.tertiary)
                TextField(workspace.history ? "Filter history" : "Filter", text: $workspace.search).textFieldStyle(.plain).font(.system(size: 13))
                if !workspace.search.isEmpty {
                    Button { workspace.search = "" } label: { Image(systemName: "xmark.circle.fill").foregroundStyle(.tertiary) }.buttonStyle(.plain).help("Clear")
                }
            }
            .padding(.horizontal, Gap.inner).frame(height: Gap.row).filled().padding(.horizontal, Gap.item).padding(.top, Gap.small)
            ScrollView(showsIndicators: false) {
                LazyVStack(alignment: .leading, spacing: 0) { library }.padding(.horizontal, Gap.item).padding(.vertical, Gap.small)
            }
            footer
        }
    }

    private var footer: some View {
        HStack(spacing: 2) {
            if workspace.history {
                TextButton(title: "Clear History") { workspace.recent = [] }.disabled(workspace.recent.isEmpty).padding(.leading, Gap.edge - Gap.icon)
                Spacer()
            } else {
                BarButton(symbol: "folder.badge.plus", help: "New folder") { workspace.name = ""; workspace.sheet = .folder("") }
                Menu { importItems } label: { Image(systemName: "square.and.arrow.down").font(.system(size: 13, weight: .medium)) }
                    .menuStyle(.borderlessButton).menuIndicator(.hidden).frame(width: 28, height: 28).focusable(false).help("Import")
                BarButton(symbol: "square.and.arrow.up", help: "Export as JSON") { workspace.exportCollection() }.disabled(workspace.saved.isEmpty)
                Spacer()
                BarButton(symbol: "play", help: "Run several requests") { workspace.sheet = .runner }.disabled(workspace.saved.isEmpty)
            }
        }
        .padding(.horizontal, Gap.icon).frame(height: Gap.bar)
    }

    @ViewBuilder private var importItems: some View {
        if let root = p.root {
            ForEach(["cast-requests.json", "openapi.json", "swagger.json", "docs/openapi.json", "docs/swagger.json"], id: \.self) { file in
                let url = URL(fileURLWithPath: root).appendingPathComponent(file)
                if FileManager.default.fileExists(atPath: url.path) { Button("Import \(file)") { workspace.importFile(url) } }
            }
            Divider()
        }
        Button("OpenAPI, Postman or Cast JSON…") { workspace.importCollection() }
        Button("Paste cURL…") { workspace.sheet = .curl }
    }

    private var projectMenu: some View {
        Menu {
            ForEach(workspace.projects) { item in
                Toggle(item.name, isOn: Binding(get: { item.id == p.id }, set: { _ in workspace.choose(item.id) }))
            }
            Divider()
            Button("Open Source Folder…") { workspace.openSource() }
            Button("New Project…") { workspace.name = ""; workspace.sheet = .project }
            Divider()
            Button("Rename…") { workspace.name = p.name; workspace.sheet = .renameProject }
            Button("Link to Folder…") { workspace.openSource(relink: true) }
            if let path = p.root {
                Button("Show in Finder") { NSWorkspace.shared.selectFile(nil, inFileViewerRootedAtPath: path) }
            }
            Button("Delete…", role: .destructive) { workspace.deleteProject() }.disabled(workspace.projects.count < 2)
        } label: { Text(p.name.short(24)).font(.system(size: 14, weight: .semibold)) }
        .menuStyle(.borderlessButton).fixedSize(horizontal: false, vertical: true).focusable(false).help(p.root ?? "Kept on this Mac only")
    }

    // MARK: Rows

    @ViewBuilder private var library: some View {
        let matches = filtered
        if workspace.history {
            if matches.isEmpty { hint(workspace.search.isEmpty ? "Sent requests show up here." : "Nothing found") }
            ForEach(matches) { entry in EntryRow(entry: entry, selected: false) { workspace.open(entry) } }
        } else if !workspace.search.isEmpty {
            if matches.isEmpty { hint("Nothing found") }
            ForEach(matches) { entry in row(entry, path: entry.folder) }
        } else if p.paths.isEmpty && matches.isEmpty {
            VStack(alignment: .leading, spacing: 0) {
                Text("Requests you save show up here.").font(.system(size: 12)).foregroundStyle(.secondary).lineLimit(1).minimumScaleFactor(0.9).frame(height: Gap.row)
                TextButton(title: "Open Source Folder…", color: .accentColor) { workspace.openSource() }
                TextButton(title: "Import Collection…", color: .accentColor) { workspace.importCollection() }
            }.padding(.horizontal, Gap.inner)
        } else {
            ForEach(tree(matches)) { line in
                switch line.content {
                case .title(let text): hint(text)
                case .gap: Spacer().frame(height: Gap.item)
                case .folder(let path, let count): folderRow(path, count: count)
                case .entry(let entry, let inset, let mark): row(entry, inset: inset, mark: mark)
                }
            }
        }
    }

    /// One flat list. Nested ones kept showing the old name and place of a request after it was renamed or moved.
    private struct Line: Identifiable {
        enum Content { case title(String), gap, folder(String, Int), entry(Entry, CGFloat, Bool) }
        let id: String
        let content: Content
    }

    private func tree(_ entries: [Entry]) -> [Line] {
        let groups = Dictionary(grouping: entries) { $0.folder ?? "" }
        var lines: [Line] = []
        func add(_ entry: Entry, in place: String, _ inset: CGFloat = 0, mark: Bool = true) {
            lines.append(Line(id: place + ":" + entry.id.uuidString, content: .entry(entry, inset, mark)))
        }
        let stars = entries.filter { $0.favorite == true }
        if !stars.isEmpty {
            lines.append(Line(id: "favorites", content: .title("Favorites")))
            stars.forEach { add($0, in: "favorite", mark: false) }
            lines.append(Line(id: "gap", content: .gap))
        }
        groups[""]?.forEach { add($0, in: "") }
        for path in p.paths where !workspace.collapsed.contains(where: { path.hasPrefix($0 + "/") }) {
            lines.append(Line(id: "folder:" + path, content: .folder(path, groups[path]?.count ?? 0)))
            if !workspace.collapsed.contains(path) { groups[path]?.forEach { add($0, in: "in:" + path, indent(path) + 14) } }
        }
        return lines
    }

    private func hint(_ text: String) -> some View {
        Text(text).foregroundStyle(.tertiary).font(.system(size: 11, weight: .medium)).padding(.horizontal, Gap.inner).frame(height: Gap.row)
    }
    private func indent(_ path: String) -> CGFloat { CGFloat(min(4, path.filter { $0 == "/" }.count)) * 14 }

    private func row(_ entry: Entry, path: String? = nil, inset: CGFloat = 0, mark: Bool = true) -> some View {
        EntryRow(entry: entry, path: path, inset: inset, selected: mark && workspace.current.entryID == entry.id) { workspace.open(entry) }
            .contextMenu { actions(entry) }
    }

    private func folderRow(_ path: String, count: Int) -> some View {
        let closed = workspace.collapsed.contains(path)
        return Button {
            if closed { workspace.collapsed.remove(path) } else { workspace.collapsed.insert(path) }
        } label: {
            HStack(spacing: Gap.small) {
                Image(systemName: "chevron.right").font(.system(size: 8, weight: .bold)).foregroundStyle(.tertiary)
                    .rotationEffect(.degrees(closed ? 0 : 90)).frame(width: 8)
                Text(String(path.split(separator: "/").last ?? "")).font(.system(size: 12, weight: .semibold)).foregroundStyle(.secondary).lineLimit(1)
                Spacer(minLength: 0)
            }
            .padding(.leading, Gap.inner + indent(path)).padding(.trailing, Gap.inner).frame(height: Gap.row).contentShape(Rectangle())
        }
        .buttonStyle(.plain).help(path)
        .contextMenu {
            Button("New Subfolder…") { workspace.name = path + "/"; workspace.sheet = .folder("") }
            Button("Rename or Move…") { workspace.name = path; workspace.sheet = .folder(path) }
            Button("Remove Empty Folder") { workspace.update { $0.folders.removeAll { $0 == path } } }
                .disabled(count != 0 || p.paths.contains { $0.hasPrefix(path + "/") })
        }
    }

    @ViewBuilder private func actions(_ entry: Entry) -> some View {
        Button(entry.favorite == true ? "Remove from Favorites" : "Add to Favorites") {
            workspace.update { p in
                if let i = p.entries.firstIndex(where: { $0.id == entry.id }) { p.entries[i].favorite = entry.favorite != true }
            }
        }
        Button("Rename or Move…") { workspace.open(entry); workspace.beginSave() }
        Button("Duplicate…") { workspace.open(entry); workspace.beginSave(copy: true) }
        Divider()
        Button("Delete…", role: .destructive) {
            if workspace.confirm("Delete \(entry.name)?", "The saved request will be removed.", "Delete") { workspace.remove(entry) }
        }
    }
}

private struct EntryRow: View {
    let entry: Entry
    var path: String?
    var inset: CGFloat = 0
    let selected: Bool
    let action: () -> Void
    @State private var hovering = false

    var body: some View {
        Button(action: action) {
            HStack(spacing: 6) {
                // One column, so that the names line up.
                entry.request.tagView.frame(width: 36, alignment: .leading)
                Text(entry.name).font(.system(size: 13)).lineLimit(1)
                Spacer(minLength: 0)
                if let path, !path.isEmpty { Text(path).font(.system(size: 11)).foregroundStyle(.tertiary).lineLimit(1).truncationMode(.head) }
            }
            .padding(.leading, Gap.inner + inset).padding(.trailing, Gap.inner).frame(height: Gap.row)
            .filled(.primary.opacity(selected ? 0.09 : hovering ? 0.04 : 0))
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain).onHover { hovering = $0 }.help(entry.request.url).accessibilityAddTraits(selected ? .isSelected : [])
    }
}
