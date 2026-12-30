import AppKit

/// A repeatable offscreen workload. Timings are per operation, not display FPS.
@main
struct Performance {
    @MainActor static func main() {
        let model = EditorModel()
        let view = CanvasView(model: model)
        view.frame = CGRect(x: 0, y: 0, width: 1000, height: 600)
        let context = Picture.context(size: view.bounds.size)!
        NSGraphicsContext.current = NSGraphicsContext(cgContext: context, flipped: true)
        func picture() -> Picture { Picture(image: context.makeImage()!, name: "sample") }
        weak var first: Picture?
        model.load(picture())
        first = model.state!.picture
        for _ in 0..<110 { model.load(picture()) }
        print("First picture retained after leaving undo history:", first != nil)
        var items: [Annotation] = []
        for i in 0..<120 {
            let x = CGFloat(i % 12) * 75 + 30, y = CGFloat(i / 12) * 50 + 25
            items.append(Annotation(kind: .rectangle, points: [CGPoint(x:x, y:y), CGPoint(x:x+40, y:y+25)], ink: Ink(0), size: 2, sloppiness: .sketched))
        }
        for i in 0..<119 {
            var line = Annotation(kind: .arrow, points: [.zero, .zero], ink: Ink(0), size: 2, sloppiness: .sketched)
            line.links = [Link(target: items[i].id, side: 3), Link(target: items[i+1].id, side: 7)]
            items.append(line)
        }
        for i in 0..<24 {
            let points = (0..<200).map { CGPoint(x: $0 + 40, y: 20 * i + $0 % 7) }
            items.append(Annotation(kind: .pen, points: points, ink: Ink(0), size: 2))
        }
        model.edit { $0.annotations = items }
        func measure(_ name: String, _ count: Int, _ run: (Int) -> Void) {
            run(0)
            let start = ProcessInfo.processInfo.systemUptime
            for i in 1...count { autoreleasepool { run(i) } }
            let elapsed = (ProcessInfo.processInfo.systemUptime - start) * 1000 / Double(count)
            print(name, String(format: "%.3f ms", elapsed))
        }
        measure("Hover", 80) { i in
            precondition(view.hover(at: CGPoint(x: 960, y: 100 + i)) == .arrow)
        }
        let start = items[0]
        model.selection = start.id
        model.begin()
        func move(_ i: Int) {
            model.update { $0.annotations[0] = start.moved(by: CGSize(width: i % 30, height: 0)) }
        }
        measure("Move + bindings", 200, move)
        measure("Move + bindings + offscreen draw", 45) { i in
            move(i)
            view.draw(view.bounds)
        }
        model.end()
        NSGraphicsContext.current = nil
    }
}
