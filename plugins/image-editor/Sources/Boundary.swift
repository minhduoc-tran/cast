import Foundation

/// Drawings stay where they show in the result, so none is lost on the empty desk around it.
extension EditState {
    /// In picture pixels. Pixelation and spotlight only work on the picture; the rest may also lie on its backdrop.
    func area(for kinds: [Kind]) -> CGRect {
        let scene = Scene(self)
        if kinds.contains(where: { $0 == .pixelate || $0 == .spotlight }) { return scene.visible }
        return CGRect(x: -scene.offset.width, y: -scene.offset.height, width: scene.canvas.width, height: scene.canvas.height)
    }

    /// How far these can really move. One that is already outside, after a crop for example, comes back in.
    func allowed(_ delta: CGSize, for marks: [Annotation]) -> CGSize {
        // Tied lines follow their shapes; only on its own does one bend, by its middle.
        let free = marks.filter { !$0.isConnector }
        let boxes = free.isEmpty ? marks.map { CGRect(origin: $0.middle, size: .zero) } : free.map { $0.pictureBounds(unit: picture.unit) }
        guard let x0 = boxes.map(\.minX).min(), let x1 = boxes.map(\.maxX).max(),
              let y0 = boxes.map(\.minY).min(), let y1 = boxes.map(\.maxY).max() else { return delta }
        let area = area(for: marks.map(\.kind))
        func limit(_ value: CGFloat, _ a: CGFloat, _ b: CGFloat) -> CGFloat {
            // What is larger than the area keeps covering it.
            min(max(value, min(a, b)), max(a, b))
        }
        return CGSize(width: limit(delta.width, area.minX - x0, area.maxX - x1),
                      height: limit(delta.height, area.minY - y0, area.maxY - y1))
    }

    func moved(_ mark: Annotation, by delta: CGSize) -> Annotation { mark.moved(by: allowed(delta, for: [mark])) }
}

extension CGRect {
    func nearest(to point: CGPoint) -> CGPoint {
        CGPoint(x: min(max(point.x, minX), maxX), y: min(max(point.y, minY), maxY))
    }
}
