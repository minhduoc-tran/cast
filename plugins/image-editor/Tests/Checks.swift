import SwiftUI

/// What a user can do, checked on real pictures and on the canvas with real mouse events.
@main
struct Checks {
    static func expect(_ ok: Bool, _ what: String, line: Int = #line) {
        guard !ok else { return }
        print("FAILED line \(line): \(what)")
        exit(1)
    }

    /// White, with black vertical stripes in the left half.
    static func sample(_ w: Int = 400, _ h: Int = 200) -> Picture {
        let c = Picture.context(size: CGSize(width: w, height: h))!
        c.setFillColor(.white)
        c.fill(CGRect(x: 0, y: 0, width: w, height: h))
        c.setFillColor(.black)
        for x in stride(from: 0, to: w / 2, by: 4) { c.fill(CGRect(x: x, y: 0, width: 2, height: h)) }
        return Picture(image: c.makeImage()!, name: "sample")
    }

    static func pixel(_ image: CGImage, _ x: Int, _ y: Int) -> [Int] {
        let c = Picture.context(size: CGSize(width: 1, height: 1))!
        c.interpolationQuality = .none
        c.draw(image, in: CGRect(x: -x, y: y - image.height + 1, width: image.width, height: image.height))
        let p = c.data!.assumingMemoryBound(to: UInt8.self)
        return (0..<4).map { Int(p[$0]) }
    }

    static func near(_ a: [Int], _ b: [Int], _ slack: Int = 6) -> Bool { zip(a, b).allSatisfy { abs($0 - $1) <= slack } }

    @MainActor static func main() {
        frame(); crop(); turning(); drawing(); resizing(); output(); history(); mouse(); sources(); editorControls(); rotation(); boundary(); arranging(); grouping(); styling()
        print("Image Editor checks passed")
    }

    static func frame() {
        let picture = sample()
        var state = EditState(picture: picture)
        let same = Renderer.export(state)!
        expect(same.width == 400 && same.height == 200, "an untouched picture keeps its size")
        for (x, y) in [(0, 0), (2, 0), (101, 199), (399, 100)] { expect(pixel(same, x, y) == pixel(picture.image, x, y), "and its pixels") }
        state.setBackdrop(.color(Ink(0x0000ff)))
        state.layout.padding = 50
        state.layout.shadow = 0
        expect(Scene(state).canvas == CGSize(width: 500, height: 300), "padding on every side")
        var out = Renderer.export(state)!
        expect(near(pixel(out, 5, 5), [0, 0, 255, 255]) && near(pixel(out, 440, 150), [255, 255, 255, 255]), "backdrop around, picture inside")
        expect(near(pixel(out, 449, 50), [0, 0, 255, 255]), "round corners show the backdrop")
        state.layout.ratio = .square
        expect(Scene(state).canvas == CGSize(width: 500, height: 500) && Scene(state).card.minY == 150, "ratio adds room, never cuts")
        state.layout.align = CGPoint(x: 0.5, y: 1)
        out = Renderer.export(state)!
        expect(near(pixel(out, 350, 499), [255, 255, 255, 255]), "bottom position touches the edge")
        for ratio in Ratio.allCases {
            state.layout.ratio = ratio
            let scene = Scene(state)
            if let value = ratio.value { expect(abs(scene.canvas.width / scene.canvas.height - value) < 0.01, ratio.rawValue) }
            expect(CGRect(origin: .zero, size: scene.canvas).contains(scene.card), "the picture stays inside for \(ratio.rawValue)")
        }
        state.setBackdrop(.none)
        expect(Scene(state).canvas == picture.size && state.layout.corners == 0, "no backdrop, no frame")
    }

    static func crop() {
        var state = EditState(picture: sample())
        let inside = Annotation(kind: .line, points: [CGPoint(x: 210, y: 50), CGPoint(x: 290, y: 50)], ink: Ink(0xff0000), size: 6)
        let outside = Annotation(kind: .rectangle, points: [CGPoint(x: 5, y: 5), CGPoint(x: 40, y: 40)], ink: Ink(0xff0000), size: 2)
        let beside = Annotation(kind: .number, points: [CGPoint(x: -60, y: -60)], ink: Ink(0xff0000), size: 28)
        state.annotations = [inside, outside, beside]
        state.applyCrop(CGRect(x: 200, y: 0, width: 100, height: 100))
        expect(state.annotations.map(\.hidden) == [false, true, false], "only what was cut off is hidden")
        let out = Renderer.export(state)!
        expect(out.width == 100 && near(pixel(out, 50, 50), [255, 0, 0, 255]), "drawings keep their place in a crop")
        state.applyCrop(state.picture.bounds)
        expect(state.crop == nil && !state.annotations[1].hidden, "a full crop brings everything back")
        state.applyCrop(CGRect(x: -50, y: -50, width: 100, height: 100))
        expect(state.crop == CGRect(x: 0, y: 0, width: 50, height: 50), "a crop stays inside the picture")
    }

    static func turning() {
        let picture = sample()
        let mark = Annotation(kind: .pen, points: [CGPoint(x: 300, y: 20)], ink: Ink(0xff0000), size: 10)
        for (turn, back) in [(Picture.Turn.left, Picture.Turn.right), (.right, .left), (.mirror, .mirror)] {
            var state = EditState(picture: picture, annotations: [mark], crop: CGRect(x: 250, y: 10, width: 100, height: 50))
            state.turn(turn)
            let p = state.annotations[0].points[0]
            expect(state.crop!.contains(p), "\(turn): crop and drawings turn together")
            // The striped half goes where the drawing's far side is.
            let far = turn == .left ? (100, 350) : turn == .right ? (100, 50) : (350, 100)
            expect((0..<4).contains { pixel(state.picture.image, far.0 + ($0 % 4), far.1 + ($0 % 4))[0] < 40 }, "\(turn): the picture turns the same way")
            state.turn(back)
            expect(state.annotations[0].points[0] == mark.points[0] && state.crop == CGRect(x: 250, y: 10, width: 100, height: 50), "\(turn): and back")
        }
    }

    static func drawing() {
        let red = Ink(0xff0000), a = CGPoint(x: 220, y: 40), b = CGPoint(x: 380, y: 160)
        func render(_ items: [Annotation]) -> CGImage { Renderer.export(EditState(picture: sample(), annotations: items))! }
        for kind in Kind.allCases {
            var item = Annotation(kind: kind, points: kind == .text || kind == .number ? [a] : [a, b], ink: red, size: kind.sizes[2])
            item.text = "Tiếng Việt"
            item.number = 7
            let out = render([item]), plain = render([])
            let changed = stride(from: 0, to: 400, by: 2).contains { x in stride(from: 0, to: 200, by: 2).contains { pixel(out, x, $0) != pixel(plain, x, $0) } }
            // The right half is plain white: pixelating it changes nothing.
            expect(changed == (kind != .pixelate), "\(kind) draws")
        }
        // Every look of every shape draws, the same each time, and only near its outline.
        for kind in Kind.allCases where kind.canDash {
            for sketch in Sloppiness.allCases {
                for dash in Dash.allCases {
                    for bend in [nil, CGPoint(x: 0, y: 30)] where bend == nil || kind.isLine {
                        var item = Annotation(kind: kind, points: [a, b], ink: red, size: 4, fill: kind.fill(.cross), sloppiness: sketch, dash: dash, round: sketch != .sketched)
                        item.bend = bend
                        let one = render([item]), two = render([item])
                        expect(one.dataProvider!.data! as Data == two.dataProvider!.data! as Data, "\(kind) \(dash) wobbles the same way every time")
                        expect(pixel(one, 205, 100) == [255, 255, 255, 255] && pixel(one, 395, 190) == [255, 255, 255, 255], "and stays in place")
                        let marks = stride(from: 210, to: 395, by: 3).reduce(0) { n, x in n + stride(from: 30, to: 175, by: 3).filter { pixel(one, x, $0)[1] < 100 }.count }
                        expect(marks > 10, "\(kind) \(dash) draws")
                    }
                }
            }
        }
        // A pen crossing itself has no holes.
        let loop = (0...60).map { i -> CGPoint in
            let angle = CGFloat(i) / 15 * CGFloat.pi
            return CGPoint(x: 300 + 50 * cos(angle), y: 100 + 50 * sin(angle))
        }
        let ring = render([Annotation(kind: .pen, points: loop, ink: red, size: 6)])
        for i in stride(from: 6, to: 54, by: 1) { expect(pixel(ring, Int(loop[i].x), Int(loop[i].y))[1] < 120, "a stroke over itself stays full") }

        // The pen preview keeps the same orientation as the exported stroke,
        // even when a group translates it, and recoloring invalidates the cache.
        let previews = Renderer.PenPreviews()
        var pen = Annotation(kind: .pen, points: [CGPoint(x: 245, y: 40), CGPoint(x: 325, y: 120)], ink: red, size: 6)
        for n in 0...2 {
            let context = Picture.context(size: CGSize(width: 400, height: 200))!
            context.translateBy(x: 0, y: 200)
            context.scaleBy(x: 1, y: -1)
            if n == 1 { pen = pen.moved(by: CGSize(width: 12, height: 20)) }
            if n == 2 { pen.ink = Ink(0x0000ff) }
            expect(previews.draw(pen, unit: 1, in: context), "pen preview draws")
            let out = context.makeImage()!
            let point = pen.points[0].toward(pen.points[1], 0.25)
            expect(pixel(out, Int(point.x), Int(point.y))[n == 2 ? 2 : 0] > 235, "cached pen tracks position and color")
        }

        // Stripes under two overlapping boxes: gray blocks, also where they overlap.
        let p1 = Annotation(kind: .pixelate, points: [CGPoint(x: 20, y: 20), CGPoint(x: 120, y: 120)], ink: red, size: 2)
        let p2 = Annotation(kind: .pixelate, points: [CGPoint(x: 160, y: 160), CGPoint(x: 80, y: 80)], ink: red, size: 2)
        let hidden = render([p1, p2])
        for x in 85..<115 { expect((60...200).contains(pixel(hidden, x, 100)[0]), "pixelated stripes can't be told apart") }
        expect(pixel(hidden, 180, 180) == pixel(sample().image, 180, 180), "outside stays sharp")
        // The same stripes on a see-through picture: nothing of them may remain, in the picture or its frame.
        let clear = Picture.context(size: CGSize(width: 400, height: 200))!
        clear.setFillColor(.black)
        for x in stride(from: 0, to: 400, by: 4) { clear.fill(CGRect(x: x, y: 0, width: 2, height: 200)) }
        var glass = EditState(picture: Picture(image: clear.makeImage()!, name: "glass"), annotations: [p1])
        for backdrop in [Backdrop.none, .color(Ink(0xffffff))] {
            glass.setBackdrop(backdrop)
            glass.layout.shadow = 0
            let out = Renderer.export(glass)!, offset = Scene(glass).offset
            let row = (40..<60).map { pixel(out, $0 + Int(offset.width), 60 + Int(offset.height)) }
            expect(zip(row, row.dropFirst()).allSatisfy { near($0, $1, 40) }, "pixelated stripes don't show through")
            expect(row[0][3] > 60, "and are not just cut out")
        }
        let spot = render([Annotation(kind: .spotlight, points: [a, b], ink: red, size: 2)])
        expect(pixel(spot, 300, 100) == [255, 255, 255, 255] && pixel(spot, 395, 5)[0] < 130, "a spotlight dims the rest")
    }

