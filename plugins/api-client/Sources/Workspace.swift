import AppKit
import Combine

struct Project: Identifiable, Codable {
    var id = UUID()
    var name: String
    var root: String?
    var entries: [Entry] = []
    var folders: [String] = []
    var environments = [APIEnvironment(name: "Local")]
    var selectedEnvironment: UUID?
    var openEntries: [UUID] = []
    var selectedEntry: UUID?

    var environment: APIEnvironment {
        environments.first { $0.id == selectedEnvironment } ?? environments[0]
    }

    var paths: [String] {
        var set = Set<String>()
        for path in folders + entries.compactMap(\.folder) {
            var prefix = ""
            for part in path.split(separator: "/") {
                prefix = prefix.isEmpty ? String(part) : prefix + "/" + part
                set.insert(prefix)
            }
        }
        return set.sorted { $0.localizedStandardCompare($1) == .orderedAscending }
    }
}

private struct Library: Codable {
    var projects: [Project]
    var current: UUID
}

enum Dialog: Identifiable {
    case save, project, renameProject, folder(String), environments, curl, runner
    var id: String { String(describing: self) }
}

@MainActor
final class Workspace: ObservableObject {
    @Published private(set) var projects: [Project]
    @Published private(set) var projectID: UUID
    @Published private(set) var tabs: [Session] = []
    @Published var selected: UUID?
    @Published var recent: [Entry] = []
    @Published var notice: String?
    @Published var sheet: Dialog?
    @Published var name = ""
    @Published var folder = ""
    @Published var search = ""
    @Published var collapsed = Set<String>()
    @Published var history = false
    @Published var secrets: [UUID:[String:String]] = [:]
    private var cache: [UUID:([Session], UUID?, [Entry])] = [:]
    private let executable: URL
    private let file: URL
    private var unreadable = false
    private var savingID: UUID?
    var project: Project { projects.first { $0.id == projectID }! }
    var saved: [Entry] { project.entries }
    var current: Session { tabs.first { $0.id == selected } ?? tabs[0] }
    var busy: Bool { tabs.contains(where: \.busy) }
    var active: APIKind {
        get { current.request.kind }
        set {
            if let session = tabs.last(where: { $0.request.kind == newValue }) { selected = session.id }
            else { newTab(newValue) }
        }
    }

    init(executable: URL = Bundle.main.bundleURL.appendingPathComponent("Contents/Helpers/CastNetwork"), storage: URL? = nil) {
        self.executable = executable
        let support = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
        let profile = Bundle.main.bundleIdentifier?.contains(".cast.dev.") == true ? "API Client (Dev)" : "API Client"
        let legacy = storage ?? support.appendingPathComponent("Cast/\(profile)/requests.json")
        file = legacy.deletingLastPathComponent().appendingPathComponent(legacy.deletingPathExtension().lastPathComponent + "-projects.json")
        let home = Project(name: "Personal")
        projects = [home]
        projectID = home.id
        do {
            if FileManager.default.fileExists(atPath: file.path) {
                let library = try JSONDecoder().decode(Library.self, from: Data(contentsOf: file))
                guard library.projects.contains(where: { $0.id == library.current }),
                      !library.projects.contains(where: { $0.environments.isEmpty }) else { throw ClientError("Invalid project library.") }
                projects = library.projects
                projectID = library.current
            } else if FileManager.default.fileExists(atPath: legacy.path) {
                projects[0].entries = try JSONDecoder().decode([Entry].self, from: Data(contentsOf: legacy))
            }
        } catch {
            unreadable = true
            notice = "Could not read request library. " + error.localizedDescription
        }
        restore()
    }

    private func restore() {
        if let state = cache.removeValue(forKey: projectID) {
            (tabs, selected, recent) = state
        } else {
            tabs = []
            recent = []
            let p = project
            for id in p.openEntries {
                if let entry = saved.first(where: { $0.id == id }) { open(entry) }
            }
            if tabs.isEmpty { newTab(.http) }
            if let tab = tabs.first(where: { $0.entryID == p.selectedEntry }) { selected = tab.id }
        }
        search = ""
        history = false
        collapsed = []
    }

