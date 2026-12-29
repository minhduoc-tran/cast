// Render a red stop mark on the dark tile at each macOS icon resolution.
import AppKit

let dir = URL(fileURLWithPath: CommandLine.arguments[1])

func drawIcon(small: Bool) {
    let bg = NSBezierPath(roundedRect: NSRect(x: 95, y: 95, width: 834, height: 834), xRadius: 189, yRadius: 189)
    NSGradient(colors: [NSColor(white: 0.29, alpha: 1), NSColor(white: 0.08, alpha: 1)])!.draw(in: bg, angle: -70)
    NSColor.white.withAlphaComponent(0.18).setStroke()
    bg.lineWidth = 6
    bg.stroke()
    // A ring with a cross: end this one.
    let ring = NSBezierPath(ovalIn: NSRect(x: 257, y: 257, width: 510, height: 510))
    NSColor(srgbRed: 1, green: 0.33, blue: 0.31, alpha: 1).setStroke()
    ring.lineWidth = small ? 92 : 68
    ring.stroke()
    let cross = NSBezierPath()
    for (from, to) in [((422, 422), (602, 602)), ((422, 602), (602, 422))] {
        cross.move(to: NSPoint(x: from.0, y: from.1))
        cross.line(to: NSPoint(x: to.0, y: to.1))
    }
    NSColor.white.setStroke()
    cross.lineWidth = small ? 92 : 68
    cross.lineCapStyle = .round
    cross.stroke()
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