    static func resizing() {
        let box = CGRect(x: 10, y: 10, width: 100, height: 50), limits = CGRect(x: 0, y: 0, width: 200, height: 100)
        expect(box.resized(handle: 4, to: CGPoint(x: 60, y: 90)) == CGRect(x: 10, y: 10, width: 50, height: 80), "corner")
        expect(box.resized(handle: 4, to: CGPoint(x: 0, y: 0)) == CGRect(x: 0, y: 0, width: 10, height: 10), "past the opposite corner")
        expect(box.resized(handle: 3, to: CGPoint(x: 150, y: 0)) == CGRect(x: 10, y: 10, width: 140, height: 50), "side")
        for handle in 0..<8 {
            for ratio in [1, 16.0 / 9, 9.0 / 16] {
                for to in [CGPoint(x: -50, y: -50), CGPoint(x: 500, y: 20), CGPoint(x: 90, y: 400)] {
                    let new = box.resized(handle: handle, to: to, ratio: ratio, within: limits)
                    expect(limits.insetBy(dx: -0.01, dy: -0.01).contains(new), "a crop of fixed shape stays inside")
                    expect(new.height < 0.01 || abs(new.width / new.height - ratio) < 0.01, "and keeps its shape")
                }
            }
        }
        let line = Annotation(kind: .arrow, points: [.zero, CGPoint(x: 10, y: 0)], ink: Ink(0), size: 4)
        let even = line.resized(handle: 1, to: CGPoint(x: 100, y: 8), even: true, unit: 1)
        expect(abs(even.points[1].y) < 0.01, "shift keeps a line straight")
        var text = Annotation(kind: .text, points: [.zero], ink: Ink(0), size: 20)
        text.text = "Hello"
        let corner = text.handles(unit: 1)[0]
        let grown = text.resized(handle: 0, to: CGPoint(x: corner.x * 2, y: corner.y * 2), even: false, unit: 1)
        expect(abs(grown.size - 40) < 0.5, "a text grows with its corner")
    }

    static func output() {
        var state = EditState(picture: sample())
        state.layout.corners = 40
        let out = Renderer.export(state)!
        expect(pixel(out, 0, 0)[3] == 0, "round corners are see-through")
        let jpeg = Picture.read(ImageOutput.encode(out, as: .jpeg, dpi: 144)!, name: "j")!
        expect(near(pixel(jpeg.image, 399, 0), [255, 255, 255, 255], 12) && jpeg.dpi == 144, "white in a JPEG")
        let png = Picture.read(ImageOutput.encode(out, as: .png, dpi: 144)!, name: "p")!
        expect(png.size == state.picture.size && abs(png.dpi - 144) < 1 && !png.isOpaque, "PNG keeps size, density and transparency")
        expect(Renderer.export(state, scale: 0.5)!.width == 200, "half size")
    }

    @MainActor static func newModel() -> EditorModel {
        let defaults = UserDefaults(suiteName: "cast.image-editor.checks")!
        defaults.removePersistentDomain(forName: "cast.image-editor.checks")
        return EditorModel(defaults: defaults)
    }

