import AppKit

enum Output: String, CaseIterable {
    case hex = "HEX", plain = "HEX without #", rgb = "RGB", hsl = "HSL", oklch = "OKLCH"
}

// Quantize once, after color management. Saved colors, copied strings and swatches agree.
struct ColorValue: Codable, Hashable, Identifiable {
    let r, g, b, a: UInt8
    var id: String { hex }
    var hex: String {
        let rgb = String(format: "#%02X%02X%02X", r, g, b)
        return a == 255 ? rgb : rgb + String(format: "%02X", a)
    }
    var color: NSColor {
        NSColor(srgbRed: Double(r)/255, green: Double(g)/255, blue: Double(b)/255, alpha: Double(a)/255)
    }

    init(_ red: Double, _ green: Double, _ blue: Double, _ alpha: Double = 1) {
        func byte(_ x: Double) -> UInt8 { UInt8((min(1, max(0, x)) * 255).rounded()) }
        (r, g, b, a) = (byte(red), byte(green), byte(blue), byte(alpha))
    }

    init?(_ color: NSColor) {
        guard let c = color.usingColorSpace(.sRGB) else { return nil }
        self.init(c.redComponent, c.greenComponent, c.blueComponent, c.alphaComponent)
    }

    private static func fromHex(_ s: String) -> ColorValue? {
        let raw = s.hasPrefix("#") ? String(s.dropFirst()) : s
        guard [3,4,6,8].contains(raw.count), raw.allSatisfy(\.isHexDigit) else { return nil }
        var full = raw.count <= 4 ? raw.map { "\($0)\($0)" }.joined() : raw
        if full.count == 6 { full += "FF" }
        guard let n = UInt32(full, radix: 16) else { return nil }
        func component(_ bits: Int) -> Double { Double((n >> bits) & 255) / 255 }
        return ColorValue(component(24), component(16), component(8), component(0))
    }

    // Approximate labels only. Exact values always use the original components.
    private static let names: [(String, ColorValue)] = [
        "Black:000000","White:FFFFFF","Snow:FFFAFA","Silver:C0C0C0","Gray:808080","SlateGray:708090",
        "MidnightBlue:191970","Navy:000080","Blue:0000FF","RoyalBlue:4169E1","DodgerBlue:1E90FF",
        "SkyBlue:87CEEB","Cyan:00FFFF","Teal:008080","Turquoise:40E0D0","Aquamarine:7FFFD4",
        "SeaGreen:2E8B57","Green:008000","Lime:00FF00","LimeGreen:32CD32","Olive:808000",
        "Yellow:FFFF00","Gold:FFD700","Orange:FFA500","Coral:FF7F50","Tomato:FF6347",
        "Red:FF0000","Crimson:DC143C","Maroon:800000","Brown:A52A2A","Chocolate:D2691E",
        "Tan:D2B48C","Beige:F5F5DC","Pink:FFC0CB","HotPink:FF69B4","DeepPink:FF1493",
        "Magenta:FF00FF","Orchid:DA70D6","Violet:EE82EE","Purple:800080","Indigo:4B0082",
        "RebeccaPurple:663399","BlueViolet:8A2BE2","SlateBlue:6A5ACD","Lavender:E6E6FA"
    ].map {
        let parts = $0.split(separator: ":")
        return (String(parts[0]), fromHex(String(parts[1]))!)
    }

    var name: String {
        if a == 0 { return "Transparent" }
        func distance(_ c: ColorValue) -> Int {
            let x = Int(r)-Int(c.r), y = Int(g)-Int(c.g), z = Int(b)-Int(c.b)
            return 2*x*x + 4*y*y + 3*z*z
        }
        let closest = Self.names.min { distance($0.1) < distance($1.1) }!.0
        // "DodgerBlue" reads as "Dodger Blue".
        return closest.replacingOccurrences(of: "(?<=[a-z])(?=[A-Z])", with: " ", options: .regularExpression)
    }

    private static func number(_ x: Double, places: Int = 3) -> String {
        var result = String(format: "%.*f", locale: Locale(identifier: "en_US_POSIX"), places, x)
        while result.last == "0" { result.removeLast() }
        if result.last == "." { result.removeLast() }
        return result
    }

    var lab: (Double, Double, Double) {
        func linear(_ byte: UInt8) -> Double {
            let x = Double(byte)/255
            return x <= 0.04045 ? x/12.92 : pow((x+0.055)/1.055, 2.4)
        }
        let (x,y,z) = (linear(r),linear(g),linear(b))
        let l = cbrt(0.4122214708*x + 0.5363325363*y + 0.0514459929*z)
        let m = cbrt(0.2119034982*x + 0.6806995451*y + 0.1073969566*z)
        let s = cbrt(0.0883024619*x + 0.2817188376*y + 0.6299787005*z)
        return (0.2104542553*l + 0.793617785*m - 0.0040720468*s,
                1.9779984951*l - 2.428592205*m + 0.4505937099*s,
                0.0259040371*l + 0.7827717662*m - 0.808675766*s)
    }

