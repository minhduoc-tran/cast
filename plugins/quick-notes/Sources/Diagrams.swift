import AppKit

/// A Mermaid diagram as the core draws it.
struct Diagram: Decodable {
    struct Node: Decodable { let id: String, frame: [Double] }
    let svg: String
    let size: [Double]
    /// The nodes that can be dragged, as shares of the picture.
    let nodes: [Node]
    /// The picture's size in the diagram's own units.
    let units: [Double]
}

/// Diagrams drawn once and kept: the core lays them out off the main thread, and the text shows
/// their source until they are there.
@MainActor
final class Diagrams {
    enum State { case pending, ready(Picture), failed(String) }
    struct Picture { let diagram: Diagram, image: NSImage }
    private struct Key: Hashable { let source: String, dark: Bool, line: Int }

    private var known: [Key: State] = [:]
    private var order: [Key] = []
    var onReady: () -> Void = {}

    func state(_ source: String, _ theme: Theme) -> State {
        let key = Self.key(source, theme)
        if let state = known[key] { return state }
        keep(.pending, key)
        Task {
            keep(await Task.detached { Self.draw(key) }.value.state, key)
            onReady()
        }
        return .pending
    }

    /// Draws right away, for a node just dropped: its place must not jump back meanwhile.
    func drawNow(_ source: String, _ theme: Theme) {
        let key = Self.key(source, theme)
        keep(Self.draw(key).state, key)
    }

    private static func key(_ source: String, _ theme: Theme) -> Key {
        let accent = theme.accent, part = { (value: CGFloat) in Int((value * 255).rounded()) }
        return Key(source: source.trimmingCharacters(in: .whitespacesAndNewlines), dark: theme.isDark,
                   line: part(accent.redComponent) << 16 | part(accent.greenComponent) << 8 | part(accent.blueComponent))
    }

    private func keep(_ state: State, _ key: Key) {
        order.removeAll { $0 == key }
        order.append(key)
        known[key] = state
        if order.count > 128 { known[order.removeFirst()] = nil }
    }

    private struct Drawn: Sendable {
        let result: Result<Diagram, CoreError>
        @MainActor var state: State {
            switch result {
            case .failure(let error): return .failed(error.message)
            case .success(let diagram):
                guard let image = NSImage(data: Data(diagram.svg.utf8)) else { return .failed("the picture could not be read") }
                image.size = NSSize(width: diagram.size[0], height: diagram.size[1])
                return .ready(Picture(diagram: diagram, image: image))
            }
        }
    }
    private nonisolated static func draw(_ key: Key) -> Drawn {
        do {
            guard let diagram = try Core.ask("diagram", ["source": key.source, "dark": key.dark, "line": key.line], as: Diagram.self) else { throw CoreError(message: "nothing to draw") }
            return Drawn(result: .success(diagram))
        } catch { return Drawn(result: .failure(CoreError(message: error.localizedDescription))) }
    }
}

final class DiagramCell: FittedCell {
    let picture: Diagrams.Picture, source: String, accent: NSColor
    /// The node being dragged, as shares of the picture.
    var outline: NSRect?

    init(_ picture: Diagrams.Picture, source: String, accent: NSColor) {
        (self.picture, self.source, self.accent) = (picture, source, accent)
        super.init(imageCell: nil)
        natural = picture.image.size
    }
    required init(coder: NSCoder) { fatalError() }

    func node(at share: NSPoint) -> (id: String, frame: NSRect)? {
        picture.diagram.nodes.lazy.map { ($0.id, NSRect(x: $0.frame[0], y: $0.frame[1], width: $0.frame[2], height: $0.frame[3])) }.last { $0.1.contains(share) }
    }

    override func draw(withFrame frame: NSRect, in view: NSView?) {
        picture.image.draw(in: frame, from: .zero, operation: .sourceOver, fraction: 1, respectFlipped: true, hints: nil)
        guard let outline else { return }
        let box = NSBezierPath(roundedRect: NSRect(x: frame.minX + outline.minX * frame.width, y: frame.minY + outline.minY * frame.height,
                                                   width: outline.width * frame.width, height: outline.height * frame.height), xRadius: 4, yRadius: 4)
        accent.faded(0.18).setFill()
        box.fill()
        box.lineWidth = 2
        accent.setStroke()
        box.stroke()
    }
}
