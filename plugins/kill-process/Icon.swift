// Render a white pulse that ends in a flat red line on a dark tile, at each macOS icon resolution.
import AppKit

let dir = URL(fileURLWithPath: CommandLine.arguments[1])

func drawLine(_ points: [(CGFloat, CGFloat)], width: CGFloat, color: NSColor) {
    let path = NSBezierPath()
    path.move(to: NSPoint(x: points[0].0, y: points[0].1))
    points.dropFirst().forEach { path.line(to: NSPoint(x: $0.0, y: $0.1)) }
    path.lineWidth = width
    path.lineCapStyle = .round
    path.lineJoinStyle = .round
    color.setStroke()
    path.stroke()
}

func drawIcon(small: Bool) {
    NSColor(srgbRed: 0.11, green: 0.11, blue: 0.122, alpha: 1).setFill()
    NSBezierPath(roundedRect: NSRect(x: 95, y: 95, width: 834, height: 834), xRadius: 189, yRadius: 189).fill()
    // A running process, then nothing.
    let width: CGFloat = small ? 80 : 58
    drawLine([(215, 512), (300, 512), (372, 700), (470, 310), (540, 512)], width: width,
             color: NSColor(srgbRed: 0.96, green: 0.96, blue: 0.97, alpha: 1))
    drawLine([(small ? 680 : 655, 512), (810, 512)], width: width,
             color: NSColor(srgbRed: 1, green: 0.27, blue: 0.227, alpha: 1))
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
