import SwiftUI

extension Color {
    /// Follows Settings. NotchView rebuilds its content when it changes.
    @MainActor static var accent = Accent.blue.color
    @MainActor static var glow = Accent.blue.glow
    static let charge = Color(red: 0.24, green: 0.86, blue: 0.52)
    static let muted = Color(white: 0.62)
}

extension Accent {
    var color: Color {
        switch self {
        case .blue: return Color(red: 0.25, green: 0.58, blue: 1)
        case .orange: return Color(red: 1, green: 0.58, blue: 0.13)
        case .green: return Color(red: 0.22, green: 0.80, blue: 0.47)
        case .pink: return Color(red: 1, green: 0.40, blue: 0.62)
        }
    }

    /// The lighter end of the pill's light.
    var glow: Color {
        switch self {
        case .blue: return Color(red: 0.36, green: 0.86, blue: 1)
        case .orange: return Color(red: 1, green: 0.82, blue: 0.36)
        case .green: return Color(red: 0.62, green: 0.95, blue: 0.55)
        case .pink: return Color(red: 1, green: 0.68, blue: 0.80)
        }
    }
}

extension Font {
    static let reading = Font.system(size: 11, weight: .medium, design: .monospaced)
}

/// Near a camera the two upper curves meet the screen edge tangentially. Elsewhere it is a plain pill.
struct Outline: InsettableShape {
    let attached: Bool
    var inset: CGFloat = 0

    func inset(by amount: CGFloat) -> Outline { Outline(attached: attached, inset: inset + amount) }

    func path(in full: CGRect) -> Path {
        guard attached else {
            let rect = full.insetBy(dx: inset, dy: inset)
            return Path(roundedRect: rect, cornerRadius: min(rect.height / 2, 28 - inset), style: .continuous)
        }
        let w = full.width, h = full.height
        let r = min(h * 0.47, 28), lip: CGFloat = 9
        var p = Path()
        p.move(to: .zero)
        p.addQuadCurve(to: CGPoint(x: lip, y: lip), control: CGPoint(x: lip, y: 0))
        p.addLine(to: CGPoint(x: lip, y: h - r))
        p.addQuadCurve(to: CGPoint(x: lip + r, y: h), control: CGPoint(x: lip, y: h))
        p.addLine(to: CGPoint(x: w - lip - r, y: h))
        p.addQuadCurve(to: CGPoint(x: w - lip, y: h - r), control: CGPoint(x: w - lip, y: h))
        p.addLine(to: CGPoint(x: w - lip, y: lip))
        p.addQuadCurve(to: CGPoint(x: w, y: 0), control: CGPoint(x: w - lip, y: 0))
        p.closeSubpath()
        return p
    }
}

/// The share of a session that is left, as in the extension's icon.
struct Ring: View {
    let fraction: Double
    let size: CGFloat
    let line: CGFloat
    var tint: Color?

    var body: some View {
        ZStack {
            Circle().stroke(.white.opacity(0.16), lineWidth: line)
            Circle().trim(from: 0, to: fraction)
                .stroke(tint ?? .accent, style: StrokeStyle(lineWidth: line, lineCap: .round))
                .rotationEffect(.degrees(-90))
        }
        .padding(line / 2)
        .frame(width: size, height: size)
    }
}

struct Bar: View {
    let fraction: Double
    let tint: Color

    var body: some View {
        GeometryReader { area in
            Capsule().fill(.white.opacity(0.16))
            if fraction > 0 { Capsule().fill(tint).frame(width: max(4, area.size.width * fraction)) }
        }
        .frame(height: 4)
    }
}

struct IconButton: View {
    let icon: String
    let label: String
    var selected = false
    let action: () -> Void
    @State private var hovered = false

    var body: some View {
        Button(action: action) {
            Image(systemName: icon).font(.system(size: 12, weight: .semibold))
                .foregroundStyle(selected || hovered ? .white : .muted)
                .frame(width: 30, height: 24)
                .background(.white.opacity(selected ? 0.16 : hovered ? 0.09 : 0), in: Capsule())
                .contentShape(Rectangle())
        }
        .focusable(false)
        .help(label).accessibilityLabel(label).onHover { hovered = $0 }
    }
}
