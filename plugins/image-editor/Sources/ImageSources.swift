import AppKit

/// Where pictures come from besides the open panel.
enum ImageSources {
    static func clipboard(_ board: NSPasteboard = .general) -> Picture? {
        // A file copied in Finder also has its icon as an image: the file comes first.
        let files = board.readObjects(forClasses: [NSURL.self], options: [.urlReadingFileURLsOnly: true]) as? [URL]
        if let picture = files?.lazy.compactMap(Picture.read).first { return picture }
        for type in [NSPasteboard.PasteboardType.png, .init("public.jpeg"), .init("public.heic"), .tiff] {
            if let picture = board.data(forType: type).flatMap({ Picture.read($0, name: "Pasted image") }) { return picture }
        }
        return nil
    }

    static var screenshotFolder: URL {
        if let path = UserDefaults(suiteName: "com.apple.screencapture")?.string(forKey: "location"), !path.isEmpty {
            return URL(fileURLWithPath: (path as NSString).expandingTildeInPath, isDirectory: true)
        }
        return FileManager.default.urls(for: .desktopDirectory, in: .userDomainMask)[0]
    }

    /// The newest file macOS itself marked as a screenshot, whatever its name or language.
    static func latestScreenshot(in folder: URL = screenshotFolder) throws -> URL? {
        try FileManager.default.contentsOfDirectory(at: folder, includingPropertiesForKeys: [.creationDateKey], options: .skipsHiddenFiles)
            .filter { file in
                ["png", "jpg", "jpeg", "heic", "tiff"].contains(file.pathExtension.lowercased())
                    && getxattr(file.path, "com.apple.metadata:kMDItemIsScreenCapture", nil, 0, 0, 0) > 0
            }
            .max { created($0) < created($1) }
    }

    private static func created(_ file: URL) -> Date {
        (try? file.resourceValues(forKeys: [.creationDateKey]))?.creationDate ?? .distantPast
    }

    /// Lets the user drag over an area, or press space for a window. Nil when they press Esc.
    static func capture() async -> Picture? {
        let file = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString + ".png")
        defer { try? FileManager.default.removeItem(at: file) }
        let tool = Process()
        tool.executableURL = URL(fileURLWithPath: "/usr/sbin/screencapture")
        tool.arguments = ["-i", "-o", file.path]
        let ran = await withCheckedContinuation { done in
            tool.terminationHandler = { _ in done.resume(returning: true) }
            do { try tool.run() } catch { done.resume(returning: false) }
        }
        guard ran, let data = try? Data(contentsOf: file) else { return nil }
        return Picture.read(data, name: "Screenshot")
    }
}
