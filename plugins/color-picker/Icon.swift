// Render the rounded color dial directly at each macOS icon resolution.
import AppKit

let dir = URL(fileURLWithPath: CommandLine.arguments[1])
let center = NSPoint(x: 512, y: 512)
let values = [0xFF6B63, 0xFF9A50, 0xFFCE56, 0xC2E45C, 0x6FDD89, 0x44D9BC,
              0x44CBF1, 0x4C9BFF, 0x6470FF, 0x9F72FF, 0xD66EF0, 0xFE70AB]

func drawIcon(small: Bool) {
    let bg = NSBezierPath(roundedRect: NSRect(x: 95, y: 95, width: 834, height: 834), xRadius: 189, yRadius: 189)
    NSGradient(colors: [NSColor(white: 0.29, alpha: 1), NSColor(white: 0.08, alpha: 1)])!.draw(in: bg, angle: -70)
    NSColor.white.withAlphaComponent(0.18).setStroke()
    bg.lineWidth = 6
    bg.stroke()
    let radius: CGFloat = 310
    for (index, rgb) in values.enumerated() {
        let arc = NSBezierPath()
        let start = 90 - CGFloat(index) * 30
        arc.appendArc(withCenter: center, radius: radius, startAngle: start + 14,
                      endAngle: start - 14, clockwise: true)
        NSColor(srgbRed: CGFloat(rgb >> 16)/255, green: CGFloat((rgb >> 8) & 255)/255,
                blue: CGFloat(rgb & 255)/255, alpha: 1).setStroke()
        arc.lineWidth = small ? 128 : 108
        arc.stroke()
    }
    let mark = NSImage(systemSymbolName: "eyedropper", accessibilityDescription: nil)!
        .withSymbolConfiguration(.init(pointSize: 360, weight: small ? .bold : .medium))!
        .withSymbolConfiguration(.init(paletteColors: [.white]))!
    mark.draw(in: NSRect(x: 339, y: 339, width: 346, height: 346))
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
