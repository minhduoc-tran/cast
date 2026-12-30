import AppKit

/// Draws the result, on screen and for export alike. Contexts are in result pixels, y pointing down.
enum Renderer {
    /// The backdrop and the picture. `scale` is device pixels per result pixel: shadows ignore the context's own scale.
    static func drawBase(_ state: EditState, _ scene: Scene, framed: Bool, scale: CGFloat, in context: CGContext) {
        let picture = state.picture, layout = state.layout
        context.interpolationQuality = scale < 1 ? .high : .default
        context.saveGState()
        // A shadow ends where the result does.
        context.clip(to: CGRect(origin: .zero, size: scene.canvas))
        if framed { drawBackdrop(layout.backdrop, size: scene.canvas, in: context) }
        if framed && layout.backdrop != .none && layout.shadow > 0 {
            let blur = layout.shadow * picture.unit * scale
            context.setShadow(offset: CGSize(width: 0, height: -blur * 0.3), blur: blur,
                              color: CGColor(gray: 0, alpha: 0.5))
        }
        // The shadow belongs to the finished shape, so transparent pictures keep theirs too.
        context.beginTransparencyLayer(in: scene.card, auxiliaryInfo: nil)
        clip(to: scene, layout: framed ? layout : nil, unit: picture.unit, in: context)
        draw(picture.image, in: picture.bounds.offsetBy(dx: scene.offset.width, dy: scene.offset.height), context)
        pixelate(state, scene, in: context)
        context.endTransparencyLayer()
        context.restoreGState()
    }

    /// Replaces pixels inside the picture's own layer. Drawn over them, blocks of a see-through picture would let them show.
    private static func pixelate(_ state: EditState, _ scene: Scene, in context: CGContext) {
        let boxes = state.annotations.filter { $0.kind == .pixelate }
        guard !boxes.isEmpty, let mosaic = state.picture.mosaic else { return }
        context.translateBy(x: scene.offset.width, y: scene.offset.height)
        let area = CGMutablePath()
        // Whole pixels: a soft edge would keep part of what is under it.
        for box in boxes {
            let rect = box.bounds(unit: state.picture.unit)
            area.addRect(rect.integral, transform: box.transform(in: rect))
        }
        context.setShouldAntialias(false)
        context.addPath(area)
        context.clip(using: .winding)
        context.interpolationQuality = .none
        context.setBlendMode(.copy)
        draw(mosaic, in: state.picture.bounds, context)
    }

    static func drawAnnotations(_ state: EditState, _ scene: Scene, framed: Bool, except: UUID? = nil,
                                previews: PenPreviews? = nil, in context: CGContext) {
        let shown = state.annotations.filter { ($0.hidden && framed) == false && $0.id != except }
        let picture = state.picture, unit = picture.unit
        let lit = shown.filter { $0.kind == .spotlight }
        if !lit.isEmpty {
            context.saveGState()
            clip(to: scene, layout: framed ? state.layout : nil, unit: unit, in: context)
            context.translateBy(x: scene.offset.width, y: scene.offset.height)
            context.beginTransparencyLayer(auxiliaryInfo: nil)
            context.setFillColor(gray: 0, alpha: 0.6)
            context.fill(picture.bounds)
            context.setBlendMode(.clear)
            for box in lit {
                let rect = box.bounds(unit: unit), corner = min(6 * unit, rect.width / 2, rect.height / 2)
                var turn = box.transform(in: rect)
                context.addPath(CGPath(roundedRect: rect, cornerWidth: corner, cornerHeight: corner, transform: &turn))
                context.fillPath()
            }
            context.endTransparencyLayer()
            context.restoreGState()
        }
        context.saveGState()
        context.translateBy(x: scene.offset.width, y: scene.offset.height)
        for annotation in shown where annotation.kind.hasStyle {
            if annotation.angle != 0 {
                context.saveGState()
                context.concatenate(annotation.transform(in: annotation.bounds(unit: unit)))
            }
            defer { if annotation.angle != 0 { context.restoreGState() } }
            // As one layer, or strokes would show where they cross. A highlighter is a single stroke and multiplies.
            let clear = annotation.opacity < 1 && annotation.kind != .highlighter
            if clear {
                context.saveGState()
                context.setAlpha(annotation.opacity)
                context.beginTransparencyLayer(in: annotation.reach(unit: unit), auxiliaryInfo: nil)
            }
            defer {
                if clear {
                    context.endTransparencyLayer()
                    context.restoreGState()
                }
            }
            if annotation.kind == .pen, let previews, previews.draw(annotation, unit: unit, in: context) { continue }
            draw(annotation, unit: unit, in: context)
        }
        context.restoreGState()
    }

