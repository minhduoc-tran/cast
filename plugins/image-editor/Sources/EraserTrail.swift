import AppKit

/// Short, fading strokes in view coordinates. Only Core Animation redraws
/// the shadow. The canvas, undo history and exported picture never contain it.
final class EraserTrail: NSView {
    private var last = CGPoint.zero
    private var next = 0
    private var strokes: [CALayer] = []
    private static let capacity = 24

    override init(frame: NSRect) {
        super.init(frame: frame)
        autoresizingMask = [.width, .height]
        wantsLayer = true
        layer?.masksToBounds = true
        // Composite overlapping ends together before applying transparency.
        layer?.allowsGroupOpacity = true
        alphaValue = 0.42
    }

    required init?(coder: NSCoder) { fatalError() }
    override var isFlipped: Bool { true }
    override func hitTest(_ point: NSPoint) -> NSView? { nil }

    func start(at point: CGPoint) {
        last = point
        stroke(to: point, length: 0)
    }

    func follow(to point: CGPoint) {
        let length = hypot(point.x - last.x, point.y - last.y)
        // Keep slow movements from piling up a dark spot.
        guard length >= 4 else { return }
        stroke(to: point, length: length)
        last = point
    }

    private func stroke(to point: CGPoint, length: CGFloat) {
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        defer { CATransaction.commit() }
        if next == strokes.count {
            let mark = CALayer()
            mark.backgroundColor = CGColor(gray: 0.52, alpha: 1)
            mark.cornerRadius = 6
            mark.shadowColor = CGColor(gray: 0.1, alpha: 1)
            mark.shadowOffset = .zero
            mark.shadowRadius = 3
            mark.shadowOpacity = 0.2
            mark.opacity = 0
            layer?.addSublayer(mark)
            strokes.append(mark)
        }
        let mark = strokes[next]
        next = (next + 1) % Self.capacity
        mark.bounds = CGRect(x: 0, y: 0, width: length + 12, height: 12)
        mark.position = CGPoint(x: (last.x + point.x) / 2, y: (last.y + point.y) / 2)
        mark.setAffineTransform(CGAffineTransform(rotationAngle: atan2(point.y - last.y, point.x - last.x)))
        mark.shadowPath = CGPath(roundedRect: mark.bounds, cornerWidth: 6, cornerHeight: 6, transform: nil)
        let fade = CABasicAnimation(keyPath: "opacity")
        fade.fromValue = 1
        fade.toValue = 0
        fade.duration = 0.18
        fade.timingFunction = CAMediaTimingFunction(name: .easeIn)
        mark.add(fade, forKey: "fade")
        let taper = CABasicAnimation(keyPath: "transform.scale.y")
        taper.fromValue = 1
        taper.toValue = 0.1
        taper.duration = fade.duration
        mark.add(taper, forKey: "taper")
    }
}
