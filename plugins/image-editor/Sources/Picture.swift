import AppKit
import ImageIO

/// The image being edited. Never changed: turning it makes a new one.
final class Picture {
    let image: CGImage
    let name: String
    let folder: URL?
    let dpi: CGFloat
    /// One size step for strokes, texts and spacing: 1 on a small image, about 3 on a full Retina screenshot.
    let unit: CGFloat

    init(image: CGImage, name: String, folder: URL? = nil, dpi: CGFloat = 72) {
        self.image = image
        self.name = name
        self.folder = folder
        self.dpi = dpi
        unit = max(1, (CGFloat(image.width) * CGFloat(image.height)).squareRoot() / 800)
    }

    var size: CGSize { CGSize(width: image.width, height: image.height) }
    var bounds: CGRect { CGRect(origin: .zero, size: size) }
    var isOpaque: Bool { [.none, .noneSkipFirst, .noneSkipLast].contains(image.alphaInfo) }

    /// The whole image in blocks too coarse to read text from, one pixel per block.
    private(set) lazy var mosaic: CGImage? = {
        let block = max(8, unit * 12)
        let small = CGSize(width: ceil(size.width / block), height: ceil(size.height / block))
        guard let context = Self.context(size: small, like: image) else { return nil }
        context.interpolationQuality = .high
        context.draw(image, in: CGRect(origin: .zero, size: small))
        return context.makeImage()
    }()

    static func context(size: CGSize, like image: CGImage? = nil) -> CGContext? {
        // Avoid trapping in CGFloat → Int or asking Core Graphics for a
        // multi-gigabyte bitmap after framing a very wide panorama.
        guard size.width.isFinite, size.height.isFinite, size.width > 0, size.height > 0,
              size.width <= 65_536, size.height <= 65_536, size.width * size.height <= 100_000_000 else { return nil }
        let own = image?.colorSpace.flatMap { $0.model == .rgb && $0.supportsOutput ? $0 : nil }
        return [own, CGColorSpace(name: CGColorSpace.sRGB)].lazy.compactMap { $0 }.compactMap {
            CGContext(data: nil, width: max(1, Int(size.width)), height: max(1, Int(size.height)), bitsPerComponent: 8,
                      bytesPerRow: 0, space: $0, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)
        }.first
    }

    enum Turn { case left, right, mirror }

    func turned(_ turn: Turn) -> Picture? {
        let size = turn == .mirror ? size : CGSize(width: size.height, height: size.width)
        guard let context = Self.context(size: size, like: image) else { return nil }
        switch turn {
        case .left: context.translateBy(x: size.width, y: 0); context.rotate(by: .pi / 2)
        case .right: context.translateBy(x: 0, y: size.height); context.rotate(by: -.pi / 2)
        case .mirror: context.translateBy(x: size.width, y: 0); context.scaleBy(x: -1, y: 1)
        }
        context.draw(image, in: bounds)
        return context.makeImage().map { Picture(image: $0, name: name, folder: folder, dpi: dpi) }
    }

    // MARK: Reading

    static func read(_ file: URL) -> Picture? {
        guard let source = CGImageSourceCreateWithURL(file as CFURL, nil) else { return nil }
        return read(source, name: file.deletingPathExtension().lastPathComponent, folder: file.deletingLastPathComponent())
    }

    static func read(_ data: Data, name: String) -> Picture? {
        CGImageSourceCreateWithData(data as CFData, nil).flatMap { read($0, name: name, folder: nil) }
    }

    private static func read(_ source: CGImageSource, name: String, folder: URL?) -> Picture? {
        guard let info = CGImageSourceCopyPropertiesAtIndex(source, 0, nil) as? [CFString: Any],
              let width = info[kCGImagePropertyPixelWidth] as? Int, let height = info[kCGImagePropertyPixelHeight] as? Int
        else { return nil }
        let turned = (info[kCGImagePropertyOrientation] as? Int ?? 1) != 1
        guard width > 0, height > 0 else { return nil }
        let pixels = Double(width) * Double(height)
        let largest = Int(min(16_000, Double(max(width, height)) * sqrt(100_000_000 / pixels)))
        let image: CGImage?
        if turned || max(width, height) > largest {
            // The only call that also applies the orientation a camera wrote into the file.
            image = CGImageSourceCreateThumbnailAtIndex(source, 0, [
                kCGImageSourceCreateThumbnailFromImageAlways: true, kCGImageSourceCreateThumbnailWithTransform: true,
                kCGImageSourceThumbnailMaxPixelSize: min(max(width, height), largest),
            ] as CFDictionary)
        } else {
            image = CGImageSourceCreateImageAtIndex(source, 0, [kCGImageSourceShouldCacheImmediately: true] as CFDictionary)
        }
        let dpi = info[kCGImagePropertyDPIWidth] as? CGFloat ?? 72
        return image.map { Picture(image: $0, name: name, folder: folder, dpi: dpi) }
    }
}
