import SwiftUI

// Retain hue at zero saturation and retain saturation at black. Converting back to
// RGB after every drag and then reading the hue would snap the controls to red.
struct ColorMix: Equatable {
    var hue: Double
    var saturation: Double
    var brightness: Double
    var alpha: Double

    init(_ value: ColorValue) {
        let color = value.color
        hue = color.hueComponent
        saturation = color.saturationComponent
        brightness = color.brightnessComponent
        alpha = color.alphaComponent
    }

    var value: ColorValue {
        let h = hue * 6
        let c = saturation * brightness
        let x = c * (1 - abs(h.truncatingRemainder(dividingBy: 2) - 1))
        let m = brightness - c
        let rgb = [(c,x,0.0), (x,c,0), (0,c,x), (0,x,c), (x,0,c), (c,0,x)][Int(h) % 6]
        return ColorValue(rgb.0 + m, rgb.1 + m, rgb.2 + m, alpha)
    }

    mutating func change(_ point: CGPoint, in size: CGSize) {
        saturation = Self.ratio(point.x, size.width)
        brightness = 1 - Self.ratio(point.y, size.height)
    }

    static func ratio(_ p: CGFloat, _ length: CGFloat) -> Double {
        min(1, max(0, p / max(1, length)))
    }
}

struct Checker: View {
    var body: some View {
        Canvas { context, size in
            let tile: CGFloat = 6
            context.fill(Path(CGRect(origin: .zero, size: size)), with: .color(.white))
            var dark = Path()
            for row in 0...Int(size.height / tile) {
                for column in stride(from: row % 2, through: Int(size.width / tile), by: 2) {
                    dark.addRect(CGRect(x: CGFloat(column) * tile, y: CGFloat(row) * tile, width: tile, height: tile))
                }
            }
            context.fill(dark, with: .color(Color(white: 0.74)))
        }
    }
}

struct Swatch: View {
    let value: ColorValue
    var radius: CGFloat = 6
    var body: some View {
        let shape = RoundedRectangle(cornerRadius: radius, style: .continuous)
        ZStack {
            if value.a < 255 { Checker() }
            Color(nsColor: value.color)
        }
        .clipShape(shape)
        .overlay(shape.strokeBorder(.primary.opacity(0.12), lineWidth: 0.5))
    }
}

private let rainbow: [Color] = [.redRGB, Color(.sRGB, red: 1, green: 1, blue: 0),
    Color(.sRGB, red: 0, green: 1, blue: 0), Color(.sRGB, red: 0, green: 1, blue: 1),
    Color(.sRGB, red: 0, green: 0, blue: 1), Color(.sRGB, red: 1, green: 0, blue: 1), .redRGB]

private extension Color {
    static var redRGB: Self { Color(.sRGB, red: 1, green: 0, blue: 0) }
}

private struct Track<Fill: View>: View {
    @Binding var fraction: Double
    let label: String
    let readout: String
    let knob: Color
    @ViewBuilder var fill: () -> Fill

    var body: some View {
        HStack(spacing: 8) {
            GeometryReader { proxy in
                let width = max(1, proxy.size.width - 16)
                ZStack(alignment: .leading) {
                    fill().clipShape(Capsule()).overlay(Capsule().strokeBorder(.primary.opacity(0.1), lineWidth: 0.5))
                    Knob(color: knob, size: 16).offset(x: width * fraction)
                }
                .contentShape(Rectangle())
                .gesture(DragGesture(minimumDistance: 0).onChanged {
                    fraction = ColorMix.ratio($0.location.x - 8, width)
                })
            }.frame(height: 16)
            Text(readout).monospacedDigit().font(.system(size: 11))
                .foregroundStyle(.secondary).frame(width: 34, alignment: .trailing)
        }
        .accessibilityElement(children: .ignore).accessibilityLabel(label).accessibilityValue(readout)
        .accessibilityAdjustableAction { direction in
            fraction = min(1, max(0, fraction + (direction == .increment ? 0.01 : -0.01)))
        }
    }
}

private struct Knob: View {
    let color: Color
    let size: CGFloat
    var body: some View {
        Circle().fill(color)
            .overlay(Circle().strokeBorder(.white, lineWidth: 2.5))
            .overlay(Circle().strokeBorder(.black.opacity(0.18), lineWidth: 0.5))
            .shadow(color: .black.opacity(0.3), radius: 1.5, y: 0.5)
            .frame(width: size, height: size)
    }
}

/// Saturation and brightness field with the hue and opacity tracks below it.
struct ColorMixer: View {
    @Binding var mix: ColorMix

    var body: some View {
        let pigment = Color(nsColor: mix.value.color.withAlphaComponent(1))
        let pure = Color(hue: mix.hue, saturation: 1, brightness: 1)
        let shape = RoundedRectangle(cornerRadius: 8, style: .continuous)
        VStack(spacing: 12) {
            GeometryReader { proxy in
                let width = proxy.size.width, height = proxy.size.height
                ZStack(alignment: .topLeading) {
                    LinearGradient(colors: [.white, pure], startPoint: .leading, endPoint: .trailing)
                        .overlay(LinearGradient(colors: [.black.opacity(0), .black], startPoint: .top, endPoint: .bottom))
                        .clipShape(shape).overlay(shape.strokeBorder(.primary.opacity(0.1), lineWidth: 0.5))
                    Knob(color: pigment, size: 18)
                        .position(x: max(10, min(width - 10, mix.saturation * width)),
                                  y: max(10, min(height - 10, (1 - mix.brightness) * height)))
                }.contentShape(Rectangle())
                .gesture(DragGesture(minimumDistance: 0).onChanged { mix.change($0.location, in: proxy.size) })
                .accessibilityElement(children: .ignore)
                .accessibilityLabel("Saturation and brightness").accessibilityValue(mix.value.hex)
            }.frame(minHeight: 130)
            Track(fraction: $mix.hue, label: "Hue", readout: "\(Int((mix.hue*360).rounded()))°", knob: pure) {
                LinearGradient(colors: rainbow, startPoint: .leading, endPoint: .trailing)
            }
            Track(fraction: $mix.alpha, label: "Opacity", readout: "\(Int((mix.alpha*100).rounded()))%", knob: pigment) {
                Checker().overlay(LinearGradient(colors: [pigment.opacity(0), pigment],
                                                  startPoint: .leading, endPoint: .trailing))
            }
        }
    }
}
