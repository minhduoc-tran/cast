import SwiftUI

/// One of several looks, as a small picture.
struct Choice<Value: Equatable>: Identifiable {
    let value: Value
    let title: String
    var symbol = ""
    var art: Path?
    /// Takes it directly.
    var key: String?
    var id: String { title }
}

/// All choices side by side, or, where there is little room, only the current one: it opens a menu of the others.
struct ChoiceGroup<Value: Equatable>: View {
    let title: String
    /// Goes through the choices.
    let key: String?
    let choices: [Choice<Value>]
    /// Nil when the selected drawings differ.
    let current: Value?
    let compact: Bool
    let set: (Value) -> Void
    @State private var anchor = MenuAnchor.Holder()

    var body: some View {
        if compact {
            let shown = choices.first { $0.value == current } ?? choices[0]
            BarButton(symbol: shown.symbol, help: current == nil ? title : "\(title) · \(shown.title)", key: key, art: shown.art, bare: true, action: next)
                .opacity(current == nil ? 0.45 : 1)
                .background(MenuAnchor(holder: anchor))
        } else {
            HStack(spacing: 0) {
                ForEach(choices) { choice in
                    BarButton(symbol: choice.symbol, help: "\(title) · \(choice.title)", key: choice.key ?? key, on: choice.value == current, art: choice.art, bare: true) { set(choice.value) }
                }
            }
        }
    }

    /// Two need no menu: a click takes the other one.
    private func next() {
        if choices.count == 2 { return set(choices[current == choices[0].value ? 1 : 0].value) }
        anchor.open(choices.map { choice in
            MenuEntry(title: choice.title, image: choice.art.map(Art.image) ?? Art.image(symbol: choice.symbol),
                      on: choice.value == current, key: choice.key ?? "") { set(choice.value) }
        })
    }
}

struct MenuEntry {
    let title: String
    let image: NSImage?
    var on = false
    var enabled = true
    var key = ""
    var modifiers: NSEvent.ModifierFlags = []
    let action: () -> Void
}

/// Where a menu opens: right above its button.
struct MenuAnchor: NSViewRepresentable {
    @MainActor final class Holder: NSObject {
        let view = NSView()
        private var entries: [MenuEntry] = []

        func menu(_ entries: [MenuEntry]) -> NSMenu {
            self.entries = entries
            let menu = NSMenu()
            menu.autoenablesItems = false
            for (i, entry) in entries.enumerated() {
                let item = menu.addItem(withTitle: entry.title, action: #selector(choose), keyEquivalent: entry.key)
                item.keyEquivalentModifierMask = entry.modifiers
                (item.target, item.tag, item.image, item.isEnabled) = (self, i, entry.image, entry.enabled)
                item.state = entry.on ? .on : .off
            }
            return menu
        }

        func open(_ entries: [MenuEntry]) {
            let menu = menu(entries)
            menu.popUp(positioning: nil, at: NSPoint(x: -8, y: view.isFlipped ? -menu.size.height - 4 : view.bounds.maxY + menu.size.height + 4), in: view)
        }

        @objc private func choose(_ item: NSMenuItem) { entries[item.tag].action() }
    }
    let holder: Holder
    func makeNSView(context: Context) -> NSView { holder.view }
    func updateNSView(_ view: NSView, context: Context) {}
}

/// Small pictures of each choice, 18 × 14.
enum Art {
    static let box = Path(roundedRect: CGRect(x: 2, y: 0, width: 14, height: 14), cornerRadius: 3)
    private static let slants: [(CGPoint, CGPoint)] = [
        (CGPoint(x: 2.5, y: 6), CGPoint(x: 8, y: 0.5)), (CGPoint(x: 3, y: 13), CGPoint(x: 15, y: 1)), (CGPoint(x: 10, y: 13.5), CGPoint(x: 15.5, y: 8)),
    ]
    static let hatch = Path { path in
        path.addPath(box)
        for (a, b) in slants { path.move(to: a); path.addLine(to: b) }
    }
    static let cross = Path { path in
        path.addPath(hatch)
        for (a, b) in slants { path.move(to: CGPoint(x: 18 - a.x, y: a.y)); path.addLine(to: CGPoint(x: 18 - b.x, y: b.y)) }
    }

    static func line(_ dash: Dash) -> Path {
        let parts: [(CGFloat, CGFloat)]
        switch dash {
        case .solid: parts = [(1, 17)]
        case .dashed: parts = [(1, 4), (8, 11), (15, 17)]
        case .dotted: parts = [(1, 1), (6, 6), (11, 11), (16, 16)]
        }
        return Path { path in
            for (from, to) in parts {
                path.move(to: CGPoint(x: from, y: 7))
                path.addLine(to: CGPoint(x: to + 0.01, y: 7))
            }
        }
    }