    static func export(_ state: EditState, scale: CGFloat = 1) -> CGImage? {
        let scene = Scene(state)
        let size = CGSize(width: max(1, (scene.canvas.width * scale).rounded()), height: max(1, (scene.canvas.height * scale).rounded()))
        guard let context = Picture.context(size: size, like: state.picture.image) else { return nil }
        context.translateBy(x: 0, y: size.height)
        context.scaleBy(x: size.width / scene.canvas.width, y: -size.height / scene.canvas.height)
        drawBase(state, scene, framed: true, scale: scale, in: context)
        drawAnnotations(state, scene, framed: true, in: context)
        return context.makeImage()
    }

    // MARK: Parts

    private static func clip(to scene: Scene, layout: Layout?, unit: CGFloat, in context: CGContext) {
        let corner = min((layout?.corners ?? 0) * unit, scene.card.width / 2, scene.card.height / 2)
        context.addPath(CGPath(roundedRect: scene.card, cornerWidth: corner, cornerHeight: corner, transform: nil))
        context.clip()
    }

    static func draw(_ image: CGImage, in rect: CGRect, _ context: CGContext) {
        context.saveGState()
        context.translateBy(x: rect.minX, y: rect.maxY)
        context.scaleBy(x: 1, y: -1)
        context.draw(image, in: CGRect(origin: .zero, size: rect.size))
        context.restoreGState()
    }

    /// Small pictures of the gradients, for choosing one.
    static let gradientSwatches: [CGImage] = Backdrop.gradients.indices.compactMap { index in
        let size = CGSize(width: 72, height: 72)
        guard let context = Picture.context(size: size) else { return nil }
        context.translateBy(x: 0, y: size.height)
        context.scaleBy(x: 1, y: -1)
        drawBackdrop(.gradient(index), size: size, in: context)
        return context.makeImage()
    }

    static func drawBackdrop(_ backdrop: Backdrop, size: CGSize, in context: CGContext) {
        let area = CGRect(origin: .zero, size: size)
        context.saveGState()
        defer { context.restoreGState() }
        context.clip(to: area)
        switch backdrop {
        case .none: break
        case .color(let ink):
            context.setFillColor(ink.cgColor)
            context.fill(area)
        case .gradient(let index):
            let colors = Backdrop.gradients[index].map { Ink($0).cgColor }, space = CGColorSpace(name: CGColorSpace.sRGB)
            if let base = CGGradient(colorsSpace: space, colors: [colors[0], colors[3]] as CFArray, locations: nil) {
                context.drawLinearGradient(base, start: .zero, end: CGPoint(x: size.width, y: size.height), options: [])
            }
            // Two soft glows in the other corners, stretched to the shape of the result.
            for (color, corner) in [(colors[1], CGPoint(x: 0.95, y: 0.05)), (colors[2], CGPoint(x: 0.05, y: 0.95))] {
                guard let glow = CGGradient(colorsSpace: space, colors: [color, color.copy(alpha: 0)!] as CFArray, locations: nil) else { continue }
                context.saveGState()
                context.scaleBy(x: size.width, y: size.height)
                context.drawRadialGradient(glow, startCenter: corner, startRadius: 0, endCenter: corner, endRadius: 0.8, options: [])
                context.restoreGState()
            }
        case .image(let image):
            let scale = max(size.width / CGFloat(image.width), size.height / CGFloat(image.height))
            let w = CGFloat(image.width) * scale, h = CGFloat(image.height) * scale
            draw(image, in: CGRect(x: (size.width - w) / 2, y: (size.height - h) / 2, width: w, height: h), context)
        }
    }

