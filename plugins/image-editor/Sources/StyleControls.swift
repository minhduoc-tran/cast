import SwiftUI

/// Everything about the look of the selected drawings, or of the next one. Shows only what applies to them.
struct StyleControls: View {
    @ObservedObject var model: EditorModel
    @ObservedObject var shortcuts: ToolShortcuts
    let kinds: [Kind]
    /// Each group as one button.
    let compact: Bool
    @State private var layerAnchor = MenuAnchor.Holder()

    /// Nil when they differ.
    private var kind: Kind? { kinds.allSatisfy { $0 == kinds[0] } ? kinds[0] : nil }

    var body: some View {
        HStack(spacing: 7) {
            swatches
            Rule()
            HStack(spacing: compact ? 0 : 7) {
                sizes
                if kinds.contains(where: \.canSketch) {
                    gap
                    looks
                }
            }
            Rule()
            opacity
            if !model.selectedIDs.isEmpty {
                Rule()
                layers
            }
        }
        .fixedSize()
    }

    // MARK: Look

    @ViewBuilder private var looks: some View {
        if kinds.contains(where: \.isShape) {
            group("Fill", .fill, [Choice(value: Fill.none, title: "None", art: Art.box), Choice(value: .hatch, title: "Hatched", art: Art.hatch),
                           Choice(value: .cross, title: "Cross-hatched", art: Art.cross), Choice(value: .solid, title: "Solid", symbol: "square.fill")],
                  model.shown(\.fill, or: model.fill, where: \.isShape), model.setFill)
        } else if kinds.contains(.text) {
            group("Background", .fill, [Choice(value: Fill.none, title: "None", symbol: "a.square"), Choice(value: .solid, title: "Solid", symbol: "a.square.fill")],
                  model.shown(\.fill, or: Kind.text.fill(model.fill), where: { $0 == .text }), model.setFill)
        }
        if kinds.contains(where: \.canDash) {
            if kinds.contains(where: \.canFill) { gap }
            group("Line", .line, Dash.allCases.map { Choice(value: $0, title: $0.rawValue.capitalized, art: Art.line($0)) },
                  model.shown(\.dash, or: model.dash, where: \.canDash), model.setDash)
            gap
            group("Sloppiness", .sloppiness, Sloppiness.allCases.map {
                Choice(value: $0, title: ["Exact", "Hand-drawn", "Very hand-drawn"][$0.rawValue], art: Art.scribbles[$0.rawValue])
            }, model.shown(\.sloppiness, or: model.sloppiness, where: \.canDash), model.setSloppiness)
        } else if kinds.contains(.text) {
            gap
            group("Font", .sloppiness, [Choice(value: true, title: "Hand-written", symbol: "hand.draw"), Choice(value: false, title: "Plain", symbol: "textformat")],
                  model.shown(\.sketch, or: model.sloppiness != .exact, where: { $0 == .text })) { model.setSloppiness($0 ? .sketched : .exact) }
        }
        if kinds.contains(where: \.canRound) {
            gap
            group("Edges", .edges, [Choice(value: false, title: "Sharp", art: Art.sharp), Choice(value: true, title: "Round", art: Art.round)],
                  model.shown(\.round, or: model.round, where: \.canRound), model.setRound)
        }
    }

    @ViewBuilder private var gap: some View {
        if !compact { Rule() }
    }

    private func group<Value: Equatable>(_ title: String, _ trait: StyleTrait, _ choices: [Choice<Value>], _ current: Value?,
                                         _ set: @escaping (Value) -> Void) -> some View {
        ChoiceGroup(title: title, key: shortcuts.key(trait), choices: choices, current: current, compact: compact, set: set)
    }

    private var opacity: some View {
        // The strongest of several that differ.
        let value = model.shown(\.opacity, or: model.opacity) ?? model.styledMarks.map(\.opacity).max() ?? 1
        return HStack(spacing: 5) {
            // Never quite invisible: it could not be found again.
            Slider(value: Binding(get: { value }, set: { model.setOpacity(($0 * 100).rounded() / 100) }), in: 0.1...1) { dragging in
                if dragging { model.begin() } else { model.end() }
            }
            .controlSize(.mini).frame(width: 64).accessibilityLabel("Opacity")
            Text(verbatim: "\(Int((value * 100).rounded()))%")
                .font(.system(size: 11).monospacedDigit()).foregroundStyle(.secondary).frame(width: 33, alignment: .trailing)
        }
        .editorTip("Opacity", key: shortcuts.key(.opacity))
    }

