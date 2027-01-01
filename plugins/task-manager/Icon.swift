// Three staggered Gantt bars on the same dark tile as the other Cast plugins.
import AppKit

let dir = URL(fileURLWithPath: CommandLine.arguments[1])

func color(_ hex: UInt32) -> NSColor {
    NSColor(srgbRed: CGFloat(hex >> 16 & 255) / 255, green: CGFloat(hex >> 8 & 255) / 255, blue: CGFloat(hex & 255) / 255, alpha: 1)
}

func drawIcon(small: Bool) {
    color(0x1C1C1F).setFill()
    NSBezierPath(roundedRect: NSRect(x: 95, y: 95, width: 834, height: 834), xRadius: 189, yRadius: 189).fill()
    // The small bars lie on the 16-pixel grid, so their edges stay sharp.
    let height: CGFloat = small ? 128 : 116
    let bars: [(x: CGFloat, y: CGFloat, width: CGFloat, color: UInt32)] = small
        ? [(256, 640, 320, 0x4C9DFF), (384, 448, 320, 0xFFC233), (576, 256, 192, 0x3DDC84)]
        : [(252, 622, 310, 0x4C9DFF), (352, 454, 360, 0xFFC233), (542, 286, 230, 0x3DDC84)]
    for bar in bars {
        color(bar.color).setFill()
        NSBezierPath(roundedRect: NSRect(x: bar.x, y: bar.y, width: bar.width, height: height), xRadius: height / 2, yRadius: height / 2).fill()
    }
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