    private static func draw(_ annotation: Annotation, unit: CGFloat, in context: CGContext) {
        context.saveGState()
        defer { context.restoreGState() }
        let box = annotation.bounds(unit: unit)
        context.setStrokeColor(annotation.ink.cgColor)
        context.setFillColor(annotation.ink.cgColor)
        context.setLineWidth(annotation.size * unit)
        context.setLineCap(.round)
        context.setLineJoin(.round)
        switch annotation.kind {
        case .text:
            let inset = annotation.textInset(unit: unit)
            if annotation.filled {
                let corner = annotation.size * unit * 0.3
                context.addPath(CGPath(roundedRect: box, cornerWidth: corner, cornerHeight: corner, transform: nil))
                context.fillPath()
            }
            write(annotation.attributedText(unit: unit), in: box.insetBy(dx: inset.width, dy: inset.height), context)
        case .number:
            context.fillEllipse(in: box)
            let label = NSAttributedString(string: "\(annotation.number)", attributes: [
                .font: NSFont.systemFont(ofSize: box.height * (annotation.number > 99 ? 0.4 : 0.54), weight: .bold),
                .foregroundColor: NSColor(cgColor: annotation.ink.contrast.cgColor)!,
            ])
            let size = label.size()
            write(label, in: CGRect(x: box.midX - size.width / 2, y: box.midY - size.height / 2, width: size.width + 1, height: size.height), context)
        case .highlighter:
            context.setBlendMode(.multiply)
            context.setAlpha(0.55 * annotation.opacity)
            context.addPath(annotation.path(unit: unit))
            context.strokePath()
        case .pen:
            context.addPath(outline(annotation, unit: unit))
            context.fillPath()
        case .arrow where annotation.isSolidArrow:
            context.setLineWidth(annotation.size * unit * 0.3)
            context.addPath(annotation.path(unit: unit))
            context.drawPath(using: .fillStroke)
        default:
            let clean = annotation.path(unit: unit)
            if annotation.filled {
                context.saveGState()
                context.addPath(clean)
                if annotation.fill != .solid {
                    context.clip()
                    context.setLineWidth(annotation.size * unit / 2)
                    context.addPath(hatch(annotation, unit: unit))
                    context.strokePath()
                } else { context.fillPath() }
                context.restoreGState()
            }
            let body = CGMutablePath()
            let line = annotation.kind.isLine
            if annotation.sketch { body.addPath(outline(annotation, unit: unit)) }
            else if !line { body.addPath(clean) }
            else {
                body.move(to: annotation.points[0])
                body.addQuadCurve(to: annotation.points[1], control: annotation.control)
            }
            context.saveGState()
            if annotation.kind.canRound && !annotation.round && !annotation.sketch { context.setLineJoin(.miter) }
            context.setLineDash(phase: 0, lengths: annotation.dash.pattern(width: annotation.size * unit))
            context.addPath(body)
            context.strokePath()
            context.restoreGState()
            if annotation.kind == .arrow {
                // Never dashed: a head of two dots says nothing.
                context.addPath(head(annotation, unit: unit))
                context.strokePath()
            }
        }
    }

    /// One tight transparent bitmap per completed pen stroke. Repeatedly filling
    /// thousands of overlapping pressure samples is costly. Export stays vector.
    final class PenPreviews {
        private final class Entry {
            let mark: Annotation
            let scale, unit: CGFloat
            let image: CGImage
            init(_ mark: Annotation, _ scale: CGFloat, _ unit: CGFloat, _ image: CGImage) {
                self.mark = mark; self.scale = scale; self.unit = unit; self.image = image
            }

            // Panning or moving a selection can reuse the original stroke.
            func matches(_ other: Annotation) -> Bool {
                if mark == other { return true }
                guard mark.ink == other.ink, mark.size == other.size, mark.points.count == other.points.count else { return false }
                let dx = other.points[0].x - mark.points[0].x, dy = other.points[0].y - mark.points[0].y
                return zip(mark.points, other.points).allSatisfy { a, b in
                    abs(b.x - a.x - dx) < 0.0001 && abs(b.y - a.y - dy) < 0.0001
                }
            }
        }
        private let images = NSCache<NSUUID, Entry>()
        var drawing: UUID?
        init() { images.totalCostLimit = 48 * 1024 * 1024 }