    /// Nothing can be dragged, drawn or pushed off to where it doesn't show.
    @MainActor static func boundary() {
        let model = newModel()
        let window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 1000, height: 560), styleMask: [.borderless], backing: .buffered, defer: false)
        window.isReleasedWhenClosed = false
        let view = CanvasView(model: model)
        window.contentView = view
        model.load(sample())
        func p(_ x: CGFloat, _ y: CGFloat) -> CGPoint { CGPoint(x: x, y: y) }
        func drag(_ points: [CGPoint]) {
            for (i, point) in ([points[0]] + points.dropFirst() + [points.last!]).enumerated() {
                let type: NSEvent.EventType = i == 0 ? .leftMouseDown : i == points.count ? .leftMouseUp : .leftMouseDragged
                let event = NSEvent.mouseEvent(with: type, location: view.convert(view.viewPoint(point), to: nil), modifierFlags: [], timestamp: 0,
                                               windowNumber: window.windowNumber, context: nil, eventNumber: 0, clickCount: 1, pressure: 1)!
                if i == 0 { view.mouseDown(with: event) } else if i == points.count { view.mouseUp(with: event) } else { view.mouseDragged(with: event) }
            }
        }
        func inside(_ area: CGRect) -> Bool {
            model.state!.annotations.allSatisfy { area.insetBy(dx: -0.01, dy: -0.01).contains($0.pictureBounds(unit: 1)) }
        }
        func start(_ marks: [Annotation]) {
            model.edit { $0.annotations = marks }
            model.choose(.select)
            model.selectedIDs = Set(marks.map(\.id))
        }
        let picture = model.state!.picture.bounds
        let mask = Annotation(kind: .pixelate, points: [p(100, 60), p(180, 100)], ink: Ink(0), size: 10)
        let box = Annotation(kind: .rectangle, points: [p(220, 60), p(300, 100)], ink: Ink(0xff0000), size: 2, fill: .solid)

        start([mask])
        drag([p(140, 80), p(-100, 80), p(-150, -90)])
        expect(model.selected!.bounds(unit: 1) == CGRect(x: 0, y: 0, width: 80, height: 40), "a pixelated area stops at the corner of the picture, at its full size")
        model.undo()
        expect(model.state!.annotations == [mask], "as one step")
        start([mask])
        drag([p(180, 100), p(700, 500)])
        expect(model.selected!.bounds(unit: 1) == CGRect(x: 100, y: 60, width: 300, height: 140), "resizing stops at the edge")
        start([mask, box])
        drag([p(260, 80), p(700, 80)])
        let pair = model.state!.annotations
        expect(inside(picture) && pair[1].bounds(unit: 1).minX - pair[0].bounds(unit: 1).minX == 120, "a group stops together and keeps its layout")
        var turned = box
        turned.angle = .pi / 2
        start([turned])
        drag([p(260, 80), p(260, -300)])
        expect(inside(picture) && abs(model.selected!.pictureBounds(unit: 1).minY) < 0.01, "a rotated one by what shows of it")

        start([box])
        for _ in 0..<60 { model.nudgeSelection(by: CGSize(width: 10, height: 0)) }
        expect(model.selected!.bounds(unit: 1).maxX == 400, "arrow keys stop too")
        let still = model.state!
        model.nudgeSelection(by: CGSize(width: 10, height: 0))
        expect(model.state == still, "and then change nothing")
        model.duplicateSelected()
        let twins = model.state!.annotations
        expect(inside(picture) && twins.count == 2 && twins[1].points[0].x == twins[0].points[0].x - 16, "a duplicate at the edge goes the other way")
        var lost = mask
        lost.points = mask.points.map { p($0.x - 300, $0.y) }
        start([lost])
        model.nudgeSelection(by: CGSize(width: 1, height: 0))
        expect(inside(picture), "one that was already lost comes back")

        for kind in [Kind.rectangle, .arrow, .pixelate, .pen] {
            start([])
            model.choose(.draw(kind))
            drag([p(-30, 20), p(100, 80), p(500, 90), p(520, 150), p(560, 300)])
            expect(model.state!.annotations.count == 1 && inside(picture), "drawing a \(kind) stays on the picture")
        }
        start([])
        model.choose(.draw(.pen))
        drag([p(-30, 20)])
        expect(model.state!.annotations.isEmpty, "a click beside the picture leaves no dot")
        model.choose(.draw(.number))
        drag([p(-30, 20)])
        expect(model.state!.annotations.count == 1 && inside(picture), "a number lands on the picture")

        model.edit { $0.setBackdrop(.color(Ink(0x3366ff))) }
        let scene = Scene(model.state!)
        let canvas = CGRect(x: -scene.offset.width, y: -scene.offset.height, width: scene.canvas.width, height: scene.canvas.height)
        start([mask])
        drag([p(140, 80), p(-300, 80)])
        expect(model.selected!.bounds(unit: 1).minX == 0, "on a backdrop, a pixelated area still keeps to the picture")
        start([box])
        drag([p(260, 80), p(-300, 80)])
        expect(abs(model.selected!.bounds(unit: 1).minX - canvas.minX) < 0.01 && canvas.minX < 0, "a drawing may lie on the backdrop, not beyond it")
    }

    @MainActor static func arranging() {
        let model = newModel()
        let window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 1000, height: 560), styleMask: [.borderless], backing: .buffered, defer: false)
        window.isReleasedWhenClosed = false
        let view = CanvasView(model: model)
        window.contentView = view
        model.load(sample())
        func p(_ x: CGFloat, _ y: CGFloat) -> CGPoint { CGPoint(x: x, y: y) }
        func event(_ type: NSEvent.EventType, _ spot: CGPoint) -> NSEvent {
            NSEvent.mouseEvent(with: type, location: view.convert(spot, to: nil), modifierFlags: [], timestamp: 0,
                               windowNumber: window.windowNumber, context: nil, eventNumber: 0, clickCount: 1, pressure: 1)!
        }
        func box(_ x: CGFloat, _ y: CGFloat, _ w: CGFloat, _ h: CGFloat, _ kind: Kind = .rectangle) -> Annotation {
            Annotation(kind: kind, points: [p(x, y), p(x + w, y + h)], ink: Ink(0xff0000), size: 2, fill: kind.fill(.solid))
        }
        func same(_ a: CGPoint, _ b: CGPoint) -> Bool { hypot(a.x - b.x, a.y - b.y) < 0.001 }

        // Turning a long box in a corner: inside at every step, not only at the end.
        for kind in [Kind.rectangle, .pixelate] {
            let long = box(300, 170, 100, 30, kind)
            model.edit { $0.annotations = [long] }
            model.selection = long.id
            let handle = view.rotationHandle()!
            view.mouseDown(with: event(.leftMouseDown, handle.knob))
            for degrees in stride(from: CGFloat(5), through: 90, by: 5) {
                view.mouseDragged(with: event(.leftMouseDragged, handle.turned(by: degrees * .pi / 180).knob))
                let shown = model.selected!.pictureBounds(unit: 1)
                expect(CGRect(x: 0, y: 0, width: 400, height: 200).insetBy(dx: -0.01, dy: -0.01).contains(shown), "\(kind) stays inside while it turns, at \(degrees)")
                let grip = view.rotationHandle()!
                expect(same(grip.pivot, view.viewPoint(model.selected!.bounds(unit: 1).center)), "the handle goes with it")
            }
            expect(abs(model.selected!.angle - .pi / 2) < 0.001, "and it turns as far as the mouse")
            view.mouseDragged(with: event(.leftMouseDragged, handle.knob))
            expect(same(model.selected!.points[0], long.points[0]), "turned back, it is where it was")
            view.mouseUp(with: event(.leftMouseUp, handle.knob))
        }

        // Layers.
        let a = box(20, 20, 80, 60), b = box(60, 40, 80, 60), far = box(300, 20, 40, 40), c = box(80, 60, 80, 60)
        func order() -> [UUID] { model.state!.annotations.map(\.id) }
        model.edit { $0.annotations = [a, b, far, c] }
        model.selection = a.id
        expect(!model.canMove(.backward) && !model.canMove(.back) && model.canMove(.forward), "the lowest can only rise")
        model.move(.forward)
        expect(order() == [b.id, a.id, far.id, c.id], "forward")
        model.move(.forward)
        expect(order() == [b.id, far.id, c.id, a.id] && !model.canMove(.forward), "past what it doesn't touch, to the next it does")
        model.move(.backward)
        expect(order() == [b.id, far.id, a.id, c.id], "backward")
        model.move(.back)
        expect(order() == [a.id, b.id, far.id, c.id], "to the back")
        model.selectedIDs = [a.id, far.id]
        model.move(.front)
        expect(order() == [b.id, c.id, a.id, far.id], "a group rises in its own order")
        model.undo()
        expect(order() == [a.id, b.id, far.id, c.id], "as one step")

        // Aligning.
        model.selectedIDs = [a.id, far.id]
        model.align(.bottom)
        expect(model.selectedMarks.allSatisfy { $0.bounds(unit: 1).maxY == 80 } && model.selectedMarks[1].bounds(unit: 1).minX == 300, "aligned at the bottom only")
        model.align(.left)
        expect(model.selectedMarks.allSatisfy { $0.bounds(unit: 1).minX == 20 }, "and left")

        // Mirroring, with an arrow tied between two shapes.
        let arrow = Annotation(kind: .arrow, points: [.zero, .zero], ink: Ink(0), size: 2, bend: p(5, -20),
                               links: [Link(target: a.id, side: 3), Link(target: far.id, side: 7)])
        model.edit { $0.annotations = [a, far, arrow] }
        let original = model.state!
        model.selectedIDs = [a.id, far.id]
        model.flip(vertical: false)
        let mirrored = model.state!.annotations
        expect(mirrored[0].bounds(unit: 1) == CGRect(x: 260, y: 20, width: 80, height: 60) && mirrored[1].bounds(unit: 1).minX == 20, "sides swapped")
        expect(mirrored[2].links == [Link(target: a.id, side: 7), Link(target: far.id, side: 3)] && mirrored[2].bend == p(-5, -20), "the arrow leaves from the other side")
        model.flip(vertical: false)
        expect(zip(model.state!.annotations, original.annotations).allSatisfy { $0.bounds(unit: 1) == $1.bounds(unit: 1) && $0.links == $1.links }, "twice is back")
        model.selection = a.id
        expect(!model.canFlip && !model.canAlign, "one plain box has nothing to mirror or align")

        // Style.
        var styled = box(10, 100, 50, 40)
        (styled.ink, styled.size, styled.fill, styled.dash) = (Ink(0x00ff00), Kind.rectangle.sizes[3], .cross, .dashed)
        let label = Annotation(kind: .text, points: [p(100, 100)], ink: Ink(0), size: 20, text: "Hi")
        let mask = box(200, 100, 40, 40, .pixelate)
        model.edit { $0.annotations = [styled, label, mask, a] }
        model.selection = styled.id
        model.copyStyle()
        model.selectedIDs = [label.id, mask.id, a.id]
        model.pasteStyle()
        let after = model.state!.annotations
        expect(after[3].ink == styled.ink && after[3].size == styled.size && after[3].fill == .cross && after[3].dash == .dashed && after[3].points == a.points, "a shape takes all of the style, not the place")
        expect(after[1].ink == styled.ink && after[1].size == Kind.text.sizes[3] && !after[1].filled && after[1].text == "Hi", "a text takes what it has")
        expect(after[2] == mask, "a pixelated area has no style")

        // The menu.
        model.selection = nil
        func titles(_ x: CGFloat, _ y: CGFloat) -> [String] {
            view.menu(for: event(.rightMouseDown, view.viewPoint(p(x, y))))!.items.filter { !$0.isSeparatorItem }.map(\.title)
        }
        expect(titles(30, 120).contains("Bring to Front") && model.selection == styled.id, "a right click selects what is below it")
        expect(titles(220, 120) == ["Duplicate", "Delete"], "a pixelated area has neither style nor layer")
        expect(titles(104, 110).first == "Edit Text", "a text can be edited")
        model.selectedIDs = [styled.id, a.id]
        expect(titles(30, 120).contains("Align") && model.selectedIDs.count == 2, "inside a selection it is about all of it")
        expect(titles(390, 190).first == "Paste Image" && model.selectedIDs.isEmpty, "beside them it is about the picture")

        // Its keys work from the menu bar.
        let app = ImageEditorApp(model: model), bar = EditorMenu.make()
        for item in bar.items.flatMap({ $0.submenu?.items ?? [] }) where item.action.map(app.responds) == true { item.target = app }
        func press(_ text: String, _ code: UInt16, _ flags: NSEvent.ModifierFlags) -> Bool {
            bar.performKeyEquivalent(with: NSEvent.keyEvent(with: .keyDown, location: .zero, modifierFlags: flags, timestamp: 0, windowNumber: 0, context: nil,
                                                            characters: text, charactersIgnoringModifiers: text, isARepeat: false, keyCode: code)!)
        }
        model.edit { $0.annotations = [a, b, c] }
        model.selection = a.id
        expect(press("]", 30, [.command, .option]) && order() == [b.id, a.id, c.id], "⌥⌘] brings forward")
        expect(press("}", 30, [.command, .shift]) && order() == [b.id, c.id, a.id], "⇧⌘] brings to the front")
        expect(press("{", 33, [.command, .shift]) && order() == [a.id, b.id, c.id], "⇧⌘[ sends to the back")
        let size = model.state!.picture.size
        expect(press("]", 30, .command) && model.state!.picture.size == CGSize(width: size.height, height: size.width), "⌘] still turns the picture")
    }

    @MainActor static func styling() {
        let red = Ink(0xff0000)
        func p(_ x: CGFloat, _ y: CGFloat) -> CGPoint { CGPoint(x: x, y: y) }
        func render(_ items: [Annotation]) -> CGImage { Renderer.export(EditState(picture: sample(), annotations: items))! }
        func box(_ kind: Kind = .rectangle, _ change: (inout Annotation) -> Void = { _ in }) -> Annotation {
            var item = Annotation(kind: kind, points: [p(220, 40), p(380, 160)], ink: red, size: 4)
            change(&item)
            return item
        }

        // Opacity. A box and its outline fade as one, a highlighter fades too, and text and pen.
        let faded = render([box { $0.fill = .solid; $0.opacity = 0.5 }])
        expect(near(pixel(faded, 300, 100), [255, 127, 127, 255]) && near(pixel(faded, 221, 100), [255, 127, 127, 255]), "no darker line where fill and stroke meet")
        for kind in Kind.allCases where kind.hasStyle {
            func ink(_ opacity: CGFloat) -> Int {
                var item = Annotation(kind: kind, points: kind == .text || kind == .number ? [p(260, 90)] : [p(220, 40), p(380, 160)], ink: red, size: kind.sizes[3])
                (item.text, item.opacity) = ("Hi", opacity)
                let out = render([item])
                return stride(from: 204, to: 398, by: 2).reduce(0) { n, x in n + stride(from: 2, to: 198, by: 2).reduce(0) { $0 + 255 - pixel(out, x, $1)[1] } }
            }
            let full = ink(1), half = ink(0.5)
            expect(full > 0 && abs(CGFloat(half) / CGFloat(full) - 0.5) < 0.03, "\(kind) fades by half")
        }

        // Fills: more lines cover more, and none leaves the middle free.
        func cover(_ fill: Fill) -> Int {
            let out = render([box { $0.fill = fill }])
            return (240..<360).reduce(0) { $0 + (pixel(out, $1, 100)[1] < 128 ? 1 : 0) }
        }
        let covers = Fill.allCases.map(cover)
        expect(covers[0] == 0 && covers[1] > 0 && covers[2] > covers[1] && covers[3] == 120 && covers[2] < 120, "no fill, hatch, cross-hatch, solid: \(covers)")

        // Edges.
        for kind in [Kind.rectangle, .diamond] {
            let tip = kind == .rectangle ? p(220, 40) : p(300, 40)
            for sloppiness in Sloppiness.allCases {
                let sharp = render([box(kind) { $0.sloppiness = sloppiness }]), round = render([box(kind) { $0.sloppiness = sloppiness; $0.round = true }])
                func hit(_ out: CGImage) -> Bool { (-2...2).contains { dx in (-2...2).contains { pixel(out, Int(tip.x) + dx, Int(tip.y) + $0)[1] < 128 } } }
                expect(hit(sharp), "\(kind) \(sloppiness): a sharp corner is there")
                if kind == .rectangle { expect(!hit(round), "\(kind) \(sloppiness): a round one is cut") }
            }
        }
        let tied = box(.diamond) { $0.round = true }
        let touch = tied.anchor(1, unit: 1)
        expect(tied.path(unit: 1).copy(strokingWithWidth: 5, lineCap: .round, lineJoin: .round, miterLimit: 1).contains(touch), "a line meets the round tip of a diamond")

        // Sloppiness: the wilder, the farther from the exact line.
        let straight = Annotation(kind: .line, points: [p(0, 0), p(160, 0)], ink: red, size: 2)
        let reach = [CGFloat(1), Sloppiness.wild.gain].map { gain -> CGFloat in
            (0..<40).reduce(0) { sum, i in
                var sketch = Sketch(seed: UUID(uuid: (UInt8(i), 7, 3, 1, 9, 4, 2, 8, 0, 0, 0, 0, 0, 0, 0, 0)), twice: true, gain: gain)
                sketch.line(straight.points[0], straight.points[1])
                return sum + sketch.path.boundingBoxOfPath.height
            }
        }
        expect(reach[1] > reach[0] * 1.6, "a wild line strays farther")

        // The controls reach every selected drawing that has the property, in one step.
        let model = newModel()
        model.load(sample())
        let shape = box(), other = box(.ellipse), label = Annotation(kind: .text, points: [p(230, 60)], ink: red, size: 26, text: "Hi"), mask = box(.pixelate)
        model.edit { $0.annotations = [shape, other, label, mask] }
        let start = model.state
        model.selectedIDs = [shape.id, other.id, label.id, mask.id]
        model.setFill(.hatch)
        expect(model.state!.annotations.map(\.fill) == [.hatch, .hatch, .none, .none], "a text has no hatching")
        model.undo()
        expect(model.state == start, "one step back")
        model.selectedIDs = [shape.id, other.id, label.id, mask.id]
        model.setRound(true); model.setSloppiness(.wild); model.setDash(.dotted); model.setInk(Ink(0x0000ff)); model.setLevel(4)
        let now = model.state!.annotations
        expect(now.map(\.round) == [true, false, false, false] && now.map(\.sloppiness) == [.wild, .wild, .wild, .exact], "only where it applies")
        expect(now.map(\.dash) == [.dotted, .dotted, .solid, .solid] && now[2].size == Kind.text.sizes[4] && now[0].size == Kind.rectangle.sizes[4], "each kind in its own size")
        expect(now[3] == mask, "a pixelated area has no style")
        model.selectedIDs = [shape.id]
        model.setInk(red)
        model.selectedIDs = [shape.id, other.id]
        expect(model.shownInk == nil && model.shownLevel == 4, "what differs shows no choice")
        // The fullest bar fits between the file name and the zoom in the smallest window.
        let bar = NSHostingView(rootView: StyleControls(model: model, shortcuts: model.shortcuts, kinds: [.rectangle, .ellipse], compact: true)).fittingSize.width
        expect(bar <= 1040 - 40 - StyleBar.side * 2, "the narrow bar fits: \(bar)")
        // A menu tells what it was opened for.
        var chosen = ""
        let holder = MenuAnchor.Holder()
        let menu = holder.menu([MenuEntry(title: "A", image: Art.image(Art.hatch), on: true) { chosen = "A" }, MenuEntry(title: "B", image: Art.image(symbol: "square.fill")) { chosen = "B" },
                                MenuEntry(title: "C", image: nil, enabled: false) { chosen = "C" }])
        menu.performActionForItem(at: 1)
        expect(chosen == "B" && menu.items.map(\.state) == [.on, .off, .off] && menu.items[1].image != nil && !menu.items[2].isEnabled, "the menu chooses")
        // One drag of the slider is one step.
        let before = model.state
        model.begin()
        for value in [0.8, 0.6, 0.4] { model.setOpacity(value) }
        model.end()
        expect(model.state!.annotations.map(\.opacity) == [0.4, 0.4, 1, 1], "the slider fades the selection")
        model.undo()
        expect(model.state == before, "and undoes at once")
        // The next drawing takes it all over.
        model.setFill(.cross)
        let next = model.make(.rectangle, at: p(0, 0)), words = model.make(.text, at: p(0, 0)), dot = model.make(.pixelate, at: p(0, 0))
        expect(next.fill == .cross && next.round && next.sloppiness == .wild && next.dash == .dotted && next.opacity == 0.4, "drawn like the last")
        expect(!words.filled && dot.opacity == 1 && !dot.round, "with what it has")
    }

    @MainActor static func grouping() {
        let model = newModel()
        let window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 1000, height: 560), styleMask: [.borderless], backing: .buffered, defer: false)
        window.isReleasedWhenClosed = false
        let view = CanvasView(model: model)
        window.contentView = view
        model.load(sample())
        func p(_ x: CGFloat, _ y: CGFloat) -> CGPoint { CGPoint(x: x, y: y) }
        func drag(_ points: [CGPoint], clicks: Int = 1, _ flags: NSEvent.ModifierFlags = []) {
            func event(_ type: NSEvent.EventType, _ point: CGPoint) -> NSEvent {
                NSEvent.mouseEvent(with: type, location: view.convert(view.viewPoint(point), to: nil), modifierFlags: flags, timestamp: 0,
                                   windowNumber: window.windowNumber, context: nil, eventNumber: 0, clickCount: clicks, pressure: 1)!
            }
            view.mouseDown(with: event(.leftMouseDown, points[0]))
            for point in points.dropFirst() { view.mouseDragged(with: event(.leftMouseDragged, point)) }
            view.mouseUp(with: event(.leftMouseUp, points.last!))
        }
        func box(_ x: CGFloat, _ y: CGFloat) -> Annotation {
            Annotation(kind: .rectangle, points: [p(x, y), p(x + 40, y + 30)], ink: Ink(0xff0000), size: 2, fill: .solid)
        }
        func now(_ mark: Annotation) -> Annotation { model.state!.annotations.first { $0.id == mark.id }! }
        func at(_ mark: Annotation, _ x: CGFloat, _ y: CGFloat) -> Bool {
            let corner = now(mark).points[0]
            if hypot(corner.x - x, corner.y - y) > 0.001 { print("at", corner) }
            return hypot(corner.x - x, corner.y - y) < 0.001
        }
        func order() -> [UUID] { model.state!.annotations.map(\.id) }
        let a = box(20, 20), b = box(100, 20), c = box(180, 20), d = box(300, 120)
        let arrow = Annotation(kind: .arrow, points: [.zero, .zero], ink: Ink(0), size: 2, links: [Link(target: a.id, side: 3), Link(target: b.id, side: 7)])
        model.edit { $0.annotations = [a, d, b, c, arrow] }
        let start = model.state!

        model.selection = a.id
        expect(!model.canGroup && !model.canUngroup, "one drawing is no group")
        model.selectedIDs = [a.id, b.id]
        model.groupSelected()
        expect(model.selectedIDs == [a.id, b.id, arrow.id] && now(d).groups.isEmpty, "the arrow between two shapes joins them")
        expect(order() == [d.id, c.id, a.id, b.id, arrow.id], "a group lies together, where its highest was")
        model.selection = nil
        drag([p(40, 35), p(40, 35)])
        expect(model.selectedIDs == [a.id, b.id, arrow.id] && model.canUngroup && !model.canGroup, "a click takes the whole group")
        drag([p(120, 35), p(120, 75)])
        expect(at(a, 20, 60) && at(b, 100, 60), "dragging one moves all")
        model.undo()
        drag([p(390, 190), p(10, 10)])
        expect(model.selectedIDs.count == 5, "a marquee around everything")
        drag([p(160, 5), p(80, 60)])
        expect(model.selectedIDs.isEmpty, "a marquee around a part takes no part of a group")

        // Inside.
        drag([p(40, 35), p(40, 35)])
        drag([p(40, 35), p(40, 35)], clicks: 2)
        expect(model.entered != nil && model.selectedIDs == [a.id], "a double click opens it")
        drag([p(120, 35), p(120, 55)])
        expect(at(b, 100, 40) && at(a, 20, 20) && model.selectedIDs == [b.id], "there one moves alone")
        model.undo()
        model.duplicateSelected()
        expect(now(b).groups == model.selectedMarks[0].groups && order().last == model.selectedMarks[0].id, "a copy stays in the opened group")
        model.undo()
        model.selection = b.id
        model.entered = now(b).groups[0]
        model.leaveGroup()
        expect(model.entered == nil && model.selectedIDs == [a.id, b.id, arrow.id], "Esc returns to all of it")
        _ = model.enter(now(a))
        drag([p(200, 35), p(200, 35)])
        expect(model.entered == nil && model.selectedIDs == [c.id], "a click outside closes it")

        // Groups in groups.
        model.selectedIDs = [a.id, b.id, arrow.id, c.id]
        expect(model.selectedUnits.count == 2, "a group counts as one")
        model.groupSelected()
        expect(now(a).groups.count == 2 && now(c).groups.count == 1 && now(a).groups.last == now(c).groups[0], "nested")
        model.selection = nil
        drag([p(40, 35), p(40, 35)], clicks: 2)
        expect(model.selectedIDs == [a.id, b.id, arrow.id] && model.canUngroup, "one level at a time")
        drag([p(40, 35), p(40, 35)], clicks: 2)
        expect(model.selectedIDs == [a.id], "then the next")
        model.leaveGroup()
        expect(model.selectedIDs == [a.id, b.id, arrow.id] && model.entered == now(c).groups[0], "and back by one")

        // Layers keep groups together.
        model.leaveGroup()
        model.selection = d.id
        model.edit { state in state.annotations[state.annotations.firstIndex { $0.id == d.id }!].points = [p(10, 10), p(60, 60)] }
        model.move(.forward)
        expect(order().last == d.id, "over all of a group, not into it")
        model.select(a.id)
        _ = model.enter(now(c))
        model.move(.back)
        expect(order() == [c.id, a.id, b.id, arrow.id, d.id], "inside, only among its members")

        // Copies, aligning, taking apart.
        model.leaveGroup()
        model.duplicateSelected()
        let copy = model.selectedMarks
        expect(copy.count == 4 && Set(copy.flatMap(\.groups)).isDisjoint(with: now(a).groups + now(c).groups), "a copied group is another group")
        expect(model.selectedUnits.count == 1 && copy.filter(\.isConnector).allSatisfy { mark in mark.links.allSatisfy { link in copy.contains { $0.id == link?.target } } }, "with its own arrow")
        model.undo()
        model.selectedIDs = Set(order())
        expect(model.canAlign, "a group and a shape can be aligned")
        model.align(.bottom)
        expect(now(b).points[0].y == now(c).points[0].y && now(b).points[1].y == now(d).points[1].y, "and the group moves as one")
        model.undo()
        model.select(a.id)
        model.ungroupSelected()
        expect(now(c).groups.isEmpty && now(a).groups.count == 1, "only the outer group is taken apart")
        model.ungroupSelected()
        expect(now(a).groups.isEmpty && !model.canUngroup, "then the inner one")
        while model.canUndo && model.state != start { model.undo() }
        expect(model.state == start, "every step can be undone")

        model.selectedIDs = [a.id, b.id]
        model.groupSelected()
        model.choose(.erase)
        drag([p(21, 35), p(22, 35)])
        expect(order() == [d.id, c.id], "the eraser takes a group")
        model.undo()
        model.choose(.select)
        model.select(a.id)
        model.deleteSelected()
        expect(order() == [d.id, c.id], "so does Delete")
        model.undo()

        let app = ImageEditorApp(model: model), bar = EditorMenu.make()
        for item in bar.items.flatMap({ $0.submenu?.items ?? [] }) where item.action.map(app.responds) == true { item.target = app }
        func press(_ text: String, _ flags: NSEvent.ModifierFlags) -> Bool {
            bar.performKeyEquivalent(with: NSEvent.keyEvent(with: .keyDown, location: .zero, modifierFlags: flags, timestamp: 0, windowNumber: 0, context: nil,
                                                            characters: text, charactersIgnoringModifiers: text, isARepeat: false, keyCode: 5)!)
        }
        model.selectedIDs = [c.id, d.id]
        expect(press("g", .command) && now(c).groups.count == 1 && now(c).groups == now(d).groups, "⌘G groups")
        expect(press("G", [.command, .shift]) && now(c).groups.isEmpty, "⇧⌘G takes apart")
    }

    @MainActor static func rotation() {
        let model = newModel()
        let window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 1000, height: 560), styleMask: [.borderless], backing: .buffered, defer: false)
        window.isReleasedWhenClosed = false
        let view = CanvasView(model: model)
        window.contentView = view
        let picture = sample()
        model.load(picture)
        func p(_ x: CGFloat, _ y: CGFloat) -> CGPoint { CGPoint(x: x, y: y) }
        func close(_ a: CGPoint, _ b: CGPoint) -> Bool { hypot(a.x - b.x, a.y - b.y) < 0.001 }
        func mouse(_ type: NSEvent.EventType, _ point: CGPoint, _ flags: NSEvent.ModifierFlags) {
            let event = NSEvent.mouseEvent(with: type, location: view.convert(point, to: nil), modifierFlags: flags, timestamp: 0,
                                           windowNumber: window.windowNumber, context: nil, eventNumber: 0, clickCount: 1, pressure: 1)!
            switch type {
            case .leftMouseDown: view.mouseDown(with: event)
            case .leftMouseDragged: view.mouseDragged(with: event)
            default: view.mouseUp(with: event)
            }
        }
        func turn(_ degrees: CGFloat, flags: NSEvent.ModifierFlags = []) {
            let handle = view.rotationHandle()!
            expect(view.hover(at: handle.knob) == .grab, "rotation grip is draggable")
            mouse(.leftMouseDown, handle.knob, flags)
            mouse(.leftMouseDragged, handle.turned(by: 0.25).knob, flags)
            let spot = handle.turned(by: degrees * .pi / 180).knob
            mouse(.leftMouseDragged, spot, flags)
            mouse(.leftMouseUp, spot, flags)
            expect(!model.isDragging, "rotation closes its history step")
        }
        let box = Annotation(kind: .rectangle, points: [p(230, 80), p(330, 120)], ink: Ink(0xff0000), size: 2, fill: .solid)
        let target = Annotation(kind: .ellipse, points: [p(30, 70), p(110, 130)], ink: Ink(0x0000ff), size: 4)
        let arrow = Annotation(kind: .arrow, points: [.zero, .zero], ink: Ink(0x222222), size: 2,
                               links: [Link(target: target.id, side: 3), Link(target: box.id, side: 7)])
        model.edit { $0.annotations = [box, target, arrow] }
        let original = model.state!
        model.selection = box.id
        turn(87, flags: .shift)
        let turned = model.selected!, state = model.state!
        expect(abs(turned.angle - .pi / 2) < 0.00001 && state.picture === picture && state.annotations[1] == target, "Shift snaps a single drawing, not the picture")
        expect(close(turned.bounds(unit: 1).center, p(280, 100)), "center remains fixed")
        expect(close(state.annotations[2].points[1], p(280, 49)) && state.annotations[2].links == arrow.links, "linked ends follow rotated sides")
        expect(state.link(near: p(295, 50), reach: 4)?.target == box.id, "a rotated edge accepts new links")
        expect(model.hit(p(280, 140), slop: 1)?.id == box.id && model.hit(p(320, 100), slop: 1) == nil, "hit test follows the rotated drawing")
        expect(state.enclosed(by: CGRect(x: 255, y: 45, width: 50, height: 110)) == [box.id], "marquee uses the rotated extent")
        let exported = Renderer.export(state)!
        expect(near(pixel(exported, 280, 140), [255, 0, 0, 255]) && pixel(exported, 320, 100) == pixel(picture.image, 320, 100), "export follows rotation")
        let handles = turned.handles(unit: 1)
        let larger = turned.resized(handle: 4, to: p(240, 170), even: false, unit: 1)
        expect(close(larger.handles(unit: 1)[0], handles[0]) && close(larger.handles(unit: 1)[4], p(240, 170)), "rotated resize keeps the opposite corner fixed")
        model.undo()
        expect(model.state == original, "all rotation samples undo together")
        model.redo()
        expect(model.state == state, "redo restores angle and links")
        model.undo()
        model.selection = arrow.id
        expect(view.rotationHandle() == nil, "a connected arrow has no rotation grip")
        model.selectedIDs = [target.id, box.id]
        turn(33)
        let group = model.state!.annotations
        expect(abs(group[0].angle - 33 * .pi / 180) < 0.0001 && group[1].angle == group[0].angle, "a group rotates freely")
        expect(group[2].links == arrow.links && group[2].points == [group[1].anchor(3, unit: 1), group[0].anchor(7, unit: 1)], "internal connections survive group rotation")
        model.undo()
        expect(model.state == original, "group rotation is one undo")
        var line = original.annotations[2]
        line.links[1] = nil
        for kind in [Kind.arrow, .line] {
            line.kind = kind
            model.edit { $0.annotations[2] = line }
            model.selection = line.id
            expect(view.rotationHandle() == nil, "a loose \(kind) turns by its ends, without a grip")
        }

        // Close to a straight angle it snaps there, also from a crooked start.
        for (start, turned, flags, result) in [(0, 87, [], 90), (0, 93.5, [], 90), (0, 48, [], 45), (0, -3, [], 0), (0, 84, [], 84), (0, 87, .command, 87),
                                               (0, 52, .shift, 45), (20, 68, [], 90), (20, -18, [], 0)] as [(CGFloat, CGFloat, NSEvent.ModifierFlags, CGFloat)] {
            var tilted = box
            tilted.angle = start * .pi / 180
            model.edit { $0.annotations = [tilted] }
            model.selection = tilted.id
            turn(turned, flags: flags)
            expect(abs(model.selected!.angle * 180 / .pi - result) < 0.01, "from \(start)° by \(turned)° to \(result)°")
        }

        var full = box
        full.points = [.zero, p(400, 200)]
        model.edit { $0.annotations = [full] }
        model.selection = full.id
        expect(view.bounds.insetBy(dx: 10, dy: 10).contains(view.rotationHandle()!.knob), "the handle fits even when the selection fills the canvas")
        let pen = Annotation(kind: .pen, points: [p(240, 100), p(280, 100), p(320, 100)], ink: Ink(0xff0000), size: 5)
        model.edit { $0.annotations = [pen] }
        model.selection = pen.id
        turn(90)
        expect(model.selected!.points == pen.points && model.hit(p(280, 130), slop: 2)?.id == pen.id, "pen keeps its samples and rotates its hit area")
        var label = Annotation(kind: .text, points: [p(100, 60)], ink: Ink(0x000000), size: 20, text: "Review")
        label.angle = .pi / 6
        model.edit { $0.annotations = [label] }
        model.selection = label.id
        view.startTyping(label)
        expect(abs(view.field!.frameCenterRotation - 30) < 0.001, "text editing uses the same angle as rendering")
        view.commitTyping()
        expect(model.selected?.angle == label.angle, "text keeps its rotation on commit")
        for kind in [Kind.spotlight, .pixelate] {
            var mask = box
            mask.kind = kind
            mask.points = [p(50, 80), p(150, 120)]
            mask.angle = .pi / 2
            model.edit { $0.annotations = [mask] }
            let output = Renderer.export(model.state!)!
            let on = p(102, 140), off = p(142, 100)
            func changed(_ point: CGPoint) -> Bool { pixel(output, Int(point.x), Int(point.y)) != pixel(picture.image, Int(point.x), Int(point.y)) }
            expect(changed(on) == (kind == .pixelate) && changed(off) == (kind == .spotlight), "rotated mask matches its handles")
        }
    }

    @MainActor static func editorControls() {
        let model = newModel()
        let keys = model.shortcuts
        let app = ImageEditorApp(model: model)
        let window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 1040, height: 620), styleMask: [.borderless], backing: .buffered, defer: false)
        window.isReleasedWhenClosed = false
        func press(_ string: String, _ code: UInt16, _ flags: NSEvent.ModifierFlags = [], repeatKey: Bool = false) -> Bool {
            let event = NSEvent.keyEvent(with: .keyDown, location: .zero, modifierFlags: flags, timestamp: 0,
                                         windowNumber: window.windowNumber, context: nil, characters: string,
                                         charactersIgnoringModifiers: string, isARepeat: repeatKey, keyCode: code)!
            return app.handle(event, in: window)
        }
        expect(press("?", 44, .shift) && keys.presented, "shortcut reference opens before a picture is loaded")
        keys.presented = false
        model.load(sample(240, 340))
        expect(press("r", 15) && model.tool == .draw(.rectangle), "tool shortcut")
        let rectangle = keys.match("R")!
        keys.record(rectangle)
        keys.assign("c")
        expect(keys.error != nil && keys.match("c")?.tool == .crop, "a duplicate cannot steal another tool's shortcut")
        keys.assign(" ")
        expect(keys.error != nil && keys.recording != nil, "invalid key leaves recording active")
        keys.assign("j")
        expect(keys.recording == nil && keys.key(rectangle) == "J" && keys.match("r") == nil, "new key replaces the old one")
        let loaded = ToolShortcuts(defaults: UserDefaults(suiteName: "cast.image-editor.checks")!)
        expect(loaded.match("j")?.tool == .draw(.rectangle), "shortcut persists")
        model.choose(.select)
        expect(!press("j", 38, .command) && !press("r", 15) && model.tool == .select, "command modifiers and old keys are left alone")
        expect(press("j", 38) && model.tool == .draw(.rectangle), "remapped tool receives the new key")
        keys.record(.lock)
        keys.assign("1")
        expect(!press("q", 12) && press("1", 18) && model.toolLocked, "tool lock can be remapped too")
        expect(press("1", 18, repeatKey: true) && model.toolLocked, "a held key cannot repeatedly toggle the lock")
        keys.reset()
        expect(keys.match("r")?.id == rectangle.id && keys.match("q")?.id == ToolShortcut.lock.id, "restore defaults")

        // Style keys go through the choices of what is selected, backward with Shift.
        let shape = model.make(.rectangle, at: CGPoint(x: 20, y: 20)), words = model.make(.text, at: CGPoint(x: 90, y: 90))
        model.edit { $0.annotations = [shape, words] }
        model.choose(.select)
        expect(!press("3", 20), "without a selection a size key does nothing")
        model.selection = shape.id
        var fills: [Fill] = []
        for _ in 0..<4 { expect(press("f", 3), "F is taken"); fills.append(model.selected!.fill) }
        expect(fills == [.hatch, .cross, .solid, .none], "F goes round the fills")
        expect(press("F", 3, .shift) && model.selected!.fill == .solid, "and back")
        expect(press("b", 11) && model.selected!.dash == .dashed && press("w", 13) && model.selected!.sloppiness == .wild, "line and sloppiness")
        expect(press("u", 32) && model.selected!.round != shape.round && press("5", 23) && model.selected!.size == Kind.rectangle.sizes[4], "edges and size")
        model.setOpacity(0.6)
        expect(press("o", 31) && model.selected!.opacity == 0.5 && press("O", 31, .shift) && model.selected!.opacity == 0.75, "opacity by quarters")
        model.setInk(Ink.presets.last!)
        expect(press("k", 40) && model.selected!.ink == Ink.presets[0] && press("K", 40, .shift) && model.selected!.ink == Ink.presets.last!, "colors go round")
        model.selection = words.id
        let hand = model.selected!.sketch
        expect(press("w", 13) && model.selected!.sketch != hand && press("b", 11) && model.selected!.dash == .solid, "a text changes its font and has no line")
        // A tool that already had the key keeps it.
        let store = UserDefaults(suiteName: "cast.image-editor.checks")!
        store.set(["R": "F", "Q": "2"], forKey: "toolShortcuts")
        let old = ToolShortcuts(defaults: store)
        expect(old.match("f")?.tool == .draw(.rectangle) && old.key(.fill) == nil && old.key(.line) == "B" && old.key(level: 1) == nil && old.key(level: 0) == "1", "saved keys survive new ones")
        store.removeObject(forKey: "toolShortcuts")
        model.choose(.select)
        model.edit { $0.annotations = [] }

        let host = NSHostingView(rootView: EditorView(model: model, actions: EditorActions()))
        window.contentView = host
        func canvas(_ view: NSView) -> CanvasView? {
            if let view = view as? CanvasView { return view }
            for child in view.subviews { if let found = canvas(child) { return found } }
            return nil
        }
        func layout() {
            RunLoop.main.run(until: Date().addingTimeInterval(0.03))
            host.layoutSubtreeIfNeeded()
        }
        model.choose(.select)
        layout()
        let view = canvas(host)!
        let frame = view.convert(view.bounds, to: nil)
        let origin = view.viewPoint(.zero)
        let item = model.make(.rectangle, at: CGPoint(x: 40, y: 40))
        model.edit { $0.annotations = [item] }
        for tool in [Tool.draw(.rectangle), .draw(.pixelate), .erase, .crop, .select] {
            model.choose(tool)
            layout()
            expect(view.convert(view.bounds, to: nil) == frame && view.viewPoint(.zero) == origin, "changing tools keeps the image fixed")
        }
        model.selection = item.id
        layout()
        expect(view.convert(view.bounds, to: nil) == frame, "selection actions do not resize the canvas")
        model.duplicateSelected()
        model.toggleSelection(item.id)
        layout()
        expect(view.convert(view.bounds, to: nil) == frame, "group actions do not resize the canvas")
        view.startTyping(model.make(.text, at: CGPoint(x: 80, y: 80)))
        expect(!press("r", 15) && !press("?", 44, .shift) && !keys.presented, "typing a letter or question mark cannot trigger shortcuts")
        view.commitTyping()

        let bounds = CGRect(x: 0, y: 0, width: 1040, height: 620), size = CGSize(width: 178, height: 30)
        for target in [CGRect(x: 12, y: 12, width: 30, height: 30), CGRect(x: 998, y: 580, width: 30, height: 30)] {
            let tip = CGRect(origin: TipLayout.origin(target: target, size: size, in: bounds), size: size)
            expect(bounds.contains(tip) && !target.intersects(tip), "tooltip stays visible without covering its button")
        }
    }

    @MainActor static func history() {
        let model = newModel()
        weak var original: Picture?
        do {
            let history = newModel()
            history.load(sample(16, 16))
            original = history.state?.picture
            for _ in 0..<100 { history.load(sample(16, 16)) }
            expect(original != nil, "retained while reachable through undo")
            history.load(sample(16, 16))
            expect(original == nil, "discarding an old history entry releases the saved bitmap too")
            weak var discarded: Picture?
            discarded = history.state?.picture
            history.undo()
            history.edit { $0.layout.padding = 1 }
            expect(discarded == nil && !history.canRedo, "a new edit releases the abandoned redo branch")
        }
        expect(Picture.context(size: CGSize(width: CGFloat.infinity, height: 1)) == nil, "non-finite dimensions cannot trap")
        expect(Picture.context(size: CGSize(width: 30000, height: 30000)) == nil, "oversize frame is rejected before allocating")
        model.load(sample())
        expect(!model.hasUnkeptWork && !model.canUndo, "opening is not work")
        model.edit { $0.setBackdrop(.gradient(2)) }
        model.edit { $0.setBackdrop(.gradient(2)) }
        expect(model.hasUnkeptWork, "a frame is work")
        model.undo()
        expect(!model.canUndo && model.canRedo && model.state?.layout.backdrop == Backdrop.none, "no step for no change")
        model.redo()
        let first = model.state!.picture
        model.load(sample(100, 100))
        expect(model.hasUnkeptWork && model.state?.layout.backdrop == .gradient(2), "the frame carries over, the lost work is remembered")
        model.markKept(model.state!)
        expect(model.hasUnkeptWork && !model.hasUnkeptChanges, "copying the second picture does not save the first")
        model.undo()
        expect(model.state?.picture === first, "undo returns to the picture before")
        model.markKept(model.state!)
        expect(!model.hasUnkeptWork, "copied or saved")
        let saved = model.state!
        model.edit { $0.layout.padding = 10 }
        model.markKept(saved)
        expect(model.hasUnkeptWork, "a change made while saving is not saved")
        model.undo()
        model.turn(.right)
        model.markKept(model.state!)
        expect(!model.hasUnkeptWork, "a turned picture is still the same one")
    }

    @MainActor static func mouse() {
        let model = newModel()
        let window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 1000, height: 560), styleMask: [.borderless], backing: .buffered, defer: false)
        window.isReleasedWhenClosed = false
        let view = CanvasView(model: model)
        window.contentView = view
        model.load(sample())
        func send(_ type: NSEvent.EventType, _ p: CGPoint, clicks: Int = 1, flags: NSEvent.ModifierFlags = []) {
            let event = NSEvent.mouseEvent(with: type, location: view.convert(view.viewPoint(p), to: nil), modifierFlags: flags, timestamp: 0,
                                           windowNumber: window.windowNumber, context: nil, eventNumber: 0, clickCount: clicks, pressure: 1)!
            switch type {
            case .leftMouseDown: view.mouseDown(with: event)
            case .leftMouseDragged: view.mouseDragged(with: event)
            default: view.mouseUp(with: event)
            }
        }
        func dragMouse(_ points: [CGPoint], flags: NSEvent.ModifierFlags = []) {
            send(.leftMouseDown, points[0], flags: flags)
            for p in points.dropFirst() { send(.leftMouseDragged, p, flags: flags) }
            send(.leftMouseUp, points.last!, flags: flags)
        }
        func at(_ x: CGFloat, _ y: CGFloat) -> CGPoint { CGPoint(x: x, y: y) }
        var items: [Annotation] { model.state!.annotations }

        let normal = view.viewport!.scale
        window.setContentSize(NSSize(width: 1600, height: 900))
        view.layoutSubtreeIfNeeded()
        expect(view.viewport!.scale > normal * 1.5, "the picture grows with the window")
        expect(view.bounds.contains(view.viewRect(CGRect(x: 0, y: 0, width: 400, height: 200))), "and stays inside")
        window.setContentSize(NSSize(width: 1000, height: 560))
        view.layoutSubtreeIfNeeded()

        model.choose(.draw(.rectangle))
        dragMouse([at(50, 50), at(80, 70), at(150, 120)])
        expect(items.count == 1 && model.selection == items[0].id, "a drag draws one shape and selects it")
        expect(abs(items[0].bounds(unit: 1).width - 100) < 0.01, "exactly under the mouse")
        expect(model.tool == .select, "an unlocked shape tool returns to Select")
        dragMouse([at(300, 50), at(301, 51)])
        expect(items.count == 1, "a slip draws nothing")
        model.undo()
        expect(items.isEmpty && !model.canUndo, "a shape is one step, a slip none")
        model.redo()
        model.choose(.select)
        dragMouse([at(100, 85), at(110, 95)])
        expect(abs(items[0].bounds(unit: 1).minX - 60) < 0.01, "moves from inside")
        dragMouse([at(160, 130), at(200, 150)])
        expect(abs(items[0].bounds(unit: 1).maxX - 200) < 0.01 && abs(items[0].bounds(unit: 1).minX - 60) < 0.01, "a corner resizes")
        send(.leftMouseDown, at(390, 190)); send(.leftMouseUp, at(390, 190))
        expect(model.selection == nil, "empty space deselects")
        model.choose(.draw(.pen))
        dragMouse((0...20).map { at(210 + CGFloat($0) * 5, 60 + CGFloat($0 % 5) * 4) })
        expect(items.count == 2 && items[1].points.count > 10 && model.selection == nil, "freehand")
        send(.leftMouseDown, items[1].points[0]); send(.leftMouseUp, items[1].points[0])
        expect(items.count == 2 && model.selection == items[1].id, "a click with the pen selects a stroke instead of dotting it")
        model.deleteSelected()
        expect(items.count == 1, "and it can be deleted")
        model.undo()
        send(.leftMouseDown, at(390, 10)); send(.leftMouseUp, at(390, 10))
        expect(items.count == 3 && model.selection == nil, "on an empty spot it leaves a dot")
        model.undo()
        model.choose(.erase)
        // One fast swipe across both, with nothing in between.
        send(.leftMouseDown, at(20, 100))
        send(.leftMouseDragged, at(390, 62))
        if !NSWorkspace.shared.accessibilityDisplayShouldReduceMotion {
            let trail = view.eraserTrail!
            expect(trail.hitTest(.zero) == nil, "the shadow never catches a mouse event")
            let center = view.viewPoint(at(205, 81))
            let stroke = trail.layer!.sublayers!.last!
            expect(hypot(stroke.position.x - center.x, stroke.position.y - center.y) < 0.01, "shadow follows the swipe in view coordinates")
            expect(stroke.opacity == 0 && stroke.animation(forKey: "fade") != nil, "the trail fades without another mouse event")
        }
        send(.leftMouseUp, at(390, 62))
        expect(items.isEmpty, "the eraser removes what it crosses")
        let erased = Renderer.export(model.state!)!
        expect(pixel(erased, 390, 62) == pixel(model.state!.picture.image, 390, 62), "the cursor shadow is absent from exports")
        model.undo()
        expect(items.count == 2, "in one step")
        dragMouse([at(20, 190), at(30, 190)])
        expect(items.count == 2 && !model.isDragging, "and nothing else")
        if let trail = view.eraserTrail {
            for n in 1...500 { trail.follow(to: CGPoint(x: n % 100 * 7, y: 5)) }
            expect(trail.layer!.sublayers!.count <= 24, "a long swipe reuses a bounded number of shadow layers")
        }
        model.eraseAll()
        expect(items.isEmpty, "erase all")
        model.undo()
        model.choose(.draw(.number))
        view.refresh()
        expect(view.eraserTrail == nil, "switching tools clears any remaining shadow")
        for x in [220, 260, 300] { send(.leftMouseDown, at(CGFloat(x), 150)); send(.leftMouseUp, at(CGFloat(x), 150)) }
        expect(items.suffix(3).map(\.number) == [1, 2, 3], "numbers count up")
        model.deleteSelected()
        expect(items.count == 4, "delete")

        model.choose(.draw(.text))
        send(.leftMouseDown, at(230, 100)); send(.leftMouseUp, at(230, 100))
        expect(view.field != nil, "a click starts a text")
        view.field!.insertText("Xin chào", replacementRange: NSRange(location: NSNotFound, length: 0))
        model.setInk(Ink(0x007aff))
        model.choose(.select)
        expect(view.field == nil && items.last?.text == "Xin chào" && model.canUndo, "choosing a tool keeps the text")
        view.refresh()
        // With the text tool still on: a drag moves the text, a click edits it, a click elsewhere only finishes.
        model.choose(.draw(.text))
        let count = items.count, start = items.last!.points[0], middle = items.last!.bounds(unit: 1).center
        dragMouse([middle, at(middle.x + 10, middle.y + 5), at(middle.x + 40, middle.y + 20)])
        expect(view.field == nil && abs(items.last!.points[0].x - start.x - 40) < 0.01 && abs(items.last!.points[0].y - start.y - 20) < 0.01,
               "a text moves with the text tool")
        model.undo()
        expect(items.last!.points[0] == start, "in one step")
        send(.leftMouseDown, middle); send(.leftMouseUp, middle)
        expect(view.field?.string == "Xin chào", "a click edits it")
        for side in [boxHandles[1], boxHandles[3], boxHandles[5], boxHandles[7]] {
            if view.field == nil { send(.leftMouseDown, middle); send(.leftMouseUp, middle) }
            let grip = view.picturePoint(view.field!.frame.insetBy(dx: -7, dy: -7).at(side))
            dragMouse([grip, at(grip.x + 30, grip.y)])
            expect(view.field == nil && abs(items.last!.points[0].x - start.x - 30) < 0.01, "every side of its frame moves it while typing")
            model.undo()
        }
        send(.leftMouseDown, middle); send(.leftMouseUp, middle)
        send(.leftMouseDown, at(20, 190)); send(.leftMouseUp, at(20, 190))
        expect(view.field == nil && items.count == count && model.selection == items.last!.id, "a click elsewhere finishes, without a second text")
        send(.leftMouseDown, at(20, 190)); send(.leftMouseUp, at(20, 190))
        expect(view.field != nil, "the next one starts a new text")
        view.commitTyping()
        model.choose(.select)
        let label = items.last!
        send(.leftMouseDown, label.bounds(unit: 1).center, clicks: 1); send(.leftMouseUp, label.bounds(unit: 1).center)
        send(.leftMouseDown, label.bounds(unit: 1).center, clicks: 2)
        expect(view.field?.string == "Xin chào", "a double click edits it")
        view.field!.string = ""
        view.commitTyping()
        expect(!items.contains { $0.kind == .text }, "an emptied text goes away")

        model.choose(.draw(.text))
        send(.leftMouseDown, at(230, 100)); send(.leftMouseUp, at(230, 100))
        // What Telex does: compose, change the composition, then finish it.
        let none = NSRange(location: NSNotFound, length: 0)
        view.field!.setMarkedText("tie", selectedRange: NSRange(location: 3, length: 0), replacementRange: none)
        view.refresh()
        view.field!.setMarkedText("tiế", selectedRange: NSRange(location: 3, length: 0), replacementRange: none)
        view.refresh()
        expect(view.field!.hasMarkedText(), "drawing does not interrupt an input method")
        view.field!.insertText("tiếng", replacementRange: none)
        view.commitTyping()
        expect(items.last?.text == "tiếng", "a composed word")
        view.startTyping(items.last!)
        model.deleteSelected()
        view.commitTyping()
        expect(view.field == nil && !items.contains { $0.kind == .text }, "a text deleted while typing stays deleted")

        model.toggleToolLock()
        // Shape tools can grab the inside of a hollow shape, even after drawing another.
        for kind in [Kind.rectangle, .ellipse, .diamond] {
            model.edit { $0.annotations = [] }
            model.choose(.draw(kind))
            dragMouse([at(30, 30), at(170, 150)])
            let original = items[0]
            expect(model.tool == .draw(kind), "lock keeps the shape tool active")
            expect(view.hover(at: view.viewPoint(at(100, 90))) == .grab, "a hand inside a hollow \(kind)")
            dragMouse([at(100, 90), at(110, 95), at(120, 100)])
            expect(items.count == 1 && items[0].id == original.id && items[0].bounds(unit: 1).center == at(120, 100),
                   "dragging the inside moves the selected \(kind)")
            model.undo()
            expect(items == [original], "moving a shape takes one undo")
            model.selection = nil
            expect(view.hover(at: view.viewPoint(at(100, 90))) == .grab, "an unselected shape can be grabbed")
            dragMouse([at(100, 90), at(120, 100)])
            expect(items.count == 1 && items[0].bounds(unit: 1).center == at(120, 100), "grab an unselected shape directly")
            if kind != .rectangle {
                expect(view.hover(at: view.viewPoint(at(60, 50))) == .cross, "empty corners outside the shape still draw")
            }
            dragMouse([at(100, 90), at(140, 110)], flags: .option)
            expect(items.count == 2 && items[1].id != items[0].id, "option draws inside another shape")
            model.choose(.erase)
            dragMouse([at(80, 100), at(85, 100)])
            expect(items.count == 2, "the eraser ignores empty interiors")
        }

        // An arrow inside a selected frame.
        model.edit { $0.annotations = [] }
        let frame = Annotation(kind: .rectangle, points: [at(50, 20), at(350, 180)], ink: Ink(0), size: 2)
        let arrow = Annotation(kind: .arrow, points: [at(100, 100), at(200, 100)], ink: Ink(0), size: 6)
        model.edit { $0.annotations = [arrow, frame] }
        model.choose(.select)
        model.selection = frame.id
        send(.leftMouseDown, at(150, 100)); send(.leftMouseUp, at(150, 100))
        expect(model.selection == arrow.id, "what is inside a selected frame can be clicked")

        // Bending an arrow by its middle.
        model.edit { $0.annotations = [arrow] }
        model.choose(.select)
        model.selection = arrow.id
        dragMouse([at(150, 100), at(150, 140)])
        expect(items[0].middle == at(150, 140) && items[0].points == arrow.points, "the middle bends it, the ends stay")
        expect(model.hit(at(150, 141), slop: 3, strict: true) != nil && model.hit(at(150, 101), slop: 3, strict: true) == nil, "and it is taken by its curve")
        dragMouse([at(150, 140), at(151, 101)])
        expect(items[0].bend == nil, "nearly straight is straight")

        // The pointer tells what a press would do.
        func pointer(_ p: CGPoint) -> Hover { view.hover(at: view.viewPoint(p)) }
        model.edit { $0.annotations = [arrow, frame] }
        model.choose(.select)
        expect(pointer(at(390, 190)) == .arrow && pointer(at(150, 100)) == .grab, "a hand over what can be moved")
        model.selection = frame.id
        expect(pointer(at(50, 20)) == .resize(0) && pointer(at(350, 100)) == .resize(3) && pointer(at(200, 20)) == .resize(1), "arrows over handles")
        send(.leftMouseDown, at(50, 100 - 50)); send(.leftMouseDragged, at(60, 60))
        expect(pointer(at(60, 60)) == .grabbed, "a closed hand while moving")
        send(.leftMouseUp, at(60, 60))
        model.undo()
        model.selection = arrow.id
        expect(pointer(at(200, 100)) == .grab, "the end of an arrow can be taken")
        model.choose(.draw(.pen))
        if case .brush(let ink, let width) = pointer(at(10, 10)) {
            expect(ink == model.ink && abs(width - Kind.pen.sizes[model.level] * view.viewport!.scale) < 0.01, "the pen shows its color and size")
        } else { expect(false, "a pen has its own pointer") }
        model.choose(.erase)
        expect(pointer(at(10, 10)) == .erase, "an eraser")
        model.choose(.draw(.text))
        expect(pointer(at(10, 190)) == .text, "a text cursor")
        model.choose(.draw(.rectangle))
        expect(pointer(at(10, 190)) == .cross, "a cross to draw")
        model.choose(.crop)
        expect(pointer(at(0, 0)) == .resize(0) && pointer(at(200, 100)) == .cross, "a whole crop has nothing to move")
        model.cropDraft = CGRect(x: 100, y: 50, width: 100, height: 100)
        expect(pointer(at(150, 100)) == .grab, "a smaller one has")
        model.cancelCrop()

        // Drawing from a side still connects, even with the shape selected.
        model.edit { $0.annotations = [frame] }
        model.choose(.draw(.line))
        dragMouse([at(150, 100), at(160, 100)])
        expect(model.selection == frame.id && items.count == 1, "a shape can move with the line tool")
        let anchor = items[0].anchor(3, unit: 1)
        expect(pointer(anchor) == .cross, "a side starts a link instead of resizing the shape")
        dragMouse([anchor, at(396, 100)])
        let halfLinked = items.last!
        expect(halfLinked.links == [Link(target: frame.id, side: 3), nil], "one linked end")
        model.choose(.select)
        dragMouse([halfLinked.middle, at(halfLinked.middle.x, 135)])
        expect(items.last?.links == halfLinked.links && items.last?.points == halfLinked.points && items.last?.bend == at(0, 35),
               "the fixed and free ends stay put when a line bends")
        let bentLine = items.last!
        model.duplicateSelected()
        expect(items.count == 3 && items[1] == bentLine && !items[2].isConnector && items[2].bend == bentLine.bend,
               "only the copy is detached")
        model.edit { $0.annotations = [arrow] }
        model.choose(.select)
        dragMouse([at(130, 100), at(140, 120)])
        expect(items[0].points == [at(110, 120), at(210, 120)] && items[0].bend == nil, "an unconnected arrow still moves normally")

        // An arrow tied from one box to another.
        let one = Annotation(kind: .rectangle, points: [at(40, 40), at(100, 80)], ink: Ink(0), size: 2)
        let two = Annotation(kind: .ellipse, points: [at(250, 100), at(330, 160)], ink: Ink(0), size: 2)
        model.edit { $0.annotations = [one, two] }
        model.choose(.draw(.arrow))
        dragMouse([at(104, 57), at(200, 100), at(246, 133)])
        var tied: Annotation { items.first { $0.kind == .arrow }! }
        expect(tied.links == [Link(target: one.id, side: 3), Link(target: two.id, side: 7)], "both ends find the nearest side")
        expect(tied.points == [at(101, 60), at(249, 130)], "at its middle")
        let straight = tied
        // A press on the shaft just outside the middle handle must not detach either end.
        dragMouse([at(160, 88), at(160, 108), at(160, 128)])
        expect(tied.links == straight.links && tied.points == straight.points && tied.middle == at(175, 135), "the shaft bends a linked arrow")
        let curved = tied
        model.choose(.select)
        dragMouse([curved.middle, at(175, 145)])
        expect(tied.links == straight.links && tied.points == straight.points && tied.middle == at(175, 145),
               "dragging an unselected curved connector keeps both links")
        dragMouse([tied.middle, at(175, 155)])
        expect(tied.middle == at(175, 155) && tied.links == straight.links, "repeated bends keep both links")
        dragMouse([at(290, 130), at(310, 150)])
        expect(tied.points == [at(101, 60), at(269, 150)] && tied.bend == at(0, 60), "a shape still pulls its bent connector")
        model.undo()
        model.undo()
        model.undo()
        expect(tied == curved, "undo restores the previous curve and its links")
        model.undo()
        expect(tied == straight, "undo restores the original connection")
        model.redo()
        expect(tied == curved, "redo keeps both links")
        model.undo()
        model.choose(.select)
        dragMouse([at(290, 130), at(310, 150)])
        expect(tied.points == [at(101, 60), at(269, 150)], "the arrow follows a moved shape")
        model.undo()
        expect(tied.points[1] == at(249, 130), "as one step with it")
        model.selection = one.id
        dragMouse([at(100, 80), at(120, 100)])
        expect(tied.points[0] == at(121, 70), "and a resized one")
        model.selection = tied.id
        dragMouse([tied.points[1], at(200, 180)])
        expect(tied.links[1] == nil && tied.points[1] == at(200, 180) && tied.links[0] != nil, "an end can be pulled off")
        dragMouse([at(200, 180), at(290, 98)], flags: .command)
        expect(tied.links[1] == nil && tied.points[1] == at(290, 98), "command keeps it free")
        dragMouse([at(290, 98), at(292, 95)])
        expect(tied.links[1] == Link(target: two.id, side: 1), "without it, it is tied again")
        dragMouse([tied.points[1], at(110, 45)])
        expect(tied.links[1] == nil, "not both ends on one shape")
        model.undo()
        let before = model.state!
        for (turn, back) in [(Picture.Turn.left, Picture.Turn.right), (.right, .left), (.mirror, .mirror)] {
            model.turn(turn)
            let target = items.first { $0.id == two.id }!, box = target.bounds(unit: 1)
            let gap = tied.points[1]
            expect(abs(hypot(gap.x - box.midX, gap.y - box.midY) - 31) < 0.01, "a tied arrow turns with its shape")
            model.turn(back)
            expect(tied.links == before.annotations.last!.links && tied.points == before.annotations.last!.points, "and back")
        }
        // Sweeping in either direction, toggling and moving are selection operations.
        model.choose(.select)
        let snapshot = items
        dragMouse([at(380, 190), at(15, 15)])
        expect(model.selectedIDs == Set(items.map(\.id)) && view.marquee == nil, "reverse drag selects enclosed items")
        dragMouse([tied.middle], flags: .shift)
        expect(model.selectedIDs == [one.id, two.id], "shift-click removes a member")
        dragMouse([at(70, 70)], flags: .shift)
        expect(model.selection == two.id, "back to one shape")
        dragMouse([at(70, 70)], flags: .shift)
        expect(model.selectedIDs == [one.id, two.id], "shift-click adds another shape")
        let originalPoints = tied.points
        dragMouse([at(70, 70), at(75, 75), at(90, 80)])
        let expected = originalPoints.map { at($0.x + 20, $0.y + 10) }
        let follows = zip(tied.points, expected).allSatisfy { hypot($0.x - $1.x, $0.y - $1.y) < 0.001 }
        expect(follows && tied.links == snapshot.last!.links, "internal connectors move exactly once")
        model.undo()
        expect(items == snapshot, "one group drag is one undo")
        model.duplicateSelected()
        expect(items.count == 6 && model.selectedIDs.count == 3, "duplicates include the internal connector")
        let copy = items[5]
        expect(copy.links[0]?.target == items[3].id && copy.links[1]?.target == items[4].id, "copied links have independent targets")
        model.nudgeSelection(by: CGSize(width: 3, height: 0))
        expect(items[5].points[0].x == copy.points[0].x + 3 && Array(items.prefix(3)) == snapshot, "copies move independently")
        model.deleteSelected()
        expect(items == snapshot && model.selectedIDs.isEmpty, "delete only the selected group")
        view.selectAll(nil)
        expect(model.selectedIDs.count == 3, "select all from the canvas")
        dragMouse([at(25, 30), at(135, 110)])
        expect(model.selection == one.id, "box selection excludes partially covered marks")

        let end = tied.points[1]
        model.selection = two.id
        model.deleteSelected()
        expect(tied.links[1] == nil && tied.points[1] == end, "without its shape the arrow stays")
        model.edit { $0.annotations = [arrow] }
        model.choose(.select)
        model.selection = arrow.id
        send(.leftMouseDown, at(150, 100)); send(.leftMouseDragged, at(160, 110))
        expect(model.isDragging, "a drag holds keys back")
        model.finish()
        expect(!model.isDragging && view.drag == nil, "copy or save during a drag releases keyboard shortcuts")
        model.undo()
        expect(items[0] == arrow, "an interrupted drag is undoable")
        send(.leftMouseDown, at(150, 100)); send(.leftMouseDragged, at(160, 110))
        NotificationCenter.default.post(name: NSWindow.didResignKeyNotification, object: window)
        expect(!model.isDragging && view.drag == nil, "switching windows releases a missed mouse-up")
        model.undo()
        send(.leftMouseDown, at(150, 100)); send(.leftMouseDragged, at(160, 110))
        let other = sample(300, 300)
        model.load(other)
        send(.leftMouseDragged, at(170, 120)); send(.leftMouseUp, at(170, 120))
        expect(items.isEmpty && !model.isDragging, "a picture opened during a drag stays clean")
        model.undo()

        model.setZoom(16)
        model.pan = CGSize(width: 3000, height: 0)
        for _ in 0..<4 { model.scaleZoom(by: 1 / 1.5) }
        expect(abs(model.pan.width / model.zoom - 3000 / 16) < 0.01, "zooming out keeps the picture in view")
        model.resetZoom()

        model.choose(.crop)
        dragMouse([at(100, 20), at(200, 100)])
        model.cancelCrop()
        expect(model.state?.crop == nil && model.tool == .select, "cancel keeps the picture whole")
        model.choose(.crop)
        dragMouse([at(100, 20), at(200, 100)])
        model.finish()
        expect(model.state?.crop == CGRect(x: 100, y: 20, width: 100, height: 80), "copying takes over a crop in progress")
        model.undo()

        model.choose(.crop)
        dragMouse([at(100, 20), at(300, 180)])
        model.applyCrop()
        expect(model.state?.crop == CGRect(x: 100, y: 20, width: 200, height: 160) && model.tool == .select, "crop by dragging")
        model.choose(.crop)
        model.setCropRatio(1)
        model.applyCrop()
        expect(model.state?.crop == CGRect(x: 100, y: 0, width: 200, height: 200), "crop by ratio")
        window.close()
    }

    static func sources() {
        let board = NSPasteboard(name: .init("cast.image-editor.checks"))
        board.clearContents()
        expect(ImageSources.clipboard(board) == nil, "an empty clipboard")
        board.setData(ImageOutput.encode(sample().image, as: .png)!, forType: .png)
        expect(ImageSources.clipboard(board)?.size == CGSize(width: 400, height: 200), "a copied image")
        board.releaseGlobally()

        let folder = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try! FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: folder) }
        let data = ImageOutput.encode(sample().image, as: .png)!
        for (name, marked, age) in [("photo.png", false, 0.0), ("old shot.png", true, 100), ("new shot.png", true, 50)] {
            let file = folder.appendingPathComponent(name)
            try! data.write(to: file)
            if marked { setxattr(file.path, "com.apple.metadata:kMDItemIsScreenCapture", "x", 1, 0, 0) }
            try! FileManager.default.setAttributes([.creationDate: Date(timeIntervalSinceNow: -age)], ofItemAtPath: file.path)
        }
        expect(try! ImageSources.latestScreenshot(in: folder)?.lastPathComponent == "new shot.png", "the newest real screenshot")
        expect(ImageOutput.freeName(for: "photo", type: .png, in: folder) == "photo edited.png", "a free name")
        try! data.write(to: folder.appendingPathComponent("photo edited.png"))
        expect(ImageOutput.freeName(for: "photo", type: .png, in: folder) == "photo edited 2.png", "never the name of an earlier result")
        expect(Picture.read(folder.appendingPathComponent("none.png")) == nil, "a missing file")
    }
}
