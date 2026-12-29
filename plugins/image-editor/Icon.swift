// Render a flat white pencil with a yellow lead on a dark tile, at each macOS icon resolution.
import AppKit

let dir = URL(fileURLWithPath: CommandLine.arguments[1])

func color(_ hex: UInt32) -> NSColor {
    NSColor(srgbRed: CGFloat(hex >> 16 & 255) / 255, green: CGFloat(hex >> 8 & 255) / 255, blue: CGFloat(hex & 255) / 255, alpha: 1)
}

func shape(_ points: [(CGFloat, CGFloat)]) -> NSBezierPath {
    let path = NSBezierPath()
    path.move(to: NSPoint(x: points[0].0, y: points[0].1))
    points.dropFirst().forEach { path.line(to: NSPoint(x: $0.0, y: $0.1)) }
    path.close()
    path.lineJoinStyle = .round
    return path
}

func drawIcon(small: Bool) {
    NSBezierPath(roundedRect: NSRect(x: 95, y: 95, width: 834, height: 834), xRadius: 189, yRadius: 189).addClip()
    color(0x1C1C1F).setFill()
    NSRect(x: 0, y: 0, width: 1024, height: 1024).fill()
    // The pencil is drawn upright, point down, then tilted to the right.
    let tilt = NSAffineTransform()
    tilt.translateX(by: 512, yBy: 512)
    tilt.rotate(byDegrees: -45)
    tilt.concat()
    // Half the width of the pencil, the height of its point, and the gap between its parts, which the outline narrows.
    let half: CGFloat = small ? 125 : 105, point: CGFloat = small ? -350 : -325, gap: CGFloat = small ? 84 : 62
    let shoulder: CGFloat = small ? -60 : -75, lead: CGFloat = small ? -210 : -235, end: CGFloat = -point - 25
    func width(at y: CGFloat) -> CGFloat { half * (y - point) / (shoulder - point) }
    let wood = lead + gap // Where the bare wood starts, above the lead.
    color(0xF5F5F7).setFill()
    color(0xF5F5F7).setStroke()
    let parts = [shape([(-half, shoulder + gap), (half, shoulder + gap), (half, end), (-half, end)]),
                 shape([(-half, shoulder), (half, shoulder), (width(at: wood), wood), (-width(at: wood), wood)])]
    let tip = shape([(-width(at: lead), lead), (width(at: lead), lead), (0, point)])
    // A thin outline with round joins softens the corners.
    for part in parts { part.lineWidth = 36; part.fill(); part.stroke() }
    color(0xFFC53D).setFill()
    color(0xFFC53D).setStroke()
    tip.lineWidth = 36
    tip.fill()
    tip.stroke()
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
