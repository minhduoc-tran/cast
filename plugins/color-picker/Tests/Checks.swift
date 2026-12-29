import SwiftUI

@main
struct Checks {
    @MainActor static func main() throws {
        let parse = ColorValue.parse
        precondition(parse("#abc")?.hex == "#AABBCC")
        precondition(parse("ff000080")?.hex == "#FF000080")
        precondition(parse("rgb(100% 0% 0% / 50%)")?.hex == "#FF000080")
        precondition(parse("hsl(-120deg, 100%, 50%)")?.hex == "#0000FF")
        precondition(parse("oklch(62.796% 0.25768 29.234)")?.hex == "#FF0000")
        precondition(parse("rebeccapurple")?.hex == "#663399")
        for invalid in ["", "#xyz", "##123", "rgb(1,,0)", "rgb(123% 0 0)", "rgba(0,0,0,nan)",
                        "hsl(inf, 20%, 20%)", "oklch(100% 1 nan)", "rgb(-1,1,1)"] {
            precondition(parse(invalid) == nil, invalid)
        }
        for hex in ["#000", "#fff", "#333", "#8eb4ce", "#f50", "#abcd", "#ff000080", "#657a8300", "#00459a"] {
            let value = parse(hex)!
            precondition(ColorMix(value).value == value, hex)
            for format in Output.allCases {
                let string = value.format(format)
                precondition(parse(string) == value, "\(hex) → \(string)")
            }
        }
        // Drag through black and back, including outside the bounds of the field.
        var mix = ColorMix(parse("#00FF0080")!)
        let size = CGSize(width: 300, height: 180)
        mix.change(CGPoint(x: -40, y: 190), in: size)
        precondition(mix.value.hex == "#00000080")
        mix.change(CGPoint(x: 350, y: -10), in: size)
        precondition(mix.value.hex == "#00FF0080")
        mix.hue = 1
        precondition(mix.value.hex == "#FF000080")
        mix.change(CGPoint(x: 150, y: 90), in: size)
        precondition(mix.value.hex == "#80404080")
        precondition(ColorMix.ratio(130, 110) == 1 && ColorMix.ratio(-50, 110) == 0)
        let id = "cast.tests.\(UUID())"
        let prefs = UserDefaults(suiteName: id)!
        defer { prefs.removePersistentDomain(forName: id) }
        let library = Library(defaults: prefs)
        var item = Saved(value: parse("#4671EB")!)
        item.favorite = true
        item.group = "Design/Brand"
        item.title = "Brand blue"
        library.update(item)
        for x in 0...110 { library.record(ColorValue(Double(x)/255, 0.2, 0.3)) }
        library.record(item.value)
        precondition(library.items.count == 101 && library.items.first == item)
        library.output = .hsl
        let restored = Library(defaults: prefs)
        precondition(restored.output == .hsl && restored.items == library.items)
        restored.group = "Design"
        precondition(restored.visible == [item])
        precondition(restored.export(json: false).contains("--color-1: #4671EB;"))
        precondition(restored.export(json: true).contains("Brand blue"))
        restored.remove(item)
        precondition(restored.groups.isEmpty && restored.items.count == 100)

        let image = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: 12, pixelsHigh: 10, bitsPerSample: 8,
            samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
        for y in 0..<10 {
            for x in 0..<12 {
                let pixel = image.bitmapData!.advanced(by: y * image.bytesPerRow + x * 4)
                pixel[0] = x < 6 ? 255 : 0
                pixel[1] = 0
                pixel[2] = (6..<10).contains(x) ? 255 : 0
                pixel[3] = x < 10 ? 255 : 0
            }
        }
        let file = FileManager.default.temporaryDirectory.appendingPathComponent("\(id).png")
        defer { try? FileManager.default.removeItem(at: file) }
        try image.representation(using: .png, properties: [:])!.write(to: file)
        let palette = ImagePalette.load(file)
        precondition(palette.count == 2 && palette.first!.r > 220 && palette.last!.b > 220)
        print("Passed mixer, conversions, alpha, invalid input, history, persistence, groups, exports and image extraction.")
    }
}
