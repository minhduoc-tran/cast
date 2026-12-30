import SwiftUI

/// A capsule outline that starts at the top centre, so progress runs around it like a clock hand.
private struct ClockwiseCapsule: Shape {
    func path(in rect: CGRect) -> Path {
        let r = rect.height / 2
        var p = Path()
        p.move(to: CGPoint(x: rect.midX, y: rect.minY))
        p.addLine(to: CGPoint(x: rect.maxX - r, y: rect.minY))
        p.addArc(center: CGPoint(x: rect.maxX - r, y: rect.midY), radius: r,
                 startAngle: .degrees(-90), endAngle: .degrees(90), clockwise: false)
        p.addLine(to: CGPoint(x: rect.minX + r, y: rect.maxY))
        p.addArc(center: CGPoint(x: rect.minX + r, y: rect.midY), radius: r,
                 startAngle: .degrees(90), endAngle: .degrees(270), clockwise: false)
        p.closeSubpath()
        return p
    }
}

/// Session progress around the floating pill, with its light falling inside.
struct PillEdge: View {
    let fraction: Double
    let running: Bool

    var body: some View {
        let color = LinearGradient(colors: running ? [.accent, .glow] : [.muted, .muted],
                                   startPoint: .leading, endPoint: .trailing)
        let edge = ClockwiseCapsule().trim(from: 0, to: fraction)
        ZStack {
            if running {
                LinearGradient(colors: [.accent.opacity(0.42), .accent.opacity(0.06)], startPoint: .leading, endPoint: .trailing)
                edge.stroke(color, lineWidth: 5).blur(radius: 4).opacity(0.7)
            }
            edge.stroke(color, style: StrokeStyle(lineWidth: 2, lineCap: .round)).padding(1)
        }
        .allowsHitTesting(false)
    }
}

/// Four bars that take a new shape each second. Core Animation moves them outside this process:
/// animating them in SwiftUI kept redrawing the pill and cost several percent of a CPU core.
struct Pulse: NSViewRepresentable {
    let second: Int
    let moves: Bool

    func makeNSView(context: Context) -> PulseBars { PulseBars(frame: .zero) }
    func updateNSView(_ view: PulseBars, context: Context) { view.show(second, duration: moves ? 0.6 : 0) }
}

final class PulseBars: NSView {
    private static let heights: [[CGFloat]] = [[5, 12, 8, 4], [9, 5, 13, 7], [4, 10, 6, 11], [11, 7, 10, 5], [6, 13, 5, 9]]
    private var bars: [CAGradientLayer] = []

    override init(frame: NSRect) {
        super.init(frame: frame)
        wantsLayer = true
        bars = (0..<4).map { i in
            let bar = CAGradientLayer()
            bar.colors = [NSColor(Color.accent).cgColor, NSColor(Color.glow).cgColor]
            bar.cornerRadius = 1.25
            bar.position = CGPoint(x: 1.25 + CGFloat(i) * 4.5, y: 7)
            bar.bounds.size = CGSize(width: 2.5, height: 5)
            layer?.addSublayer(bar)
            return bar
        }
    }

    required init?(coder: NSCoder) { nil }
    override func hitTest(_ point: NSPoint) -> NSView? { nil }

    func show(_ second: Int, duration: Double) {
        CATransaction.begin()
        CATransaction.setAnimationDuration(duration)
        CATransaction.setAnimationTimingFunction(CAMediaTimingFunction(name: .easeInEaseOut))
        let heights = Self.heights[second % Self.heights.count]
        for (bar, height) in zip(bars, heights) { bar.bounds.size.height = height }
        CATransaction.commit()
    }
}
