import SwiftUI
import ImageIO

struct Saved: Codable, Identifiable, Equatable {
    let value: ColorValue
    var favorite = false
    var title = ""
    var group = ""
    var id: String { value.hex }
    var label: String { title.isEmpty ? value.name : title }
}

@MainActor
final class Library: ObservableObject {
    @Published private(set) var items: [Saved]
    @Published var selection: String?
    @Published var favoritesOnly = false
    @Published var search = ""
    @Published var group = ""
    @Published var notice = ""
    @Published var output: Output {
        didSet { defaults.set(output.rawValue, forKey: "output") }
    }
    private let defaults: UserDefaults
    private var clearNotice: DispatchWorkItem?

    init(defaults: UserDefaults = .standard) {
        self.defaults = defaults
        let saved = defaults.data(forKey: "colors").flatMap { try? JSONDecoder().decode([Saved].self, from: $0) } ?? []
        items = saved
        selection = saved.first?.id
        output = Output(rawValue: defaults.string(forKey: "output") ?? "") ?? .hex
    }

    var groups: [String] {
        var paths = Set<String>()
        for item in items {
            var parts = item.group.split(separator: "/")
            while !parts.isEmpty {
                paths.insert(parts.joined(separator: "/"))
                parts.removeLast()
            }
        }
        return paths.sorted()
    }

    var visible: [Saved] {
        items.filter { entry in
            (!favoritesOnly || entry.favorite)
                && (group.isEmpty || entry.group == group || entry.group.hasPrefix(group + "/"))
                && (search.isEmpty || "\(entry.id) \(entry.label) \(entry.group)".localizedCaseInsensitiveContains(search))
        }
    }

    func reset(favorites: Bool = false) {
        search = ""
        group = ""
        favoritesOnly = favorites
        selection = visible.first?.id
    }

    private func persist() {
        var ordinary = 0
        items = items.filter {
            if $0.favorite || !$0.group.isEmpty || !$0.title.isEmpty { return true }
            ordinary += 1
            return ordinary <= 100
        }
        if let data = try? JSONEncoder().encode(items) { defaults.set(data, forKey: "colors") }
        if !groups.contains(group) { group = "" }
    }

    func record(_ value: ColorValue) {
        let old = items.first { $0.value == value }
        items.removeAll { $0.value == value }
        items.insert(old ?? Saved(value: value), at: 0)
        persist()
        reset()
    }

    func update(_ entry: Saved) {
        if let i = items.firstIndex(where: { $0.id == entry.id }) {
            items[i] = entry
        } else {
            items.insert(entry, at: 0)
        }
        persist()
    }

    func star(_ entry: Saved) {
        var next = entry
        next.favorite.toggle()
        update(next)
    }

    func remove(_ entry: Saved) {
        items.removeAll { $0.id == entry.id }
        persist()
        if selection == entry.id { selection = visible.first?.id }
    }

    func copy(_ text: String) {
        let pasteboard = NSPasteboard.general
        pasteboard.clearContents()
        flash(pasteboard.setString(text, forType: .string) ? "Copied" : "Copy failed")
    }

    func flash(_ message: String) {
        notice = message
        clearNotice?.cancel()
        let work = DispatchWorkItem { [weak self] in self?.notice = "" }
        clearNotice = work
        DispatchQueue.main.asyncAfter(deadline: .now() + 1.6, execute: work)
    }

    func export(json: Bool) -> String {
        let entries = visible
        if json {
            let records = entries.map { ["name": $0.label, "color": $0.id, "group": $0.group] }
            guard let data = try? JSONSerialization.data(withJSONObject: records, options: [.prettyPrinted, .sortedKeys]) else { return "" }
            return String(decoding: data, as: UTF8.self)
        }
        let vars = entries.enumerated().map { "  --color-\($0.offset+1): \($0.element.id);" }
        return ":root {\n" + vars.joined(separator: "\n") + "\n}"
    }
}

enum ImagePalette {
    // Limit decoding, skip transparent pixels, then cluster the most common distinct colors.
    static func load(_ url: URL) -> [ColorValue] {
        let options: [CFString: Any] = [kCGImageSourceCreateThumbnailFromImageAlways: true,
            kCGImageSourceCreateThumbnailWithTransform: true, kCGImageSourceThumbnailMaxPixelSize: 128]
        guard let source = CGImageSourceCreateWithURL(url as CFURL, nil),
              let image = CGImageSourceCreateThumbnailAtIndex(source, 0, options as CFDictionary),
              let space = CGColorSpace(name: CGColorSpace.sRGB) else { return [] }
        let w = image.width, h = image.height
        var pixels = [UInt8](repeating: 0, count: w*h*4)
        pixels.withUnsafeMutableBytes { bytes in
            let context = CGContext(data: bytes.baseAddress, width: w, height: h, bitsPerComponent: 8,
                bytesPerRow: w*4, space: space, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)
            context?.draw(image, in: CGRect(x: 0, y: 0, width: w, height: h))
        }
        var bins: [Int: SIMD4<Double>] = [:]
        for i in stride(from: 0, to: pixels.count, by: 4) where pixels[i+3] >= 128 {
            let r = Int(pixels[i]), g = Int(pixels[i+1]), b = Int(pixels[i+2])
            let a = Double(pixels[i+3])
            let key = (r/16)*256 + (g/16)*16 + b/16
            bins[key, default: .zero] += SIMD4(Double(r)/a, Double(g)/a, Double(b)/a, 1)
        }
        var palette: [ColorValue] = []
        for bin in bins.sorted(by: { $0.value.w == $1.value.w ? $0.key < $1.key : $0.value.w > $1.value.w }) {
            let m = bin.value / bin.value.w
            let candidate = ColorValue(m.x,m.y,m.z)
            let (l,x,y) = candidate.lab
            if palette.allSatisfy({ c in
                let (v,a,b) = c.lab
                return hypot(l-v, hypot(x-a,y-b)) >= 0.09
            }) { palette.append(candidate) }
            if palette.count == 8 { break }
        }
        return palette
    }
}
