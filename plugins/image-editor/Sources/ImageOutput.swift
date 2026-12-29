import AppKit
import SwiftUI
import UniformTypeIdentifiers

/// How results are saved. The last choice is kept.
@MainActor
final class SaveOptions: ObservableObject {
    @AppStorage("saveJPEG") var jpeg = false
    @AppStorage("saveQuality") var quality = 0.85
    @AppStorage("saveHalf") var half = false
    var type: UTType { jpeg ? .jpeg : .png }
}

enum ImageOutput {
    /// Nil when the image can't be written.
    static func encode(_ image: CGImage, as type: UTType, quality: Double = 1, dpi: CGFloat = 72) -> Data? {
        var image = image
        if type == .jpeg {
            // JPEG has no transparency: white, not black, shows through.
            guard let context = Picture.context(size: CGSize(width: image.width, height: image.height), like: image) else { return nil }
            let area = CGRect(x: 0, y: 0, width: image.width, height: image.height)
            context.setFillColor(.white)
            context.fill(area)
            context.draw(image, in: area)
            guard let flat = context.makeImage() else { return nil }
            image = flat
        }
        let data = NSMutableData()
        guard let writer = CGImageDestinationCreateWithData(data, type.identifier as CFString, 1, nil) else { return nil }
        CGImageDestinationAddImage(writer, image, [
            kCGImageDestinationLossyCompressionQuality: quality, kCGImagePropertyDPIWidth: dpi, kCGImagePropertyDPIHeight: dpi,
        ] as CFDictionary)
        return CGImageDestinationFinalize(writer) ? data as Data : nil
    }

    /// A name that is free in `folder`, so saving never offers to replace the original.
    static func freeName(for name: String, type: UTType, in folder: URL?) -> String {
        let ending = type == .jpeg ? "jpg" : "png"
        guard let folder else { return "\(name) edited.\(ending)" }
        return (1...).lazy.map { $0 == 1 ? "\(name) edited.\(ending)" : "\(name) edited \($0).\(ending)" }
            .first { !FileManager.default.fileExists(atPath: folder.appendingPathComponent($0).path) }!
    }
}

/// Below the file name in the save panel.
struct SaveOptionsView: View {
    @ObservedObject var options: SaveOptions
    let size: CGSize
    let changed: () -> Void

    var body: some View {
        Form {
            Picker("Format:", selection: $options.jpeg) {
                Text("PNG").tag(false)
                Text("JPEG").tag(true)
            }
            .onChange(of: options.jpeg) { _ in changed() }
            Slider(value: $options.quality, in: 0.3...1) { Text("Quality:") }.disabled(!options.jpeg)
            Picker("Size:", selection: $options.half) {
                Text(verbatim: "Full, \(Int(size.width)) × \(Int(size.height))").tag(false)
                Text(verbatim: "Half, \(Int((size.width / 2).rounded())) × \(Int((size.height / 2).rounded()))").tag(true)
            }
        }
        .frame(width: 300)
        .padding(16)
    }
}
