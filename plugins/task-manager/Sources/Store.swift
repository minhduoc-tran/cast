import Foundation

func json(_ value: some Encodable) throws -> Any {
    try JSONSerialization.jsonObject(with: JSONEncoder().encode(value))
}

struct Store {
    let root: URL
    var file: URL { root.appendingPathComponent("workspace.json") }
    var files: URL { root.appendingPathComponent("Files") }
    var stamp: Date? { try? file.resourceValues(forKeys: [.contentModificationDateKey]).contentModificationDate }

    init(root: URL? = nil) {
        let id = Bundle.main.bundleIdentifier ?? "io.github.minhduoc-tran.cast.task-manager"
        self.root =
            root
            ?? FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
            .appendingPathComponent(id)
    }

    // Lock a separate inode because atomic replacement changes the workspace file's inode.
    func transaction(write: Bool, _ body: (inout Workspace) throws -> Any) throws -> (Workspace, Any) {
        let fm = FileManager.default
        try fm.createDirectory(at: root, withIntermediateDirectories: true, attributes: [.posixPermissions: 0o700])
        let fd = open(root.appendingPathComponent(".lock").path, O_CREAT | O_RDWR, 0o600)
        try require(fd >= 0, "Cannot open workspace lock.")
        defer { close(fd) }
        try require(flock(fd, LOCK_EX) == 0, "Cannot lock workspace.")
        defer { flock(fd, LOCK_UN) }
        let exists = fm.fileExists(atPath: file.path)
        var db = exists ? try JSONDecoder().decode(Workspace.self, from: Data(contentsOf: file)) : Workspace()
        try require(db.schema == 1, "Please update Task Manager before opening this workspace.")
        let result = try body(&db)
        if write || !exists {
            db.revision += 1
            try JSONEncoder().encode(db).write(to: file, options: .atomic)
        }
        return (db, result)
    }

    func location(_ f: Attachment) throws -> URL {
        try require(
            UUID(uuidString: f.id) != nil && !["", ".", ".."].contains(f.name)
                && !f.name.contains("/") && !f.name.contains("\0"), "Invalid attachment.")
        return files.appendingPathComponent(f.id).appendingPathComponent(f.name)
    }

    func discard(_ list: [Attachment]) {
        for f in list where UUID(uuidString: f.id) != nil {
            try? FileManager.default.removeItem(at: files.appendingPathComponent(f.id))
        }
    }

    // Only native file chooser URLs are accepted. Stage the copy before taking the writer lock.
    func copy(_ source: URL) throws -> Attachment {
        let attrs = try source.resourceValues(forKeys: [.isRegularFileKey, .isSymbolicLinkKey, .fileSizeKey])
        try require(attrs.isRegularFile == true && attrs.isSymbolicLink != true, "Choose regular files only.")
        let f = Attachment(name: source.lastPathComponent, bytes: attrs.fileSize ?? 0)
        let target = try location(f)
        try FileManager.default.createDirectory(
            at: target.deletingLastPathComponent(), withIntermediateDirectories: true)
        do { try FileManager.default.copyItem(at: source, to: target) } catch {
            discard([f])
            throw error
        }
        return f
    }
}