        func draw(_ mark: Annotation, unit: CGFloat, in context: CGContext) -> Bool {
            guard mark.points.count > 1 else { return false }
            if drawing == mark.id {
                context.saveGState()
                context.setLineWidth(mark.size * unit * 1.5)
                context.setStrokeColor(mark.ink.cgColor)
                context.setLineCap(.round)
                context.setLineJoin(.round)
                context.addPath(mark.path(unit: unit))
                context.strokePath()
                context.restoreGState()
                return true
            }
            let pad = mark.size * unit + 1
            let rect = mark.bounds(unit: unit).insetBy(dx: -pad, dy: -pad)
            let scale = min(hypot(context.ctm.a, context.ctm.b), sqrt(4_000_000 / (rect.width * rect.height)))
            let key = mark.id as NSUUID
            if let known = images.object(forKey: key), known.scale == scale, known.unit == unit, known.matches(mark) {
                Renderer.draw(known.image, in: rect, context)
                return true
            }
            let size = CGSize(width: ceil(rect.width * scale), height: ceil(rect.height * scale))
            guard let layer = Picture.context(size: size) else { return false }
            layer.translateBy(x: 0, y: size.height)
            layer.scaleBy(x: size.width / rect.width, y: -size.height / rect.height)
            layer.translateBy(x: -rect.minX, y: -rect.minY)
            Renderer.draw(mark, unit: unit, in: layer)
            guard let image = layer.makeImage() else { return false }
            images.setObject(Entry(mark, scale, unit, image), forKey: key, cost: image.bytesPerRow * image.height)
            Renderer.draw(image, in: rect, context)
            return true
        }
    }

    // MARK: By hand

    /// Hand-drawn outlines take some work: kept until the annotation changes.
    private static var outlines: [UUID: (annotation: Annotation, unit: CGFloat, path: CGPath)] = [:]

    private static func outline(_ annotation: Annotation, unit: CGFloat) -> CGPath {
        if let known = outlines[annotation.id], known.annotation == annotation, known.unit == unit { return known.path }
        let path: CGPath
        if annotation.kind == .pen {
            // The preview already caches the raster. Don't retain the much
            // larger pen geometry in the shared shape cache as well.
            return penStroke(annotation.points, width: annotation.size * unit * 1.5)
        } else {
            var sketch = Sketch(seed: annotation.id, twice: annotation.dash == .solid, gain: annotation.sloppiness.gain)
            let small = scaled(annotation, by: 1 / unit)
            switch annotation.kind {
            case .ellipse: sketch.ellipse(in: small.bounds(unit: 1))
            case .line, .arrow:
                if small.bend == nil { sketch.line(small.points[0], small.points[1]) }
                else { sketch.curve(small.points[0], small.control, small.points[1]) }
            default: sketch.rounded(small.corners, cut: small.rounding(unit: 1))
            }
            path = enlarged(sketch.path, unit)
        }
        if outlines.count > 400 { outlines = [:] }
        outlines[annotation.id] = (annotation, unit, path)
        return path
    }

    private static func head(_ annotation: Annotation, unit: CGFloat) -> CGPath {
        let ends = annotation.arrowHead(unit: unit), tip = annotation.points[1]
        guard annotation.sketch else {
            let path = CGMutablePath()
            path.addLines(between: [ends[0], tip, ends[1]])
            return path
        }
        var sketch = Sketch(seed: annotation.id, twice: true, gain: annotation.sloppiness.gain)
        for end in ends { sketch.line(CGPoint(x: end.x / unit, y: end.y / unit), CGPoint(x: tip.x / unit, y: tip.y / unit)) }
        return enlarged(sketch.path, unit)
    }

    private static func hatch(_ annotation: Annotation, unit: CGFloat) -> CGPath {
        var sketch = Sketch(seed: annotation.id, twice: annotation.sketch, gain: annotation.sloppiness.gain)
        sketch.hatch(scaled(annotation, by: 1 / unit).bounds(unit: 1), gap: annotation.size * 2.4 + 3, crossed: annotation.fill == .cross)
        return enlarged(sketch.path, unit)
    }

    private static func scaled(_ annotation: Annotation, by scale: CGFloat) -> Annotation {
        var copy = annotation
        copy.points = annotation.points.map { CGPoint(x: $0.x * scale, y: $0.y * scale) }
        copy.bend = annotation.bend.map { CGPoint(x: $0.x * scale, y: $0.y * scale) }
        return copy
    }

    private static func enlarged(_ path: CGPath, _ unit: CGFloat) -> CGPath {
        var scale = CGAffineTransform(scaleX: unit, y: unit)
        return path.copy(using: &scale) ?? path
    }

    private static func write(_ text: NSAttributedString, in rect: CGRect, _ context: CGContext) {
        NSGraphicsContext.saveGraphicsState()
        NSGraphicsContext.current = NSGraphicsContext(cgContext: context, flipped: true)
        text.draw(with: rect, options: [.usesLineFragmentOrigin])
        NSGraphicsContext.restoreGraphicsState()
    }
}
