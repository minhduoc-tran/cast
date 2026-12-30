// Render white braces around a green dot on a dark tile, at each macOS icon resolution.
import AppKit

let dir = URL(fileURLWithPath: CommandLine.arguments[1])

func color(_ hex: UInt32) -> NSColor {
    NSColor(srgbRed: CGFloat(hex >> 16 & 255) / 255, green: CGFloat(hex >> 8 & 255) / 255, blue: CGFloat(hex & 255) / 255, alpha: 1)
}

func drawBrace(mirrored: Bool, width: CGFloat) {
    func point(_ x: CGFloat, _ y: CGFloat) -> NSPoint { NSPoint(x: mirrored ? 1024 - x : x, y: y) }
    let path = NSBezierPath()
    path.move(to: point(412, 745))
    path.curve(to: point(325, 655), controlPoint1: point(350, 745), controlPoint2: point(325, 715))
    path.line(to: point(325, 600))
    path.curve(to: point(245, 512), controlPoint1: point(325, 545), controlPoint2: point(300, 512))
    path.curve(to: point(325, 424), controlPoint1: point(300, 512), controlPoint2: point(325, 479))
    path.line(to: point(325, 369))
    path.curve(to: point(412, 279), controlPoint1: point(325, 309), controlPoint2: point(350, 279))
    path.lineWidth = width
    path.lineCapStyle = .round
    path.lineJoinStyle = .round
    color(0xF5F5F7).setStroke()
    path.stroke()
}

func drawIcon(small: Bool) {
    color(0x1C1C1F).setFill()
    NSBezierPath(roundedRect: NSRect(x: 95, y: 95, width: 834, height: 834), xRadius: 189, yRadius: 189).fill()
    for mirrored in [false, true] { drawBrace(mirrored: mirrored, width: small ? 84 : 62) }
    let radius: CGFloat = small ? 68 : 54
    color(0x3DDC84).setFill()
    NSBezierPath(ovalIn: NSRect(x: 512 - radius, y: 512 - radius, width: 2 * radius, height: 2 * radius)).fill()
}

for pt in [16, 32, 128, 256, 512] {
    for scale in [1,2] {
        let n = pt * scale
        let bitmap = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: n, pixelsHigh: n, bitsPerSample: 8,
            samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
        bitmap.size = NSSize(width: 1024, height: 1024)
        NSGraphicsContext.saveGraphicsState()
        NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: bitmap)
        drawIcon(small: pt <= 32)
        NSGraphicsContext.restoreGraphicsState()
        let name = "icon_\(pt)x\(pt)\(scale == 1 ? "" : "@2x").png"
        try bitmap.representation(using: .png, properties: [:])!.write(to: dir.appendingPathComponent(name))
    }
}