    // MARK: Layers

    private static let steps: [(Layer, String, String, String)] = [
        (.back, "Send to Back", "arrow.down.to.line", "⇧⌘["), (.backward, "Send Backward", "arrow.down", "⌥⌘["),
        (.forward, "Bring Forward", "arrow.up", "⌥⌘]"), (.front, "Bring to Front", "arrow.up.to.line", "⇧⌘]"),
    ]

    @ViewBuilder private var layers: some View {
        if compact {
            BarButton(symbol: "square.3.layers.3d", help: "Layers", bare: true) {
                layerAnchor.open(Self.steps.reversed().map { layer, title, symbol, _ in
                    MenuEntry(title: title, image: NSImage(systemSymbolName: symbol, accessibilityDescription: nil), enabled: model.canMove(layer),
                              key: ["]", "[", "}", "{"][layer.rawValue], modifiers: layer.rawValue < 2 ? [.command, .option] : [.command, .shift]) { model.move(layer) }
                })
            }
            .background(MenuAnchor(holder: layerAnchor))
        } else {
            HStack(spacing: 0) {
                ForEach(Self.steps, id: \.1) { layer, title, symbol, key in
                    BarButton(symbol: symbol, help: title, key: key) { model.move(layer) }.disabled(!model.canMove(layer))
                }
            }
        }
    }

    // MARK: Color and size

    private var swatches: some View {
        let current = model.shownInk
        let custom = current.map { !Ink.presets.contains($0) } ?? false
        return HStack(spacing: 0) {
            ForEach(Ink.presets.indices, id: \.self) { i in
                let ink = Ink.presets[i]
                let title = ["Red", "Orange", "Yellow", "Green", "Blue", "Purple", "White", "Black"][i]
                Button { model.setInk(ink) } label: {
                    swatch(ink, selected: current == ink)
                }
                .buttonStyle(SwatchPress()).editorTip(title, key: shortcuts.key(.color)).accessibilityLabel(title)
                .accessibilityAddTraits(current == ink ? .isSelected : [])
            }
            Button { InkPanel.shared.show(current ?? model.ink, changed: model.setInk) } label: {
                ZStack {
                    Circle().strokeBorder(AngularGradient(colors: [.red, .yellow, .green, .cyan, .blue, .purple, .red], center: .center), lineWidth: 2.5)
                        .frame(width: custom ? 23 : 19, height: custom ? 23 : 19)
                    if let current, custom { swatch(current, selected: true) }
                    else { Image(systemName: "plus").font(.system(size: 9, weight: .bold)).foregroundStyle(.secondary) }
                }
                .frame(width: 25, height: 30).contentShape(Rectangle())
            }
            .buttonStyle(SwatchPress()).editorTip("Custom color").accessibilityLabel("Custom color")
            .accessibilityAddTraits(custom ? .isSelected : [])
        }
    }

    private func swatch(_ ink: Ink, selected: Bool) -> some View {
        Circle().fill(Color(cgColor: ink.cgColor))
            .overlay(Circle().strokeBorder(.primary.opacity(0.3), lineWidth: 0.5))
            .frame(width: 18, height: 18)
            .overlay {
                if selected {
                    Image(systemName: "checkmark").font(.system(size: 10, weight: .bold))
                        .foregroundStyle(Color(cgColor: ink.contrast.cgColor))
                }
            }
            .frame(width: 25, height: 30).contentShape(Rectangle())
    }

    private var sizes: some View {
        let choices = (0..<5).map { level in
            Choice(value: level, title: kind.map { "\(Int($0.sizes[level])) pt" } ?? "\(level + 1)", art: Art.size(level, of: kind), key: shortcuts.key(level: level))
        }
        return ChoiceGroup(title: "Size", key: "1 – 5", choices: choices, current: model.shownLevel, compact: compact, set: model.setLevel)
    }
}

private struct SwatchPress: ButtonStyle {
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @State private var hovered = false

    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .scaleEffect(reduceMotion ? 1 : configuration.isPressed ? 0.94 : hovered ? 1.12 : 1)
            .animation(.easeOut(duration: 0.12), value: hovered)
            .onHover { hovered = $0 }
    }
}
