// Render the collapsed pill with a blue timer ring on a dark tile, at each macOS icon resolution.
import AppKit

let dir = URL(fileURLWithPath: CommandLine.arguments[1])

func color(_ hex: UInt32) -> NSColor {
    NSColor(srgbRed: CGFloat(hex >> 16 & 255) / 255, green: CGFloat(hex >> 8 & 255) / 255, blue: CGFloat(hex & 255) / 255, alpha: 1)
}

func fillPill(_ rect: NSRect, _ fill: NSColor) {
    fill.setFill()
    NSBezierPath(roundedRect: rect, xRadius: rect.height / 2, yRadius: rect.height / 2).fill()
}

func drawIcon(small: Bool) {
    let ink = color(0x1C1C1F)
    ink.setFill()
    NSBezierPath(roundedRect: NSRect(x: 95, y: 95, width: 834, height: 834), xRadius: 189, yRadius: 189).fill()
    fillPill(NSRect(x: 195, y: 382, width: 634, height: 260), color(0xF5F5F7))
    let ring = NSBezierPath()
    ring.appendArc(withCenter: NSPoint(x: 335, y: 512), radius: 62, startAngle: 90, endAngle: -150, clockwise: true)
    ring.lineWidth = small ? 46 : 36
    ring.lineCapStyle = .round
    color(0x1E7BF2).setStroke()
    ring.stroke()
    let bar: CGFloat = small ? 60 : 48
    fillPill(NSRect(x: 540, y: 512 - bar / 2, width: 180, height: bar), ink)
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