    func makeSession(_ kind: APIKind, draft: Request?, entryID: UUID?) -> Session {
        let session = Session(kind, executable: executable)
        if let draft { session.load(draft) }
        session.entryID = entryID
        if entryID == nil { session.baseline = Request(kind: kind) }
        session.environmentName = { [weak self] in self?.project.environment.name ?? "" }
        session.resolve = { [weak self] draft in
            guard let self else { throw ClientError("Project closed.") }
            let env = self.project.environment
            let vars = try env.dictionary().merging(self.secrets[env.id] ?? [:]) { _, secret in secret }
            var output = try Resolver(values: vars).resolve(draft)
            if output.kind == .grpc && !output.protoFile.isEmpty && !output.protoFile.hasPrefix("/") {
                guard let root = self.project.root else { throw ClientError("Open the source folder or choose a .proto file.") }
                let path = URL(fileURLWithPath: root).appendingPathComponent(output.protoFile).standardizedFileURL.resolvingSymlinksInPath().path
                guard path.hasPrefix(root + "/") else { throw ClientError("The .proto file must be in the project.") }
                output.protoFile = path
            }
            return output
        }
        session.capture = { [weak self] values in
            guard let self else { return }
            self.secrets[self.project.environment.id, default: [:]].merge(values) { _, value in value }
        }
        session.onRequest = { [weak self] request in
            guard let self else { return }
            let redacted = request.withoutCredentials
            self.recent.removeAll { $0.request == redacted }
            self.recent.insert(Entry(name: request.label, request: redacted), at: 0)
            if self.recent.count > 50 { self.recent.removeLast() }
        }
        return session
    }

    func newTab(_ kind: APIKind, draft: Request? = nil, entryID: UUID? = nil) {
        let session = makeSession(kind, draft: draft, entryID: entryID)
        if tabs.count == 1 && tabs[0].entryID == nil && !tabs[0].dirty && !tabs[0].busy && draft != nil { tabs = [] }
        tabs.append(session)
        selected = session.id
    }

    func open(_ entry: Entry) {
        if let session = tabs.first(where: { $0.entryID == entry.id }) { selected = session.id; return }
        newTab(entry.request.kind, draft: entry.request, entryID: saved.contains(where: { $0.id == entry.id }) ? entry.id : nil)
    }

    func close(_ tab: Session) {
        if (tab.dirty || tab.busy) && !confirm("Close this tab?", "Any unsaved changes will be discarded and its connection stopped.", "Close Tab") { return }
        tab.stop()
        tabs.removeAll { $0 === tab }
        if tabs.isEmpty { newTab(.http) }
        if selected == tab.id { selected = tabs.last?.id }
    }

    func move(_ tab: Session, to index: Int) {
        guard tabs.indices.contains(index), let from = tabs.firstIndex(where: { $0 === tab }), from != index else { return }
        tabs.insert(tabs.remove(at: from), at: index)
    }

    func confirm(_ title: String, _ message: String, _ action: String) -> Bool {
        let alert = NSAlert()
        alert.messageText = title
        alert.informativeText = message
        alert.addButton(withTitle: "Cancel")
        alert.addButton(withTitle: action)
        return alert.runModal() == .alertSecondButtonReturn
    }

    var hasDrafts: Bool { tabs.contains(where: \.dirty) || cache.values.contains { $0.0.contains(where: \.dirty) } }

    private func snapshot() -> [Project] {
        var all = projects
        if let i = all.firstIndex(where: { $0.id == projectID }) {
            all[i].openEntries = tabs.compactMap(\.entryID)
            all[i].selectedEntry = current.entryID
        }
        return all
    }

    @discardableResult private func persist(_ all: [Project], selecting target: UUID? = nil) -> Bool {
        guard !unreadable else { notice = "Cannot update an unreadable library."; return false }
        do {
            let library = Library(projects: all, current: target ?? projectID)
            let data = try JSONEncoder().encode(library)
            try FileManager.default.createDirectory(at: file.deletingLastPathComponent(), withIntermediateDirectories: true, attributes: [.posixPermissions: 0o700])
            try data.write(to: file, options: .atomic)
            if let target, target != projectID {
                cache[projectID] = (tabs, selected, recent)
                projectID = target
                projects = all
                restore()
            } else { projects = all }
            return true
        } catch { notice = error.localizedDescription; return false }
    }

    @discardableResult func update(_ change: (inout Project) -> Void) -> Bool {
        var all = snapshot()
        guard let index = all.firstIndex(where: { $0.id == projectID }) else { return false }
        change(&all[index])
        return persist(all)
    }

    func choose(_ id: UUID) {
        guard id != projectID, projects.contains(where: { $0.id == id }) else { return }
        guard !busy else { notice = "Stop active connections before switching projects."; return }
        persist(snapshot(), selecting: id)
    }

