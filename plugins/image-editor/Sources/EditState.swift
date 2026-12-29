import AppKit

enum Backdrop: Equatable {
    case none
    case gradient(Int)
    case color(Ink)
    case image(CGImage)

    /// The colors of the top left corner, a glow top right, a glow bottom left, and the bottom right corner.
    static let gradients: [[UInt32]] = [
        [0xffb38a, 0xff7aa8, 0xffd9a0, 0xe8558f], [0xffd36e, 0xff9f68, 0xfff0b8, 0xf2705c], [0xff8fb8, 0xc77dff, 0xffc2d4, 0x7b5cf0],
        [0x9b8cff, 0x5cc8ff, 0xd4a5ff, 0x4a4fe0], [0x5aa9ff, 0x7de3f4, 0x4b6bff, 0x2438b8], [0x6fd6ff, 0xb8f3e6, 0x4fa3ff, 0x2f74e0],
        [0x5fe0b0, 0xc4f58a, 0x3cc4c4, 0x12908f], [0x2fa58c, 0x7fd8a0, 0x15708a, 0x0b4358], [0xffd6e4, 0xd9e4ff, 0xfff1d6, 0xc8b8f5],
        [0xd9f2ff, 0xfde6f2, 0xe6fff4, 0xb9ccf2], [0xfafafc, 0xeef1f7, 0xffffff, 0xd5dae6], [0xf3e9dc, 0xfaf5ec, 0xe7d3bd, 0xcdb298],
        [0x3b4668, 0x6c5b9c, 0x25395c, 0x141a30], [0x34343c, 0x50505c, 0x26262c, 0x101014], [0x1d2b4f, 0x7a2f6e, 0x14506b, 0x0c0f26],
    ]
}

/// The frame around the picture. Lengths are in units of the picture.
struct Layout: Equatable {
    var backdrop = Backdrop.none
    var padding: CGFloat = 64
    var corners: CGFloat = 0
    var shadow: CGFloat = 40
    var ratio: Ratio = .auto
    /// Where the picture sits, as fractions of the free room.
    var align = CGPoint(x: 0.5, y: 0.5)
}

enum Ratio: String, CaseIterable {
    case auto = "Auto", square = "1:1", r43 = "4:3", r32 = "3:2", r169 = "16:9", r916 = "9:16", r34 = "3:4", r23 = "2:3"
    var value: CGFloat? {
        let parts = rawValue.split(separator: ":").compactMap { Double($0) }
        return parts.count == 2 ? parts[0] / parts[1] : nil
    }
}

/// Everything undo can bring back.
struct EditState: Equatable {
    var picture: Picture
    /// Stays the same while one opened picture is edited, turned or not.
    var document = UUID()
    var annotations: [Annotation] = []
    var crop: CGRect?
    var layout = Layout()

    static func == (a: EditState, b: EditState) -> Bool {
        a.picture === b.picture && a.annotations == b.annotations && a.crop == b.crop && a.layout == b.layout
    }

    mutating func applyCrop(_ rect: CGRect) {
        // To the nearest pixels. Outward, as `integral` does, a rounding error would add a row.
        let (x, y) = (rect.minX.rounded(), rect.minY.rounded())
        let rect = CGRect(x: x, y: y, width: rect.maxX.rounded() - x, height: rect.maxY.rounded() - y).intersection(picture.bounds)
        guard rect.width >= 1, rect.height >= 1 else { return }
        crop = rect == picture.bounds ? nil : rect
        for i in annotations.indices {
            let reach = annotations[i].kind.hasStyle ? annotations[i].size * picture.unit / 2 : 0
            // Taller than nothing, or a straight line would never intersect.
            let box = annotations[i].pictureBounds(unit: picture.unit).insetBy(dx: -max(reach, 0.5), dy: -max(reach, 0.5))
            // Something written beside the picture was never cropped away.
            annotations[i].hidden = box.intersects(picture.bounds) && !box.intersects(rect)
        }
    }

    mutating func turn(_ turn: Picture.Turn) {
        guard let turned = picture.turned(turn) else { return }
        let old = picture.size, unit = picture.unit
        func map(_ p: CGPoint) -> CGPoint {
            switch turn {
            case .left: return CGPoint(x: p.y, y: old.width - p.x)
            case .right: return CGPoint(x: old.height - p.y, y: p.x)
            case .mirror: return CGPoint(x: old.width - p.x, y: p.y)
            }
        }
        for i in annotations.indices {
            if turn == .mirror { annotations[i].angle.negate() }
            annotations[i].links = annotations[i].links.map { $0?.turned(turn) }
            annotations[i].bend = annotations[i].bend.map { b in
                turn == .left ? CGPoint(x: b.y, y: -b.x) : turn == .right ? CGPoint(x: -b.y, y: b.x) : CGPoint(x: -b.x, y: b.y)
            }
            if annotations[i].kind == .text {
                // Texts stay upright.
                let box = annotations[i].bounds(unit: unit), center = map(box.center)
                annotations[i].points = [CGPoint(x: center.x - box.width / 2, y: center.y - box.height / 2)]
            } else {
                annotations[i].points = annotations[i].points.map(map)
            }
        }
        crop = crop.map { rect in
            let a = map(rect.origin), b = map(CGPoint(x: rect.maxX, y: rect.maxY))
            return CGRect(x: min(a.x, b.x), y: min(a.y, b.y), width: abs(a.x - b.x), height: abs(a.y - b.y))
        }
        picture = turned
    }
}

/// Where things are in the result, in result pixels from its top left corner.
struct Scene: Equatable {
    var canvas: CGSize
    /// The picture's place in the result.
    var card: CGRect
    /// The part of the picture that shows.
    var visible: CGRect

    init(_ state: EditState) {
        visible = state.crop ?? state.picture.bounds
        canvas = visible.size
        card = CGRect(origin: .zero, size: visible.size)
        let layout = state.layout
        guard layout.backdrop != .none else { return }
        let padding = (layout.padding * state.picture.unit).rounded() * 2
        canvas.width += padding
        canvas.height += padding
        if let ratio = layout.ratio.value {
            if canvas.width / canvas.height < ratio { canvas.width = (canvas.height * ratio).rounded() }
            else { canvas.height = (canvas.width / ratio).rounded() }
        }
        card.origin = CGPoint(x: ((canvas.width - card.width) * layout.align.x).rounded(),
                              y: ((canvas.height - card.height) * layout.align.y).rounded())
    }

    /// The whole picture without its frame, for choosing a crop.
    init(uncropped picture: Picture) {
        visible = picture.bounds
        canvas = picture.size
        card = picture.bounds
    }

    /// From picture pixels to result pixels.
    var offset: CGSize { CGSize(width: card.minX - visible.minX, height: card.minY - visible.minY) }
}

extension EditState {
    /// The first backdrop also rounds a square picture, which looks cut off otherwise.
    mutating func setBackdrop(_ backdrop: Backdrop) {
        if layout.backdrop == .none && backdrop != .none && layout.corners == 0 { layout.corners = 10 }
        // Rounded corners without a backdrop would leave see-through notches.
        if backdrop == .none { layout.corners = 0 }
        layout.backdrop = backdrop
    }
}