    func format(_ output: Output) -> String {
        let alpha = Self.number(Double(a)/255)
        let suffix = a == 255 ? "" : " / \(alpha)"
        switch output {
        case .hex: return hex
        case .plain: return String(hex.dropFirst())
        case .rgb: return a == 255 ? "rgb(\(r), \(g), \(b))" : "rgba(\(r), \(g), \(b), \(alpha))"
        case .hsl:
            let high = Double(max(r,g,b))/255, low = Double(min(r,g,b))/255
            let light = (high+low)/2
            let sat = high == low ? 0 : (high-low)/(1-abs(2*light-1))
            let hue = high == low ? 0 : color.hueComponent*360
            return "hsl(\(Self.number(hue)) \(Self.number(sat*100))% \(Self.number(light*100))%\(suffix))"
        case .oklch:
            let (l,x,y) = lab
            let c = hypot(x,y)
            let h = c < 0.000001 ? 0 : (atan2(y,x)*180 / .pi + 360).truncatingRemainder(dividingBy: 360)
            return "oklch(\(Self.number(l*100))% \(Self.number(c, places: 5)) \(Self.number(h))\(suffix))"
        }
    }

    static func parse(_ input: String) -> ColorValue? {
        let s = input.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        guard !s.isEmpty, s.utf8.count < 200 else { return nil }
        if let hex = fromHex(s) { return hex }
        if s == "transparent" { return ColorValue(0,0,0,0) }
        if let named = names.first(where: { $0.0.lowercased() == s }) { return named.1 }
        guard let start = s.firstIndex(of: "("), s.last == ")" else { return nil }
        let kind = s[..<start]
        let body = s[s.index(after: start)...].dropLast()
        var parts: [String]
        if body.contains(",") {
            guard !body.contains("/"), kind != "oklch" else { return nil }
            parts = body.components(separatedBy: ",").map { $0.trimmingCharacters(in: .whitespaces) }
        } else {
            let pair = body.split(separator: "/", omittingEmptySubsequences: false)
            guard pair.count <= 2 else { return nil }
            parts = pair[0].split(whereSeparator: \.isWhitespace).map(String.init)
            guard parts.count == 3 else { return nil }
            if pair.count == 2 { parts.append(pair[1].trimmingCharacters(in: .whitespaces)) }
        }
        guard parts.count == 3 || parts.count == 4 else { return nil }
        func unit(_ token: String, scale: Double = 1) -> Double? {
            let percent = token.hasSuffix("%")
            guard let v = Double(percent ? String(token.dropLast()) : token) else { return nil }
            let scaled = v / (percent ? 100 : scale)
            return (0...1).contains(scaled) ? scaled : nil
        }
        func angle(_ token: String) -> Double? {
            guard let d = Double(token.hasSuffix("deg") ? String(token.dropLast(3)) : token), d.isFinite else { return nil }
            return (d.truncatingRemainder(dividingBy: 360) + 360).truncatingRemainder(dividingBy: 360)
        }
        guard let alpha = unit(parts.count == 4 ? parts[3] : "1") else { return nil }
        switch kind {
        case "rgb", "rgba":
            guard let x = unit(parts[0], scale: 255), let y = unit(parts[1], scale: 255),
                  let z = unit(parts[2], scale: 255) else { return nil }
            return ColorValue(x,y,z,alpha)
        case "hsl", "hsla":
            guard let h = angle(parts[0]), parts[1].hasSuffix("%"), parts[2].hasSuffix("%"),
                  let s = unit(parts[1]), let l = unit(parts[2]) else { return nil }
            let chroma = (1-abs(2*l-1))*s
            let x = chroma * (1-abs((h/60).truncatingRemainder(dividingBy: 2)-1))
            let m = l-chroma/2
            let steps = [(chroma,x,0.0),(x,chroma,0),(0,chroma,x),(0,x,chroma),(x,0,chroma),(chroma,0,x)]
            let v = steps[Int(h/60)]
            return ColorValue(v.0+m,v.1+m,v.2+m,alpha)
        case "oklch":
            guard let l = unit(parts[0]), let c = unit(parts[1]), let h = angle(parts[2]) else { return nil }
            let chroma = parts[1].hasSuffix("%") ? c * 0.4 : c
            let x = chroma*cos(h * .pi/180), y = chroma*sin(h * .pi/180)
            func cube(_ n: Double) -> Double { n*n*n }
            let u = cube(l + 0.3963377774*x + 0.2158037573*y)
            let v = cube(l - 0.1055613458*x - 0.0638541728*y)
            let w = cube(l - 0.0894841775*x - 1.291485548*y)
            func gamma(_ n: Double) -> Double { n <= 0.0031308 ? n*12.92 : 1.055*pow(n,1/2.4)-0.055 }
            return ColorValue(gamma(4.0767416621*u - 3.3077115913*v + 0.2309699292*w),
                              gamma(-1.2684380046*u + 2.6097574011*v - 0.3413193965*w),
                              gamma(-0.0041960863*u - 0.7034186147*v + 1.707614701*w),alpha)
        default: return nil
        }
    }
}