    /// The same stroke, by an ever less careful hand.
    static let scribbles: [Path] = [
        Path { path in
            path.move(to: CGPoint(x: 1, y: 11))
            path.addQuadCurve(to: CGPoint(x: 17, y: 3), control: CGPoint(x: 9, y: 11))
        },
        Path { path in
            path.move(to: CGPoint(x: 1, y: 10))
            path.addCurve(to: CGPoint(x: 9, y: 7), control1: CGPoint(x: 4, y: 1), control2: CGPoint(x: 6, y: 1))
            path.addCurve(to: CGPoint(x: 17, y: 4), control1: CGPoint(x: 12, y: 13), control2: CGPoint(x: 14, y: 13))
        },
        Path { path in
            path.move(to: CGPoint(x: 1, y: 9))
            path.addCurve(to: CGPoint(x: 7, y: 7), control1: CGPoint(x: 3, y: -3), control2: CGPoint(x: 7, y: -2))
            path.addCurve(to: CGPoint(x: 12, y: 6), control1: CGPoint(x: 7, y: 17), control2: CGPoint(x: 11, y: 16))
            path.addCurve(to: CGPoint(x: 17, y: 8), control1: CGPoint(x: 13, y: -3), control2: CGPoint(x: 16, y: -1))
        },
    ]

    /// A line as thick, a letter as tall or a dot as wide as the step.
    static func size(_ level: Int, of kind: Kind?) -> Path {
        Path { path in
            switch kind {
            case .text:
                let h = 5 + CGFloat(level) * 2, w = h * 0.8, x = 9 - w / 2, y = 7 - h / 2
                path.addLines([CGPoint(x: x, y: y + h), CGPoint(x: 9, y: y), CGPoint(x: x + w, y: y + h)])
                path.move(to: CGPoint(x: x + w * 0.2, y: y + h * 0.65))
                path.addLine(to: CGPoint(x: x + w * 0.8, y: y + h * 0.65))
            case .number:
                // Rings close enough to fill the dot.
                for r in stride(from: 1 + CGFloat(level) * 1.4, to: 0, by: -0.8) { path.addEllipse(in: CGRect(x: 9 - r, y: 7 - r, width: r * 2, height: r * 2)) }
            default:
                let half = [0, 0.6, 1.4, 2.4, 3.4][level]
                for y in stride(from: -half, through: half, by: 0.2) {
                    // Round ends.
                    let inset = 2 + half - sqrt(max(half * half - y * y, 0))
                    path.move(to: CGPoint(x: inset, y: 7 + y))
                    path.addLine(to: CGPoint(x: 18 - inset, y: 7 + y))
                }
            }
        }
    }

    static let sharp = Path { path in
        path.addLines([CGPoint(x: 3, y: 13), CGPoint(x: 3, y: 1), CGPoint(x: 16, y: 1)])
    }
    static let round = Path { path in
        path.move(to: CGPoint(x: 3, y: 13))
        path.addLine(to: CGPoint(x: 3, y: 10))
        path.addQuadCurve(to: CGPoint(x: 12, y: 1), control: CGPoint(x: 3, y: 1))
        path.addLine(to: CGPoint(x: 16, y: 1))
    }

    /// For menus, in the color of their text.
    static func image(_ art: Path) -> NSImage {
        let image = NSImage(size: NSSize(width: 20, height: 16), flipped: true) { _ in
            guard let context = NSGraphicsContext.current?.cgContext else { return false }
            context.translateBy(x: 1, y: 1)
            context.setLineWidth(1.6)
            context.setLineCap(.round)
            context.addPath(art.cgPath)
            context.strokePath()
            return true
        }
        image.isTemplate = true
        return image
    }

    /// Recent versions of macOS leave plain symbols out of menus.
    static func image(symbol: String) -> NSImage? {
        guard let symbol = NSImage(systemSymbolName: symbol, accessibilityDescription: nil)?
            .withSymbolConfiguration(.init(pointSize: 14, weight: .medium)) else { return nil }
        let image = NSImage(size: NSSize(width: 20, height: 16), flipped: false) { box in
            symbol.draw(in: CGRect(x: box.midX - symbol.size.width / 2, y: box.midY - symbol.size.height / 2, width: symbol.size.width, height: symbol.size.height))
            return true
        }
        image.isTemplate = true
        return image
    }
}
