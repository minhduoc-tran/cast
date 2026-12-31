// A folded sticky note on the same dark tile as the other Cast plugins.
import AppKit

let dir = URL(fileURLWithPath: CommandLine.arguments[1])
let tile = NSColor(srgbRed: 0.11, green: 0.11, blue: 0.122, alpha: 1)
let paper = NSColor(srgbRed: 0.96, green: 0.96, blue: 0.97, alpha: 1)
let gold = NSColor(srgbRed: 1, green: 0.8, blue: 0.2, alpha: 1)

func drawIcon(pixels: Int) {
    let small = pixels <= 64
    tile.setFill()
    NSBezierPath(roundedRect: NSRect(x: 95, y: 95, width: 834, height: 834), xRadius: 189, yRadius: 189).fill()

    // Keep the smallest non-Retina image aligned to the pixel grid.
    if pixels > 16 {
        let tilt = NSAffineTransform()
        tilt.translateX(by: 520, yBy: 504)
        tilt.rotate(byDegrees: 8)
        tilt.translateX(by: -512, yBy: -512)
        tilt.concat()
    }

    // The lower and right edges curl towards the folded corner.
    let page = NSBezierPath()
    func line(_ x: CGFloat, _ y: CGFloat) { page.line(to: NSPoint(x: x, y: y)) }
    func curve(_ x1: CGFloat, _ y1: CGFloat, _ x2: CGFloat, _ y2: CGFloat, _ x: CGFloat, _ y: CGFloat) {
        page.curve(to: NSPoint(x: x, y: y), controlPoint1: NSPoint(x: x1, y: y1), controlPoint2: NSPoint(x: x2, y: y2))
    }
    let edge: CGFloat = small ? 486 : 502
    let top = 1024 - edge
    page.move(to: NSPoint(x: 340, y: 256))
    line(edge - 88, 256)
    curve(edge - 22, 256, edge, 280, edge, 344)
    curve(edge, top - 54, edge + 54, top, 680, top)
    curve(744, top, 768, top + 22, 768, top + 88)
    line(768, 684)
    curve(768, 740, 740, 768, 684, 768)
    line(340, 768)
    curve(284, 768, 256, 740, 256, 684)
    line(256, 340)
    curve(256, 284, 284, 256, 340, 256)
    page.close()
    paper.setFill()
    page.fill()

    page.removeAllPoints()
    page.move(to: NSPoint(x: 516, y: 256))
    curve(626, 276, 748, 398, 768, 508)
    curve(746, 490, 711, 480, 676, 480)
    curve(576, 480, 544, 448, 544, 348)
    curve(544, 313, 534, 278, 516, 256)
    gold.setFill()
    page.fill()

    tile.setFill()
    let weight: CGFloat = small ? 64 : 50
    let lines: [(CGFloat, CGFloat)] = small ? [(672, 384), (544, 144)] : [(640, 320), (524, 156)]
    for (y, width) in lines {
        NSBezierPath(roundedRect: NSRect(x: small ? 320 : 352, y: y - weight / 2, width: width, height: weight),
                     xRadius: weight / 2, yRadius: weight / 2).fill()
    }
}

for pt in [16, 32, 128, 256, 512] {
    for scale in [1, 2] {
        let n = pt * scale
        let bitmap = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: n, pixelsHigh: n, bitsPerSample: 8,
            samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
        bitmap.size = NSSize(width: 1024, height: 1024)
        NSGraphicsContext.saveGraphicsState()
        NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: bitmap)
        drawIcon(pixels: n)
        NSGraphicsContext.restoreGraphicsState()
        let name = "icon_\(pt)x\(pt)\(scale == 1 ? "" : "@2x").png"
        try bitmap.representation(using: .png, properties: [:])!.write(to: dir.appendingPathComponent(name))
    }
}
