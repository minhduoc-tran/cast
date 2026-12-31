import AppKit

let dir = URL(fileURLWithPath: CommandLine.arguments[1])
for pt in [16, 32, 128, 256, 512] {
    for scale in [1, 2] {
        let n = pt * scale
        let bitmap = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: n, pixelsHigh: n, bitsPerSample: 8,
            samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
        bitmap.size = NSSize(width: 128, height: 128)
        NSGraphicsContext.saveGraphicsState()
        NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: bitmap)
        NSColor.systemIndigo.setFill()
        NSBezierPath(roundedRect: NSRect(x: 12, y: 12, width: 104, height: 104), xRadius: 24, yRadius: 24).fill()
        NSColor.white.setStroke()
        let path = NSBezierPath()
        path.lineWidth = 9
        path.lineCapStyle = .round
        path.move(to: NSPoint(x: 36, y: 83))
        path.line(to: NSPoint(x: 55, y: 64))
        path.line(to: NSPoint(x: 36, y: 45))
        path.move(to: NSPoint(x: 68, y: 45))
        path.line(to: NSPoint(x: 92, y: 45))
        path.stroke()
        NSGraphicsContext.restoreGraphicsState()
        let file = "icon_\(pt)x\(pt)\(scale == 1 ? "" : "@2x").png"
        try bitmap.representation(using: .png, properties: [:])!.write(to: dir.appendingPathComponent(file))
    }
}