    func createProject(_ title: String, source: URL? = nil) {
        guard !busy else { notice = "Stop active connections before switching projects."; return }
        let path = source?.standardizedFileURL.resolvingSymlinksInPath().path
        if let path, let existing = projects.first(where: { $0.root == path }) { choose(existing.id); return }
        let next = Project(name: title.trimmed, root: path)
        if persist(snapshot() + [next], selecting: next.id) { sheet = nil }
    }

    func openSource(relink: Bool = false) {
        let panel = NSOpenPanel()
        panel.canChooseDirectories = true
        panel.canChooseFiles = false
        panel.prompt = relink ? "Link Folder" : "Open Project"
        guard panel.runModal() == .OK, let url = panel.url else { return }
        if relink {
            let path = url.standardizedFileURL.resolvingSymlinksInPath().path
            guard !projects.contains(where: { $0.root == path && $0.id != projectID }) else { notice = "Already linked to a different project."; return }
            update { $0.root = path }
        } else { createProject(url.lastPathComponent, source: url) }
    }

    func deleteProject() {
        let old = project
        guard !busy, let replacement = projects.first(where: { $0.id != projectID }),
              confirm("Delete \(old.name) from API Client?", "This removes the local requests, environments and drafts. Source files stay untouched.", "Delete Project") else { return }
        if persist(projects.filter { $0.id != old.id }, selecting: replacement.id) {
            cache[old.id] = nil
            for env in old.environments { secrets[env.id] = nil }
        }
    }

    func prepareEnvironmentChange() -> Bool {
        let hasTokens = tabs.contains { $0.request != $0.request.withoutCredentials }
        guard !hasTokens || confirm("Clear literal credentials?", "Switching environments clears directly entered tokens and common credential headers from open tabs. Variable references are kept.", "Clear and Continue") else { return false }
        for tab in tabs {
            tab.methods = []
            tab.request = tab.request.withoutCredentials
            tab.baseline = tab.baseline.withoutCredentials
        }
        return true
    }

    func switchEnvironment(_ id: UUID) {
        guard !busy else { notice = "Stop active connections before switching environments."; return }
        guard project.environment.id != id, prepareEnvironmentChange() else { return }
        update { $0.selectedEnvironment = id }
    }

    func quickSave() {
        guard let old = saved.first(where: { $0.id == current.entryID }) else { beginSave(); return }
        savingID = old.id
        name = old.name
        folder = old.folder ?? ""
        save()
    }

    func beginSave(copy: Bool = false) {
        let old = saved.first { $0.id == current.entryID }
        savingID = copy ? nil : old?.id
        name = (old?.name ?? current.request.label) + (copy ? " copy" : "")
        folder = old?.folder ?? ""
        sheet = .save
    }

    func save() {
        guard !name.trimmed.isEmpty else { return }
        var request = current.request.withoutCredentials
        if let root = project.root, request.protoFile.hasPrefix(root + "/") {
            request.protoFile.removeFirst(root.count + 1)
        }
        let existing = saved.first { $0.id == savingID }
        let entry = Entry(id: existing?.id ?? UUID(), name: name.trimmed, request: request, folder: folder.folderPath, favorite: existing?.favorite)
        if update({ p in
            if let index = p.entries.firstIndex(where: { $0.id == entry.id }) { p.entries[index] = entry }
            else { p.entries.append(entry) }
        }) {
            current.entryID = entry.id
            current.baseline = current.request
            sheet = nil
            history = false
            search = ""
            collapsed = []
        }
    }

    func changeFolder(from old: String, to new: String) {
        let path = new.folderPath
        guard !path.isEmpty else { return }
        func changed(_ item: String) -> String {
            guard !old.isEmpty && (item == old || item.hasPrefix(old + "/")) else { return item }
            return path + item.dropFirst(old.count)
        }
        if update({ p in
            p.folders = Array(Set(p.folders.map(changed) + [path])).sorted()
            for index in p.entries.indices { p.entries[index].folder = changed(p.entries[index].folder ?? "") }
        }) { sheet = nil; collapsed = [] }
    }

    func remove(_ entry: Entry) {
        if update({ $0.entries.removeAll { $0.id == entry.id } }) {
            for tab in tabs where tab.entryID == entry.id { tab.entryID = nil; tab.baseline = Request(kind: tab.request.kind) }
        }
    }

    func stopAll() { tabs.forEach { $0.stop() } }
    func finish() { stopAll(); persist(snapshot()) }
}
